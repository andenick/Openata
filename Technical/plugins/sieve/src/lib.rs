//! Sieve: a gate for every frequency on its own. What is loud enough passes, the rest falls through.

pub mod gate;
mod hero;

use ct_core::*;
use ct_dsp::{delay::DelayLine, spectral::StereoStft};
use ct_ui::Plugin;
use gate::{Gate, ROWS, Settings};

params! {
    THRESH = P::db("threshold", "Threshold", -90.0, 0.0, -34.0).desc("Frequencies below this are held back. Counted from the loudest one, or in dBFS if Threshold is set to Fixed.");
    CONTRAST = P::pct("contrast", "Contrast", 0.6).desc("Low turns quiet frequencies down a little, high cuts them off at the line.");
    ATTACK = P::ms("attack", "Attack", 1.0, 1000.0, 10.0).desc("How fast a frequency opens. Long values swallow hits and let only held tones bloom.");
    RELEASE = P::ms("release", "Release", 5.0, 4000.0, 180.0).desc("How fast it closes. Short is brittle and sparkling, long is smooth.");
    LOW = P::hz("low", "Low", 20.0, 20_000.0, 20.0).desc("Sound below this passes untouched.");
    HIGH = P::hz("high", "High", 20.0, 20_000.0, 20_000.0).desc("Sound above this passes untouched.");
    SCRAMBLE = P::pct("scramble", "Scramble", 0.0).desc("Share of the spectrum that trades places. The bass stays put below 100 Hz and the effect fades in up to 200 Hz.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Sieved against untouched sound. The two stay in time.");
    KEEP = P::choice("keep", "Keep", &["Loud", "Quiet"], 0).group("Gate").desc("Quiet plays exactly what Loud throws away: breath, room and tails without the notes.");
    FOLLOW = P::choice("threshold_mode", "Counts from", &["Loudest", "Fixed"], 0).group("Gate").desc("Loudest follows the music, so quiet passages keep their shape. Fixed is for noise that stays the same.");
    TILT = P::lin("tilt", "Tilt", 0.0, 9.0, 4.5).group("Gate").desc("Lowers the threshold by this many dB per octave upwards. Music needs 3 to 6, white noise 0.");
    SMOOTH = P::pct("smooth", "Smooth", 0.25).group("Gate").desc("Judges a frequency with its neighbours and its recent past. 0 is glassy and glittering, 60 % and up is for cleaning.");
    RANGE = P::db("range", "Range", 3.0, 80.0, 60.0).group("Gate").desc("The most that is taken away. 10 to 18 dB cleans without a trace, 60 is silence.");
    REACH = P::lin("scramble_reach", "Reach", 0.25, 4.0, 1.0).group("Scramble").desc("How far pieces of the spectrum may travel, in octaves.");
    EVERY = P::sync("scramble_every", "Shuffle every", sync::D_1_8).group("Scramble").desc("When the pieces trade places anew. The order is tied to the song and repeats with it.");
    RES = P::choice("resolution", "Resolution", &["Short", "Normal", "Long", "Extra long"], 1).group("Output").desc("Short keeps hits tight, Extra long separates close notes and smears time. 21, 43, 85 or 171 ms of delay, which the DAW makes up.");
    LINK = P::toggle("link", "Link stereo", true).group("Output").desc("On, both sides open together and the image stands still. Off, it widens and shimmers.");
    OUTPUT = P::db("output", "Output", -18.0, 18.0, 0.0).group("Output").desc("Level of the sieved sound, before Mix. Raise it to make up for what was taken.");
}

const OVERLAP: usize = 8;

/// FFT length for a resolution: the same time span at every sample rate.
pub fn fft_size(resolution: usize, sr: f32) -> usize {
    let scale = if sr > 150_000.0 { 4 } else if sr > 75_000.0 { 2 } else { 1 };
    (1024 << resolution.min(3)) * scale
}

struct Sieve {
    sr: f32,
    /// One engine per resolution, so that switching never allocates.
    stft: Vec<StereoStft>,
    gate: Vec<Gate>,
    dry: [DelayLine; 2],
    now: usize,
    fresh: bool,
    /// Fades out and in around a change of resolution.
    fade: f32,
    since_column: f32,
}

