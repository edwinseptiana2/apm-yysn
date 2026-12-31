use eframe::egui;

// Palet warna resmi Brand Identity RSIA Al-Islam (YRSI KSWI Jabar)
const BRAND_EMERALD: egui::Color32 = egui::Color32::from_rgb(13, 110, 63); // #0D6E3F
const BRAND_TEAL: egui::Color32 = egui::Color32::from_rgb(0, 150, 136); // #009688
const BRAND_NAVY: egui::Color32 = egui::Color32::from_rgb(15, 37, 55); // #0F2537
const BRAND_GOLD: egui::Color32 = egui::Color32::from_rgb(217, 119, 6); // #D97706
const BRAND_WHITE: egui::Color32 = egui::Color32::WHITE; // #FFFFFF
const BRAND_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(244, 247, 246); // #F4F7F6
const BRAND_MINT: egui::Color32 = egui::Color32::from_rgb(231, 243, 237);
const BRAND_BORDER: egui::Color32 = egui::Color32::from_rgb(203, 222, 211);
const BRAND_MUTED: egui::Color32 = egui::Color32::from_rgb(83, 105, 115);
const BRAND_RED: egui::Color32 = egui::Color32::from_rgb(176, 32, 45);
const BRAND_ALERT_BG: egui::Color32 = egui::Color32::from_rgb(254, 242, 242);
const BRAND_ALERT_BORDER: egui::Color32 = egui::Color32::from_rgb(230, 160, 165);
const HEADER_SUBTITLE: egui::Color32 = egui::Color32::from_rgb(214, 240, 229);

// Token desain kanonik — lihat docs/UI_UX_DESIGN_RULES.md
const RADIUS_CARD_LG: f32 = 16.0;
const RADIUS_CARD_MD: f32 = 12.0;
const RADIUS_CONTROL: f32 = 8.0;

const SPACE_XS: f32 = 4.0;
const SPACE_SM: f32 = 8.0;
const SPACE_MD: f32 = 12.0;
const SPACE_LG: f32 = 16.0;
const SPACE_XL: f32 = 24.0;
const SPACE_2XL: f32 = 32.0;

const ICON_SM: f32 = 20.0;
const ICON_MD: f32 = 24.0;
const ICON_LG: f32 = 32.0;
const ICON_XL: f32 = 48.0;
const ICON_HERO: f32 = 64.0;

/// Branding rumah sakit yang dapat dikustomisasi lewat `.env`
/// (agar APM dapat dipakai di beberapa rumah sakit). Semua kunci
/// opsional; tanpa kunci, nilai bawaan RSIA Al-Islam dipakai.
#[derive(Clone, Debug, Default)]
struct Branding {
    rs_name: String,
    header_title: String,
    header_subtitle: String,
    footer_lines: Vec<String>,
    logo_path: Option<std::path::PathBuf>,
    window_icon_path: Option<std::path::PathBuf>,
}

impl Branding {
    fn load() -> Self {
        Self::from_getter(frista::env_config_entry)
    }

    fn from_getter<F: Fn(&str) -> Option<(String, std::path::PathBuf)>>(get: F) -> Self {
        let resolve = |key: &str| -> Option<std::path::PathBuf> {
            get(key).map(|(value, dir)| {
                let path = std::path::PathBuf::from(value);
                if path.is_absolute() {
                    path
                } else {
                    dir.join(path)
                }
            })
        };
        let rs_name =
            get("APM_RS_NAME").map_or_else(|| "RSIA Al-Islam".to_owned(), |(value, _dir)| value);
        let header_title = format!(
            "{} — ANJUNGAN PENDAFTARAN MANDIRI (APM)",
            rs_name.to_uppercase()
        );
        let header_subtitle = get("APM_HEADER_SUBTITLE").map_or_else(
            || "Yayasan Rumah Sakit Islam Kerja Sama Wanita Islam Jawa Barat".to_owned(),
            |(value, _dir)| value,
        );
        let footer_text = get("APM_FOOTER_TEXT").map_or_else(
            || "Sistem Informasi Manajemen RSIA Al-Islam — YRSI KSWI Jabar".to_owned(),
            |(value, _dir)| value,
        );
        let footer_lines: Vec<String> = footer_text
            .replace("\\n", "\n")
            .lines()
            .map(|line| line.trim().to_owned())
            .filter(|line| !line.is_empty())
            .collect();
        Self {
            rs_name,
            header_title,
            header_subtitle,
            footer_lines,
            logo_path: resolve("APM_LOGO_PATH"),
            window_icon_path: resolve("APM_WINDOW_ICON_PATH"),
        }
    }
}

fn font_bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}

fn font_medium(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("medium".into()))
}

fn configure_brand_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "montserrat-regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Regular.ttf"))
            .into(),
    );
    fonts.font_data.insert(
        "montserrat-medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "montserrat-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Montserrat-Bold.ttf")).into(),
    );

    if let Some(proportional) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        proportional.insert(0, "montserrat-regular".to_owned());
    }

    let mut fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fallback.retain(|name| name != "montserrat-regular");

    let mut medium_family = vec!["montserrat-medium".to_owned()];
    medium_family.extend(fallback.clone());
    fonts
        .families
        .insert(egui::FontFamily::Name("medium".into()), medium_family);

    let mut bold_family = vec!["montserrat-bold".to_owned()];
    bold_family.extend(fallback);
    fonts
        .families
        .insert(egui::FontFamily::Name("bold".into()), bold_family);

    ctx.set_fonts(fonts);
}

fn load_texture_from_png(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> image::ImageResult<egui::TextureHandle> {
    let image = image::load_from_memory(bytes)?;
    Ok(texture_from_image(ctx, name, &image))
}

fn texture_from_image(
    ctx: &egui::Context,
    name: &str,
    image: &image::DynamicImage,
) -> egui::TextureHandle {
    // egui menolak tekstur melebihi batas sisi maksimum (2048): perkecil
    // gambar raksasa (mis. logo kustom) dengan tetap menjaga aspek.
    let image = if image.width().max(image.height()) > 2048 {
        image.thumbnail(2048, 2048).to_rgba8()
    } else {
        image.to_rgba8()
    };
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

/// Muat tekstur logo dari path kustom `.env` bila ada dan valid;
/// bila tidak, pakai aset tertanam bawaan.
fn load_logo_texture(
    ctx: &egui::Context,
    branding: &Branding,
) -> image::ImageResult<egui::TextureHandle> {
    if let Some(path) = &branding.logo_path {
        if let Ok(image) = image::open(path) {
            return Ok(texture_from_image(ctx, "logo-rsia", &image));
        }
        eprintln!("Peringatan: gagal memuat APM_LOGO_PATH, memakai logo bawaan.");
    }
    load_texture_from_png(
        ctx,
        "logo-rsia",
        include_bytes!("../assets/app-icon-logo.png"),
    )
}

struct AppTextures {
    logo: egui::TextureHandle,
    background: egui::TextureHandle,
    card_daftar: egui::TextureHandle,
    card_checkin_umum: egui::TextureHandle,
    card_mobile_jkn: egui::TextureHandle,
    card_cetak_ulang: egui::TextureHandle,
    scanner: egui::TextureHandle,
    info_jadwal: egui::TextureHandle,
    info_kamar: egui::TextureHandle,
    info_bantuan: egui::TextureHandle,
    icon_beranda: egui::TextureHandle,
    icon_globe: egui::TextureHandle,
    icon_ktp: egui::TextureHandle,
    icon_bpjs: egui::TextureHandle,
    icon_tiket: egui::TextureHandle,
}

impl AppTextures {
    fn load(ctx: &egui::Context, branding: &Branding) -> image::ImageResult<Self> {
        Ok(Self {
            logo: load_logo_texture(ctx, branding)?,
            background: load_texture_from_png(
                ctx,
                "bg-apm",
                include_bytes!("../assets/11_background_ui_apm.png"),
            )?,
            card_daftar: load_texture_from_png(
                ctx,
                "card-daftar",
                include_bytes!("../assets/01_icon_daftar_hari_ini_pasien_umum.png"),
            )?,
            card_checkin_umum: load_texture_from_png(
                ctx,
                "card-checkin-umum",
                include_bytes!("../assets/02_icon_checkin_pasien_umum.png"),
            )?,
            card_mobile_jkn: load_texture_from_png(
                ctx,
                "card-mobile-jkn",
                include_bytes!("../assets/03_icon_checkin_mobile_jkn_booking.png"),
            )?,
            card_cetak_ulang: load_texture_from_png(
                ctx,
                "card-cetak-ulang",
                include_bytes!("../assets/04_icon_cetak_ulang_bukti_antrean_printer.png"),
            )?,
            scanner: load_texture_from_png(
                ctx,
                "icon-scanner",
                include_bytes!("../assets/05_icon_barcode_qr_ektp_scanner.png"),
            )?,
            info_jadwal: load_texture_from_png(
                ctx,
                "icon-jadwal",
                include_bytes!("../assets/06_icon_jadwal_dokter_hari_ini.png"),
            )?,
            info_kamar: load_texture_from_png(
                ctx,
                "icon-kamar",
                include_bytes!("../assets/07_icon_informasi_kamar.png"),
            )?,
            info_bantuan: load_texture_from_png(
                ctx,
                "icon-bantuan",
                include_bytes!("../assets/08_icon_bantuan_petugas.png"),
            )?,
            icon_beranda: load_texture_from_png(
                ctx,
                "icon-beranda",
                include_bytes!("../assets/15_icon_tombol_beranda.png"),
            )?,
            icon_globe: load_texture_from_png(
                ctx,
                "icon-globe",
                include_bytes!("../assets/16_icon_pilih_bahasa_globe.png"),
            )?,
            icon_ktp: load_texture_from_png(
                ctx,
                "icon-ktp",
                include_bytes!("../assets/12_icon_kartu_ektp_identitas.png"),
            )?,
            icon_bpjs: load_texture_from_png(
                ctx,
                "icon-bpjs",
                include_bytes!("../assets/13_icon_kartu_bpjs_penjamin.png"),
            )?,
            icon_tiket: load_texture_from_png(
                ctx,
                "icon-tiket",
                include_bytes!("../assets/17_icon_tiket_antrean_berhasil.png"),
            )?,
        })
    }
}

fn load_window_icon(branding: &Branding) -> image::ImageResult<image::RgbaImage> {
    let logo = match &branding.window_icon_path {
        Some(path) => match image::open(path) {
            Ok(image) => image,
            Err(error) => {
                eprintln!(
                    "Peringatan: gagal memuat APM_WINDOW_ICON_PATH ({error}), memakai ikon bawaan."
                );
                image::load_from_memory(include_bytes!("../assets/app-icon-logo.png"))?
            }
        },
        None => image::load_from_memory(include_bytes!("../assets/app-icon-logo.png"))?,
    };
    Ok(logo
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
        .to_rgba8())
}

fn paint_background_cover(
    painter: &egui::Painter,
    rect: egui::Rect,
    texture: &egui::TextureHandle,
) {
    let tex_size = texture.size_vec2();
    let rect_aspect = rect.width() / rect.height().max(1.0);
    let tex_aspect = tex_size.x / tex_size.y.max(1.0);
    let uv = if rect_aspect > tex_aspect {
        let visible_h = tex_aspect / rect_aspect;
        let margin = (1.0 - visible_h) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, margin), egui::pos2(1.0, 1.0 - margin))
    } else {
        let visible_w = rect_aspect / tex_aspect;
        let margin = (1.0 - visible_w) * 0.5;
        egui::Rect::from_min_max(egui::pos2(margin, 0.0), egui::pos2(1.0 - margin, 1.0))
    };
    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    // Lapisan overlay lembut (#F4F7F6) agar teks & kartu putih memiliki kontras tinggi.
    painter.rect_filled(
        rect,
        0.0,
        egui::Color32::from_rgba_unmultiplied(244, 247, 246, 130),
    );
}

#[allow(unsafe_code)]
mod frista;
mod jadwal;
#[allow(unsafe_code)]
mod printer;

/// Konversi hari sejak Unix epoch ke `(tahun, bulan, hari)` Gregorian
/// menggunakan algoritma civil-from-days (Howard Hinnant).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss
)]
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

/// Format waktu & tanggal WIB (UTC+7) dari detik Unix epoch.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn format_wib_datetime(unix_secs: i64, lang: Language) -> (String, String) {
    let wib_secs = unix_secs + 7 * 3600;
    let days = wib_secs.div_euclid(86_400);
    let secs_of_day = wib_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    // 1970-01-01 adalah Kamis (index 4 bila Minggu = 0).
    let weekday = (days + 4).rem_euclid(7) as usize;
    let (year, month, day) = civil_from_days(days);

    let time_str = format!("{hour:02}:{minute:02} WIB");
    let date_str = match lang {
        Language::Id => {
            const DAYS: [&str; 7] = [
                "Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu",
            ];
            const MONTHS: [&str; 12] = [
                "Januari",
                "Februari",
                "Maret",
                "April",
                "Mei",
                "Juni",
                "Juli",
                "Agustus",
                "September",
                "Oktober",
                "November",
                "Desember",
            ];
            format!(
                "{}, {day} {} {year}",
                DAYS[weekday],
                MONTHS[(month - 1) as usize]
            )
        }
        Language::En => {
            const DAYS: [&str; 7] = [
                "Sunday",
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
            ];
            const MONTHS: [&str; 12] = [
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ];
            format!(
                "{}, {day} {} {year}",
                DAYS[weekday],
                MONTHS[(month - 1) as usize]
            )
        }
    };
    (time_str, date_str)
}

#[allow(clippy::cast_possible_wrap)]
fn current_wib_datetime(lang: Language) -> (String, String) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    format_wib_datetime(secs, lang)
}

