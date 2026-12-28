fn main() {
    // w! accepts literals only. Generate both Win32 strings from the same
    // Cargo version as the executable's VERSIONINFO and update comparison.
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let version = env!("CARGO_PKG_VERSION");
    std::fs::write(
        out.join("window_identity.rs"),
        format!(
            r#"const TITLE: *const u16 = w!("Gõ Việt {version}");
const RELEASE_CLASS: *const u16 = w!("GoViet.Telex.{version}");"#
        ),
    )
    .unwrap();
    println!("cargo:rerun-if-changed=Cargo.toml");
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
