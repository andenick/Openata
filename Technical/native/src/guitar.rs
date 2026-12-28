//! Optional effects around the compatible amp/cabinet stage. All inserts start bypassed.
use super::*;
use ct_core::Ctx;
use multi::Line;
use std::f32::consts::TAU;
pub fn param(id: &'static str, name: &'static str) -> P {
    match id {
        "amp_on" => P::toggle(id, name, true),
        "tuner" => P::toggle(id, name, false),
        x if x.ends_with("_on") || x == "delay_sync" || x == "ping_pong" => P::toggle(id, name, false),
        "input" | "pedal_level" => P::db(id, name, -24., 24., 0.),
        "mod_rate" => P::hz(id, name, 0.1, 12., 1.),
        "comp_attack" => P::ms(id, name, 1., 100., 10.),
        "gate_release" => P::ms(id, name, 5., 500., 80.),
        "pedal" => P::choice(id, name, &["Soft", "Clip", "Fuzz"], 0),
        "mod_type" => P::choice(id, name, &["Chorus", "Flange", "Tremolo"], 0),
        "mod_place" => P::choice(id, name, &["Before amp", "After amp"], 1),
        "delay_kind" => P::choice(id, name, &["Digital", "Tape", "Reverse sweep"], 0),
        "reverb_kind" => P::choice(id, name, &["Room", "Plate", "Hall"], 0),
        "mod_beat" | "delay_time" => P::choice(id, name, &["Free", "1/16", "1/8", "Dotted 1/8", "1/4", "1/2"], 2),
        "delay_free" => P::ms(id, name, 2., 2000., 320.),
        "pre_delay" => P::lin(id, name, 0., 120., 10.).unit(ct_core::Unit::Ms),
        "tuner_ref" => P::hz(id, name, 400., 480., 440.),
        "cab_low_cut" => P::lin(id, name, 0., 500., 0.).unit(ct_core::Unit::Hz),
        "cab_high_cut" => P::hz(id, name, 1000., 20000., 20000.),
        "delay" | "reverb" | "modulation" | "pedal_drive" => P::pct(id, name, 0.),
        _ => P::pct(id, name, 0.5),
    }
}
#[derive(Default)]
pub struct Pedals {
    delay: [Line; 2],
    space: [Line; 2],
    motion: [Line; 2],
    env: f32,
    phase: f32,
    dark: [f32; 2],
    feedback: [f32; 2],
    bass: [f32; 2],
    high: [f32; 2],
    tone: [f32; 2],
    last: f32,
    period: u32,
}
fn beat(c: &Ctx, i: usize) -> f32 {
    [1., 0.25, 0.5, 0.75, 1., 2.][c.choice(i)] * 60. / (c.transport.bpm as f32).max(1.)
}
impl Pedals {
    pub fn prepare(&mut self, sr: f32) {
        for line in self.delay.iter_mut().chain(&mut self.space).chain(&mut self.motion) {
            line.prepare(sr);
        }
    }
    pub fn reset(&mut self) {
        for line in self.delay.iter_mut().chain(&mut self.space).chain(&mut self.motion) {
            line.clear();
        }
        self.env = 0.;
        self.dark = [0.; 2];
        self.feedback = [0.; 2];
        self.phase = 0.;
        self.last = 0.;
        self.period = 0;
        self.bass = [0.; 2];
        self.high = [0.; 2];
        self.tone = [0.; 2];
    }
    fn modulation(&mut self, c: &Ctx, ch: usize, x: f32) -> f32 {
        if !c.on(19) && c.get(13) == 0. {
            return x;
        }
        if ch == 0 {
            let rate = if c.choice(34) == 0 { c.get(33) } else { beat(c, 34).recip() };
            self.phase = (self.phase + rate / c.sr).fract();
        }
        let a = (TAU * (self.phase + 0.5 * c.get(38) * ch as f32)).sin();
        let z = self.motion[ch].tap((if c.choice(32) == 1 { 0.002 } else { 0.015 }) * c.sr * (1. + a * c.get(35) * 0.9));
        self.motion[ch].put(x + z * 0.8 * c.get(36));
        let v = if c.choice(32) == 2 { x * (1. + c.get(35) * a) } else { z };
        x + (v - x) * c.get(13).max(if c.on(19) { 0.25 } else { 0. })
    }
    pub fn before(&mut self, c: &Ctx, l: &mut [f32], r: &mut [f32]) {
        let input = 10f32.powf(c.get(31) / 20.);
        let pedal = c.on(18) || c.get(2) > 0.;
        let level = if pedal { 10f32.powf(c.get(29) / 20.) } else { 1. };
        let mod_before = !c.on(37) && (c.on(19) || c.get(13) != 0.);
        let attack = (1000. / (c.sr * c.get(25))).min(1.);
        let release = (1000. / (c.sr * c.get(30))).min(1.);
        for (a, b) in l.iter_mut().zip(r) {
            let peak = a.abs().max(b.abs());
            let coeff = if peak > self.env { attack } else { release };
            self.env += (peak - self.env) * coeff;
            if c.on(16) {
                self.period = self.period.saturating_add(1);
                if *a > 0. && self.last <= 0. && self.period > 8 {
                    let pitch = 69. + 12. * (c.sr / self.period as f32 / c.get(55)).log2();
                    c.viz.set(14, pitch);
                    self.period = 0;
                }
                self.last = *a;
            }
            for (ch, x) in [a, b].into_iter().enumerate() {
                *x *= input;
                if c.on(17) {
                    *x *= 1. - c.get(26) * (1. - (1. + self.env * 12. * c.get(24)).recip());
                }
                if pedal {
                    let y = *x * (1. + 30. * c.get(2));
                    let y = match c.choice(27) {
                        1 => y.clamp(-1., 1.),
                        2 => (y * 3.).tanh().powi(3),
                        _ => y.tanh(),
                    };
                    self.tone[ch] += (y - self.tone[ch]) * (0.02 + c.get(28) * 0.96);
                    *x = self.tone[ch] * level;
                }
                if mod_before {
                    *x = self.modulation(c, ch, *x);
                }
            }
        }
    }
    pub fn after(&mut self, c: &Ctx, l: &mut [f32], r: &mut [f32]) {
        let mod_after = c.on(37) && (c.on(19) || c.get(13) != 0.);
        let delay = c.on(20) || c.get(6) > 0.;
        let reverb = c.on(21) || c.get(7) > 0.;
        let low_cut = c.get(53) > 0.;
        let high_cut = c.get(54) < 19999.;
        if !(mod_after || delay || reverb || low_cut || high_cut) {
            // Bypassed delay clears the last feedback sample, but its
            // delay line and filter history remain frozen as before.
            self.feedback = [0.; 2];
            return;
        }
        let high_k = if high_cut { 1. - (-TAU * c.get(54) / c.sr).exp() } else { 0. };
        let time = c.sr
            * if c.on(42) && c.choice(40) != 0 {
                beat(c, 40)
            } else {
                0.001 * c.get(41)
            };
        for (a, b) in l.iter_mut().zip(r) {
            let mut echo = [0.; 2];
            for (ch, x) in [a, b].into_iter().enumerate() {
                if low_cut {
                    self.bass[ch] += (*x - self.bass[ch]) * TAU * c.get(53) / c.sr;
                    *x -= self.bass[ch];
                }
                if high_cut {
                    self.high[ch] += (*x - self.high[ch]) * high_k;
                    *x = self.high[ch];
                }
                if mod_after {
                    *x = self.modulation(c, ch, *x);
                }
                if delay {
                    let d = if c.choice(44) == 2 { time * (1. + self.phase) } else { time };
                    let z = self.delay[ch].tap(d);
                    self.dark[ch] += (z - self.dark[ch]) * (0.02 + 0.98 * c.get(45));
                    echo[ch] = if c.choice(44) == 1 { self.dark[ch].tanh() } else { self.dark[ch] };
                    self.delay[ch].put(*x + self.feedback[ch] * c.get(43) * 0.925);
                    *x += echo[ch] * c.get(6).max(0.1) / (1. + self.env * c.get(47) * 5.);
                }
                if reverb {
                    let n = c.sr * (0.031 + ch as f32 * 0.003 + 0.023 * c.get(48) + c.get(51) * 0.001);
                    let z = (self.space[ch].tap(n) + self.space[ch].tap(n * 1.413) * 0.45 + self.space[ch].tap(n * 1.89) * 0.24)
                        / (1.7 + c.get(50));
                    self.space[ch].put(*x + z * c.get(49) * 0.98);
                    *x += z * c.get(7).max(0.1);
                }
            }
            if c.on(46) {
                echo.swap(0, 1);
            }
            self.feedback = echo;
        }
    }
}