#[allow(clippy::too_many_lines)]
fn main() -> eframe::Result<()> {
    // Mode uji langsung (nomor tidak dicetak ke stdout/stderr):
    //   apm-kiosk --fill-frista <nomor>          isi kolom saja
    //   apm-kiosk --fill-frista-capture <nomor>  isi kolom, lalu tekan
    //                                            "Ambil Foto" saat aktif
    //   apm-kiosk --check-frista-button          cek status tombol saja
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut initial_size: Option<[f32; 2]> = None;
    if !args.is_empty() {
        if args.len() == 2 && args[0] == "--window-size" {
            if let Some((w_str, h_str)) = args[1].split_once('x') {
                if let (Ok(w), Ok(h)) = (w_str.parse::<f32>(), h_str.parse::<f32>()) {
                    initial_size = Some([w.max(360.0), h.max(520.0)]);
                }
            }
            if initial_size.is_none() {
                eprintln!("Format ukuran tidak valid. Gunakan: apm-kiosk --window-size 800x960");
                std::process::exit(2);
            }
        } else if args.len() == 1 && args[0] == "--frista-login" {
            return match frista::open_and_login_frista() {
                Ok(()) => {
                    println!("OK: Frista terbuka dan sudah login.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal login Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 1 && args[0] == "--test-print-label" {
            let branding = Branding::load();
            let (time_str, date_str) = current_wib_datetime(Language::Id);
            let datetime = format!("{date_str} {time_str}");
            let footer_line = branding.footer_lines.first().cloned().unwrap_or_default();
            return match printer::print_success_label(
                "1234567890123",
                &branding.rs_name,
                &footer_line,
                &datetime,
            ) {
                Ok(()) => {
                    println!("OK: label uji tercetak.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal mencetak label uji: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 1 && args[0] == "--check-frista-button" {
            return match frista::ambil_foto_button_active() {
                Ok(true) => {
                    println!("OK: tombol Ambil Foto aktif.");
                    Ok(())
                }
                Ok(false) => {
                    println!("Tombol Ambil Foto belum aktif.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal memeriksa Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 2 && args[0] == "--fill-frista" {
            return match frista::fill_bpjs_number(&args[1]) {
                Ok(()) => {
                    println!("OK: kolom No. BPJS di Frista sudah diisi.");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal mengisi Frista: {e}");
                    std::process::exit(1);
                }
            };
        }
        if args.len() == 2 && args[0] == "--fill-frista-capture" {
            let started = std::time::Instant::now();
            let mut progress = |message: &str| {
                eprintln!("[{:6.1}s] {message}", started.elapsed().as_secs_f32());
            };
            return match frista::fill_bpjs_number_and_capture_with_progress(&args[1], &mut progress)
            {
                Ok(()) => {
                    let branding = Branding::load();
                    let (time_str, date_str) = current_wib_datetime(Language::Id);
                    let datetime = format!("{date_str} {time_str}");
                    let footer_line = branding.footer_lines.first().cloned().unwrap_or_default();
                    match printer::print_success_label(
                        &args[1],
                        &branding.rs_name,
                        &footer_line,
                        &datetime,
                    ) {
                        Ok(()) => println!(
                            "OK: kolom No. BPJS diisi, tombol Ambil Foto dan Cari ditekan, label tercetak."
                        ),
                        Err(e) => {
                            println!("OK: verifikasi selesai, tetapi label gagal dicetak: {e}");
                        }
                    }
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Gagal: {e}");
                    std::process::exit(1);
                }
            };
        }
        if initial_size.is_none() {
            eprintln!(
                "Penggunaan: apm-kiosk [--window-size <WxH> | --frista-login | --fill-frista <nomor> | --fill-frista-capture <nomor> | --check-frista-button | --test-print-label]"
            );
            std::process::exit(2);
        }
    }

    let branding = Branding::load();
    let logo = match load_window_icon(&branding) {
        Ok(logo) => logo,
        Err(error) => {
            eprintln!("Gagal memuat ikon aplikasi dari aset PNG: {error}");
            std::process::exit(1);
        }
    };
    let icon_data = egui::IconData {
        width: logo.width(),
        height: logo.height(),
        rgba: logo.into_raw(),
    };
    let (win_size, start_maximized) = match initial_size {
        Some(size) => (size, false),
        None => ([1280.0, 900.0], true),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(win_size)
            .with_min_inner_size([700.0, 520.0])
            .with_maximized(start_maximized)
            .with_icon(std::sync::Arc::new(icon_data)),
        ..Default::default()
    };

    eframe::run_native(
        &frista::apm_window_title(),
        options,
        Box::new(move |creation_context| {
            // Mode terang kiosk: teks tidak dapat diblok (user-select: none) dan font besar.
            let mut style = egui::Style::default();
            style.interaction.selectable_labels = false;
            let mut visuals = egui::Visuals::light();
            visuals.override_text_color = Some(BRAND_NAVY);
            visuals.panel_fill = BRAND_BACKGROUND;
            visuals.window_fill = BRAND_WHITE;
            visuals.faint_bg_color = BRAND_MINT;
            visuals.extreme_bg_color = BRAND_WHITE;
            visuals.code_bg_color = BRAND_MINT;
            visuals.hyperlink_color = BRAND_TEAL;
            visuals.selection.bg_fill = BRAND_TEAL;
            visuals.selection.stroke = egui::Stroke::new(1.0_f32, BRAND_WHITE);
            visuals.widgets.noninteractive.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.inactive.bg_fill = BRAND_WHITE;
            visuals.widgets.inactive.weak_bg_fill = BRAND_BACKGROUND;
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BRAND_BORDER);
            visuals.widgets.inactive.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.hovered.bg_fill = BRAND_MINT;
            visuals.widgets.hovered.weak_bg_fill = BRAND_MINT;
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5_f32, BRAND_TEAL);
            visuals.widgets.hovered.fg_stroke.color = BRAND_NAVY;
            visuals.widgets.active.bg_fill = BRAND_EMERALD;
            visuals.widgets.active.weak_bg_fill = BRAND_EMERALD;
            visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, BRAND_EMERALD);
            visuals.widgets.active.fg_stroke.color = BRAND_WHITE;
            visuals.widgets.open.bg_fill = BRAND_MINT;
            visuals.widgets.open.weak_bg_fill = BRAND_MINT;
            visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, BRAND_TEAL);
            visuals.widgets.open.fg_stroke.color = BRAND_NAVY;
            style.visuals = visuals;
            style
                .text_styles
                .insert(egui::TextStyle::Heading, font_bold(34.0));
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(20.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, font_bold(20.0));
            style
                .text_styles
                .insert(egui::TextStyle::Monospace, egui::FontId::proportional(20.0));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::proportional(15.0));
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(18.0, 12.0);
            style.spacing.interact_size.y = 40.0;
            configure_brand_fonts(&creation_context.egui_ctx);
            creation_context.egui_ctx.set_style(style);

            let textures =
                AppTextures::load(&creation_context.egui_ctx, &branding).map_err(|error| {
                    format!("Gagal memuat aset antarmuka aplikasi dari folder assets: {error}")
                })?;

            Ok(Box::new(ApmApp {
                branding,
                textures: Some(textures),
                ..Default::default()
            }))
        }),
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Language {
    #[default]
    Id,
    En,
}

impl Language {
    fn toggle(&mut self) {
        *self = match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        };
    }

    fn code(self) -> &'static str {
        match self {
            Self::Id => "ID / EN",
            Self::En => "EN / ID",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CoverageType {
    General,
    Bpjs,
}

impl CoverageType {
    fn label(self) -> &'static str {
        match self {
            Self::General => "Pasien umum",
            Self::Bpjs => "BPJS / JKN",
        }
    }

    fn identifier_label(self) -> &'static str {
        match self {
            Self::General => "NIK atau nomor rekam medis",
            Self::Bpjs => "No. Kartu BPJS / NIK (KTP)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InfoTopic {
    RoomAvailability,
    StaffAssistance,
}

#[derive(Default)]
enum Screen {
    #[default]
    Welcome,
    Identify,
    FristaProcess,
    Success,
    CheckQueue,
    DoctorSchedule,
    IntegrationUnavailable,
    InfoOverlay(InfoTopic),
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum FlowKind {
    #[default]
    CheckinBpjs,
    CheckinGeneral,
    DaftarUmum,
    CekNomorUrut,
}

const CHECKIN_BPJS_STEPS: [&str; 3] = ["Check-in", "Verifikasi Wajah", "Selesai"];
const CHECKIN_GENERAL_STEPS: [&str; 2] = ["Check-in", "Selesai"];
const DAFTAR_STEPS: [&str; 2] = ["Isi Identitas", "Konfirmasi"];
const QUEUE_STEPS: [&str; 2] = ["Masukkan Nomor", "Hasil"];

/// Langkah stepper yang ditampilkan untuk keadaan saat ini, bila ada.
fn stepper_state(
    flow: FlowKind,
    screen: &Screen,
    coverage: Option<CoverageType>,
    queue_checked: bool,
) -> Option<(&'static [&'static str], usize)> {
    match screen {
        Screen::Welcome | Screen::DoctorSchedule | Screen::InfoOverlay(_) => None,
        Screen::Identify => match (flow, coverage) {
            (_, Some(CoverageType::Bpjs)) => Some((&CHECKIN_BPJS_STEPS, 0)),
            (FlowKind::DaftarUmum, _) => Some((&DAFTAR_STEPS, 0)),
            _ => Some((&CHECKIN_GENERAL_STEPS, 0)),
        },
        Screen::FristaProcess => Some((&CHECKIN_BPJS_STEPS, 1)),
        Screen::Success => Some((&CHECKIN_BPJS_STEPS, 2)),
        Screen::CheckQueue => Some((&QUEUE_STEPS, usize::from(queue_checked))),
        Screen::IntegrationUnavailable => match (flow, coverage) {
            (_, Some(CoverageType::Bpjs)) => Some((&CHECKIN_BPJS_STEPS, 1)),
            (FlowKind::DaftarUmum, _) => Some((&DAFTAR_STEPS, 1)),
            (FlowKind::CheckinGeneral, _) => Some((&CHECKIN_GENERAL_STEPS, 1)),
            _ => None,
        },
    }
}

/// Lebar card agar dua card muat dalam satu baris dan tetap terpusat.
fn card_width(available_width: f32) -> f32 {
    ((available_width - 12.0) / 2.0).clamp(220.0, 420.0)
}

/// Menggambar efek kilau diagonal (shine sweep) yang terpotong rapi di dalam
/// batas sudut melengkung sebuah kartu.
#[allow(clippy::cast_precision_loss)]
fn paint_card_shine(painter: &egui::Painter, rect: egui::Rect, rounding: f32, progress: f32) {
    let p = progress.clamp(0.0, 1.0);
    // Ease in-out cubic agar sapuan terasa halus.
    let eased = if p < 0.5 {
        4.0 * p * p * p
    } else {
        1.0 - (-2.0 * p + 2.0).powi(3) / 2.0
    };
    let skew = rect.height() * 0.42;
    let total_travel = rect.width() + skew + 180.0;
    let center_x = rect.left() - skew * 0.5 - 90.0 + total_travel * eased;
    let inner = rect.shrink(1.5);
    let r = (rounding - 1.5).max(0.0);

    let strips = 18usize;
    let band_defs = [(46.0_f32, 22u8), (24.0_f32, 52u8), (9.0_f32, 85u8)];

    for (half_w, alpha) in band_defs {
        let color = egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
        for i in 0..strips {
            let t0 = i as f32 / strips as f32;
            let t1 = (i + 1) as f32 / strips as f32;
            let y0 = egui::lerp(inner.top()..=inner.bottom(), t0);
            let y1 = egui::lerp(inner.top()..=inner.bottom(), t1);

            let corner_inset = |y: f32| -> f32 {
                let dy = if y < inner.top() + r {
                    (inner.top() + r) - y
                } else if y > inner.bottom() - r {
                    y - (inner.bottom() - r)
                } else {
                    0.0
                };
                if dy > 0.0 {
                    r - (r * r - dy * dy).max(0.0).sqrt()
                } else {
                    0.0
                }
            };
            let min_x0 = inner.left() + corner_inset(y0);
            let max_x0 = inner.right() - corner_inset(y0);
            let min_x1 = inner.left() + corner_inset(y1);
            let max_x1 = inner.right() - corner_inset(y1);

            let shift0 = (0.5 - t0) * skew;
            let shift1 = (0.5 - t1) * skew;
            let lx0 = (center_x + shift0 - half_w).clamp(min_x0, max_x0);
            let rx0 = (center_x + shift0 + half_w).clamp(min_x0, max_x0);
            let lx1 = (center_x + shift1 - half_w).clamp(min_x1, max_x1);
            let rx1 = (center_x + shift1 + half_w).clamp(min_x1, max_x1);

            if rx0 <= lx0 + 0.25 && rx1 <= lx1 + 0.25 {
                continue;
            }
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(lx0, y0),
                    egui::pos2(rx0, y0),
                    egui::pos2(rx1, y1),
                    egui::pos2(lx1, y1),
                ],
                color,
                egui::Stroke::NONE,
            ));
        }
    }
}

/// Kartu menu utama bergaya prototipe kiosk:
/// rounded-2xl, bingkai aksen warna bersih, efek tekan (scale-95), shine effect, dan tombol aksi penuh.
#[allow(clippy::too_many_arguments)]
fn menu_card(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    icon: Option<&egui::TextureHandle>,
    title: &str,
    description: &str,
    button_label: &str,
    accent: egui::Color32,
    shine_progress: Option<f32>,
) -> bool {
    let (base_rect, response) =
        ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    // Efek sentuh active:scale-95 saat ditekan pada layar kiosk.
    let rect = if pressed {
        base_rect.shrink2(egui::vec2(
            base_rect.width() * 0.025,
            base_rect.height() * 0.025,
        ))
    } else {
        base_rect
    };

    let rounding = RADIUS_CARD_LG;
    let painter = ui.painter();

    // Bayangan lembut dan alami di bawah kartu.
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, if pressed { 1.0 } else { 3.0 })),
        rounding,
        egui::Color32::from_rgba_unmultiplied(15, 37, 55, if hovered { 18 } else { 10 }),
    );
    // Permukaan kartu putih bersih.
    painter.rect_filled(rect, rounding, BRAND_WHITE);
    // Bingkai netral halus; warna aksen tampil saat hover agar kartu tidak berat.
    let stroke_color = if hovered { accent } else { BRAND_BORDER };
    painter.rect_stroke(
        rect,
        rounding,
        egui::Stroke::new(if hovered { 2.0_f32 } else { 1.0_f32 }, stroke_color),
        egui::StrokeKind::Inside,
    );

    // Isi kartu: ikon, judul, deskripsi, dan tombol aksi penuh di bawah.
    let inner = rect.shrink2(egui::vec2(SPACE_LG, SPACE_LG));
    let button_height = 40.0;
    let button_rect = egui::Rect::from_min_max(
        egui::pos2(inner.left(), inner.bottom() - button_height),
        inner.right_bottom(),
    );
    let content_rect = egui::Rect::from_min_max(
        inner.left_top(),
        egui::pos2(inner.right(), button_rect.top() - SPACE_SM),
    );

    let mut content_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    content_ui.spacing_mut().item_spacing.y = SPACE_XS;
    if let Some(tex) = icon {
        content_ui.add(egui::Image::new((tex.id(), egui::vec2(ICON_XL, ICON_XL))));
        content_ui.add_space(SPACE_XS);
    }
    content_ui.label(
        egui::RichText::new(title)
            .font(font_bold(15.5))
            .color(BRAND_NAVY),
    );
    content_ui.label(
        egui::RichText::new(description)
            .font(egui::FontId::proportional(13.0))
            .color(BRAND_MUTED),
    );

    // Tombol aksi penuh di bagian bawah kartu (radius dalam konsentris: 8px).
    let button_fill = if pressed {
        accent.linear_multiply(0.85)
    } else if hovered {
        accent.linear_multiply(1.08)
    } else {
        accent
    };
    let painter = ui.painter();
    painter.rect_filled(button_rect, RADIUS_CONTROL, button_fill);
    painter.text(
        button_rect.center(),
        egui::Align2::CENTER_CENTER,
        button_label,
        font_bold(14.0),
        BRAND_WHITE,
    );

    if let Some(progress) = shine_progress {
        paint_card_shine(painter, rect, rounding, progress);
    }

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// Pintasan informasi sekunder di bagian bawah layar awal (lebih ringan dari kartu menu utama).
fn quick_info_card(
    ui: &mut egui::Ui,
    width: f32,
    icon: Option<&egui::TextureHandle>,
    label: &str,
) -> bool {
    let (base_rect, response) =
        ui.allocate_exact_size(egui::vec2(width, 56.0), egui::Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();
    let rect = if pressed {
        base_rect.shrink2(egui::vec2(base_rect.width() * 0.02, 1.0))
    } else {
        base_rect
    };

    let painter = ui.painter();
    painter.rect_filled(
        rect,
        RADIUS_CARD_MD,
        if hovered {
            BRAND_MINT
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 220)
        },
    );
    painter.rect_stroke(
        rect,
        RADIUS_CARD_MD,
        egui::Stroke::new(
            if hovered { 1.5_f32 } else { 1.0_f32 },
            if hovered { BRAND_TEAL } else { BRAND_BORDER },
        ),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(egui::vec2(SPACE_MD, SPACE_SM));
    let icon_size = ICON_LG;
    let icon_gap = SPACE_SM;
    if let Some(tex) = icon {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(inner.left() + icon_size * 0.5, inner.center().y),
            egui::vec2(icon_size, icon_size),
        );
        painter.image(
            tex.id(),
            icon_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }
    let text_left = if icon.is_some() {
        inner.left() + icon_size + icon_gap
    } else {
        inner.left()
    };
    let text_rect =
        egui::Rect::from_min_max(egui::pos2(text_left, inner.top()), inner.right_bottom());
    let galley = painter.layout(
        label.to_owned(),
        font_medium(13.0),
        BRAND_NAVY,
        text_rect.width().max(20.0),
    );
    let text_pos = egui::pos2(
        text_rect.left(),
        text_rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(text_pos, galley, BRAND_NAVY);

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked()
}

/// Banner status yang membedakan keadaan dengan simbol/teks dan warna (bukan warna saja).
fn status_banner(
    ui: &mut egui::Ui,
    prefix: &str,
    message: &str,
    bg: egui::Color32,
    border: egui::Color32,
    fg: egui::Color32,
) {
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, border))
        .corner_radius(RADIUS_CONTROL)
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = SPACE_SM;
                ui.label(egui::RichText::new(prefix).font(font_bold(15.0)).color(fg));
                ui.label(
                    egui::RichText::new(message)
                        .font(font_medium(14.5))
                        .color(fg),
                );
            });
        });
}

/// Input teks tunggal bergaya kiosk dengan border tegas agar jelas terlihat.
fn styled_text_input(
    ui: &mut egui::Ui,
    value: &mut String,
    width: f32,
    hint: &str,
    request_focus: bool,
) -> (bool, bool) {
    let input_id = ui.make_persistent_id(("styled-input", hint));
    let is_focused = request_focus || ui.memory(|m| m.has_focus(input_id));
    let border_color = if is_focused {
        BRAND_TEAL
    } else {
        egui::Color32::from_rgb(130, 158, 150)
    };
    let border_width = if is_focused { 2.2_f32 } else { 1.6_f32 };
    let bg_color = if is_focused {
        BRAND_WHITE
    } else {
        egui::Color32::from_rgb(248, 251, 250)
    };

    let (input_changed, submitted) = egui::Frame::new()
        .fill(bg_color)
        .stroke(egui::Stroke::new(border_width, border_color))
        .corner_radius(RADIUS_CONTROL)
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            let inner_w = (width - SPACE_2XL).max(120.0);
            ui.set_width(inner_w);
            let response = ui.add_sized(
                [inner_w, 34.0],
                egui::TextEdit::singleline(value)
                    .id(input_id)
                    .frame(false)
                    .font(font_bold(22.0))
                    .vertical_align(egui::Align::Center)
                    .hint_text(hint),
            );
            if request_focus {
                response.request_focus();
            }
            let changed = response.changed();
            let submitted =
                response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            (changed, submitted)
        })
        .inner;
    (input_changed, submitted)
}