impl Sieve {
    fn new() -> Self {
        let mut s = Self {
            sr: 48_000.0,
            stft: vec![],
            gate: vec![],
            dry: [DelayLine::new(), DelayLine::new()],
            now: 1,
            fresh: true,
            fade: 1.0,
            since_column: 0.0,
        };
        s.prepare(48_000.0);
        s
    }
}

impl Processor for Sieve {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.stft.clear();
        self.gate.clear();
        for k in 0..4 {
            let mut s = StereoStft::new();
            s.prepare(sr, fft_size(k, sr), OVERLAP);
            self.gate.push(Gate::new(sr, s.size(), s.hop(), s.amplitude_scale()));
            self.stft.push(s);
        }
        self.dry = std::array::from_fn(|_| DelayLine::with_capacity(fft_size(3, sr) + 8));
        self.reset();
    }
    fn reset(&mut self) {
        self.stft.iter_mut().for_each(StereoStft::reset);
        self.gate.iter_mut().for_each(Gate::reset);
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.fade = 1.0;
        self.fresh = true;
        self.since_column = 0.0;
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
        0.4
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let want = c.choice(RES);
        if self.fresh {
            self.now = want;
            self.fresh = false;
        }
        if self.now != want && self.fade <= 0.0 {
            self.now = want;
            self.stft[want].reset();
            self.gate[want].reset();
        }
        let set = Settings {
            thresh: c.get(THRESH),
            contrast: c.get(CONTRAST),
            attack: c.get(ATTACK),
            release: c.get(RELEASE),
            low: c.get(LOW),
            high: c.get(HIGH),
            scramble: c.get(SCRAMBLE),
            quiet: c.choice(KEEP) == 1,
            follow: c.choice(FOLLOW) == 0,
            tilt: c.get(TILT),
            smooth: c.get(SMOOTH),
            range: c.get(RANGE),
            reach: c.get(REACH),
            link: c.on(LINK),
            round: (c.transport.beat / sync::in_meter(c.choice(EVERY), c.transport.beats_per_bar)).floor() as i64,
        };
        let (stft, gate) = (&mut self.stft[self.now], &mut self.gate[self.now]);
        let latency = stft.latency();
        let (open, fade_step) = (self.now == want, 1.0 / (0.01 * self.sr));
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let mut hops = 0;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let (wl, wr) = stft.tick(*l, *r, |a, b| {
                hops += 1;
                gate.run(a, b, &set);
            });
            self.dry[0].push(*l);
            self.dry[1].push(*r);
            let (dl, dr) = (self.dry[0].read(latency), self.dry[1].read(latency));
            self.fade = (self.fade + if open { fade_step } else { -fade_step }).clamp(0.0, 1.0);
            let (m, g) = (mix.tick(), out.tick());
            (*l, *r) = (self.fade * (dl + m * (wl * g - dl)), self.fade * (dr + m * (wr * g - dr)));
        }
        self.since_column += c.n as f32 / self.sr;
        if hops > 0 {
            c.viz.set(0, gate.open_share);
            c.viz.set(1, gate.reference);
            c.viz.set(2, gate.taken_db);
            for k in 0..ROWS {
                c.viz.set_curve(0, k, gate.rows[k].0);
                c.viz.set_curve(1, k, gate.rows[k].1);
            }
            if self.since_column >= 0.0155 {
                self.since_column = 0.0;
                // One column of the spectrogram: 64 cells of 6 bits, four to a number, dealt over
                // the four history lanes, which then hold 128 columns.
                for (n, four) in gate.rows.chunks_exact(4).enumerate() {
                    let word = four.iter().fold(0u32, |w, (a, b)| (w << 6) | (step(*a) << 3) | step(*b));
                    c.viz.push(n / 4, word as f32);
                }
            }
        }
    }
}

