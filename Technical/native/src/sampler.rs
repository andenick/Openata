//! Keys and Slices. Source decoding, cue detection and allocation happen before processing.
//! OPENATA_SAMPLER_WAV selects a user recording when constructing a new instance. A host
//! file picker can instead pass the chosen bytes to from_wav before handing off the processor.
use ct_core::{Ctx, Note, P, Processor, Unit};
use std::{io::Read, sync::LazyLock};

const VOICES: usize = 64;
const SLOTS: usize = 63;
const MAX_BYTES: usize = 32 * 1024 * 1024;
const IDS: [&str; SLOTS] = [
    "start",
    "length",
    "pitch",
    "stretch",
    "cutoff",
    "converter_amount",
    "release",
    "space",
    "mode",
    "attack",
    "decay",
    "sustain",
    "velocity",
    "repeat",
    "swing",
    "level",
    "press_to",
    "press",
    "slide_to",
    "slide",
    "side_to",
    "side",
    "curve",
    "fingers",
    "play",
    "glide",
    "chord",
    "voicing",
    "chord_spread",
    "strum",
    "recording",
    "tune",
    "stretch_by",
    "cycle",
    "fit_to_song",
    "on_release",
    "reverse",
    "loop",
    "loop_start",
    "loop_length",
    "cut_by",
    "sensitivity",
    "parts",
    "slice_plays",
    "first_pad",
    "shuffle",
    "slice_fade",
    "choke",
    "filter_type",
    "resonance",
    "filter_env",
    "filter_decay",
    "key_follow",
    "converter",
    "converter_rate",
    "converter_drive",
    "hiss",
    "wobble",
    "drift",
    "width",
    "spacing",
    "one_take_per_key",
    "tape_end",
];
const REPEAT_BEATS: [f32; 9] = [1., 2. / 3., 0.5, 1. / 3., 0.25, 1. / 6., 0.125, 1. / 12., 0.0625];

pub fn param(id: &'static str, name: &'static str) -> P {
    let menu = |items: &'static [&'static str], initial| P::choice(id, name, items, initial);
    let pct = |v| P::pct(id, name, v);
    let spec = match id {
        "mode" => menu(&["Keys", "Slices", "Spare 1", "Spare 2", "Spare 3", "Spare 4", "Spare 5", "Spare 6"], 0),
        "start" => pct(0.).desc("Begin farther into a key or slice."),
        "length" => pct(1.).desc("Play more of the selected region."),
        "pitch" | "tune" => P::lin(id, name, -24., 24., 0.).unit(Unit::Semi),
        "stretch" => P::log(id, name, 0.25, 4., 1.).unit(Unit::Percent),
        "cutoff" => P::hz(id, name, 30., 20000., 12000.),
        "converter_amount" => pct(0.).desc("Blend in the converter, its drive, reduced rate and hiss."),
        "release" => P::ms(id, name, 5., 12000., 210.),
        "space" => pct(0.08).desc("Feed a short stereo echo."),
        "attack" => P::lin(id, name, 0., 8000., 2.).unit(Unit::Ms),
        "decay" => P::ms(id, name, 10., 12000., 650.),
        "sustain" => pct(0.85),
        "velocity" => pct(0.78),
        "repeat" => menu(&["1/4", "1/4T", "1/8", "1/8T", "1/16", "1/16T", "1/32", "1/32T", "1/64"], 4)
            .desc("Set Press to Repeat and lean into a key to retrigger it in time."),
        "swing" => P::lin(id, name, 0.5, 0.75, 0.5).unit(Unit::Percent),
        "level" => P::db(id, name, -36., 12., -3.),
        "press_to" => menu(&["Swell", "Brightness", "Vibrato", "Pitch", "Repeat", "Start", "Pan", "Off"], 0),
        "slide_to" => menu(&["Start", "Brightness", "Vibrato", "Level", "Pitch", "Repeat", "Pan", "Off"], 0),
        "side_to" => menu(&["Pitch", "Vibrato", "Tone", "Pan", "Start", "Off", "Spare 1", "Spare 2"], 0),
        "press" => P::bipolar(id, name, 0.6),
        "slide" => P::bipolar(id, name, 0.5),
        "side" => P::bipolar(id, name, 1.),
        "curve" => menu(&["Soft", "Normal", "Firm", "Slow", "Stay", "Spare 1", "Spare 2", "Spare 3"], 1),
        "fingers" => menu(&["Each", "Hand", "Strongest", "Average", "Together", "Spare 1", "Spare 2", "Spare 3"], 0),
        "play" => menu(&["Poly", "Mono", "Legato", "Spare"], 0),
        "glide" => P::lin(id, name, 0., 3000., 0.).unit(Unit::Ms),
        "chord" => menu(
            &[
                "Off",
                "Octave",
                "Fifth",
                "Power",
                "Major",
                "Minor",
                "Sus 2",
                "Sus 4",
                "Dim",
                "Aug",
                "Major 6",
                "Minor 6",
                "Major 7",
                "Minor 7",
                "Seventh",
                "Major 9",
                "Minor 9",
                "Ninth",
                "Last held",
                "In key 3",
                "In key 4",
                "Spare 1",
                "Spare 2",
                "Spare 3",
            ],
            0,
        ),
        "voicing" => menu(&["As played", "Nearest", "Open", "Low root", "Spare 1", "Spare 2", "Spare 3", "Spare 4"], 0),
        "chord_spread" => pct(0.),
        "strum" => P::lin(id, name, -200., 200., 0.).unit(Unit::Ms),
        "recording" => menu(
            &[
                "Own sound",
                "House piano",
                "Felt",
                "Reed",
                "Glass",
                "Drawbars",
                "Tin",
                "Pluck",
                "Hollow",
                "Wire",
                "Low skin",
                "Spare 1",
                "Spare 2",
                "Spare 3",
                "Spare 4",
                "Spare 5",
            ],
            0,
        )
        .desc("Own sound uses the selected WAV or the house piano when no file was selected."),
        "stretch_by" => menu(&["Speed", "Hits", "Tone", "Cycle", "Spare 1", "Spare 2", "Spare 3", "Spare 4"], 0),
        "cycle" => P::lin(id, name, 10., 90., 40.).unit(Unit::Ms),
        "fit_to_song" => menu(&["Off", "1/2 bar", "1 bar", "2 bars", "4 bars", "8 bars"], 0),
        "on_release" => menu(&["Stop", "Play on", "Hold"], 0).desc("Fade, finish once, or latch until the same pad plays again."),
        "reverse" | "one_take_per_key" | "tape_end" => P::toggle(id, name, false),
        "loop" => menu(&["Off", "Forward", "There and back"], 0),
        "loop_start" => pct(0.25),
        "loop_length" => pct(0.65),
        "cut_by" => menu(&["Hits", "Equal parts", "Grid", "By hand", "Spare 1", "Spare 2", "Spare 3", "Spare 4"], 1)
            .desc("By hand uses cue markers embedded in the WAV. Missing markers fall back to equal parts."),
        "sensitivity" => pct(0.65),
        "parts" => P::int(id, name, 2, 64, 32),
        "slice_plays" => menu(&["Itself", "To the end"], 0),
        "first_pad" => P::int(id, name, 0, 127, 36),
        "shuffle" => pct(0.),
        "slice_fade" => P::lin(id, name, 0., 50., 2.).unit(Unit::Ms),
        "choke" => menu(&["Off", "Same pad", "All", "Groups"], 0).desc("Groups choke other pads in the same group of four."),
        "filter_type" => menu(&["Low pass", "High pass", "Band pass", "Notch", "Spare 1", "Spare 2", "Spare 3", "Spare 4"], 0),
        "resonance" => pct(0.12),
        "filter_env" => P::lin(id, name, -84., 84., 0.).unit(Unit::Semi),
        "filter_decay" => P::ms(id, name, 10., 12000., 350.),
        "key_follow" => pct(0.),
        "converter" => menu(&["Clean", "12 bit", "8 bit", "Console", "Spare 1", "Spare 2", "Spare 3", "Spare 4"], 1),
        "converter_rate" => pct(0.4),
        "converter_drive" => pct(0.22),
        "hiss" | "wobble" | "drift" => pct(0.),
        "width" => pct(0.5),
        "spacing" => P::int(id, name, 1, 48, 12)
            .desc("Distance between recorded roots in a chromatic strip of equally long takes, starting at MIDI key 0."),
        _ => unreachable!("unknown Sampler slot: {id}"),
    };
    let group = match IDS.iter().position(|&n| n == id).unwrap() {
        0..=8 => "Sample",
        9..=15 => "Envelope",
        16..=23 => "Fingers",
        24..=29 => "Play",
        30..=39 => "Playback",
        40..=47 => "Slices",
        48..=52 => "Filter",
        53..=59 => "Character",
        _ => "Takes",
    };
    spec.group(group)
}

