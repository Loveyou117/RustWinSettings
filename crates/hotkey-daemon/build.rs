fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/app.ico");
        res.set("ProductName", "RustWinSettings Hotkey Daemon");
        res.set("FileDescription", "Lightweight Win+I interceptor for RustWinSettings");
        let _ = res.compile();
    }
}
