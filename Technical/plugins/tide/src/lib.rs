//! Tide: tremolo and auto-pan. One wave turns left, right, low and high up and down, each reading
//! it from its own place in the cycle.

mod picture;

use ct_core::*;
use ct_dsp::filter::OnePole;
use ct_dsp::pitch::Drift;
use ct_dsp::util::time_coef;
use ct_ui::Plugin;
use std::f32::consts::PI;

const fn point(id: &'static str, name: &'static str, height: f32) -> P {
    P::lin(id, name, 0.0, 1.0, height).unit(Unit::Percent).smooth(0.0).desc("Loudness at one of sixteen places in the drawn wave, evenly spaced from beat to beat. Used while Wave is Drawn.")
}

/// Note lengths with a free setting in front.
const BEATS: &[&str] = &[
    "Free", "1/64", "1/32T", "1/32", "1/16T", "1/32D", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/2T", "1/4D", "1/2", "1/1T", "1/2D", "1 bar",
    "2 bars", "4 bars", "8 bars",
];

params! {
    BEAT = P::choice("beat", "Beat", BEATS, 9).desc("Length of one swing in notes, locked to the song so loops repeat exactly. Free uses Rate instead.");
    RATE = P::hz("rate", "Rate", 0.05, 24.0, 4.8).desc("Swings per second when Beat is Free. 4 to 7 Hz is a classic amp tremolo, under 0.5 Hz a slow drift, over 15 Hz a rough buzz.");
    DEPTH = P::pct("depth", "Depth", 0.65).desc("How far the level drops between swings. 50 % drops by 6 dB, 100 % goes to silence.");
    PAN = P::pct("pan", "Pan", 0.4).desc("How far left and right swing apart. 0 % is a plain tremolo, 100 % moves the sound from side to side at a steady loudness.");
    EDGE = P::bipolar("shape", "Shape", 0.0).desc("Bends the wave. The middle is a sine, right gets squarer until it chops, left turns into short pulses.");
    HARMONIC = P::pct("harmonic", "Harmonic", 0.0).desc("Lets highs and lows swing against each other. At 100 % one rises as the other falls: a soft, watery throb instead of a change in volume.");
    TOUCH = P::bipolar("touch", "Touch", 0.0).desc("Lets your playing set the depth. Right: loud notes swing more and quiet ones stay still. Left: loud notes push through steady and the swing comes in as they fade.");
    LEVEL = P::db("level", "Level", -18.0, 12.0, 0.0).desc("Output level, after loudness has been matched.");
    WAVE = P::choice("wave", "Wave", &["Shaped", "Drawn"], 0).group("Wave").desc("Shaped uses Shape and Peak. Drawn uses sixteen points you paint in the picture.");
    PEAK = P::lin("peak", "Peak", 0.04, 0.96, 0.5).unit(Unit::Percent).group("Wave").desc("Where the top sits. Low swells up fast and fades slowly, high creeps up and drops. The top always lands on the beat.");
    OFFSET = P::lin("offset", "Offset", -0.5, 0.5, 0.0).unit(Unit::Percent).group("Wave").desc("Slides the swing earlier or later against the beat, as a part of one swing.");
    SPLIT = P::hz("split", "Split", 100.0, 4000.0, 700.0).group("Feel").desc("Where Harmonic divides lows from highs. 500 to 900 Hz suits guitar and keys.");
    DRIFT = P::pct("drift", "Drift", 0.1).group("Feel").desc("Makes the speed wander a little, like a real circuit. Only when Beat is Free; locked swings never drift.");
    KEEP = P::toggle("keep_loudness", "Keep loudness", true).group("Feel").desc("Makes up for the loudness that swinging takes away, by at most 6 dB. Turn it off to have the tops stay at the original level.");
    P1 = point("p01", "Point 1", 1.0);
    P2 = point("p02", "Point 2", 0.75);
    P3 = point("p03", "Point 3", 0.35);
    P4 = point("p04", "Point 4", 0.2);
    P5 = point("p05", "Point 5", 0.45);
    P6 = point("p06", "Point 6", 0.8);
    P7 = point("p07", "Point 7", 0.7);
    P8 = point("p08", "Point 8", 0.45);
    P9 = point("p09", "Point 9", 0.25);
    P10 = point("p10", "Point 10", 0.12);
    P11 = point("p11", "Point 11", 0.05);
    P12 = point("p12", "Point 12", 0.0);
    P13 = point("p13", "Point 13", 0.0);
    P14 = point("p14", "Point 14", 0.05);
    P15 = point("p15", "Point 15", 0.2);
    P16 = point("p16", "Point 16", 0.6);
}

