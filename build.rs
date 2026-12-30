use std::path::PathBuf;

/// Ikon exe dari `APM_WINDOW_ICON_PATH` pada `.env` bila diatur dan
/// filenya ada; selain itu ikon bawaan `assets/app-icon.ico`.
fn configured_icon(manifest_dir: &std::path::Path) -> PathBuf {
    let default = manifest_dir.join("assets").join("app-icon.ico");
    let env_path = manifest_dir.join(".env");
    let Ok(text) = std::fs::read_to_string(&env_path) else {
        return default;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "APM_WINDOW_ICON_PATH" {
            let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
            if value.is_empty() {
                return default;
            }
            let path = PathBuf::from(value);
            let resolved = if path.is_absolute() {
                path
            } else {
                manifest_dir.join(path)
            };
            return if resolved.exists() { resolved } else { default };
        }
    }
    default
}

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let icon = configured_icon(&manifest_dir);
        println!("cargo:rerun-if-changed={}", icon.display());
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon(icon.to_string_lossy().as_ref());
        res.compile()
            .expect("gagal mengompilasi resource ikon Windows");
    }
}
