//! Windows: the icon and version information in the executable, as `build.rs` describes.

pub(crate) fn attach_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    const ICON: &str = "../../../icon/pianomachine-pocket.ico";
    println!("cargo:rerun-if-changed={ICON}");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(ICON);
    resource.set("ProductName", "PianoMachine Pocket");
    resource.set("FileDescription", "PianoMachine Pocket");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=could not attach the application icon: {error}");
        println!(
            "cargo:warning=pianomachine-pocket will build and run with Windows' default icon and \
             no version information. This needs rc.exe from the Windows SDK."
        );
    }
}
