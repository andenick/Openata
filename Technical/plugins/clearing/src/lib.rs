//! Clearing: a dense, smooth reverb that steps back while the source plays.

mod bands;
pub mod duck;
mod picture;
pub mod space;

use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::spectral::SpectrumAnalyzer;
use ct_dsp::util::{lin_to_db, mix_equal_power};
use ct_ui::Plugin;
use duck::Duck;
use space::{Shape, Space};

/// Note lengths the decay can lock to, in beats. The first entry means "use the knob".
const LOCK: [f64; 6] = [0.0, 1.0, 2.0, 4.0, 8.0, 16.0];

params! {
    DECAY = P::skew("decay", "Decay", 0.2, 20.0, 2.4, 1.8).unit(Unit::Sec).desc("How long the tail takes to fall by 60 dB. Under 1 second is a room, 2 a plate or hall, over 6 an endless wash. Loudness stays about the same.");
    SIZE = P::pct("size", "Size", 0.45).desc("How large the space is. Small sounds close and coloured, large sounds distant and slow to build. Changing it bends the pitch of the tail for a moment.");
    PRE = P::skew("pre_delay", "Pre-delay", 0.0, 250.0, 40.0, 18.0).unit(Unit::Ms).desc("Gap before the reverb starts. 20 to 60 ms keeps words and attacks clear of the tail.");
    DAMP = P::pct("damping", "Damping", 0.45).desc("How much sooner the highs die than the mids. Low is bright and glassy, high is dark and soft.");
    LOWCUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 160.0).desc("Removes lows from the reverb only. 150 to 300 Hz keeps bass and kick clean.");
    MOTION = P::pct("motion", "Motion", 0.35).desc("Slow drift inside the tail. A little hides metallic ringing, a lot sounds like a chorus. At zero the tail stands perfectly still.");
    DUCK = P::lin("duck", "Duck", 0.0, 24.0, 6.0).unit(Unit::Db).desc("How far the reverb steps back while the source plays. It returns in the gaps. Needs no threshold: it compares the source with the tail.");
    MIX = P::pct("mix", "Mix", 0.3).desc("Balance of dry and reverb. Use 100 % on a return track.");
    FREEZE = P::toggle("freeze", "Freeze", false).group("Tail").desc("Holds the current tail for ever and lets nothing new in. The dry sound keeps playing over it.");
    LOCKED = P::choice("decay_lock", "Decay lock", &["Free", "1/4", "1/2", "1 bar", "2 bars", "4 bars"], 0).group("Tail").desc("Sets the decay to a note length at the song's tempo, so the tail has gone when the next bar starts. Free uses the Decay knob.");
    BASS = P::skew("bass_decay", "Bass decay", 0.25, 2.0, 1.0, 0.9).unit(Unit::Percent).group("Tail").desc("Decay of everything below about 220 Hz, relative to the mids. Under 100 % is tight, over 100 % is warm and heavy.");
    DAMP_HZ = P::hz("damp_from", "Damp from", 1000.0, 14000.0, 4200.0).group("Tail").desc("Where Damping takes hold. Lower softens the whole tail, higher only trims the air.");
    EARLY = P::pct("early", "Early", 0.45).group("Room").desc("Level of the first reflections, which say how near the walls are. Zero leaves a pure tail.");
    WIDTH = P::lin("width", "Width", 0.0, 1.5, 1.0).unit(Unit::Percent).group("Room").desc("Stereo width of the reverb. 0 % is mono, 100 % is natural.");
    HIGHCUT = P::hz("high_cut", "High cut", 1000.0, 20000.0, 14000.0).group("Room").desc("Removes highs from the reverb only, at once and for all of the tail.");
    FOCUS = P::pct("duck_focus", "Duck focus", 0.6).group("Duck").desc("At 0 % the whole reverb ducks together. At 100 % it ducks only in the range where the source is, so a bass note leaves the shimmer alone.");
    RETURN = P::skew("duck_return", "Return", 40.0, 2000.0, 300.0, 280.0).unit(Unit::Ms).group("Duck").desc("How long the reverb takes to come back after the source stops. Short pumps, long is unnoticed.");
}

pub const SLICES: usize = 16;
pub const POINTS: usize = 48;
/// Meter slots used by the picture.
pub mod slot {
    pub const DUCK: usize = 0;
    pub const WET: usize = 1;
    pub const DECAY: usize = 2;
    pub const BAND: usize = 3;
    pub const HEAD: usize = 8;
    pub const PHASE: usize = 9;
}
/// Frequency of point `k` of the picture.
pub fn point_hz(k: f32) -> f32 {
    40.0 * 400f32.powf(k / (POINTS - 1) as f32)
}
/// Seconds covered by the picture. Grows slower than the decay, so a longer tail also looks longer.
pub fn depth_s(decay: f32) -> f32 {
    2.6 * (decay / 2.0).powf(0.55)
}
/// The knobs turned into a tail, with the decay lock applied.
pub fn shape_of(p: impl Fn(usize) -> f32, bpm: f64) -> Shape {
    shape_in(p, bpm, 4.)
}
fn shape_in(p: impl Fn(usize) -> f32, bpm: f64, bar: f64) -> Shape {
    let beats = LOCK[(p(LOCKED) as usize).min(LOCK.len() - 1)];
    let beats = if beats >= 4.0 { beats * 0.25 * bar } else { beats };
    let decay = if beats > 0.0 { (beats * 60.0 / bpm.max(20.0)) as f32 } else { p(DECAY) };
    Shape { size: p(SIZE), decay_s: decay.clamp(0.2, 20.0), bass: p(BASS), damping: p(DAMP), damp_hz: p(DAMP_HZ) }
}

