use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

// The two TSF libraries are installation resources. Portable typing and
// normal startup never need to inflate them.
fn package_ime(target: &str, name: &str) {
    let path = format!("../target/{target}-pc-windows-msvc/release/goviet_ime.dll");
    println!("cargo:rerun-if-changed={path}");
    let dll = fs::read(&path).unwrap_or_else(|e| panic!("Build goviet_ime first ({path}): {e}"));
    assert!(
        dll.len() <= 4 * 1024 * 1024,
        "IME exceeds the installation limit"
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&dll, 10);
    fs::write(output.join(format!("{name}.zlib")), compressed).unwrap();
    fs::write(output.join(format!("{name}.sha256")), Sha256::digest(dll)).unwrap();
}

fn main() {
    package_ime("i686", "GoViet32");
    package_ime("x86_64", "GoViet64");
    println!("cargo:rerun-if-changed=../app/GoViet.ico");
    println!("cargo:rerun-if-changed=../app/English.ico");
    winresource::WindowsResource::new()
        .set_icon("../app/GoViet.ico")
        .set_icon_with_id("../app/English.ico", "2")
        .set("ProductName", "Gõ Việt")
        .set("FileDescription", "Gõ Việt")
        // Legacy updaters look for these exact UTF-16 bytes in VERSIONINFO.
        .set("UpdateIdentity", "Gõ Việt Telex")
        .compile()
        .unwrap();
}