type Pair = [f32; 2];
struct Sample {
    frames: Vec<Pair>,
    rate: f32,
    cues: Vec<usize>,
    hits: Vec<(usize, f32)>,
}
impl Sample {
    // Find attacks before playback. Keep at most 63 strongest local energy increases.
    fn analyse(frames: Vec<Pair>, rate: f32, mut cues: Vec<usize>) -> Self {
        cues.retain(|&c| c > 0 && c < frames.len());
        cues.sort_unstable();
        cues.dedup();
        cues.truncate(63);
        let step = (rate * 0.005).max(1.) as usize;
        let mut hits = Vec::new();
        let mut floor = 0f32;
        let mut peak = 0f32;
        for (i, window) in frames.chunks(step).enumerate() {
            let energy = (window.iter().map(|s| s[0] * s[0] + s[1] * s[1]).sum::<f32>() / window.len() as f32).sqrt();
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
        Self { frames, rate, cues, hits: kept }
    }

    // RIFF PCM and IEEE float. Chunk lengths are checked before slicing or allocating.
    fn wav(b: &[u8]) -> Result<Self, &'static str> {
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
                b"cue " if n >= 4 => {
                    let count = u32at(start);
                    if count > (n - 4) / 24 {
                        return Err("truncated cue markers");
                    }
                    for i in 0..count.min(64 - cues.len()) {
                        cues.push(u32at(start + 4 + i * 24 + 20))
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
        if !matches!(ch, 1 | 2) || !(1000..=384000).contains(&rate) || !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32)) {
            return Err("use mono or stereo PCM 8/16/24/32 or float32");
        }
        let width = bits / 8;
        let stride = width * ch;
        if word(12) != stride || data.len() % stride != 0 || !(2..=3_750_000).contains(&(data.len() / stride)) {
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
        Ok(Self::analyse(frames, rate as f32, cues))
    }
    fn read(&self, at: f64, lo: usize, hi: usize) -> Pair {
        let pos = at.clamp(lo as f64, (hi - 1) as f64);
        let i = pos as usize;
        let a = self.frames[i];
        let b = self.frames[(i + 1).min(hi - 1)];
        let x = (pos - i as f64) as f32;
        [a[0] + (b[0] - a[0]) * x, a[1] + (b[1] - a[1]) * x]
    }
}

// Ten small original single strikes and sustained tones, generated only once, shared by all instances.
static FACTORY: LazyLock<[Sample; 10]> = LazyLock::new(|| {
    std::array::from_fn(|k| {
        use std::f32::consts::TAU;
        let rate = 24000.;
        let shapes = [
            (2.01, 0.33, 3.02, 0.19, 2.7),
            (2.0, 0.16, 3.0, 0.05, 3.8),
            (2.0, 0.34, 5.0, 0.28, 1.2),
            (2.71, 0.47, 4.17, 0.19, 1.8),
            (2.0, 0.6, 4.0, 0.3, 0.12),
            (3.14, 0.45, 6.29, 0.3, 2.4),
            (3.0, 0.47, 5.0, 0.23, 5.2),
            (3.0, 0.42, 7.0, 0.16, 0.48),
            (2.002, 0.55, 3.005, 0.23, 0.55),
            (1.53, 0.21, 2.55, 0.15, 6.),
        ];
        let (a, h, b, j, decay) = shapes[k];
        let mut frames = Vec::with_capacity(36000);
        for n in 0..36000 {
            let t = n as f32 / rate;
            let phase = TAU * if k == 9 { 79. * t + 3. * (1. - (-26. * t).exp()) } else { 261.62555 * t };
            let fade = (t * 350.).min(1.) * ((1.5 - t) * 25.).min(1.);
            let amp = 0.49 * fade * (-decay * t).exp();
            let x = phase.sin() + h * (phase * a).sin();
            let airy = j * (-2.1 * t).exp();
            frames.push([amp * (x + airy * (phase * b).sin()), amp * (x + airy * (phase * b * 1.001).sin())]);
        }
        Sample::analyse(frames, rate, vec![])
    })
});

pub fn from_wav(bytes: &[u8]) -> Result<Box<dyn Processor>, &'static str> {
    Ok(Box::new(Sampler::init(Some(Sample::wav(bytes)?))))
}
pub fn new() -> Box<dyn Processor> {
    if let Some(path) = std::env::var_os("OPENATA_SAMPLER_WAV").filter(|p| !p.is_empty()) {
        let read = || {
            let mut bytes = Vec::new();
            if !std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES as u64) {
                return Err("select a WAV file up to 32 MiB");
            }
            let file = std::fs::File::open(path).map_err(|_| "cannot open the chosen WAV")?;
            file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|_| "cannot read the chosen WAV")?;
            from_wav(&bytes)
        };
        match read() {
            Ok(instance) => return instance,
            Err(error) => {
                eprintln!("Openata Sampler: {error}. Own sound is silent.");
                return Box::new(Sampler::init(Some(Sample::analyse(vec![[0.; 2]; 2], 48000., vec![]))));
            }
        }
    }
    Box::new(Sampler::init(None))
}

