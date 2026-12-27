//! Cloudbank: grains of the last few seconds, live or frozen.

mod cloud;
mod picture;

use cloud::{BUFFER_S, Cloud, POOL, Shape};
use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::reverb::{Decay, Diffuser, Fdn8};
use ct_dsp::util::{fast_tanh, lin_to_db, mix_equal_power, time_coef};
use ct_ui::Plugin;

const NOTES: [&[f32]; 5] = [&[], &[-12.0, 12.0], &[-12.0, -5.0, 7.0, 12.0], &[-12.0, -8.0, -5.0, 4.0, 7.0, 12.0], &[-12.0, -9.0, -5.0, 3.0, 7.0, 12.0]];
/// Grains per quarter note for each setting of Sync.
const PER_BEAT: [f64; 6] = [0.0, 1.0, 2.0, 3.0, 4.0, 8.0];

params! {
    POSITION = P::skew("position", "Position", 0.0, 6000.0, 700.0, 120.0).unit(Unit::Ms).desc("How far back in time the grains are taken from. Near zero follows your playing, a second or more echoes it. Move it while frozen to scan the sound.");
    SIZE = P::skew("size", "Size", 10.0, 1500.0, 200.0, 180.0).unit(Unit::Ms).desc("Length of one grain. Under 40 ms buzzes and blurs pitch, 100 to 300 ms keeps notes clear, longer sounds like overlapping tape loops.");
    DENSITY = P::log("density", "Density", 1.0, 200.0, 24.0).desc("Grains per second. Few are heard one by one, many melt into a cloud. The level stays about the same.");
    PITCH = P::lin("pitch", "Pitch", -24.0, 24.0, 0.0).unit(Unit::Semi).desc("Transposes the grains without changing the speed of the music. 12 is an octave up, -12 an octave down.");
    TEXTURE = P::pct("texture", "Texture", 0.35).desc("From smooth to rough. At zero grains follow evenly and lock onto the note before; higher, they start at random moments and differ in length.");
    SPREAD = P::pct("spread", "Spread", 0.6).desc("Places every grain somewhere else between left and right. The middle stays full even at 100 %.");
    FREEZE = P::toggle("freeze", "Freeze", false).desc("Stops recording and plays on from the last ten seconds, for ever. Turn Position to choose the moment.");
    MIX = P::pct("mix", "Mix", 0.45).desc("Balance of dry and cloud. Use 100 % to replace the sound or on a return track.");
    SPRAY = P::skew("spray", "Spray", 0.0, 2000.0, 200.0, 70.0).unit(Unit::Ms).group("Grains").desc("Random extra distance into the past for every grain. A little removes the metallic ring, a lot shuffles the phrase.");
    SCATTER = P::pct("scatter", "Scatter", 0.0).group("Grains").desc("How many grains leave the set pitch, and for free notes how far. Notes decides where they go.");
    SCALE = P::choice("notes", "Notes", &["Free", "Octaves", "Fifths", "Major", "Minor"], 1).group("Grains").desc("Where scattered grains land: any pitch, or intervals that fit the root of what you play.");
    BACKWARDS = P::pct("backwards", "Backwards", 0.0).group("Grains").desc("Share of grains that play in reverse. Softens attacks and gives a drawn-in feel.");
    ENVELOPE = P::bipolar("envelope", "Envelope", 0.0).group("Grains").desc("Shape of each grain. Left is a pluck with a sharp start, right swells and stops, the middle is smoothest.");
    SYNC = P::choice("sync", "Sync", &["Off", "1/4", "1/8", "1/8T", "1/16", "1/32"], 0).group("Cloud").desc("Starts grains on the beat instead of by Density. With 1/16 and Envelope to the left you get a rhythm from any sound.");
    FEEDBACK = P::pct("feedback", "Feedback", 0.0).group("Cloud").desc("Records the cloud again on top of the input. With Pitch it climbs or sinks step by step. It saturates and never runs away.");
    HAZE = P::pct("haze", "Haze", 0.25).group("Cloud").desc("Blurs the cloud with a short, soft reverb that hides the edges of the grains.");
    LOWCUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 80.0).group("Cloud").desc("Takes lows out of the cloud only, so bass and kick stay tight.");
}

/// Seconds shown in the picture and per column of the recorded level.
pub const VIEW_S: f32 = 8.0;
pub const COLUMN_S: f32 = VIEW_S / viz::HIST as f32;

mod slot {
    pub const GRAINS: usize = 0;
    pub const LEVEL: usize = 1;
    pub const PHASE: usize = 2;
}

struct Cloudbank {
    sr: f32,
    cloud: Cloud,
    diff: [Diffuser; 2],
    room: Fdn8,
    low: [Svf; 2],
    /// Keeps lows out of the feedback, where overlapping grains always agree and would pile up.
    thin: [Svf; 2],
    last: [f32; 2],
    beat: f64,
    level: f32,
    peak: f32,
    column: f32,
    frame: f32,
}

