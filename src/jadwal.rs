//! Pengambilan, parsing, pemfilteran, dan pemuatan foto jadwal dokter hari ini.
//!
//! Konfigurasi diambil dari environment / `.env`:
//! - `APM_JADWAL_API_URL`
//! - `APM_JADWAL_BASIC_USER`
//! - `APM_JADWAL_BASIC_PASS`
//! - `APM_JADWAL_PHOTO_BASE_URL` (opsional; fallback ke origin `APM_JADWAL_API_URL`)
//!
//! Kredensial Basic Auth tidak pernah dicetak ke log atau pesan error.

use eframe::egui;
use serde::Deserialize;
use std::fmt;
use std::io::Read;
use std::time::Duration;

pub const HARI_LIST: [&str; 7] = [
    "SENIN", "SELASA", "RABU", "KAMIS", "JUMAT", "SABTU", "MINGGU",
];

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_PHOTO_BYTES: usize = 5 * 1024 * 1024;
const PHOTO_THUMB_MAX: u32 = 160;

#[derive(Clone, PartialEq, Eq)]
pub struct JadwalConfig {
    pub api_url: String,
    pub basic_user: String,
    pub basic_pass: String,
    pub photo_base_url: Option<String>,
}

impl fmt::Debug for JadwalConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JadwalConfig")
            .field("api_url", &self.api_url)
            .field("basic_user", &"<redacted>")
            .field("basic_pass", &"<redacted>")
            .field("photo_base_url", &self.photo_base_url)
            .finish()
    }
}

impl JadwalConfig {
    pub fn load() -> Result<Self, String> {
        Self::from_getter(crate::frista::env_config_value)
    }

