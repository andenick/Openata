//! Four parallel layers. Preset conversion starts with the matching engine
//! isolated at unity so the same patch can be used as the seed for a stack.
use super::*;
use ct_core::{
    CHUNK, Ctx, Note, Timed,
    engine::{MAX_NOTES_PER_BLOCK, Stage},
};
pub fn param(id: &'static str, name: &'static str) -> P {
    match id {
        "dynamics" => P::pct(id, name, 0.38),
        "tone" | "weight" => P::bipolar(id, name, 0.),
        "width" => P::lin(id, name, 0., 2., 1.),
        "space_type" => P::choice(id, name, &["Small", "Wide", "Long"], 1),
        "level" => P::db(id, name, -48., 12., -4.),
        s if s.ends_with("_octave") => P::int(
            id,
            name,
            -2,
            2,
            if s == "ground_octave" {
                -1
            } else if s == "air_octave" {
                1
            } else {
                0
            },
        ),
        s if s.ends_with("_level") => P::pct(
            id,
            name,
            match s {
                "body_level" => 0.6,
                "ground_level" => 0.35,
                "air_level" => 0.18,
                _ => 0.12,
            },
        ),
        s if s.ends_with("_place") || s.ends_with("_tone") => P::bipolar(id, name, 0.),
        s if s.ends_with("_notes") => P::choice(id, name, &["All", "Low", "High", "Hard"], 0),
        _ => play::param(id, name),
    }
}
pub fn solo(knobs: &mut [f32], m: usize) {
    for k in 0..4 {
        knobs[24 + k * 8] = if k == m { 1. } else { 0. };
        knobs[25 + k * 8] = 0.5;
    }
    knobs[15] = 0.8;
}
struct Layers {
    plan: &'static Plan,
    stages: Vec<Stage>,
    play: play::Play,
    notes: Vec<Note>,
    out: Vec<Timed>,
    keys: Vec<[Option<u8>; 2048]>,
    phase: f32,
}
pub fn new(plan: &'static Plan) -> Box<dyn Processor> {
    Box::new(Layers {
        plan,
        stages: (0..4).map(|k| Stage::new(plan.sources[k % 2].def)).collect(),
        play: play::Play::new(plan),
        notes: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
        out: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
        keys: vec![[None; 2048]; 4],
        phase: 0.,
    })
}
impl Processor for Layers {
    fn prepare(&mut self, sr: f32) {
        for stage in &mut self.stages {
            stage.processor.prepare(sr);
        }
        self.reset();
    }
    fn reset(&mut self) {
        for stage in &mut self.stages {
            stage.reset();
        }
        self.play.reset();
        self.keys.fill([None; 2048]);
        self.phase = 0.;
    }
    fn tail(&self) -> f32 {
        20.
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        l.fill(0.);
        r.fill(0.);
        self.play.events(c, false);
        self.phase = (self.phase + c.n as f32 / c.sr * (0.5 + c.get(3) * 4.)).fract();
        let wave = (self.phase * std::f32::consts::TAU).sin();
        for k in 0..4 {
            let i = 24 + k * 8;
            let src = &self.plan.sources[k % 2];
            self.notes.clear();
            for &n in self.play.notes() {
                let pos = |key: u8, ch: u8| (ch as usize & 15) * 128 + (key as usize & 127);
                let n = match n {
                    Note::On { key, ch, vel } => {
                        let mode = if k == 0 {
                            c.choice(i + 7)
                        } else if k == 3 {
                            c.choice(i + 6)
                        } else {
                            0
                        };
                        if vel < c.get(i + 2) || matches!(mode,1 if key>59) || matches!(mode,2 if key<=59) || matches!(mode,3 if vel<0.7) {
                            continue;
                        }
                        let pitch = (i32::from(key) + 12 * c.int(i + 1)).clamp(0, 127) as u8;
                        self.keys[k][pos(key, ch)] = Some(pitch);
                        let d = c.get(0) - 0.38;
                        Note::On {
                            key: pitch,
                            ch,
                            vel: (vel + d * (vel - 0.5) + c.get(11) * 0.15).clamp(0.01, 1.),
                        }
                    }
                    Note::Off { key, ch, vel } => {
                        let Some(key) = self.keys[k][pos(key, ch)].take() else {
                            continue;
                        };
                        Note::Off { key, ch, vel }
                    }
                    Note::Pressure { key: Some(key), ch, v } => {
                        let Some(key) = self.keys[k][pos(key, ch)] else {
                            continue;
                        };
                        Note::Pressure { key: Some(key), ch, v }
                    }
                    Note::Timbre { key: Some(key), ch, v } => {
                        let Some(key) = self.keys[k][pos(key, ch)] else {
                            continue;
                        };
                        Note::Timbre { key: Some(key), ch, v }
                    }
                    Note::Bend { key: Some(key), ch, semis } => {
                        let Some(key) = self.keys[k][pos(key, ch)] else {
                            continue;
                        };
                        Note::Bend { key: Some(key), ch, semis }
                    }
                    Note::AllOff | Note::SoundOff => {
                        self.keys[k].fill(None);
                        n
                    }
                    _ => n,
                };
                self.notes.push(n);
            }
            let (mut a, mut b) = ([0.; CHUNK], [0.; CHUNK]);
            let gain = c.get(i) * (1. + c.get(8) * if k < 2 { -1. } else { 1. }) * (1. + c.get(6) * if k == 0 { 1. } else { -0.25 });
            let pan = if k == 0 { 0. } else { c.get(i + 7) };
            let movement = if k == 3 { c.get(10) } else { c.get(i + 6) };
            self.stages[k].render(c, &self.notes, &mut a[..c.n], &mut b[..c.n], &mut self.out, |j| {
                let slot = src.routes[j].0;
                let q = match src.def.params[j].id {
                    "brightness" | "cutoff" => (c.get(1) + c.get(i + 3) + wave * movement) * 0.42,
                    "texture" | "stiffness" => c.get(12) * 0.45,
                    "attack" => (c.get(7) + c.get(i + 4) + c.get(9)) * 0.4,
                    "release" => (c.get(5) + c.get(i + 5)) * 0.5,
                    "motion" | "drift" => c.get(3) * 0.5,
                    "room" | "space" => c.get(4) * (0.3 + c.get(13) * 0.2),
                    "press" => c.get(17),
                    "slide" => c.get(19),
                    "press_to" if c.choice(16) != 0 => return (c.norm(16), 0.),
                    "slide_to" if c.choice(18) != 0 => return (c.norm(18), 0.),
                    "glide" => c.get(57),
                    _ => 0.,
                };
                ((c.base_norm(slot) + q).clamp(0., 1.), c.offset(slot))
            });
            for j in 0..c.n {
                let level = if k == 3 {
                    gain * (1. - c.get(10) * c.beat_at(j).rem_euclid(0.5) as f32 * 2.)
                } else {
                    gain
                };
                l[j] += a[j] * level * (1. - pan.max(0.));
                r[j] += b[j] * level * (1. + pan.min(0.));
            }
        }
        let level = 10f32.powf(c.get(15) / 20.);
        for (x, y) in l.iter_mut().zip(r) {
            if c.get(14) != 1. {
                let mid = (*x + *y) * 0.5;
                *x = mid + (*x - mid) * c.get(14);
                *y = mid + (*y - mid) * c.get(14);
            }
            for v in [x, y] {
                *v *= level;
                if c.get(2) > 0. {
                    *v = (*v * (1. + c.get(2) * 6.)).tanh();
                }
            }
        }
    }
}
