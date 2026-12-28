use super::*;
use ct_core::{
    CHUNK, Ctx, Timed,
    engine::{MAX_NOTES_PER_BLOCK, Stage},
};

pub fn new(plan: &'static Plan) -> Box<dyn Processor> {
    match plan.slug {
        "fm-bass-drums" => return fm::new(),
        "sampler" => return sampler::new(),
        "multi-fx" => return multi::new(),
        "layer-synth" => return layer::new(plan),
        _ => {}
    }
    let stages = plan.sources.iter().map(|s| Stage::new(s.def)).collect();
    Box::new(Rack {
        bars: plan.index("open_bars").map(|i| {
            (
                i,
                plan.sources[0]
                    .def
                    .params
                    .iter()
                    .enumerate()
                    .filter_map(|(j, s)| s.id.starts_with("bar_").then_some(j))
                    .collect(),
            )
        }),
        strike: plan.index("strike").filter(|_| plan.slug == "fm-synth"),
        grain: plan.index("grain").filter(|_| plan.slug == "fm-synth"),
        hit: 0.,
        seed: 77,
        plan,
        stages,
        last: None,
        gains: vec![0.; plan.sources.len()],
        play: play::Play::new(plan),
        headroom: matches!(plan.slug,"synth" | "vector-synth" | "fm-synth" | "chip-synth" | "drone-synth" | "organ")
            .then(headroom::Headroom::new),
        out: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
        gain: plan
            .index("output")
            .filter(|&i| !plan.sources.iter().any(|s| s.routes.iter().any(|r| r.0 == i))),
        guitar: (plan.slug == "guitar-fx").then(guitar::Pedals::default),
        hp: [0.; 2],
        cut: plan.index("low_cut").filter(|_| plan.slug == "eq"),
        settings: plan
            .sources
            .iter()
            .map(|s| s.def.params.iter().map(|p| (p.to_norm(p.default), 0.)).collect())
            .collect(),
    })
}
struct Rack {
    plan: &'static Plan,
    stages: Vec<Stage>,
    last: Option<usize>,
    gains: Vec<f32>,
    play: play::Play,
    headroom: Option<headroom::Headroom>,
    out: Vec<Timed>,
    gain: Option<usize>,
    guitar: Option<guitar::Pedals>,
    bars: Option<(usize, Vec<usize>)>,
    strike: Option<usize>,
    grain: Option<usize>,
    hit: f32,
    seed: u32,
    cut: Option<usize>,
    hp: [f32; 2],
    settings: Vec<Vec<(f32, f32)>>,
}
impl Processor for Rack {
    fn finish_overlap(&self, left: &mut [f32], right: &mut [f32]) {
        if self.headroom.is_some() {
            for (l, r) in left.iter_mut().zip(right) {
                let peak = l.abs().max(r.abs());
                // Both parts already have a ceiling. Protect only new peaks
                // above that ceiling when the two signals overlap.
                if peak > 0.99 {
                    let gain = (0.99 + 0.009 * ((peak - 0.99) / 0.009).tanh()) / peak;
                    *l *= gain;
                    *r *= gain;
                }
            }
        }
    }
    fn prepare(&mut self, sr: f32) {
        for s in &mut self.stages {
            s.processor.prepare(sr);
        }
        if let Some(g) = &mut self.guitar {
            g.prepare(sr);
        }
        self.reset();
    }
    fn set_start(&mut self, n: usize) -> bool {
        let mut any = false;
        for s in &mut self.stages {
            any |= s.processor.set_start(n);
        }
        any
    }
    fn reset(&mut self) {
        for s in &mut self.stages {
            s.reset();
        }
        self.last = None;
        self.gains.fill(0.);
        self.play.reset();
        if let Some(level) = &mut self.headroom {
            *level = headroom::Headroom::new();
        }
        self.hit = 0.;
        self.seed = 77;
        self.hp = [0.; 2];
        if let Some(g) = &mut self.guitar {
            g.reset();
        }
    }
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let mode = self.plan.selector.map_or(0, |i| ctx.choice(i)).min(self.stages.len() - 1);
        if self.last.is_none() {
            self.gains[mode] = 1.;
        }
        let retiring = self.last.filter(|&m| m != mode);
        self.last = Some(mode);
        self.play.events(ctx, retiring.is_some() && self.plan.slug != "bells-mallets");
        if let Some(g) = &mut self.guitar {
            g.before(ctx, l, r);
        }
        if let Some(i) = self.cut {
            let hz = ctx.get(i);
            if hz > 0. {
                let k = 1. - (-std::f32::consts::TAU * hz / ctx.sr).exp();
                for (ch, mem) in [&mut *l, &mut *r].into_iter().zip(&mut self.hp) {
                    for x in ch {
                        *mem += k * (*x - *mem);
                        *x -= *mem;
                    }
                }
            }
        }
        let mut input = [[0.; CHUNK]; 2];
        if self.plan.modes {
            input[0][..ctx.n].copy_from_slice(l);
            input[1][..ctx.n].copy_from_slice(r);
            l.fill(0.);
            r.fill(0.);
        }
        for (k, (stage, src)) in self.stages.iter_mut().zip(&self.plan.sources).enumerate() {
            if src.enabled.is_some_and(|i| !ctx.on(i)) || (self.guitar.is_some() && !ctx.on(22)) {
                continue;
            }
            let active = !self.plan.modes || k == mode;
            if !active && self.gains[k] == 0. {
                continue;
            }
            let settings = &mut self.settings[k];
            if active {
                for (q, &(j, rev)) in settings.iter_mut().zip(&src.routes) {
                    *q = if rev {
                        (1. - ctx.base_norm(j), -ctx.offset(j))
                    } else {
                        (ctx.base_norm(j), ctx.offset(j))
                    };
                }
            }
            if let Some((index, bars)) = &self.bars {
                for &j in bars {
                    settings[j].1 += ctx.get(*index);
                }
            }
            // The previous instrument stops receiving key and pedal changes immediately.
            // Release its voices as the fade starts, since a switch back in under 30 ms
            // can make it active again before it ever reaches the reset at zero gain.
            let events: &[ct_core::Note] = if active {
                self.play.notes()
            } else if retiring == Some(k) && src.def.kind == Kind::Instrument {
                &[ct_core::Note::AllOff]
            } else {
                &[]
            };
            if self.plan.modes {
                let [mut a, mut b] = input;
                stage.render(ctx, events, &mut a[..ctx.n], &mut b[..ctx.n], &mut self.out, |i| settings[i]);
                let delta = if active { 1. } else { -1. } / (0.030 * ctx.sr);
                for i in 0..ctx.n {
                    self.gains[k] = (self.gains[k] + delta).clamp(0., 1.);
                    l[i] += a[i] * self.gains[k];
                    r[i] += b[i] * self.gains[k];
                }
                if !active && self.gains[k] == 0. {
                    stage.reset();
                }
            } else {
                stage.render(ctx, events, l, r, &mut self.out, |i| settings[i]);
            }
        }
        if let (Some(strike), Some(grain)) = (self.strike, self.grain) {
            for e in self.play.notes() {
                if let ct_core::Note::On { vel, .. } = e {
                    self.hit = *vel;
                }
            }
            let decay = (-1. / (ctx.sr * 0.012)).exp();
            let quant = (16. - 12. * ctx.get(grain)).exp2();
            for (a, b) in l.iter_mut().zip(&mut *r) {
                self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let click = self.hit * ctx.get(strike) * (self.seed as i32 as f32 / i32::MAX as f32) * 0.16;
                self.hit *= decay;
                for x in [a, b] {
                    *x += click;
                    *x += ((*x * quant).round() / quant - *x) * ctx.get(grain);
                }
            }
        }
        if let Some(g) = &mut self.guitar {
            g.after(ctx, l, r);
        }
        if let Some(i) = self.gain {
            let mut level = ctx.ramp_db(i);
            for (a, b) in l.iter_mut().zip(&mut *r) {
                let v = level.tick();
                *a *= v;
                *b *= v;
            }
        }
        if let Some(level) = &mut self.headroom {
            level.apply(self.play.notes(), ctx.sr, l, r);
        }
    }
    fn follows_sidechain(&self, f: &dyn Fn(usize) -> f32) -> bool {
        let mode = self.plan.selector.map_or(0, |i| f(i) as usize);
        self.plan
            .sources
            .iter()
            .enumerate()
            .any(|(k, s)| s.def.sidechain && (!self.plan.modes || k == mode) && s.enabled.is_none_or(|i| f(i) >= 0.5))
    }
    fn latency_for(&self, f: &dyn Fn(usize) -> f32) -> usize {
        let m = self.plan.selector.map_or(0, |i| f(i) as usize);
        self.stages
            .iter()
            .zip(&self.plan.sources)
            .enumerate()
            .filter(|(k, (_, s))| {
                (!self.plan.modes || *k == m) && s.enabled.is_none_or(|i| f(i) >= 0.5) && (self.guitar.is_none() || f(22) >= 0.5)
            })
            .map(|(_, (stage, src))| {
                stage.processor.latency_for(&|i| {
                    let (j, rev) = src.routes[i];
                    let n = self.plan.params[j].to_norm(f(j));
                    src.def.params[i].to_plain(if rev { 1. - n } else { n })
                })
            })
            .sum()
    }
    fn tail(&self) -> f32 {
        let ts = self.stages.iter().map(|s| s.processor.tail());
        if self.guitar.is_some() {
            30.
        } else if self.plan.chain {
            ts.sum()
        } else {
            ts.fold(0., f32::max)
        }
    }
}
