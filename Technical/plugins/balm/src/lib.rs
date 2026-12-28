//! Balm: finds frequencies that stand out from their surroundings and lowers only those.

mod hero;
pub mod spot;

use ct_core::*;
use ct_dsp::{delay::DelayLine, spectral::StereoStft};
use ct_ui::Plugin;
use spot::{BANDS, Settings, Spotter};

params! {
    DEPTH = P::db("depth", "Depth", 0.0, 24.0, 10.0).desc("The most it may take away from any one frequency. 4 to 8 dB is natural, 15 and up is an effect.");
    SHARP = P::pct("sharpness", "Sharpness", 0.5).desc("Low makes broad, gentle dips. High makes narrow ones that leave the neighbours alone.");
    SELECT = P::db("selectivity", "Selectivity", 0.0, 15.0, 3.0).desc("How far a peak must stand out before it is touched. Higher leaves more of the sound alone.");
    SPEED = P::ms("recovery", "Recovery", 20.0, 1500.0, 140.0).desc("How soon a frequency comes back. Short follows single words and hits, long acts like a still equaliser.");
    FOCUS = P::hz("focus", "Focus", 80.0, 16_000.0, 3500.0).desc("Centre of the range it works in. Harshness sits around 2 to 6 kHz, mud around 250 Hz.");
    WIDTH = P::lin("focus_width", "Focus width", 1.0, 10.0, 4.0).desc("Width of that range in octaves. 1 is one area, 10 is the whole spectrum.");
    DELTA = P::toggle("delta", "Delta", false).desc("Hear only what is being removed. If it sounds like music, back off. Turn it off before you export.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Softened against untouched sound. The two stay in time.");
    PLACE = P::choice("place", "Applies to", &["Stereo", "Mid", "Side"], 0).group("Detail").desc("Mid treats a voice in the centre and leaves the sides open. Stereo keeps the image still.");
    RES = P::choice("resolution", "Resolution", &["Fast", "Normal", "Fine"], 1).group("Detail").desc("Delay against precision: about 21, 43 or 85 ms. Fine for low resonances and full mixes, Fast for drums. The DAW makes up the delay.");
    MATCH = P::toggle("match", "Match level", false).group("Detail").desc("Gives back the loudness that was taken, so you compare tone and not volume.");
    OUTPUT = P::db("output", "Output", -12.0, 12.0, 0.0).group("Detail").desc("Level after everything else.");
}

const OVERLAP: usize = 8;

/// FFT length for a resolution: the same time span at every sample rate.
pub fn fft_size(resolution: usize, sr: f32) -> usize {
    let scale = if sr > 150_000.0 { 4 } else if sr > 75_000.0 { 2 } else { 1 };
    (1024 << resolution.min(2)) * scale
}

struct Balm {
    sr: f32,
    /// One engine per resolution, so that switching never allocates.
    stft: Vec<StereoStft>,
    dry: [DelayLine; 2],
    spot: Vec<Spotter>,
    now: usize,
    /// Fades the output out and in around a change of resolution.
    fade: f32,
    delta: f32,
    match_db: f32,
    before: f32,
    after: f32,
    trim: f32,
}

impl Balm {
    fn new() -> Self {
        let mut b = Self {
            sr: 48_000.0,
            stft: vec![],
            dry: [DelayLine::new(), DelayLine::new()],
            spot: vec![],
            now: 1,
            fade: 1.0,
            delta: 0.0,
            match_db: 0.0,
            before: 0.0,
            after: 0.0,
            trim: 1.0,
        };
        b.prepare(48_000.0);
        b
    }
}

