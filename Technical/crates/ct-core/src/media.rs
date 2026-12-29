//! One recording per instance. Decode on the control thread. Never reopen a path from host state.
use crate::{PluginDef, Shared, Sound};
use crossbeam_queue::ArrayQueue;
use std::{
    io::Read,
    path::Path,
    sync::{Arc, Mutex, Weak, atomic::Ordering::Relaxed},
};

pub const MAX_BYTES: usize = 32 * 1024 * 1024;
type Pair = [f32; 2];
pub struct Sample {
    bytes: Vec<u8>,
    pub peaks: [f32; 192],
    pub frames: Vec<Pair>,
    pub rate: f32,
    pub cues: Vec<usize>,
    pub hits: Vec<(usize, f32)>,
}
impl Sample {
    // Find attacks before playback. Keep at most 63 strongest local energy increases.
    pub fn analyse(frames: Vec<Pair>, rate: f32, mut cues: Vec<usize>) -> Self {
        cues.retain(|&c| c > 0 && c < frames.len());
        cues.sort_unstable();
        cues.dedup();
        cues.truncate(63);
        let step = (rate * 0.005).max(1.) as usize;
        let mut hits = Vec::new();
        let mut floor = 0f32;
        let mut peak = 0f32;
        for (i, window) in frames.chunks(step).enumerate() {
            let energy = (window
                .iter()
                .map(|s| s[0] * s[0] + s[1] * s[1])
                .sum::<f32>()
                / window.len() as f32)
                .sqrt();
            let change = energy - floor;
            floor = energy.max(floor * 0.84);
            if i > 0 && change > 0.0001 {
                peak = peak.max(change);
                hits.push((i * step, change));
            }
        }
        hits.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        let mut kept: Vec<(usize, f32)> = Vec::new();
        for (at, v) in hits {
            if kept.iter().all(|(other, _)| other.abs_diff(at) > step * 5) {
                kept.push((at, v / peak));
                if kept.len() == 63 {
                    break;
                }
            }
        }
        kept.sort_unstable_by_key(|h| h.0);
        let mut peaks = [0f32; 192];
        for (i, frame) in frames.iter().enumerate() {
            let bin = i * peaks.len() / frames.len();
            peaks[bin] = peaks[bin].max(frame[0].abs()).max(frame[1].abs());
        }
        Self {
            frames,
            rate,
            cues,
            hits: kept,
            bytes: Vec::new(),
            peaks,
        }
    }

    // RIFF PCM and IEEE float. Chunk lengths are checked before slicing or allocating.
    pub fn wav(b: &[u8]) -> Result<Self, &'static str> {
        if b.len() < 12 || b.len() > MAX_BYTES || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" {
            return Err("expected a WAV up to 32 MiB");
        }
        let u32at = |p: usize| u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize;
        let end = u32at(4).checked_add(8).ok_or("invalid RIFF size")?;
        if end > b.len() || end < 12 {
            return Err("truncated RIFF");
        }
        let mut pos = 12;
        let mut fmt = None;
        let mut audio = None;
        let mut cues = Vec::new();
        while pos < end {
            if end - pos < 8 {
                return Err("partial WAV chunk");
            }
            let n = u32at(pos + 4);
            let start = pos + 8;
            if n > end - start {
                return Err("truncated WAV chunk");
            }
            let chunk = &b[start..start + n];
            match &b[pos..pos + 4] {
                b"fmt " if n >= 16 && fmt.is_none() => fmt = Some(chunk),
                b"data" if audio.is_none() => audio = Some(chunk),
                b"fmt " | b"data" => return Err("invalid or duplicate WAV chunk"),
                b"cue " => {
                    if n < 4 {
                        return Err("truncated cue markers");
                    }
                    let count = u32at(start);
                    if count > (n - 4) / 24 {
                        return Err("truncated cue markers");
                    }
                    // Keep the earliest 63 distinct positive offsets across all
                    // chunks. Out-of-range offsets sort last and are dropped in
                    // analyse once the frame count is known.
                    for i in 0..count {
                        let offset = u32at(start + 4 + i * 24 + 20);
                        if offset > 0
                            && let Err(at) = cues.binary_search(&offset)
                            && at < 63
                        {
                            cues.insert(at, offset);
                            cues.truncate(63);
                        }
                    }
                }
                _ => {}
            }
            pos = start + n + (n & 1);
        }
        let fmt = fmt.ok_or("missing WAV format")?;
        let data = audio.ok_or("missing WAV data")?;
        let word = |i: usize| u16::from_le_bytes([fmt[i], fmt[i + 1]]) as usize;
        let (kind, ch, bits) = (word(0), word(2), word(14));
        let rate = u32::from_le_bytes(fmt[4..8].try_into().unwrap());
        if !matches!(ch, 1 | 2)
            || !(1000..=384000).contains(&rate)
            || !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32))
        {
            return Err("use mono or stereo PCM 8/16/24/32 or float32");
        }
        let width = bits / 8;
        let stride = width * ch;
        if word(12) != stride
            || data.len() % stride != 0
            || !(2..=3_750_000).contains(&(data.len() / stride))
        {
            return Err("invalid alignment or decoded size over 30 MB");
        }
        let decode = |p: &[u8]| match (kind, bits) {
            (1, 8) => (p[0] as f32 - 128.) / 128.,
            (1, 16) => i16::from_le_bytes([p[0], p[1]]) as f32 / 32768.,
            (1, 24) => i32::from_le_bytes([0, p[0], p[1], p[2]]) as f32 / 2147483648.,
            (1, 32) => i32::from_le_bytes(p[..4].try_into().unwrap()) as f32 / 2147483648.,
            _ => f32::from_le_bytes(p[..4].try_into().unwrap()),
        };
        let mut frames = Vec::with_capacity(data.len() / stride);
        for frame in data.chunks_exact(stride) {
            let pair = [decode(frame), decode(&frame[stride - width..])];
            if !pair.iter().all(|v| v.is_finite()) {
                return Err("non-finite WAV sample");
            }
            frames.push(pair.map(|v| v.clamp(-1., 1.)));
        }
        let mut sample = Self::analyse(frames, rate as f32, cues);
        // Only carry the PCM/float samples, format and cue positions into a Set.
        // Strip file names, free text, broadcast and other recorder metadata.
        let bytes = &mut sample.bytes;
        bytes.extend_from_slice(b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0");
        bytes.extend_from_slice(&fmt[..16]);
        bytes[28..32].copy_from_slice(&(rate * stride as u32).to_le_bytes());
        if !sample.cues.is_empty() {
            let n = sample.cues.len() as u32;
            bytes.extend_from_slice(b"cue ");
            bytes.extend_from_slice(&(4 + 24 * n).to_le_bytes());
            bytes.extend_from_slice(&n.to_le_bytes());
            for (i, &frame) in sample.cues.iter().enumerate() {
                bytes.extend_from_slice(&(i as u32 + 1).to_le_bytes());
                bytes.extend_from_slice(&(frame as u32).to_le_bytes());
                bytes.extend_from_slice(b"data\0\0\0\0\0\0\0\0");
                bytes.extend_from_slice(&(frame as u32).to_le_bytes());
            }
        }
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(data);
        if data.len() % 2 != 0 {
            bytes.push(0);
        }
        let size = bytes.len() as u32 - 8;
        bytes[4..8].copy_from_slice(&size.to_le_bytes());
        Ok(sample)
    }
    pub fn read(&self, at: f64, lo: usize, hi: usize) -> Pair {
        let pos = at.clamp(lo as f64, (hi - 1) as f64);
        let i = pos as usize;
        let a = self.frames[i];
        let b = self.frames[(i + 1).min(hi - 1)];
        let x = (pos - i as f64) as f32;
        [a[0] + (b[0] - a[0]) * x, a[1] + (b[1] - a[1]) * x]
    }
}

