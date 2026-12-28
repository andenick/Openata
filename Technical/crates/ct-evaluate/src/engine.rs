//! The shared engine, measured once for all plugins on a test plugin whose output *is* one knob.
//! Nothing has to be demodulated, so what is read is what the engine did.

use crate::measure::{power_db, wobble};
use crate::report::{Card, Row, row};
use ct_core::movement::{LENGTHS, SHAPES};
use ct_core::*;
use ct_test::{Rig, on};
use std::sync::atomic::Ordering::Relaxed;

const SR: f32 = 48_000.0;

/// `level` is a common knob with the usual glide. The left output is its value, drawn sample by
/// sample as plugins should; the right output is 1 on the sample where a note starts, else 0, plus
/// the pressure of the last key as `Finger` gives it.
struct Readout {
    touch: Touch,
    finger: Finger,
    key: u8,
}
pub static PARAMS: &[ParamSpec] = &[P::lin("level", "Level", 0.0, 1.0, 0.5).desc("The output itself, from nothing to full.")];
pub static READOUT: PluginDef = PluginDef {
    slug: "readout",
    name: "Readout",
    kind: Kind::Instrument,
    family: Family::Utility,
    tagline: "Its output is its knob",
    guide: "For measuring the engine.",
    params: PARAMS,
    presets: &[],
    bank: "",
    meters: &[],
    sidechain: false,
    new: || Box::new(Readout { touch: Touch::default(), finger: Finger::default(), key: 0 }),
};
impl Processor for Readout {
    fn prepare(&mut self, _: f32) {
        self.reset();
    }
    fn reset(&mut self) {
        (self.touch, self.finger) = (Touch::default(), Finger::default());
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let mut hit = 0.0;
        for n in c.notes {
            self.touch.note(n);
            if let Note::On { key, .. } = n {
                self.key = *key;
                self.finger.start(&self.touch, *key);
                hit = 1.0;
            }
        }
        self.finger.follow(&self.touch, self.key, true, c.n, c.sr);
        let mut v = c.ramp(0);
        for x in l.iter_mut() {
            *x = v.tick();
        }
        r.fill(self.finger.pressure);
        r[0] += hit;
    }
}

fn rig(m: Movement, level: f32) -> Rig {
    let mut r = Rig::new(&READOUT, SR);
    r.shared.set_movement(m);
    r.set(&[("level", level)]);
    r
}
fn play(r: &mut Rig, n: usize, notes: &[Timed]) -> (Vec<f32>, Vec<f32>) {
    let z = vec![0.0; n];
    r.run(&z, &z, None, notes)
}

/// The shapes written down a second time, from their names, to check the engine against.
fn formula(kind: usize, x: f64) -> Option<f64> {
    let t = x.rem_euclid(1.0);
    Some(match SHAPES[kind] {
        "Sine" => (std::f64::consts::TAU * t).sin(),
        "Triangle" => {
            if t < 0.25 { 4.0 * t } else if t < 0.75 { 2.0 - 4.0 * t } else { 4.0 * t - 4.0 }
        }
        "Saw up" => 2.0 * t - 1.0,
        "Saw down" => 1.0 - 2.0 * t,
        "Square" => if t < 0.5 { 1.0 } else { -1.0 },
        // Random by design: no formula.
        _ => return None,
    })
}
fn jumps(kind: usize) -> bool {
    matches!(SHAPES[kind], "Saw up" | "Saw down" | "Square")
}

fn lfo(shape: usize, hz: f32) -> Movement {
    let mut m = Movement::default();
    (m.lfo[0].shape, m.lfo[0].sync, m.lfo[0].hz) = (shape as u8, false, hz);
    m.connect(Source::Lfo(0), 0, 0.4);
    m
}

