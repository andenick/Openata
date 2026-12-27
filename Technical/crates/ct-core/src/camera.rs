//! The camera bus: a small file in shared memory through which `common-tone-camera` hands
//! what it sees to every plugin instance. Pictures never leave the camera program, only the
//! numbers in [`CHANNELS`].
//!
//! Layout, little-endian, 4-byte aligned: `magic u32, version u32, sequence u32, reserved u32,
//! time u64 (ms since 1970), values [f32; 32]`. One writer; readers tolerate a torn read because
//! every value is a valid number at any moment and is smoothed afterwards.

use memmap2::{MmapMut, MmapOptions};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::*};
use std::sync::{Arc, OnceLock};

/// `(id, name, what it follows)`. All run from 0 to 1. New ones go at the end.
pub const CHANNELS: &[(&str, &str, &str)] = &[
    ("right_height", "Right hand height", "0 at the bottom of the picture, 1 at the top"),
    ("right_side", "Right hand side", "0 at your left, 1 at your right"),
    ("right_open", "Right hand open", "0 is a fist, 1 a spread hand"),
    ("right_pinch", "Right pinch", "1 when thumb and index finger touch"),
    ("right_tilt", "Right hand tilt", "0.5 upright, towards 0 or 1 when leaning"),
    ("right_near", "Right hand near", "0 far from the camera, 1 close"),
    ("left_height", "Left hand height", "0 at the bottom of the picture, 1 at the top"),
    ("left_side", "Left hand side", "0 at your left, 1 at your right"),
    ("left_open", "Left hand open", "0 is a fist, 1 a spread hand"),
    ("left_pinch", "Left pinch", "1 when thumb and index finger touch"),
    ("left_tilt", "Left hand tilt", "0.5 upright, towards 0 or 1 when leaning"),
    ("left_near", "Left hand near", "0 far from the camera, 1 close"),
    ("spread", "Hands apart", "Distance between both hands"),
    ("motion", "Movement in view", "How much of the picture is changing"),
    ("motion_side", "Movement side", "Where the change happens, 0 your left, 1 your right"),
    ("motion_height", "Movement height", "Where the change happens, 0 bottom, 1 top"),
    ("light", "Light", "Brightness of the picture"),
    ("warmth", "Warmth", "0 blue light, 1 red light"),
];
pub const VALUES: usize = 32;
const MAGIC: u32 = 0x4D43_5443; // "CTCM"
const VERSION: u32 = 1;
const SIZE: usize = 24 + VALUES * 4;
/// A camera that has said nothing for this long counts as gone.
pub const STALE_MS: u64 = 500;

pub struct Bus {
    map: MmapMut,
}
// SAFETY: all access goes through atomics.
unsafe impl Sync for Bus {}

impl Bus {
    pub fn path() -> std::path::PathBuf {
        crate::paths::home().join("camera.bus")
    }
    /// Opens the bus, creating it if needed. May block on the file system.
    pub fn open() -> std::io::Result<Self> {
        Self::open_at(&Self::path())
    }
    pub fn open_at(path: &std::path::Path) -> std::io::Result<Self> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
        if f.metadata()?.len() < SIZE as u64 {
            f.set_len(SIZE as u64)?;
        }
        // SAFETY: the file is only ever touched through atomics; truncation by another program
        // would be fatal for any memory map, and nothing of ours truncates it.
        let map = unsafe { MmapOptions::new().len(SIZE).map_mut(&f)? };
        let bus = Self { map };
        bus.word(1).store(VERSION, Relaxed);
        bus.word(0).store(MAGIC, Release);
        Ok(bus)
    }
    fn word(&self, i: usize) -> &AtomicU32 {
        debug_assert!(i * 4 + 4 <= SIZE);
        // SAFETY: in bounds, page-aligned base, AtomicU32 has no invalid bit patterns.
        unsafe { &*(self.map.as_ptr().add(i * 4) as *const AtomicU32) }
    }
    fn time(&self) -> &AtomicU64 {
        // SAFETY: offset 16 is 8-aligned and in bounds.
        unsafe { &*(self.map.as_ptr().add(16) as *const AtomicU64) }
    }
    /// Publish one frame. Called by the camera program only.
    pub fn write(&self, values: &[f32]) {
        for (i, v) in values.iter().take(VALUES).enumerate() {
            let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
            self.word(6 + i).store(v.to_bits(), Relaxed);
        }
        self.time().store(crate::now_ms(), Relaxed);
        self.word(2).fetch_add(1, Release);
    }
    /// Lock-free and allocation-free.
    pub fn value(&self, i: usize) -> f32 {
        if i >= VALUES {
            return 0.0;
        }
        let v = f32::from_bits(self.word(6 + i).load(Relaxed));
        if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
    }
    pub fn sequence(&self) -> u32 {
        self.word(2).load(Acquire)
    }
    pub fn is_live(&self) -> bool {
        crate::now_ms().saturating_sub(self.time().load(Relaxed)) < STALE_MS
    }
}

/// The bus shared by all instances in this process, opened on first use. `None` if it cannot be
/// created, in which case camera sources rest at zero. Never call from the audio thread.
pub fn shared() -> Option<Arc<Bus>> {
    static BUS: OnceLock<Option<Arc<Bus>>> = OnceLock::new();
    BUS.get_or_init(|| Bus::open().ok().map(Arc::new)).clone()
}