/// On-screen numpad besar dan ramah layar sentuh kiosk.
#[allow(clippy::too_many_lines)]
fn numeric_keypad(ui: &mut egui::Ui, value: &mut String) -> bool {
    let mut changed = false;
    egui::Grid::new(ui.make_persistent_id("numeric-keypad"))
        .spacing(egui::vec2(8.0, 8.0))
        .show(ui, |ui| {
            for row in [
                ["1", "2", "3"],
                ["4", "5", "6"],
                ["7", "8", "9"],
                ["CLEAR", "0", "BACKSPACE"],
            ] {
                for key in row {
                    let is_special = matches!(key, "CLEAR" | "BACKSPACE");
                    let button_text = if is_special { "" } else { key };
                    let fill = if key == "CLEAR" {
                        egui::Color32::from_rgb(254, 242, 242)
                    } else if key == "BACKSPACE" {
                        BRAND_MINT
                    } else {
                        BRAND_WHITE
                    };
                    let stroke_color = if key == "CLEAR" {
                        egui::Color32::from_rgb(240, 180, 180)
                    } else {
                        BRAND_BORDER
                    };
                    let response = ui.add_sized(
                        [70.0, 52.0],
                        egui::Button::new(
                            egui::RichText::new(button_text)
                                .font(font_bold(22.0))
                                .color(BRAND_NAVY),
                        )
                        .fill(fill)
                        .corner_radius(RADIUS_CONTROL)
                        .stroke(egui::Stroke::new(1.2_f32, stroke_color)),
                    );
                    let response = match key {
                        "CLEAR" => response.on_hover_text("Hapus semua angka"),
                        "BACKSPACE" => response.on_hover_text("Hapus satu angka"),
                        _ => response,
                    };

                    if is_special {
                        let center = response.rect.center();
                        let stroke = egui::Stroke::new(
                            2.2_f32,
                            if key == "CLEAR" {
                                BRAND_RED
                            } else {
                                BRAND_NAVY
                            },
                        );
                        if key == "CLEAR" {
                            ui.painter().circle_stroke(center, 9.0, stroke);
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x - 4.0, center.y - 4.0),
                                    egui::pos2(center.x + 4.0, center.y + 4.0),
                                ],
                                stroke,
                            );
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x + 4.0, center.y - 4.0),
                                    egui::pos2(center.x - 4.0, center.y + 4.0),
                                ],
                                stroke,
                            );
                        } else {
                            let points = [
                                egui::pos2(center.x - 10.0, center.y),
                                egui::pos2(center.x - 3.0, center.y - 8.0),
                                egui::pos2(center.x + 10.0, center.y - 8.0),
                                egui::pos2(center.x + 10.0, center.y + 8.0),
                                egui::pos2(center.x - 3.0, center.y + 8.0),
                                egui::pos2(center.x - 10.0, center.y),
                            ];
                            ui.painter().add(egui::Shape::line(points.to_vec(), stroke));
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x - 1.0, center.y - 3.0),
                                    egui::pos2(center.x + 5.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                            ui.painter().line_segment(
                                [
                                    egui::pos2(center.x + 5.0, center.y - 3.0),
                                    egui::pos2(center.x - 1.0, center.y + 3.0),
                                ],
                                stroke,
                            );
                        }
                    }

                    if response.clicked() {
                        match key {
                            "CLEAR" => {
                                changed |= !value.is_empty();
                                value.clear();
                            }
                            "BACKSPACE" => changed |= value.pop().is_some(),
                            digit => {
                                value.push_str(digit);
                                changed = true;
                            }
                        }
                    }
                }
                ui.end_row();
            }
        });
    changed
}

/// Ikon panah vektor seragam untuk tombol Kembali (kiri) dan Lanjutkan (kanan).
fn paint_arrow_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    point_right: bool,
    color: egui::Color32,
) {
    let dir = if point_right { 1.0_f32 } else { -1.0_f32 };
    let stroke = egui::Stroke::new(2.4_f32, color);
    let tail = egui::pos2(center.x - 8.0 * dir, center.y);
    let tip = egui::pos2(center.x + 8.0 * dir, center.y);
    painter.line_segment([tail, tip], stroke);
    painter.line_segment([tip, egui::pos2(tip.x - 6.0 * dir, tip.y - 6.0)], stroke);
    painter.line_segment([tip, egui::pos2(tip.x - 6.0 * dir, tip.y + 6.0)], stroke);
}

#[derive(Clone, Copy)]
enum NavButtonIcon<'a> {
    None,
    Texture(&'a egui::TextureHandle),
    ArrowLeft,
    ArrowRight,
}

/// Ikon vektor layar penuh (expand/compress) pada header aplikasi.
fn paint_fullscreen_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    is_fullscreen: bool,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(2.0_f32, color);
    let outer = 8.0_f32;
    let arm = 4.5_f32;
    let corners = [
        (-1.0_f32, -1.0_f32),
        (1.0_f32, -1.0_f32),
        (-1.0_f32, 1.0_f32),
        (1.0_f32, 1.0_f32),
    ];
    for (sx, sy) in corners {
        if is_fullscreen {
            // Panah siku menghadap ke dalam (keluar layar penuh).
            let tip = egui::pos2(center.x + sx * (outer - arm), center.y + sy * (outer - arm));
            painter.line_segment([tip, egui::pos2(tip.x + sx * arm, tip.y)], stroke);
            painter.line_segment([tip, egui::pos2(tip.x, tip.y + sy * arm)], stroke);
        } else {
            // Sudut menghadap ke luar (masuk layar penuh).
            let tip = egui::pos2(center.x + sx * outer, center.y + sy * outer);
            painter.line_segment([tip, egui::pos2(tip.x - sx * arm, tip.y)], stroke);
            painter.line_segment([tip, egui::pos2(tip.x, tip.y - sy * arm)], stroke);
        }
    }
}

/// Tombol navigasi besar dengan ikon seragam.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn icon_nav_button(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    icon: NavButtonIcon<'_>,
    label: &str,
    fill: egui::Color32,
    stroke: egui::Color32,
    text_color: egui::Color32,
    enabled: bool,
) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (base_rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let rect = if pressed {
        base_rect.shrink2(egui::vec2(4.0, 2.0))
    } else {
        base_rect
    };

    let bg = if !enabled {
        BRAND_BACKGROUND
    } else if pressed {
        fill.linear_multiply(0.88)
    } else if hovered {
        fill.linear_multiply(1.06)
    } else {
        fill
    };
    let fg = if enabled { text_color } else { BRAND_MUTED };
    let border = if enabled { stroke } else { BRAND_BORDER };

    ui.painter().rect_filled(rect, RADIUS_CARD_MD, bg);
    ui.painter().rect_stroke(
        rect,
        RADIUS_CARD_MD,
        egui::Stroke::new(1.5_f32, border),
        egui::StrokeKind::Inside,
    );

    let text_w = ui.fonts(|f| {
        f.layout_no_wrap(label.to_owned(), font_bold(17.0), fg)
            .size()
            .x
    });
    let icon_gap = match icon {
        NavButtonIcon::None => 0.0,
        NavButtonIcon::Texture(_) => ICON_MD + SPACE_SM,
        NavButtonIcon::ArrowLeft | NavButtonIcon::ArrowRight => ICON_MD + SPACE_XS,
    };
    let total = text_w + icon_gap;
    let start_x = rect.center().x - total * 0.5;
    let cy = rect.center().y;

    match icon {
        NavButtonIcon::None => {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                font_bold(17.0),
                fg,
            );
        }
        NavButtonIcon::Texture(tex) => {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(start_x + ICON_MD * 0.5, cy),
                egui::vec2(ICON_MD, ICON_MD),
            );
            ui.painter().image(
                tex.id(),
                icon_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
            ui.painter().text(
                egui::pos2(start_x + icon_gap, cy),
                egui::Align2::LEFT_CENTER,
                label,
                font_bold(17.0),
                fg,
            );
        }
        NavButtonIcon::ArrowLeft => {
            paint_arrow_icon(ui.painter(), egui::pos2(start_x + 9.0, cy), false, fg);
            ui.painter().text(
                egui::pos2(start_x + icon_gap, cy),
                egui::Align2::LEFT_CENTER,
                label,
                font_bold(17.0),
                fg,
            );
        }
        NavButtonIcon::ArrowRight => {
            ui.painter().text(
                egui::pos2(start_x, cy),
                egui::Align2::LEFT_CENTER,
                label,
                font_bold(17.0),
                fg,
            );
            paint_arrow_icon(
                ui.painter(),
                egui::pos2(start_x + text_w + 19.0, cy),
                true,
                fg,
            );
        }
    }

    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn navigation_bar(
    ui: &mut egui::Ui,
    lang: Language,
    primary_label: Option<&str>,
    primary_enabled: bool,
) -> (bool, bool) {
    let back_label = match lang {
        Language::Id => "Kembali",
        Language::En => "Back",
    };
    let btn_h = 52.0;
    let gap = SPACE_MD;
    let avail = ui.available_width();
    let (back_w, primary_w) = if primary_label.is_some() {
        if avail < 460.0 {
            let half = ((avail - gap) / 2.0).max(120.0);
            (half, half)
        } else {
            (200.0, 232.0)
        }
    } else {
        (avail.min(200.0), 0.0)
    };
    let row_w = if primary_label.is_some() {
        back_w + primary_w + gap
    } else {
        back_w
    };
    let padding = ((avail - row_w) / 2.0).max(0.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(padding);
        let back_clicked = icon_nav_button(
            ui,
            back_w,
            btn_h,
            NavButtonIcon::ArrowLeft,
            back_label,
            BRAND_MINT,
            BRAND_TEAL,
            BRAND_NAVY,
            true,
        );
        let primary_clicked = if let Some(label) = primary_label {
            ui.add_space(gap);
            icon_nav_button(
                ui,
                primary_w,
                btn_h,
                NavButtonIcon::ArrowRight,
                label,
                BRAND_EMERALD,
                BRAND_EMERALD,
                BRAND_WHITE,
                primary_enabled,
            )
        } else {
            false
        };
        (back_clicked, primary_clicked)
    })
    .inner
}

/// Keyboard QWERTY on-screen ter-embed untuk input teks pada layar sentuh kiosk.
/// Mengembalikan `true` jika tombol Selesai/Tutup ditekan.
#[allow(clippy::cast_precision_loss)]
#[allow(clippy::too_many_lines)]
fn qwerty_keyboard(ui: &mut egui::Ui, value: &mut String, lang: Language) -> bool {
    let is_id = lang == Language::Id;
    let mut done = false;
    let gap = SPACE_XS;
    let key_h = 44.0_f32;

    let key_btn = |ui: &mut egui::Ui,
                   label: &str,
                   w: f32,
                   fill: egui::Color32,
                   stroke: egui::Color32,
                   fg: egui::Color32|
     -> bool {
        let resp = ui.add_sized(
            [w, key_h],
            egui::Button::new(egui::RichText::new(label).font(font_bold(14.0)).color(fg))
                .fill(fill)
                .corner_radius(RADIUS_CONTROL)
                .stroke(egui::Stroke::new(1.0_f32, stroke)),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.clicked()
    };

    egui::Frame::new()
        .fill(egui::Color32::from_rgb(236, 243, 240))
        .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
        .corner_radius(RADIUS_CARD_MD)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            let avail = ui.available_width();
            let key_w = ((avail - gap * 10.0).max(0.0)) / 13.0;
            let backspace_w = key_w * 3.0;
            ui.set_width(avail);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = SPACE_XS;
                let top_row = ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"];
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (i, ch) in top_row.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(gap);
                        }
                        if key_btn(ui, ch, key_w, BRAND_WHITE, BRAND_BORDER, BRAND_NAVY) {
                            value.push_str(ch);
                        }
                    }
                    ui.add_space(gap);
                    if key_btn(
                        ui,
                        "⌫ Backspace",
                        backspace_w,
                        BRAND_MINT,
                        BRAND_BORDER,
                        BRAND_NAVY,
                    ) {
                        value.pop();
                    }
                });

                let middle_row = ["A", "S", "D", "F", "G", "H", "J", "K", "L"];
                let middle_pad = key_w * 0.5;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(middle_pad);
                    for (i, ch) in middle_row.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(gap);
                        }
                        if key_btn(ui, ch, key_w, BRAND_WHITE, BRAND_BORDER, BRAND_NAVY) {
                            value.push_str(ch);
                        }
                    }
                });

                let bottom_row = ["Z", "X", "C", "V", "B", "N", "M"];
                let bottom_pad = key_w * 1.5;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(bottom_pad);
                    for (i, ch) in bottom_row.iter().enumerate() {
                        if i > 0 {
                            ui.add_space(gap);
                        }
                        if key_btn(ui, ch, key_w, BRAND_WHITE, BRAND_BORDER, BRAND_NAVY) {
                            value.push_str(ch);
                        }
                    }
                });

                // Baris aksi memanfaatkan lebar penuh; Backspace ada di samping P.
                let action_avail = (avail - gap).max(0.0);
                let space_w = action_avail * 0.68;
                let done_w = action_avail - space_w;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if key_btn(
                        ui,
                        if is_id { "Spasi" } else { "Space" },
                        space_w,
                        BRAND_WHITE,
                        BRAND_BORDER,
                        BRAND_NAVY,
                    ) {
                        value.push(' ');
                    }
                    ui.add_space(gap);
                    if key_btn(
                        ui,
                        if is_id { "Selesai" } else { "Done" },
                        done_w,
                        BRAND_EMERALD,
                        BRAND_EMERALD,
                        BRAND_WHITE,
                    ) {
                        done = true;
                    }
                });
            });
        });

    done
}

/// Avatar netral untuk foto dokter bila foto belum dimuat atau gagal diunduh.
fn paint_doctor_placeholder(painter: &egui::Painter, rect: egui::Rect, sex: &str, name: &str) {
    painter.rect_filled(rect, RADIUS_CONTROL, BRAND_MINT);
    painter.rect_stroke(
        rect,
        RADIUS_CONTROL,
        egui::Stroke::new(1.0_f32, BRAND_BORDER),
        egui::StrokeKind::Inside,
    );
    let initials: String = name
        .split_whitespace()
        .filter(|part| part.chars().next().is_some_and(char::is_alphabetic))
        .take(2)
        .filter_map(|part| part.chars().next())
        .collect::<String>()
        .to_uppercase();
    let label = if initials.is_empty() {
        if sex.eq_ignore_ascii_case("f") {
            "dr.P".to_owned()
        } else {
            "dr.".to_owned()
        }
    } else {
        initials
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_bold(18.0),
        BRAND_EMERALD,
    );
}

fn title_case_day(day: &str) -> String {
    let mut chars = day.trim().chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
}

fn paint_calendar_icon(painter: &egui::Painter, rect: egui::Rect) {
    let icon_color = egui::Color32::from_rgb(74, 133, 218);
    let body = rect.shrink(2.0);
    painter.rect_filled(body, 2.0, BRAND_WHITE);
    painter.rect_stroke(
        body,
        2.0,
        egui::Stroke::new(1.0_f32, icon_color),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            egui::pos2(body.left() + 1.0, body.top() + 4.0),
            egui::pos2(body.right() - 1.0, body.top() + 4.0),
        ],
        egui::Stroke::new(2.0_f32, icon_color),
    );
    for x in [body.left() + 4.0, body.center().x, body.right() - 4.0] {
        painter.circle_filled(egui::pos2(x, body.bottom() - 3.0), 0.8, icon_color);
    }
}

fn doctor_schedule_line(
    ui: &mut egui::Ui,
    day: &str,
    detail: &str,
    color: egui::Color32,
    bold: bool,
) {
    let day = title_case_day(day);
    let text = if day.is_empty() {
        detail.to_owned()
    } else {
        format!("{day}: {detail}")
    };
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), 18.0),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = SPACE_SM;
            let (icon_rect, _) =
                ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            paint_calendar_icon(ui.painter(), icon_rect);
            let rich_text = egui::RichText::new(text).color(color);
            ui.label(if bold {
                rich_text.font(font_bold(13.0))
            } else {
                rich_text.font(egui::FontId::proportional(13.0))
            });
        },
    );
}

fn has_practice_hours(hours: &str) -> bool {
    let hours = hours.trim();
    !hours.is_empty() && hours != "-"
}

fn doctor_schedule_line_count(doc: &jadwal::DoctorSchedule) -> usize {
    doc.jadwal
        .iter()
        .map(|slot| {
            usize::from(has_practice_hours(&slot.jam_praktek_reguler))
                + usize::from(has_practice_hours(&slot.jam_praktek_eksekutif))
        })
        .sum()
}