/// Delay in samples that fits an LFO best (below zero if it is early), and the largest error left then, in % of full depth.
fn fit(x: &[f32], kind: usize, hz: f64, depth: f64, base: f64) -> (f64, f64) {
    let err = |late: f64, all: bool| {
        let mut worst = 0.0f64;
        let mut sum = 0.0;
        for (i, v) in x.iter().enumerate().skip(4_800).step_by(7) {
            let c = (i as f64 + 1.0 - late) * hz / SR as f64;
            // 0.7 ms around an edge are allowed for the jump itself.
            let to_edge = {
                let t = c.rem_euclid(1.0);
                let half = if SHAPES[kind] == "Square" { (t - 0.5).abs() } else { 1.0 };
                t.min(1.0 - t).min(half) / hz * SR as f64
            };
            if jumps(kind) && to_edge < 34.0 {
                continue;
            }
            let e = (*v as f64 - base) / depth - formula(kind, c).unwrap_or(0.0);
            sum += e * e;
            worst = worst.max(e.abs());
        }
        // Half of the swing from end to end is the depth.
        if all { sum } else { 50.0 * worst }
    };
    let late = (-128..=128).map(|k| k as f64 * 0.5).min_by(|a, b| err(*a, true).total_cmp(&err(*b, true))).unwrap_or(0.0);
    (late, err(late, false))
}

