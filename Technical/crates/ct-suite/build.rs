//! Chooses the plugins this library contains. By default all of them; with `CT_ONLY=keel` just
//! that one, and the linker drops the rest. Audio Units need this: one library holds at most four.
fn main() {
    println!("cargo:rerun-if-env-changed=CT_ONLY");
    let list = match std::env::var("CT_ONLY") {
        Ok(slug) if !slug.is_empty() => {
            assert!(slug.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "CT_ONLY must be one plugin slug");
            format!("{{ static ONE: &[&ct_ui::Plugin] = &[&ct_registry::{slug}::PLUGIN]; ONE }}")
        }
        _ => "ct_registry::all()".into(),
    };
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("plugins.rs");
    std::fs::write(out, list).unwrap();
}
