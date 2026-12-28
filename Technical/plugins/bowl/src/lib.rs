//! Bowl: singing bowls and bowed glass. Strike the rim, press to rub it, let go and it rings.

use ct_core::*;
use ct_dsp::guard::ChunkGuard;
use ct_dsp::reverb::{Decay, Diffuser, Fdn8};
use ct_dsp::util::{DcBlock, midi_to_hz, sin_turns};
use ct_ui::Plugin;

mod picture;
mod rim;
mod voices;
use rim::{BOWLS, Hand, MODES, Rim};
use voices::{State, Voices};

params! {
    BODY = P::choice("bowl", "Bowl", BOWLS, 0).desc("What the rim is made of. Bronze is rich, crystal nearly pure, glass clear and quick, tin bright and buzzing, the bell almost in tune with itself.");
    STRIKE = P::pct("strike", "Strike", 0.6).desc("How hard the mallet hits at the start of a note. At zero nothing is struck and only rubbing makes sound.");
    RUB = P::pct("rub", "Rub", 0.1).desc("How strongly the rim is rubbed while a key is held, before any pressure. At zero the note is only struck and rings out.");
    HARD = P::pct("mallet", "Mallet", 0.35).desc("From soft felt to bare wood. Struck, hard mallets are brighter. Rubbed, felt leaves one round tone, and wood makes the high tones sing along and the edge buzz.");
    RING = P::skew("ring", "Ring", 0.3, 40.0, 6.0, 9.0).unit(Unit::Sec).desc("How long the bowl rings by itself, to 60 dB down around middle C. Higher notes are shorter.");
    BEAT = P::skew("beat", "Beat", 0.0, 12.0, 1.5, 1.3).unit(Unit::Hz).desc("How often a second the ringing swells and sinks, because no bowl is perfectly round. Zero is steady.");
    OVERTONES = P::pct("overtones", "Overtones", 0.55).desc("Loudness of the higher tones against the lowest one, which carries the pitch.");
    SPACE = P::pct("space", "Space", 0.35).desc("Amount of the built-in reverb. Zero is dry and close.");

    BUILD = P::skew("build", "Build", 40.0, 5_000.0, 500.0, 350.0).unit(Unit::Ms).group("Rubbing").desc("How long the rim takes to sing after rubbing starts. Pressing harder makes it faster.");
    EDGE = P::pct("edge", "Edge", 0.4).group("Rubbing").desc("How much you hear the mallet stick and slip, as a reedy buzz on the note. Grows with pressure.");
    SCRAPE = P::pct("scrape", "Scrape", 0.15).group("Rubbing").desc("Rough noise of the mallet on the rim.");
    TURN = P::skew("turn", "Turn", 0.02, 4.0, 0.5, 0.35).unit(Unit::Hz).group("Rubbing").desc("How many times a second the mallet goes round when it rubs firmly; a light hand is slower. With Swirl up, this is the speed of the pulsing.");
    SWIRL = P::pct("swirl", "Swirl", 0.25).group("Rubbing").desc("How much the sound pulses as the mallet passes you. Zero is steady.");

    WATER = P::pct("water", "Water", 0.0).group("Note").desc("Water in the bowl: lowers the pitch by up to two semitones and lets it slosh.");
    DAMP = P::pct("damp", "Damp", 0.15).group("Note").desc("How firmly a hand stops the rim when you let go. Zero lets it ring out in full. The pedal keeps the hand away.");
    VEL = P::pct("velocity", "Velocity", 0.7).group("Note").desc("How much a softer stroke is quieter and duller.");

    WIDTH = P::pct("width", "Width", 0.7).group("Output").desc("How far the tones of a bowl spread left and right.");
    DECAY = P::skew("space_decay", "Space decay", 0.4, 20.0, 4.0, 4.5).unit(Unit::Sec).group("Output").desc("How long the reverb rings, to 60 dB down.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -9.0).group("Output").desc("Output level. Long rings pile up, so leave some room.");

    PRESS_TO = P::choice("press_to", "Press to", &["Rub", "Swell", "Mallet", "Water"], 0).group("Touch").desc("What pushing harder on a held pad does. Rub sets the rim singing under your finger. Swell makes notes start quiet and lets pressure bring them in. Mallet hardens the next stroke, and a rim that is being rubbed at once. Water tilts the bowl.");
    PRESS = P::bipolar("press", "Press depth", 0.8).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Mallet", "Water", "Beat", "Turn"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Mallet counts at the stroke or on a rubbed rim, Turn only on a rubbed rim.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.5).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
/// Values per voice in the first and the second curve of the picture.
const SWING: usize = 4 * MODES;
const FACTS: usize = 5;

#[derive(Clone, Copy, Default)]
struct Player {
    finger: Finger,
    vel: f32,
    rub: f32,
    contact: f32,
    loud: f32,
    slosh: f32,
    hz: f32,
    /// Struck so recently that the swing says nothing yet.
    young: f32,
}

struct Bowl {
    sr: f32,
    voices: Voices<VOICES>,
    player: [Player; VOICES],
    rim: [Rim; VOICES],
    touch: Touch,
    smear: [Diffuser; 2],
    room: Fdn8,
    /// A mallet pushes the rim to one side as well, which makes no sound.
    still: [DcBlock; 2],
    guard: ChunkGuard,
    last: usize,
    frames: u32,
}

impl Bowl {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            voices: Voices::new(),
            player: [Player::default(); VOICES],
            rim: std::array::from_fn(|i| Rim::new(40 + i as u64)),
            touch: Touch::default(),
            smear: [Diffuser::new(), Diffuser::new()],
            room: Fdn8::new(),
            still: [DcBlock::new(), DcBlock::new()],
            guard: ChunkGuard::new(),
            last: 0,
            frames: 0,
        }
    }
}

