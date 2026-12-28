use std::{env, fs, path::PathBuf};
fn main() {
    let file = "../docs/tools.json";
    println!("cargo:rerun-if-changed={file}");
    let tools: serde_json::Value = serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    let count = tools["tools"].as_array().unwrap().len();
    let entries = (0..count)
        .map(|i| format!("construct::<{i}> as Factory"))
        .collect::<Vec<_>>()
        .join(",");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("constructors.rs"),
        format!("[{entries}]"),
    )
    .unwrap();
}