/// A level under the loudest, -84 to 0 dB, as one of eight steps.
fn step(db: f32) -> u32 {
    ((db + 84.0) / 84.0 * 7.0 + 0.5).clamp(0.0, 7.0) as u32
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "sieve",
        name: "Sieve",
        kind: Kind::Effect,
        family: Family::Tone,
        tagline: "A gate for each frequency on its own: clean, thin or shatter",
        guide: "Use Sieve to reduce a sound to its strongest partials, to clean steady noise, or to make glassy, watery textures. Move Threshold until the picture shows only what you want dark; the open meter tells the share of frequencies that pass (5 to 40 % is texture, above 70 % is subtle). For cleaning set Counts from to Fixed, Smooth to 70 %, Range to 12 to 18 dB, Contrast about 40 %, and put Threshold just above the noise. For texture use Smooth 0 to 30 %, Range 60 dB and long Release. Attack of 100 ms and more removes drum hits and keeps held tones. Keep Quiet plays the opposite part. Scramble swaps pieces of the spectrum in time with the song. Low and High limit where it works. It delays the sound by 21 to 171 ms, which the DAW makes up.",
        params: PARAMS,
        presets: &[
            Preset { name: "Only the bones", desc: "The strongest partials and nothing else; turns chords into bells", values: &[("threshold", -20.0), ("contrast", 0.85), ("release", 450.0), ("smooth", 0.1), ("output", 3.0)] },
            Preset { name: "Clean steady hiss", desc: "Tape, preamp or room noise under a recording. Set Threshold just above the noise", values: &[("threshold", -58.0), ("contrast", 0.4), ("attack", 5.0), ("release", 180.0), ("threshold_mode", 1.0), ("tilt", 1.5), ("smooth", 0.8), ("range", 14.0)] },
            Preset { name: "Underwater data", desc: "Glittering, watery bits, like a very poor recording format", values: &[("threshold", -16.0), ("contrast", 1.0), ("attack", 1.0), ("release", 30.0), ("smooth", 0.0), ("resolution", 0.0), ("output", 3.0)] },
            Preset { name: "Bloom", desc: "Hits vanish, held notes rise slowly out of nothing", values: &[("threshold", -30.0), ("contrast", 0.7), ("attack", 800.0), ("release", 2200.0), ("smooth", 0.3), ("resolution", 2.0), ("output", 4.0)] },
            Preset { name: "Ghost of the room", desc: "Everything but the notes: breath, hiss, tails and scrape", values: &[("threshold", -30.0), ("contrast", 0.75), ("keep", 1.0), ("release", 60.0), ("smooth", 0.2), ("output", 8.0)] },
            Preset { name: "Scattered in time", desc: "Pieces of the spectrum trade places on every eighth", values: &[("threshold", -32.0), ("contrast", 0.7), ("scramble", 0.55), ("scramble_reach", 1.5), ("low", 200.0)] },
            Preset { name: "Tidy top", desc: "Quiet fizz above 4 kHz goes away between notes, the rest is untouched", values: &[("threshold", -36.0), ("contrast", 0.35), ("low", 4000.0), ("release", 120.0), ("smooth", 0.6), ("range", 18.0)] },
            Preset { name: "Wide shimmer", desc: "Each side opens on its own; half mixed in under a pad", values: &[("threshold", -24.0), ("contrast", 0.9), ("attack", 60.0), ("release", 1800.0), ("smooth", 0.0), ("link", 0.0), ("resolution", 3.0), ("scramble", 0.25), ("scramble_reach", 0.5), ("scramble_every", 17.0), ("mix", 0.6), ("output", 4.0)] },
            Preset { name: "Kaleidoscope", desc: "Everything is in the wrong place, new on every sixteenth", values: &[("threshold", -40.0), ("scramble", 1.0), ("scramble_reach", 3.0), ("scramble_every", 5.0), ("resolution", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "open", unit: "", desc: "Share of frequencies between Low and High that pass, 0 to 1." },
            MeterSpec { slot: 1, id: "loudest", unit: "dBFS", desc: "Level the threshold counts from; 0 when it is Fixed." },
            MeterSpec { slot: 2, id: "taken", unit: "dB", desc: "How much quieter the sound is after the gate. Raise Output by about this much." },
        ],
        sidechain: false,
        new: || Box::new(Sieve::new()),
    },
    hero: hero::hero,
    hero_params: &[],
};
