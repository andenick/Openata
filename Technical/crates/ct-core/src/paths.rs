//! Where user data lives. Override everything with `COMMON_TONE_HOME`.

use std::path::PathBuf;

fn var(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from)
}
pub fn home() -> PathBuf {
    if let Some(p) = var("COMMON_TONE_HOME") {
        return p;
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("Common Tone")
}
pub fn presets(slug: &str) -> PathBuf {
    home().join("Presets").join(slug)
}
/// One small file per running plugin instance, so agents can find it.
pub fn instances() -> PathBuf {
    home().join("instances")
}

/// User presets for a plugin as `(name, path)`, sorted.
pub fn user_presets(slug: &str) -> Vec<(String, PathBuf)> {
    let mut v: Vec<_> = std::fs::read_dir(presets(slug))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p)))
        .collect();
    v.sort();
    v
}
/// Turns a user-chosen name into a safe file name, or `None` if nothing usable is left.
pub fn safe_name(name: &str) -> Option<String> {
    let s: String =
        name.trim().chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '(' | ')')).take(64).collect();
    let s = s.trim().trim_start_matches('.').to_string();
    (!s.is_empty()).then_some(s)
}
pub fn save_user_preset(slug: &str, name: &str, value: &serde_json::Value) -> Result<PathBuf, String> {
    let name = safe_name(name).ok_or("the name needs at least one letter or digit")?;
    let dir = presets(slug);
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let path = dir.join(format!("{name}.json"));
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}
