//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/smooth.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "String-Bag Smooth")
        .set("FileDescription", "String-Bag Smooth")
        .set("CompanyName", "String-Bag contributors")
        .set("OriginalFilename", "string-bag-smooth.exe")
        .set("InternalName", "string-bag-smooth")
        .set("LegalCopyright", "Smooth contributors, String-Bag contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
