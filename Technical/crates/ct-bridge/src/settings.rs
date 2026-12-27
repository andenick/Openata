//! The user's standing choice for new plugin instances, in `agent.json`.

use ct_core::{access, paths};
use serde_json::{Value, json};
use std::path::PathBuf;

pub fn file() -> PathBuf {
    paths::home().join("agent.json")
}
pub fn access_name(level: u32) -> &'static str {
    match level {
        access::READ => "read",
        access::CONTROL => "control",
        _ => "off",
    }
}
/// `COMMON_TONE_AGENT=off` overrides every other setting.
pub fn forced_off() -> bool {
    std::env::var("COMMON_TONE_AGENT").is_ok_and(|v| v.eq_ignore_ascii_case("off") || v == "0")
}
/// Off unless the user has said otherwise in a file that can be read.
pub fn default_access() -> u32 {
    if forced_off() {
        return access::OFF;
    }
    let chosen = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    match chosen.as_ref().and_then(|v| v["default_access"].as_str()) {
        Some("read") => access::READ,
        Some("control") => access::CONTROL,
        _ => access::OFF,
    }
}
pub fn set_default_access(level: u32) -> std::io::Result<()> {
    let path = file();
    std::fs::create_dir_all(paths::home())?;
    let tmp = path.with_extension("json.new");
    std::fs::write(&tmp, format!("{:#}\n", json!({ "default_access": access_name(level) })))?;
    std::fs::rename(tmp, path)
}
