fn main() {
    println!("cargo:rerun-if-changed=assets");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    // DLL'ler yalnızca System32'den yüklensin; programın yanına konan sahte bir
    // DLL çalışmasın. Kalanını main'deki harden_dll_search kapatır.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    // Yukarıdaki yalnızca kendi bağımlılıklarımızı kapsar. opengl32 ise glu32'yi kendi
    // arar; bu yüzden program başlayıp arama yolu daraltıldıktan sonra yüklenir.
    println!("cargo:rustc-link-arg-bins=/DELAYLOAD:opengl32.dll");
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
    // Derleme saatini dosyaya yazma: aynı kod aynı dosyayı üretsin.
    println!("cargo:rustc-link-arg-bins=/Brepro");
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