impl Processor for Bowl {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.smear[0].prepare(sr, &[5.3, 8.9, 14.1]);
        self.smear[1].prepare(sr, &[6.1, 9.7, 12.7]);
        self.room.prepare(sr, 85.0);
        self.room.set_modulation(0.25);
        self.reset();
    }
    fn reset(&mut self) {
        (self.voices, self.player) = (Voices::new(), [Player::default(); VOICES]);
        self.rim = std::array::from_fn(|i| Rim::new(40 + i as u64));
        self.touch.reset();
        self.smear.iter_mut().for_each(Diffuser::reset);
        self.room.reset();
        self.still.iter_mut().for_each(|d| d.prepare_with_cutoff(self.sr, 18.0));
        self.guard = ChunkGuard::new();
        (self.last, self.frames) = (0, 0);
    }
    fn tail(&self) -> f32 {
        40.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        for e in c.notes {
            self.touch.note(e);
            self.voices.note(e);
        }
        self.voices.advance(n, sr);
        let dt = n as f32 / sr;
        if c.changed(DECAY) {
            let s = c.get(DECAY);
            self.room.set_decay(Decay { low_s: s * 0.9, mid_s: s, high_s: s * 0.45, low_hz: 220.0, high_hz: 5_000.0 });
        }
        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let (press_depth, slide_depth, vel_depth) = (c.get(PRESS), c.get(SLIDE), c.get(VEL));
        let swell = c.choice(PRESS_TO) == 1;
        for i in 0..VOICES {
            let started = self.voices.slot[i].started();
            let s = self.voices.slot[i];
            if s.state == State::Free {
                continue;
            }
            let p = &mut self.player[i];
            let rim = &mut self.rim[i];
            if let Some(fresh) = started {
                self.last = i;
                p.finger.start(&self.touch, s.key);
                (p.vel, p.young) = (s.vel, 0.05);
                if fresh {
                    rim.still();
                    *p = Player { finger: p.finger, vel: s.vel, young: 0.05, slosh: 0.37 * i as f32, ..Default::default() };
                }
            }
            p.finger.follow(&self.touch, s.key, s.down(), n, sr);
            let press = p.finger.pressure * press_depth;
            let slide = p.finger.slide * slide_depth;
            let soft = vel_depth * (1.0 - p.vel);
            let hard = (c.get(HARD) + to(PRESS_TO, 2, press) + to(SLIDE_TO, 0, slide) + 0.2 * to(PRESS_TO, 0, press) - 0.45 * soft).clamp(0.0, 1.0);
            let rub = if s.down() { (c.get(RUB) + to(PRESS_TO, 0, press)).clamp(0.0, 1.0) } else { 0.0 };
            // The mallet comes on gently and leaves at once.
            let quick = 1.0 - (-dt / if s.down() { 0.02 } else { 0.006 }).exp();
            p.contact += (((rub / 0.08).min(1.0)) - p.contact) * quick;
            p.rub += (rub - p.rub) * quick;
            let loud = if swell { if press_depth >= 0.0 { 1.0 - 0.97 * press_depth + press } else { 1.0 + press } } else { 1.0 };
            p.loud = if started == Some(true) { loud.max(0.0) } else { p.loud + (loud.max(0.0) - p.loud) * quick };

            // Water weighs the rim down and moves from side to side.
            let water = (c.get(WATER) + to(PRESS_TO, 3, press) + to(SLIDE_TO, 1, slide)).clamp(0.0, 1.0);
            p.slosh += dt * (1.3 + 1.1 * water);
            p.slosh -= p.slosh.floor();
            let sink = -water * (1.55 + 0.45 * sin_turns(p.slosh));
            p.hz = midi_to_hz(s.key as f32 + p.finger.bend + sink).min(0.4 * sr);
            let by_pitch = (261.6 / p.hz).powf(0.45).clamp(0.3, 2.5);
            let ring = c.get(RING) * by_pitch;
            let hand = if s.down() { 0.0 } else { c.get(DAMP) };
            // A light hand goes round more slowly. A pattern it hardly holds could not follow it.
            let turn = c.get(TURN) * (2.5 * to(SLIDE_TO, 3, slide)).exp2() * p.contact * (1.8 * p.rub).min(1.0);
            let hand = Hand {
                hz: p.hz,
                body: c.choice(BODY).min(BOWLS.len() - 1),
                beat: c.get(BEAT) * (3.0 * to(SLIDE_TO, 2, slide)).exp2(),
                ring: ring * (0.12 / ring).min(1.0).powf(hand),
                hard,
                overtones: (c.get(OVERTONES) * 1.6 * (1.0 - 0.6 * soft)).min(1.6),
                speed: 0.05 + 0.72 * p.rub * (0.35 + 0.65 * p.rub),
                // A mallet that goes round faster has to pull the pattern along faster.
                gather: 22.0 * p.rub * p.rub + 80.0 * p.rub * turn,
                contact: p.contact,
                lean: p.contact * p.rub * p.rub,
                build: c.get(BUILD) * 0.001 * (1.6 - 1.3 * p.rub).max(0.3),
                turn,
                scrape: c.get(SCRAPE),
                edge: c.get(EDGE) * (0.1 + 2.0 * p.rub * p.rub),
                swirl: c.get(SWIRL) * p.contact,
                width: c.get(WIDTH),
                gain: 0.5 * p.loud,
                fade: [s.from, s.to],
            };
            if started.is_some() {
                let force = c.get(STRIKE) * (1.0 - 0.85 * soft).powi(2);
                if force > 1e-4 {
                    rim.strike(&hand, 1.9 * force, sr);
                }
            }
            rim.render(&hand, sr, l, r);
            p.young -= dt;
            if s.state == State::Released && p.young < 0.0 && p.contact < 1e-3 && rim.swing() * p.loud < 6e-5 {
                self.voices.slot[i].state = State::Free;
            }
        }
        let (mut space, mut level) = (c.ramp(SPACE), c.ramp_db(LEVEL));
        for (d, x) in self.still.iter_mut().zip([&mut *l, &mut *r]) {
            x.iter_mut().for_each(|x| *x = d.tick(*x));
        }
        let [s0, s1] = &mut self.smear;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let (s, g) = (space.tick(), level.tick());
            let (wl, wr) = self.room.tick(s0.tick(*l) * s, s1.tick(*r) * s);
            let dry = 1.0 - 0.3 * s;
            *l = g * (*l * dry + 0.55 * wl);
            *r = g * (*r * dry + 0.55 * wr);
        }
        self.guard.run(l, r, sr);
        self.publish(c);
    }
}

