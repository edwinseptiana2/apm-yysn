fn main() {
    println!("cargo:rerun-if-changed=assets/app-icon.ico");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("assets/app-icon.ico");
        res.compile().expect("gagal mengompilasi resource ikon Windows");
    }
}