impl Processor for Balm {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.stft.clear();
        self.spot.clear();
        for k in 0..3 {
            let mut s = StereoStft::new();
            s.prepare(sr, fft_size(k, sr), OVERLAP);
            self.spot.push(Spotter::new(sr, s.size(), s.hop(), s.amplitude_scale()));
            self.stft.push(s);
        }
        self.dry = std::array::from_fn(|_| DelayLine::with_capacity(fft_size(2, sr) + 8));
        self.reset();
    }
    fn reset(&mut self) {
        self.stft.iter_mut().for_each(StereoStft::reset);
        self.spot.iter_mut().for_each(Spotter::reset);
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.fade = 1.0;
        self.delta = f32::NAN;
        self.match_db = 0.0;
        self.before = 0.0;
        self.after = 0.0;
        self.trim = 1.0;
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.stft.iter_mut().for_each(|s| s.set_start(samples));
        true
    }
    fn latency(&self) -> usize {
        fft_size(self.now, self.sr)
    }
    fn latency_for(&self, params: &dyn Fn(usize) -> f32) -> usize {
        fft_size(params(RES) as usize, self.sr)
    }
    fn tail(&self) -> f32 {
        0.2
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let want = c.choice(RES);
        let delta_to = c.on(DELTA) as u8 as f32;
        if self.delta.is_nan() {
            // First chunk after a reset: nothing to fade from.
            self.now = want;
            self.delta = delta_to;
        }
        if self.now != want && self.fade <= 0.0 {
            self.now = want;
            self.stft[want].reset();
            self.spot[want].reset();
        }
        let set = Settings {
            depth: c.get(DEPTH),
            sharp: c.get(SHARP),
            select: c.get(SELECT),
            recovery: c.get(SPEED),
            focus: c.get(FOCUS),
            width: c.get(WIDTH),
        };
        let place = c.choice(PLACE);
        let (stft, spot) = (&mut self.stft[self.now], &mut self.spot[self.now]);
        let latency = stft.latency();
        let (fade_step, delta_step) = (1.0 / (0.01 * self.sr), 1.0 / (0.015 * self.sr));
        let open = self.now == want;
        let slow = 1.0 - (-1.0 / (0.8 * self.sr)).exp();
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let target = if c.on(MATCH) { 10f32.powf(self.match_db / 20.0) } else { 1.0 };
        let mut trim = Ramp::new(self.trim, self.trim + (target - self.trim) * (c.n as f32 / (0.05 * self.sr)).min(1.0), c.n);
        let mut fresh = false;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let (wl, wr) = stft.tick(*l, *r, |a, b| {
                fresh = true;
                spot.analyse(a, b, place, &set);
                spot.apply(a, b, place);
            });
            self.dry[0].push(*l);
            self.dry[1].push(*r);
            let (dl, dr) = (self.dry[0].read(latency), self.dry[1].read(latency));
            self.fade = (self.fade + if open { fade_step } else { -fade_step }).clamp(0.0, 1.0);
            self.delta += (delta_to - self.delta).clamp(-delta_step, delta_step);
            let (m, g) = (mix.tick(), out.tick() * trim.tick() * self.fade);
            let done = |d: f32, w: f32| {
                let kept = d + m * (w - d);
                g * (kept + self.delta * (d - w - kept))
            };
            (*l, *r) = (done(dl, wl), done(dr, wr));
            self.before += (dl * dl + dr * dr - self.before) * slow;
            let (kl, kr) = (dl + m * (wl - dl), dr + m * (wr - dr));
            self.after += (kl * kl + kr * kr - self.after) * slow;
        }
        self.trim = trim.tick();
        self.match_db = (10.0 * ((self.before + 1e-9) / (self.after + 1e-9)).log10()).clamp(0.0, 12.0);
        if fresh {
            let (most, at) = spot.worst();
            c.viz.set(0, most);
            c.viz.set(1, at);
            c.viz.set(2, spot.mean_cut());
            c.viz.set(3, if c.on(MATCH) { self.match_db } else { 0.0 });
            for b in 0..BANDS {
                c.viz.set_curve(0, b, spot.level_db[b]);
                c.viz.set_curve(1, b, spot.cut_db[b]);
                c.viz.set_curve(2, b, spot.limit_db[b]);
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "balm",
        name: "Balm",
        kind: Kind::Effect,
        family: Family::Tone,
        tagline: "Finds harsh resonances on its own and softens only those",
        guide: "Use Balm on harsh vocals, ringing drums, brittle cymbals, honking guitars or a hard mix, when a still equaliser would dull everything. Put Focus on the trouble area (3500 Hz for harshness, 250 Hz for mud) and set Focus width in octaves. Turn on Delta and raise Depth or lower Selectivity until you hear only the unpleasant part, then turn Delta off. Read cut and cut_at: 2 to 6 dB on the worst moments is usual; if cut_mean goes above about 2 dB the sound is getting dull, so raise Selectivity. Solo tones and whistles count as resonances too. It delays the sound by 21 to 85 ms, which the DAW makes up, so it is not for live monitoring.",
        params: PARAMS,
        presets: &[
            Preset { name: "Harsh vocal", desc: "Loud, edgy notes of a voice lose their bite, quiet ones stay as they are", values: &[("depth", 9.0), ("focus", 3400.0), ("focus_width", 2.6), ("sharpness", 0.45), ("selectivity", 2.5), ("recovery", 90.0)] },
            Preset { name: "Gentle mix polish", desc: "Barely there: a full mix with fewer sore spots", values: &[("depth", 4.0), ("focus", 3000.0), ("focus_width", 6.0), ("sharpness", 0.3), ("selectivity", 2.5), ("recovery", 350.0), ("match", 1.0), ("resolution", 2.0)] },
            Preset { name: "Brittle cymbals", desc: "Metallic whistle in overheads and hats", values: &[("depth", 10.0), ("focus", 8000.0), ("focus_width", 2.5), ("sharpness", 0.75), ("selectivity", 2.5), ("recovery", 60.0)] },
            Preset { name: "Ringing snare", desc: "A drum's long ring is pulled down, the crack stays", values: &[("depth", 14.0), ("focus", 900.0), ("focus_width", 4.0), ("sharpness", 0.9), ("selectivity", 5.0), ("recovery", 180.0), ("resolution", 0.0)] },
            Preset { name: "Honky guitar", desc: "Nasal and boxy tones of electric or acoustic guitar", values: &[("depth", 8.0), ("focus", 1100.0), ("focus_width", 3.0), ("sharpness", 0.6), ("recovery", 120.0)] },
            Preset { name: "Mud and boom", desc: "Room modes and low mids that pile up on some notes", values: &[("depth", 10.0), ("focus", 220.0), ("focus_width", 3.0), ("sharpness", 0.6), ("selectivity", 4.0), ("recovery", 250.0), ("resolution", 2.0)] },
            Preset { name: "Flatten everything", desc: "Extreme: every peak is pressed into the crowd, for pads and sound design", values: &[("depth", 24.0), ("focus", 1200.0), ("focus_width", 10.0), ("sharpness", 1.0), ("selectivity", 0.5), ("recovery", 40.0), ("match", 1.0)] },
            Preset { name: "What does it hear", desc: "Delta on, wide and eager: listen to find where the trouble is", values: &[("delta", 1.0), ("depth", 18.0), ("focus", 2500.0), ("focus_width", 7.0), ("selectivity", 2.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "cut", unit: "dB", desc: "Largest reduction at any frequency right now." },
            MeterSpec { slot: 1, id: "cut_at", unit: "Hz", desc: "Frequency of that largest reduction, 0 if there is none." },
            MeterSpec { slot: 2, id: "cut_mean", unit: "dB", desc: "Average reduction over the focus range. Above 2 dB the sound gets dull." },
            MeterSpec { slot: 3, id: "match_gain", unit: "dB", desc: "Gain that Match level gives back." },
        ],
        sidechain: false,
        new: || Box::new(Balm::new()),
    },
    hero: hero::hero,
    hero_params: &[],
};