impl Bowl {
    fn publish(&mut self, c: &Ctx) {
        self.frames += 1;
        if self.frames % 8 != 1 {
            return;
        }
        let (p, s, rim) = (&self.player[self.last], self.voices.slot[self.last], &self.rim[self.last]);
        let sounding = s.state != State::Free;
        c.viz.set(0, p.hz);
        c.viz.set(1, if sounding { rim.swing() } else { 0.0 });
        c.viz.set(2, if sounding { p.rub * p.contact } else { 0.0 });
        c.viz.set(3, self.last as f32);
        for (i, (rim, p)) in self.rim.iter().zip(&self.player).enumerate() {
            let on = if self.voices.slot[i].state == State::Free { 0.0 } else { p.loud };
            for (k, v) in rim.re.iter().chain(&rim.im).enumerate() {
                c.viz.set_curve(0, i * SWING + k, v * on);
            }
            for (k, v) in [on, p.hz, rim.angle, p.contact, p.rub].into_iter().enumerate() {
                c.viz.set_curve(1, i * FACTS + k, v);
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "bowl",
        name: "Bowl",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Singing bowls you strike, rub and let ring",
        guide: "Use Bowl for calm melodies, held tones that breathe, and long bells. Strike a pad and the rim rings; press and hold and the mallet rubs it until it sings; let go and it rings on. Without pressure on your keyboard, raise Rub: held keys then sing by themselves. Set Strike to zero for pure bowed glass. Beat is the slow swelling every bowl has; 0.5 to 2 Hz is calm, above 5 Hz it shimmers. Build sets how fast the rim answers. Mallet goes from felt to wood. Long rings pile up in fast lines: shorten Ring or raise Damp. Overtones of bowls are not in tune with the note, so lower Overtones under dense chords.",
        params: PARAMS,
        presets: &[
            Preset { name: "Temple bowl", desc: "Deep bronze struck with felt; press to make it sing", values: &[("ring", 16.0), ("beat", 0.8), ("mallet", 0.25), ("overtones", 0.6), ("space", 0.45), ("rub", 0.1), ("damp", 0.0)] },
            Preset { name: "Rubbed by pressure", desc: "Nothing is struck: the glass hums faintly until you press, then it sings", values: &[("bowl", 2.0), ("strike", 0.0), ("rub", 0.28), ("press", 0.75), ("build", 160.0), ("ring", 4.0), ("overtones", 0.4), ("edge", 0.35), ("beat", 0.6), ("space", 0.5)] },
            Preset { name: "Glass choir", desc: "Bowed glasses for slow chords; held keys sing by themselves", values: &[("bowl", 2.0), ("strike", 0.0), ("rub", 0.55), ("press", 0.45), ("build", 260.0), ("ring", 2.5), ("beat", 0.9), ("edge", 0.25), ("overtones", 0.35), ("damp", 0.2), ("space", 0.55), ("space_decay", 7.0)] },
            Preset { name: "Crystal pool", desc: "Nearly pure tones that beat slowly, wide and very long", values: &[("bowl", 1.0), ("ring", 26.0), ("beat", 0.45), ("strike", 0.5), ("mallet", 0.15), ("overtones", 0.3), ("rub", 0.25), ("swirl", 0.6), ("space", 0.5), ("damp", 0.0)] },
            Preset { name: "Water bowl", desc: "Pitch sinks and sloshes as you press; strange and playful", values: &[("press_to", 3.0), ("press", 1.0), ("water", 0.15), ("strike", 0.75), ("rub", 0.0), ("mallet", 0.5), ("ring", 7.0), ("beat", 2.5), ("space", 0.35)] },
            Preset { name: "Tin toy", desc: "Short, bright and dry for quick lines and patterns", values: &[("bowl", 3.0), ("strike", 0.75), ("rub", 0.0), ("mallet", 0.8), ("ring", 1.1), ("beat", 5.0), ("overtones", 0.7), ("damp", 0.5), ("space", 0.12), ("press", 0.6)] },
            Preset { name: "Evening bell", desc: "Tuned bell overtones, wooden stroke, long tail", values: &[("bowl", 4.0), ("strike", 0.7), ("rub", 0.0), ("mallet", 0.65), ("ring", 11.0), ("level", -11.0), ("beat", 1.1), ("overtones", 0.6), ("space", 0.4), ("damp", 0.05)] },
            Preset { name: "Rusty rim", desc: "Rough, buzzing drone from a hard-rubbed plate", values: &[("bowl", 5.0), ("strike", 0.15), ("rub", 0.6), ("mallet", 0.85), ("edge", 1.0), ("scrape", 0.6), ("build", 120.0), ("turn", 1.4), ("swirl", 0.7), ("beat", 3.0), ("ring", 3.0), ("press", 0.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the bowl played last, including bend and water." },
            MeterSpec { slot: 1, id: "swing", unit: "", desc: "How far the rim of that bowl swings. About 1 after a full stroke." },
            MeterSpec { slot: 2, id: "rubbing", unit: "", desc: "How strongly the mallet rubs that bowl right now, 0 to 1." },
        ],
        sidechain: false,
        new: || Box::new(Bowl::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