struct Clearing {
    sr: f32,
    space: Space,
    low: [Svf; 2],
    high: [Svf; 2],
    duck: Duck,
    wet: f32,
    spectrum: SpectrumAnalyzer,
    display_bands: [(f32, f32, f32); POINTS],
    slice: usize,
    since: f32,
    refresh: usize,
}

impl Clearing {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            space: Space::new(),
            low: [Svf::new(), Svf::new()],
            high: [Svf::new(), Svf::new()],
            duck: Duck::new(),
            wet: 0.0,
            spectrum: SpectrumAnalyzer::new(),
            display_bands: std::array::from_fn(|k| {
                let k = k as f32;
                (point_hz(k - 0.5), point_hz(k + 0.5), 4.0 * (point_hz(k) / 1000.0).log2())
            }),
            slice: 0,
            since: 0.0,
            refresh: 0,
        }
    }
    /// Publishes the wet spectrum: the newest slice always, and a fresh one every sixteenth of the depth.
    fn publish(&mut self, c: &Ctx, decay: f32) {
        let step = depth_s(decay) / SLICES as f32;
        self.since += c.n as f32 / self.sr;
        self.refresh += c.n;
        let next = self.since >= step;
        if next {
            self.since %= step;
            self.slice = (self.slice + 1) % SLICES;
        }
        if next || self.refresh as f32 > 0.02 * self.sr {
            self.refresh = 0;
            self.spectrum.update(3.0);
            for (k, &(low, high, tilt)) in self.display_bands.iter().enumerate() {
                let v = self.spectrum.level_between(low, high) + tilt;
                let i = self.slice * POINTS + k;
                c.viz.set_curve(i / viz::CURVE, i % viz::CURVE, ((v + 72.0) / 60.0).clamp(0.0, 1.0));
            }
            c.viz.set(slot::HEAD, self.slice as f32);
        }
        c.viz.set(slot::PHASE, self.since / step);
    }
}

