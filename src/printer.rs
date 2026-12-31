//! Pencetakan label draft pasca-verifikasi Frista ke printer thermal
//! Epson TM-T82 (ESC/POS melalui spooler Windows, datatype RAW).
//!
//! Nama printer diambil dari `APM_PRINTER_NAME` pada `.env`/environment;
//! bila kosong, printer lokal yang namanya mengandung "TM-T82" dicari
//! otomatis. Isi label tidak pernah dicatat ke log.

/// Cetak label bukti verifikasi (draft). `datetime` sudah diformat
/// pemanggil, mis. "Rabu, 30 Desember 2026 11:05 WIB".
pub fn print_success_label(
    number: &str,
    rs_name: &str,
    footer_line: &str,
    datetime: &str,
) -> Result<(), String> {
    let bytes = build_label_bytes(number, rs_name, footer_line, datetime);
    print_raw(&bytes)
}

#[cfg(not(windows))]
fn print_raw(_bytes: &[u8]) -> Result<(), String> {
    Err("Pencetakan label hanya tersedia di Windows.".to_owned())
}

#[cfg(windows)]
fn print_raw(bytes: &[u8]) -> Result<(), String> {
    imp::print_raw(bytes)
}

#[cfg(test)]
mod tests {
    use super::{build_label_bytes, sanitize, wrap_text};

    #[test]
    fn label_contains_identity_status_and_cut_command() {
        let bytes = build_label_bytes(
            "1234567890123",
            "RS Al-Islam Bandung",
            "Sistem Informasi Manajemen RS Al-Islam Bandung",
            "Rabu, 30 Desember 2026 11:05 WIB",
        );
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("RS AL-ISLAM BANDUNG") || text.contains("RS Al-Islam Bandung"));
        assert!(text.contains("1234567890123"));
        assert!(text.contains("BERHASIL TERVERIFIKASI"));
        assert!(text.contains("DRAFT"));
        assert!(bytes.ends_with(&[0x1D, b'V', 66, 0]));
        assert!(bytes.starts_with(&[0x1B, b'@']));
    }

    #[test]
    fn sanitize_and_wrap_keep_label_ascii_within_width() {
        assert_eq!(sanitize("A—B–C•D"), "A-B-C?D");
        let long = "kata ".repeat(30);
        for line in wrap_text(&long, 48) {
            assert!(line.chars().count() <= 48);
            assert!(line.is_ascii());
        }
    }
}

/// Lebar kolom label 80mm pada font bawaan printer thermal.
const LABEL_WIDTH: usize = 48;

fn sanitize(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '—' | '–' => '-',
            c if c.is_ascii() && !c.is_control() => c,
            _ => '?',
        })
        .collect()
}

