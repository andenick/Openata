//! macOS shows this text when it asks for the camera, and stops programs that have none. A program
//! outside an app bundle carries it in its own file.
fn main() {
    println!("cargo:rerun-if-changed=assets/Info.plist");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|v| v == "macos") {
        let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{dir}/assets/Info.plist");
    }
}
