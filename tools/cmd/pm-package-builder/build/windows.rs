//! Windows: the icon and version information in the executable, as `build.rs` describes.

pub(crate) fn attach_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=icon/pm-package-builder.ico");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("icon/pm-package-builder.ico");
    resource.set("ProductName", "PianoMachine");
    resource.set("FileDescription", "PM Package Builder");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=could not attach the application icon: {error}");
        println!(
            "cargo:warning=pm-package-builder will build and run with Windows' default icon and no \
             version information. This needs rc.exe from the Windows SDK."
        );
    }
}
