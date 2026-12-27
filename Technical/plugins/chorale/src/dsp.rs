use crate::harmony::{Harmony, steps};
use crate::psola::{LOWEST, Listener, Plan, Singer};
use crate::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::pitch::Drift;
use ct_dsp::util::{OnePoleSmoother, PanLaw, mix_equal_power, time_coef};

/// Grains are started this many samples ahead at most.
const BLOCK: usize = 8;

struct Voice {
    singer: Singer,
    /// Distance from the lead in semitones, after gliding.
    shift: f32,
    fresh: bool,
    cents: Drift,
    sway: Drift,
    level: OnePoleSmoother,
    late: OnePoleSmoother,
    /// For the picture.
    note: f32,
}

pub struct Chorale {
    sr: f32,
    ear: Listener,
    voices: [Voice; 3],
    dry: [DelayLine; 2],
    lead: i32,
    norm: OnePoleSmoother,
    clock: usize,
    range: usize,
}

fn wait(sr: f32, range: usize) -> usize {
    (2.0 * sr / LOWEST[range.min(2)]).ceil() as usize
}

impl Chorale {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            ear: Listener::new(),
            voices: std::array::from_fn(|k| Voice {
                singer: Singer::new(),
                shift: 0.0,
                fresh: true,
                cents: Drift::new(11 + k as u64),
                sway: Drift::new(71 + k as u64),
                level: OnePoleSmoother::new(0.0),
                late: OnePoleSmoother::new(0.0),
                note: 0.0,
            }),
            dry: [DelayLine::new(), DelayLine::new()],
            lead: 0,
            norm: OnePoleSmoother::new(1.0),
            clock: 0,
            range: 1,
        }
    }
}

impl Processor for Chorale {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.ear.prepare(sr);
        for v in &mut self.voices {
            // Ticked once per BLOCK samples.
            v.cents.prepare(sr / BLOCK as f32, 2.5);
            v.sway.prepare(sr / BLOCK as f32, 0.4);
            v.level.prepare(sr, 15.0);
            v.late.prepare(sr / BLOCK as f32, 120.0);
        }
        self.norm.prepare(sr, 30.0);
        self.dry.iter_mut().for_each(|d| d.prepare(sr, 60.0));
        self.reset();
    }
    fn reset(&mut self) {
        self.ear.reset();
        for v in &mut self.voices {
            v.singer.reset();
            v.cents.reset();
            v.sway.reset();
            v.level.reset(0.0);
            v.late.reset(0.0);
            (v.shift, v.fresh, v.note) = (0.0, true, 0.0);
        }
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.norm.reset(1.0);
        (self.lead, self.clock) = (0, 0);
    }
    fn latency(&self) -> usize {
        wait(self.sr, self.range)
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        wait(self.sr, p(RANGE) as usize)
    }
    fn tail(&self) -> f32 {
        0.3
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let range = c.choice(RANGE);
        if range != self.range {
            self.range = range;
            self.ear.set_range(range);
            self.voices.iter_mut().for_each(|v| v.singer.reset());
        }
        let lat = self.latency();
        let sr = self.sr;
        let harmony = Harmony { key: c.choice(KEY) as i32, scale: c.choice(SCALE) };
        let picks: [Option<i32>; 3] = std::array::from_fn(|k| steps(c.choice([VOICE1, VOICE2, VOICE3][k])));
        let active = picks.iter().flatten().count().max(1) as f32;
        let (formant, follow, tune, breath, human) = (c.get(FORMANT), c.get(FOLLOW), c.get(TUNE), c.get(BREATH), c.get(HUMANISE));
        let glide = c.get(GLIDE);
        let spread = c.get(SPREAD);
        // Voice 1 left, 2 right, 3 in the middle, or opposite when only two sing.
        let side = [-1.0, 1.0, if picks[0].is_none() { -1.0 } else if picks[1].is_none() { 1.0 } else { 0.0 }];
        let pans: [(f32, f32); 3] = std::array::from_fn(|k| PanLaw::EqualPower.gains(side[k] * spread));
        let levels: [f32; 3] = std::array::from_fn(|k| if picks[k].is_some() { 10f32.powf(c.get([LEVEL1, LEVEL2, LEVEL3][k]) / 20.0) } else { 0.0 });
        let mut mix = c.ramp(MIX);

        for i in 0..c.n {
            self.ear.push(0.5 * (l[i] + r[i]));
            let t = (self.ear.tape.written - 1 - lat as i64) as f64;
            if self.clock.is_multiple_of(BLOCK) {
                let Self { ear, voices, lead, .. } = self;
                for (k, v) in voices.iter_mut().enumerate() {
                    let (cents, sway) = (12.0 * human * v.cents.tick(), v.sway.tick());
                    let late = v.late.tick(human * sr * (0.006 + 0.009 * k as f32 + 0.0025 * sway.clamp(-2.0, 2.0)));
                    let Some(interval) = picks[k] else {
                        (v.note, v.fresh) = (0.0, true);
                        continue;
                    };
                    let Voice { singer, shift, fresh, note, .. } = v;
                    singer.schedule(ear, sr, t, BLOCK as f64, late as f64, |m| {
                        if !m.voiced {
                            (*note, *fresh) = (0.0, true);
                            return Plan { pitch: 0.0, formant: 0.0, gain: breath };
                        }
                        *lead = harmony.lead(m.pitch, *lead);
                        let (sung, answer) = harmony.pair(*lead, interval);
                        // Same bend and vibrato as the lead, or pulled onto the exact note.
                        let free = (answer - sung) as f32;
                        let goal = free + tune * (answer as f32 - (m.pitch + free));
                        if *fresh {
                            (*shift, *fresh) = (goal, false);
                        } else {
                            *shift += (goal - *shift) * (time_coef(glide, sr / m.period as f32) as f32);
                        }
                        *note = m.pitch + *shift;
                        Plan { pitch: *note + 0.01 * cents, formant: (formant + follow * *shift).clamp(-12.0, 12.0), gain: 1.0 }
                    });
                }
            }
            self.clock = self.clock.wrapping_add(1);
            let norm = self.norm.tick(1.0 / active.sqrt());
            let mut wet = [0.0f32; 2];
            for (k, v) in self.voices.iter_mut().enumerate() {
                let g = v.level.tick(levels[k]) * norm;
                if g > 1e-6 {
                    let y = g * v.singer.tick(&self.ear.tape, t);
                    wet[0] += pans[k].0 * y;
                    wet[1] += pans[k].1 * y;
                }
            }
            let (gd, gw) = mix_equal_power(mix.tick());
            self.dry[0].push(l[i]);
            self.dry[1].push(r[i]);
            l[i] = gd * self.dry[0].read(lat) + gw * std::f32::consts::SQRT_2 * wet[0];
            r[i] = gd * self.dry[1].read(lat) + gw * std::f32::consts::SQRT_2 * wet[1];
            if self.clock.is_multiple_of((sr as usize / 100).max(1)) {
                c.viz.push(0, self.ear.pitch.unwrap_or(0.0));
                for (k, v) in self.voices.iter().enumerate() {
                    c.viz.push(k + 1, v.note);
                }
            }
        }
        c.viz.set(0, self.ear.pitch.unwrap_or(0.0));
        for (k, v) in self.voices.iter().enumerate() {
            c.viz.set(k + 1, v.note);
        }
        c.viz.set(4, self.ear.clarity);
    }
}