const POINTS: usize = 16;

/// One swing, 0..1 high. Position 0 is the beat.
#[derive(Clone, Copy)]
struct Wave {
    drawn: bool,
    peak: f32,
    edge: f32,
    y: [f32; POINTS],
    slope: [f32; POINTS],
    /// Averages of the height and its square, for keeping loudness.
    mean: f32,
    square: f32,
}
impl Wave {
    fn new(get: impl Fn(usize) -> f32) -> Self {
        let y: [f32; POINTS] = std::array::from_fn(|k| get(P1 + k));
        // Monotone cubic through the points: round, and never past them.
        let slope = std::array::from_fn(|k| {
            let (a, b) = (y[k] - y[(k + POINTS - 1) % POINTS], y[(k + 1) % POINTS] - y[k]);
            if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
        });
        let mut w = Self { drawn: get(WAVE) >= 0.5, peak: get(PEAK), edge: get(EDGE), y, slope, mean: 0.0, square: 0.0 };
        for k in 0..64 {
            let v = w.at((k as f32 + 0.5) / 64.0);
            w.mean += v / 64.0;
            w.square += v * v / 64.0;
        }
        w
    }
    /// Shaped wave from trough to trough, with the top at `peak`.
    fn shaped(&self, p: f32) -> f32 {
        let u = if p < self.peak { p / self.peak } else { (1.0 - p) / (1.0 - self.peak) };
        let v = 0.5 - 0.5 * (PI * u).cos();
        if self.edge > 0.0 {
            let k = 0.02 + 14.0 * self.edge * self.edge;
            0.5 + 0.5 * (k * (2.0 * v - 1.0)).tanh() / k.tanh()
        } else {
            v.max(0.0).powf(1.0 - 5.0 * self.edge)
        }
    }
    fn at(&self, p: f32) -> f32 {
        let p = p - p.floor();
        if !self.drawn {
            let p = p + self.peak;
            return self.shaped(p - p.floor());
        }
        let x = p * POINTS as f32;
        let k = (x as usize).min(POINTS - 1);
        let (t, n) = (x - k as f32, (k + 1) % POINTS);
        let (a, b, m, q) = (self.y[k], self.y[n], self.slope[k], self.slope[n]);
        a + t * (m + t * (3.0 * (b - a) - 2.0 * m - q + t * (2.0 * (a - b) + m + q)))
    }
    /// Factor that restores the average power of a swing.
    fn makeup(&self, depth: f32, bend: f32) -> f32 {
        let whole = 1.0 - depth * (1.0 - self.mean);
        let power = 1.0 - 2.0 * depth * (1.0 - self.mean) + depth * depth * (1.0 - 2.0 * self.mean + self.square);
        // `bend` 1 is a straight gain, 0.5 its square root.
        let p = power.max(1e-6).powf(2.0 * bend - 1.0) * whole.max(1e-6).powf(2.0 - 2.0 * bend);
        (1.0 / p.sqrt()).min(2.0)
    }
}
/// Square-root gains when panning, so that left and right always add up to the same power.
fn bend(pan: f32) -> f32 {
    1.0 - 0.5 * pan
}

struct Tide {
    sr: f32,
    wave: Wave,
    split: [OnePole; 2],
    drift: Drift,
    clock: f64,
    env: f32,
    /// Smoothed gains: left low, left high, right low, right high.
    gain: [f32; 4],
    fresh: bool,
    /// Loudest sample of each channel in and out since the last picture column.
    acc: [f32; 4],
    column: i64,
}
impl Tide {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            wave: Wave::new(|i| PARAMS[i].default),
            split: [OnePole::new(), OnePole::new()],
            drift: Drift::new(0x7469_6465),
            clock: 0.0,
            env: 0.0,
            gain: [1.0; 4],
            fresh: true,
            acc: [0.0; 4],
            column: 0,
        }
    }
}
/// Picture columns per swing.
const COLUMNS: f64 = 128.0;

