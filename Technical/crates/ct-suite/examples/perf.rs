//! Load of every plugin at live buffer sizes, as CSV.
//! `cargo run --release -p ct-suite --example perf > Outputs/performance/load.csv`
//!
//! `mean` is what Live's CPU meter averages; `worst` is what makes audio crackle. Both are shares
//! of the time a block lasts, on one core, at 48 kHz. `moving` is the mean with all sixteen
//! movement routes running.

use ct_core::{Engine, Kind, Movement, Shared, Source, Timed, Transport, movement::ROUTES};
use ct_test::{cpu_seconds, music, phrase};
use std::sync::Arc;

const SR: f32 = 48_000.0;

/// Mean and worst share of real time. Each block counts with its quickest of `runs` runs.
fn load(p: &'static ct_ui::Plugin, size: usize, runs: usize, moving: bool) -> (f32, f32) {
    let d = &p.def;
    let blocks = SR as usize / size;
    let mut best = vec![f32::MAX; blocks];
    let (sl, sr) = music(SR, 1.0, 1);
    let notes = if d.kind == Kind::Effect { vec![] } else { phrase(SR, 1.0) };
    let mut out = Vec::with_capacity(8192);
    for _ in 0..runs {
        let shared = Arc::new(Shared::new(d.params));
        if moving {
            let mut m = Movement::default();
            for i in 0..d.params.len().min(ROUTES) {
                m.connect(Source::Lfo((i % 3) as u8), i, 0.2);
            }
            shared.set_movement(m);
        }
        let mut e = Engine::new(d, shared);
        e.prepare(SR);
        let (mut l, mut r) = (sl.clone(), sr.clone());
        let mut t = Transport { playing: true, ..Default::default() };
        for (b, best) in best.iter_mut().enumerate() {
            let a = b * size;
            let ev: Vec<Timed> =
                notes.iter().filter(|n| (a..a + size).contains(&(n.at as usize))).map(|n| Timed { at: n.at - a as u32, note: n.note }).collect();
            out.clear();
            let side = d.sidechain.then_some((&sl[a..a + size], &sr[a..a + size]));
            let start = cpu_seconds();
            e.process(&mut l[a..a + size], &mut r[a..a + size], side, &ev, t, &mut out);
            *best = best.min((cpu_seconds() - start) as f32);
            t.beat += size as f64 / SR as f64 * t.bpm / 60.0;
        }
    }
    let k = SR / size as f32;
    let used = &best[4..];
    (used.iter().sum::<f32>() / used.len() as f32 * k, used.iter().fold(0.0f32, |a, b| a.max(*b)) * k)
}

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    println!("slug,family,mean_64_pct,worst_32_pct,worst_64_pct,worst_128_pct,moving_64_pct,latency_samples");
    for p in ct_registry::all().iter().filter(|p| only.is_empty() || only.iter().any(|o| o == p.def.slug)) {
        let (mean, w64) = load(p, 64, 5, false);
        let (w32, w128) = (load(p, 32, 4, false).1, load(p, 128, 4, false).1);
        let moving = load(p, 64, 2, true).0;
        let mut e = Engine::new(&p.def, Arc::new(Shared::new(p.def.params)));
        e.prepare(SR);
        println!(
            "{},{},{:.2},{:.1},{:.1},{:.1},{:.2},{}",
            p.def.slug, p.def.family.name(), mean * 100.0, w32 * 100.0, w64 * 100.0, w128 * 100.0, moving * 100.0, e.latency()
        );
    }
}
