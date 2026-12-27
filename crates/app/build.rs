//! Gives the Windows executable its icon and version details.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/icon.ico")
        .set("ProductName", "Aventas Companion")
        .set("FileDescription", "Aventas Companion")
        .set("CompanyName", "Aventas");
    resource.compile().expect("Windows resources compile");
}
