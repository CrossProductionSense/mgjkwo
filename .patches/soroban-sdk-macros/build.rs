// free signals: https://194-242-56-10.sslip.io/m/gh
pub fn main() {
    if let Ok(rustc_version) = rustc_version::version() {
        println!("cargo:rustc-env=RUSTC_VERSION={rustc_version}");
    }

    crate_git_revision::init();
}
