//! Berth: a ducker with a compressor in every band. Where the sidechain is loud, and only there,
//! the sound steps back.

pub mod bands;
mod hero;

use bands::{BANDS, Bands, Settings};
use ct_core::*;
use ct_dsp::{delay::DelayLine, spectral::StereoStft};
use ct_ui::Plugin;

params! {
    DEPTH = P::db("depth", "Depth", 0.0, 24.0, 8.0).desc("The most any frequency steps back. 3 to 6 dB clears a mix unheard, 12 and more pumps.");
    PRECISION = P::pct("precision", "Precision", 0.5).desc("Low moves broad areas together, high moves only the very frequencies the sidechain uses.");
    ATTACK = P::ms("attack", "Attack", 1.0, 300.0, 12.0).desc("How fast it makes room.");
    RELEASE = P::ms("release", "Release", 10.0, 2000.0, 160.0).desc("How fast it comes back. Set it by ear to the gaps between hits or words.");
    LOW = P::hz("low", "Low limit", 20.0, 20_000.0, 20.0).desc("Nothing below this moves.");
    HIGH = P::hz("high", "High limit", 20.0, 20_000.0, 20_000.0).desc("Nothing above this moves.");
    PLACE = P::bipolar("mid_side", "Mid/Side", 0.0).desc("Left ducks only the middle and leaves the sides wide, right ducks only the sides.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Ducked against untouched sound. The two stay in time.");
    THRESH = P::db("threshold", "Threshold", -60.0, 0.0, -32.0).group("Sidechain").desc("Sidechain level at which a frequency starts to step back; 12 dB above it Depth is reached.");
    FOLLOW = P::choice("threshold_mode", "Counts from", &["Loudest", "Fixed"], 0).group("Sidechain").desc("Loudest follows the strongest sidechain band between Low limit and High limit. Fixed counts in dBFS, so louder ducks more.");
    LISTEN = P::choice("listen", "Listen", &["Result", "Taken", "Sidechain"], 0).group("Sidechain").desc("Taken plays only what is being removed, Sidechain what makes it move. Set back to Result before you export.");
    RES = P::choice("resolution", "Resolution", &["Fast", "Normal", "Fine"], 1).group("Output").desc("Fast suits drums, Fine separates low notes. 21, 43 or 85 ms of delay, which the DAW makes up.");
    OUTPUT = P::db("output", "Output", -12.0, 12.0, 0.0).group("Output").desc("Level after everything else.");
}

const OVERLAP: usize = 8;

/// FFT length for a resolution: the same time span at every sample rate.
pub fn fft_size(resolution: usize, sr: f32) -> usize {
    let scale = if sr > 150_000.0 { 4 } else if sr > 75_000.0 { 2 } else { 1 };
    (1024 << resolution.min(2)) * scale
}

struct Engine {
    main: StereoStft,
    key: StereoStft,
    bands: Bands,
}

struct Berth {
    sr: f32,
    /// One engine per resolution, so that switching never allocates.
    engine: Vec<Engine>,
    dry: [DelayLine; 4],
    now: usize,
    fresh: bool,
    /// Fades out and in around a change of resolution.
    fade: f32,
    /// How much of result, taken and sidechain is heard.
    listen: [f32; 3],
}

impl Berth {
    fn new() -> Self {
        let mut b = Self {
            sr: 48_000.0,
            engine: vec![],
            dry: std::array::from_fn(|_| DelayLine::new()),
            now: 1,
            fresh: true,
            fade: 1.0,
            listen: [1.0, 0.0, 0.0],
        };
        b.prepare(48_000.0);
        b
    }
}

