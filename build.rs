fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::path::Path::new("assets/icon.ico").exists() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "EasyPeek")
            .set("FileDescription", "EasyPeek");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Simge gömülemedi: {e}");
        }
    }
}