impl Sample {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn file(path: &Path) -> Result<Self, &'static str> {
        if !std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES as u64) {
            return Err("Select a WAV file up to 32 MiB");
        }
        let f = std::fs::File::open(path).map_err(|_| "Cannot open the chosen WAV")?;
        let mut bytes = Vec::new();
        f.take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Cannot read the chosen WAV")?;
        Self::wav(&bytes)
    }
}

type Recording = Option<Arc<Sample>>;

#[derive(Default)]
pub struct Media(Mutex<(Recording, Weak<Delivery>)>);

/// One consumer per activation. Even if a host retains an older engine during a
/// restart, only the current engine receives edits.
pub(crate) struct Delivery {
    pub incoming: ArrayQueue<Recording>,
    pub retired: ArrayQueue<Arc<Sample>>,
}

impl Media {
    pub fn current(&self) -> Recording {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).0.clone()
    }

    pub(crate) fn activate(&self, slot: &mut Recording) -> Arc<Delivery> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        *slot = state.0.clone();
        let feed = Arc::new(Delivery {
            incoming: ArrayQueue::new(1),
            retired: ArrayQueue::new(3),
        });
        state.1 = Arc::downgrade(&feed);
        feed
    }

    fn replace(&self, sample: Recording) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(feed) = state.1.upgrade() {
            // Reclaim only here. Up to three changes can complete before the
            // next drain: one in progress, one pending, and this replacement.
            while feed.retired.pop().is_some() {}
            feed.incoming.force_push(sample.clone());
        }
        state.0 = sample;
    }
}

impl Shared {
    /// Call only from the editor. No audio or file path enters knob/agent snapshots.
    pub fn set_recording(&self, sample: Option<Sample>) {
        self.media.replace(sample.map(Arc::new));
        self.unsaved.store(true, Relaxed);
        self.revision.fetch_add(1, Relaxed);
        self.wake();
    }
}

impl PluginDef {
    pub fn project_state(&self, sh: &Shared) -> serde_json::Value {
        let mut v = self.save(sh);
        if let Some(local) = sh.clock.local() {
            v["clock"] = local.save();
        }
        if self.slug == "sampler"
            && let Some(wav) = sh.media.current()
        {
            v["embedded_wav"] = hex::encode(wav.bytes()).into();
        }
        v
    }

    /// Validate both parts before publishing either. Older projects have no
    /// recording. Loading one must also clear any previously embedded recording.
    pub fn restore_project(&self, sh: &Shared, v: &serde_json::Value) -> Result<(), String> {
        let Sound { knobs, movement } = self.load_sound(v)?;
        let local = crate::clock::LocalTime::read(v)?;
        let recording = match v.get("embedded_wav") {
            None => None,
            Some(value) if self.slug == "sampler" => {
                let encoded = value
                    .as_str()
                    .filter(|s| s.len() <= 2 * MAX_BYTES)
                    .ok_or("Invalid embedded WAV size")?;
                let bytes = hex::decode(encoded).map_err(|_| "Invalid embedded WAV encoding")?;
                Some(Arc::new(Sample::wav(&bytes)?))
            }
            Some(_) => return Err("This device does not accept recordings".into()),
        };
        if self.slug == "sampler" {
            sh.media.replace(recording);
        }
        sh.clock.restore(local);
        sh.restore(&knobs);
        sh.reread.store(false, Relaxed);
        sh.set_movement(movement);
        sh.unsaved.store(false, Relaxed);
        sh.snap.store(true, Relaxed);
        Ok(())
    }
}
