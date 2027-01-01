fn main() {
    println!("cargo:rerun-if-changed=../../dist");
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut about = winresource::WindowsResource::new();
        about.set_icon("icon.ico").set("ProductName", "Silence").set("FileDescription", "Silence");
        // Only a Windows machine has what it takes to put the icon in.
        if let Err(e) = about.compile() {
            println!("cargo:warning=no icon: {e}");
        }
    }
}
