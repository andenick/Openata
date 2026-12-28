//! Thud: a kick drum and 808 bass designer. One sine whose pitch falls, a click, and a clipper.

use ct_core::*;
use ct_dsp::shape::{Adaa1, Tanh};
use ct_dsp::util::Rng;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2, vec2};

params! {
    TUNE = P::skew("tune", "Tune", 25.0, 120.0, 50.0, 49.0).unit(Unit::Hz).desc("Where the pitch comes to rest: the note of the kick. 41 to 55 Hz suits most club systems. Played keys move it when Key follow is up.");
    PUNCH = P::lin("punch", "Punch", 0.0, 60.0, 34.0).unit(Unit::Semi).desc("How far above the resting note the pitch starts. More gives a harder knock, zero gives a pure tone.");
    SWEEP = P::skew("sweep", "Sweep", 4.0, 400.0, 45.0, 38.0).unit(Unit::Ms).desc("How long the pitch takes to fall. Short is a tight tap, long is a zap.");
    DECAY = P::skew("decay", "Decay", 40.0, 4000.0, 450.0, 380.0).unit(Unit::Ms).desc("How long the body rings after the hold, to 60 dB down. Go past 1 second for an 808 bass.");
    CLICK = P::lin("click", "Click", 0.0, 1.0, 0.3).unit(Unit::Percent).desc("Level of the beater tick that helps the kick cut through on small speakers.");
    DRIVE = P::db("drive", "Drive", 0.0, 30.0, 5.0).desc("Pushes the sound into a soft clipper. Adds harmonics so bass is heard on phones. Level stays about the same.");
    TONE = P::hz("tone", "Tone", 200.0, 18000.0, 9000.0).desc("Rounds off the top. Lower it for a dull, deep kick.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -8.0).desc("Output level. A hit at full velocity peaks close to this.");
    CURVE = P::lin("curve", "Curve", 0.0, 1.0, 0.5).unit(Unit::Percent).group("Body").desc("Shape of the pitch fall. Low drops evenly, high falls fast and then settles.");
    HOLD = P::skew("hold", "Hold", 0.0, 400.0, 60.0, 20.0).unit(Unit::Ms).group("Body").desc("Keeps the body at full level before it decays. Adds weight.");
    KEY = P::lin("key_follow", "Key follow", 0.0, 1.0, 0.0).unit(Unit::Percent).group("Body").desc("At 0 % every key sounds the same, which is right for a kick on any drum pad. At 100 % the keyboard plays in tune, with C1 (key 36) at the Tune frequency.");
    GLIDE = P::skew("glide", "Glide", 0.0, 500.0, 80.0, 0.0).unit(Unit::Ms).group("Body").desc("Slides from the last note when notes overlap, for 808 bass lines.");
    GATE = P::toggle("gate", "Stop on release", false).group("Body").desc("When on, letting go of the key ends the sound within 30 ms. Leave off for drum pads.");
    CLICK_HZ = P::hz("click_tone", "Click tone", 500.0, 12000.0, 3200.0).group("Attack").desc("Pitch of the tick. Around 1 kHz is wood, 5 kHz and up is a sharp snap.");
    CLICK_MS = P::skew("click_length", "Click length", 0.5, 40.0, 6.0, 4.0).unit(Unit::Ms).group("Attack").desc("Length of the tick. Longer turns it into a slap.");
    NOISE = P::lin("click_noise", "Click noise", 0.0, 1.0, 0.4).unit(Unit::Percent).group("Attack").desc("Blends the tick from a pitched blip to filtered noise.");
    VEL = P::lin("velocity", "Velocity", 0.0, 1.0, 0.5).unit(Unit::Percent).group("Attack").desc("How much playing softer lowers level, punch and click.");
    PRESS_TO = P::choice("press_to", "Press to", &["Roll", "Pitch", "Drive", "Damp"], 0).group("Touch").desc("What pushing harder on a held pad does. Roll repeats the hit in time with the song, louder the harder you press.");
    PRESS = P::lin("press", "Press depth", -1.0, 1.0, 0.5).unit(Unit::Percent).group("Touch").desc("How strongly pressure acts. Negative values turn Pitch and Drive around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Decay", "Click", "Pitch"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::lin("slide", "Slide depth", -1.0, 1.0, 0.4).unit(Unit::Percent).group("Touch").desc("How strongly the finger's position acts.");
    ROLL = P::choice("roll", "Roll speed", &["1/8", "1/8 triplet", "1/16", "1/16 triplet", "1/32"], 2).group("Touch").desc("How fast a pressed pad repeats when Press to is Roll.");
}

/// Pitch above rest at `t` in 0..=1 of the sweep, 1 falling to 0. Exponential, normalised so that
/// it really arrives.
fn fall(t: f32, curve: f32) -> f32 {
    if t >= 1.0 {
        return 0.0;
    }
    let k = 0.05 + 9.0 * curve;
    ((-k * t).exp() - (-k).exp()) / (1.0 - (-k).exp())
}
/// Level at `ms`: hold, then -60 dB at `hold + decay`. For the picture; the sound counts it down
/// sample by sample, so that a finger can shorten what is left but never bring back what is gone.
fn body(ms: f32, hold: f32, decay: f32) -> f32 {
    if ms < hold { 1.0 } else { (-6.907_755 * (ms - hold) / decay).exp() }
}

struct Thud {
    sr: f32,
    /// Milliseconds since the hit; negative means silent.
    ms: f32,
    /// Level of the body, 1 at the hit.
    level: f32,
    phase: f64,
    vel: f32,
    key: f32,
    key_now: f32,
    touch: Touch,
    finger: Finger,
    /// Last roll step that was struck.
    rolled: i64,
    held: Vec<u8>,
    release: f32,
    releasing: bool,
    /// Tail of the hit that was cut off, faded over 3 ms so a retrigger does not click.
    last: f32,
    ghost: f32,
    click_phase: f32,
    click_bp: [f32; 2],
    lp: [f32; 2],
    dc: [f32; 2],
    clip: Adaa1<Tanh>,
    rng: Rng,
}

impl Thud {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            ms: -1.0,
            level: 0.0,
            phase: 0.0,
            vel: 0.0,
            key: 36.0,
            key_now: 36.0,
            touch: Touch::default(),
            finger: Finger::default(),
            rolled: i64::MIN,
            held: Vec::new(),
            release: 1.0,
            releasing: false,
            last: 0.0,
            ghost: 0.0,
            click_phase: 0.0,
            click_bp: [0.0; 2],
            lp: [0.0; 2],
            dc: [0.0; 2],
            clip: Adaa1::new(Tanh),
            rng: Rng::new(0x7468_7564),
        }
    }
    fn strike(&mut self, key: u8, vel: f32, glide: bool) {
        self.key = key as f32;
        self.releasing = false;
        if glide && self.ms >= 0.0 && !self.held.is_empty() {
            return; // Legato: keep ringing, only the pitch moves.
        }
        self.key_now = self.key;
        self.ghost += self.last;
        (self.ms, self.level, self.phase, self.vel, self.release, self.click_phase) = (0.0, 1.0, 0.0, vel, 1.0, 0.0);
        self.click_bp = [0.0; 2];
    }
    /// Repeat the hit while the pad is pressed, on the song's grid, starting with the next step.
    fn roll(&mut self, c: &Ctx, press: f32) {
        if c.get(PRESS_TO) as usize != 0 || self.held.is_empty() || press.abs() < 0.04 {
            self.rolled = i64::MIN;
            return;
        }
        let len = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125][c.get(ROLL) as usize % 5];
        let step = (c.transport.beat / len).floor() as i64;
        if self.rolled != i64::MIN && step != self.rolled {
            let key = self.key as u8;
            self.strike(key, (0.25 + 1.5 * press.abs()).min(1.0), false);
        }
        self.rolled = step;
    }
}