struct Block {
    p: [f32; SLOTS],
    sr: f32,
    beat: f32,
    bar: f32,
}
impl Block {
    fn choice(&self, i: usize) -> usize {
        self.p[i] as usize
    }
    fn slices(&self) -> bool {
        self.choice(8) == 1
    }
    fn interval(&self) -> f32 {
        self.beat * REPEAT_BEATS[self.choice(13)]
    }
    fn region(&self, sample: &Sample, key: u8, seed: u32) -> Option<(usize, usize)> {
        let len = sample.frames.len();
        if !self.slices() {
            return Some((0, len));
        }
        let mut bounds = [0usize; 65];
        let mut count = 1;
        match self.choice(40) {
            0 => {
                for &(at, strength) in &sample.hits {
                    if strength >= 1. - self.p[41] {
                        bounds[count] = at;
                        count += 1;
                    }
                }
            }
            2 => {
                let step = self.interval() * sample.rate / self.sr;
                while count < 64 && step * (count as f32) < len as f32 {
                    bounds[count] = (step * count as f32).round() as usize;
                    count += 1;
                }
            }
            3 => {
                for &at in &sample.cues {
                    bounds[count] = at;
                    count += 1;
                }
            }
            _ => {}
        }
        if count == 1 {
            count = self.choice(42).min(len);
            for (i, b) in bounds.iter_mut().enumerate().take(count) {
                *b = i * len / count
            }
        }
        bounds[count] = len;
        let mut idx = (key as usize).checked_sub(self.choice(44))?;
        if idx >= count {
            return None;
        }
        if count > 1 && (seed >> 8) as f32 / 16777216. < self.p[45] {
            idx = (idx + 1 + seed as usize % (count - 1)) % count;
        }
        let to = if self.choice(43) == 1 { len } else { bounds[idx + 1] };
        (bounds[idx] < to && to <= len).then_some((bounds[idx], to))
    }
}