/// Indikator lingkaran satu langkah stepper: centang bila selesai,
/// nomor bila berlangsung/belum mulai.
fn paint_step_indicator(
    painter: &egui::Painter,
    center: egui::Pos2,
    done: bool,
    active: bool,
    number: usize,
) {
    let fill = if done {
        BRAND_EMERALD
    } else if active {
        BRAND_TEAL
    } else {
        BRAND_BORDER
    };
    painter.circle_filled(center, 20.0, fill);
    if done {
        let stroke = egui::Stroke::new(3.5_f32, BRAND_WHITE);
        painter.line_segment(
            [
                egui::pos2(center.x - 9.0, center.y + 1.0),
                egui::pos2(center.x - 2.0, center.y + 7.0),
            ],
            stroke,
        );
        painter.line_segment(
            [
                egui::pos2(center.x - 2.0, center.y + 7.0),
                egui::pos2(center.x + 10.0, center.y - 8.0),
            ],
            stroke,
        );
    } else {
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            number.to_string(),
            font_bold(18.0),
            if active { BRAND_WHITE } else { BRAND_MUTED },
        );
    }
}

/// Peristiwa dari thread otomatisasi Frista ke UI.
enum FristaEvent {
    Progress(String),
    Done(String),
    Failed(String),
}

type JadwalFetchResult = (String, Result<Vec<jadwal::KlinikJadwal>, String>);
type PhotoFetchResult = (String, Result<egui::ColorImage, String>);

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)]
struct ApmApp {
    branding: Branding,
    textures: Option<AppTextures>,
    language: Language,
    screen: Screen,
    coverage: Option<CoverageType>,
    patient_identifier: String,
    validation_error: Option<String>,
    status_message: Option<String>,
    print_status: String,
    frista_rx: Option<std::sync::mpsc::Receiver<FristaEvent>>,
    process_step: String,
    frista_embedded: bool,
    flow: FlowKind,
    queue_number: String,
    queue_checked: bool,
    maximized_by_embed: bool,
    is_fullscreen: bool,
    focus_input: bool,
    // State layar Jadwal Dokter Hari Ini
    jadwal_config: Option<jadwal::JadwalConfig>,
    selected_hari: String,
    selected_clinic: Option<String>,
    jadwal_search: String,
    show_qwerty: bool,
    jadwal_cache: std::collections::HashMap<String, Vec<jadwal::KlinikJadwal>>,
    jadwal_loading: Option<String>,
    jadwal_error: Option<String>,
    jadwal_rx: Option<std::sync::mpsc::Receiver<JadwalFetchResult>>,
    photo_textures: std::collections::HashMap<String, egui::TextureHandle>,
    photo_failed: std::collections::HashSet<String>,
    photo_in_flight: std::collections::HashSet<String>,
    photo_tx: Option<std::sync::mpsc::Sender<PhotoFetchResult>>,
    photo_rx: Option<std::sync::mpsc::Receiver<PhotoFetchResult>>,
}

impl ApmApp {
    fn open_doctor_schedule(&mut self) {
        if self.selected_hari.is_empty() {
            jadwal::current_hari_wib().clone_into(&mut self.selected_hari);
        }
        self.selected_clinic = None;
        self.jadwal_search.clear();
        self.show_qwerty = false;
        self.screen = Screen::DoctorSchedule;
        let hari = self.selected_hari.clone();
        if !self.jadwal_cache.contains_key(&hari) && self.jadwal_loading.as_deref() != Some(&hari) {
            self.start_fetch_jadwal(&hari, false);
        }
    }

    fn start_fetch_jadwal(&mut self, hari: &str, force: bool) {
        let hari_owned = hari.to_owned();
        if !force && self.jadwal_cache.contains_key(&hari_owned) {
            self.jadwal_error = None;
            return;
        }
        let config = match jadwal::JadwalConfig::load() {
            Ok(cfg) => {
                self.jadwal_config = Some(cfg.clone());
                cfg
            }
            Err(msg) => {
                self.jadwal_loading = None;
                self.jadwal_error = Some(msg);
                return;
            }
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.jadwal_rx = Some(rx);
        self.jadwal_loading = Some(hari_owned.clone());
        self.jadwal_error = None;
        std::thread::spawn(move || {
            let result = jadwal::fetch_jadwal(&config);
            let _ = tx.send((hari_owned, result));
        });
    }

    fn ensure_photo_channel(&mut self) {
        if self.photo_tx.is_none() || self.photo_rx.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            self.photo_tx = Some(tx);
            self.photo_rx = Some(rx);
        }
    }

    fn request_doctor_photo(&mut self, url: &str) {
        if self.photo_textures.contains_key(url)
            || self.photo_failed.contains(url)
            || self.photo_in_flight.contains(url)
        {
            return;
        }
        let Some(config) = self.jadwal_config.clone() else {
            return;
        };
        self.ensure_photo_channel();
        let Some(tx) = self.photo_tx.clone() else {
            return;
        };
        let url_owned = url.to_owned();
        self.photo_in_flight.insert(url_owned.clone());
        std::thread::spawn(move || {
            let res = jadwal::fetch_photo_image(&url_owned, &config);
            let _ = tx.send((url_owned, res));
        });
    }

    fn poll_jadwal(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.jadwal_rx {
            if let Ok((hari, result)) = rx.try_recv() {
                if self.jadwal_loading.as_deref() == Some(&hari) {
                    self.jadwal_loading = None;
                }
                self.jadwal_rx = None;
                match result {
                    Ok(clinics) => {
                        self.jadwal_cache.insert(hari, clinics);
                        self.jadwal_error = None;
                    }
                    Err(err) => {
                        self.jadwal_error = Some(err);
                    }
                }
                ctx.request_repaint();
            }
        }
        if let Some(rx) = &self.photo_rx {
            let mut updated = false;
            while let Ok((url, result)) = rx.try_recv() {
                self.photo_in_flight.remove(&url);
                match result {
                    Ok(image) => {
                        let tex = ctx.load_texture(
                            format!("doc-{url}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.photo_textures.insert(url, tex);
                    }
                    Err(err) => {
                        eprintln!("Peringatan: gagal memuat foto dokter ({url}): {err}");
                        self.photo_failed.insert(url);
                    }
                }
                updated = true;
            }
            if updated {
                ctx.request_repaint();
            }
        }
    }

    fn choose_coverage(&mut self, coverage: CoverageType, flow: FlowKind) {
        self.coverage = Some(coverage);
        self.flow = flow;
        self.patient_identifier.clear();
        self.validation_error = None;
        self.print_status.clear();
        self.focus_input = true;
        self.screen = Screen::Identify;
    }

    fn check_queue(&mut self) {
        if self.queue_number.trim().is_empty() {
            self.validation_error = Some("Nomor urut poli wajib diisi.".to_owned());
            self.queue_checked = false;
        } else {
            self.validation_error = None;
            self.queue_checked = true;
        }
    }

    fn submit_identifier(&mut self) {
        let branding = self.branding.clone();
        self.submit_identifier_with(move |number, progress| {
            frista::fill_bpjs_number_and_capture_with_progress(number, progress)
                .map_err(|e| e.to_string())?;
            // Verifikasi berhasil: cetak label draft ke printer thermal.
            // Kegagalan cetak tidak membatalkan keberhasilan verifikasi.
            let (time_str, date_str) = current_wib_datetime(Language::Id);
            let datetime = format!("{date_str} {time_str}");
            let footer_line = branding
                .footer_lines
                .first()
                .cloned()
                .unwrap_or_default();
            Ok(match printer::print_success_label(
                number,
                &branding.rs_name,
                &footer_line,
                &datetime,
            ) {
                Ok(()) => "Label verifikasi telah dicetak ke printer.".to_owned(),
                Err(reason) => format!(
                    "Label gagal dicetak: {reason} Minta bantuan petugas untuk bukti verifikasi."
                ),
            })
        });
    }

    fn submit_identifier_with(
        &mut self,
        fill_frista: impl FnOnce(&str, &mut dyn FnMut(&str)) -> Result<String, String> + Send + 'static,
    ) {
        if let Err(message) = validate_identifier(&self.patient_identifier) {
            self.validation_error = Some(message.to_owned());
            return;
        }

        let coverage = self.coverage;
        if coverage == Some(CoverageType::Bpjs) {
            if let Err(e) = frista::validate_bpjs_number(&self.patient_identifier) {
                self.validation_error = Some(e.to_string());
                return;
            }
        }

        let identifier = self.patient_identifier.trim().to_owned();
        self.patient_identifier.clear();
        self.validation_error = None;
        self.status_message = None;

        if coverage == Some(CoverageType::Bpjs) {
            // Otomatisasi Frista berjalan di thread latar agar UI tetap
            // responsif; kemajuannya ditampilkan di layar proses.
            let (tx, rx) = std::sync::mpsc::channel::<FristaEvent>();
            self.frista_rx = Some(rx);
            "Mempersiapkan Frista...".clone_into(&mut self.process_step);
            self.screen = Screen::FristaProcess;
            std::thread::spawn(move || {
                let mut progress = |message: &str| {
                    let _ = tx.send(FristaEvent::Progress(message.to_owned()));
                };
                let event = match fill_frista(&identifier, &mut progress) {
                    Ok(print_message) => FristaEvent::Done(print_message),
                    Err(reason) => FristaEvent::Failed(reason),
                };
                let _ = tx.send(event);
            });
        } else {
            self.screen = Screen::IntegrationUnavailable;
        }
    }

    fn poll_frista_progress(&mut self) {
        let Some(rx) = &self.frista_rx else {
            return;
        };
        loop {
            match rx.try_recv() {
                Ok(FristaEvent::Progress(message)) => {
                    self.process_step = message;
                }
                Ok(FristaEvent::Done(print_message)) => {
                    self.frista_rx = None;
                    let _ = frista::unembed_and_hide_frista();
                    self.frista_embedded = false;
                    self.print_status = print_message;
                    self.screen = Screen::Success;
                    break;
                }
                Ok(FristaEvent::Failed(reason)) => {
                    self.frista_rx = None;
                    let _ = frista::unembed_and_hide_frista();
                    self.frista_embedded = false;
                    self.screen = Screen::IntegrationUnavailable;
                    self.status_message = Some(format!(
                        "Verifikasi wajah belum berhasil: {reason} Silakan minta bantuan petugas."
                    ));
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.frista_rx = None;
                    let _ = frista::unembed_and_hide_frista();
                    self.frista_embedded = false;
                    self.screen = Screen::IntegrationUnavailable;
                    self.status_message = Some(
                        "Proses Frista berhenti tiba-tiba. Silakan minta bantuan petugas."
                            .to_owned(),
                    );
                    break;
                }
            }
        }
    }

    fn return_to_welcome(&mut self) {
        if self.frista_embedded || self.frista_rx.is_some() {
            let _ = frista::unembed_and_hide_frista();
            self.frista_embedded = false;
        }
        self.patient_identifier.clear();
        self.validation_error = None;
        self.status_message = None;
        self.print_status.clear();
        self.frista_rx = None;
        self.process_step.clear();
        self.coverage = None;
        self.flow = FlowKind::default();
        self.queue_number.clear();
        self.queue_checked = false;
        self.focus_input = false;
        self.screen = Screen::Welcome;
    }

    #[allow(clippy::too_many_lines)]
    fn show_header_bar(&mut self, context: &egui::Context) {
        let (time_str, date_str) = current_wib_datetime(self.language);
        let is_tablet = context.screen_rect().width() < 920.0;
        let header_h = 84.0;
        let h_margin: i8 = 24;

        egui::TopBottomPanel::top("apm-header")
            .exact_height(header_h)
            .frame(egui::Frame::new().fill(BRAND_EMERALD))
            .show(context, |ui| {
                let panel_rect = ui.max_rect();
                // Garis aksen Warm Gold di tepi bawah header.
                let gold_h = 4.0;
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(panel_rect.left(), panel_rect.bottom() - gold_h),
                        panel_rect.right_bottom(),
                    ),
                    0.0,
                    BRAND_GOLD,
                );

                // Pusat vertikal area emerald (di atas garis emas).
                let center_y = panel_rect.top() + (panel_rect.height() - gold_h) * 0.5;
                let pad_x = f32::from(h_margin);

                // Sisi kiri: Logo yayasan (sudut melengkung) + judul + subjudul (rata tengah vertikal).
                let mut left_x = panel_rect.left() + pad_x;
                if let Some(textures) = &self.textures {
                    let logo_size = 52.0;
                    let logo_rect = egui::Rect::from_center_size(
                        egui::pos2(left_x + logo_size * 0.5, center_y),
                        egui::vec2(logo_size, logo_size),
                    );
                    ui.painter().image(
                        textures.logo.id(),
                        logo_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    left_x += logo_size + SPACE_MD;
                }

                let (title_text, title_size, sub_text, sub_size) = if is_tablet {
                    (
                        self.branding.rs_name.to_uppercase(),
                        17.0_f32,
                        "Anjungan Pendaftaran Mandiri",
                        12.0_f32,
                    )
                } else {
                    (
                        self.branding.header_title.clone(),
                        19.0_f32,
                        self.branding.header_subtitle.as_str(),
                        13.0_f32,
                    )
                };
                let title_galley =
                    ui.painter()
                        .layout_no_wrap(title_text, font_bold(title_size), BRAND_WHITE);
                let sub_galley = ui.painter().layout_no_wrap(
                    sub_text.to_owned(),
                    egui::FontId::proportional(sub_size),
                    HEADER_SUBTITLE,
                );
                let line_gap = 2.0_f32;
                let left_text_h = title_galley.size().y + line_gap + sub_galley.size().y;
                let left_top_y = center_y - left_text_h * 0.5;
                let sub_y = left_top_y + title_galley.size().y + line_gap;
                ui.painter()
                    .galley(egui::pos2(left_x, left_top_y), title_galley, BRAND_WHITE);
                ui.painter()
                    .galley(egui::pos2(left_x, sub_y), sub_galley, HEADER_SUBTITLE);

                // Sisi kanan: Tombol layar penuh, ganti bahasa, beranda, serta jam & tanggal (rata tengah vertikal).
                let util_btn = 40.0_f32;
                let mut right_x = panel_rect.right() - pad_x;

                // Tombol ikon Fullscreen / Exit Fullscreen.
                let fs_rect = egui::Rect::from_min_size(
                    egui::pos2(right_x - util_btn, center_y - util_btn * 0.5),
                    egui::vec2(util_btn, util_btn),
                );
                let fs_resp = ui.interact(fs_rect, ui.id().with("header-fs"), egui::Sense::click());
                let fs_bg = if fs_resp.hovered() {
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 52)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                };
                ui.painter().rect_filled(fs_rect, RADIUS_CONTROL, fs_bg);
                ui.painter().rect_stroke(
                    fs_rect,
                    RADIUS_CONTROL,
                    egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 130),
                    ),
                    egui::StrokeKind::Inside,
                );
                paint_fullscreen_icon(
                    ui.painter(),
                    fs_rect.center(),
                    self.is_fullscreen,
                    BRAND_WHITE,
                );
                let fs_tip = match (self.language, self.is_fullscreen) {
                    (Language::Id, false) => "Layar penuh",
                    (Language::Id, true) => "Keluar layar penuh",
                    (Language::En, false) => "Fullscreen",
                    (Language::En, true) => "Exit fullscreen",
                };
                if fs_resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if fs_resp.on_hover_text(fs_tip).clicked() {
                    self.is_fullscreen = !self.is_fullscreen;
                    context
                        .send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_fullscreen));
                }
                right_x = fs_rect.left() - SPACE_SM;

                // Tombol ganti bahasa (ID / EN).
                let lang_w = 100.0_f32;
                let lang_rect = egui::Rect::from_min_size(
                    egui::pos2(right_x - lang_w, center_y - util_btn * 0.5),
                    egui::vec2(lang_w, util_btn),
                );
                let lang_resp =
                    ui.interact(lang_rect, ui.id().with("header-lang"), egui::Sense::click());
                let lang_bg = if lang_resp.hovered() {
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 48)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                };
                ui.painter().rect_filled(lang_rect, RADIUS_CONTROL, lang_bg);
                ui.painter().rect_stroke(
                    lang_rect,
                    RADIUS_CONTROL,
                    egui::Stroke::new(
                        1.0_f32,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 130),
                    ),
                    egui::StrokeKind::Inside,
                );
                let lang_galley = ui.painter().layout_no_wrap(
                    self.language.code().to_owned(),
                    font_bold(13.0),
                    BRAND_WHITE,
                );
                let icon_w = if self.textures.is_some() {
                    ICON_SM + SPACE_XS
                } else {
                    0.0
                };
                let lang_total_w = icon_w + lang_galley.size().x;
                let lang_start_x = lang_rect.center().x - lang_total_w * 0.5;
                if let Some(textures) = &self.textures {
                    let icon_rect = egui::Rect::from_center_size(
                        egui::pos2(lang_start_x + ICON_SM * 0.5, center_y),
                        egui::vec2(ICON_SM, ICON_SM),
                    );
                    ui.painter().image(
                        textures.icon_globe.id(),
                        icon_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                }
                ui.painter().galley(
                    egui::pos2(lang_start_x + icon_w, center_y - lang_galley.size().y * 0.5),
                    lang_galley,
                    BRAND_WHITE,
                );
                if lang_resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if lang_resp.clicked() {
                    self.language.toggle();
                }
                right_x = lang_rect.left() - SPACE_SM;

                // Tombol ikon Beranda (tanpa teks) di header saat bukan di layar utama.
                if !matches!(self.screen, Screen::Welcome) {
                    let home_rect = egui::Rect::from_min_size(
                        egui::pos2(right_x - util_btn, center_y - util_btn * 0.5),
                        egui::vec2(util_btn, util_btn),
                    );
                    let home_resp =
                        ui.interact(home_rect, ui.id().with("header-home"), egui::Sense::click());
                    let home_bg = if home_resp.hovered() {
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 52)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28)
                    };
                    ui.painter().rect_filled(home_rect, RADIUS_CONTROL, home_bg);
                    ui.painter().rect_stroke(
                        home_rect,
                        RADIUS_CONTROL,
                        egui::Stroke::new(
                            1.0_f32,
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 130),
                        ),
                        egui::StrokeKind::Inside,
                    );
                    if let Some(textures) = &self.textures {
                        let icon_rect = egui::Rect::from_center_size(
                            home_rect.center(),
                            egui::vec2(ICON_SM, ICON_SM),
                        );
                        ui.painter().image(
                            textures.icon_beranda.id(),
                            icon_rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    let home_tip = match self.language {
                        Language::Id => "Beranda",
                        Language::En => "Home",
                    };
                    if home_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if home_resp.on_hover_text(home_tip).clicked() {
                        self.return_to_welcome();
                    }
                    right_x = home_rect.left() - SPACE_SM;
                }

                // Jam & hari tanggal rata kanan serta rata tengah vertikal.
                let clock_right = right_x - SPACE_SM;
                let time_galley =
                    ui.painter()
                        .layout_no_wrap(time_str, font_bold(24.0), BRAND_WHITE);
                let date_galley = ui.painter().layout_no_wrap(
                    date_str,
                    egui::FontId::proportional(12.5),
                    HEADER_SUBTITLE,
                );
                let clock_total_h = time_galley.size().y + line_gap + date_galley.size().y;
                let clock_top_y = center_y - clock_total_h * 0.5;
                let date_y = clock_top_y + time_galley.size().y + line_gap;
                ui.painter().galley(
                    egui::pos2(clock_right - time_galley.size().x, clock_top_y),
                    time_galley,
                    BRAND_WHITE,
                );
                ui.painter().galley(
                    egui::pos2(clock_right - date_galley.size().x, date_y),
                    date_galley,
                    HEADER_SUBTITLE,
                );
            });
    }

    #[allow(clippy::cast_precision_loss)]
    fn show_footer_bar(&self, context: &egui::Context) {
        let footer_height = 16.0 + self.branding.footer_lines.len() as f32 * 22.0;
        egui::TopBottomPanel::bottom("apm-footer")
            .exact_height(footer_height)
            .frame(egui::Frame::new().fill(BRAND_WHITE))
            .show(context, |ui| {
                let panel_rect = ui.max_rect();
                ui.painter().line_segment(
                    [panel_rect.left_top(), panel_rect.right_top()],
                    egui::Stroke::new(1.0_f32, BRAND_BORDER),
                );
                let font = egui::FontId::proportional(13.0);
                let gap = 4.0_f32;
                let galleys: Vec<_> = self
                    .branding
                    .footer_lines
                    .iter()
                    .map(|line| {
                        ui.painter()
                            .layout_no_wrap(line.clone(), font.clone(), BRAND_MUTED)
                    })
                    .collect();
                let total_h: f32 = galleys.iter().map(|g| g.size().y).sum::<f32>()
                    + gap * galleys.len().saturating_sub(1) as f32;
                let mut y = panel_rect.center().y - total_h * 0.5;
                for galley in galleys {
                    let x = panel_rect.center().x - galley.size().x * 0.5;
                    let h = galley.size().y;
                    ui.painter().galley(egui::pos2(x, y), galley, BRAND_MUTED);
                    y += h + gap;
                }
            });
    }
}

