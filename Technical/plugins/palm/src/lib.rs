//! Palm: two hand drums whose strokes follow the hand.

mod picture;
pub mod skin;

use ct_core::*;
use ct_dsp::filter::TiltEq;
use ct_dsp::reverb::{Decay, Diffuser, EarlyReflections, Fdn8, Room};
use ct_dsp::shape::{Adaa1, OversamplePhase, Oversampler, Tanh};
use ct_dsp::util::{DcBlock, PanLaw, Rng};
use ct_ui::Plugin;
use skin::*;

params! {
    TUNE = P::lin("tune", "Tune", -12.0, 12.0, 0.0).unit(Unit::Semi).desc("Tunes both drums together, like turning all the pegs.");
    RING = P::skew("ring", "Ring", 0.25, 4.0, 1.0, 1.0).unit(Unit::Percent).desc("How long the skins ring after a hit. Low is tight and dry, high sings.");
    TUNED = P::pct("skin", "Overtones", 0.45).desc("From the rough overtones of a plain skin, as on a frame drum, to whole-number ones that sing a clear note, as on a tabla.");
    HAND = P::pct("hand", "Hand", 0.5).desc("From soft flesh to hard fingertips. Harder hands start more overtones. Playing harder does the same.");
    BODY = P::pct("body", "Body", 0.5).desc("The air inside the drum, an octave below the skin. Loudest in bass strokes at the centre.");
    SLAP = P::pct("slap", "Slap", 0.5).desc("The crack of fingers on the skin. Strongest in slaps, a light touch in all other strokes.");
    ROOM = P::pct("room", "Room", 0.18).desc("The room around the drums, from close to far.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -4.0).desc("Output level. A firm hit peaks about 9 dB below this, a slap a little higher.");
    STROKE = P::choice("stroke", "Stroke", &["By touch", "Bass", "Open", "Slap", "Mute"], 0).group("Hands").desc("By touch: soft hits mute, firm ones ring open, hard ones slap, and sliding up the pad moves to the bass at the centre. The others fix one stroke.");
    PLACE = P::pct("place", "Place", 0.7).group("Hands").desc("Where open strokes land, from the centre to the rim. Each place wakes other overtones.");
    MUTE_BELOW = P::pct("mute_below", "Mute below", 0.24).group("Hands").desc("Hits softer than this are muted touches, for the quiet notes between the beats.");
    SLAP_FROM = P::pct("slap_from", "Slap from", 0.84).group("Hands").desc("Hits harder than this are slaps. 100 % leaves only the very hardest.");
    LAYOUT = P::choice("layout", "Layout", &["Notes", "Pads"], 0).group("Drums").desc("Notes: every key plays its own pitch. Pads: two drums on sixteen pads from C1, low on the left, high on the right; rows from below: by touch, bass, mute, slap.");
    SPLIT = P::int("split", "Split", 36, 84, 55).group("Drums").desc("With Layout at Notes, keys below this play the large drum and the others the small one. 60 is middle C.");
    LOW = P::lin("low_tune", "Low drum", -12.0, 12.0, 0.0).unit(Unit::Semi).group("Drums").desc("Tunes the large drum of the Pads layout. 0 is the C below middle C.");
    HIGH = P::lin("high_tune", "High drum", -12.0, 12.0, 0.0).unit(Unit::Semi).group("Drums").desc("Tunes the small drum of the Pads layout. 0 is the G below middle C.");
    GIVE = P::pct("give", "Give", 0.3).group("Drums").desc("How far a hard hit stretches the skin: it starts sharp and falls to its note.");
    BUZZ = P::pct("buzz", "Buzz", 0.0).group("Sound").desc("Jingles and rings on the skin that rattle while it moves.");
    DRIVE = P::db("drive", "Drive", 0.0, 24.0, 4.0).group("Sound").desc("Presses the drums into a soft clipper: closer and fatter at the same level.");
    TONE = P::bipolar("tone", "Tone", 0.0).group("Sound").desc("Left is darker, right is brighter.");
    HUMAN = P::pct("human", "Human", 0.35).group("Sound").desc("Small differences in place, contact, pitch and force from hit to hit.");
    VELOCITY = P::pct("velocity", "Velocity", 0.8).group("Sound").desc("How much softer hits lower the level. The stroke always follows how hard you play.");
    WIDTH = P::pct("width", "Width", 0.45).group("Sound").desc("Places low drums on the left and high ones on the right.");
    PRESS_TO = P::choice("press_to", "Press to", &["Palm", "Bend", "Damp", "Roll", "Rub"], 0).group("Touch").desc("What pushing on a held pad does. Palm leans on the skin: pitch rises and overtones die. Roll repeats the hit in time. Rub makes the skin moan for as long as you press.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative values turn Palm and Bend down in pitch instead of up.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Stroke", "Bend", "Damp"], 0).group("Touch").desc("What the finger's position does, on controllers that send it (MPE). Stroke: high on the pad is the centre of the drum, low is the rim.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    ROLL = P::choice("roll", "Roll speed", &["1/8", "1/8 triplet", "1/16", "1/16 triplet", "1/32"], 2).group("Touch").desc("How fast a pressed pad repeats when Press to is Roll.");
}

const HEADS: usize = 10;
/// Seen modes: 0 to 11 of the low drum, 12 to 23 of the high one.
const SEEN: usize = 12;
const HZ: usize = 28;
const KIND: usize = 29;
const PEAK: usize = 30;
const EARLY: f32 = 0.8;
const LATE: f32 = 0.45;
const GAIN: f32 = 0.34;

struct Drums {
    sr: f32,
    shapes: Shapes,
    table: Table,
    heads: [Head; HEADS],
    /// The head last struck on the low and on the high drum.
    last: [usize; 2],
    touch: Touch,
    rng: Rng,
    early: EarlyReflections,
    smear: Diffuser,
    late: Fdn8,
    quiet: u32,
    /// Samples since the clipper and its filters had anything to do.
    idle: u32,
    /// Hands always push down, so quick rolls and mallets would leave the skin, and the speaker,
    /// standing off centre. Air carries movement, not position.
    rest: [DcBlock; 2],
    tilt: [TiltEq; 2],
    os: [Oversampler; 2],
    clip: [Adaa1<Tanh>; 2],
}

impl Drums {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            shapes: Shapes::new(),
            table: Table::new(0.45),
            heads: std::array::from_fn(|i| Head::new(i as u64)),
            last: [0; 2],
            touch: Touch::default(),
            rng: Rng::new(0x7061_6C6D),
            early: EarlyReflections::new(),
            smear: Diffuser::new(),
            late: Fdn8::new(),
            quiet: u32::MAX,
            idle: 0,
            rest: std::array::from_fn(|_| DcBlock::new()),
            tilt: [TiltEq::new(), TiltEq::new()],
            os: [Oversampler::new(), Oversampler::new()],
            clip: [Adaa1::new(Tanh), Adaa1::new(Tanh)],
        }
    }
    fn air(c: &Ctx) -> Air {
        Air { ring: c.get(RING), body: c.get(BODY), slap: c.get(SLAP), buzz: c.get(BUZZ), give: c.get(GIVE) }
    }
    fn strike(&mut self, c: &Ctx, key: u8, vel: f32) -> usize {
        let pads = c.choice(LAYOUT) == 1;
        let (id, low, home, row) = if pads {
            let high = key % 4 >= 2;
            (128 + high as u8, !high, if high { 55.0 + c.get(HIGH) } else { 48.0 + c.get(LOW) }, (key / 4 + 3) % 4)
        } else {
            (key, (key as i32) < c.int(SPLIT), key as f32, 0)
        };
        let find = |f: &dyn Fn(&Head) -> bool| self.heads.iter().position(f);
        let i = find(&|h| h.id == id && (h.on || h.held)).or_else(|| find(&|h| !h.on && !h.held)).unwrap_or_else(|| {
            (0..HEADS).min_by(|a, b| self.heads[*a].energy().total_cmp(&self.heads[*b].energy())).unwrap_or(0)
        });
        let slide = self.touch.slide(key) * c.get(SLIDE);
        let centre = if c.choice(SLIDE_TO) == 0 { 2.2 * slide } else { 0.0 };
        let fixed = match (c.choice(STROKE), row) {
            (0, 0) => None,
            (0, r) => Some([BASS, MUTE, CRACK][r as usize - 1]),
            (s, _) => Some(s - 1),
        };
        let w = match fixed {
            Some(k) => std::array::from_fn(|i| if i == k { 1.0 } else { 0.0 }),
            None => choose(vel, centre, c.get(MUTE_BELOW), c.get(SLAP_FROM)),
        };
        let kind = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(OPEN);
        // Negative slide depth moves the open stroke out to the rim instead.
        let s = Stroke::blend(w, c.get(PLACE) - centre.min(0.0) * 0.3);
        let human = c.get(HUMAN);
        let luck = [(); 4].map(|_| self.rng.bipolar() * human);
        let v = c.get(VELOCITY);
        let loud = 1.0 - v + v * (0.1 + 0.9 * vel.powf(1.4));
        let h = &mut self.heads[i];
        if h.id != id && h.on {
            // Taken from another note: its pitch would jump, so it must be nearly still. The
            // quietest head was chosen.
            h.rolled = i64::MIN;
        }
        (h.id, h.key, h.low, h.note) = (id, key, low, home + c.get(TUNE));
        h.strike(&self.shapes, s, kind, vel, loud * GAIN, c.get(HAND), &Self::air(c), luck);
        self.last[!low as usize] = i;
        i
    }
}

