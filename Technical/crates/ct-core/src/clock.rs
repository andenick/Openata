//! Project-local musical timing. The audio device's sample clock and process
//! buffer always belong to the host. Never put machine settings into a sound.
use crate::{AtomicF32, Shared};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalTime {
    pub bpm: f32,
    pub numerator: u16,
    pub denominator: u16,
}

impl LocalTime {
    fn valid(self) -> bool {
        (1.0..=999.0).contains(&self.bpm)
            && (1..=99).contains(&self.numerator)
            && self.denominator.is_power_of_two()
            && self.denominator <= 64
    }
    pub fn beats_per_bar(self) -> f64 {
        self.numerator as f64 * 4.0 / self.denominator as f64
    }
    fn packed(self) -> u64 {
        self.bpm.to_bits() as u64
            | ((self.numerator as u64) << 32)
            | ((self.denominator as u64) << 48)
    }
    pub(crate) fn read(state: &Value) -> Result<Option<Self>, String> {
        let Some(obj) = state.get("clock") else {
            return Ok(None);
        };
        match obj["follow"].as_bool() {
            Some(true) => return Ok(None),
            Some(false) => {}
            None => return Err("Invalid clock mode".into()),
        }
        let word = |name: &str| {
            obj[name]
                .as_u64()
                .and_then(|x| u16::try_from(x).ok())
                .unwrap_or(0)
        };
        let t = Self {
            bpm: obj["bpm"].as_f64().unwrap_or(0.) as f32,
            numerator: word("numerator"),
            denominator: word("denominator"),
        };
        t.valid()
            .then_some(Some(t))
            .ok_or_else(|| "Invalid local clock".into())
    }
    pub(crate) fn save(self) -> Value {
        json!({"follow":false,"bpm":self.bpm,"numerator":self.numerator,"denominator":self.denominator})
    }
}

pub struct Clock {
    // One atomic change for the entire override. Zero always means follow.
    manual: AtomicU64,
    pub frames: AtomicU32,
    pub maximum: AtomicU32,
    host_bpm: AtomicF32,
    signature: AtomicU32,
    pub beats_per_bar: AtomicF32,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            manual: AtomicU64::new(0),
            frames: AtomicU32::new(0),
            maximum: AtomicU32::new(0),
            host_bpm: AtomicF32::new(0.),
            signature: AtomicU32::new(0),
            beats_per_bar: AtomicF32::new(4.),
        }
    }
}
impl Clock {
    pub fn local(&self) -> Option<LocalTime> {
        let bits = self.manual.load(Relaxed);
        (bits != 0).then(|| LocalTime {
            bpm: f32::from_bits(bits as u32),
            numerator: (bits >> 32) as u16,
            denominator: (bits >> 48) as u16,
        })
    }
    pub fn activate(&self, maximum: u32) {
        self.maximum.store(maximum, Relaxed);
        self.frames.store(0, Relaxed);
    }
    pub fn report(&self, bpm: Option<f64>, meter: Option<(u16, u16)>) {
        if let Some(v) = bpm {
            self.host_bpm.set(v as f32);
        }
        if let Some((n, d)) = meter {
            self.signature.store(((n as u32) << 16) | d as u32, Relaxed);
        }
    }
    pub fn host_bpm(&self) -> Option<f32> {
        let bpm = self.host_bpm.get();
        (bpm > 0.).then_some(bpm)
    }
    pub fn host_meter(&self) -> Option<(u16, u16)> {
        let sig = self.signature.load(Relaxed);
        (sig != 0).then_some(((sig >> 16) as u16, sig as u16))
    }
    pub(crate) fn restore(&self, local: Option<LocalTime>) {
        self.manual
            .store(local.map_or(0, LocalTime::packed), Relaxed);
    }
}

impl Shared {
    /// Editor preference for this device in this project. Presets and A/B
    /// change sounds without silently changing the user's sync policy.
    pub fn set_clock(&self, local: Option<LocalTime>) -> bool {
        if local.is_some_and(|t| !t.valid()) || self.clock.local() == local {
            return false;
        }
        self.clock.restore(local);
        self.unsaved.store(true, Relaxed);
        self.revision.fetch_add(1, Relaxed);
        self.wake();
        true
    }
}
