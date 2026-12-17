//! On Windows, puts the app's icon in `silentium.exe`: the file, the taskbar
//! and the window all take it from there (resource 1).

fn main() {
    println!("cargo:rerun-if-changed=../../packages/brand/icon/Silentium.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../packages/brand/icon/Silentium.ico");
        if let Err(error) = resource.compile() {
            // Without it the app still works, with the default icon.
            println!("cargo:warning=could not embed the icon: {error}");
        }
    }
}