impl Processor for Clearing {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.space.prepare(sr);
        for f in self.low.iter_mut().chain(&mut self.high) {
            f.prepare(sr);
        }
        self.duck.prepare(sr);
        self.spectrum.prepare(sr, (sr / 24.0) as usize);
        self.reset();
    }
    fn reset(&mut self) {
        self.space.reset();
        for f in self.low.iter_mut().chain(&mut self.high) {
            f.reset();
        }
        self.duck.reset();
        self.spectrum.reset();
        (self.wet, self.slice, self.since, self.refresh) = (0.0, 0, 0.0, 0);
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let shape = shape_in(|i| c.get(i), c.transport.bpm, c.transport.beats_per_bar);
        self.space.set(shape, c.get(PRE), c.get(MOTION), c.on(FREEZE), c.n);
        if c.changed(LOWCUT) {
            for f in &mut self.low {
                f.set(SvfMode::Highpass, c.get(LOWCUT), 0.707, 0.0);
            }
        }
        if c.changed(HIGHCUT) {
            for f in &mut self.high {
                f.set(SvfMode::Lowpass, c.get(HIGHCUT).min(0.45 * self.sr), 0.707, 0.0);
            }
        }
        self.duck.set(c.get(DUCK), c.get(FOCUS), c.get(RETURN), c.n);
        let (mut mix, mut early, mut width) = (c.ramp(MIX), c.ramp(EARLY), c.ramp(WIDTH));
        let fixed_mix = (!c.changed(MIX)).then(|| mix_equal_power(c.get(MIX)));
        let mut power = 0.0;
        for (l, r) in l.iter_mut().zip(r) {
            let ([el, er], [tl, tr]) = self.space.tick(*l, *r);
            let e = 1.5 * early.tick();
            let mut w = [tl + e * el, tr + e * er];
            for (k, w) in w.iter_mut().enumerate() {
                *w = self.high[k].tick(self.low[k].tick(*w));
            }
            let w = self.duck.tick(0.5 * (*l + *r), 0.5 * (*l - *r), w);
            let (m, s) = (0.5 * (w[0] + w[1]), 0.5 * (w[0] - w[1]) * width.tick());
            let (dry, wet) = fixed_mix.unwrap_or_else(|| mix_equal_power(mix.tick()));
            power += m * m + s * s;
            self.spectrum.push(m);
            *l = *l * dry + (m + s) * wet;
            *r = *r * dry + (m - s) * wet;
        }
        self.wet += (power / c.n as f32 - self.wet) * (1.0 - (-(c.n as f32) / (0.1 * self.sr)).exp());
        c.viz.set(slot::DUCK, self.duck.mean_db());
        c.viz.set(slot::WET, lin_to_db(self.wet.sqrt()).max(-90.0));
        c.viz.set(slot::DECAY, if c.on(FREEZE) { f32::INFINITY.min(999.0) } else { shape.decay_s });
        for (k, g) in self.duck.gains_db().iter().enumerate() {
            c.viz.set(slot::BAND + k, *g);
        }
        self.publish(c, shape.decay_s);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "clearing",
        name: "Clearing",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "A smooth reverb that stays out of the way",
        guide: "Use Clearing on anything that needs space without losing its place in the mix: vocals, keys, drums, whole buses. Set Decay to the song first (or Decay lock to a bar), then Size for near or far, Pre-delay 20 to 60 ms to keep attacks clear, and Low cut 150 to 300 Hz. Duck pulls the reverb down while the source plays, about 6 dB for a vocal, 12 or more for an obvious swell between phrases. Duck focus keeps that to the range where the source is. As an insert start at Mix 25 %; on a return track use 100 %. Watch the duck meter: if it never returns to 0, shorten Return. If the tail rings on drums, raise Motion or Size.",
        params: PARAMS,
        presets: &[
            Preset { name: "Vocal, close and clear", desc: "Plate-like vocal reverb that ducks under the words and fills the gaps", values: &[("decay", 1.6), ("size", 0.38), ("pre_delay", 38.0), ("damping", 0.4), ("low_cut", 240.0), ("duck", 9.0), ("mix", 0.3), ("early", 0.25), ("duck_return", 320.0)] },
            Preset { name: "Drum room", desc: "Short, tight room that glues a kit without washing it out", values: &[("decay", 0.55), ("size", 0.16), ("pre_delay", 0.0), ("damping", 0.35), ("low_cut", 90.0), ("motion", 0.15), ("duck", 0.0), ("mix", 0.28), ("early", 0.8), ("bass_decay", 0.7)] },
            Preset { name: "Snare plate", desc: "Bright, dense burst for snares and claps", values: &[("decay", 1.1), ("size", 0.28), ("pre_delay", 8.0), ("damping", 0.2), ("low_cut", 320.0), ("duck", 3.0), ("mix", 0.35), ("early", 0.15), ("damp_from", 8000.0)] },
            Preset { name: "Concert hall", desc: "Wide, slow hall for strings, pads and piano", values: &[("decay", 3.2), ("size", 0.85), ("pre_delay", 28.0), ("damping", 0.5), ("low_cut", 70.0), ("duck", 3.0), ("mix", 0.35), ("early", 0.55), ("bass_decay", 1.15), ("damp_from", 3200.0)] },
            Preset { name: "Swell between phrases", desc: "Hardly there while you play, then a big tail rises in every gap", values: &[("decay", 4.5), ("size", 0.7), ("pre_delay", 60.0), ("damping", 0.35), ("duck", 20.0), ("duck_focus", 0.0), ("duck_return", 700.0), ("mix", 0.5), ("low_cut", 200.0)] },
            Preset { name: "One bar and gone", desc: "Tail that has died away when the next bar starts, at any tempo", values: &[("decay_lock", 3.0), ("size", 0.45), ("damping", 0.4), ("duck", 6.0), ("mix", 0.35), ("low_cut", 180.0)] },
            Preset { name: "Dark corner", desc: "Muffled small space for bass, Rhodes and lo-fi drums", values: &[("decay", 1.0), ("size", 0.3), ("damping", 0.85), ("damp_from", 1500.0), ("high_cut", 4500.0), ("low_cut", 60.0), ("mix", 0.35), ("early", 0.6)] },
            Preset { name: "Endless", desc: "Very long drifting wash for ambient; ducks so notes stay readable", values: &[("decay", 16.0), ("size", 1.0), ("damping", 0.3), ("motion", 0.6), ("duck", 8.0), ("mix", 0.5), ("low_cut", 220.0), ("early", 0.0), ("width", 1.3)] },
            Preset { name: "Return track", desc: "Fully wet neutral starting point for a send", values: &[("mix", 1.0), ("decay", 2.2), ("size", 0.5), ("duck", 4.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: slot::DUCK, id: "duck", unit: "dB", desc: "How far the reverb is pulled down right now, averaged over four bands. 0 means it is fully back." },
            MeterSpec { slot: slot::WET, id: "reverb_level", unit: "dB", desc: "RMS level of the reverb before Mix. Compare it with the dry level." },
            MeterSpec { slot: slot::DECAY, id: "decay_in_use", unit: "s", desc: "RT60 of the mids after Decay lock. 999 while frozen." },
        ],
        sidechain: false,
        new: || Box::new(Clearing::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