impl Cloudbank {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            cloud: Cloud::new(),
            diff: [Diffuser::new(), Diffuser::new()],
            room: Fdn8::new(),
            low: [Svf::new(), Svf::new()],
            thin: [Svf::new(), Svf::new()],
            last: [0.0; 2],
            beat: 0.0,
            level: 0.0,
            peak: 0.0,
            column: 0.0,
            frame: 0.0,
        }
    }
    fn publish(&mut self, c: &Ctx) {
        self.frame += c.n as f32 / self.sr;
        c.viz.set(slot::PHASE, self.column / (COLUMN_S * self.sr));
        c.viz.set(slot::LEVEL, 0.5 * lin_to_db(self.level.max(1e-9)));
        if self.frame < 0.012 {
            return;
        }
        self.frame = 0.0;
        c.viz.set(slot::GRAINS, self.cloud.active() as f32);
        for k in 0..POOL {
            let s = self.cloud.sight(k);
            c.viz.set_curve(0, k, s.map_or(-1.0, |s| s.back));
            if let Some(s) = s {
                c.viz.set_curve(1, k, s.level);
                c.viz.set_curve(2, k, s.semis);
                c.viz.set_curve(3, k, s.pan);
            }
        }
    }
}

impl Processor for Cloudbank {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.cloud.prepare(sr);
        self.diff[0].prepare(sr, &[1.9, 3.1, 5.3, 8.7, 13.9]);
        self.diff[1].prepare(sr, &[2.3, 2.9, 6.1, 7.9, 15.1]);
        self.diff.iter_mut().for_each(|d| d.set_amount(0.62));
        self.room.prepare(sr, 71.0);
        self.room.set_size(1.0);
        self.room.set_decay(Decay { low_s: 1.1, mid_s: 1.3, high_s: 0.6, low_hz: 200.0, high_hz: 4500.0 });
        self.room.set_modulation(0.25);
        self.low.iter_mut().for_each(|f| f.prepare(sr));
        self.thin.iter_mut().for_each(|f| {
            f.prepare(sr);
            f.set(SvfMode::Highpass, 100.0, 0.707, 0.0);
        });
        self.reset();
    }
    fn reset(&mut self) {
        self.cloud.reset();
        self.diff.iter_mut().for_each(Diffuser::reset);
        self.room.reset();
        self.low.iter_mut().chain(&mut self.thin).for_each(Svf::reset);
        (self.last, self.beat, self.level, self.peak, self.column, self.frame) = ([0.0; 2], -1.0, 0.0, 0.0, 0.0, 0.0);
    }
    fn tail(&self) -> f32 {
        BUFFER_S
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let per_beat = PER_BEAT[c.choice(SYNC).min(5)];
        let size = c.get(SIZE) * 0.001;
        let mut s = Shape {
            position: c.get(POSITION) * 0.001,
            spray: c.get(SPRAY) * 0.001,
            size,
            // More would not fit into the pool.
            density: c.get(DENSITY).min(0.8 * POOL as f32 / size),
            pitch: c.get(PITCH),
            texture: c.get(TEXTURE),
            spread: c.get(SPREAD),
            scatter: c.get(SCATTER),
            notes: NOTES[c.choice(SCALE).min(4)],
            backwards: c.get(BACKWARDS),
            envelope: c.get(ENVELOPE),
        };
        let frozen = c.on(FREEZE);
        self.low.iter_mut().for_each(|f| f.set(SvfMode::Highpass, c.get(LOWCUT), 0.707, 0.0));
        let (mut mix, mut again, mut haze) = (c.ramp(MIX), c.ramp(FEEDBACK), c.ramp(HAZE));
        let slow = time_coef(80.0, self.sr) as f32;
        for i in 0..l.len() {
            let x = [l[i], r[i]];
            let g = 0.97 * again.tick();
            // Quiet feedback passes unchanged, loud feedback bends towards full scale.
            self.cloud.write([x[0] + fast_tanh(g * self.last[0]), x[1] + fast_tanh(g * self.last[1])], frozen);
            self.peak = self.peak.max(x[0].abs()).max(x[1].abs());
            self.column += 1.0;
            if self.column >= COLUMN_S * self.sr {
                self.column -= COLUMN_S * self.sr;
                if !frozen {
                    c.viz.push(0, ((lin_to_db(self.peak.max(1e-6)) + 48.0) / 48.0).clamp(0.0, 1.0));
                }
                self.peak = 0.0;
            }
            if per_beat > 0.0 {
                let at = (c.beat_at(i) * per_beat).floor();
                if at != self.beat {
                    self.beat = at;
                    s.texture *= 0.5; // timing stays on the grid, only lengths vary
                    self.cloud.trigger(&s, 0.0, (per_beat * c.transport.bpm / 60.0) as f32);
                    s.texture *= 2.0;
                }
            } else {
                self.cloud.clock(&s);
            }
            let y = self.cloud.read();
            self.last = [self.thin[0].tick(y[0]), self.thin[1].tick(y[1])];
            let d = [self.diff[0].tick(y[0]), self.diff[1].tick(y[1])];
            let room = self.room.tick(d[0], d[1]);
            let (keep, add) = mix_equal_power(0.8 * haze.tick());
            let w = [y[0] * keep + (0.35 * room.0 + 0.5 * d[0]) * add, y[1] * keep + (0.35 * room.1 + 0.5 * d[1]) * add];
            let w = [self.low[0].tick(w[0]), self.low[1].tick(w[1])];
            self.level += (0.5 * (w[0] * w[0] + w[1] * w[1]) - self.level) * slow;
            let (dry, wet) = mix_equal_power(mix.tick());
            l[i] = x[0] * dry + w[0] * wet;
            r[i] = x[1] * dry + w[1] * wet;
        }
        self.publish(c);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "cloudbank",
        name: "Cloudbank",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "Live granular clouds with freeze",
        guide: "Use Cloudbank to turn any sound into a moving texture. Set Size first: 100 to 300 ms keeps melody, under 40 ms makes a buzz or a blur. Then Density: 5 to 10 for single drops, 20 to 60 for a cloud. Position decides whether it follows you (under 200 ms) or answers later. Freeze holds the last seconds; move Position to scan them. For harmony set Scatter to 30 to 60 % and choose Notes, Octaves being safe with everything. Add Feedback with Pitch 12 or 7 for rising trails. Raise Low cut to 200 Hz when bass is playing. Start at Mix 40 %, or 100 % on a return.",
        params: PARAMS,
        presets: &[
            Preset { name: "Soft halo", desc: "Smooth cloud just behind keys, guitar or voice", values: &[("size", 260.0), ("density", 30.0), ("texture", 0.45), ("spray", 140.0), ("haze", 0.45), ("mix", 0.42), ("low_cut", 160.0)] },
            Preset { name: "Octave dust", desc: "Sparkling octaves scattered over chords", values: &[("size", 140.0), ("density", 22.0), ("scatter", 0.5), ("notes", 1.0), ("spray", 260.0), ("spread", 0.9), ("haze", 0.4), ("mix", 0.4), ("low_cut", 220.0)] },
            Preset { name: "Broken tape", desc: "Backwards scraps of the last two seconds", values: &[("position", 500.0), ("size", 420.0), ("density", 5.0), ("texture", 0.8), ("spray", 1400.0), ("backwards", 0.6), ("haze", 0.15), ("mix", 0.55)] },
            Preset { name: "Rising trail", desc: "Each repeat a fifth higher until it vanishes", values: &[("position", 380.0), ("size", 240.0), ("density", 20.0), ("pitch", 7.0), ("feedback", 0.72), ("haze", 0.35), ("mix", 0.4), ("low_cut", 200.0)] },
            Preset { name: "Sixteenth plucks", desc: "Turns held chords into a rhythmic pattern", values: &[("sync", 4.0), ("size", 160.0), ("envelope", -0.9), ("scatter", 0.45), ("notes", 1.0), ("spray", 0.0), ("texture", 0.0), ("position", 60.0), ("haze", 0.2), ("mix", 0.65)] },
            Preset { name: "Low fog", desc: "Dark bed an octave down for drones and film", values: &[("pitch", -12.0), ("size", 700.0), ("density", 14.0), ("texture", 0.5), ("spray", 500.0), ("haze", 0.6), ("mix", 0.5), ("low_cut", 35.0)] },
            Preset { name: "Insects", desc: "Tiny bright grains; drums become a swarm", values: &[("size", 22.0), ("density", 60.0), ("pitch", 12.0), ("texture", 0.9), ("spray", 700.0), ("spread", 1.0), ("scatter", 0.3), ("notes", 0.0), ("haze", 0.1), ("low_cut", 400.0), ("mix", 0.45)] },
            Preset { name: "Only the cloud", desc: "Fully wet pad for a return track; try Freeze", values: &[("mix", 1.0), ("size", 480.0), ("density", 26.0), ("texture", 0.6), ("spray", 600.0), ("spread", 1.0), ("scatter", 0.25), ("notes", 2.0), ("haze", 0.55), ("low_cut", 150.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: slot::GRAINS, id: "grains", unit: "", desc: "Number of grains sounding right now, up to 128." },
            MeterSpec { slot: slot::LEVEL, id: "cloud_level", unit: "dB", desc: "RMS level of the cloud before Mix." },
        ],
        sidechain: false,
        new: || Box::new(Cloudbank::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