impl eframe::App for ApmApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        static LIGHT_TITLE_BAR: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if !LIGHT_TITLE_BAR.load(std::sync::atomic::Ordering::Relaxed)
            && frista::force_light_title_bar()
        {
            LIGHT_TITLE_BAR.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.poll_frista_progress();
        self.poll_jadwal(context);
        if matches!(self.screen, Screen::FristaProcess) {
            context.request_repaint_after(std::time::Duration::from_millis(200));
        } else if self.jadwal_loading.is_some() || !self.photo_in_flight.is_empty() {
            context.request_repaint_after(std::time::Duration::from_millis(120));
        } else {
            // Segarkan jam digital WIB secara berkala.
            context.request_repaint_after(std::time::Duration::from_secs(10));
            if self.frista_embedded || self.maximized_by_embed {
                if self.frista_embedded {
                    let _ = frista::unembed_and_hide_frista();
                    self.frista_embedded = false;
                }
                if self.maximized_by_embed {
                    if !self.is_fullscreen {
                        context.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    }
                    self.maximized_by_embed = false;
                }
            }
        }

        self.show_header_bar(context);
        self.show_footer_bar(context);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BRAND_BACKGROUND))
            .show(context, |ui| {
                if let Some(textures) = &self.textures {
                    paint_background_cover(ui.painter(), ui.max_rect(), &textures.background);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(16.0);
                            match self.screen {
                                Screen::Welcome => self.show_welcome(ui),
                                Screen::Identify => self.show_identification(ui),
                                Screen::FristaProcess => self.show_frista_process(ui),
                                Screen::Success => self.show_success(ui),
                                Screen::CheckQueue => self.show_check_queue(ui),
                                Screen::DoctorSchedule => self.show_doctor_schedule(ui),
                                Screen::IntegrationUnavailable => self.show_integration_status(ui),
                                Screen::InfoOverlay(topic) => self.show_info_overlay(ui, topic),
                            }
                            ui.add_space(16.0);
                        });
                    });
            });
    }
}