    fn from_getter<F: Fn(&str) -> Option<String>>(get: F) -> Result<Self, String> {
        let api_url = get("APM_JADWAL_API_URL").ok_or_else(|| {
            "Konfigurasi APM_JADWAL_API_URL belum diatur di file .env.".to_owned()
        })?;
        let basic_user = get("APM_JADWAL_BASIC_USER").unwrap_or_default();
        let basic_pass = get("APM_JADWAL_BASIC_PASS").unwrap_or_default();
        let photo_base_url = get("APM_JADWAL_PHOTO_BASE_URL").filter(|v| !v.trim().is_empty());
        Ok(Self {
            api_url,
            basic_user,
            basic_pass,
            photo_base_url,
        })
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct JadwalResponse {
    pub jadwal: JadwalBody,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct JadwalBody {
    #[serde(default)]
    pub klinik: Vec<KlinikJadwal>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct KlinikJadwal {
    #[serde(default)]
    pub kode_klinik: String,
    #[serde(default)]
    pub nama_klinik: String,
    #[serde(default)]
    pub doctors: Vec<DoctorSchedule>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DoctorSchedule {
    #[serde(default)]
    pub nama_dokter: String,
    #[serde(default)]
    pub sex: String,
    #[serde(default)]
    pub url_foto_dokter: Option<String>,
    #[serde(default)]
    pub ket_cuti: Option<String>,
    #[serde(default)]
    pub jadwal: Vec<PracticeSlot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct PracticeSlot {
    #[serde(default)]
    pub hari: String,
    #[serde(default)]
    pub jam_praktek_reguler: String,
    #[serde(default)]
    pub jam_praktek_eksekutif: String,
}

/// Kembalikan nama hari dalam Bahasa Indonesia huruf kapital berdasarkan waktu WIB (UTC+7).
#[allow(clippy::cast_possible_wrap)]
pub fn current_hari_wib() -> &'static str {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    hari_from_unix_secs(secs)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn hari_from_unix_secs(unix_secs: i64) -> &'static str {
    let wib_secs = unix_secs + 7 * 3600;
    let days = wib_secs.div_euclid(86_400);
    // 1970-01-01 adalah Kamis (indeks 3 bila Senin = 0).
    let idx = (days + 3).rem_euclid(7) as usize;
    HARI_LIST[idx]
}

/// Tambahkan atau ganti parameter query `hari=<HARI>` pada URL API jadwal.
#[allow(dead_code)]
pub fn build_schedule_url(base_url: &str, hari: &str) -> String {
    let trimmed = base_url.trim();
    let (without_frag, fragment) = match trimmed.split_once('#') {
        Some((before, after)) => (before, Some(after)),
        None => (trimmed, None),
    };
    let encoded_hari = percent_encode_component(hari.trim());

    let updated = if let Some((path, query)) = without_frag.split_once('?') {
        let mut pairs: Vec<String> = query
            .split('&')
            .filter(|part| !part.is_empty())
            .filter(|part| {
                let key = part.split_once('=').map_or(*part, |(k, _)| k);
                !key.eq_ignore_ascii_case("hari")
            })
            .map(ToOwned::to_owned)
            .collect();
        pairs.push(format!("hari={encoded_hari}"));
        format!("{path}?{}", pairs.join("&"))
    } else {
        format!("{without_frag}?hari={encoded_hari}")
    };

    match fragment {
        Some(frag) => format!("{updated}#{frag}"),
        None => updated,
    }
}

/// Gabungkan base URL foto dokter dengan path relatif `url_foto_dokter` dan encode karakter tidak aman.
pub fn resolve_photo_url(
    photo_base_url: Option<&str>,
    api_url: &str,
    raw_photo_path: &str,
) -> Option<String> {
    let cleaned = raw_photo_path.trim().replace("\\/", "/");
    if cleaned.is_empty() {
        return None;
    }

    if cleaned.starts_with("http://") || cleaned.starts_with("https://") {
        let (scheme, rest) = cleaned.split_once("://")?;
        let (authority, path_part) = match rest.split_once('/') {
            Some((auth, p)) => (auth, p),
            None => (rest, ""),
        };
        if path_part.is_empty() {
            return Some(format!("{scheme}://{authority}"));
        }
        return Some(format!(
            "{scheme}://{authority}/{}",
            encode_url_path(path_part)
        ));
    }

    let base = photo_base_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .or_else(|| extract_origin(api_url))?;
    let base = base.trim_end_matches('/');
    let rel = cleaned.trim_start_matches('/');
    Some(format!("{base}/{}", encode_url_path(rel)))
}

fn extract_origin(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{authority}"))
}

fn encode_url_path(path: &str) -> String {
    path.split('/')
        .map(percent_encode_path_segment)
        .collect::<Vec<_>>()
        .join("/")
}

/// Encode segmen path URL ala RFC 3986 `pchar`: biarkan koma dan karakter sub-delim
/// tetap utuh (mis. `978.Diki%20Sentosa,%20dr,%20SpBA-95%20copy.jpg`), serta hindari
/// double-encoding untuk urutan `%XX` yang sudah valid.
fn percent_encode_path_segment(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            out.push('%');
            out.push(char::from(bytes[i + 1]));
            out.push(char::from(bytes[i + 2]));
            i += 3;
            continue;
        }
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_'
                    | b'.'
                    | b'~'
                    | b','
                    | b'('
                    | b')'
                    | b'!'
                    | b'\''
                    | b'*'
                    | b'+'
                    | b';'
                    | b'='
                    | b':'
                    | b'@'
            )
        {
            out.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
        i += 1;
    }
    out
}

fn percent_encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Filter daftar klinik dan dokter berdasarkan klinik terpilih dan kata kunci pencarian
/// (mencocokkan `nama_dokter` atau `nama_klinik`, *case-insensitive*).
pub fn filter_clinics(
    clinics: &[KlinikJadwal],
    selected_clinic: Option<&str>,
    query: &str,
) -> Vec<KlinikJadwal> {
    let q = query.trim().to_lowercase();
    let mut result = Vec::new();
    for clinic in clinics {
        if let Some(selected) = selected_clinic {
            if !clinic.nama_klinik.eq_ignore_ascii_case(selected) {
                continue;
            }
        }
        if q.is_empty() {
            if !clinic.doctors.is_empty() {
                result.push(clinic.clone());
            }
            continue;
        }
        let clinic_matches = clinic.nama_klinik.to_lowercase().contains(&q);
        let doctors: Vec<DoctorSchedule> = if clinic_matches {
            clinic.doctors.clone()
        } else {
            clinic
                .doctors
                .iter()
                .filter(|doc| doc.nama_dokter.to_lowercase().contains(&q))
                .cloned()
                .collect()
        };
        if !doctors.is_empty() {
            result.push(KlinikJadwal {
                kode_klinik: clinic.kode_klinik.clone(),
                nama_klinik: clinic.nama_klinik.clone(),
                doctors,
            });
        }
    }
    result
}

pub fn parse_jadwal_json(json: &str) -> Result<Vec<KlinikJadwal>, String> {
    let parsed: JadwalResponse = serde_json::from_str(json)
        .map_err(|e| format!("Format data jadwal dokter tidak valid: {e}"))?;
    Ok(parsed.jadwal.klinik)
}

/// Encode kredensial Basic Auth (RFC 4648 base64 tanpa dependensi tambahan).
pub fn encode_basic_auth(user: &str, pass: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let input = format!("{user}:{pass}");
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4 + 6);
    out.push_str("Basic ");
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[((triple >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((triple >> 12) & 0x3F) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((triple >> 6) & 0x3F) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(triple & 0x3F) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}

pub fn fetch_jadwal(config: &JadwalConfig) -> Result<Vec<KlinikJadwal>, String> {
    let url = config.api_url.trim();
    let mut req = ureq::get(url).timeout(REQUEST_TIMEOUT);
    if !config.basic_user.is_empty() || !config.basic_pass.is_empty() {
        req = req.set(
            "Authorization",
            &encode_basic_auth(&config.basic_user, &config.basic_pass),
        );
    }
    let response = req.call().map_err(|err| match err {
        ureq::Error::Status(code, _) => {
            format!("Server jadwal dokter mengembalikan kode status HTTP {code}.")
        }
        ureq::Error::Transport(_) => {
            "Tidak dapat terhubung ke server jadwal dokter. Periksa jaringan atau URL API."
                .to_owned()
        }
    })?;
    let body = response
        .into_string()
        .map_err(|_| "Gagal membaca respons dari server jadwal dokter.".to_owned())?;
    parse_jadwal_json(&body)
}

pub fn fetch_photo_image(url: &str, config: &JadwalConfig) -> Result<egui::ColorImage, String> {
    let mut req = ureq::get(url).timeout(REQUEST_TIMEOUT);
    let photo_origin = extract_origin(url);
    let matches_api = photo_origin.is_some() && photo_origin == extract_origin(&config.api_url);
    let matches_photo_base = photo_origin.is_some()
        && config.photo_base_url.as_deref().and_then(extract_origin) == photo_origin;
    if (matches_api || matches_photo_base)
        && (!config.basic_user.is_empty() || !config.basic_pass.is_empty())
    {
        req = req.set(
            "Authorization",
            &encode_basic_auth(&config.basic_user, &config.basic_pass),
        );
    }
    let response = req.call().map_err(|err| match err {
        ureq::Error::Status(code, _) => format!("Gagal mengunduh foto dokter (HTTP {code})."),
        ureq::Error::Transport(_) => "Gagal terhubung ke server foto dokter.".to_owned(),
    })?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take((MAX_PHOTO_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "Gagal membaca bytes foto dokter.".to_owned())?;
    if bytes.len() > MAX_PHOTO_BYTES {
        return Err("Ukuran foto dokter terlalu besar.".to_owned());
    }
    decode_photo_image(&bytes)
}

fn decode_photo_image(bytes: &[u8]) -> Result<egui::ColorImage, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| format!("Format foto dokter tidak didukung ({e})."))?;
    let rgba = img.thumbnail(PHOTO_THUMB_MAX, PHOTO_THUMB_MAX).to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        rgba.as_raw(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        JadwalConfig, build_schedule_url, decode_photo_image, encode_basic_auth, filter_clinics,
        hari_from_unix_secs, parse_jadwal_json, resolve_photo_url,
    };

    const SAMPLE_JSON: &str = r#"{
      "jadwal": {
        "klinik": [
          {
            "kode_klinik": "",
            "nama_klinik": "KLINIK ANAK",
            "doctors": [
              {
                "nama_dokter": "Dicky Santosa, dr.,Sp.A., MM., M.Kes.",
                "sex": "m",
                "url_foto_dokter": "images\/photo\/978.Diki Sentosa, dr, SpBA-95 copy.jpg",
                "ket_cuti": "11-01-2027 s.d 15-01-2027",
                "jadwal": [
                  {
                    "hari": "RABU",
                    "jam_praktek_reguler": "18:30 s.d 19:30",
                    "jam_praktek_eksekutif": "-"
                  }
                ]
              },
              {
                "nama_dokter": "Djatnika Setiabudi, dr., Sp.A (K), MCTM.",
                "sex": "m",
                "url_foto_dokter": "images\/photo\/970.Djatnika, dr.Sp.A-87 copy.jpg",
                "ket_cuti": null,
                "jadwal": [
                  {
                    "hari": "RABU",
                    "jam_praktek_reguler": "09:30 s.d 11:00, 16:30 s.d 18:00",
                    "jam_praktek_eksekutif": "-"
                  }
                ]
              },
              {
                "nama_dokter": "Enny Harliany Alwi, Dr.,SpA (K), M.Kes.",
                "sex": "f",
                "url_foto_dokter": "images\/photo\/ennyharliany1.jpg",
                "ket_cuti": null,
                "jadwal": [
                  {
                    "hari": "RABU",
                    "jam_praktek_reguler": "12:00 s.d 13:00",
                    "jam_praktek_eksekutif": "-"
                  }
                ]
              }
            ]
          },
          {
            "kode_klinik": "OBG",
            "nama_klinik": "KLINIK KEBIDANAN",
            "doctors": [
              {
                "nama_dokter": "Siti Aminah, dr., Sp.OG.",
                "sex": "f",
                "url_foto_dokter": "",
                "ket_cuti": null,
                "jadwal": [
                  {
                    "hari": "RABU",
                    "jam_praktek_reguler": "08:00 s.d 10:00",
                    "jam_praktek_eksekutif": "14:00 s.d 16:00"
                  }
                ]
              }
            ]
          }
        ]
      }
    }"#;

    #[test]
    fn parses_sample_jadwal_json() {
        let clinics = parse_jadwal_json(SAMPLE_JSON).expect("json valid");
        assert_eq!(clinics.len(), 2);
        assert_eq!(clinics[0].nama_klinik, "KLINIK ANAK");
        assert_eq!(clinics[0].doctors.len(), 3);
        assert_eq!(
            clinics[0].doctors[0].ket_cuti.as_deref(),
            Some("11-01-2027 s.d 15-01-2027")
        );
        assert!(clinics[0].doctors[1].ket_cuti.is_none());
        assert_eq!(
            clinics[0].doctors[1].jadwal[0].jam_praktek_reguler,
            "09:30 s.d 11:00, 16:30 s.d 18:00"
        );
        assert_eq!(clinics[0].doctors[1].jadwal[0].jam_praktek_eksekutif, "-");
        assert_eq!(
            clinics[0].doctors[0].url_foto_dokter.as_deref(),
            Some("images/photo/978.Diki Sentosa, dr, SpBA-95 copy.jpg")
        );
    }

    #[test]
    fn builds_schedule_url_with_hari_param() {
        assert_eq!(
            build_schedule_url("https://api.rs.local/jadwal", "RABU"),
            "https://api.rs.local/jadwal?hari=RABU"
        );
        assert_eq!(
            build_schedule_url("https://api.rs.local/jadwal?foo=1", "RABU"),
            "https://api.rs.local/jadwal?foo=1&hari=RABU"
        );
        assert_eq!(
            build_schedule_url("https://api.rs.local/jadwal?foo=1&hari=SENIN", "RABU"),
            "https://api.rs.local/jadwal?foo=1&hari=RABU"
        );
        assert_eq!(
            build_schedule_url("https://api.rs.local/jadwal?foo=1#top", "JUMAT"),
            "https://api.rs.local/jadwal?foo=1&hari=JUMAT#top"
        );
    }

    #[test]
    fn resolves_and_encodes_photo_urls() {
        assert_eq!(
            resolve_photo_url(
                Some("https://api.rsai.click/"),
                "https://api.rsai.click/api/jadwal",
                r"images\/photo\/978.Diki Sentosa, dr, SpBA-95 copy.jpg",
            ),
            Some(
                "https://api.rsai.click/images/photo/978.Diki%20Sentosa,%20dr,%20SpBA-95%20copy.jpg"
                    .to_owned()
            )
        );
        assert_eq!(
            resolve_photo_url(
                Some("https://api.rsai.click"),
                "https://api.rsai.click/api/jadwal",
                "images/photo/978.Diki%20Sentosa,%20dr,%20SpBA-95%20copy.jpg",
            ),
            Some(
                "https://api.rsai.click/images/photo/978.Diki%20Sentosa,%20dr,%20SpBA-95%20copy.jpg"
                    .to_owned()
            )
        );
        assert_eq!(
            resolve_photo_url(
                None,
                "https://api.rs.local:8443/v1/jadwal?x=1",
                "/images/photo/ennyharliany1.jpg",
            ),
            Some("https://api.rs.local:8443/images/photo/ennyharliany1.jpg".to_owned())
        );
        assert_eq!(
            resolve_photo_url(
                None,
                "https://api.rs.local/jadwal",
                "https://img.rs.local/a b.jpg"
            ),
            Some("https://img.rs.local/a%20b.jpg".to_owned())
        );
        assert!(resolve_photo_url(None, "https://api.rs.local/jadwal", "   ").is_none());
    }

    #[test]
    fn decodes_webp_doctor_photos() {
        let mut bytes = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
            .encode(&[255, 0, 0], 1, 1, image::ExtendedColorType::Rgb8)
            .expect("encode WebP fixture");

        let image = decode_photo_image(&bytes).expect("WebP should decode");
        assert!(image.size[0] > 0 && image.size[1] > 0);
        assert_eq!(image.pixels[0], super::egui::Color32::from_rgb(255, 0, 0));
    }

    #[test]
    fn filters_by_clinic_and_doctor_name() {
        let clinics = parse_jadwal_json(SAMPLE_JSON).expect("json valid");
        let by_clinic = filter_clinics(&clinics, Some("KLINIK KEBIDANAN"), "");
        assert_eq!(by_clinic.len(), 1);
        assert_eq!(by_clinic[0].doctors.len(), 1);

        let by_doctor = filter_clinics(&clinics, None, "enny");
        assert_eq!(by_doctor.len(), 1);
        assert_eq!(by_doctor[0].doctors.len(), 1);
        assert_eq!(
            by_doctor[0].doctors[0].nama_dokter,
            "Enny Harliany Alwi, Dr.,SpA (K), M.Kes."
        );

        let by_clinic_query = filter_clinics(&clinics, None, "kebidanan");
        assert_eq!(by_clinic_query.len(), 1);
        assert_eq!(by_clinic_query[0].nama_klinik, "KLINIK KEBIDANAN");
    }

    #[test]
    fn encodes_basic_auth_header_rfc4648() {
        assert_eq!(
            encode_basic_auth("Aladdin", "open sesame"),
            "Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ=="
        );
    }

    #[test]
    fn computes_hari_wib_from_epoch() {
        // 2026-12-30 06:00:00 UTC == 2026-12-30 13:00 WIB (RABU)
        assert_eq!(hari_from_unix_secs(1_798_610_400), "RABU");
    }

    #[test]
    fn debug_redacts_credentials() {
        let cfg = JadwalConfig {
            api_url: "https://api.rs.local/jadwal".to_owned(),
            basic_user: "secret-user".to_owned(),
            basic_pass: "secret-pass".to_owned(),
            photo_base_url: None,
        };
        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains("secret-user"));
        assert!(!dbg.contains("secret-pass"));
    }
}