impl Processor for Thud {
    fn prepare(&mut self, sr: f32) {
        self.held.reserve(128);
        self.reset();
        self.sr = sr;
    }
    fn reset(&mut self) {
        let (sr, mut held) = (self.sr, std::mem::take(&mut self.held));
        held.clear();
        *self = Self { sr, held, ..Self::new() };
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.strike(key, vel, c.get(GLIDE) > 0.5);
                    self.finger.start(&self.touch, key);
                    self.rolled = i64::MIN;
                    if self.held.len() < 128 {
                        self.held.push(key);
                    }
                }
                Note::Off { key, .. } => {
                    self.held.retain(|k| *k != key);
                    match self.held.last() {
                        Some(&k) if c.get(GLIDE) > 0.5 => self.key = k as f32,
                        None => self.releasing = c.on(GATE),
                        _ => {}
                    }
                }
                Note::AllOff => {
                    self.held.clear();
                    self.releasing = c.on(GATE);
                }
                _ => {}
            }
        }
        let key = self.key as u8;
        self.finger.follow(&self.touch, key, !self.held.is_empty(), c.n, self.sr);
        let (press, slide) = (self.finger.pressure * c.get(PRESS), self.finger.slide * c.get(SLIDE));
        let to = |i: usize, k: usize, v: f32| if c.get(i) as usize == k { v } else { 0.0 };
        self.roll(c, press);
        let dt = 1000.0 / self.sr;
        let soft = 1.0 - c.get(VEL) * (1.0 - self.vel);
        let (punch, sweep, curve) = (c.get(PUNCH) * (0.5 + 0.5 * soft), c.get(SWEEP), c.get(CURVE));
        let damp = 1.0 - 0.95 * to(PRESS_TO, 3, press.abs());
        let (hold, decay) = (c.get(HOLD) * damp, (c.get(DECAY) * 4f32.powf(to(SLIDE_TO, 0, slide)) * damp).max(20.0));
        let glide = 1.0 - (-dt / (c.get(GLIDE) * 0.35).max(0.01)).exp();
        let (click, noise) = ((c.get(CLICK) + to(SLIDE_TO, 1, slide)).clamp(0.0, 1.0) * soft * soft, c.get(NOISE));
        let bend = self.finger.bend + 12.0 * (to(PRESS_TO, 1, press) + to(SLIDE_TO, 2, slide));
        let push = 10f32.powf(to(PRESS_TO, 2, press) * 18.0 / 20.0);
        let click_len = c.get(CLICK_MS);
        // Chamberlin band-pass is stable here because the frequency is capped at a sixth of the rate.
        let g = 2.0 * (std::f32::consts::PI * (c.get(CLICK_HZ) / self.sr).min(0.16)).sin();
        let lp = 1.0 - (-std::f32::consts::TAU * c.get(TONE).min(0.45 * self.sr) / self.sr).exp();
        let dc = 1.0 - (-std::f32::consts::TAU * 6.0 / self.sr).exp();
        let fade = (-dt / 1.0).exp();
        let fall_off = (-6.907_755 * dt / decay).exp();
        let (mut drive, mut level) = (c.ramp_db(DRIVE), c.ramp_db(LEVEL));
        for (l, r) in l.iter_mut().zip(r) {
            let mut x = 0.0;
            if self.ms >= 0.0 {
                self.key_now += (self.key - self.key_now) * glide;
                let semis = punch * fall(self.ms / sweep, curve) + (self.key_now - 36.0) * c.get(KEY) + bend;
                let hz = (c.get(TUNE) * 2f32.powf(semis / 12.0)).min(0.4 * self.sr);
                self.phase = (self.phase + (hz / self.sr) as f64).fract();
                // 0.3 ms rise: long enough not to tick, short enough not to soften.
                if self.ms >= hold {
                    self.level *= fall_off;
                }
                let env = self.level * (self.ms / 0.3).min(1.0) * self.release;
                x = (std::f64::consts::TAU * self.phase).sin() as f32 * env * soft;
                if self.ms < click_len * 7.0 {
                    let e = (-self.ms / (click_len * 0.4)).exp() * click;
                    self.click_phase = (self.click_phase + c.get(CLICK_HZ) / self.sr).fract();
                    let [low, band] = &mut self.click_bp;
                    let high = self.rng.bipolar() * 1.6 - *low - *band;
                    *band += g * high;
                    *low += g * *band;
                    let tone = (std::f32::consts::TAU * self.click_phase).sin();
                    x += e * (tone + (*band - tone) * noise) * 0.8;
                }
                if self.releasing {
                    self.release *= (-dt / 6.0).exp();
                }
                self.ms += dt;
                if self.level < 1e-5 || self.release < 1e-4 {
                    self.ms = -1.0;
                }
            }
            self.last = x + self.ghost;
            self.ghost *= fade;
            let d = (drive.tick() * push).max(1.0);
            // Dividing by the clipper's answer to full scale keeps the peak where it was.
            let mut y = self.clip.tick(self.last * d) / d.tanh();
            for z in &mut self.lp {
                *z += (y - *z) * lp;
                y = *z;
            }
            self.dc[0] += (y - self.dc[0]) * dc;
            y = (y - self.dc[0]) * level.tick();
            (*l, *r) = (y, y);
        }
        c.viz.set(0, self.ms);
        let semis = punch * fall(self.ms.max(0.0) / sweep, curve) + (self.key_now - 36.0) * c.get(KEY);
        c.viz.set(1, if self.ms < 0.0 { 0.0 } else { c.get(TUNE) * 2f32.powf(semis / 12.0) });
    }
}
/// Note name such as "G1 +12 ct" (middle C is C3, as in Live).
fn note_name(hz: f32) -> String {
    let m = 69.0 + 12.0 * (hz / 440.0).log2();
    let k = m.round();
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let cents = match ((m - k) * 100.0).round() as i32 {
        0 => String::new(),
        c => format!(" {c:+} ct"),
    };
    format!("{}{}{cents}", names[(k as i32).rem_euclid(12) as usize], (k as i32).div_euclid(12) - 2)
}

fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + vec2(0.0, 4.0), h.rect.max - vec2(0.0, 18.0));
    let (tune, punch, sweep, curve) = (h.p(TUNE), h.p(PUNCH), h.p(SWEEP), h.p(CURVE));
    let (hold, decay, drive) = (h.p(HOLD), h.p(DECAY), 10f32.powf(h.p(DRIVE) / 20.0));
    // Time runs on a square-root axis: the first 50 ms decide what a kick is.
    let total = (hold + decay * 0.8).max(sweep * 1.3).max(120.0);
    let x = |ms: f32| r.left() + (ms / total).max(0.0).sqrt().min(1.0) * r.width();
    let ms_at = |px: f32| ((px - r.left()) / r.width()).clamp(0.0, 1.0).powi(2) * total;
    let mid = r.center().y;
    let amp = r.height() * 0.46;
    // The hit itself, drawn with the same formulas the sound uses.
    let (mut phase, mut t, mut wave) = (0.0f32, 0.0f32, vec![pos2(r.left(), mid)]);
    let mut dt = 0.02;
    while t < total {
        let hz = tune * 2f32.powf(punch * fall((t + 0.5 * dt) / sweep, curve) / 12.0);
        phase = (phase + hz * dt / 1000.0).fract();
        t += dt;
        let v = ((std::f32::consts::TAU * phase).sin() * body(t, hold, decay) * drive).tanh() / drive.tanh();
        let p = pos2(x(t), mid - v * amp);
        if wave.last().is_none_or(|q: &Pos2| p.x - q.x > 0.5) {
            wave.push(p);
        }
        // A pixel further, or a 48th of a cycle where that is shorter.
        dt = (2.0 * (t * total).sqrt() / r.width()).min(1000.0 / (48.0 * hz)).max(0.02);
    }
    h.line_a(wave, 1.5, 0.45);
    // Pitch, over five octaves above rest.
    let y_semi = |s: f32| r.bottom() - 8.0 - s / 60.0 * (r.height() - 16.0);
    let pts: Vec<Pos2> = (0..=160).map(|k| ms_at(r.left() + r.width() * k as f32 / 160.0)).map(|ms| pos2(x(ms), y_semi(punch * fall(ms / sweep, curve)))).collect();
    h.line(pts, 3.0);
    let playing = h.slot(0);
    if playing >= 0.0 && playing < total {
        h.segment(pos2(x(playing), r.top()), pos2(x(playing), r.bottom()), 1.5, 0.7);
    }
    for ms in [5.0, 20.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2000.0] {
        if ms < total * 0.97 {
            h.segment(pos2(x(ms), r.bottom()), pos2(x(ms), r.bottom() + 4.0), 1.0, 0.6);
            h.note(pos2(x(ms), h.rect.bottom() + 2.0), Align2::CENTER_BOTTOM, if ms < 1000.0 { format!("{ms}") } else { format!("{} s", ms / 1000.0) });
        }
    }
    h.note(pos2(r.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, "ms");
    let right = r.right();
    h.number(pos2(right, r.top()), Align2::RIGHT_TOP, 30.0, format!("{tune:.1} Hz"));
    h.note(pos2(right, r.top() + 36.0), Align2::RIGHT_TOP, note_name(tune));
    let start = pos2(r.left() + 9.0, y_semi(punch));
    h.handle(start, 8.0, None, Some((PUNCH, &|y| (r.bottom() - 8.0 - y) / (r.height() - 16.0) * 60.0)));
    h.handle(pos2(x(sweep), y_semi(0.0)), 8.0, Some((SWEEP, &ms_at)), None);
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "thud",
        name: "Thud",
        kind: Kind::Instrument,
        family: Family::Drum,
        tagline: "Kick and 808 designer",
        guide: "Use Thud for kick drums and tuned 808 bass. Set Tune to the root of the track first (49 Hz is G0 in Live), then Decay so the kick ends before the next bass note. Punch and Sweep make the knock; Click makes it audible on small speakers; Drive adds harmonics to deep notes. For 808 lines use Decay above 1000 ms, Glide around 80 ms and Key follow at 100 %. Monophonic. Hold a pad and press harder for a roll in time with the song; Press to can turn that into pitch, drive or damping.",
        params: PARAMS,
        presets: &[
            Preset { name: "Club kick", desc: "Firm four-to-the-floor kick with a clear tick", values: &[("tune", 48.0), ("punch", 38.0), ("sweep", 42.0), ("decay", 320.0), ("click", 0.35), ("drive", 7.0)] },
            Preset { name: "Deep and round", desc: "Soft, low kick for house and dub; almost no attack", values: &[("tune", 43.0), ("punch", 18.0), ("sweep", 60.0), ("decay", 600.0), ("click", 0.05), ("drive", 2.0), ("tone", 1800.0)] },
            Preset { name: "808 bass", desc: "Long tuned bass with slides; play it from the keyboard", values: &[("tune", 32.7), ("punch", 24.0), ("sweep", 26.0), ("decay", 2400.0), ("hold", 80.0), ("click", 0.12), ("drive", 12.0), ("tone", 3500.0), ("glide", 90.0), ("gate", 1.0), ("key_follow", 1.0), ("press_to", 2.0)] },
            Preset { name: "Drill slide", desc: "Hard-driven 808 with slow glides between notes", values: &[("tune", 32.7), ("punch", 30.0), ("sweep", 18.0), ("decay", 1500.0), ("hold", 120.0), ("drive", 21.0), ("tone", 6000.0), ("glide", 220.0), ("gate", 1.0), ("key_follow", 1.0), ("press_to", 1.0), ("press", 1.0)] },
            Preset { name: "Techno tunnel", desc: "Distorted, dense kick that fills the bar", values: &[("tune", 46.0), ("punch", 44.0), ("sweep", 85.0), ("decay", 700.0), ("hold", 60.0), ("drive", 26.0), ("tone", 2600.0), ("click", 0.5)] },
            Preset { name: "Tight and dry", desc: "Short kick that leaves room for the bass", values: &[("tune", 55.0), ("punch", 30.0), ("sweep", 20.0), ("decay", 130.0), ("hold", 12.0), ("click", 0.45), ("drive", 3.0)] },
            Preset { name: "Wood beater", desc: "Closer to an acoustic kick, with a slappy front", values: &[("tune", 58.0), ("punch", 14.0), ("sweep", 24.0), ("decay", 260.0), ("click", 0.7), ("click_tone", 1700.0), ("click_length", 11.0), ("click_noise", 0.85), ("drive", 4.0)] },
            Preset { name: "Zap tom", desc: "Long falling pitch, for toms and laser hits", values: &[("tune", 85.0), ("punch", 40.0), ("sweep", 210.0), ("curve", 0.35), ("decay", 420.0), ("click", 0.15), ("drive", 4.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "position", unit: "ms", desc: "Time since the hit, or -1 when silent." },
            MeterSpec { slot: 1, id: "pitch", unit: "Hz", desc: "Pitch right now, 0 when silent." },
        ],
        sidechain: false,
        new: || Box::new(Thud::new()),
    },
    hero,
    hero_params: &[],
};
