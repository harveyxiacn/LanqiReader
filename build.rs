fn main() {
    println!("cargo:rerun-if-changed=assets/lanqi.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/lanqi.ico")
        .set("FileDescription", "岚栖阅读")
        .set("ProductName", "Lanqi Reader")
        .compile()
        .expect("Windows SDK resource compiler");
}
