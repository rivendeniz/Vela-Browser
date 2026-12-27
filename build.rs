fn main() {
    println!("cargo:rerun-if-changed=assets/vela.ico");
    println!("cargo:rerun-if-env-changed=VELA_GITHUB_REPO");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/vela.ico");
        res.set("ProductName", "VELA Tarayıcı");
        res.set(
            "FileDescription",
            "VELA — Hızlı, Reklamsız ve Şifre Kasalı Türkçe Rust Tarayıcı",
        );
        res.set("CompanyName", "VELA");
        res.set("OriginalFilename", "VELA.exe");
        res.set("LegalCopyright", "© 2026 VELA Tarayıcı");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Windows kaynak dosyası gömülemedi: {err}");
        }
    }
}
