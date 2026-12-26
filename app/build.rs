fn main() {
    println!("cargo:rerun-if-changed=../app/GoViet.ico");
    println!("cargo:rerun-if-changed=../app/English.ico");
    winresource::WindowsResource::new()
        .set_icon("../app/GoViet.ico")
        .set_icon_with_id("../app/English.ico", "2")
        .set("ProductName", "Gõ Việt")
        .set("FileDescription", "Gõ Việt Telex")
        .compile()
        .unwrap();
}
