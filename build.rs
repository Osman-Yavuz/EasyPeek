fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    // Eksiksiz sürüm bilgisi ve açık bir yetki beyanı, programın ne olduğunu
    // hem kullanıcıya hem güvenlik yazılımlarına dürüstçe söyler.
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set_manifest_file("assets/easypeek.manifest")
        .set("ProductName", "EasyPeek")
        .set("FileDescription", "EasyPeek: snap tap (SOCD) aracı")
        .set("InternalName", "EasyPeek")
        .set("OriginalFilename", "EasyPeek.exe")
        .set("LegalCopyright", "MIT lisansı")
        .set("Comments", env!("CARGO_PKG_REPOSITORY"));
    if let Err(e) = res.compile() {
        println!("cargo:warning=Program bilgileri gömülemedi: {e}");
    }
}
