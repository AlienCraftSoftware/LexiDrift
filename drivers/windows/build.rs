//! Puts the logo and the version into the keyboard, where Windows shows them and installers compare them.

const ICON: &str = "../../docs/brand/logo/icons/app.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon(ICON).set("ProductName", "LexiDrift").set("FileDescription", "LexiDrift");
        resource.compile().expect("the Windows SDK puts the logo in");
    }
}
