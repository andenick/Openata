//! What the user chose, kept in `camera.json` next to the presets.

use crate::COUNT;
use ct_core::camera::CHANNELS;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where the Max for Live device Lens listens.
pub const LENS_PORT: u16 = 9010;

/// What a hand's values do when it leaves the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Leave {
    /// Wait a quarter of a second, then glide to rest: 0, or the middle for tilt.
    #[default]
    Rest,
    /// Stay where they were.
    Hold,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Name of the camera; empty for the first one.
    pub camera: String,
    /// Switch the camera on when the program opens. Off unless the user asks for it.
    pub start_on_open: bool,
    /// The camera or its driver already delivers a mirror image.
    pub mirrored: bool,
    pub swap_hands: bool,
    /// 0 immediate to 1 very smooth.
    pub calm: f32,
    pub leave: Leave,
    /// Learned `[low, high]` by channel id. Channels that are not listed use 0 to 1.
    pub ranges: BTreeMap<String, [f32; 2]>,
    /// Numbers for the Max for Live device Lens, to this computer only. On from the start, so that
    /// Lens works at once; the port changes only if the user changes it.
    pub osc: bool,
    pub osc_port: u16,
    pub midi: bool,
    pub midi_port: String,
    /// 1 to 16.
    pub midi_channel: u8,
    pub dark: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            camera: String::new(),
            start_on_open: false,
            mirrored: false,
            swap_hands: false,
            calm: 0.5,
            leave: Leave::Rest,
            ranges: BTreeMap::new(),
            osc: true,
            osc_port: LENS_PORT,
            midi: false,
            midi_port: String::new(),
            midi_channel: 16,
            dark: true,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        ct_core::paths::home().join("camera.json")
    }
    /// A missing or damaged file gives the defaults; the camera then stays off.
    pub fn load(path: &Path) -> Self {
        let mut s: Self = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        s.calm = if s.calm.is_finite() { s.calm.clamp(0.0, 1.0) } else { 0.5 };
        s.midi_channel = s.midi_channel.clamp(1, 16);
        s.osc_port = s.osc_port.max(1024);
        s.ranges.retain(|id, r| CHANNELS.iter().any(|c| c.0 == id) && r.iter().all(|v| v.is_finite()) && r[0] < r[1]);
        s
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let fail = |e: std::io::Error| format!("cannot save {}: {e}", path.display());
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d).map_err(fail)?;
        }
        // Written beside and renamed, so that a crash cannot leave half a file.
        let tmp = path.with_extension("json.new");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).map_err(|e| e.to_string())?).map_err(fail)?;
        std::fs::rename(&tmp, path).map_err(fail)
    }
    pub fn range(&self, channel: usize) -> [f32; 2] {
        debug_assert!(channel < COUNT);
        self.ranges.get(CHANNELS[channel].0).copied().unwrap_or([0.0, 1.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_user_reaches_lens_but_is_not_filmed() {
        let s = Settings::load(Path::new("/no/such/camera.json"));
        assert!(s.osc && s.osc_port == 9010 && !s.midi && !s.start_on_open);
    }

    #[test]
    fn round_trip_and_damage() {
        let p = std::env::temp_dir().join(format!("ct-camera-settings-{}", std::process::id())).join("camera.json");
        let mut s = Settings { camera: "Front".into(), osc: false, leave: Leave::Hold, ..Settings::default() };
        s.ranges.insert("right_open".into(), [0.2, 0.7]);
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
        assert_eq!(s.range(2), [0.2, 0.7]);
        std::fs::write(&p, r#"{"midi_channel": 99, "osc_port": 1, "ranges": {"left_open": [0.9, 0.1], "nonsense": [0, 1]}}"#).unwrap();
        let s = Settings::load(&p);
        assert_eq!((s.midi_channel, s.osc_port, s.ranges.len(), s.start_on_open), (16, 1024, 0, false));
        std::fs::write(&p, "{ half a fi").unwrap();
        assert_eq!(Settings::load(&p), Settings::default());
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
