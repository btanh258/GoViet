fn main() {
    println!("cargo:rerun-if-changed=GoViet.ico");
    println!("cargo:rerun-if-changed=English.ico");
    winresource::WindowsResource::new()
        .set_icon("GoViet.ico")
        .set_icon_with_id("English.ico", "2")
        .set("ProductName", "Gõ Việt")
        .set("FileDescription", "Gõ Việt")
        // Legacy updaters look for these exact UTF-16 bytes in VERSIONINFO.
        .set("UpdateIdentity", "Gõ Việt Telex")
        .compile()
        .unwrap();
}