impl Processor for Drums {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.heads.iter_mut().for_each(|h| h.prepare(sr));
        self.early.prepare(sr);
        self.early.set_room(&Room { size_m: [4.6, 6.1, 2.7], source: [0.42, 0.33, 0.28], listener: [0.55, 0.6, 0.45], reflection: 0.7, damping_hz: 5500.0 });
        self.smear.prepare(sr, &[2.9, 4.3, 7.1]);
        self.smear.set_amount(0.6);
        self.late.prepare(sr, 45.0);
        self.late.set_size(0.75);
        self.late.set_decay(Decay { low_s: 0.5, mid_s: 0.6, high_s: 0.25, low_hz: 220.0, high_hz: 3500.0 });
        for k in 0..2 {
            self.rest[k].prepare_with_cutoff(sr, 14.0);
            self.tilt[k].prepare(sr);
            self.os[k].prepare(sr, 2, OversamplePhase::LowLatency);
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.heads.iter_mut().for_each(Head::reset);
        self.touch.reset();
        self.rng = Rng::new(0x7061_6C6D);
        self.last = [0; 2];
        self.early.reset();
        self.smear.reset();
        self.late.reset();
        self.quiet = u32::MAX;
        for k in 0..2 {
            self.rest[k].reset();
            self.tilt[k].reset();
            self.os[k].reset();
            self.clip[k].reset();
        }
    }
    fn latency(&self) -> usize {
        self.os[0].latency()
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        // First where the fingers are, then the hits: the place may arrive just after its note.
        c.notes.iter().for_each(|n| self.touch.note(n));
        for n in c.notes {
            match *n {
                Note::On { key, vel, .. } => {
                    let i = self.strike(c, key, vel);
                    let h = &mut self.heads[i];
                    h.held = true;
                    h.finger.start(&self.touch, key);
                    h.slide_at = h.finger.slide;
                    h.rolled = i64::MIN;
                }
                Note::Off { key, .. } => self.heads.iter_mut().filter(|h| h.key == key).for_each(|h| h.held = false),
                Note::AllOff => self.heads.iter_mut().for_each(|h| h.held = false),
                _ => {}
            }
        }
        let n = c.n;
        let (pto, sto) = (c.choice(PRESS_TO), c.choice(SLIDE_TO));
        let (press, slide) = (c.get(PRESS), c.get(SLIDE));
        let grid = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125][c.choice(ROLL) % 5];
        let step = (c.transport.beat / grid + 1e-6).floor() as i64;
        for i in 0..HEADS {
            let h = &mut self.heads[i];
            h.finger.follow(&self.touch, h.key, h.held, n, self.sr);
            let push = h.finger.pressure * press.abs();
            if pto != 3 || !h.held || push < 0.03 {
                h.rolled = i64::MIN;
                continue;
            }
            let due = h.rolled != i64::MIN && h.rolled != step;
            h.rolled = step;
            if due {
                let key = h.key;
                let i = self.strike(c, key, (0.1 + 1.5 * push).min(1.0));
                self.heads[i].rolled = step;
            }
        }
        let air = Self::air(c);
        self.table.follow(c.get(TUNED));
        let width = c.get(WIDTH);
        let (mut dry, mut send, mut mono) = ([[0.0f32; CHUNK]; 2], [0.0f32; CHUNK], [0.0f32; CHUNK]);
        let mut any = false;
        for h in &mut self.heads {
            let push = h.finger.pressure * press;
            let moved = if sto == 0 { (h.finger.slide - h.slide_at).abs() * slide.abs() } else { 0.0 };
            let mut palm = Palm { damp: 14.0 * moved, ..Palm::default() };
            match pto {
                0 => {
                    palm.semis += 7.0 * push;
                    palm.damp += 5.0 * push.abs();
                }
                1 => palm.semis += 12.0 * push,
                2 => palm.damp += 60.0 * push * push,
                4 if h.held && push.abs() > 0.02 => {
                    palm.rub = push.abs().powf(1.9) * 0.03;
                    // Leaning in tightens the skin a little, which gives the moan its shape.
                    palm.semis += 3.0 * push;
                    h.on = true;
                }
                _ => {}
            }
            match sto {
                1 => palm.semis += 12.0 * h.finger.slide * slide,
                2 => palm.damp += 60.0 * (h.finger.slide * slide).powi(2),
                _ => {}
            }
            if !h.on {
                continue;
            }
            any = true;
            h.render(&air, &self.table, palm, &mut mono[..n]);
            let side = if h.id >= 128 { if h.low { -0.7 } else { 0.7 } } else { ((h.note - 57.0) / 18.0).clamp(-1.0, 1.0) };
            let (gl, gr) = PanLaw::EqualPower.gains(side * width);
            for i in 0..n {
                dry[0][i] += mono[i] * gl;
                dry[1][i] += mono[i] * gr;
                send[i] += mono[i];
            }
        }
        let room = c.get(ROOM);
        self.quiet = if any && room > 0.001 { 0 } else { self.quiet.saturating_add(n as u32) };
        if (self.quiet as f32) < 1.5 * self.sr {
            for i in 0..n {
                let x = send[i] * room;
                let (el, er) = self.early.tick(x);
                let d = self.smear.tick(x);
                let (ll, lr) = self.late.tick(d, -d);
                dry[0][i] += EARLY * el + LATE * ll;
                dry[1][i] += EARLY * er + LATE * lr;
            }
        }
        if c.changed(TONE) {
            let tone = c.get(TONE);
            self.tilt.iter_mut().for_each(|t| t.set(900.0, 14.0 * tone));
        }
        let heard = |x: &[f32]| x[..n].iter().any(|v| v.abs() > 1e-7);
        self.idle = if heard(&dry[0]) || heard(&dry[1]) { 0 } else { self.idle.saturating_add(n as u32) };
        let mut top = 0.0f32;
        // An eighth of a second of silence empties the filters; then the whole bus rests.
        let awake = (self.idle as f32) < 0.125 * self.sr;
        let mut drive = c.ramp_db(DRIVE);
        let mut level = c.ramp_db(LEVEL);
        for i in (0..n).filter(|_| awake) {
            let (d, g) = (drive.tick() * 0.5, level.tick());
            // Keeps the level of an ordinary hit where it was.
            let back = 0.3 / ct_dsp::util::fast_tanh(0.3 * d);
            for (k, out) in [&mut *l, &mut *r].into_iter().enumerate() {
                let x = self.tilt[k].tick(dry[k][i]);
                let clip = &mut self.clip[k];
                out[i] = self.rest[k].tick(self.os[k].tick(x, |v| clip.tick(v * d))) * back * g;
                top = top.max(x.abs());
            }
        }
        for (d, i) in self.last.into_iter().enumerate() {
            let h = &self.heads[i];
            for k in 0..SEEN {
                c.viz.set(d * SEEN + k, if h.on && h.low == (d == 0) { h.im[k] / GAIN } else { 0.0 });
            }
            if h.on && h.age <= n as u32 {
                c.viz.set(KIND, h.kind as f32);
            }
            if h.on && h.age <= self.heads[self.last[1 - d]].age {
                c.viz.set(HZ, h.hz);
            }
        }
        c.viz.set(PEAK, 20.0 * top.max(1e-4).log10());
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "palm",
        name: "Palm",
        kind: Kind::Instrument,
        family: Family::Drum,
        tagline: "Hand drums that follow how you touch them",
        guide: "Hand drums built from the modes of a round skin, in the spirit of conga, djembe, frame drum and tabla. With Layout at Notes every key plays its own pitch, so melodies and tuned ostinatos work; at Pads two drums lie on sixteen pads from C1, rows from below: by touch, bass, mute, slap. How hard you play picks the stroke: below Mute below a muted touch, then open, and a slap from Slap from. Write parts with velocities 15 to 25 % for ghost notes, 50 to 75 % for open tones and over 90 % for slaps. Overtones near 0 is rough and drum-like, near 100 % rings a clear note. Pressure leans on the ringing skin and bends it up, best on low notes with Ring above 150 %.",
        params: PARAMS,
        presets: &[
            Preset { name: "Two hands talking", desc: "Round, dry skins for grooves; soft hits mute, hard hits crack", values: &[("skin", 0.3), ("ring", 0.8), ("hand", 0.55), ("body", 0.6), ("slap", 0.65), ("room", 0.22), ("human", 0.45)] },
            Preset { name: "Singing skins", desc: "Clear tuned notes over a deep bass that bends when you lean on it", values: &[("skin", 1.0), ("ring", 1.9), ("hand", 0.62), ("body", 0.35), ("slap", 0.35), ("press", 0.7), ("give", 0.45), ("room", 0.2), ("split", 58.0), ("level", -3.0)] },
            Preset { name: "Courtyard circle", desc: "Two drums on sixteen pads: deep bass, open tones and sharp slaps", values: &[("layout", 1.0), ("skin", 0.12), ("ring", 0.7), ("body", 1.0), ("slap", 0.9), ("hand", 0.7), ("high_tune", 4.0), ("low_tune", -2.0), ("room", 0.35), ("drive", 8.0)] },
            Preset { name: "Frame and jingles", desc: "Large thin skin with rattling rings, dark and ceremonial", values: &[("skin", 0.0), ("ring", 1.7), ("buzz", 0.32), ("tune", -5.0), ("body", 0.3), ("slap", 0.4), ("hand", 0.4), ("room", 0.4), ("give", 0.5)] },
            Preset { name: "Fingertips", desc: "Close, soft and quick; made for rolling sixteenths under a song", values: &[("hand", 0.35), ("ring", 0.5), ("skin", 0.6), ("slap", 0.25), ("mute_below", 0.4), ("slap_from", 1.0), ("room", 0.06), ("velocity", 0.6), ("level", -2.0)] },
            Preset { name: "Rubbed skin", desc: "Press a held pad and the drum moans; slide and lean to shape it", values: &[("press_to", 4.0), ("press", 0.9), ("ring", 2.6), ("skin", 0.7), ("body", 0.6), ("room", 0.45), ("slide_to", 1.0), ("slide", 0.5), ("slap", 0.3), ("velocity", 1.0)] },
            Preset { name: "Endless roll", desc: "Hold and press: rolls in time that swell from touches to slaps", values: &[("press_to", 3.0), ("press", 0.6), ("roll", 3.0), ("skin", 0.4), ("ring", 0.9), ("human", 0.6), ("room", 0.3), ("slap", 0.6)] },
            Preset { name: "Iron pots", desc: "Hard-driven, long rough tones for industrial and ambient beats", values: &[("skin", 0.0), ("ring", 3.6), ("hand", 1.0), ("drive", 18.0), ("body", 0.0), ("slap", 0.8), ("tone", 0.15), ("place", 0.92), ("room", 0.5), ("give", 0.1), ("level", -1.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: HZ, id: "pitch", unit: "Hz", desc: "Pitch of the drum struck last, with bends." },
            MeterSpec { slot: KIND, id: "stroke", unit: "", desc: "Last stroke: 0 bass, 1 open, 2 slap, 3 mute." },
            MeterSpec { slot: PEAK, id: "peak", unit: "dB", desc: "Loudness right now, before Drive and Level." },
        ],
        sidechain: false,
        new: || Box::new(Drums::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