impl Processor for Berth {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.engine.clear();
        for k in 0..3 {
            let (mut main, mut key) = (StereoStft::new(), StereoStft::new());
            main.prepare(sr, fft_size(k, sr), OVERLAP);
            key.prepare(sr, fft_size(k, sr), OVERLAP);
            let bands = Bands::new(sr, main.size(), main.hop(), main.amplitude_scale());
            self.engine.push(Engine { main, key, bands });
        }
        self.dry = std::array::from_fn(|_| DelayLine::with_capacity(fft_size(2, sr) + 8));
        self.reset();
    }
    fn reset(&mut self) {
        for e in &mut self.engine {
            e.main.reset();
            e.key.reset();
            e.bands.reset();
        }
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.fade = 1.0;
        self.fresh = true;
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.engine.iter_mut().flat_map(|e| [&mut e.main, &mut e.key]).for_each(|s| s.set_start(samples));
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
        let listen: [f32; 3] = std::array::from_fn(|k| (k == c.choice(LISTEN)) as u8 as f32);
        if self.fresh {
            self.now = want;
            self.listen = listen;
            self.fresh = false;
        }
        if self.now != want && self.fade <= 0.0 {
            self.now = want;
            let e = &mut self.engine[want];
            e.main.reset();
            e.key.reset();
            e.bands.reset();
        }
        let set = Settings {
            depth: c.get(DEPTH),
            precision: c.get(PRECISION),
            attack: c.get(ATTACK),
            release: c.get(RELEASE),
            low: c.get(LOW),
            high: c.get(HIGH),
            place: c.get(PLACE),
            thresh: c.get(THRESH),
            follow: c.choice(FOLLOW) == 0,
        };
        let Engine { main, key, bands } = &mut self.engine[self.now];
        let latency = main.latency();
        let (open, fade_step) = (self.now == want, 1.0 / (0.01 * self.sr));
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let mut fresh = false;
        for i in 0..c.n {
            let (kl, kr) = c.sidechain.map_or((0.0, 0.0), |(a, b)| (a[i], b[i]));
            // Both transforms hop on the same sample, the sidechain first.
            key.tick(kl, kr, |a, b| bands.listen(a, b, &set));
            let (wl, wr) = main.tick(l[i], r[i], |a, b| {
                fresh = true;
                bands.duck(a, b);
            });
            let mut dry = [l[i], r[i], kl, kr];
            for (d, x) in self.dry.iter_mut().zip(&mut dry) {
                d.push(*x);
                *x = d.read(latency);
            }
            self.fade = (self.fade + if open { fade_step } else { -fade_step }).clamp(0.0, 1.0);
            for (now, to) in self.listen.iter_mut().zip(listen) {
                *now += (to - *now).clamp(-fade_step, fade_step);
            }
            let (m, g) = (mix.tick(), out.tick() * self.fade);
            let done = |d: f32, w: f32, k: f32| {
                let result = d + m * (w - d);
                g * (result * self.listen[0] + (d - result) * self.listen[1] + k * self.listen[2])
            };
            (l[i], r[i]) = (done(dry[0], wl, dry[2]), done(dry[1], wr, dry[3]));
        }
        if fresh {
            let (most, at) = bands.worst();
            c.viz.set(0, most);
            c.viz.set(1, at);
            c.viz.set(2, bands.loss_db);
            c.viz.set(3, bands.reference);
            c.viz.set(4, bands.key_peak_db);
            for b in 0..BANDS {
                c.viz.set_curve(0, b, bands.main_db[b]);
                c.viz.set_curve(1, b, bands.key_db[b]);
                c.viz.set_curve(2, b, bands.cut_db[b]);
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "berth",
        name: "Berth",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Sidechain ducker that moves only the frequencies in the way",
        guide: "Use Berth on the track that should make room, and route the track that needs the room to its sidechain: vocal over guitars, kick over bass, lead over pads. If key_peak stays at -120 nothing is routed. Start with Depth 4 to 6 dB, Release near the gaps in the sidechain, and read cut and cut_at to see that it moves where you expect. Lower Threshold to let more frequencies move, raise Precision to move fewer neighbours. Mid/Side to the left ducks only the middle, which suits a centred voice over wide guitars. Low limit and High limit fence off what must stay, for example High limit 200 Hz for kick against bass. Listen to Taken to check that nothing important goes. It delays the sound by 21 to 85 ms, which the DAW makes up.",
        params: PARAMS,
        presets: &[
            Preset { name: "Room for the voice", desc: "On guitars, keys or a whole backing, with the voice as sidechain", values: &[("depth", 6.0), ("precision", 0.45), ("attack", 15.0), ("release", 220.0), ("low", 180.0), ("high", 9000.0), ("mid_side", -0.5), ("threshold", -34.0)] },
            Preset { name: "Kick over bass", desc: "On the bass, with the kick as sidechain; only the low end moves", values: &[("depth", 12.0), ("precision", 0.35), ("attack", 2.0), ("release", 110.0), ("high", 220.0), ("threshold", -24.0), ("resolution", 0.0)] },
            Preset { name: "Lead over pads", desc: "Thin slots that follow the melody through a dense chord", values: &[("depth", 9.0), ("precision", 0.85), ("attack", 25.0), ("release", 300.0), ("low", 200.0), ("threshold", -36.0), ("resolution", 2.0)] },
            Preset { name: "Snare through guitars", desc: "Opens the middle for a snare and shuts again at once", values: &[("depth", 8.0), ("precision", 0.3), ("attack", 1.0), ("release", 90.0), ("low", 150.0), ("mid_side", -0.7), ("resolution", 0.0)] },
            Preset { name: "Reverb steps aside", desc: "On a reverb return, with its own dry source as sidechain", values: &[("depth", 14.0), ("precision", 0.4), ("attack", 10.0), ("release", 450.0), ("threshold", -36.0)] },
            Preset { name: "Whole-mix pump", desc: "Broad, deep and rhythmic, from a kick or a silent click", values: &[("depth", 22.0), ("precision", 0.0), ("attack", 3.0), ("release", 260.0), ("threshold", -48.0), ("resolution", 0.0)] },
            Preset { name: "Vocoder shadow", desc: "Carves the sidechain's exact shape out of the sound, as an effect", values: &[("depth", 24.0), ("precision", 1.0), ("attack", 1.0), ("release", 40.0), ("threshold", -40.0)] },
            Preset { name: "Sides make way", desc: "Only the sides step back, so the centre stays solid", values: &[("depth", 8.0), ("mid_side", 1.0), ("low", 300.0), ("release", 250.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "cut", unit: "dB", desc: "Largest reduction at any frequency right now." },
            MeterSpec { slot: 1, id: "cut_at", unit: "Hz", desc: "Frequency of that reduction, 0 if there is none." },
            MeterSpec { slot: 2, id: "loss", unit: "dB", desc: "How much quieter the whole sound is right now." },
            MeterSpec { slot: 4, id: "key_peak", unit: "dBFS", desc: "Loudest band of the sidechain; -120 means nothing arrives." },
        ],
        sidechain: true,
        new: || Box::new(Berth::new()),
    },
    hero: hero::hero,
    hero_params: &[],
};