#[derive(Default, Clone, Copy)]
struct Gesture {
    press: f32,
    slide: f32,
    bend: f32,
}
#[derive(Default, Clone, Copy)]
struct Motion {
    gain: f32,
    tone: f32,
    vibrato: f32,
    pitch: f32,
    start: f32,
    pan: f32,
    repeat: f32,
}
impl Motion {
    fn route(&mut self, target: usize, value: f32) {
        match target {
            0 => self.gain += value,
            1 => self.tone += value,
            2 => self.vibrato += value,
            3 => self.pitch += value * 12.,
            4 => self.repeat += value,
            5 => self.start += value,
            6 => self.pan += value,
            _ => {}
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Filter {
    one: f32,
    two: f32,
}
impl Filter {
    fn tick(&mut self, input: f32, g: f32, k: f32, inv: f32, kind: usize) -> f32 {
        let high = (input - (g + k) * self.one - self.two) * inv;
        let band = self.one + g * high;
        let low = self.two + g * band;
        self.one = band + g * high;
        self.two = low + g * band;
        match kind {
            1 => high,
            2 => band,
            3 => high + low,
            _ => low,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Voice {
    active: bool,
    down: bool,
    sustained: bool,
    releasing: bool,
    choke: bool,
    slices: bool,
    key: u8,
    owner: u8,
    ch: u8,
    source: usize,
    lo: usize,
    hi: usize,
    delay: u32,
    age: u32,
    velocity: f32,
    env: f32,
    filter_env: f32,
    from: f32,
    raw: Gesture,
    inherited: bool,
    master: Gesture,
    root: f32,
    finger: Gesture,
    landing: f32,
    tuning: f32,
    pos: f64,
    grain: f64,
    vibrato: f32,
    clock: f32,
    odd: bool,
    filter: [Filter; 2],
    held: Pair,
    decimate: usize,
    noise: u32,
    last: Pair,
    tail: Pair,
}
impl Voice {
    fn release(&mut self, policy: usize, choke: bool) {
        self.down = false;
        self.sustained = false;
        if self.delay > 0 || (choke && self.age == 0) {
            self.active = false;
            return;
        }
        self.choke |= choke;
        self.releasing |= choke || policy == 0;
    }
    fn motion(&mut self, block: &Block, n: usize, strongest: f32, mean: f32) -> Motion {
        let p = &block.p;
        if self.down {
            let curve = block.choice(22);
            let own = self.raw.press.max(self.master.press);
            let raw = match block.choice(23) {
                1 => own.max(0.6 * strongest),
                2 => 0.,
                3 => mean,
                4 => strongest,
                _ => own,
            };
            let pressure = ((raw - 0.05) / 0.85).clamp(0., 1.).powf(match curve {
                0 => 1.,
                2 => 2.2,
                _ => 1.5,
            });
            let falling = pressure < self.finger.press;
            let ms = match (curve, falling) {
                (3, false) => 120.,
                (3, true) => 400.,
                (4, true) => 6000.,
                (_, true) => 35.,
                _ => 8.,
            };
            let slew = |time: f32| 1. - (-std::f32::consts::LN_2 * n as f32 * 1000. / (time * block.sr)).exp();
            self.finger.press += (pressure - self.finger.press) * slew(ms);
            self.finger.bend += (self.raw.bend - self.finger.bend) * slew(3.);
            self.finger.slide += (self.raw.slide.max(self.master.slide) - self.finger.slide) * slew(8.);
        }
        let mut out = Motion::default();
        out.route(block.choice(16), self.finger.press * p[17]);
        let slide = if block.choice(18) == 0 {
            self.finger.slide
        } else {
            let x = self.finger.slide - self.landing;
            x.signum() * ((x.abs() - 0.08) / 0.42).clamp(0., 1.)
        };
        out.route([5, 1, 2, 0, 3, 4, 6, 7][block.choice(18)], slide * p[19]);
        out.pitch += self.tuning + self.master.bend;
        let side = self.finger.bend - self.tuning;
        if block.choice(20) == 0 {
            out.pitch += side * p[21]
        } else {
            out.route(
                [3, 2, 1, 6, 5, 7, 7, 7][block.choice(20)],
                side.signum() * ((side.abs() - 0.15) / 1.85).clamp(0., 1.) * p[21],
            )
        }
        out
    }

    fn render(&mut self, b: &Block, sample: &Sample, motion: Motion, left: &mut [f32], right: &mut [f32]) {
        use std::f32::consts::{PI, TAU};
        let p = &b.p;
        let sr = b.sr;
        let span = (self.hi - self.lo) as f64;
        let offset = ((p[0] + motion.start).clamp(0., 1.) as f64 * (span - 1.)).round();
        let length = ((span - offset) * p[1] as f64).round().max(1.);
        let lo = self.lo + offset as usize;
        let hi = (lo + length as usize).min(self.hi);
        let mut pitch = self.key as f32 - self.root;
        if p[25] > 0. {
            self.from *= (-(left.len() as f32) * 6907.75 / (sr * p[25])).exp();
            pitch += self.from;
        }
        let age = self.age as f32 / sr;
        pitch += p[2]
            + p[31]
            + motion.pitch
            + motion.vibrato * 0.55 * (TAU * self.vibrato).sin()
            + p[57] * 0.37 * (TAU * age * 4.73).sin()
            + p[58] * 0.56 * (TAU * age * 0.27).sin();
        self.vibrato = (self.vibrato + 5.7 * left.len() as f32 / sr).fract();
        let step = sample.rate / sr * (pitch.clamp(-108., 108.) / 12.).exp2();
        let method = b.choice(32);
        let mut rate = if (1..=3).contains(&method) { sample.rate / sr } else { step };
        if b.choice(34) > 0 {
            let bars = [0., 0.5, 1., 2., 4., 8.][b.choice(34)];
            rate = length as f32 / (bars * b.bar);
        }
        let inc = (rate / p[3]) as f64;
        let size = (sr
            * 0.001
            * match method {
                1 => 14.,
                2 => 64.,
                _ => p[33],
            }) as f64;
        let loop_start = (length - 1.) * p[38] as f64;
        let loop_len = ((length - loop_start) * p[39] as f64).max(1.);
        let loop_end = loop_start + loop_len;
        let looping = b.choice(37) != 0 && (self.down || self.sustained || b.choice(35) != 1);
        let repeat = motion.repeat.abs() > 0.03 && self.down && !self.choke;
        let interval = b.interval();
        let filter_decay = (-6907.755 * left.len() as f32 / (p[51] * sr)).exp();
        let cutoff = p[4] * ((self.filter_env * p[50] + (self.key as f32 - 60.) * p[52] + motion.tone * 50.) / 12.).exp2();
        self.filter_env *= filter_decay;
        let g = (PI * (cutoff / sr).clamp(0.0001, 0.44)).tan();
        let k = 1.8 - 1.65 * p[49];
        let inv = 1. / (1. + g * (g + k));
        let attack = (sr * 0.001 * p[9]).max(sr * 0.0005);
        let decay = 1. - (-6907.755 / (sr * p[10])).exp();
        let release = (-6907.755 / (sr * if self.choke { 5. } else { p[6] })).exp();
        let fade = if self.slices { sr * p[46] * 0.001 } else { sr * 0.001 };
        let gain = 0.62 * (1. - p[12] * (1. - self.velocity)) * (1. + motion.gain).clamp(0., 3.);
        let pan = motion.pan.clamp(-1., 1.);
        let hold = (1. + p[54] * p[54] * 27.).round() as usize;
        let bits = match b.choice(53) {
            1 => 2048.,
            2 => 128.,
            3 => 512.,
            _ => 0.,
        };
        let drive = 1. + 6. * p[55];
        let reverse = b.choice(36) == 1;
        let tail_decay = (-1381.551 / sr).exp();
        for (l, r) in left.iter_mut().zip(right) {
            if !self.active {
                break;
            }
            if self.delay > 0 {
                self.delay -= 1;
                continue;
            }
            if !self.slices && b.choice(62) == 1 && self.age as f32 >= sr * 8. {
                self.release(0, true);
            }
            if repeat && !self.choke {
                let limit = interval * 2. * if self.odd { 1. - p[14] } else { p[14] };
                self.clock += 1.;
                if self.clock >= limit {
                    self.clock -= limit;
                    self.odd = !self.odd;
                    self.pos = 0.;
                    self.grain = 0.;
                    self.env = 0.;
                    self.filter_env = 1.;
                    self.tail = self.last;
                }
            } else {
                self.clock = 0.
            }
            if self.releasing && (self.choke || self.age as f32 >= 0.020 * sr) {
                self.env *= release;
                if self.env < 0.00001 {
                    self.active = false;
                    break;
                }
            } else if (self.age as f32) < attack || (repeat && self.clock < attack) {
                self.env = (self.env + 1. / attack).min(1.);
            } else {
                self.env += (p[11] - self.env) * decay;
            }
            self.age = self.age.saturating_add(1);
            if !looping && self.pos >= length {
                // A short slice can finish before the finger has time to ask for Repeat.
                if self.down && (repeat || (b.choice(16) == 4 && p[17] != 0.) || (b.choice(18) == 5 && p[19] != 0.)) {
                    self.last = [0.; 2];
                    self.tail = [0.; 2];
                    continue;
                }
                self.active = false;
                break;
            }
            // All interpolation taps stay inside the selected slice, including the last one.
            let read = |pos: f64| {
                let mut at = pos;
                if looping && at >= loop_end {
                    let x = at - loop_start;
                    at = loop_start
                        + if b.choice(37) == 2 {
                            loop_len - (x.rem_euclid(2. * loop_len) - loop_len).abs()
                        } else {
                            x.rem_euclid(loop_len)
                        };
                }
                let tap = |x: f64| sample.read(if reverse { hi as f64 - 1. - x } else { lo as f64 + x }, lo, hi);
                let pair = tap(at);
                // Preserve loop duration. Approach the wrap point on a second head before crossing it.
                let width = (sample.rate as f64 * 0.003).min(loop_len * 0.2);
                if looping && b.choice(37) == 1 && at > loop_end - width {
                    let mix = ((at - loop_end + width) / width) as f32;
                    let head = tap(loop_start + at - loop_end);
                    [pair[0] + (head[0] - pair[0]) * mix, pair[1] + (head[1] - pair[1]) * mix]
                } else {
                    pair
                }
            };
            let mut x = if (1..=3).contains(&method) && (inc - step as f64).abs() > 1e-8 {
                // Two overlapping Hann windows. The playback head sets time, the taps set pitch.
                let t = self.grain / size;
                let shift = step as f64 - inc;
                let a = read(self.pos + (t - 0.5) * size * shift);
                let c = read(self.pos + ((t + 0.5).fract() - 0.5) * size * shift);
                let blend = 0.5 - 0.5 * (TAU * t as f32).cos();
                self.grain = (self.grain + 1.).rem_euclid(size);
                [c[0] + blend * (a[0] - c[0]), c[1] + blend * (a[1] - c[1])]
            } else {
                read(self.pos)
            };
            let edge = if looping || fade == 0. { 1. } else { ((length - self.pos) / inc) as f32 / fade };
            let start = if fade > 0. { (self.pos / inc) as f32 / fade } else { 1. };
            self.pos += inc;
            if p[5] > 0. {
                if self.decimate == 0 {
                    self.held = x.map(|v| {
                        let driven = (drive * v).tanh();
                        let y = if b.choice(53) == 3 { driven + 0.15 * driven * driven } else { driven };
                        if bits > 0. { (y * bits).round() / bits } else { y }
                    });
                    self.decimate = hold;
                }
                self.decimate -= 1;
                let noise = (noise(&mut self.noise) as f32 / u32::MAX as f32 - 0.5) * p[56] * 0.03;
                for (i, v) in x.iter_mut().enumerate() {
                    *v += (self.held[i] + noise - *v) * p[5]
                }
            }
            for (i, v) in x.iter_mut().enumerate() {
                let filtered = self.filter[i].tick(*v, g, k, inv, b.choice(48));
                let amp = gain * self.env * edge.min(start).clamp(0., 1.) * (1. + if i == 0 { -pan } else { pan });
                *v = filtered * amp + self.tail[i];
                self.tail[i] *= tail_decay;
            }
            self.last = x;
            *l += x[0];
            *r += x[1];
        }
    }
}

fn noise(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

const CHORDS: [&[u8]; 18] = [
    &[0],
    &[0, 12],
    &[0, 7],
    &[0, 7, 12],
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 2, 7],
    &[0, 5, 7],
    &[0, 3, 6],
    &[0, 4, 8],
    &[0, 4, 7, 9],
    &[0, 3, 7, 9],
    &[0, 4, 7, 11],
    &[0, 3, 7, 10],
    &[0, 4, 7, 10],
    &[0, 4, 7, 11, 14],
    &[0, 3, 7, 10, 14],
    &[0, 4, 7, 10, 14],
];
#[derive(Clone, Copy)]
struct Chord {
    keys: [u8; 9],
    len: usize,
}
impl Default for Chord {
    fn default() -> Self {
        Self { keys: [0; 9], len: 1 }
    }
}
impl Chord {
    fn build(root: u8, b: &Block, learned: Self, previous: Self) -> Self {
        let mut out = Self::default();
        out.keys[0] = root;
        if b.slices() {
            return out;
        }
        let chord = b.choice(26);
        let mut thirds = [0; 4];
        let intervals = match chord {
            18 => &learned.keys[..learned.len],
            19 | 20 => {
                let mut next = 0;
                for step in &mut thirds[1..] {
                    for _ in 0..2 {
                        next += 1;
                        while !matches!((root as usize + next) % 12, 0 | 2 | 4 | 5 | 7 | 9 | 11) {
                            next += 1;
                        }
                    }
                    *step = next as u8;
                }
                &thirds[..chord - 16]
            }
            _ => CHORDS.get(chord).copied().unwrap_or(&[0]),
        };
        for (i, &distance) in intervals.iter().enumerate().skip(1) {
            let mut key = root as i32 + distance as i32;
            match b.choice(27) {
                1 if i < previous.len => {
                    let to = previous.keys[i] as i32;
                    key += 12 * ((to - key + 5).div_euclid(12));
                    while key <= root as i32 {
                        key += 12
                    }
                }
                2 if i == 1 => key += 12,
                _ => {}
            }
            if i % 2 == 1 && b.p[28] >= 0.33 {
                key += 12
            }
            if i % 3 == 2 && b.p[28] >= 0.66 {
                key += 12
            }
            if i % 2 == 1 && b.p[28] >= 0.95 {
                key += 12
            }
            while key > 115 && key - 12 > root as i32 {
                key -= 12
            }
            if key <= 127 && !out.keys[..out.len].contains(&(key as u8)) {
                out.keys[out.len] = key as u8;
                out.len += 1;
            }
        }
        if b.choice(27) == 3 && root >= 12 && out.len < out.keys.len() {
            out.keys[out.len] = root - 12;
            out.len += 1;
        }
        out.keys[..out.len].sort_unstable();
        out
    }
}

struct Sampler {
    own: Option<Sample>,
    bank: &'static [Sample; 10],
    specs: [P; SLOTS],
    voices: [Voice; VOICES],
    channel: [Gesture; 16],
    damper: [bool; 16],
    seed: u32,
    previous: Chord,
    learned: Chord,
    mode: bool,
    delay: Vec<Pair>,
    cursor: usize,
    level: f32,
}
impl Sampler {
    fn init(own: Option<Sample>) -> Self {
        Self {
            own,
            bank: &FACTORY,
            specs: IDS.map(|id| param(id, id)),
            voices: [Voice::default(); VOICES],
            channel: [Gesture::default(); 16],
            damper: [false; 16],
            seed: 1,
            previous: Chord::default(),
            learned: Chord::default(),
            mode: false,
            delay: vec![[0.; 2]; 2],
            cursor: 0,
            level: 0.,
        }
    }
    fn victim(&self) -> usize {
        let mut best = 0;
        let mut min = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            if !v.active {
                return i;
            }
            let score = if v.choke {
                0.
            } else if v.releasing {
                1.
            } else if !v.down {
                2.
            } else if v.owner != v.key {
                3.
            } else {
                4.
            };
            let score = score + v.env * v.velocity * 0.9;
            if score < min {
                min = score;
                best = i
            }
        }
        best
    }
    fn play(&mut self, key: u8, ch: u8, velocity: f32, b: &Block) {
        let slices = b.slices();
        let requested = if slices { 0 } else { b.choice(30) };
        let source = match requested {
            0 if self.own.is_some() => 0,
            _ if slices => 5,
            1..=10 => requested,
            _ => 1,
        };
        let seed = noise(&mut self.seed);
        let sample = if source == 0 { self.own.as_ref().unwrap() } else { &self.bank[source - 1] };
        let Some((lo, hi)) = b.region(sample, key, seed) else { return };
        let chord = Chord::build(key, b, self.learned, self.previous);
        let mut glide = 0.;
        let mut legato = 0.;
        let mut latch = false;
        for voice in self.voices.iter_mut().filter(|v| v.active) {
            if ch != 0 && voice.ch == ch && voice.down {
                voice.inherited = true;
            }
            let same = voice.owner == key;
            let latched = same && voice.ch == ch && !voice.down && !voice.releasing && b.choice(35) == 2;
            latch |= latched;
            let choke = match b.choice(47) {
                1 => same,
                2 => true,
                3 => voice.owner / 4 == key / 4,
                _ => false,
            };
            let mono = matches!(b.choice(24), 1 | 2);
            if mono && voice.down {
                glide = voice.owner as f32 - key as f32;
                if b.choice(24) == 2 {
                    legato = voice.env
                }
            }
            if choke || mono || latched || (same && voice.ch == ch) {
                voice.release(0, true)
            }
        }
        if latch {
            return;
        }
        self.previous = chord;
        let raw = self.channel[ch as usize];
        for i in 0..chord.len {
            let rank = if b.p[29] >= 0. { i } else { chord.len - 1 - i };
            let delay = (b.p[29].abs() * 0.001 * b.sr * rank as f32 / (chord.len - 1).max(1) as f32).round() as u32;
            let slot = self.victim();
            let old = &self.voices[slot];
            let tail = if old.active { old.last } else { [0.; 2] };
            // One-take strips contain equally long recordings ordered by ascending root.
            let (lo, hi, root) = if !slices && b.choice(61) == 1 {
                let spacing = b.choice(60);
                let regions = 128usize.div_ceil(spacing).min(hi - lo);
                let index = (chord.keys[i] as usize / spacing).min(regions - 1);
                (lo + index * (hi - lo) / regions, lo + (index + 1) * (hi - lo) / regions, (index * spacing) as f32)
            } else {
                (lo, hi, if slices { key as f32 } else { 60. })
            };
            self.voices[slot] = Voice {
                root,
                master: if ch == 0 { Gesture::default() } else { self.channel[0] },
                active: true,
                down: true,
                slices,
                key: chord.keys[i],
                owner: key,
                ch,
                source,
                lo,
                hi,
                delay,
                velocity,
                from: glide,
                env: legato,
                filter_env: 1.,
                noise: noise(&mut self.seed),
                tail,
                raw,
                finger: Gesture { press: 0., ..raw },
                landing: raw.slide,
                tuning: raw.bend,
                ..Voice::default()
            };
        }
    }
    fn lift(&mut self, key: u8, ch: u8, b: &Block) {
        for v in self.voices.iter_mut().filter(|v| v.active && v.down && v.owner == key && v.ch == ch) {
            if self.damper[ch as usize] || self.damper[0] {
                v.down = false;
                v.sustained = true
            } else {
                v.release(b.choice(35), false)
            }
        }
    }
    fn note(&mut self, note: Note, b: &Block) {
        match note {
            Note::On { key, ch, vel } if vel > 0. => self.play(key & 127, ch & 15, vel.clamp(0., 1.), b),
            Note::Off { key, ch, .. } | Note::On { key, ch, .. } => self.lift(key & 127, ch & 15, b),
            Note::AllOff | Note::SoundOff | Note::Cc { cc: 120 | 123, .. } => {
                self.damper.fill(false);
                self.channel.fill(Gesture::default());
                for v in &mut self.voices {
                    v.release(0, true)
                }
            }
            Note::Cc { cc: 64, v, ch } => {
                let c = ch & 15;
                self.damper[c as usize] = v >= 0.5;
                for voice in &mut self.voices {
                    if voice.sustained && !self.damper[0] && !self.damper[voice.ch as usize] {
                        voice.release(b.choice(35), false)
                    }
                }
            }
            Note::Cc { cc: 74, v, ch } => self.note(Note::Timbre { v, ch, key: None }, b),
            Note::Cc { .. } => {}
            Note::Pressure { ch, key, .. } | Note::Timbre { ch, key, .. } | Note::Bend { ch, key, .. } => {
                let change = |g: &mut Gesture| match note {
                    Note::Pressure { v, .. } => g.press = v.clamp(0., 1.),
                    Note::Timbre { v, .. } => g.slide = v.clamp(0., 1.),
                    Note::Bend { semis, .. } => g.bend = semis.clamp(-96., 96.),
                    _ => {}
                };
                let ch = ch & 15;
                if key.is_none() {
                    change(&mut self.channel[ch as usize])
                }
                for v in self.voices.iter_mut().filter(|v| v.active && v.down) {
                    if ch == 0 && v.ch != 0 && key.is_none() {
                        change(&mut v.master);
                    } else if (ch == 0 || v.ch == ch) && key.map_or(!v.inherited, |k| k == v.owner) {
                        change(&mut v.raw)
                    }
                }
            }
        }
    }
    fn render(&mut self, b: &Block, notes: &[Note], l: &mut [f32], r: &mut [f32]) {
        if self.mode != b.slices() {
            for v in &mut self.voices {
                v.release(0, true)
            }
            self.mode = b.slices();
        }
        for &note in notes {
            self.note(note, b)
        }
        l.fill(0.);
        r.fill(0.);
        let mut count = 0usize;
        let mut sum = 0.;
        let mut max = 0f32;
        let mut held = Chord::default();
        held.len = 0;
        for v in self.voices.iter().filter(|v| v.active && v.down) {
            let press = v.raw.press.max(v.master.press);
            max = max.max(press);
            sum += press;
            count += 1;
            if b.choice(26) == 18 && v.age as f32 >= 0.3 * b.sr && held.len < 8 && !held.keys[..held.len].contains(&v.owner) {
                held.keys[held.len] = v.owner;
                held.len += 1;
            }
        }
        if held.len >= 2 {
            held.keys[..held.len].sort_unstable();
            let root = held.keys[0];
            for k in &mut held.keys[..held.len] {
                *k -= root
            }
            self.learned = held;
        }
        for v in self.voices.iter_mut().filter(|v| v.active) {
            let sample = if v.source == 0 { self.own.as_ref().unwrap() } else { &self.bank[v.source - 1] };
            let motion = v.motion(b, l.len(), max, sum / count.max(1) as f32);
            v.render(b, sample, motion, l, r);
        }
        let space = (b.p[7] + if b.choice(23) == 2 { 0.5 * max * b.p[17] } else { 0. }).clamp(0., 1.);
        let gain = 10f32.powf(b.p[15] / 20.);
        let ramp = (gain - self.level) / l.len().max(1) as f32;
        for (a, c) in l.iter_mut().zip(r) {
            let len = self.delay.len();
            let echo = [self.delay[(self.cursor + len / 5) % len][0], self.delay[self.cursor][1]];
            self.delay[self.cursor] =
                [*a * space + 0.42 * echo[1], *c * space + 0.42 * echo[0]].map(|v| if v.abs() < 1e-8 { 0. } else { v });
            self.cursor = (self.cursor + 1) % len;
            *a += echo[0] * 0.42;
            *c += echo[1] * 0.42;
            let mid = (*a + *c) * 0.5;
            let side = (*a - *c) * b.p[59];
            self.level += ramp;
            let safe = |x: f32| {
                let x = x * self.level;
                if x.abs() < 0.76 { x } else { x.signum() * (0.76 + 0.22 * ((x.abs() - 0.76) / 0.22).tanh()) }
            };
            *a = safe(mid + side);
            *c = safe(mid - side);
        }
        self.level = gain;
    }
}

impl Processor for Sampler {
    fn prepare(&mut self, sr: f32) {
        self.delay.resize((0.147 * sr.clamp(8000., 384000.)) as usize, [0.; 2]);
        self.reset()
    }
    fn reset(&mut self) {
        self.delay.fill([0.; 2]);
        self.cursor = 0;
        self.level = 0.;
        self.channel.fill(Gesture::default());
        self.damper.fill(false);
        self.voices.fill(Voice::default());
        self.mode = false;
        self.previous = Chord::default();
        self.learned = Chord::default();
        self.seed = 1;
    }
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = ctx.sr;
        let beat = sr * 60. / (ctx.transport.bpm as f32).clamp(10., 1000.);
        let b = Block {
            p: std::array::from_fn(|i| if i == 8 { ctx.choice(8) as f32 } else { self.specs[i].to_plain(ctx.norm(i)) }),
            sr,
            beat,
            bar: beat * (ctx.transport.beats_per_bar as f32).clamp(1., 32.),
        };
        self.render(&b, ctx.notes, l, r)
    }
    fn tail(&self) -> f32 {
        15.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_core::serde_json;
    fn defaults(sr: f32) -> Block {
        let p = IDS.map(|id| param(id, id).default);
        Block { p, sr, beat: sr / 2., bar: sr * 2. }
    }
    fn on(key: u8, ch: u8) -> Note {
        Note::On { key, ch, vel: 0.83 }
    }
    fn off(key: u8, ch: u8) -> Note {
        Note::Off { key, ch, vel: 0. }
    }
    fn run(s: &mut Sampler, b: &Block, notes: &[Note], frames: usize) -> Vec<f32> {
        let mut out = vec![0.; frames];
        for (i, l) in out.chunks_mut(32).enumerate() {
            let mut r = [0.; 32];
            s.render(b, if i == 0 { notes } else { &[] }, l, &mut r[..l.len()]);
            assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 0.981));
        }
        out
    }
    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0f32, |a, b| a.max(b.abs()))
    }
    fn wav(kind: u16, bits: u16, ch: u16, data: &[u8]) -> Vec<u8> {
        let mut v = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
        let stride = bits / 8 * ch;
        v.extend(kind.to_le_bytes());
        v.extend(ch.to_le_bytes());
        v.extend(48000u32.to_le_bytes());
        v.extend((48000 * stride as u32).to_le_bytes());
        v.extend(stride.to_le_bytes());
        v.extend(bits.to_le_bytes());
        v.extend(b"data");
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
        let len = v.len() as u32;
        v[4..8].copy_from_slice(&(len - 8).to_le_bytes());
        v
    }

    #[test]
    fn engine_converts_normalized_controls_and_starts_at_the_note_boundary() {
        use ct_core::{Engine, Family, Kind, PluginDef, Shared, Timed, Transport};
        use std::sync::Arc;
        let specs = Box::leak(Box::new(IDS.map(|id| param(id, id))));
        let def = Box::leak(Box::new(PluginDef {
            slug: "sampler",
            name: "Sampler",
            kind: Kind::Instrument,
            family: Family::Synth,
            tagline: "",
            guide: "",
            params: specs,
            presets: &[],
            bank: "",
            meters: &[],
            sidechain: false,
            new: || Box::new(Sampler::init(None)),
        }));
        let shared = Arc::new(Shared::new(specs));
        let mut engine = Engine::new(def, shared.clone());
        engine.prepare(48000.);
        let mut l = [0.; 4096];
        let mut r = [0.; 4096];
        for mode in [0., 1.] {
            shared.set_norm(8, specs[8].to_norm(mode));
            engine.reset();
            engine.process(&mut l, &mut r, None, &[Timed { at: 499, note: on(36, 1) }], Transport::default(), &mut vec![]);
            assert_eq!(peak(&l[..499]), 0.);
            assert!(peak(&l[499..]) > 0.05 && peak(&r[499..]) > 0.05);
            if mode == 1. { assert_eq!(peak(&l[3000..]), 0.) } else { assert!(peak(&l[3000..]) > 0.05) }
        }
    }

    #[test]
    fn control_order_matches_the_63_slots() {
        let doc: serde_json::Value = serde_json::from_str(include_str!("../../docs/tools.json")).unwrap();
        let tool = doc["tools"].as_array().unwrap().iter().find(|v| v["tool"] == "sampler").unwrap();
        let slots = tool["slots"].as_array().unwrap();
        assert_eq!(slots.len(), IDS.len());
        for (slot, id) in slots.iter().zip(IDS) {
            assert_eq!(slot["id"], id);
            let p = param(id, id);
            let plain = p.to_plain(p.to_norm(p.default));
            assert!((plain - p.default).abs() < 1e-5 * p.default.abs().max(1.), "{id}");
        }
    }
    #[test]
    fn wav_checks_every_boundary_and_pcm_sign() {
        let stereo = wav(1, 16, 2, &[0, 128, 0, 64, 0, 0, 0, 192]);
        let sample = Sample::wav(&stereo).unwrap();
        assert_eq!(sample.frames, vec![[-1., 0.5], [0., -0.5]]);
        assert!(from_wav(&stereo).is_ok());
        for i in 0..stereo.len() {
            assert!(Sample::wav(&stereo[..i]).is_err())
        }
        let mut broken = stereo.clone();
        broken[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Sample::wav(&broken).is_err());
        assert!(Sample::wav(&wav(3, 32, 1, &[255; 8])).is_err());
        assert!(Sample::wav(&wav(1, 16, 1, &[0; 5])).is_err());
        assert_eq!(Sample::wav(&wav(1, 24, 1, &[0, 0, 128, 0, 0, 64])).unwrap().frames, vec![[-1.; 2], [0.5; 2]]);
        assert_eq!(Sample::wav(&wav(1, 8, 1, &[0, 128])).unwrap().frames, vec![[-1.; 2], [0.; 2]]);
        for (kind, bits, raw) in [(1, 32, i32::MIN.to_le_bytes()), (3, 32, (-1f32).to_le_bytes())] {
            assert_eq!(Sample::wav(&wav(kind, bits, 1, &raw.repeat(2))).unwrap().frames, vec![[-1.; 2]; 2]);
        }
    }
    #[test]
    fn default_takes_play_at_each_rate_and_reset_identically() {
        let mut s = Sampler::init(None);
        for sr in [44100., 48000., 96000.] {
            let mut b = defaults(sr);
            s.prepare(sr);
            for i in 0..=10 {
                b.p[30] = i as f32;
                s.reset();
                let y = run(&mut s, &b, &[on(60, 0)], 2048);
                assert!(peak(&y) > 0.05, "recording {i}");
                s.reset();
                assert_eq!(y, run(&mut s, &b, &[on(60, 0)], 2048));
            }
            b.p[8] = 1.;
            assert!(peak(&run(&mut s, &b, &[on(36, 1)], 2048)) > 0.05);
        }
    }
    #[test]
    fn slice_boundaries_stay_isolated_in_reverse_and_under_stretch() {
        let bytes = [0i16; 2048].iter().chain(&[16384i16; 2048]).flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
        let sample = Sample::wav(&wav(1, 16, 1, &bytes)).unwrap();
        let mut b = defaults(48000.);
        b.p[8] = 1.;
        b.p[42] = 2.;
        b.p[7] = 0.;
        assert_eq!(b.region(&sample, 35, 8), None);
        assert_eq!(b.region(&sample, 36, 8), Some((0, 2048)));
        assert_eq!(b.region(&sample, 37, 8), Some((2048, 4096)));
        assert_eq!(b.region(&sample, 38, 8), None);
        b.p[40] = 0.;
        assert_eq!(b.region(&sample, 37, 8), Some((1920, 4096)));
        b.p[40] = 1.;
        let mut s = Sampler::init(Some(sample));
        s.prepare(48000.);
        for method in 0..=3 {
            b.p[32] = method as f32;
            b.p[3] = 1.6;
            b.p[36] = 1.;
            for looping in 0..=2 {
                b.p[37] = looping as f32;
                s.reset();
                assert_eq!(peak(&run(&mut s, &b, &[on(36, 0)], 8192)), 0.);
                assert!(peak(&run(&mut s, &b, &[on(37, 0)], 1024)) > 0.15);
            }
        }
    }
    #[test]
    fn pedal_and_same_pitch_channels_do_not_share_expression() {
        let mut s = Sampler::init(None);
        let mut b = defaults(48000.);
        b.p[6] = 15.;
        b.p[37] = 1.;
        s.prepare(b.sr);
        run(
            &mut s,
            &b,
            &[
                on(60, 1),
                on(60, 2),
                Note::Pressure { v: 1., ch: 1, key: None },
                Note::Bend { semis: 4., ch: 2, key: None },
                Note::Timbre { v: 0.8, ch: 2, key: Some(60) },
            ],
            4800,
        );
        let (a, c) = (s.voices[0].finger, s.voices[1].finger);
        assert!(a.press > 0.99 && a.slide == 0. && a.bend == 0.);
        assert!(c.press == 0. && c.slide > 0.79 && c.bend > 3.99);
        run(
            &mut s,
            &b,
            &[Note::Cc { cc: 64, v: 1., ch: 0 }, off(60, 1), Note::Pressure { v: 0., ch: 1, key: None }, on(63, 1)],
            1024,
        );
        assert!(s.voices[0].sustained && s.voices[0].finger.press == a.press);
        run(&mut s, &b, &[Note::Cc { cc: 64, v: 0., ch: 0 }], 4096);
        assert!(!s.voices[0].active && s.voices[1].active);
        run(&mut s, &b, &[on(65, 2), Note::Bend { semis: 1., ch: 2, key: None }], 2048);
        assert_eq!(s.voices[1].raw.bend, 4.);
        run(&mut s, &b, &[Note::AllOff], 1024);
        assert!(s.voices.iter().all(|v| !v.active));
    }
    #[test]
    fn chords_follow_their_owner_and_cancel_delayed_notes() {
        let mut s = Sampler::init(None);
        let mut b = defaults(48000.);
        b.p[26] = 4.;
        b.p[29] = 100.;
        b.p[6] = 5.;
        s.prepare(b.sr);
        run(&mut s, &b, &[on(60, 1), Note::Pressure { v: 0.9, ch: 1, key: Some(60) }], 1000);
        assert_eq!(s.voices.iter().filter(|v| v.down).count(), 3);
        assert_eq!(s.voices[1].delay, 1400);
        assert_eq!(s.voices[2].delay, 3800);
        assert_eq!(s.voices[1].raw.press, 0.9);
        run(&mut s, &b, &[off(60, 1)], 2048);
        assert!(s.voices.iter().all(|v| !v.active));
        b.p[26] = 0.;
        assert!(peak(&run(&mut s, &b, &[on(60, 1), off(60, 1)], 2048)) > 0.05);
    }
    #[test]
    fn short_pad_can_repeat_in_time_after_pressure_arrives_then_stop() {
        let mut s = Sampler::init(None);
        let mut b = defaults(48000.);
        b.p[8] = 1.;
        b.p[16] = 4.;
        b.p[7] = 0.;
        s.prepare(b.sr);
        run(&mut s, &b, &[on(36, 0)], 4096);
        let y = run(&mut s, &b, &[Note::Pressure { v: 1., ch: 0, key: None }], 16000);
        assert_eq!(peak(&y[..5900]), 0.);
        assert!(peak(&y[6100..7000]) > 0.05 && peak(&y[12100..13000]) > 0.05);
        assert_eq!(peak(&run(&mut s, &b, &[off(36, 0)], 8192)[2048..]), 0.);
    }
    #[test]
    fn bounded_polyphony_and_panic_across_mode_change() {
        let mut s = Sampler::init(None);
        let mut b = defaults(48000.);
        b.p[37] = 2.;
        b.p[49] = 1.;
        b.p[15] = 12.;
        b.p[5] = 1.;
        b.p[7] = 0.;
        s.prepare(b.sr);
        let notes = (0..96).map(|i| on(24 + i, i % 16)).collect::<Vec<_>>();
        run(&mut s, &b, &notes, 4096);
        assert_eq!(s.voices.iter().filter(|v| v.active).count(), 64);
        b.p[8] = 1.;
        run(&mut s, &b, &[], 1024);
        assert!(s.voices.iter().all(|v| !v.active));
        run(&mut s, &b, &[on(36, 0)], 512);
        let out = run(&mut s, &b, &[Note::AllOff], 2048);
        assert_eq!(peak(&out[1024..]), 0.);
    }
}
