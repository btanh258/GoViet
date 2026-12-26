fn main() {
    // COM exports are resolved by name. No import library is consumed.
    println!("cargo:rustc-cdylib-link-arg=/NOIMPLIB");
    println!("cargo:rerun-if-changed=../app/GoViet.ico");
    winresource::WindowsResource::new()
        .set_icon("../app/GoViet.ico")
        .set("ProductName", "Gõ Việt")
        .set("FileDescription", "Gõ Việt Telex")
        .compile()
        .unwrap();
}