impl ApmApp {
    /// Stepper pola "Title & Status".
    fn show_stepper(&mut self, ui: &mut egui::Ui) {
        let Some((steps, current)) =
            stepper_state(self.flow, &self.screen, self.coverage, self.queue_checked)
        else {
            return;
        };
        let title_font = font_bold(17.0);
        let status_font = font_medium(13.5);
        let status_text = |index: usize| -> &'static str {
            match index.cmp(&current) {
                std::cmp::Ordering::Less => "Selesai",
                std::cmp::Ordering::Equal => "Berlangsung",
                std::cmp::Ordering::Greater => "Belum mulai",
            }
        };
        let column_widths: Vec<f32> = steps
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let title_w = ui.fonts(|fonts| {
                    fonts
                        .layout_no_wrap((*label).to_owned(), title_font.clone(), BRAND_NAVY)
                        .size()
                        .x
                });
                let status_w = ui.fonts(|fonts| {
                    fonts
                        .layout_no_wrap(
                            status_text(index).to_owned(),
                            status_font.clone(),
                            BRAND_NAVY,
                        )
                        .size()
                        .x
                });
                title_w.max(status_w).max(44.0)
            })
            .collect();
        let separator_w = 52.0;
        let gaps = u16::try_from(steps.len().saturating_sub(1)).unwrap_or(0);
        let total: f32 = column_widths.iter().sum::<f32>() + (separator_w + 8.0) * f32::from(gaps);
        let leading = ((ui.available_width() - total) / 2.0).max(0.0);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
            ui.add_space(leading);
            for (index, label) in steps.iter().enumerate() {
                let done = index < current;
                let active = index == current;
                let title_color = if active || done {
                    BRAND_NAVY
                } else {
                    BRAND_MUTED
                };
                let status_color = match index.cmp(&current) {
                    std::cmp::Ordering::Less => BRAND_EMERALD,
                    std::cmp::Ordering::Equal => BRAND_TEAL,
                    std::cmp::Ordering::Greater => BRAND_MUTED,
                };
                let column_w = column_widths[index];
                let (column, _response) =
                    ui.allocate_exact_size(egui::vec2(column_w, 86.0), egui::Sense::hover());
                let painter = ui.painter();
                paint_step_indicator(
                    painter,
                    egui::pos2(column.center().x, column.top() + 20.0),
                    done,
                    active,
                    index + 1,
                );
                painter.text(
                    egui::pos2(column.center().x, column.top() + 44.0),
                    egui::Align2::CENTER_TOP,
                    *label,
                    title_font.clone(),
                    title_color,
                );
                painter.text(
                    egui::pos2(column.center().x, column.top() + 66.0),
                    egui::Align2::CENTER_TOP,
                    status_text(index),
                    status_font.clone(),
                    status_color,
                );
                if index + 1 < steps.len() {
                    let (rect, _response) =
                        ui.allocate_exact_size(egui::vec2(separator_w, 40.0), egui::Sense::hover());
                    let y = rect.center().y;
                    let color = if done { BRAND_TEAL } else { BRAND_BORDER };
                    ui.painter().line_segment(
                        [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                        egui::Stroke::new(3.0_f32, color),
                    );
                }
            }
        });
        ui.add_space(12.0);
    }

    #[allow(
        clippy::too_many_lines,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss
    )]
    fn show_welcome(&mut self, ui: &mut egui::Ui) {
        let available_width = ui.available_width();
        let card_gap_x = SPACE_2XL;
        let card_gap_y = SPACE_XL;
        let max_card_w = ((available_width - SPACE_2XL - card_gap_x) / 2.0).max(220.0);
        let width = card_width(available_width).min(max_card_w);
        let container_w = (width * 2.0 + card_gap_x).min(available_width - SPACE_2XL);
        let row_padding = ((available_width - container_w) / 2.0).max(0.0);

        let is_id = self.language == Language::Id;
        let greeting = if is_id {
            format!(
                "Assalamu'alaikum, Selamat Datang di {}",
                self.branding.rs_name
            )
        } else {
            format!("Assalamu'alaikum, Welcome to {}", self.branding.rs_name)
        };
        let greeting_sub = if is_id {
            "Silakan sentuh menu pendaftaran di bawah ini untuk memulai"
        } else {
            "Please touch a registration menu below to begin"
        };

        // 1. Hero Greeting terbuka (tanpa kotak kartu agar menjadi fokus visual utama).
        let extra_top = ((ui.available_height() - 680.0) * 0.2).clamp(0.0, SPACE_2XL);
        if extra_top > 0.0 {
            ui.add_space(extra_top);
        }
        let hero_size = 26.0;
        let sub_size = 15.0;

        let (t1, d1, b1) = if is_id {
            (
                "DAFTAR HARI INI",
                "Khusus Pasien Umum\n(Pasien Baru & Pasien Lama)",
                "MULAI DAFTAR",
            )
        } else {
            (
                "REGISTER TODAY",
                "General Patients Only\n(New & Returning Patients)",
                "START REGISTRATION",
            )
        };
        let (t2, d2, b2) = if is_id {
            (
                "CHECK-IN PASIEN UMUM",
                "Konfirmasi Kedatangan &\nCetak Nomor Antrean",
                "CHECK-IN SEKARANG",
            )
        } else {
            (
                "GENERAL CHECK-IN",
                "Confirm Arrival &\nPrint Queue Number",
                "CHECK-IN NOW",
            )
        };
        let (t3, d3, b3) = if is_id {
            (
                "CHECK-IN MOBILE JKN / BOOKING",
                "Scan QR Code Booking atau\nInput Kode Referensi",
                "SCAN QR / CHECK-IN",
            )
        } else {
            (
                "MOBILE JKN / BOOKING CHECK-IN",
                "Scan Booking QR Code or\nEnter Reference Code",
                "SCAN QR / CHECK-IN",
            )
        };
        let (t4, d4, b4) = if is_id {
            (
                "CETAK ULANG BUKTI & ANTREAN",
                "Cetak Ulang Bukti Registrasi &\nTiket Antrean",
                "CETAK SEKARANG",
            )
        } else {
            (
                "REPRINT RECEIPT & QUEUE",
                "Reprint Registration Proof &\nQueue Ticket",
                "PRINT NOW",
            )
        };

        let mut daftar_clicked = false;
        let mut checkin_umum_clicked = false;
        let mut checkin_bpjs_clicked = false;
        let mut reprint_clicked = false;
        let mut jadwal_clicked = false;
        let mut kamar_clicked = false;
        let mut bantuan_clicked = false;

        // Animasi Shine Effect bergantian satu per satu antar 4 kartu:
        // durasi sapuan 2.8 detik, jeda antar kartu 4.0 detik (3–5s), siklus total 16.0 detik.
        let now = ui.input(|i| i.time) as f32;
        let sweep_secs = 2.8_f32;
        let delay_secs = 4.0_f32;
        let cycle_secs = delay_secs * 4.0;
        let card_shine = |index: usize| -> Option<f32> {
            let phase = (now - index as f32 * delay_secs).rem_euclid(cycle_secs);
            if (0.0..sweep_secs).contains(&phase) {
                Some(phase / sweep_secs)
            } else {
                None
            }
        };
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));

        let card_h = 196.0;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(row_padding);
            ui.vertical(|ui| {
                ui.set_width(container_w);
                ui.spacing_mut().item_spacing.y = 0.0;

                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(&greeting)
                            .font(font_bold(hero_size))
                            .color(BRAND_NAVY),
                    );
                    ui.add_space(SPACE_XS);
                    ui.label(
                        egui::RichText::new(greeting_sub)
                            .font(egui::FontId::proportional(sub_size))
                            .color(BRAND_MUTED),
                    );
                });
                ui.add_space(SPACE_XL);

                // 2. Grid 4 Kartu Menu Utama (2×2 desktop & tablet).
                let (row_rect, _response) =
                    ui.allocate_exact_size(egui::vec2(container_w, card_h), egui::Sense::hover());
                let left_rect = egui::Rect::from_min_size(row_rect.min, egui::vec2(width, card_h));
                let right_rect = egui::Rect::from_min_size(
                    egui::pos2(row_rect.min.x + width + card_gap_x, row_rect.min.y),
                    egui::vec2(width, card_h),
                );
                let mut left_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(left_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Min)),
                );
                daftar_clicked = menu_card(
                    &mut left_ui,
                    width,
                    card_h,
                    self.textures.as_ref().map(|t| &t.card_daftar),
                    t1,
                    d1,
                    b1,
                    BRAND_GOLD,
                    card_shine(0),
                );
                let mut right_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(right_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Min)),
                );
                checkin_umum_clicked = menu_card(
                    &mut right_ui,
                    width,
                    card_h,
                    self.textures.as_ref().map(|t| &t.card_checkin_umum),
                    t2,
                    d2,
                    b2,
                    BRAND_EMERALD,
                    card_shine(1),
                );
                ui.add_space(card_gap_y);
                let (bpjs_row_rect, _response_bpjs) =
                    ui.allocate_exact_size(egui::vec2(container_w, card_h), egui::Sense::hover());
                let bpjs_card_rect =
                    egui::Rect::from_min_size(bpjs_row_rect.min, egui::vec2(width, card_h));
                let reprint_card_rect = egui::Rect::from_min_size(
                    egui::pos2(
                        bpjs_row_rect.min.x + width + card_gap_x,
                        bpjs_row_rect.min.y,
                    ),
                    egui::vec2(width, card_h),
                );
                let mut bpjs_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(bpjs_card_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Min)),
                );
                checkin_bpjs_clicked = menu_card(
                    &mut bpjs_ui,
                    width,
                    card_h,
                    self.textures.as_ref().map(|t| &t.card_mobile_jkn),
                    t3,
                    d3,
                    b3,
                    BRAND_TEAL,
                    card_shine(2),
                );
                let mut reprint_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(reprint_card_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Min)),
                );
                reprint_clicked = menu_card(
                    &mut reprint_ui,
                    width,
                    card_h,
                    self.textures.as_ref().map(|t| &t.card_cetak_ulang),
                    t4,
                    d4,
                    b4,
                    BRAND_NAVY,
                    card_shine(3),
                );

                ui.add_space(SPACE_XL);

                // 3. Strip Instruksi Scanner (latar mint lembut tanpa bayangan/border tebal agar beda dari kartu menu).
                let scanner_text = if is_id {
                    "Tempatkan Barcode / QR Code / e-KTP pada scanner di bawah layar"
                } else {
                    "Place your Barcode / QR Code / e-KTP on the scanner below the screen"
                };
                egui::Frame::new()
                    .fill(BRAND_MINT)
                    .corner_radius(RADIUS_CARD_MD)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        let inner_total = (container_w - SPACE_2XL).max(0.0);
                        ui.set_width(inner_total);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let text_w = ui.fonts(|f| {
                                f.layout_no_wrap(
                                    scanner_text.to_owned(),
                                    font_medium(14.0),
                                    BRAND_NAVY,
                                )
                                .size()
                                .x
                            });
                            let icon_w = if self.textures.is_some() {
                                ICON_LG + SPACE_MD
                            } else {
                                0.0
                            };
                            ui.add_space(((inner_total - (icon_w + text_w)) / 2.0).max(0.0));
                            if let Some(textures) = &self.textures {
                                ui.add(egui::Image::new((
                                    textures.scanner.id(),
                                    egui::vec2(ICON_LG, ICON_LG),
                                )));
                                ui.add_space(SPACE_MD);
                            }
                            ui.label(
                                egui::RichText::new(scanner_text)
                                    .font(font_medium(14.0))
                                    .color(BRAND_NAVY),
                            );
                        });
                    });

                ui.add_space(SPACE_LG);

                // 4. Tingkat menu sekunder: label sub-bagian + inden halus (aturan #11 & #12).
                let secondary_indent = SPACE_LG;
                let secondary_w = (container_w - secondary_indent).max(200.0);
                let secondary_title = if is_id {
                    "Informasi & Bantuan"
                } else {
                    "Information & Assistance"
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(secondary_indent);
                    ui.label(
                        egui::RichText::new(secondary_title)
                            .font(font_medium(13.0))
                            .color(BRAND_MUTED),
                    );
                });
                ui.add_space(SPACE_SM);

                let (q1, q2, q3) = if is_id {
                    (
                        "Jadwal Dokter\nHari Ini",
                        "Informasi\nKamar",
                        "Bantuan\nPetugas",
                    )
                } else {
                    (
                        "Today's Doctor\nSchedule",
                        "Room\nAvailability",
                        "Staff\nAssistance",
                    )
                };
                let quick_gap = SPACE_LG;
                let quick_w = ((secondary_w - quick_gap * 2.0) / 3.0).max(150.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(secondary_indent);
                    jadwal_clicked = quick_info_card(
                        ui,
                        quick_w,
                        self.textures.as_ref().map(|t| &t.info_jadwal),
                        q1,
                    );
                    ui.add_space(quick_gap);
                    kamar_clicked = quick_info_card(
                        ui,
                        quick_w,
                        self.textures.as_ref().map(|t| &t.info_kamar),
                        q2,
                    );
                    ui.add_space(quick_gap);
                    bantuan_clicked = quick_info_card(
                        ui,
                        quick_w,
                        self.textures.as_ref().map(|t| &t.info_bantuan),
                        q3,
                    );
                });
            });
        });

        if daftar_clicked {
            self.choose_coverage(CoverageType::General, FlowKind::DaftarUmum);
        } else if checkin_umum_clicked {
            self.choose_coverage(CoverageType::General, FlowKind::CheckinGeneral);
        } else if checkin_bpjs_clicked {
            self.choose_coverage(CoverageType::Bpjs, FlowKind::CheckinBpjs);
        } else if reprint_clicked {
            self.flow = FlowKind::CekNomorUrut;
            self.queue_number.clear();
            self.queue_checked = false;
            self.validation_error = None;
            self.focus_input = true;
            self.screen = Screen::CheckQueue;
        } else if jadwal_clicked {
            self.open_doctor_schedule();
        } else if kamar_clicked {
            self.screen = Screen::InfoOverlay(InfoTopic::RoomAvailability);
        } else if bantuan_clicked {
            self.screen = Screen::InfoOverlay(InfoTopic::StaffAssistance);
        }
    }

    fn show_content_card(
        ui: &mut egui::Ui,
        max_width: f32,
        add_contents: impl FnOnce(&mut egui::Ui),
    ) {
        let card_w = max_width.min((ui.available_width() - SPACE_2XL).max(260.0));
        let pad = ((ui.available_width() - card_w) / 2.0).max(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(pad);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 245))
                .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
                .corner_radius(RADIUS_CARD_LG)
                .inner_margin(egui::Margin::symmetric(24, 24))
                .show(ui, |ui| {
                    ui.set_width((card_w - 48.0).max(200.0));
                    ui.vertical_centered(add_contents);
                });
        });
    }

    #[allow(clippy::too_many_lines)]
    fn show_check_queue(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        let is_id = self.language == Language::Id;
        let title = if is_id {
            "Cetak Ulang Bukti & Nomor Antrean"
        } else {
            "Reprint Receipt & Queue Number"
        };
        let prompt = if is_id {
            "Masukkan nomor urut poli / nomor rekam medis:"
        } else {
            "Enter queue number / medical record number:"
        };
        let hint = if is_id {
            "Masukkan nomor urut / No. RM Anda"
        } else {
            "Enter queue / MR number"
        };
        let submit_label = if is_id {
            "Cek / Cetak"
        } else {
            "Check / Print"
        };

        let mut input_changed = false;
        let mut keypad_changed = false;
        let mut submitted_by_scan = false;
        let mut back_clicked = false;
        let mut cek_clicked = false;

        let card_w = 840.0_f32.min((ui.available_width() - SPACE_2XL).max(260.0));
        let inner_w = (card_w - 48.0).max(200.0);
        let is_stacked = inner_w < 640.0;
        let pad = ((ui.available_width() - card_w) / 2.0).max(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(pad);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 245))
                .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
                .corner_radius(RADIUS_CARD_LG)
                .inner_margin(egui::Margin::symmetric(24, 24))
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(title)
                                .font(font_bold(if is_stacked { 20.0 } else { 24.0 }))
                                .color(BRAND_NAVY),
                        );
                        ui.add_space(SPACE_SM);
                        ui.label(
                            egui::RichText::new(prompt)
                                .font(egui::FontId::proportional(15.0))
                                .color(BRAND_MUTED),
                        );
                        ui.add_space(SPACE_LG);

                        let keypad_w = 70.0 * 3.0 + 8.0 * 2.0;
                        let (ic, kc, sc) = if is_stacked {
                            let input_w = inner_w.min(400.0);
                            if let Some(textures) = &self.textures {
                                ui.add(egui::Image::new((
                                    textures.card_cetak_ulang.id(),
                                    egui::vec2(ICON_XL, ICON_XL),
                                )));
                                ui.add_space(SPACE_SM);
                            }
                            let should_focus = std::mem::take(&mut self.focus_input);
                            let (ic, sc) = styled_text_input(
                                ui,
                                &mut self.queue_number,
                                input_w,
                                hint,
                                should_focus,
                            );
                            ui.add_space(SPACE_SM);
                            ui.label(
                                egui::RichText::new(
                                    "Ketik melalui keyboard/numpad atau pindai kode.",
                                )
                                .font(egui::FontId::proportional(13.5))
                                .color(BRAND_MUTED),
                            );
                            ui.add_space(SPACE_XL);
                            let kc = ui
                                .horizontal(|ui| {
                                    ui.add_space(((ui.available_width() - keypad_w) / 2.0).max(0.0));
                                    numeric_keypad(ui, &mut self.queue_number)
                                })
                                .inner;
                            (ic, kc, sc)
                        } else {
                            let input_col_w = 400.0_f32.min(inner_w - keypad_w - SPACE_2XL);
                            let row_width = input_col_w + SPACE_2XL + keypad_w;
                            ui.horizontal_top(|ui| {
                                ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));
                                let (ic, sc) = ui
                                    .vertical(|ui| {
                                        ui.set_width(input_col_w);
                                        if let Some(textures) = &self.textures {
                                            ui.add(egui::Image::new((
                                                textures.card_cetak_ulang.id(),
                                                egui::vec2(ICON_XL, ICON_XL),
                                            )));
                                            ui.add_space(SPACE_SM);
                                        }
                                        let should_focus = std::mem::take(&mut self.focus_input);
                                        let (ic, sc) = styled_text_input(
                                            ui,
                                            &mut self.queue_number,
                                            input_col_w,
                                            hint,
                                            should_focus,
                                        );
                                        ui.add_space(SPACE_SM);
                                        ui.label(
                                            egui::RichText::new(
                                                "Ketik melalui keyboard/numpad atau pindai kode.",
                                            )
                                            .font(egui::FontId::proportional(13.5))
                                            .color(BRAND_MUTED),
                                        );
                                        (ic, sc)
                                    })
                                    .inner;
                                ui.add_space(SPACE_2XL);
                                let kc = numeric_keypad(ui, &mut self.queue_number);
                                (ic, kc, sc)
                            })
                            .inner
                        };
                        input_changed = ic;
                        keypad_changed = kc;
                        submitted_by_scan = sc;

                        if let Some(message) = &self.validation_error {
                            ui.add_space(SPACE_MD);
                            status_banner(
                                ui,
                                "⚠",
                                message,
                                BRAND_ALERT_BG,
                                BRAND_ALERT_BORDER,
                                BRAND_RED,
                            );
                        }
                        if self.queue_checked {
                            ui.add_space(SPACE_MD);
                            status_banner(
                                ui,
                                "ℹ",
                                "Pencarian nomor urut belum terhubung ke SIMRS. Silakan tanya ke petugas untuk nomor urut Anda.",
                                BRAND_MINT,
                                BRAND_BORDER,
                                BRAND_NAVY,
                            );
                        }
                        ui.add_space(SPACE_XL);
                        let (bc, cc) = navigation_bar(
                            ui,
                            self.language,
                            Some(submit_label),
                            !self.queue_number.trim().is_empty(),
                        );
                        back_clicked = bc;
                        cek_clicked = cc;
                    });
                });
        });

        if input_changed || keypad_changed {
            self.validation_error = None;
            self.queue_checked = false;
        }
        if back_clicked {
            self.return_to_welcome();
        }
        if submitted_by_scan || cek_clicked {
            self.check_queue();
        }
    }

    #[allow(clippy::too_many_lines)]
    fn show_identification(&mut self, ui: &mut egui::Ui) {
        let Some(coverage) = self.coverage else {
            self.return_to_welcome();
            return;
        };

        self.show_stepper(ui);
        let is_bpjs = coverage == CoverageType::Bpjs;
        let is_id = self.language == Language::Id;
        let hint = if is_bpjs {
            if is_id {
                "No. Kartu BPJS / NIK"
            } else {
                "BPJS Card No. / NIK"
            }
        } else if is_id {
            "Masukkan NIK / No. RM"
        } else {
            "Enter NIK / Medical Record No."
        };
        let submit_label = if is_id { "Lanjutkan" } else { "Continue" };

        let mut input_changed = false;
        let mut keypad_changed = false;
        let mut scanner_submitted = false;
        let mut back_clicked = false;
        let mut submit_clicked = false;

        let card_w = 880.0_f32.min((ui.available_width() - SPACE_2XL).max(260.0));
        let inner_w = (card_w - 48.0).max(200.0);
        let is_stacked = inner_w < 640.0;
        let pad = ((ui.available_width() - card_w) / 2.0).max(0.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(pad);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 245))
                .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
                .corner_radius(RADIUS_CARD_LG)
                .inner_margin(egui::Margin::symmetric(24, 24))
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.vertical_centered(|ui| {
                        let keypad_w = 70.0 * 3.0 + 8.0 * 2.0;
                        let helper_text = if is_bpjs {
                            "Pindai kartu BPJS / e-KTP atau ketik nomornya, lalu lanjutkan."
                        } else {
                            "Ketik atau pindai NIK / No. Rekam Medis Anda, lalu lanjutkan."
                        };
                        let (ic, kc, sc) = if is_stacked {
                            let input_w = inner_w.min(440.0);
                            if let Some(textures) = &self.textures {
                                let tex = if is_bpjs {
                                    &textures.icon_bpjs
                                } else {
                                    &textures.icon_ktp
                                };
                                ui.add(egui::Image::new((tex.id(), egui::vec2(ICON_XL, ICON_XL))));
                                ui.add_space(SPACE_SM);
                            }
                            ui.label(
                                egui::RichText::new(format!("Jalur: {}", coverage.label()))
                                    .font(font_bold(20.0))
                                    .color(BRAND_NAVY),
                            );
                            ui.label(
                                egui::RichText::new(coverage.identifier_label())
                                    .font(egui::FontId::proportional(14.5))
                                    .color(BRAND_MUTED),
                            );
                            ui.add_space(SPACE_LG);
                            let should_focus = std::mem::take(&mut self.focus_input);
                            let (ic, sc) = styled_text_input(
                                ui,
                                &mut self.patient_identifier,
                                input_w,
                                hint,
                                should_focus,
                            );
                            ui.add_space(SPACE_SM);
                            ui.label(
                                egui::RichText::new(helper_text)
                                    .font(egui::FontId::proportional(13.5))
                                    .color(BRAND_MUTED),
                            );
                            ui.add_space(SPACE_XL);
                            let kc = ui
                                .horizontal(|ui| {
                                    ui.add_space(
                                        ((ui.available_width() - keypad_w) / 2.0).max(0.0),
                                    );
                                    numeric_keypad(ui, &mut self.patient_identifier)
                                })
                                .inner;
                            (ic, kc, sc)
                        } else {
                            let input_col_w = 440.0_f32.min(inner_w - keypad_w - SPACE_2XL);
                            let row_width = input_col_w + SPACE_2XL + keypad_w;
                            ui.horizontal_top(|ui| {
                                ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));
                                let (ic, sc) = ui
                                    .vertical(|ui| {
                                        ui.set_width(input_col_w);
                                        ui.horizontal(|ui| {
                                            if let Some(textures) = &self.textures {
                                                let tex = if is_bpjs {
                                                    &textures.icon_bpjs
                                                } else {
                                                    &textures.icon_ktp
                                                };
                                                ui.add(egui::Image::new((
                                                    tex.id(),
                                                    egui::vec2(ICON_XL, ICON_XL),
                                                )));
                                                ui.add_space(SPACE_SM);
                                            }
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "Jalur: {}",
                                                        coverage.label()
                                                    ))
                                                    .font(font_bold(22.0))
                                                    .color(BRAND_NAVY),
                                                );
                                                ui.label(
                                                    egui::RichText::new(
                                                        coverage.identifier_label(),
                                                    )
                                                    .font(egui::FontId::proportional(14.5))
                                                    .color(BRAND_MUTED),
                                                );
                                            });
                                        });
                                        ui.add_space(SPACE_LG);
                                        let should_focus = std::mem::take(&mut self.focus_input);
                                        let (ic, sc) = styled_text_input(
                                            ui,
                                            &mut self.patient_identifier,
                                            input_col_w,
                                            hint,
                                            should_focus,
                                        );
                                        ui.add_space(SPACE_SM);
                                        ui.label(
                                            egui::RichText::new(helper_text)
                                                .font(egui::FontId::proportional(13.5))
                                                .color(BRAND_MUTED),
                                        );
                                        (ic, sc)
                                    })
                                    .inner;
                                ui.add_space(SPACE_2XL);
                                let kc = numeric_keypad(ui, &mut self.patient_identifier);
                                (ic, kc, sc)
                            })
                            .inner
                        };
                        input_changed = ic;
                        keypad_changed = kc;
                        scanner_submitted = sc;

                        if let Some(message) = &self.validation_error {
                            ui.add_space(SPACE_MD);
                            status_banner(
                                ui,
                                "⚠",
                                message,
                                BRAND_ALERT_BG,
                                BRAND_ALERT_BORDER,
                                BRAND_RED,
                            );
                        }
                        ui.add_space(SPACE_XL);
                        let (bc, sc_btn) = navigation_bar(
                            ui,
                            self.language,
                            Some(submit_label),
                            !self.patient_identifier.trim().is_empty(),
                        );
                        back_clicked = bc;
                        submit_clicked = sc_btn;
                    });
                });
        });

        if input_changed || keypad_changed {
            self.validation_error = None;
        }
        if back_clicked {
            self.return_to_welcome();
        }
        if scanner_submitted || submit_clicked {
            self.submit_identifier();
        }
    }

    fn show_frista_process(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        egui::Frame::new()
            .fill(BRAND_WHITE)
            .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
            .corner_radius(RADIUS_CARD_MD)
            .inner_margin(egui::Margin::symmetric(24, 16))
            .show(ui, |ui| {
                ui.set_max_width(1180.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Ikuti petunjuk Frista dan tetap menghadap kamera.")
                            .font(font_medium(16.0))
                            .color(BRAND_NAVY),
                    );
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(
                            egui::RichText::new(format!("Status: {}", self.process_step))
                                .font(font_bold(19.0))
                                .color(BRAND_EMERALD),
                        );
                    });
                });
            });
        ui.add_space(SPACE_MD);

        let available = ui.available_width();
        if available < 1220.0 && !self.maximized_by_embed && !self.is_fullscreen {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.maximized_by_embed = true;
        }
        let embed_w = (available - 8.0).clamp(320.0, 1180.0);
        let embed_h = embed_w * 540.0 / 1180.0;
        let (rect, _response) =
            ui.allocate_exact_size(egui::vec2(embed_w, embed_h), egui::Sense::hover());
        let pixels_per_point = ui.ctx().pixels_per_point();
        if let Ok(()) = frista::position_frista_over_apm_area(
            rect.min.x,
            rect.min.y,
            rect.max.x,
            rect.max.y,
            pixels_per_point,
        ) {
            self.frista_embedded = true;
        } else {
            self.frista_embedded = false;
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Menyiapkan Frista...",
                font_bold(24.0),
                BRAND_RED,
            );
        }
    }

    fn show_success(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        let mut go_home = false;
        Self::show_content_card(ui, 680.0, |ui| {
            if let Some(textures) = &self.textures {
                ui.add(egui::Image::new((
                    textures.icon_tiket.id(),
                    egui::vec2(ICON_HERO, ICON_HERO),
                )));
                ui.add_space(SPACE_MD);
            }
            ui.heading(
                egui::RichText::new("Selamat!")
                    .font(font_bold(36.0))
                    .color(BRAND_EMERALD),
            );
            ui.add_space(SPACE_SM);
            ui.label(
                egui::RichText::new("Anda berhasil terdaftar.")
                    .font(font_bold(22.0))
                    .color(BRAND_NAVY),
            );
            ui.add_space(SPACE_MD);
            ui.label(
                egui::RichText::new(format!(
                    "Verifikasi wajah berhasil. Terima kasih sudah menggunakan layanan pendaftaran mandiri {}.",
                    self.branding.rs_name
                ))
                .font(egui::FontId::proportional(15.0))
                .color(BRAND_MUTED),
            );
            if !self.print_status.is_empty() {
                ui.add_space(SPACE_MD);
                let failed = self.print_status.contains("gagal dicetak");
                ui.label(
                    egui::RichText::new(&self.print_status)
                        .font(font_medium(15.0))
                        .color(if failed { BRAND_RED } else { BRAND_EMERALD }),
                );
            }
            ui.add_space(SPACE_XL);
            go_home = icon_nav_button(
                ui,
                ui.available_width().min(260.0),
                52.0,
                self.textures.as_ref().map_or(NavButtonIcon::None, |t| {
                    NavButtonIcon::Texture(&t.icon_beranda)
                }),
                "Selesai / Beranda",
                BRAND_EMERALD,
                BRAND_EMERALD,
                BRAND_WHITE,
                true,
            );
        });
        if go_home {
            self.return_to_welcome();
        }
    }

    fn show_integration_status(&mut self, ui: &mut egui::Ui) {
        self.show_stepper(ui);
        let mut back_clicked = false;
        Self::show_content_card(ui, 720.0, |ui| {
            if let Some(message) = &self.status_message {
                ui.label(
                    egui::RichText::new("⚠ Verifikasi Belum Berhasil")
                        .font(font_bold(24.0))
                        .color(BRAND_RED),
                );
                ui.add_space(SPACE_MD);
                status_banner(
                    ui,
                    "⚠",
                    message.as_str(),
                    BRAND_ALERT_BG,
                    BRAND_ALERT_BORDER,
                    BRAND_RED,
                );
            } else {
                ui.label(
                    egui::RichText::new("ℹ Integrasi Belum Dikonfigurasi")
                        .font(font_bold(24.0))
                        .color(BRAND_NAVY),
                );
                ui.add_space(SPACE_MD);
                ui.label(
                    egui::RichText::new(
                        "Tidak ada data yang dikirim dan tidak ada pendaftaran atau nomor antrean yang dibuat. Silakan minta bantuan petugas.",
                    )
                    .font(egui::FontId::proportional(15.0))
                    .color(BRAND_MUTED),
                );
            }
            ui.add_space(SPACE_XL);
            let (bc, _) = navigation_bar(ui, self.language, None, false);
            back_clicked = bc;
        });
        if back_clicked {
            self.return_to_welcome();
        }
    }

    #[allow(clippy::too_many_lines, clippy::cast_precision_loss)]
    fn show_doctor_schedule(&mut self, ui: &mut egui::Ui) {
        let is_id = self.language == Language::Id;
        let max_w = 1080.0_f32;
        let container_w = max_w.min((ui.available_width() - SPACE_2XL).max(280.0));
        let pad = ((ui.available_width() - container_w) / 2.0).max(0.0);

        let mut refresh_clicked = false;
        let mut pending_photo_urls: Vec<String> = Vec::new();
        let today_hari = jadwal::current_hari_wib();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(pad);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 245))
                .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER))
                .corner_radius(RADIUS_CARD_LG)
                .inner_margin(egui::Margin::symmetric(24, 24))
                .show(ui, |ui| {
                    let inner_w = (container_w - 48.0).max(232.0);
                    ui.set_width(inner_w);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = SPACE_MD;

                        // Header layar jadwal dokter + tombol Muat Ulang.
                        ui.horizontal(|ui| {
                            if let Some(textures) = &self.textures {
                                ui.add(egui::Image::new((
                                    textures.info_jadwal.id(),
                                    egui::vec2(ICON_XL, ICON_XL),
                                )));
                                ui.add_space(SPACE_SM);
                            }
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = SPACE_XS;
                                ui.label(
                                    egui::RichText::new(if is_id {
                                        "Jadwal Dokter Hari Ini"
                                    } else {
                                        "Today's Doctor Schedule"
                                    })
                                    .font(font_bold(24.0))
                                    .color(BRAND_NAVY),
                                );
                                ui.label(
                                    egui::RichText::new(if is_id {
                                        "Pilih klinik atau ketik nama dokter untuk mencari jadwal"
                                    } else {
                                        "Choose a clinic or type a doctor's name to search"
                                    })
                                    .font(egui::FontId::proportional(14.0))
                                    .color(BRAND_MUTED),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let btn = ui.add_sized(
                                        [44.0, 44.0],
                                        egui::Button::new(
                                            egui::RichText::new("↻")
                                                .font(font_bold(22.0))
                                                .color(BRAND_EMERALD),
                                        )
                                        .fill(BRAND_BACKGROUND)
                                        .corner_radius(RADIUS_CONTROL)
                                        .stroke(egui::Stroke::NONE),
                                    );
                                    if btn.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    refresh_clicked = btn
                                        .on_hover_text(if is_id {
                                            "Muat ulang jadwal"
                                        } else {
                                            "Refresh schedule"
                                        })
                                        .clicked();
                                    if refresh_clicked {
                                        self.selected_clinic = None;
                                        self.jadwal_search.clear();
                                        self.show_qwerty = false;
                                    }
                                },
                            );
                        });

                        // Konten jadwal berdasarkan state loading / error / data.
                        let active_hari = self.selected_hari.clone();
                        let is_loading = self.jadwal_loading.as_deref() == Some(&active_hari);
                        let cached_clinics = self.jadwal_cache.get(&active_hari).cloned();

                        // Baris filter sejajar: Select Option Klinik + Cari Dokter + Hapus + Keyboard.
                        let all_label = if is_id {
                            "Semua Klinik"
                        } else {
                            "All Clinics"
                        };
                        let current_label = self
                            .selected_clinic
                            .as_deref()
                            .unwrap_or(all_label)
                            .to_owned();
                        let control_h = 44.0_f32;
                        let compact_filters = inner_w < 580.0;
                        let kbd_btn_w = if compact_filters { 108.0 } else { 128.0 };
                        let min_search_w = if compact_filters { 120.0 } else { 160.0 };
                        let clear_btn_w = if self.jadwal_search.is_empty() {
                            0.0
                        } else {
                            78.0 + SPACE_SM
                        };
                        let clinic_font = font_medium(16.0);
                        let max_clinic_text_w = ui.fonts(|fonts| {
                            std::iter::once(all_label)
                                .chain(cached_clinics.iter().flatten().map(|clinic| {
                                    clinic.nama_klinik.as_str()
                                }))
                                .map(|label| {
                                    fonts
                                        .layout_no_wrap(
                                            label.to_owned(),
                                            clinic_font.clone(),
                                            BRAND_NAVY,
                                        )
                                        .size()
                                        .x
                                })
                                .fold(0.0_f32, f32::max)
                        });
                        let max_clinic_combo_w = (inner_w
                            - min_search_w
                            - kbd_btn_w
                            - SPACE_SM * 2.0
                            - clear_btn_w)
                            .max(180.0);
                        let clinic_combo_w = if compact_filters {
                            inner_w
                        } else {
                            (max_clinic_text_w + 48.0).clamp(180.0, max_clinic_combo_w)
                        };
                        let search_w = if compact_filters {
                            (inner_w - kbd_btn_w - SPACE_SM - clear_btn_w).max(min_search_w)
                        } else {
                            (inner_w
                                - clinic_combo_w
                                - SPACE_SM
                                - kbd_btn_w
                                - SPACE_SM
                                - clear_btn_w)
                                .max(min_search_w)
                        };

                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_SM;

                            // Select option klinik (tinggi & radius seragam dengan input pencarian).
                            let prev_radius = ui.style().visuals.widgets.inactive.corner_radius;
                            let prev_interact_y = ui.style().spacing.interact_size.y;
                            ui.style_mut().visuals.widgets.inactive.corner_radius =
                                egui::CornerRadius::same(8);
                            ui.style_mut().visuals.widgets.hovered.corner_radius =
                                egui::CornerRadius::same(8);
                            ui.style_mut().visuals.widgets.active.corner_radius =
                                egui::CornerRadius::same(8);
                            ui.style_mut().spacing.interact_size.y = control_h;
                            egui::ComboBox::from_id_salt("jadwal-clinic-select")
                                .width(clinic_combo_w)
                                .selected_text(
                                    egui::RichText::new(&current_label)
                                        .font(clinic_font.clone())
                                        .color(BRAND_NAVY),
                                )
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(
                                            self.selected_clinic.is_none(),
                                            egui::RichText::new(all_label)
                                                .font(clinic_font.clone())
                                                .color(BRAND_NAVY),
                                        )
                                        .clicked()
                                    {
                                        self.selected_clinic = None;
                                    }
                                    if let Some(ref clinics) = cached_clinics {
                                        for clinic in clinics {
                                            if clinic.nama_klinik.trim().is_empty() {
                                                continue;
                                            }
                                            let selected = self
                                                .selected_clinic
                                                .as_deref()
                                                .is_some_and(|c| {
                                                    c.eq_ignore_ascii_case(&clinic.nama_klinik)
                                                });
                                            if ui
                                                .selectable_label(
                                                    selected,
                                                    egui::RichText::new(&clinic.nama_klinik)
                                                        .font(clinic_font.clone())
                                                        .color(BRAND_NAVY),
                                                )
                                                .clicked()
                                            {
                                                self.selected_clinic =
                                                    Some(clinic.nama_klinik.clone());
                                            }
                                        }
                                    }
                                });
                            ui.style_mut().visuals.widgets.inactive.corner_radius = prev_radius;
                            ui.style_mut().visuals.widgets.hovered.corner_radius = prev_radius;
                            ui.style_mut().visuals.widgets.active.corner_radius = prev_radius;
                            ui.style_mut().spacing.interact_size.y = prev_interact_y;

                            // Input pencarian dokter/klinik.
                            let search_id = ui.make_persistent_id("jadwal-search-input");
                            let is_focused =
                                self.show_qwerty || ui.memory(|m| m.has_focus(search_id));
                            egui::Frame::new()
                                .fill(BRAND_WHITE)
                                .stroke(egui::Stroke::new(
                                    if is_focused { 2.0_f32 } else { 1.0_f32 },
                                    if is_focused { BRAND_TEAL } else { BRAND_BORDER },
                                ))
                                .corner_radius(RADIUS_CONTROL)
                                .inner_margin(egui::Margin::symmetric(12, 7))
                                .show(ui, |ui| {
                                    let field_w = (search_w - 24.0).max(100.0);
                                    ui.set_width(field_w);
                                    let resp = ui.add_sized(
                                        [field_w, control_h - 14.0],
                                        egui::TextEdit::singleline(&mut self.jadwal_search)
                                            .id(search_id)
                                            .frame(false)
                                            .font(font_medium(14.5))
                                            .vertical_align(egui::Align::Center)
                                            .hint_text(if is_id {
                                                "Cari nama dokter..."
                                            } else {
                                                "Search doctor name..."
                                            }),
                                    );
                                    if resp.gained_focus() || resp.clicked() {
                                        self.show_qwerty = true;
                                    }
                                });

                            if !self.jadwal_search.is_empty() {
                                let clr = ui.add_sized(
                                    [78.0, control_h],
                                    egui::Button::new(
                                        egui::RichText::new(if is_id { "Hapus" } else { "Clear" })
                                            .font(font_bold(13.5))
                                            .color(BRAND_RED),
                                    )
                                    .fill(BRAND_ALERT_BG)
                                    .corner_radius(RADIUS_CONTROL)
                                    .stroke(egui::Stroke::new(1.0_f32, BRAND_ALERT_BORDER)),
                                );
                                if clr.clicked() {
                                    self.jadwal_search.clear();
                                }
                            }

                            let kbd_resp = ui.add_sized(
                                [kbd_btn_w, control_h],
                                egui::Button::new(
                                    egui::RichText::new(if self.show_qwerty {
                                        if is_id {
                                            "Tutup Keyboard"
                                        } else {
                                            "Hide Keyboard"
                                        }
                                    } else {
                                        "Keyboard"
                                    })
                                    .font(font_bold(13.0))
                                    .color(if self.show_qwerty {
                                        BRAND_WHITE
                                    } else {
                                        BRAND_NAVY
                                    }),
                                )
                                .fill(if self.show_qwerty {
                                    BRAND_NAVY
                                } else {
                                    BRAND_MINT
                                })
                                .corner_radius(RADIUS_CONTROL)
                                .stroke(egui::Stroke::new(1.0_f32, BRAND_BORDER)),
                            );
                            if kbd_resp.clicked() {
                                self.show_qwerty = !self.show_qwerty;
                            }
                        });

                        // Keyboard QWERTY on-screen ter-embed saat input teks aktif.
                        if self.show_qwerty
                            && qwerty_keyboard(ui, &mut self.jadwal_search, self.language)
                        {
                            self.show_qwerty = false;
                        }

                        if is_loading && cached_clinics.is_none() {
                            ui.add_space(SPACE_LG);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(
                                    egui::RichText::new(if is_id {
                                        "Memuat jadwal dokter..."
                                    } else {
                                        "Loading doctor schedule..."
                                    })
                                    .font(font_medium(14.5))
                                    .color(BRAND_NAVY),
                                );
                            });
                            ui.add_space(SPACE_LG);
                        } else if let Some(err) = self.jadwal_error.clone() {
                            status_banner(
                                ui,
                                "⚠",
                                &err,
                                BRAND_ALERT_BG,
                                BRAND_ALERT_BORDER,
                                BRAND_RED,
                            );
                            let retry = ui.add_sized(
                                [160.0, control_h],
                                egui::Button::new(
                                    egui::RichText::new(if is_id {
                                        "Coba Lagi"
                                    } else {
                                        "Try Again"
                                    })
                                    .font(font_bold(14.0))
                                    .color(BRAND_WHITE),
                                )
                                .fill(BRAND_EMERALD)
                                .corner_radius(RADIUS_CONTROL),
                            );
                            if retry.clicked() {
                                refresh_clicked = true;
                            }
                        } else if let Some(clinics) = cached_clinics {

                            let filtered = jadwal::filter_clinics(
                                &clinics,
                                self.selected_clinic.as_deref(),
                                &self.jadwal_search,
                            );
                            if filtered.is_empty() {
                                status_banner(
                                    ui,
                                    "ℹ",
                                    if is_id {
                                        "Tidak ada jadwal dokter yang cocok dengan filter atau pencarian Anda."
                                    } else {
                                        "No doctor schedules match your filter or search."
                                    },
                                    BRAND_MINT,
                                    BRAND_BORDER,
                                    BRAND_NAVY,
                                );
                            } else {
                                let column_count = if inner_w >= 860.0 { 2 } else { 1 };
                                let col_gap = SPACE_LG;
                                let card_w = if column_count == 2 {
                                    (inner_w - SPACE_LG - col_gap) / 2.0
                                } else {
                                    inner_w - SPACE_LG
                                };
                                for clinic in &filtered {
                                    ui.add_space(SPACE_SM);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = SPACE_SM;
                                        ui.label(
                                            egui::RichText::new(&clinic.nama_klinik)
                                                .font(font_bold(16.0))
                                                .color(BRAND_EMERALD),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "({} dokter)",
                                                clinic.doctors.len()
                                            ))
                                            .font(egui::FontId::proportional(13.0))
                                            .color(BRAND_MUTED),
                                        );
                                    });
                                    let (separator, _) = ui.allocate_exact_size(
                                        egui::vec2(inner_w, 1.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().line_segment(
                                        [separator.left_center(), separator.right_center()],
                                        egui::Stroke::new(1.0_f32, BRAND_BORDER),
                                    );

                                    for doctors in clinic.doctors.chunks(column_count) {
                                        let max_schedule_lines = doctors
                                            .iter()
                                            .map(doctor_schedule_line_count)
                                            .max()
                                            .unwrap_or_default();
                                        let has_leave = doctors.iter().any(|doc| {
                                            doc.ket_cuti.as_deref().is_some_and(|cuti| {
                                                !cuti.trim().is_empty()
                                            })
                                        });
                                        let card_min_height = 64.0_f32.max(
                                            20.0
                                                + max_schedule_lines as f32 * 20.0
                                                + if has_leave { 28.0 } else { 0.0 },
                                        );
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 0.0;
                                            ui.add_space(SPACE_LG);
                                            for (idx, doc) in doctors.iter().enumerate() {
                                                if idx > 0 {
                                                    ui.add_space(col_gap);
                                                }
                                                let photo_url = self.jadwal_config.as_ref().and_then(|cfg| {
                                                    doc.url_foto_dokter.as_deref().and_then(|p| {
                                                        jadwal::resolve_photo_url(
                                                            cfg.photo_base_url.as_deref(),
                                                            &cfg.api_url,
                                                            p,
                                                        )
                                                    })
                                                });
                                                if let Some(ref url) = photo_url {
                                                    pending_photo_urls.push(url.clone());
                                                }
                                                let photo_tex = photo_url
                                                    .as_ref()
                                                    .and_then(|u| self.photo_textures.get(u));

                                                egui::Frame::new()
                                                    .fill(BRAND_WHITE)
                                                    .stroke(egui::Stroke::new(
                                                        1.0_f32,
                                                        egui::Color32::from_rgb(222, 226, 231),
                                                    ))
                                                    .corner_radius(RADIUS_CARD_MD)
                                                    .inner_margin(egui::Margin::symmetric(12, 12))
                                                    .show(ui, |ui| {
                                                        ui.set_width((card_w - 24.0).max(180.0));
                                                        ui.set_min_height(card_min_height);
                                                        ui.horizontal_top(|ui| {
                                                            ui.spacing_mut().item_spacing.x =
                                                                SPACE_MD;
                                                            let img_size =
                                                                egui::vec2(64.0, 64.0);
                                                            let (img_rect, _) =
                                                                ui.allocate_exact_size(
                                                                    img_size,
                                                                    egui::Sense::hover(),
                                                                );
                                                            if let Some(tex) = photo_tex {
                                                                ui.put(
                                                                    img_rect,
                                                                    egui::Image::new((
                                                                        tex.id(),
                                                                        img_size,
                                                                    ))
                                                                    .fit_to_exact_size(img_size)
                                                                    .corner_radius(RADIUS_CONTROL),
                                                                );
                                                            } else {
                                                                paint_doctor_placeholder(
                                                                    ui.painter(),
                                                                    img_rect,
                                                                    &doc.sex,
                                                                    &doc.nama_dokter,
                                                                );
                                                            }

                                                            ui.vertical(|ui| {
                                                                ui.spacing_mut().item_spacing.y =
                                                                    2.0;
                                                                ui.label(
                                                                    egui::RichText::new(
                                                                        &doc.nama_dokter,
                                                                    )
                                                                    .font(font_bold(15.0))
                                                                    .color(BRAND_NAVY),
                                                                );
                                                                for slot in &doc.jadwal {
                                                                    let is_today = slot
                                                                        .hari
                                                                        .trim()
                                                                        .eq_ignore_ascii_case(
                                                                            today_hari,
                                                                        );
                                                                    if has_practice_hours(
                                                                        &slot.jam_praktek_reguler,
                                                                    ) {
                                                                        doctor_schedule_line(
                                                                            ui,
                                                                            &slot.hari,
                                                                            slot.jam_praktek_reguler
                                                                                .trim(),
                                                                            if is_today {
                                                                                BRAND_EMERALD
                                                                            } else {
                                                                                BRAND_NAVY
                                                                            },
                                                                            is_today,
                                                                        );
                                                                    }
                                                                    if has_practice_hours(
                                                                        &slot.jam_praktek_eksekutif,
                                                                    ) {
                                                                        doctor_schedule_line(
                                                                            ui,
                                                                            &slot.hari,
                                                                            &format!(
                                                                                "Eksekutif {}",
                                                                                slot.jam_praktek_eksekutif
                                                                                    .trim()
                                                                            ),
                                                                            if is_today {
                                                                                BRAND_TEAL
                                                                            } else {
                                                                                BRAND_MUTED
                                                                            },
                                                                            is_today,
                                                                        );
                                                                    }
                                                                }
                                                                if let Some(cuti) = doc
                                                                    .ket_cuti
                                                                    .as_deref()
                                                                    .map(str::trim)
                                                                    .filter(|cuti| !cuti.is_empty())
                                                                {
                                                                    ui.add_space(SPACE_SM);
                                                                    ui.horizontal(|ui| {
                                                                        ui.spacing_mut()
                                                                            .item_spacing
                                                                            .x = SPACE_XS;
                                                                        let (marker_rect, _) =
                                                                            ui.allocate_exact_size(
                                                                                egui::vec2(
                                                                                    4.0, 24.0,
                                                                                ),
                                                                                egui::Sense::hover(),
                                                                            );
                                                                        ui.painter().line_segment(
                                                                            [
                                                                                marker_rect
                                                                                    .center_top(),
                                                                                marker_rect
                                                                                    .center_bottom(),
                                                                            ],
                                                                            egui::Stroke::new(
                                                                                3.0_f32,
                                                                                BRAND_GOLD,
                                                                            ),
                                                                        );
                                                                        ui.add(
                                                                            egui::Label::new(
                                                                                egui::RichText::new(
                                                                                format!(
                                                                                    "Cuti: {cuti}"
                                                                                ),
                                                                                )
                                                                                .font(font_bold(12.5))
                                                                                .color(BRAND_RED),
                                                                            )
                                                                            .wrap(),
                                                                        );
                                                                    });
                                                                }
                                                            });
                                                        });
                                                    });
                                            }
                                        });
                                        ui.add_space(SPACE_SM);
                                    }
                                }
                            }
                        }

                    });
                });
        });

        for url in pending_photo_urls {
            self.request_doctor_photo(&url);
        }
        if refresh_clicked {
            let hari = self.selected_hari.clone();
            self.start_fetch_jadwal(&hari, true);
        }
    }

    fn show_info_overlay(&mut self, ui: &mut egui::Ui, topic: InfoTopic) {
        let is_id = self.language == Language::Id;
        let (title, body, icon) = match topic {
            InfoTopic::RoomAvailability => (
                if is_id {
                    "Informasi Kamar"
                } else {
                    "Room Availability"
                },
                if is_id {
                    "Informasi ketersediaan kamar rawat inap akan tampil di sini setelah terhubung dengan SIMRS. Silakan hubungi petugas pendaftaran untuk cek kamar."
                } else {
                    "Inpatient room availability will appear here once connected to SIMRS. Please contact the registration desk."
                },
                self.textures.as_ref().map(|t| &t.info_kamar),
            ),
            InfoTopic::StaffAssistance => (
                if is_id {
                    "Bantuan Petugas"
                } else {
                    "Staff Assistance"
                },
                if is_id {
                    "Apabila Anda membutuhkan bantuan saat menggunakan Anjungan Pendaftaran Mandiri, silakan menuju loket pendaftaran atau panggil petugas terdekat."
                } else {
                    "If you need assistance using the Self-Service Registration Kiosk, please approach the registration counter or call the nearest staff member."
                },
                self.textures.as_ref().map(|t| &t.info_bantuan),
            ),
        };

        let mut back_clicked = false;
        Self::show_content_card(ui, 720.0, |ui| {
            if let Some(tex) = icon {
                ui.add(egui::Image::new((
                    tex.id(),
                    egui::vec2(ICON_HERO, ICON_HERO),
                )));
                ui.add_space(SPACE_MD);
            }
            ui.label(
                egui::RichText::new(title)
                    .font(font_bold(24.0))
                    .color(BRAND_NAVY),
            );
            ui.add_space(SPACE_MD);
            ui.label(
                egui::RichText::new(body)
                    .font(egui::FontId::proportional(15.0))
                    .color(BRAND_MUTED),
            );
            ui.add_space(SPACE_XL);
            let (bc, _) = navigation_bar(ui, self.language, None, false);
            back_clicked = bc;
        });
        if back_clicked {
            self.return_to_welcome();
        }
    }
}