pub fn run() -> Vec<Row> {
    let mut rows = vec![];

    // Speed: a hundred cycles of a sine, by the phase of the first and last quarter.
    let mut worst = (0.0f32, 0.0f32);
    for hz in [0.5f32, 2.0, 7.3, 30.0] {
        let n = (100.0 / hz * SR) as usize;
        let x = play(&mut rig(lfo(0, hz), 0.5), n, &[]).0;
        let thin: Vec<f32> = x.iter().skip(4_800).step_by(32).copied().collect();
        let (got, _) = wobble(&thin, 32.0 / SR, 0.8 * hz, 1.25 * hz).unwrap_or((0.0, 0.0));
        let e = 100.0 * (got / hz - 1.0).abs();
        if e >= worst.0 {
            worst = (e, hz);
        }
    }
    rows.push(row("M1r", worst.0, format!("0.5, 2, 7.3 and 30 Hz over 100 cycles; worst at {} Hz", worst.1)));

    let (mut late, mut bent) = ((0.0f64, 0.0f32), (0.0f64, "", 0.0f32));
    for (k, name) in SHAPES.iter().enumerate().filter(|(k, _)| formula(*k, 0.0).is_some()) {
        for hz in [0.5f32, 5.0, 30.0] {
            let x = play(&mut rig(lfo(k, hz), 0.5), (4.0 / hz * SR) as usize + 9_600, &[]).0;
            let (l, e) = fit(&x, k, hz as f64, 0.4, 0.5);
            if l.abs() > late.0.abs() {
                late = (l, hz);
            }
            if e > bent.0 {
                bent = (e, name, hz);
            }
        }
    }
    rows.push(row("M1s", bent.0 as f32, format!("Worst: {} at {} Hz, once its delay is taken off. Random and Drift have no formula", bent.1, bent.2)));
    rows.push(row("M1d", late.0.abs() as f32 / SR * 1000.0, format!("{:+} samples (below zero: early), worst at {} Hz. Between points 32 samples apart the value goes in a straight line", late.0, late.1)));

    // Ten minutes of a square wave locked to the bar: where does each bar line fall?
    let mut worst = (0.0f64, 0.0);
    for bpm in [120.0, 87.3, 174.0] {
        let mut m = Movement::default();
        (m.lfo[0].shape, m.lfo[0].sync, m.lfo[0].length) = (4, true, 3);
        m.connect(Source::Lfo(0), 0, 0.4);
        let mut r = rig(m, 0.5);
        r.transport.bpm = bpm;
        r.block = 441;
        let bar = 240.0 / bpm * SR as f64;
        let (mut done, mut last) = (0usize, 0.9f32);
        while done < (600.0 * SR) as usize {
            let x = play(&mut r, 441 * 100, &[]).0;
            for (i, v) in x.iter().enumerate() {
                if last < 0.5 && *v >= 0.5 {
                    let at = (done + i) as f64;
                    let e = (at - (at / bar).round() * bar).abs();
                    if e > worst.0 {
                        worst = (e, bpm);
                    }
                }
                last = *v;
            }
            done += x.len();
        }
    }
    rows.push(row("M2", (worst.0 / SR as f64 * 1000.0) as f32, format!("120, 87.3 and 174 bpm, middle of the edge; worst at {} bpm. The tempo stays the same: ramps, loops and jumps were not tried", worst.1)));

    // Steps with a note on every grid line.
    let steps: [f32; 16] = std::array::from_fn(|k| [0.9, -0.7, 0.3, -0.2, 0.6, -1.0, 0.1, -0.4, 1.0, 0.0, -0.8, 0.5, -0.6, 0.8, -0.1, 0.2][k]);
    let (mut wrong, mut notes) = (0, 0);
    for bpm in [120.0, 87.3, 174.0, 133.7] {
        let mut m = Movement { steps, step_glide: 0.0, ..Default::default() };
        m.connect(Source::Steps, 0, 0.4);
        let mut r = rig(m, 0.5);
        r.transport.bpm = bpm;
        let step = 15.0 / bpm * SR as f64;
        let n = 256;
        // The first sample that is not before the line, as a sequencer places it.
        let at: Vec<usize> = (1..n).map(|k| (k as f64 * step).ceil() as usize).collect();
        let ev: Vec<Timed> = at.iter().map(|a| on(*a as u32, 60, 1.0)).collect();
        let x = play(&mut r, (n as f64 * step) as usize, &ev).0;
        for (k, a) in at.iter().enumerate() {
            // One block after the note the new value must have arrived.
            let want = 0.5 + 0.4 * steps[(k + 1) % 16];
            notes += 1;
            wrong += ((x[a + 32] - want).abs() > 0.02) as usize;
        }
    }
    rows.push(row("M3w", 100.0 * wrong as f32 / notes as f32, format!("{wrong} of {notes} notes, each on the first sample of its step, at four tempos and glide 0")));

    let mut worst = (0.0f32, 0.0f32);
    for g in [0.25f32, 0.5, 1.0] {
        let mut m = Movement { step_glide: g, ..Default::default() };
        m.steps = std::array::from_fn(|k| if k % 2 == 0 { 1.0 } else { -1.0 });
        // Quarter notes: half a second each.
        m.step_length = 8;
        m.connect(Source::Steps, 0, 0.4);
        let x = play(&mut rig(m, 0.5), 48_000, &[]).0;
        // Where the first step leaves its value, and where it is half way.
        let half = x.iter().position(|v| *v < 0.5).unwrap_or(0) as f32 / 24_000.0;
        let e = 100.0 * (half - (1.0 - g / 2.0)).abs();
        if e >= worst.0 {
            worst = (e, g);
        }
    }
    rows.push(row("M3g", worst.0, format!("Half way at glide 25, 50 and 100 %; worst at {:.0} %", worst.1 * 100.0)));

    // Notes at odd places, in blocks of all sizes.
    let mut rng = ct_test::Rng(99);
    let (mut worst, mut count) = (0.0f32, 0);
    for block in [32usize, 64, 100, 441, 1024] {
        let mut r = rig(Movement::default(), 0.5);
        r.block = block;
        let mut at: Vec<usize> = (0..200).map(|k| k * 200 + (rng.next_f32() * 150.0) as usize).collect();
        at.dedup();
        let ev: Vec<Timed> = at.iter().map(|a| on(*a as u32, 60, 1.0)).collect();
        let x = play(&mut r, 48_000, &ev).1;
        let got: Vec<usize> = x.iter().enumerate().filter(|(_, v)| **v >= 1.0).map(|(i, _)| i).collect();
        count += at.len();
        worst = if got.len() == at.len() { at.iter().zip(&got).fold(worst, |m, (a, b)| m.max((*a as f32 - *b as f32).abs())) } else { f32::MAX };
    }
    rows.push(row("M4", worst, format!("{count} notes at random places, blocks of 32 to 1024. Measured in the engine, not through the host wrapper")));

    // A knob jump.
    let mut r = rig(Movement::default(), 0.0);
    play(&mut r, 4_800, &[]);
    r.shared.store_norm(0, 1.0);
    let x = play(&mut r, 9_600, &[]).0;
    let t = |v: f32| x.iter().position(|a| *a >= v).unwrap_or(0) as f32 / SR * 1000.0;
    rows.push(row("M5t", t(0.9), format!("Half after {:.1} ms, 99 % after {:.0} ms", t(0.5), t(0.99))));

    // A jump of pressure on a held key.
    let mut r = rig(Movement::default(), 0.0);
    let x = play(&mut r, 14_400, &[on(0, 60, 1.0), Timed { at: 4_800, note: Note::Pressure { v: 1.0, ch: 0, key: Some(60) } }]).1;
    let half = x.iter().skip(4_800).position(|v| *v >= 0.5).unwrap_or(0) as f32 / SR * 1000.0;
    rows.push(row("M6p", half, "One voice's view of the finger, as instruments use it"));

    // Depth: what arrives, at three places of the knob.
    let mut worst = (0.0f32, String::new());
    for base in [0.0f32, 0.5, 1.0] {
        for depth in [0.1f32, 0.5, 1.0] {
            let mut m = Movement::default();
            (m.lfo[0].sync, m.lfo[0].hz) = (false, 2.0);
            m.connect(Source::Lfo(0), 0, depth);
            let x = play(&mut rig(m, base), 48_000, &[]).0;
            let (lo, hi) = x[4_800..].iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
            let want = ((base - depth).max(0.0), (base + depth).min(1.0));
            let e = 100.0 * (lo - want.0).abs().max((hi - want.1).abs());
            if e >= worst.0 {
                worst = (e, format!("knob at {:.0} %, depth {:.0} %", base * 100.0, depth * 100.0));
            }
        }
    }
    rows.push(row("M8", worst.0, format!("Worst: {}. Depth is a share of the knob's travel and is cut off at its ends", worst.1)));

    // Lines between the points the movers are worked out at.
    let x = play(&mut rig(lfo(0, 30.0), 0.5), 96_000, &[]).0;
    let s = ct_dsp::measure::spectrum(&x[4_800..4_800 + 65_536]);
    let hz = SR as f64 / 65_536.0;
    let own = s.iter().enumerate().filter(|(i, _)| ((*i as f64 * hz) - 30.0).abs() < 12.0).map(|x| *x.1).fold(0.0, f64::max);
    let stray = s.iter().enumerate().filter(|(i, _)| (*i as f64 * hz) > 1_000.0).map(|x| *x.1).fold(0.0, f64::max);
    let r = rows.iter_mut().find(|r| r.id == "M1s").expect("measured above");
    r.note += &format!(". False lines at 30 Hz: {:.0} dB", power_db((stray / own).powi(2)));
    rows
}

pub fn card(when: &str) -> Card {
    let t = std::time::Instant::now();
    let rows = run();
    // Lengths and shapes this was run with, so that a later change of the lists is noticed.
    let more = format!("{} shapes, {} synced lengths.", SHAPES.len(), LENGTHS.len());
    Card { slug: "engine".into(), name: "Shared engine".into(), kind: "engine".into(), when: when.into(), rows, more, cost: format!("{:.0} s on the clock", t.elapsed().as_secs_f32()) }
}

/// For tests: whether the engine had to silence broken numbers.
pub fn faults(r: &Rig) -> u32 {
    r.shared.viz.faults.load(Relaxed)
}
