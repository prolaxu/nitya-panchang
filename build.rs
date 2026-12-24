fn main() {
    // Imported .rui files and stores are found and watched automatically.
    ruvi_build::compile("ui/app.rui");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/icon.ico");
        let mut exe = winresource::WindowsResource::new();
        exe.set_icon("packaging/icon.ico").set("ProductName", "Nitya Panchang").set("FileDescription", "Nitya Panchang");
        exe.compile().expect("the icon goes into the .exe");
    }
}