fn validate_identifier(identifier: &str) -> Result<(), &'static str> {
    if identifier.trim().is_empty() {
        return Err("Data identitas wajib diisi.");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ApmApp, Branding, CoverageType, FlowKind, Language, Screen, card_width,
        format_wib_datetime, stepper_state, title_case_day, validate_identifier,
    };

    #[test]
    fn branding_defaults_and_custom_values() {
        let defaults = Branding::from_getter(|_key| None);
        assert_eq!(defaults.rs_name, "RSIA Al-Islam");
        assert_eq!(
            defaults.header_title,
            "RSIA AL-ISLAM — ANJUNGAN PENDAFTARAN MANDIRI (APM)"
        );
        assert_eq!(defaults.footer_lines.len(), 1);
        assert!(defaults.logo_path.is_none());

        let base = std::path::PathBuf::from("C:\\rs");
        let custom = Branding::from_getter(|key| match key {
            "APM_RS_NAME" => Some(("RS Sehat".to_owned(), base.clone())),
            "APM_FOOTER_TEXT" => Some(("Baris satu\\nBaris dua".to_owned(), base.clone())),
            "APM_LOGO_PATH" => Some(("assets/logo-rs.png".to_owned(), base.clone())),
            _ => None,
        });
        assert_eq!(custom.rs_name, "RS Sehat");
        assert_eq!(
            custom.header_title,
            "RS SEHAT — ANJUNGAN PENDAFTARAN MANDIRI (APM)"
        );
        assert_eq!(custom.footer_lines, ["Baris satu", "Baris dua"]);
        assert_eq!(
            custom.logo_path,
            Some(base.join("assets").join("logo-rs.png"))
        );
    }

    #[test]
    fn schedule_days_use_sentence_case() {
        assert_eq!(title_case_day("SENIN"), "Senin");
        assert_eq!(title_case_day(" sELASA "), "Selasa");
        assert_eq!(title_case_day(""), "");
    }

    #[test]
    fn rejects_empty_or_whitespace_identifier() {
        assert!(validate_identifier("").is_err());
        assert!(validate_identifier("   ").is_err());
    }

    #[test]
    fn accepts_non_empty_identifier_without_persisting_format_assumptions() {
        assert!(validate_identifier("TEST-ID-123").is_ok());
    }

    #[test]
    fn stepper_tracks_each_card_flow() {
        // Check-in BPJS: Check-in -> Verifikasi Wajah -> Selesai.
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::Identify,
                Some(CoverageType::Bpjs),
                false
            ),
            Some((&["Check-in", "Verifikasi Wajah", "Selesai"][..], 0))
        );
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::FristaProcess,
                Some(CoverageType::Bpjs),
                false
            )
            .map(|(steps, index)| (steps.len(), index)),
            Some((3, 1))
        );
        assert_eq!(
            stepper_state(
                FlowKind::CheckinBpjs,
                &Screen::Success,
                Some(CoverageType::Bpjs),
                false
            )
            .map(|(steps, index)| (steps.len(), index)),
            Some((3, 2))
        );
        // Daftar hari ini (umum) dan cek nomor urut punya stepper sendiri.
        assert_eq!(
            stepper_state(
                FlowKind::DaftarUmum,
                &Screen::Identify,
                Some(CoverageType::General),
                false
            )
            .map(|(steps, index)| (steps[0], index)),
            Some(("Isi Identitas", 0))
        );
        assert_eq!(
            stepper_state(FlowKind::CekNomorUrut, &Screen::CheckQueue, None, true)
                .map(|(steps, index)| (steps.len(), index)),
            Some((2, 1))
        );
        assert!(stepper_state(FlowKind::CheckinBpjs, &Screen::Welcome, None, false).is_none());
    }

    #[test]
    fn card_width_adapts_to_available_width() {
        assert_eq!(card_width(1200.0), 420.0);
        assert_eq!(card_width(900.0), 420.0);
        assert_eq!(card_width(600.0), 294.0);
    }

    #[test]
    fn two_menu_cards_fit_in_each_row_at_minimum_window_width() {
        let available_width = 680.0;
        let width = card_width(available_width);
        assert!(width * 2.0 + 12.0 <= available_width);
    }

    #[test]
    fn formats_wib_datetime_correctly() {
        // 2026-12-24 01:15:00 UTC == 2026-12-24 08:15 WIB (Kamis / Thursday)
        let (time_id, date_id) = format_wib_datetime(1_798_074_900, Language::Id);
        assert_eq!(time_id, "08:15 WIB");
        assert_eq!(date_id, "Kamis, 24 Desember 2026");

        let (time_en, date_en) = format_wib_datetime(1_798_074_900, Language::En);
        assert_eq!(time_en, "08:15 WIB");
        assert_eq!(date_en, "Thursday, 24 December 2026");
    }

    #[test]
    fn check_queue_requires_a_number() {
        let mut app = ApmApp {
            screen: Screen::CheckQueue,
            flow: FlowKind::CekNomorUrut,
            queue_number: String::new(),
            ..ApmApp::default()
        };
        app.check_queue();
        assert!(!app.queue_checked);
        assert!(app.validation_error.is_some());
        app.queue_number = "A-012".to_owned();
        app.check_queue();
        assert!(app.queue_checked);
        assert!(app.validation_error.is_none());
    }

    #[test]
    fn coverage_labels_match_the_registration_paths() {
        assert_eq!(CoverageType::General.label(), "Pasien umum");
        assert_eq!(CoverageType::Bpjs.label(), "BPJS / JKN");
    }

    fn bpjs_app(identifier: &str) -> ApmApp {
        ApmApp {
            branding: Branding::default(),
            textures: None,
            language: Language::Id,
            screen: Screen::Identify,
            coverage: Some(CoverageType::Bpjs),
            patient_identifier: identifier.to_owned(),
            validation_error: None,
            status_message: None,
            print_status: String::new(),
            frista_rx: None,
            process_step: String::new(),
            frista_embedded: false,
            flow: FlowKind::CheckinBpjs,
            queue_number: String::new(),
            queue_checked: false,
            maximized_by_embed: false,
            is_fullscreen: false,
            focus_input: false,
            ..ApmApp::default()
        }
    }

    fn drive_until_settled(app: &mut ApmApp) {
        for _ in 0..200 {
            app.poll_frista_progress();
            if !matches!(app.screen, Screen::FristaProcess) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("thread Frista tidak selesai tepat waktu");
    }

    #[test]
    fn bpjs_submission_enters_process_then_success_screen() {
        let mut app = bpjs_app("1234567890123");

        app.submit_identifier_with(|number, progress| {
            assert_eq!(number, "1234567890123");
            progress("Mengisi...");
            Ok("Label verifikasi telah dicetak ke printer.".to_owned())
        });

        assert_eq!(app.patient_identifier, "");
        assert!(matches!(app.screen, Screen::FristaProcess));
        drive_until_settled(&mut app);
        assert!(matches!(app.screen, Screen::Success));
        assert!(app.status_message.is_none());
        assert!(app.print_status.contains("dicetak"));
    }

    #[test]
    fn bpjs_submission_failure_is_reported_without_echoing_number() {
        let mut app = bpjs_app("1234567890123");

        app.submit_identifier_with(|_number, _progress| Err("Frista tidak ditemukan".to_owned()));
        drive_until_settled(&mut app);

        assert_eq!(app.patient_identifier, "");
        assert!(matches!(app.screen, Screen::IntegrationUnavailable));
        let status = app.status_message.expect("status kegagalan terisi");
        assert!(status.contains("Frista tidak ditemukan"));
        assert!(!status.contains("1234567890123"));
    }

    #[test]
    fn bpjs_submission_rejects_short_number_before_frista() {
        let mut app = bpjs_app("1234567890");

        app.submit_identifier_with(|_number, _progress| {
            panic!("pengisi Frista tidak boleh dipanggil untuk nomor pendek")
        });

        assert!(matches!(app.screen, Screen::Identify));
        let message = app.validation_error.expect("pesan validasi terisi");
        assert!(message.contains("minimal 13 digit"));
    }

    #[test]
    fn non_bpjs_submission_never_touches_frista() {
        let mut app = ApmApp {
            branding: Branding::default(),
            textures: None,
            language: Language::Id,
            screen: Screen::Identify,
            coverage: Some(CoverageType::General),
            patient_identifier: "TEST-ID-123".to_owned(),
            validation_error: None,
            status_message: None,
            print_status: String::new(),
            frista_rx: None,
            process_step: String::new(),
            frista_embedded: false,
            flow: FlowKind::DaftarUmum,
            queue_number: String::new(),
            queue_checked: false,
            maximized_by_embed: false,
            is_fullscreen: false,
            focus_input: false,
            ..ApmApp::default()
        };

        app.submit_identifier_with(|_number, _progress| {
            panic!("pengisi Frista tidak boleh dipanggil")
        });

        assert_eq!(app.patient_identifier, "");
        assert!(app.status_message.is_none());
        assert!(matches!(app.screen, Screen::IntegrationUnavailable));
    }
}
