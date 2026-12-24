//! Windows only: the app's icon and version information in the .exe.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/craft-suite.ico")
        .set("ProductName", "Reefora Slides")
        .set("FileDescription", "Reefora Slides: DeckCraft by ArtCraft with Ask AI and shared fonts")
        .set("CompanyName", "Md. Hafijur Rahman")
        .set("OriginalFilename", "craft-powerpoint.exe")
        .set("InternalName", "craft-powerpoint");
    if let Err(e) = res.compile() {
        println!("cargo:warning=built without icon/version resources: {e}");
    }
}
