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
// Two engines each occur twice. Resolve their modulation destinations once
// when constructing the instrument, not by name on every 32-sample chunk.
#[derive(Clone, Copy)]
enum Control {
    Brightness, Texture, Attack, Release, Motion, Space, Press, Slide, PressTo, SlideTo, Glide, Other,
}
impl Control {
    fn for_id(id: &str) -> Self {
        match id {
            "brightness" | "cutoff" => Self::Brightness,
            "texture" | "stiffness" => Self::Texture,
            "attack" => Self::Attack,
            "release" => Self::Release,
            "motion" | "drift" => Self::Motion,
            "room" | "space" => Self::Space,
            "press" => Self::Press,
            "slide" => Self::Slide,
            "press_to" => Self::PressTo,
            "slide_to" => Self::SlideTo,
            "glide" => Self::Glide,
            _ => Self::Other,
        }
    }
}
struct Layers {
    plan: &'static Plan,
    controls: [Vec<Control>; 2],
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
        controls: std::array::from_fn(|k| plan.sources[k].def.params.iter().map(|p| Control::for_id(p.id)).collect()),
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
                let q = match self.controls[k % 2][j] {
                    Control::Brightness => (c.get(1) + c.get(i + 3) + wave * movement) * 0.42,
                    Control::Texture => c.get(12) * 0.45,
                    Control::Attack => (c.get(7) + c.get(i + 4) + c.get(9)) * 0.4,
                    Control::Release => (c.get(5) + c.get(i + 5)) * 0.5,
                    Control::Motion => c.get(3) * 0.5,
                    Control::Space => c.get(4) * (0.3 + c.get(13) * 0.2),
                    Control::Press => c.get(17),
                    Control::Slide => c.get(19),
                    Control::PressTo if c.choice(16) != 0 => return (c.norm(16), 0.),
                    Control::SlideTo if c.choice(18) != 0 => return (c.norm(18), 0.),
                    Control::Glide => c.get(57),
                    _ => 0.,
                };
                ((c.base_norm(slot) + q).clamp(0., 1.), c.offset(slot))
            });
            let (left, right) = (1. - pan.max(0.), 1. + pan.min(0.));
            let pulse = if k == 3 { c.get(10) } else { 0. };
            for j in 0..c.n {
                let level = if pulse != 0. {
                    gain * (1. - pulse * c.beat_at(j).rem_euclid(0.5) as f32 * 2.)
                } else {
                    gain
                };
                l[j] += a[j] * level * left;
                r[j] += b[j] * level * right;
            }
        }
        let level = 10f32.powf(c.get(15) / 20.);
        let width = c.get(14);
        let weight = c.get(2);
        for (x, y) in l.iter_mut().zip(r) {
            if width != 1. {
                let mid = (*x + *y) * 0.5;
                *x = mid + (*x - mid) * width;
                *y = mid + (*y - mid) * width;
            }
            for v in [x, y] {
                *v *= level;
                if weight > 0. {
                    *v = (*v * (1. + weight * 6.)).tanh();
                }
            }
        }
    }
}
