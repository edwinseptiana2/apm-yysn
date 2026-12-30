//! Pengisian kolom "No. BPJS Kesehatan/NIK" di Frista 3.0.1 yang sudah login.
//!
//! Frista dibangun dengan Tkinter: kolom inputnya adalah jendela `TkChild`
//! tanpa pola UI Automation (`ValuePattern`), sehingga tidak bisa diisi
//! lewat UIA. Modul ini menemukan HWND kolom itu secara spesifik, mengkliknya,
//! memverifikasi bahwa jendela aktif adalah Frista dan fokus keyboard benar
//! berada di kolom tersebut, baru kemudian mengetik lewat `SendInput`.
//! Jika verifikasi apa pun gagal, pengisian dibatalkan sebelum mengetik.
//! Modul ini tidak menekan Enter dan tidak menekan tombol "Ambil Foto".
//!
//! Nomor tidak pernah ditulis ke log atau pesan error.
//!
//! Langkah lanjutan yang opsional: menunggu tombol "Ambil Foto" aktif
//! (wajah terdeteksi; di Frista teks tombol berubah dari abu-abu menjadi
//! putih — status Win32/UIA tombol tidak berubah) lalu menekan tombol itu
//! dengan verifikasi titik-klik yang sama. Menekan tombol memicu
//! pengambilan foto wajah di Frista, jadi hanya dipakai dalam alur BPJS
//! yang memang ditujukan untuk pencocokan wajah.

use std::fmt;

#[derive(Debug)]
pub struct FristaError(String);

impl fmt::Display for FristaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FristaError {}

fn err(message: impl Into<String>) -> FristaError {
    FristaError(message.into())
}

type Result<T> = std::result::Result<T, FristaError>;

/// Validasi nomor yang akan diketik: hanya digit ASCII, tidak kosong.
/// Mengembalikan salinan yang sudah di-trim; nomor tidak masuk pesan error.
pub fn validate_bpjs_number(number: &str) -> Result<String> {
    let trimmed = number.trim();
    if trimmed.is_empty() {
        return Err(err("Nomor BPJS wajib diisi."));
    }
    if !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(err("Nomor BPJS hanya boleh berisi digit angka."));
    }
    // Frista menolak nomor kartu kurang dari 13 digit (terverifikasi dari
    // pop-up-nya); NIK 16 digit juga memenuhi syarat ini.
    if trimmed.len() < 13 {
        return Err(err(
            "Nomor BPJS/NIK harus minimal 13 digit sesuai syarat Frista.",
        ));
    }
    if trimmed.len() > 32 {
        return Err(err("Nomor BPJS terlalu panjang."));
    }
    Ok(trimmed.to_owned())
}

/// Kriteria geometris/konstruktor kolom input Frista pada layar pasca-login.
/// Kolomnya satu-satunya `TkChild` kecil (bukan wadah utama selebar jendela).
fn is_entry_candidate(class: &str, width: i32, height: i32, main_width: i32) -> bool {
    class == "TkChild"
        && (200..=600).contains(&width)
        && (30..=80).contains(&height)
        && main_width > 0
        && width * 2 < main_width
}

/// Posisi jendela yang di-clamp agar sepenuhnya berada di layar virtual.
#[allow(clippy::too_many_arguments)]
fn clamped_origin(
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    virtual_left: i32,
    virtual_top: i32,
    virtual_width: i32,
    virtual_height: i32,
) -> (i32, i32) {
    let new_left = if width >= virtual_width {
        virtual_left
    } else {
        left.clamp(virtual_left, virtual_left + virtual_width - width)
    };
    let new_top = if height >= virtual_height {
        virtual_top
    } else {
        top.clamp(virtual_top, virtual_top + virtual_height - height)
    };
    (new_left, new_top)
}

/// Buka Frista bila belum berjalan (path dari `FRISTA_EXE_PATH` atau
/// lokasi mesin uji), lalu login dengan kredensial dari file `.env`
/// (`USERNAME_FRISTA`/`PASSWORD_FRISTA`). Nilai kredensial tidak pernah
/// dicetak atau dimasukkan ke pesan error. Keberhasilan diverifikasi
/// dari berpindahnya Frista ke layar pengisian No. BPJS.
pub fn open_and_login_frista() -> Result<()> {
    let (mut username, mut password) = load_frista_credentials()?;
    let result = open_and_login_with_credentials(&username, &password);
    // Hapus kredensial dari memori sebisa mungkin setelah dipakai.
    unsafe { username.as_mut_vec() }.fill(0);
    unsafe { password.as_mut_vec() }.fill(0);
    result
}

/// Kandidat lokasi file `.env`: direktori kerja dan folder exe beserta
/// leluhurnya (mis. target/debug/apm-kiosk.exe -> target -> root proyek),
/// agar aplikasi yang dijalankan langsung dari folder exe tetap menemukannya.
fn env_candidates() -> Vec<std::path::PathBuf> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    let mut bases: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.push(dir.to_owned());
        }
    }
    for base in bases {
        let mut dir: Option<&std::path::Path> = Some(base.as_path());
        for _ in 0..5 {
            let Some(current) = dir else { break };
            candidates.push(current.join(".env"));
            dir = current.parent();
        }
    }
    candidates
}

/// Nilai satu kunci dari environment proses (prioritas) atau file `.env`.
/// Mengembalikan nilai beserta direktori tempat `.env` ditemukan
/// (atau direktori kerja untuk nilai dari environment proses).
pub fn env_config_entry(key: &str) -> Option<(String, std::path::PathBuf)> {
    if let Ok(value) = std::env::var(key) {
        let value = value.trim().to_owned();
        if !value.is_empty() {
            let dir = std::env::current_dir().unwrap_or_default();
            return Some((value, dir));
        }
    }
    for path in env_candidates() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(value) = parse_env_value(&text, key) {
                let dir = path
                    .parent()
                    .map(std::borrow::ToOwned::to_owned)
                    .unwrap_or_default();
                return Some((value, dir));
            }
        }
    }
    None
}

pub fn env_config_value(key: &str) -> Option<String> {
    env_config_entry(key).map(|(value, _dir)| value)
}

/// Parser satu nilai kunci dari teks `.env` (trim + lepas tanda kutip).
fn parse_env_value(text: &str, wanted: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == wanted {
            let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    None
}

/// Judul jendela APM: dari `APM_WINDOW_TITLE`, atau disusun dari
/// `APM_RS_NAME` dengan default nama RS saat ini.
pub fn apm_window_title() -> String {
    if let Some(title) = env_config_value("APM_WINDOW_TITLE") {
        return title;
    }
    let rs_name = env_config_value("APM_RS_NAME").unwrap_or_else(|| "RSIA Al-Islam".to_owned());
    format!("{rs_name} — Anjungan Pendaftaran Mandiri (APM)")
}

fn load_frista_credentials() -> Result<(String, String)> {
    for path in env_candidates() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(pair) = parse_env_credentials(&text) {
                return Ok(pair);
            }
        }
    }
    Err(err(
        "Kredensial Frista (USERNAME_FRISTA/PASSWORD_FRISTA) tidak ditemukan atau kosong pada file .env.",
    ))
}

/// Parser `.env` minimal untuk dua kunci Frista; nilai tidak pernah
/// masuk ke pesan error.
fn parse_env_credentials(text: &str) -> Option<(String, String)> {
    let mut username: Option<String> = None;
    let mut password: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
        match key.trim() {
            "USERNAME_FRISTA" if !value.is_empty() => {
                username = Some(value.to_owned());
            }
            "PASSWORD_FRISTA" if !value.is_empty() => {
                password = Some(value.to_owned());
            }
            _ => {}
        }
    }
    match (username, password) {
        (Some(u), Some(p)) => Some((u, p)),
        _ => None,
    }
}

#[cfg(not(windows))]
fn open_and_login_with_credentials(_username: &str, _password: &str) -> Result<()> {
    Err(err("Otomasi Frista hanya tersedia di Windows."))
}

#[cfg(windows)]
fn open_and_login_with_credentials(username: &str, password: &str) -> Result<()> {
    imp::open_and_login(username, password)
}

/// Pasang jendela Frista persis menutupi area yang disediakan UI APM
/// (koordinat logis egui + pixels-per-point), tanpa caption/border,
/// sehingga tampil sebagai satu kesatuan di dalam jendela APM.
/// Frista tetap jendela top-level agar jalur otomatisasinya tidak berubah.
pub fn position_frista_over_apm_area(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    pixels_per_point: f32,
) -> Result<()> {
    position_over_apm_area_inner(min_x, min_y, max_x, max_y, pixels_per_point)
}

/// Lepaskan gaya overlay Frista (caption kembali) dan sembunyikan Frista.
pub fn unembed_and_hide_frista() -> Result<()> {
    unembed_and_hide_inner()
}

