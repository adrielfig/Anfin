//! Puts the icon and the details shown in the file's properties into the program.

fn main() {
    println!("cargo:rerun-if-changed=assets/anfin.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_language(0x0409) // English
        .set_icon("assets/anfin.ico")
        .set("ProductName", "Anfin")
        .set("FileDescription", "Anfin - background music player")
        .set("Comments", env!("CARGO_PKG_DESCRIPTION"))
        .set("LegalCopyright", "MIT License")
        .set("InternalName", "anfin")
        .set("OriginalFilename", "Anfin.exe");
    res.compile().expect("could not add the icon and file details");
}