#[allow(clippy::assigning_clones)]
fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in sanitize(text).split_whitespace() {
        if word.chars().count() > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let mut rest = word.to_owned();
            while rest.chars().count() > width {
                let cut: String = rest.chars().take(width).collect();
                let byte_len = cut.len();
                lines.push(cut);
                rest = rest[byte_len..].to_owned();
            }
            current = rest;
            continue;
        }
        if current.is_empty() {
            current = word.to_owned();
        } else if current.chars().count() + 1 + word.chars().count() <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn build_label_bytes(number: &str, rs_name: &str, footer_line: &str, datetime: &str) -> Vec<u8> {
    const ESC: u8 = 0x1B;
    const GS: u8 = 0x1D;
    let mut out: Vec<u8> = Vec::new();
    let line = |out: &mut Vec<u8>, text: &str| {
        out.extend_from_slice(sanitize(text).as_bytes());
        out.push(b'\n');
    };
    let separator = "-".repeat(LABEL_WIDTH);

    out.extend_from_slice(&[ESC, b'@']); // init printer
    out.extend_from_slice(&[ESC, b'a', 1]); // center
    out.extend_from_slice(&[ESC, b'E', 1]); // bold on
    for wrapped in wrap_text(rs_name, LABEL_WIDTH) {
        line(&mut out, &wrapped);
    }
    out.extend_from_slice(&[ESC, b'E', 0]); // bold off
    line(&mut out, "ANJUNGAN PENDAFTARAN MANDIRI");
    line(&mut out, &separator);
    out.extend_from_slice(&[ESC, b'E', 1]);
    line(&mut out, "BUKTI VERIFIKASI WAJAH");
    out.extend_from_slice(&[ESC, b'E', 0]);
    line(&mut out, "*** DRAFT ***");
    out.extend_from_slice(&[ESC, b'a', 0]); // left
    line(&mut out, &format!("Tanggal : {datetime}"));
    line(&mut out, &format!("No. BPJS/NIK : {number}"));
    out.extend_from_slice(&[ESC, b'E', 1]);
    line(&mut out, "Status : BERHASIL TERVERIFIKASI");
    out.extend_from_slice(&[ESC, b'E', 0]);
    line(&mut out, &separator);
    out.extend_from_slice(&[ESC, b'a', 1]); // center
    for wrapped in wrap_text(footer_line, LABEL_WIDTH) {
        line(&mut out, &wrapped);
    }
    line(&mut out, "*** DRAFT: BELUM TERHUBUNG KE SIMRS ***");
    out.extend_from_slice(b"\n\n\n");
    out.extend_from_slice(&[GS, b'V', 66, 0]); // feed + full cut
    out
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod imp {
    use windows::Win32::Graphics::Printing::{
        ClosePrinter, DOC_INFO_1W, EndDocPrinter, EndPagePrinter, EnumPrintersW, OpenPrinterW,
        PRINTER_ENUM_LOCAL, PRINTER_HANDLE, PRINTER_INFO_5W, StartDocPrinterW, StartPagePrinter,
        WritePrinter,
    };
    use windows::core::PCWSTR;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn resolve_printer_name() -> Result<String, String> {
        if let Some(name) = super::super::frista::env_config_value("APM_PRINTER_NAME") {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_owned());
            }
        }
        find_tm_t82_printer().ok_or_else(|| {
            "Printer TM-T82 tidak ditemukan. Atur APM_PRINTER_NAME pada .env.".to_owned()
        })
    }

    #[allow(clippy::cast_ptr_alignment)] // buffer dari Vec<u8> heap (selalu ter-align memori) dibaca read_unaligned
    fn find_tm_t82_printer() -> Option<String> {
        // SAFETY: buffer dialokasikan sesuai kebutuhan dari panggilan pertama.
        unsafe {
            let mut needed: u32 = 0;
            let mut returned: u32 = 0;
            let _ = EnumPrintersW(
                PRINTER_ENUM_LOCAL,
                PCWSTR::null(),
                5,
                None,
                &raw mut needed,
                &raw mut returned,
            );
            if needed == 0 {
                return None;
            }
            let mut buffer = vec![0u8; needed as usize];
            EnumPrintersW(
                PRINTER_ENUM_LOCAL,
                PCWSTR::null(),
                5,
                Some(&mut buffer),
                &raw mut needed,
                &raw mut returned,
            )
            .ok()?;
            let base = buffer.as_ptr().cast::<PRINTER_INFO_5W>();
            for index in 0..returned {
                let info = std::ptr::read_unaligned(base.add(index as usize));
                if info.pPrinterName.is_null() {
                    continue;
                }
                let mut len = 0usize;
                while *info.pPrinterName.0.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(info.pPrinterName.0, len);
                let printer_name = String::from_utf16_lossy(slice);
                if printer_name.to_uppercase().contains("TM-T82") {
                    return Some(printer_name);
                }
            }
            None
        }
    }

    pub fn print_raw(bytes: &[u8]) -> Result<(), String> {
        let printer_name = resolve_printer_name()?;
        let name_wide = wide(&printer_name);
        let doc_name_wide = wide("APM Label Bukti Verifikasi");
        let datatype_wide = wide("RAW");
        let mut handle = PRINTER_HANDLE::default();
        // SAFETY: handle diinisialisasi OpenPrinterW dan ditutup di semua jalur keluar.
        unsafe {
            OpenPrinterW(PCWSTR(name_wide.as_ptr()), &raw mut handle, None)
                .map_err(|_| format!("Printer {printer_name} tidak dapat dibuka."))?;
            let result = print_with_open_handle(handle, bytes, &doc_name_wide, &datatype_wide);
            let _ = ClosePrinter(handle);
            result
        }
    }

    unsafe fn print_with_open_handle(
        handle: PRINTER_HANDLE,
        bytes: &[u8],
        doc_name_wide: &[u16],
        datatype_wide: &[u16],
    ) -> Result<(), String> {
        // SAFETY: semua string wide hidup selama panggilan spooler ini.
        unsafe {
            let doc_info = DOC_INFO_1W {
                pDocName: windows::core::PWSTR(doc_name_wide.as_ptr().cast_mut()),
                pOutputFile: windows::core::PWSTR::null(),
                pDatatype: windows::core::PWSTR(datatype_wide.as_ptr().cast_mut()),
            };
            if StartDocPrinterW(handle, 1, &raw const doc_info) == 0 {
                return Err("Gagal memulai dokumen cetak pada spooler.".to_owned());
            }
            let fail = |message: &str| -> String {
                let _ = EndPagePrinter(handle);
                let _ = EndDocPrinter(handle);
                message.to_owned()
            };
            if !StartPagePrinter(handle).as_bool() {
                return Err(fail("Gagal memulai halaman cetak pada spooler."));
            }
            let mut written_total = 0usize;
            while written_total < bytes.len() {
                let mut written: u32 = 0;
                let chunk = &bytes[written_total..];
                let ok = WritePrinter(
                    handle,
                    chunk.as_ptr().cast::<std::ffi::c_void>(),
                    u32::try_from(chunk.len()).unwrap_or(u32::MAX),
                    &raw mut written,
                );
                if !ok.as_bool() || written == 0 {
                    return Err(fail("Gagal menulis data label ke printer."));
                }
                written_total += written as usize;
            }
            let _ = EndPagePrinter(handle);
            if !EndDocPrinter(handle).as_bool() {
                return Err("Gagal mengakhiri dokumen cetak pada spooler.".to_owned());
            }
            Ok(())
        }
    }
}