impl Processor for Tide {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.split.iter_mut().for_each(|f| f.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.split.iter_mut().for_each(OnePole::reset);
        self.drift = Drift::new(0x7469_6465);
        self.drift.prepare(self.sr, 0.7);
        (self.clock, self.env, self.fresh) = (0.0, 0.0, true);
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if self.fresh || c.any_changed(&[WAVE, PEAK, EDGE]) || (P1..=P16).any(|i| c.changed(i)) {
            self.wave = Wave::new(|i| c.get(i));
        }
        if self.fresh || c.changed(SPLIT) {
            self.split.iter_mut().for_each(|f| f.set_freq(c.get(SPLIT)));
        }
        let beat = c.choice(BEAT);
        let locked = beat > 0;
        let beats = sync::in_meter(beat.max(1) - 1, c.transport.beats_per_bar);
        let wander = 2f32.powf(self.drift.tick() * 0.35 * c.get(DRIFT));
        let step = (c.get(RATE) * wander / self.sr) as f64;
        let (mut depth, mut pan, mut harmonic, mut level) = (c.ramp(DEPTH), c.ramp(PAN), c.ramp(HARMONIC), c.ramp_db(LEVEL));
        let (touch, offset) = (c.get(TOUCH), c.get(OFFSET));
        let keep = c.on(KEEP);
        // The gains move no faster than this, so a square wave chops without ticking.
        let soft = time_coef(0.7, self.sr) as f32;
        let (rise, fall) = (time_coef(8.0, self.sr) as f32, time_coef(250.0, self.sr) as f32);
        // The other fifteen random numbers of a chunk keep the wander at the same pace.
        for _ in 1..c.n {
            self.drift.tick();
        }
        let (mut shown, mut place) = (0.0, 0.0);
        for i in 0..c.n {
            place = if locked {
                c.beat_at(i) / beats
            } else {
                self.clock += step;
                self.clock
            };
            let p = (place - place.floor()) as f32 - offset;
            let x = [l[i], r[i]];
            let peak = x[0].abs().max(x[1].abs());
            self.env += (peak - self.env) * if peak > self.env { rise } else { fall };
            // 0 below -40 dBFS, 1 above -10 dBFS.
            let loud = ((20.0 * (self.env + 1e-6).log10() + 40.0) / 30.0).clamp(0.0, 1.0);
            let d = depth.tick() * if touch >= 0.0 { 1.0 - touch * (1.0 - loud) } else { 1.0 + touch * loud };
            let (apart, against) = (pan.tick(), harmonic.tick());
            let b = bend(apart);
            let makeup = if keep { self.wave.makeup(d, b) } else { 1.0 };
            let g = |shift: f32| {
                let v = 1.0 - d * (1.0 - self.wave.at(p + shift));
                makeup * if b > 0.999 { v } else { v.max(0.0).powf(b) }
            };
            let (left, right) = (0.0, 0.5 * apart);
            let low = [g(left), g(right)];
            let high = if against > 0.0 { [g(left + 0.5 * against), g(right + 0.5 * against)] } else { low };
            let want = [low[0], high[0], low[1], high[1]];
            if self.fresh {
                self.gain = want;
                self.fresh = false;
            }
            for (g, w) in self.gain.iter_mut().zip(want) {
                *g += (w - *g) * soft;
            }
            let trim = level.tick();
            let mut out = [0.0; 2];
            for k in 0..2 {
                let (lo, _) = self.split[k].tick_both(x[k]);
                let (a, b) = (self.gain[2 * k], self.gain[2 * k + 1]);
                // One band when both gains agree, so a plain tremolo is a plain gain.
                out[k] = (x[k] * b + lo * (a - b)) * trim;
            }
            (l[i], r[i]) = (out[0], out[1]);
            for (a, v) in self.acc.iter_mut().zip([x[0], x[1], out[0], out[1]]) {
                *a = a.max(v.abs());
            }
            let column = (place * COLUMNS).floor() as i64;
            if column != self.column {
                self.column = column;
                self.acc.iter().enumerate().for_each(|(k, v)| c.viz.push(k, *v));
                self.acc = [0.0; 4];
            }
            shown = d;
        }
        c.viz.set(0, (place - place.floor()) as f32);
        c.viz.set(1, if locked { (c.transport.bpm / 60.0 / beats) as f32 } else { c.get(RATE) * wander });
        for (k, slot) in [(0, 2), (2, 3)] {
            c.viz.set(slot, 20.0 * (0.5 * (self.gain[k] + self.gain[k + 1])).max(1e-3).log10());
        }
        c.viz.set(4, shown);
        c.viz.set(5, 20.0 * if keep { self.wave.makeup(shown, bend(c.get(PAN))) } else { 1.0 }.log10());
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "tide",
        name: "Tide",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Tremolo and auto-pan, from soft throb to hard chop",
        guide: "Use Tide to give held sounds a pulse or to move them across the stereo field. Set Beat to a note length to follow the song, or to Free and use Rate (4 to 7 Hz for amp-style tremolo). Pan decides what it is: 0 % is tremolo, 30 to 60 % swirls, 100 % is auto-pan at steady loudness. Shape goes from pulses through a sine to a chopper, and Harmonic turns the volume change into a tone change that suits electric piano and guitar. Touch lets playing loudness control the depth. Depth above 80 % leaves gaps, so lower it if the part loses its line. In mono an auto-pan becomes much weaker, because left and right move in opposite directions; a tremolo survives unchanged. For a wave of your own set Wave to Drawn and set p01 to p16.",
        params: PARAMS,
        presets: &[
            Preset { name: "Brown amp", desc: "Harmonic tremolo: lows and highs swap places, soft and watery; for guitar and electric piano", values: &[("beat", 0.0), ("rate", 5.2), ("depth", 0.75), ("pan", 0.0), ("harmonic", 1.0), ("drift", 0.25)] },
            Preset { name: "Surf amp", desc: "Quick plain tremolo with a slightly peaky wave, for clean guitar", values: &[("beat", 0.0), ("rate", 6.4), ("depth", 0.6), ("pan", 0.0), ("shape", -0.12), ("peak", 0.42)] },
            Preset { name: "Suitcase keys", desc: "Slow stereo throb from side to side, for electric piano", values: &[("beat", 0.0), ("rate", 3.1), ("depth", 0.7), ("pan", 1.0), ("shape", 0.3)] },
            Preset { name: "Slow drift", desc: "One gentle crossing every two bars; keeps a pad alive without being noticed", values: &[("beat", 19.0), ("depth", 0.45), ("pan", 1.0)] },
            Preset { name: "Sixteenth chop", desc: "Square gate in sixteenths that alternates between the speakers", values: &[("beat", 9.0), ("depth", 1.0), ("pan", 1.0), ("shape", 0.95)] },
            Preset { name: "Dotted pulses", desc: "Short pulses in dotted eighths that lean against the beat; for pads and drones", values: &[("beat", 11.0), ("depth", 0.95), ("pan", 0.3), ("shape", -0.6), ("peak", 0.15)] },
            Preset { name: "Bloom as it fades", desc: "Notes start steady and begin to swing as they die away; for guitar and vibraphone", values: &[("beat", 0.0), ("rate", 4.6), ("depth", 0.85), ("pan", 0.25), ("touch", -0.9)] },
            Preset { name: "Heartbeat", desc: "A drawn double pulse in half notes, one strong and one weak", values: &[("beat", 15.0), ("wave", 1.0), ("depth", 0.85), ("pan", 0.0)] },
            Preset { name: "Swirling tone", desc: "Highs and lows circle through the stereo field at different times; wide and shimmering", values: &[("beat", 12.0), ("depth", 0.8), ("pan", 1.0), ("harmonic", 0.5), ("split", 900.0)] },
            Preset { name: "Rough buzz", desc: "Tremolo so fast that it turns into grit, for transitions and drones", values: &[("beat", 0.0), ("rate", 21.0), ("depth", 0.9), ("pan", 0.6), ("shape", 0.2), ("drift", 0.6)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "position", unit: "", desc: "Place in the swing, 0 to 1. The top of a shaped wave is at 0." },
            MeterSpec { slot: 1, id: "speed", unit: "Hz", desc: "Swings per second right now." },
            MeterSpec { slot: 2, id: "gain_left", unit: "dB", desc: "Gain on the left right now, average of lows and highs." },
            MeterSpec { slot: 3, id: "gain_right", unit: "dB", desc: "Gain on the right right now, average of lows and highs." },
            MeterSpec { slot: 4, id: "depth", unit: "", desc: "Depth right now, after Touch, 0 to 1." },
            MeterSpec { slot: 5, id: "makeup", unit: "dB", desc: "Gain added to keep the loudness." },
        ],
        sidechain: false,
        new: || Box::new(Tide::new()),
    },
    hero: picture::hero,
    hero_params: &[P1..P16 + 1],
};
