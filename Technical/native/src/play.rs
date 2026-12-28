//! Chord ownership is fixed on note-on, including delayed attacks. Changing a
//! chord knob while notes are held cannot strand their eventual releases.
use super::*;
use ct_core::{
    Ctx, Note,
    engine::{MAX_NOTES_PER_BLOCK, admit},
};
pub fn param(id: &'static str, name: &'static str) -> P {
    match id {
        "chord" => P::choice(
            id,
            name,
            &[
                "Off",
                "Octave",
                "Fifth",
                "Power",
                "Major",
                "Minor",
                "Sus 2",
                "Sus 4",
                "Diminished",
                "Augmented",
                "Major 6",
                "Minor 6",
                "Major 7",
                "Minor 7",
                "Seventh",
                "Major 9",
                "Minor 9",
                "Ninth",
                "Last held",
                "In key 3",
                "In key 4",
            ],
            0,
        ),
        "voicing" => P::choice(id, name, &["As played", "Nearest", "Open", "Low root"], 0),
        "strum" => P::lin(id, name, -200., 200., 0.).unit(ct_core::Unit::Ms),
        "side_to" => P::choice(id, name, &["Pitch", "Vibrato", "Tone", "Pressure", "Slide", "Off"], 0),
        "side" => P::bipolar(id, name, 1.),
        "curve" => P::choice(id, name, &["Soft", "Normal", "Firm", "Slow", "Stay"], 1),
        "fingers" => P::choice(id, name, &["Each", "Hand", "Strongest", "Average", "Together"], 0),
        "output" => P::db(id, name, -36., 12., 0.),
        "open_bars" => P::bipolar(id, name, 0.).desc("Raise or lower all nine drawbars together."),
        "tame" => P::toggle(id, name, false),
        "low_cut" => P::lin(id, name, 0., 500., 0.).unit(ct_core::Unit::Hz),
        "pad" => P::choice(
            id,
            name,
            &["All", "Kick", "Rim", "Snare", "Clap", "Tom", "Closed", "Open", "Cymbal"],
            0,
        ),
        "play" => P::choice(id, name, &["As played", "Mono", "Legato"], 0),
        "slide_to" | "press_to" => P::choice(id, name, &["Tone", "Motion", "Space", "Dirt", "Off"], 0),
        _ => P::pct(id, name, 0.),
    }
}
const CHORDS: [&[i16]; 18] = [
    &[0],
    &[0, 12],
    &[0, 7],
    &[0, 7, 12],
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 2, 7],
    &[0, 5, 7],
    &[0, 3, 6],
    &[0, 4, 8],
    &[0, 4, 7, 9],
    &[0, 3, 7, 9],
    &[0, 4, 7, 11],
    &[0, 3, 7, 10],
    &[0, 4, 7, 10],
    &[0, 4, 7, 11, 14],
    &[0, 3, 7, 10, 14],
    &[0, 4, 7, 10, 14],
];
#[derive(Clone, Copy, Default)]
struct Key {
    root: u8,
    key: u8,
    ch: u8,
    vel: f32,
    delay: usize,
    pressure: f32,
    slide: f32,
    bend: f32,
}
pub struct Play {
    kit: bool,
    chord: Option<usize>,
    touch: Option<usize>,
    mono: Option<usize>,
    events: Vec<Note>,
    held: Vec<Key>,
    last: [i16; 8],
    count: usize,
    pedal: [f32; 16],
}
fn emit(v: &mut Vec<Note>, e: Note) {
    if let Some(n) = admit(v, e, |n| *n) {
        v.push(if n == Note::SoundOff { Note::AllOff } else { n });
    }
}
impl Play {
    pub fn new(p: &Plan) -> Self {
        Self {
            kit: p.slug == "drum-kit",
            chord: p.index("chord").filter(|&i| p.params[i].max() == 20.),
            touch: p.index("side_to"),
            mono: p
                .index("play")
                .filter(|&i| !p.sources.iter().any(|s| s.routes.iter().any(|r| r.0 == i))),
            events: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            held: Vec::with_capacity(128),
            last: [0; 8],
            count: 1,
            pedal: [0.; 16],
        }
    }
    pub fn reset(&mut self) {
        self.held.clear();
        self.events.clear();
        self.pedal.fill(0.);
        self.count = 1;
        self.last = [0; 8];
    }
    pub fn notes(&self) -> &[Note] {
        &self.events
    }
    fn release(&mut self, root: u8, ch: u8, vel: f32) {
        let mut i = 0;
        while i < self.held.len() {
            let k = self.held[i];
            if k.root != root || k.ch != ch {
                i += 1;
                continue;
            }
            self.held.remove(i);
            if k.delay == 0 && !self.held.iter().any(|h| h.ch == ch && h.key == k.key && h.delay == 0) {
                emit(&mut self.events, Note::Off { key: k.key, ch, vel });
            }
        }
    }
    fn attack(&mut self, ctx: &Ctx, root: u8, ch: u8, vel: f32) {
        if self.mono.is_some_and(|i| ctx.choice(i) > 0) {
            while let Some(k) = self.held.last().copied() {
                self.release(k.root, k.ch, 0.);
            }
        }
        self.release(root, ch, 0.);
        let chord = self.chord.map_or(0, |i| ctx.choice(i));
        let v = self.chord.map_or(0, |i| ctx.choice(i + 1));
        let spread = self.chord.map_or(0., |i| ctx.norm(i + 2));
        let strum = self.chord.map_or(0., |i| ctx.get(i + 3));
        let mut intervals = [0i16; 8];
        let count = if chord == 18 {
            intervals = self.last;
            self.count
        } else if chord >= 19 {
            let scale = [0, 2, 4, 5, 7, 9, 11];
            let degree = scale.iter().position(|&n| n >= i16::from(root % 12)).unwrap_or(0);
            for (j, q) in intervals.iter_mut().enumerate() {
                let n = degree + 2 * j;
                *q = scale[n % 7] + 12 * (n / 7) as i16 - scale[degree];
            }
            chord - 16
        } else {
            let a = CHORDS[chord];
            intervals[..a.len()].copy_from_slice(a);
            a.len()
        };
        for (j, &d) in intervals[..count].iter().enumerate() {
            let shift = match v {
                1 if d > 6 => -12,
                2 if j % 2 == 1 => 12,
                3 if j == 0 => -12,
                _ => 0,
            };
            let wide = 12 * (spread * 2. * j as f32 / (count - 1).max(1) as f32).round() as i16;
            let anchor = if self.kit && ctx.choice(0) > 0 {
                [0, 36, 37, 38, 39, 45, 42, 46, 49][ctx.choice(0)]
            } else {
                root
            };
            let key = i16::from(anchor) + d + shift + wide;
            if !(0..128).contains(&key) {
                continue;
            }
            let key = key as u8;
            let pos = if strum < 0. { count - 1 - j } else { j };
            let delay = (pos as f32 * strum.abs() * 0.001 * ctx.sr / (count - 1).max(1) as f32) as usize;
            if self.held.len() == 128 {
                let k = self.held[0];
                self.release(k.root, k.ch, 0.);
            }
            if delay == 0 && !self.held.iter().any(|k| k.key == key && k.ch == ch && k.delay == 0) {
                emit(&mut self.events, Note::On { key, ch, vel });
            }
            self.held.push(Key {
                root,
                key,
                ch,
                vel,
                delay,
                ..Default::default()
            });
        }
        if chord == 0 && self.held.len() > 1 {
            self.count = self.held.len().min(8);
            for (k, n) in self.last.iter_mut().zip(&self.held) {
                *k = n.key.into();
            }
            self.last[..self.count].sort_unstable();
            let low = self.last[0];
            for q in &mut self.last[..self.count] {
                *q -= low;
            }
        }
    }
    pub fn events(&mut self, ctx: &Ctx, replay: bool) {
        self.events.clear();
        if replay {
            for (i, &v) in self.pedal.iter().enumerate() {
                if v >= 0.5 {
                    emit(&mut self.events, Note::Cc { cc: 64, ch: i as u8, v });
                }
            }
        }
        for k in &mut self.held {
            let start = k.delay != 0 && k.delay <= ctx.n;
            k.delay = k.delay.saturating_sub(ctx.n);
            if start || (replay && k.delay == 0) {
                let Key { key, ch, vel, .. } = *k;
                emit(&mut self.events, Note::On { key, ch, vel });
                if k.pressure > 0. {
                    emit(
                        &mut self.events,
                        Note::Pressure {
                            key: Some(key),
                            ch,
                            v: k.pressure,
                        },
                    );
                }
                if k.slide > 0. {
                    emit(
                        &mut self.events,
                        Note::Timbre {
                            key: Some(key),
                            ch,
                            v: k.slide,
                        },
                    );
                }
                if k.bend != 0. {
                    emit(
                        &mut self.events,
                        Note::Bend {
                            key: Some(key),
                            ch,
                            semis: k.bend,
                        },
                    );
                }
            }
        }
        for &note in ctx.notes {
            match note {
                Note::On { key, ch, vel } => self.attack(ctx, key, ch, vel),
                Note::Off { key, ch, vel } => self.release(key, ch, vel),
                Note::AllOff | Note::SoundOff => {
                    self.held.clear();
                    self.pedal.fill(0.);
                    emit(&mut self.events, Note::AllOff);
                }
                Note::Cc { cc: 64, ch, v } => {
                    self.pedal[(ch & 15) as usize] = v;
                    emit(&mut self.events, note);
                }
                Note::Pressure { key, ch, .. } | Note::Timbre { key, ch, .. } | Note::Bend { key, ch, .. } => {
                    let (side, depth, curve, group) = self.touch.map_or((0, 1., 1, 0), |i| {
                        (ctx.choice(i), ctx.get(i + 1), ctx.choice(i + 2), ctx.choice(i + 3))
                    });
                    let remap = |x: f32| match curve {
                        0 => x.sqrt(),
                        2 => x * x,
                        3 => x * x * (3. - 2. * x),
                        4 => {
                            if x > 0. {
                                1.
                            } else {
                                0.
                            }
                        }
                        _ => x,
                    };
                    let expr = match note {
                        Note::Bend { semis, .. } => {
                            let b = depth * semis;
                            match side {
                                1 => Note::Cc {
                                    ch,
                                    cc: 1,
                                    v: (b.abs() / 2.).min(1.),
                                },
                                2 | 4 => Note::Timbre {
                                    key,
                                    ch,
                                    v: (b * 0.5 + 0.5).clamp(0., 1.),
                                },
                                3 => Note::Pressure {
                                    key,
                                    ch,
                                    v: (b.abs() * 0.5).min(1.),
                                },
                                5 => continue,
                                _ => Note::Bend { key, ch, semis: b },
                            }
                        }
                        Note::Pressure { v, .. } => Note::Pressure { key, ch, v: remap(v) },
                        Note::Timbre { v, .. } => Note::Timbre { key, ch, v: remap(v) },
                        _ => unreachable!(),
                    };
                    if key.is_none() || matches!(expr, Note::Cc { .. }) {
                        emit(&mut self.events, expr);
                        continue;
                    }
                    for k in &mut self.held {
                        if Some(k.root) != key || k.ch != ch {
                            continue;
                        }
                        let key = Some(k.key);
                        let out = match expr {
                            Note::Pressure { v, .. } => {
                                k.pressure = v;
                                Note::Pressure { key, ch, v }
                            }
                            Note::Timbre { v, .. } => {
                                k.slide = v;
                                Note::Timbre { key, ch, v }
                            }
                            Note::Bend { semis, .. } => {
                                k.bend = semis;
                                Note::Bend { key, ch, semis }
                            }
                            _ => continue,
                        };
                        if k.delay == 0 && (group == 0 || matches!(expr, Note::Bend { .. })) {
                            emit(&mut self.events, out);
                        }
                    }
                    if group > 0 && !matches!(expr, Note::Bend { .. }) {
                        let press = matches!(expr, Note::Pressure { .. });
                        let values = self.held.iter().map(|k| if press { k.pressure } else { k.slide });
                        let v = match group {
                            2 => values.fold(0., f32::max),
                            3 => values.sum::<f32>() / self.held.len().max(1) as f32,
                            4 => values.fold(1., f32::min),
                            _ => match expr {
                                Note::Pressure { v, .. } | Note::Timbre { v, .. } => v,
                                _ => 0.,
                            },
                        };
                        for k in &self.held {
                            let key = Some(k.key);
                            let ch = k.ch;
                            emit(
                                &mut self.events,
                                if press {
                                    Note::Pressure { key, ch, v }
                                } else {
                                    Note::Timbre { key, ch, v }
                                },
                            );
                        }
                    }
                }
                _ => emit(&mut self.events, note),
            }
        }
    }
}