/// Paksa title bar jendela APM terang (mengikuti tema terang aplikasi).
/// Mengembalikan false bila jendela APM belum ditemukan (coba lagi nanti).
pub fn force_light_title_bar() -> bool {
    #[cfg(windows)]
    {
        imp::force_light_title_bar()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(not(windows))]
fn position_over_apm_area_inner(
    _min_x: f32,
    _min_y: f32,
    _max_x: f32,
    _max_y: f32,
    _pixels_per_point: f32,
) -> Result<()> {
    Err(err("Embedding Frista hanya tersedia di Windows."))
}

#[cfg(windows)]
fn position_over_apm_area_inner(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    pixels_per_point: f32,
) -> Result<()> {
    imp::position_over_apm_area(min_x, min_y, max_x, max_y, pixels_per_point)
}

#[cfg(not(windows))]
fn unembed_and_hide_inner() -> Result<()> {
    Ok(())
}

#[cfg(windows)]
fn unembed_and_hide_inner() -> Result<()> {
    imp::unembed_and_hide()
}

pub fn fill_bpjs_number(number: &str) -> Result<()> {
    let number = validate_bpjs_number(number)?;
    fill_bpjs_number_validated(&number)
}

/// Isi kolom No. BPJS, tunggu tombol "Ambil Foto" aktif dan tekan, lalu
/// tekan tombol hijau "Cari" yang muncul sesudahnya (langkah verifikasi
/// Frista). Skema tahan-error: pop-up Frista ditutup otomatis, keadaan
/// proses ("Batal") ditunggu selesai, kegagalan foreground/fokus dan layar
/// login diulang dari awal siklus — sampai Frista berpindah ke layar
/// hasil, dibatasi waktu total dan jumlah penekanan.
#[allow(dead_code)]
pub fn fill_bpjs_number_and_capture(number: &str) -> Result<()> {
    fill_bpjs_number_and_capture_with_progress(number, &mut |_| {})
}

/// Sama seperti [`fill_bpjs_number_and_capture`], dengan laporan kemajuan
/// singkat (label langkah) untuk diteruskan ke UI pemanggil.
pub fn fill_bpjs_number_and_capture_with_progress(
    number: &str,
    progress: &mut dyn FnMut(&str),
) -> Result<()> {
    let number = validate_bpjs_number(number)?;
    fill_and_capture_validated(&number, progress)
}

/// Ambang jumlah sampel piksel teks putih pada tombol "Ambil Foto" yang
/// dianggap aktif. Teks nonaktif abu-abu menghasilkan 0 sampel putih
/// (terukur langsung); teks aktif putih menghasilkan puluhan sampel.
pub const ACTIVE_MIN_WHITE_SAMPLES: usize = 40;

/// Apakah tombol "Ambil Foto" sedang aktif (teks putih)?
pub fn ambil_foto_button_active() -> Result<bool> {
    ambil_foto_button_active_inner()
}

fn is_white_pixel(r: u8, g: u8, b: u8) -> bool {
    r > 210 && g > 210 && b > 210
}

fn is_red_pixel(r: u8, g: u8, b: u8) -> bool {
    r > 180 && g < 90 && b < 90
}

fn is_green_pixel(r: u8, g: u8, b: u8) -> bool {
    g > 90 && g > r.saturating_add(40) && g > b.saturating_add(40)
}

fn is_blue_pixel(r: u8, g: u8, b: u8) -> bool {
    // Kotak wajah Frista biru murni (0,0,255); biru latar tombol
    // "Ambil Foto" (52,116,235) sengaja tidak memenuhi syarat ini.
    b > 200 && b > r.saturating_add(120) && b > g.saturating_add(120)
}

/// Tombol "Ambil Foto" benar-benar aktif hanya bila teksnya putih DAN
/// kotak biru wajah terdeteksi pada area kamera. (Saat kamera pause,
/// teks tombol juga putih — deteksi teks saja memberi positif palsu.)
fn is_ambil_active(white_samples: usize, blue_samples: usize) -> bool {
    // blue_samples dihitung dengan langkah 6px (ambang setara 100 sampel
    // pada langkah 3px), teks putih pada tombol dengan langkah 3px.
    white_samples >= ACTIVE_MIN_WHITE_SAMPLES && blue_samples >= 25
}

/// Klasifikasi teks pop-up hasil Frista: hanya pesan positif yang dihitung
/// sukses; negasi ("tidak ditemukan/cocok/sesuai", "gagal",
/// "belum terverifikasi") selalu bukan. Pop-up verifikasi berulang
/// ("sudah/telah ... verifikasi ...") juga dihitung sukses — peserta
/// sudah pernah terverifikasi sebelumnya.
fn is_success_text(text: &str) -> bool {
    let t = text.to_lowercase();
    if is_failure_text(&t) {
        return false;
    }
    // Verifikasi berulang: "sudah/telah ... verifikasi/validasi/terdaftar"
    // (mis. pop-up Frista "Peserta telah terdaftar hari ini...").
    if (t.contains("sudah") || t.contains("telah"))
        && (t.contains("verifikasi") || t.contains("validasi") || t.contains("terdaftar"))
    {
        return true;
    }
    t.contains("berhasil")
        || t.contains("cocok")
        || t.contains("terverifikasi")
        || t.contains("ditemukan")
        || t.contains("sesuai")
}

fn is_failure_text(text: &str) -> bool {
    let t = text.to_lowercase();
    [
        "gagal",
        "tidak ditemukan",
        "tidak cocok",
        "tidak sesuai",
        "tidak terverifikasi",
        "tidak terdaftar",
        "belum terverifikasi",
        "belum diverifikasi",
        "belum terdaftar",
        "belum berhasil",
    ]
    .iter()
    .any(|phrase| t.contains(phrase))
}

#[cfg(not(windows))]
fn fill_bpjs_number_validated(_number: &str) -> Result<()> {
    Err(err("Otomasi pengisian Frista hanya tersedia di Windows."))
}

#[cfg(windows)]
fn fill_bpjs_number_validated(number: &str) -> Result<()> {
    imp::fill(number)
}

#[cfg(not(windows))]
fn fill_and_capture_validated(_number: &str, _progress: &mut dyn FnMut(&str)) -> Result<()> {
    Err(err("Otomasi pengisian Frista hanya tersedia di Windows."))
}

#[cfg(windows)]
fn fill_and_capture_validated(number: &str, progress: &mut dyn FnMut(&str)) -> Result<()> {
    imp::fill_and_capture(number, progress)
}

#[cfg(not(windows))]
fn ambil_foto_button_active_inner() -> Result<bool> {
    Err(err("Otomasi Frista hanya tersedia di Windows."))
}

#[cfg(windows)]
fn ambil_foto_button_active_inner() -> Result<bool> {
    imp::ambil_foto_active()
}

#[cfg(test)]
mod tests {
    use super::{
        clamped_origin, is_ambil_active, is_blue_pixel, is_entry_candidate, is_failure_text,
        is_green_pixel, is_red_pixel, is_success_text, is_white_pixel, parse_env_credentials,
        parse_env_value, validate_bpjs_number,
    };

    #[test]
    fn accepts_digit_only_numbers() {
        assert_eq!(
            validate_bpjs_number(" 1234567890123 ").unwrap(),
            "1234567890123"
        );
        // NIK 16 digit juga diterima.
        assert!(validate_bpjs_number("1234567890123456").is_ok());
    }

    #[test]
    fn rejects_numbers_shorter_than_frista_minimum() {
        // Frista menolak nomor kartu kurang dari 13 digit.
        let e = validate_bpjs_number("1234567890").unwrap_err().to_string();
        assert!(e.contains("minimal 13 digit"));
        assert!(!e.contains("1234567890"));
    }

    #[test]
    fn rejects_empty_and_non_digit_numbers_without_echoing_input() {
        assert!(validate_bpjs_number("").is_err());
        assert!(validate_bpjs_number("   ").is_err());
        let e = validate_bpjs_number("12AB34").unwrap_err().to_string();
        assert!(!e.contains("12AB34"));
        assert!(validate_bpjs_number("1234\n5678").is_err());
    }

    #[test]
    fn entry_candidate_matches_observed_frista_layout() {
        // Kolom teramati pada Frista 3.0.1: TkChild 412x53, jendela 1206.
        assert!(is_entry_candidate("TkChild", 412, 53, 1206));
        // Wadah utama TkChild selebar jendela bukan kolom input.
        assert!(!is_entry_candidate("TkChild", 1200, 520, 1206));
        assert!(!is_entry_candidate("Static", 412, 53, 1206));
        assert!(!is_entry_candidate("Button", 412, 53, 1206));
        assert!(!is_entry_candidate("TkChild", 412, 10, 1206));
    }

    #[test]
    fn parses_frista_credentials_from_env_text() {
        let text = "# komentar\nUSERNAME_FRISTA=\"user-dummy\"\nPASSWORD_FRISTA='pass-dummy'\nLAINNYA=abaikan\n";
        let (u, p) = parse_env_credentials(text).expect("kredensial dummy terbaca");
        assert_eq!(u, "user-dummy");
        assert_eq!(p, "pass-dummy");
        assert!(parse_env_credentials("USERNAME_FRISTA=user-dummy\n").is_none());
        assert!(parse_env_credentials("").is_none());
    }

    #[test]
    fn parses_single_env_value() {
        let text = "# c\nAPM_RS_NAME=\"RS Sehat\"\nAPM_LOGO_PATH=\nLAIN=1\n";
        assert_eq!(
            parse_env_value(text, "APM_RS_NAME").as_deref(),
            Some("RS Sehat")
        );
        assert_eq!(parse_env_value(text, "APM_LOGO_PATH"), None);
        assert_eq!(parse_env_value(text, "TIDAK_ADA"), None);
    }

    #[test]
    fn active_button_text_is_white_inactive_is_grey_or_blue() {
        // Teks tombol aktif pada Frista berwarna putih.
        assert!(is_white_pixel(255, 255, 255));
        // Teks nonaktif abu-abu dan latar tombol biru bukan putih.
        assert!(!is_white_pixel(130, 130, 130));
        assert!(!is_white_pixel(52, 116, 235));
    }

    #[test]
    fn cari_button_background_is_green() {
        // Tombol "Cari" Frista berlatar hijau murni (0,128,0 terukur langsung).
        assert!(is_green_pixel(0, 128, 0));
        assert!(!is_green_pixel(52, 116, 235));
        assert!(!is_green_pixel(255, 0, 0));
    }

    #[test]
    fn success_dialog_text_is_classified() {
        assert!(is_success_text("Pencarian berhasil"));
        assert!(is_success_text("Wajah cocok"));
        assert!(is_success_text("NIK ditemukan"));
        assert!(!is_success_text("NIK tidak ditemukan"));
        assert!(!is_success_text("Wajah tidak cocok"));
        assert!(!is_success_text("Login gagal"));
        assert!(!is_success_text(""));
        // Verifikasi berulang: pop-up berbeda dari verifikasi pertama,
        // tetap ditandai berhasil.
        assert!(is_success_text("Anda sudah terverifikasi"));
        assert!(is_success_text("Peserta sudah melakukan verifikasi wajah"));
        assert!(is_success_text("Sudah pernah verifikasi sebelumnya"));
        assert!(is_success_text("Telah berhasil diverifikasi"));
        // Pop-up verifikasi berulang Frista yang sebenarnya:
        assert!(is_success_text(
            "Peserta telah terdaftar hari ini.. Silahkan coba lagi atau gunakan validasi biometrik lainnya"
        ));
        assert!(!is_success_text("Belum terdaftar"));
        assert!(!is_success_text("Belum terverifikasi"));
        assert!(!is_success_text("Sudah gagal verifikasi"));
        assert!(is_failure_text(
            "Verifikasi wajah gagal. Foto tidak sesuai. Silahkan coba lagi atau gunakan validasi biometrik lainnya"
        ));
        assert!(!is_success_text(
            "Verifikasi wajah gagal. Foto tidak sesuai. Silahkan coba lagi atau gunakan validasi biometrik lainnya"
        ));
        assert!(!is_failure_text("Pencarian berhasil, wajah cocok"));
    }

    #[test]
    fn ambil_active_requires_white_text_and_blue_box() {
        assert!(is_blue_pixel(0, 0, 255));
        assert!(!is_blue_pixel(52, 116, 235));
        assert!(!is_blue_pixel(255, 255, 255));
        // Teks putih saja (kamera pause) tidak cukup; kotak biru saja
        // tanpa tombol aktif juga tidak cukup.
        assert!(is_ambil_active(80, 400));
        assert!(is_ambil_active(40, 25));
        assert!(!is_ambil_active(80, 0));
        assert!(!is_ambil_active(0, 400));
        assert!(!is_ambil_active(39, 400));
    }

    #[test]
    fn processing_button_background_is_red() {
        // Tombol "Batal" (proses berjalan) berlatar merah terang.
        assert!(is_red_pixel(230, 20, 20));
        assert!(!is_red_pixel(52, 116, 235));
        assert!(!is_red_pixel(255, 255, 255));
    }

    #[test]
    fn clamp_moves_partly_offscreen_window_back_on_screen() {
        // Jendela 1206x549 di monitor potret 1080x1920 (x=1920): harus digeser.
        assert_eq!(
            clamped_origin(1926, -109, 1206, 549, 0, -421, 3000, 2362),
            (1794, -109)
        );
        // Jendela yang sudah sepenuhnya terlihat tidak diubah.
        assert_eq!(
            clamped_origin(100, 100, 800, 600, 0, 0, 1920, 1080),
            (100, 100)
        );
    }
}

#[cfg(windows)]
mod imp {
    use super::{
        Result, clamped_origin, err, is_ambil_active, is_blue_pixel, is_entry_candidate,
        is_failure_text, is_green_pixel, is_red_pixel, is_success_text, is_white_pixel,
    };
    use std::thread::sleep;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{ClientToScreen, GetDC, GetPixel, ReleaseDC};
    use windows::Win32::System::Threading::{
        AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId, OpenProcess,
        PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetFocus, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, IsWindowEnabled, KEYBD_EVENT_FLAGS,
        KEYBDINPUT, MOUSE_EVENT_FLAGS, MOUSEINPUT, SendInput, VIRTUAL_KEY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, EnumWindows, GWL_STYLE, GetClassNameW, GetCursorPos, GetForegroundWindow,
        GetParent, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextW,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, SM_CXVIRTUALSCREEN,
        SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_HIDE, SW_RESTORE, SW_SHOW,
        SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetCursorPos,
        SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, WindowFromPoint,
    };
    use windows::core::{BOOL, PWSTR};

    #[derive(Clone, Copy)]
    struct EmbedState {
        style: isize,
        rect: (i32, i32, i32, i32),
    }

    static EMBED_STATE: std::sync::Mutex<Option<EmbedState>> = std::sync::Mutex::new(None);

    const KEY_DELAY: Duration = Duration::from_millis(35);
    const AFTER_CLICK_DELAY: Duration = Duration::from_millis(180);

    #[derive(Clone, Copy)]
    struct RawWindow {
        hwnd: windows::Win32::Foundation::HWND,
        rect: RECT,
    }

    impl RawWindow {
        fn width(&self) -> i32 {
            self.rect.right - self.rect.left
        }
        fn height(&self) -> i32 {
            self.rect.bottom - self.rect.top
        }
    }

    fn same_window(
        a: windows::Win32::Foundation::HWND,
        b: windows::Win32::Foundation::HWND,
    ) -> bool {
        a.0 == b.0
    }

    unsafe extern "system" fn collect_proc(
        hwnd: windows::Win32::Foundation::HWND,
        lparam: LPARAM,
    ) -> BOOL {
        // SAFETY: pemanggil memasok pointer ke Vec<HWND> yang hidup selama enumerasi.
        unsafe {
            let out = &mut *(lparam.0 as *mut Vec<windows::Win32::Foundation::HWND>);
            out.push(hwnd);
        }
        BOOL(1)
    }

    fn window_rect(hwnd: windows::Win32::Foundation::HWND) -> Option<RECT> {
        let mut rect = RECT::default();
        // SAFETY: rect adalah variabel lokal yang valid untuk panggilan ini.
        unsafe { GetWindowRect(hwnd, &raw mut rect).ok()? };
        Some(rect)
    }

    fn class_name(hwnd: windows::Win32::Foundation::HWND) -> String {
        let mut buf = vec![0u16; 256];
        // SAFETY: buf valid, panjang sesuai kapasitasnya.
        let len = unsafe { GetClassNameW(hwnd, &mut buf) };
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..usize::try_from(len).unwrap_or(0)])
    }

    fn window_text(hwnd: windows::Win32::Foundation::HWND) -> String {
        let mut buf = vec![0u16; 512];
        // SAFETY: buf valid, panjang sesuai kapasitasnya.
        let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..usize::try_from(len).unwrap_or(0)])
    }

    fn process_id(hwnd: windows::Win32::Foundation::HWND) -> Option<u32> {
        let mut pid = 0u32;
        // SAFETY: pid adalah variabel lokal yang valid.
        unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
        (pid != 0).then_some(pid)
    }

    fn process_thread_id(hwnd: windows::Win32::Foundation::HWND) -> u32 {
        let mut pid = 0u32;
        // SAFETY: pid adalah variabel lokal yang valid.
        unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) }
    }

    fn exe_name(pid: u32) -> Option<String> {
        // SAFETY: pid berasal dari jendela yang ditemukan; handle ditutup setelah dipakai.
        unsafe {
            let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = vec![0u16; 1024];
            let mut size = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let result = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &raw mut size,
            );
            let _ = CloseHandle(handle);
            result.ok()?;
            let path = String::from_utf16_lossy(&buf[..size as usize]);
            path.rsplit(['\\', '/'])
                .next()
                .map(std::borrow::ToOwned::to_owned)
        }
    }

    fn top_level_windows() -> Vec<windows::Win32::Foundation::HWND> {
        let mut out = Vec::new();
        // SAFETY: out hidup selama EnumWindows; callback hanya menambahkan HWND.
        unsafe {
            let _ = EnumWindows(Some(collect_proc), LPARAM(&raw mut out as isize));
        }
        out
    }

    fn child_windows(
        parent: windows::Win32::Foundation::HWND,
    ) -> Vec<windows::Win32::Foundation::HWND> {
        let mut out = Vec::new();
        // SAFETY: out hidup selama EnumChildWindows; callback hanya menambahkan HWND.
        unsafe {
            let _ = EnumChildWindows(
                Some(parent),
                Some(collect_proc),
                LPARAM(&raw mut out as isize),
            );
        }
        out
    }

    fn visible_raw(hwnd: windows::Win32::Foundation::HWND) -> Option<RawWindow> {
        // SAFETY: panggilan IsWindowVisible/GetWindowRect pada HWND hasil enumerasi.
        if !unsafe { IsWindowVisible(hwnd).as_bool() } {
            return None;
        }
        Some(RawWindow {
            hwnd,
            rect: window_rect(hwnd)?,
        })
    }

    fn find_frista_window() -> Result<(windows::Win32::Foundation::HWND, u32)> {
        let mut matches = Vec::new();
        // Frista yang sebelumnya di-embed lalu disembunyikan tetap
        // dikenali agar tidak terduplikasi saat dibuka dari APM lagi.
        let allow_hidden = EMBED_STATE.lock().is_ok_and(|state| state.is_some());
        for hwnd in top_level_windows() {
            if !allow_hidden && !unsafe { IsWindowVisible(hwnd).as_bool() } {
                continue;
            }
            if class_name(hwnd) != "TkTopLevel" {
                continue;
            }
            if !window_text(hwnd).contains("Frista") {
                continue;
            }
            let Some(pid) = process_id(hwnd) else {
                continue;
            };
            let is_frista_exe =
                exe_name(pid).is_some_and(|name| name.eq_ignore_ascii_case("frista.exe"));
            if !is_frista_exe {
                continue;
            }
            matches.push((hwnd, pid));
        }
        match matches.len() {
            1 => Ok(matches[0]),
            0 => Err(err(
                "Jendela Frista (frista.exe) tidak ditemukan atau belum login. Buka dan login Frista terlebih dahulu, lalu coba lagi.",
            )),
            _ => Err(err(
                "Ditemukan lebih dari satu jendela Frista; pengisian dibatalkan agar tidak salah sasaran.",
            )),
        }
    }

    fn find_entry_and_button(
        main: windows::Win32::Foundation::HWND,
    ) -> Result<(RawWindow, RawWindow)> {
        let main_rect =
            window_rect(main).ok_or_else(|| err("Tidak dapat membaca posisi jendela Frista."))?;
        let main_width = main_rect.right - main_rect.left;
        let children: Vec<RawWindow> = child_windows(main)
            .into_iter()
            .filter_map(visible_raw)
            .filter(|w| unsafe { IsWindowEnabled(w.hwnd).as_bool() })
            .collect();

        let candidates: Vec<RawWindow> = children
            .iter()
            .filter(|w| is_entry_candidate(&class_name(w.hwnd), w.width(), w.height(), main_width))
            .copied()
            .collect();
        if candidates.len() != 1 {
            return Err(err(format!(
                "Kolom No. BPJS di Frista tidak ditemukan secara unik (ditemukan {} kandidat); pengisian dibatalkan. Pastikan Frista sudah login dan berada di layar pengisian No. BPJS.",
                candidates.len()
            )));
        }
        let entry = candidates[0];

        // Pengaman tambahan: harus ada tombol yang terlihat di bawah kolom.
        // Tombol teratas pada slot tersebut yang dikembalikan: "Ambil Foto"
        // sebelum pengambilan, "Cari" sesudahnya (keduanya bergantian di
        // slot yang sama; "Batal" dapat terlihat bersamaan di slot bawah).
        let mut buttons: Vec<RawWindow> = children
            .iter()
            .filter(|w| {
                class_name(w.hwnd) == "Button"
                    && w.rect.top >= entry.rect.bottom
                    && w.rect.left >= entry.rect.left - 8
            })
            .copied()
            .collect();
        buttons.sort_by_key(|w| w.rect.top);
        if buttons.is_empty() {
            return Err(err(
                "Tombol di bawah kolom tidak ditemukan; tampilan Frista tidak dikenali sebagai layar pengisian No. BPJS. Pengisian dibatalkan.",
            ));
        }
        Ok((entry, buttons[0]))
    }

    fn ensure_main_on_screen(main: windows::Win32::Foundation::HWND) -> Result<()> {
        let rect =
            window_rect(main).ok_or_else(|| err("Tidak dapat membaca posisi jendela Frista."))?;
        // SAFETY: konstanta metrik layar virtual adalah indeks yang valid.
        let (vx, vy, vw, vh) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_YVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
                GetSystemMetrics(SM_CYVIRTUALSCREEN),
            )
        };
        let (nx, ny) = clamped_origin(
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            vx,
            vy,
            vw,
            vh,
        );
        if (nx, ny) != (rect.left, rect.top) {
            // SAFETY: semua argumen adalah nilai valid; ukuran tidak diubah.
            unsafe {
                let _ = SetWindowPos(
                    main,
                    None,
                    nx,
                    ny,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_SHOWWINDOW,
                );
            }
        }
        Ok(())
    }

    fn mouse_input(dx: i32, dy: i32, flags: u32) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: 0,
                    dwFlags: MOUSE_EVENT_FLAGS(flags),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn key_input(vk: u16, flags: u32) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(flags),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn send(inputs: &[INPUT]) -> Result<()> {
        // SAFETY: inputs adalah array valid dengan ukuran struktur yang benar.
        let sent = unsafe {
            SendInput(
                inputs,
                i32::try_from(size_of::<INPUT>()).unwrap_or(i32::MAX),
            )
        };
        if sent as usize != inputs.len() {
            return Err(err(
                "Input keyboard/mouse ditolak Windows; pengisian dibatalkan.",
            ));
        }
        Ok(())
    }

    const MOUSE_LEFTDOWN: u32 = 0x0002;
    const MOUSE_LEFTUP: u32 = 0x0004;

    fn click_at(x: i32, y: i32) -> Result<()> {
        // Sengaja tidak memakai MOUSEEVENTF_ABSOLUTE: pada konfigurasi
        // multi-monitor di mesin ini koordinat absolut SendInput
        // terpetakan ke monitor primer saja (terverifikasi langsung),
        // sehingga klik bisa meleset dari jendela Frista di monitor lain.
        // SetCursorPos memakai ruang koordinat yang sama dengan
        // GetWindowRect, lalu tombol ditekan di posisi kursor saat itu.
        // SAFETY: x/y adalah koordinat titik di layar virtual.
        if unsafe { SetCursorPos(x, y) }.is_err() {
            return Err(err("Tidak dapat memindahkan kursor ke kolom Frista."));
        }
        sleep(Duration::from_millis(50));
        send(&[
            mouse_input(0, 0, MOUSE_LEFTDOWN),
            mouse_input(0, 0, MOUSE_LEFTUP),
        ])
    }

    /// Membawa jendela Frista ke depan. `SetForegroundWindow` biasa ditolak
    /// bila proses pemanggil bukan proses foreground, jadi thread pemanggil
    /// ditempelkan sementara ke thread foreground (`AttachThreadInput`) —
    /// teknik standar untuk aktivasi jendela dari proses latar belakang.
    fn bring_to_foreground(main: windows::Win32::Foundation::HWND) {
        // SAFETY: semua HWND/thread id berasal dari panggilan Win32 yang valid;
        // penempelan input selalu dilepas kembali.
        unsafe {
            let _ = SetForegroundWindow(main);
            let foreground = GetForegroundWindow();
            let foreground_thread = process_thread_id(foreground);
            let current = GetCurrentThreadId();
            if foreground_thread != 0
                && foreground_thread != current
                && AttachThreadInput(current, foreground_thread, true).as_bool()
            {
                let _ = SetForegroundWindow(main);
                let _ = AttachThreadInput(current, foreground_thread, false);
            }
        }
        sleep(Duration::from_millis(60));
    }

    fn focused_window_of_thread(thread_id: u32) -> Option<windows::Win32::Foundation::HWND> {
        // SAFETY: AttachThreadInput dipasangkan true/false pada thread yang sama.
        unsafe {
            let current = GetCurrentThreadId();
            if !AttachThreadInput(current, thread_id, true).as_bool() {
                return None;
            }
            let focused = GetFocus();
            let _ = AttachThreadInput(current, thread_id, false);
            if focused.0.is_null() {
                None
            } else {
                Some(focused)
            }
        }
    }

    pub fn fill(number: &str) -> Result<()> {
        let (main, pid) = find_frista_window()?;

        if unsafe { IsIconic(main).as_bool() } {
            // SAFETY: main adalah jendela Frista valid hasil pencarian.
            unsafe {
                let _ = ShowWindow(main, SW_RESTORE);
            }
        }
        if !unsafe { IsWindowVisible(main).as_bool() } {
            // Frista tersembunyi setelah embed sesi APM sebelumnya.
            // SAFETY: main adalah jendela Frista valid hasil pencarian.
            unsafe {
                let _ = ShowWindow(main, SW_SHOW);
            }
        }
        ensure_main_on_screen(main)?;
        bring_to_foreground(main);

        let (entry, _button) = find_entry_and_button(main)?;
        let center_x = (entry.rect.left + entry.rect.right) / 2;
        let center_y = (entry.rect.top + entry.rect.bottom) / 2;

        let mut cursor = POINT::default();
        // SAFETY: cursor adalah variabel lokal yang valid.
        let has_cursor = unsafe { GetCursorPos(&raw mut cursor).is_ok() };

        let result = (|| -> Result<()> {
            // Titik klik harus benar-benar berada di atas kolom Frista
            // (bukan tertutup jendela lain / layar kunci).
            // SAFETY: koordinat titik berasal dari rect kolom hasil enumerasi.
            let topmost = unsafe {
                WindowFromPoint(POINT {
                    x: center_x,
                    y: center_y,
                })
            };
            if !same_window(topmost, entry.hwnd) {
                return Err(err(
                    "Kolom No. BPJS Frista tidak berada di permukaan teratas layar (tertutup jendela lain atau layar kunci); pengisian dibatalkan sebelum mengetik.",
                ));
            }

            click_at(center_x, center_y)?;
            sleep(AFTER_CLICK_DELAY);

            let foreground_pid = process_id(unsafe { GetForegroundWindow() });
            if foreground_pid != Some(pid) {
                return Err(err(
                    "Frista tidak menjadi jendela aktif setelah klik kolom; pengisian dibatalkan sebelum mengetik.",
                ));
            }
            // Tk menempatkan fokus keyboard Windows pada wadah induk kolom
            // lalu meneruskan ketikan ke widget Entry secara internal —
            // terverifikasi langsung di Frista 3.0.1 (kolom BPJS: induk
            // langsung; bidang login: leluhur di atas induknya).
            let thread_id = process_thread_id(main);
            let focused = focused_window_of_thread(thread_id);
            let focus_ok = focused.is_some_and(|f| focus_matches_entry(f, entry.hwnd));
            if !focus_ok {
                return Err(err(
                    "Fokus keyboard tidak terverifikasi pada kolom No. BPJS Frista; pengisian dibatalkan sebelum mengetik.",
                ));
            }

            // Kolom dikosongkan lebih dulu (Ctrl+A, Backspace) agar hasil
            // pengisian selalu sama dengan nomor yang diberikan.
            send(&[
                key_input(0x11, 0),      // VK_CONTROL down
                key_input(0x41, 0),      // VK_A down
                key_input(0x41, 0x0002), // VK_A up (KEYEVENTF_KEYUP)
                key_input(0x11, 0x0002), // VK_CONTROL up
            ])?;
            sleep(KEY_DELAY);
            send(&[key_input(0x08, 0), key_input(0x08, 0x0002)])?; // Backspace
            sleep(KEY_DELAY);

            for digit in number.bytes() {
                let vk = u16::from(digit);
                send(&[key_input(vk, 0), key_input(vk, 0x0002)])?;
                sleep(KEY_DELAY);
            }
            // Fungsi ini sengaja berhenti di sini: tidak menekan Enter dan
            // tidak menekan tombol "Ambil Foto". Penekanan tombol hanya
            // dilakukan lewat fill_and_capture setelah tombol aktif.
            Ok(())
        })();

        if has_cursor {
            // SAFETY: koordinat cursor tersimpan adalah nilai yang valid.
            unsafe {
                let _ = SetCursorPos(cursor.x, cursor.y);
            }
        }
        result
    }

    /// Jumlah sampel piksel pada jendela yang memenuhi predikat
    /// (langkah `step` piksel; area kamera besar memakai langkah lebih
    /// besar agar polling tetap ringan).
    fn window_samples_where(
        hwnd: windows::Win32::Foundation::HWND,
        pred: impl Fn(u8, u8, u8) -> bool,
        step: i32,
    ) -> usize {
        let Some(rect) = window_rect(hwnd) else {
            return 0;
        };
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        if width <= 0 || height <= 0 {
            return 0;
        }
        // SAFETY: hwnd adalah jendela valid; DC dilepas setelah dipakai.
        unsafe {
            let hdc = GetDC(Some(hwnd));
            if hdc.is_invalid() {
                return 0;
            }
            let mut count = 0usize;
            let mut py = 0;
            while py < height {
                let mut px = 0;
                while px < width {
                    let raw = GetPixel(hdc, px, py).0;
                    // COLORREF tidak valid bernilai 0xFFFFFFFF.
                    if raw != 0xFFFF_FFFF {
                        let red = (raw & 0xFF) as u8;
                        let green = ((raw >> 8) & 0xFF) as u8;
                        let blue = ((raw >> 16) & 0xFF) as u8;
                        if pred(red, green, blue) {
                            count += 1;
                        }
                    }
                    px += step;
                }
                py += step;
            }
            let _ = ReleaseDC(Some(hwnd), hdc);
            count
        }
    }

    fn button_white_samples(button: windows::Win32::Foundation::HWND) -> usize {
        window_samples_where(button, is_white_pixel, 3)
    }

    /// Jendela kamera Frista: Static terlihat terbesar pada layar BPJS.
    fn camera_window(main: windows::Win32::Foundation::HWND) -> Option<RawWindow> {
        child_windows(main)
            .into_iter()
            .filter_map(visible_raw)
            .filter(|w| class_name(w.hwnd) == "Static" && w.width() >= 400 && w.height() >= 300)
            .max_by_key(|w| w.width() * w.height())
    }

    fn button_is_active_now(main: windows::Win32::Foundation::HWND) -> Result<bool> {
        let (_entry, button) = find_entry_and_button(main)?;
        let white = button_white_samples(button.hwnd);
        let blue = camera_window(main).map_or(0, |camera| {
            window_samples_where(camera.hwnd, is_blue_pixel, 6)
        });
        Ok(is_ambil_active(white, blue))
    }

    pub fn ambil_foto_active() -> Result<bool> {
        let (main, _pid) = find_frista_window()?;
        button_is_active_now(main)
    }

    const CAPTURE_WAIT: Duration = Duration::from_secs(30);
    const CAPTURE_POLL: Duration = Duration::from_millis(120);

    fn click_visible_button(
        main: windows::Win32::Foundation::HWND,
        pid: u32,
        button: RawWindow,
        label: &str,
    ) -> Result<()> {
        let center_x = (button.rect.left + button.rect.right) / 2;
        let center_y = (button.rect.top + button.rect.bottom) / 2;
        let mut cursor = POINT::default();
        // SAFETY: cursor adalah variabel lokal yang valid.
        let has_cursor = unsafe { GetCursorPos(&raw mut cursor).is_ok() };
        let result = (|| -> Result<()> {
            bring_to_foreground(main);
            // Titik klik harus benar-benar berada di atas tombol Frista.
            // SAFETY: koordinat titik berasal dari rect tombol hasil enumerasi.
            let topmost = unsafe {
                WindowFromPoint(POINT {
                    x: center_x,
                    y: center_y,
                })
            };
            if !same_window(topmost, button.hwnd) {
                return Err(err(format!(
                    "Tombol {label} Frista tidak berada di permukaan teratas layar (tertutup jendela lain atau layar kunci); tombol tidak ditekan."
                )));
            }
            click_at(center_x, center_y)?;
            sleep(AFTER_CLICK_DELAY);
            let foreground_pid = process_id(unsafe { GetForegroundWindow() });
            if foreground_pid != Some(pid) {
                return Err(err(format!(
                    "Frista tidak menjadi jendela aktif setelah klik tombol {label}; hasil penekanan tidak terverifikasi."
                )));
            }
            Ok(())
        })();
        if has_cursor {
            // SAFETY: koordinat cursor tersimpan adalah nilai yang valid.
            unsafe {
                let _ = SetCursorPos(cursor.x, cursor.y);
            }
        }
        result
    }

    fn press_ambil_foto_when_active() -> Result<()> {
        let (main, pid) = find_frista_window()?;
        ensure_main_on_screen(main)?;
        bring_to_foreground(main);

        let deadline = Instant::now() + CAPTURE_WAIT;
        loop {
            if button_is_active_now(main)? {
                break;
            }
            if Instant::now() >= deadline {
                return Err(err(
                    "Tombol Ambil Foto tidak aktif (wajah belum terdeteksi dengan kotak biru) setelah menunggu; tombol tidak ditekan. Petugas dapat menekannya manual di Frista.",
                ));
            }
            sleep(CAPTURE_POLL);
        }

        let (_entry, button) = find_entry_and_button(main)?;
        click_visible_button(main, pid, button, "Ambil Foto")
    }

    // ---- Skema tahan-error pengisian + penekanan tombol ----
    //
    // Siklus Frista dapat terganggu oleh: jendela lain merebut foreground,
    // wajah belum terdeteksi, tombol berubah menjadi "Batal" (proses
    // berjalan), pop-up error Frista, atau Frista kembali ke layar login.
    // Siklus berikut menangani semua keadaan itu dan mengulang dari awal
    // (isi nomor lagi) sampai tombol "Ambil Foto" biru dapat ditekan dan
    // Frista berpindah ke layar hasil — dibatasi waktu total dan jumlah
    // penekanan agar tidak mengulang tanpa henti.

    const RESILIENT_TOTAL: Duration = Duration::from_secs(180);
    const RESILIENT_MAX_PRESSES: u32 = 3;
    const PROCESSING_RED_MIN: usize = 500;

    fn button_red_samples(button: windows::Win32::Foundation::HWND) -> usize {
        window_samples_where(button, is_red_pixel, 3)
    }

    fn is_processing_button(main: windows::Win32::Foundation::HWND) -> bool {
        match find_entry_and_button(main) {
            Ok((_entry, button)) => button_red_samples(button.hwnd) >= PROCESSING_RED_MIN,
            Err(_) => false,
        }
    }

    /// Tutup pop-up dialog (#32770) milik Frista dengan tombol OK-nya.
    /// Mengembalikan jumlah dialog yang ditutup dan gabungan teks
    /// judul/pesannya (hanya untuk klasifikasi sukses/gagal di memori;
    /// tidak dicatat ke log atau disk).
    fn dismiss_frista_dialogs(pid: u32) -> (usize, String) {
        let mut dismissed = 0usize;
        let mut texts = String::new();
        for top in top_level_windows() {
            if process_id(top) != Some(pid) || class_name(top) != "#32770" {
                continue;
            }
            if !unsafe { IsWindowVisible(top).as_bool() } {
                continue;
            }
            texts.push_str(&window_text(top).to_lowercase());
            texts.push(' ');
            for child in child_windows(top) {
                if class_name(child) == "Static" {
                    texts.push_str(&window_text(child).to_lowercase());
                    texts.push(' ');
                }
            }
            let ok_buttons: Vec<RawWindow> = child_windows(top)
                .into_iter()
                .filter(|h| class_name(*h) == "Button" && window_text(*h) == "OK")
                .filter_map(visible_raw)
                .collect();
            let Some(ok) = ok_buttons.first() else {
                continue;
            };
            let center_x = (ok.rect.left + ok.rect.right) / 2;
            let center_y = (ok.rect.top + ok.rect.bottom) / 2;
            // SAFETY: koordinat titik berasal dari rect tombol hasil enumerasi.
            let topmost = unsafe {
                WindowFromPoint(POINT {
                    x: center_x,
                    y: center_y,
                })
            };
            if !same_window(topmost, ok.hwnd) {
                continue;
            }
            if click_at(center_x, center_y).is_ok() {
                dismissed += 1;
                sleep(Duration::from_millis(400));
            }
        }
        (dismissed, texts)
    }

    fn wait_until_not_processing(main: windows::Win32::Foundation::HWND, pid: u32, max: Duration) {
        let deadline = Instant::now() + max;
        loop {
            dismiss_frista_dialogs(pid);
            if !is_processing_button(main) || Instant::now() >= deadline {
                return;
            }
            sleep(Duration::from_millis(200));
        }
    }

    enum CaptureOutcome {
        /// Dialog positif yang dikenali sebagai hasil verifikasi.
        Verified,
        /// Dialog menyatakan bahwa verifikasi ditolak.
        Rejected,
        /// Siklus kembali ke awal (pop-up error atau reset) — ulangi.
        Retry,
    }

    fn wait_for_capture_outcome(progress: &mut dyn FnMut(&str)) -> CaptureOutcome {
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut seen_processing = false;
        loop {
            let Ok((main, pid)) = find_frista_window() else {
                return CaptureOutcome::Retry;
            };
            let (dismissed, dialog_texts) = dismiss_frista_dialogs(pid);
            if dismissed > 0 {
                progress(&dialog_progress_message(&dialog_texts));
            }
            if dismissed > 0 && is_success_text(&dialog_texts) {
                return CaptureOutcome::Verified;
            }
            if dismissed > 0 && is_failure_text(&dialog_texts) {
                return CaptureOutcome::Rejected;
            }
            if find_entry_and_button(main).is_err() {
                // Perubahan layar saja tidak cukup untuk menyatakan sukses.
                return CaptureOutcome::Retry;
            }
            let processing = is_processing_button(main);
            if processing {
                seen_processing = true;
            }
            if dismissed > 0 && !processing {
                // Pop-up selesai ditutup dan siklus kembali ke awal;
                // beri Frista sesaat untuk berpindah layar bila berhasil.
                sleep(Duration::from_millis(800));
                let Ok((main2, _)) = find_frista_window() else {
                    return CaptureOutcome::Retry;
                };
                if find_entry_and_button(main2).is_err() {
                    return CaptureOutcome::Retry;
                }
                return CaptureOutcome::Retry;
            }
            if seen_processing && !processing {
                return CaptureOutcome::Retry;
            }
            if Instant::now() >= deadline {
                return CaptureOutcome::Retry;
            }
            sleep(Duration::from_millis(200));
        }
    }

    const CARI_GREEN_MIN: usize = 500;

    fn button_green_samples(button: windows::Win32::Foundation::HWND) -> usize {
        window_samples_where(button, is_green_pixel, 3)
    }

    fn is_cari_visible(main: windows::Win32::Foundation::HWND) -> bool {
        match find_entry_and_button(main) {
            Ok((_entry, button)) => button_green_samples(button.hwnd) >= CARI_GREEN_MIN,
            Err(_) => false,
        }
    }

    fn visible_button_count(main: windows::Win32::Foundation::HWND) -> usize {
        child_windows(main)
            .into_iter()
            .filter_map(visible_raw)
            .filter(|w| class_name(w.hwnd) == "Button")
            .count()
    }

    enum CariOutcome {
        Pressed,
        Verified,
        Rejected,
        Retry,
    }

    /// Setelah "Ambil Foto" ditekan, Frista menampilkan tombol hijau
    /// "Cari" (bersama "Batal"); tombol itulah yang menjalankan pencarian
    /// verifikasi. Tunggu tombol tersebut muncul lalu tekan dengan
    /// verifikasi titik-klik yang sama.
    fn dialog_progress_message(texts: &str) -> String {
        let trimmed: String = texts.split_whitespace().collect::<Vec<_>>().join(" ");
        let short: String = trimmed.chars().take(140).collect();
        format!("Pesan Frista: {short}")
    }

    fn press_cari_and_wait_outcome(progress: &mut dyn FnMut(&str)) -> Result<CariOutcome> {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let Ok((main, pid)) = find_frista_window() else {
                return Ok(CariOutcome::Retry);
            };
            let (dismissed, dialog_texts) = dismiss_frista_dialogs(pid);
            if dismissed > 0 {
                progress(&dialog_progress_message(&dialog_texts));
                return Ok(if is_success_text(&dialog_texts) {
                    CariOutcome::Verified
                } else if is_failure_text(&dialog_texts) {
                    CariOutcome::Rejected
                } else {
                    CariOutcome::Retry
                });
            }
            let Ok((_entry, button)) = find_entry_and_button(main) else {
                return Ok(CariOutcome::Retry);
            };
            if button_green_samples(button.hwnd) >= CARI_GREEN_MIN {
                click_visible_button(main, pid, button, "Cari")?;
                return Ok(CariOutcome::Pressed);
            }
            if is_processing_button(main) {
                // Hanya "Batal" yang terlihat: pengambilan masih berjalan.
            } else if visible_button_count(main) <= 1 {
                // Kembali ke keadaan "Ambil Foto" saja: siklus ter-reset.
                return Ok(CariOutcome::Retry);
            }
            if Instant::now() >= deadline {
                return Ok(CariOutcome::Retry);
            }
            sleep(CAPTURE_POLL);
        }
    }

    /// Setelah "Cari" ditekan: true hanya bila ada dialog sukses yang dikenali.
    fn outcome_after_press(presses: u32, progress: &mut dyn FnMut(&str)) -> Result<bool> {
        match wait_for_capture_outcome(progress) {
            CaptureOutcome::Verified => Ok(true),
            CaptureOutcome::Rejected => Err(err(
                "Frista menyatakan verifikasi wajah gagal. Silakan coba kembali atau minta bantuan petugas.",
            )),
            CaptureOutcome::Retry => {
                if presses >= RESILIENT_MAX_PRESSES {
                    Err(err(
                        "Pencocokan wajah berulang kali kembali ke layar awal tanpa mencapai layar hasil; petugas perlu menangani secara manual di Frista.",
                    ))
                } else {
                    Ok(false)
                }
            }
        }
    }

    #[allow(clippy::too_many_lines)]
    pub fn fill_and_capture(number: &str, progress: &mut dyn FnMut(&str)) -> Result<()> {
        let deadline = Instant::now() + RESILIENT_TOTAL;
        let mut presses = 0u32;
        let mut login_attempts = 0u32;
        let mut last_error: Option<String> = None;
        loop {
            if Instant::now() >= deadline {
                return Err(err(last_error.unwrap_or_else(|| {
                    "Batas waktu otomatisasi Frista tercapai; tombol Ambil Foto tidak berhasil ditekan. Petugas dapat melanjutkan secara manual."
                        .to_owned()
                })));
            }

            let (main, pid) = match ensure_frista_window() {
                Ok(found) => found,
                Err(e) => {
                    last_error = Some(e.to_string());
                    sleep(Duration::from_secs(1));
                    continue;
                }
            };
            dismiss_frista_dialogs(pid);
            progress("Memeriksa Frista...");

            if is_login_screen(main) {
                // Kredensial tidak ditemukan adalah kesalahan konfigurasi
                // fatal: berhenti segera dengan pesan jelas, jangan
                // mengulang percobaan login sampai batas waktu habis.
                let (mut username, mut password) = super::load_frista_credentials()?;
                progress("Login ke Frista...");
                let login_result = open_and_login(&username, &password);
                unsafe { username.as_mut_vec() }.fill(0);
                unsafe { password.as_mut_vec() }.fill(0);
                match login_result {
                    Ok(()) => continue,
                    Err(e) => {
                        login_attempts += 1;
                        if login_attempts >= 2 {
                            return Err(e);
                        }
                        last_error = Some(e.to_string());
                        sleep(Duration::from_secs(1));
                        continue;
                    }
                }
            }

            if is_processing_button(main) {
                progress("Frista sedang memproses, mohon tunggu...");
                wait_until_not_processing(main, pid, Duration::from_secs(60));
                continue;
            }

            // Siklus sebelumnya sudah menekan "Ambil Foto" (atau Frista
            // sedang menunggu "Cari" sejak awal): langsung tekan "Cari".
            if is_cari_visible(main) {
                presses += 1;
                progress("Mencari data kepesertaan Anda...");
                match press_cari_and_wait_outcome(progress) {
                    Ok(CariOutcome::Pressed) => {
                        progress("Memverifikasi wajah Anda...");
                        if outcome_after_press(presses, progress)? {
                            return Ok(());
                        }
                    }
                    Ok(CariOutcome::Verified) => return Ok(()),
                    Ok(CariOutcome::Rejected) => {
                        return Err(err(
                            "Frista menyatakan verifikasi wajah gagal. Silakan coba kembali atau minta bantuan petugas.",
                        ));
                    }
                    Ok(CariOutcome::Retry) => {
                        if presses >= RESILIENT_MAX_PRESSES {
                            return Err(err(
                                "Pencocokan wajah berulang kali kembali ke layar awal tanpa mencapai layar hasil; petugas perlu menangani secara manual di Frista.",
                            ));
                        }
                    }
                    Err(e) => {
                        last_error = Some(e.to_string());
                        sleep(Duration::from_secs(1));
                    }
                }
                continue;
            }

            progress("Mengisi No. BPJS/NIK di Frista...");
            if let Err(e) = fill(number) {
                last_error = Some(e.to_string());
                sleep(Duration::from_secs(1));
                continue;
            }

            progress("Tahan posisi wajah Anda di depan kamera sampai kotak biru muncul...");
            match press_ambil_foto_when_active() {
                Ok(()) => {
                    presses += 1;
                    progress("Foto diambil, sedang mencari data kepesertaan Anda...");
                    match press_cari_and_wait_outcome(progress) {
                        Ok(CariOutcome::Pressed) => {
                            progress("Memverifikasi wajah Anda...");
                            if outcome_after_press(presses, progress)? {
                                return Ok(());
                            }
                        }
                        Ok(CariOutcome::Verified) => return Ok(()),
                        Ok(CariOutcome::Rejected) => {
                            return Err(err(
                                "Frista menyatakan verifikasi wajah gagal. Silakan coba kembali atau minta bantuan petugas.",
                            ));
                        }
                        Ok(CariOutcome::Retry) => {
                            if presses >= RESILIENT_MAX_PRESSES {
                                return Err(err(
                                    "Pencocokan wajah berulang kali kembali ke layar awal tanpa mencapai layar hasil; petugas perlu menangani secara manual di Frista.",
                                ));
                            }
                        }
                        Err(e) => {
                            last_error = Some(e.to_string());
                        }
                    }
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                    if let Ok((_main, pid2)) = find_frista_window() {
                        dismiss_frista_dialogs(pid2);
                    }
                    sleep(Duration::from_secs(1));
                }
            }
        }
    }

    // ---- Embedding Frista ke dalam jendela APM ----
    //
    // Frista tetap jendela top-level (menjadi child jendela egui terbukti
    // merusak fokus keyboard Tk lintas thread), tetapi ditambatkan
    // persis menutupi area khusus di dalam jendela APM dengan caption
    // dilepas, sehingga tampil sebagai satu kesatuan aplikasi.

    fn find_apm_window() -> Result<windows::Win32::Foundation::HWND> {
        let pid = unsafe { GetCurrentProcessId() };
        for hwnd in top_level_windows() {
            if process_id(hwnd) != Some(pid) {
                continue;
            }
            if !unsafe { IsWindowVisible(hwnd).as_bool() } {
                continue;
            }
            let title = window_text(hwnd);
            if title.contains(&super::apm_window_title())
                || title.contains("Anjungan Pendaftaran Mandiri (APM)")
                || title.contains("APM - Pendaftaran Mandiri")
            {
                return Ok(hwnd);
            }
        }
        Err(err("Jendela APM tidak ditemukan."))
    }

    pub fn force_light_title_bar() -> bool {
        let Ok(apm) = find_apm_window() else {
            return false;
        };
        let dark = BOOL(0);
        // SAFETY: dark adalah BOOL valid yang hidup selama panggilan.
        unsafe {
            DwmSetWindowAttribute(
                apm,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&raw const dark).cast::<std::ffi::c_void>(),
                u32::try_from(std::mem::size_of::<BOOL>()).unwrap_or(4),
            )
            .is_ok()
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    pub fn position_over_apm_area(
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        pixels_per_point: f32,
    ) -> Result<()> {
        const WS_POPUP: isize = 0x8000_0000_isize;
        const WS_CAPTION: isize = 0x00C0_0000;
        const WS_THICKFRAME: isize = 0x0004_0000;
        const WS_BORDER: isize = 0x0080_0000;
        const WS_SYSMENU: isize = 0x0008_0000;
        const WS_MINIMIZEBOX: isize = 0x0002_0000;
        const WS_MAXIMIZEBOX: isize = 0x0001_0000;
        const WS_VISIBLE: isize = 0x1000_0000;
        const WS_CLIPCHILDREN: isize = 0x0200_0000;
        const WS_CLIPSIBLINGS: isize = 0x0400_0000;
        let apm = find_apm_window()?;
        let (main, _pid) = find_frista_window()?;
        let mut client_origin = POINT { x: 0, y: 0 };
        // SAFETY: client_origin adalah variabel lokal yang valid.
        if !unsafe { ClientToScreen(apm, &raw mut client_origin).as_bool() } {
            return Err(err("Tidak dapat membaca posisi jendela APM."));
        }
        let x = client_origin.x + (min_x * pixels_per_point) as i32;
        let y = client_origin.y + (min_y * pixels_per_point) as i32;
        let w = ((max_x - min_x) * pixels_per_point) as i32;
        let h = ((max_y - min_y) * pixels_per_point) as i32;
        if w <= 0 || h <= 0 {
            return Err(err("Area embed Frista tidak valid."));
        }

        let mut guard = EMBED_STATE
            .lock()
            .map_err(|_| err("Kunci state embed Frista gagal."))?;
        if guard.is_none() {
            // SAFETY: main adalah jendela Frista valid hasil pencarian.
            let style = unsafe { GetWindowLongPtrW(main, GWL_STYLE) };
            let rect = window_rect(main)
                .ok_or_else(|| err("Tidak dapat membaca posisi jendela Frista."))?;
            *guard = Some(EmbedState {
                style,
                rect: (rect.left, rect.top, rect.right, rect.bottom),
            });
        }
        let saved_style = guard.as_ref().map_or(0, |state| state.style);
        let overlay_style = (saved_style
            & !(WS_CAPTION
                | WS_THICKFRAME
                | WS_BORDER
                | WS_SYSMENU
                | WS_MINIMIZEBOX
                | WS_MAXIMIZEBOX))
            | WS_POPUP
            | WS_VISIBLE
            | WS_CLIPCHILDREN
            | WS_CLIPSIBLINGS;
        // SAFETY: main adalah jendela valid; gaya disimpan untuk dipulihkan.
        let current_style = unsafe { GetWindowLongPtrW(main, GWL_STYLE) };
        if current_style != overlay_style {
            unsafe {
                let _ = SetWindowLongPtrW(main, GWL_STYLE, overlay_style);
            }
        }
        let current_rect = window_rect(main);
        let desired = (x, y, x + w, y + h);
        let flags = match current_rect {
            Some(rect)
                if (rect.left, rect.top, rect.right, rect.bottom) == desired
                    && current_style == overlay_style =>
            {
                SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE
            }
            _ => SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        };
        // SAFETY: semua argumen adalah nilai valid; HWND_TOP lewat None.
        unsafe {
            let _ = SetWindowPos(main, None, x, y, w, h, flags);
        }
        Ok(())
    }

    pub fn unembed_and_hide() -> Result<()> {
        let (main, _pid) = find_frista_window()?;
        // State dipertahankan (bukan diambil) agar Frista tersembunyi
        // tetap dikenali pada sesi embed berikutnya.
        let saved = {
            let guard = EMBED_STATE
                .lock()
                .map_err(|_| err("Kunci state embed Frista gagal."))?;
            *guard
        };
        if let Some(state) = saved {
            // SAFETY: main adalah jendela valid; gaya/rect tersimpan valid.
            unsafe {
                let _ = SetWindowLongPtrW(main, GWL_STYLE, state.style);
                let _ = SetWindowPos(
                    main,
                    None,
                    state.rect.0,
                    state.rect.1,
                    state.rect.2 - state.rect.0,
                    state.rect.3 - state.rect.1,
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
        }
        // SAFETY: main adalah jendela valid hasil pencarian.
        unsafe {
            let _ = ShowWindow(main, SW_HIDE);
        }
        Ok(())
    }

    // ---- Login Frista ----

    const DEFAULT_FRISTA_EXE: &str =
        r"D:\master-software\BPJS FINGER PRINT\frista.v.3.0.1\frista.exe";

    fn ensure_frista_window() -> Result<(windows::Win32::Foundation::HWND, u32)> {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        if let Ok(found) = find_frista_window() {
            return Ok(found);
        }
        let exe = std::env::var_os("FRISTA_EXE_PATH").map_or_else(
            || std::path::PathBuf::from(DEFAULT_FRISTA_EXE),
            std::path::PathBuf::from,
        );
        // Lepaskan Frista sepenuhnya dari proses ini: stdin/stdout/stderr
        // ke null dan tanpa konsol. Tanpa ini Frista (Python/PyInstaller)
        // mati sesaat setelah proses pemanggil berakhir karena broken pipe
        // pada stdout yang diwariskan.
        std::process::Command::new(&exe)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(DETACHED_PROCESS)
            .spawn()
            .map_err(|_| {
                err("Gagal membuka aplikasi Frista (frista.exe tidak dapat dijalankan).")
            })?;
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            if let Ok(found) = find_frista_window() {
                return Ok(found);
            }
            if Instant::now() >= deadline {
                return Err(err(
                    "Jendela Frista tidak muncul setelah dibuka; periksa instalasi Frista lalu coba lagi secara manual.",
                ));
            }
            sleep(Duration::from_millis(200));
        }
    }

    fn is_login_screen(main: windows::Win32::Foundation::HWND) -> bool {
        window_text(main).contains("Login Frista")
    }

    fn find_login_fields(
        main: windows::Win32::Foundation::HWND,
    ) -> Result<(RawWindow, RawWindow, RawWindow)> {
        let children: Vec<RawWindow> = child_windows(main)
            .into_iter()
            .filter_map(visible_raw)
            .filter(|w| unsafe { IsWindowEnabled(w.hwnd).as_bool() })
            .collect();
        // Teramati di layar login Frista 3.0.1: dua TkChild 244x28 bertumpuk
        // dengan tepi kiri sama — atas Username, bawah Password.
        let mut entries: Vec<RawWindow> = children
            .iter()
            .filter(|w| {
                class_name(w.hwnd) == "TkChild"
                    && (150..=350).contains(&w.width())
                    && (20..=40).contains(&w.height())
            })
            .copied()
            .collect();
        entries.sort_by_key(|w| w.rect.top);
        if entries.len() != 2 || entries[0].rect.left != entries[1].rect.left {
            return Err(err(format!(
                "Kolom login Frista tidak ditemukan secara unik (ditemukan {} kandidat); pengisian dibatalkan.",
                entries.len()
            )));
        }
        let buttons: Vec<RawWindow> = children
            .iter()
            .filter(|w| class_name(w.hwnd) == "Button" && w.rect.top >= entries[1].rect.bottom)
            .copied()
            .collect();
        if buttons.len() != 1 {
            return Err(err(format!(
                "Tombol Login Frista tidak ditemukan secara unik (ditemukan {} kandidat); pengisian dibatalkan.",
                buttons.len()
            )));
        }
        Ok((entries[0], entries[1], buttons[0]))
    }

    /// Tk memberi fokus keyboard Windows kepada wadah induk widget
    /// (kadang induk langsung, kadang leluhur di atasnya) lalu meneruskan
    /// ketikan ke widget secara internal. Fokus diterima bila berada pada
    /// widget itu sendiri atau pada rantai leluhurnya dalam jendela Frista;
    /// titik klik yang terverifikasi tetap menjadi penentu sasaran utama.
    fn focus_matches_entry(
        focused: windows::Win32::Foundation::HWND,
        entry: windows::Win32::Foundation::HWND,
    ) -> bool {
        if same_window(focused, entry) {
            return true;
        }
        let mut current = entry;
        for _ in 0..8 {
            // SAFETY: current adalah jendela valid dalam hierarki Frista.
            match unsafe { GetParent(current) } {
                Ok(parent) if !parent.0.is_null() => {
                    if same_window(focused, parent) {
                        return true;
                    }
                    current = parent;
                }
                _ => break,
            }
        }
        false
    }

    fn unicode_key_input(unit: u16, key_up: bool) -> INPUT {
        const KEYEVENTF_UNICODE: u32 = 0x0004;
        const KEYEVENTF_KEYUP: u32 = 0x0002;
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: KEYBD_EVENT_FLAGS(
                        KEYEVENTF_UNICODE | if key_up { KEYEVENTF_KEYUP } else { 0 },
                    ),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    /// Klik titik terverifikasi pada sebuah bidang isian lalu ketik isinya
    /// (Unicode, agar sandi dengan simbol tetap benar di semua layout).
    /// Nilai yang diketik tidak masuk pesan error mana pun.
    fn type_into_field(
        main: windows::Win32::Foundation::HWND,
        pid: u32,
        entry: RawWindow,
        text: &str,
    ) -> Result<()> {
        let center_x = (entry.rect.left + entry.rect.right) / 2;
        let center_y = (entry.rect.top + entry.rect.bottom) / 2;
        bring_to_foreground(main);
        // SAFETY: koordinat titik berasal dari rect kolom hasil enumerasi.
        let topmost = unsafe {
            WindowFromPoint(POINT {
                x: center_x,
                y: center_y,
            })
        };
        if !same_window(topmost, entry.hwnd) {
            return Err(err(
                "Bidang isian login Frista tidak berada di permukaan teratas layar; pengisian dibatalkan sebelum mengetik.",
            ));
        }
        click_at(center_x, center_y)?;
        sleep(AFTER_CLICK_DELAY);
        if process_id(unsafe { GetForegroundWindow() }) != Some(pid) {
            return Err(err(
                "Frista tidak menjadi jendela aktif setelah klik; pengisian dibatalkan sebelum mengetik.",
            ));
        }
        let focused = focused_window_of_thread(process_thread_id(main));
        let focus_ok = focused.is_some_and(|f| focus_matches_entry(f, entry.hwnd));
        if !focus_ok {
            return Err(err(
                "Fokus keyboard tidak terverifikasi pada bidang login Frista; pengisian dibatalkan sebelum mengetik.",
            ));
        }
        send(&[
            key_input(0x11, 0),
            key_input(0x41, 0),
            key_input(0x41, 0x0002),
            key_input(0x11, 0x0002),
        ])?;
        sleep(KEY_DELAY);
        send(&[key_input(0x08, 0), key_input(0x08, 0x0002)])?;
        sleep(KEY_DELAY);
        for unit in text.encode_utf16() {
            send(&[
                unicode_key_input(unit, false),
                unicode_key_input(unit, true),
            ])?;
            sleep(Duration::from_millis(25));
        }
        Ok(())
    }

    fn click_button_verified(
        main: windows::Win32::Foundation::HWND,
        pid: u32,
        button: RawWindow,
        button_label: &str,
    ) -> Result<()> {
        let center_x = (button.rect.left + button.rect.right) / 2;
        let center_y = (button.rect.top + button.rect.bottom) / 2;
        bring_to_foreground(main);
        // SAFETY: koordinat titik berasal dari rect tombol hasil enumerasi.
        let topmost = unsafe {
            WindowFromPoint(POINT {
                x: center_x,
                y: center_y,
            })
        };
        if !same_window(topmost, button.hwnd) {
            return Err(err(format!(
                "Tombol {button_label} Frista tidak berada di permukaan teratas layar; tombol tidak ditekan."
            )));
        }
        click_at(center_x, center_y)?;
        // Best-effort: setelah klik tombol Login, Frista menutup jendela
        // login dan membuka jendela utama sehingga foreground sesaat dapat
        // berpindah. Keberhasilan akhir diverifikasi pemanggil dari
        // perubahan layar, bukan dari pemeriksaan sesaat ini.
        for _ in 0..10 {
            if process_id(unsafe { GetForegroundWindow() }) == Some(pid) {
                break;
            }
            sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    pub fn open_and_login(username: &str, password: &str) -> Result<()> {
        let (main, pid) = ensure_frista_window()?;
        if !is_login_screen(main) {
            // Sudah login bila layar pengisian No. BPJS ditemukan.
            find_entry_and_button(main).map_err(|_| {
                err("Jendela Frista terbuka tetapi bukan layar login maupun layar No. BPJS; login dibatalkan.")
            })?;
            return Ok(());
        }

        // Tunggu bidang login muncul (jendela baru mungkin masih digambar).
        let deadline = Instant::now() + Duration::from_secs(10);
        let fields = loop {
            match find_login_fields(main) {
                Ok(fields) => break fields,
                Err(e) => {
                    if Instant::now() >= deadline {
                        return Err(e);
                    }
                    sleep(Duration::from_millis(200));
                }
            }
        };
        let (username_entry, password_entry, login_button) = fields;

        let mut cursor = POINT::default();
        // SAFETY: cursor adalah variabel lokal yang valid.
        let has_cursor = unsafe { GetCursorPos(&raw mut cursor).is_ok() };
        let result = (|| -> Result<()> {
            type_into_field(main, pid, username_entry, username)?;
            type_into_field(main, pid, password_entry, password)?;
            click_button_verified(main, pid, login_button, "Login")?;
            Ok(())
        })();
        if has_cursor {
            // SAFETY: koordinat cursor tersimpan adalah nilai yang valid.
            unsafe {
                let _ = SetCursorPos(cursor.x, cursor.y);
            }
        }
        result?;

        // Berhasil hanya bila Frista berpindah ke layar No. BPJS.
        // Pop-up penolakan login dari Frista menutup percobaan ini
        // dengan segera (jangan menunggu sampai batas waktu).
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Ok((current, current_pid)) = find_frista_window() {
                if dismiss_frista_dialogs(current_pid).0 > 0 && is_login_screen(current) {
                    return Err(err(
                        "Login Frista ditolak Frista (kredensial pada .env tidak diterima). Perbarui kredensial pada .env lalu coba lagi.",
                    ));
                }
                if !is_login_screen(current) && find_entry_and_button(current).is_ok() {
                    return Ok(());
                }
            }
            if Instant::now() >= deadline {
                return Err(err(
                    "Login Frista belum berhasil (masih di layar login setelah menunggu). Periksa kredensial pada .env dan koneksi jaringan, lalu ulangi secara manual.",
                ));
            }
            sleep(Duration::from_millis(200));
        }
    }
}
