fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/app.ico");
        res.set("ProductName", "RustWinSettings");
        res.set("FileDescription", "Modern GPU-accelerated Windows 11 Settings built with Rust & GPUI");
        res.set("LegalCopyright", "MIT License - Loveyou117/RustWinSettings");
        let _ = res.compile();
    }
}
