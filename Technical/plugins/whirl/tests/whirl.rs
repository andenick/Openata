use ct_dsp::measure::{alias_floor_db, tone};
use ct_dsp::meter::LoudnessMeter;
use ct_test::*;
use ct_whirl::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}
fn lufs(x: &(Vec<f32>, Vec<f32>)) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    x.0.iter().zip(&x.1).for_each(|(a, b)| m.tick(*a, *b));
    m.integrated().unwrap()
}
/// Level per 5 ms (10 below 1 kHz, whole cycles) of one tone, and its frequency offset in cents.
fn follow(y: &[f32], hz: f32) -> (Vec<f32>, Vec<f32>) {
    use std::f64::consts::{PI, TAU};
    let n = if hz < 1000.0 { 480 } else { 240 };
    let c: Vec<_> = y.chunks_exact(n).map(|c| tone(c, hz, SR)).collect();
    let level = c.iter().map(|c| c.norm() as f32).collect();
    let turns = hz as f64 * n as f64 / SR as f64;
    let cents = c
        .windows(2)
        .map(|w| {
            let d = (w[1].arg() - w[0].arg() + PI).rem_euclid(TAU) - PI;
            (1200.0 * (1.0 + d / (TAU * turns)).log2()) as f32
        })
        .collect();
    (level, cents)
}
const CLEAN: [(&str, f32); 3] = [("drive", 0.0), ("box", 0.0), ("spread", 0.0)];

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn mix_zero_nulls_with_reported_latency() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = rig(&[("mix", 0.0), ("drive", 30.0), ("speed", 2.0)]);
    let lat = g.engine.latency();
    let out = g.run(&l, &r, None, &[]);
    let err = out.0[lat..].iter().zip(&l).chain(out.1[lat..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!(" - latency {lat}, error {err:.1e}");
    assert!(err < 1e-6);
}

/// Pitch bend must be what a mouth 19 cm from the axis gives, and beaming must be deep in the highs.
#[test]
fn doppler_and_beaming_match_the_geometry() {
    let mut v = CLEAN.to_vec();
    v.extend([("speed", 2.0), ("distance", 3.0), ("tremolo", 0.0), ("balance", 1.0)]);
    let (_, mut c) = follow(&rig(&v).mono(&sine(4000.0, 0.05, SR, 3.0))[48_000..], 4000.0);
    c.sort_by(f32::total_cmp);
    let (lo, hi) = (c[c.len() / 100], c[c.len() * 99 / 100]);
    let want = 1200.0 * (1.0f32 + 405.0 / 60.0 * std::f32::consts::TAU * 0.19 / 343.0).log2();
    println!(" - bend at 405 rpm {lo:.1} .. {hi:.1} ct, geometry gives {want:.1}");
    assert!((hi - want).abs() < 4.0 && (lo + want).abs() < 4.0);
    v = CLEAN.to_vec();
    v.push(("speed", 2.0));
    for (hz, least, most) in [(100.0, 1.0, 6.0), (400.0, 3.0, 16.0), (1500.0, 7.0, 22.0), (6000.0, 15.0, 40.0)] {
        let (mut l, _) = follow(&rig(&v).mono(&sine(hz, 0.05, SR, 3.0))[48_000..], hz);
        l.sort_by(f32::total_cmp);
        // Near the crossover horn and drum cancel for an instant, so leave out the extremes.
        let (a, b) = (l[l.len() / 10], l[l.len() * 9 / 10]);
        println!(" - level swing at {hz} Hz: {:.1} dB", db(b / a));
        assert!((least..most).contains(&db(b / a)));
    }
}

#[test]
fn rotors_take_their_time() {
    let time = |from: f32, to: f32, ramp: f32| {
        let mut g = rig(&[("speed", from), ("ramp", ramp)]);
        let x = vec![0.0; 2400];
        g.mono(&x);
        let goal = [[0.0, 0.0], [48.0, 40.0], [405.0, 342.0]];
        g.shared.store_plain(0, to);
        let mut t = [0.0f32; 2];
        for k in 1..200 {
            g.mono(&x);
            for (r, t) in t.iter_mut().enumerate() {
                let (a, b) = (goal[from as usize][r], goal[to as usize][r]);
                if *t == 0.0 && ((g.shared.viz.get(r) - b) / (a - b)).abs() < 0.05 {
                    *t = 0.05 * k as f32;
                }
            }
        }
        t
    };
    let (up, down, quick) = (time(1.0, 2.0, 1.0), time(2.0, 1.0, 1.0), time(1.0, 2.0, 0.2));
    println!(" - horn up {:.2} s, down {:.2} s; drum up {:.2} s, down {:.2} s; at Ramp 0.2 {quick:.2?} s", up[0], down[0], up[1], down[1]);
    for (got, want) in [(up[0], 0.9), (down[0], 1.0), (up[1], 5.5), (down[1], 4.8), (quick[1], 1.1)] {
        assert!((got - want).abs() < 0.12 * want + 0.06, "{got} {want}");
    }
}

#[test]
fn loudness_holds() {
    let x = music(SR, 5.0, 11);
    let dry = lufs(&x);
    let mut worst = 0.0f32;
    let mut row = |name: &str, id: &str, at: &[f32], more: &[(&str, f32)]| {
        let d: Vec<f32> = at.iter().map(|&a| lufs(&rig(&[&[(id, a), ("speed", 2.0)], more].concat()).run(&x.0, &x.1, None, &[])) - dry).collect();
        println!(" - {name} {at:?}: {d:+.1?} LU");
        worst = d.iter().fold(worst, |a, v| a.max(v.abs()));
    };
    row("speed", "speed", &[1.0, 2.0], &[]);
    row("drive", "drive", &[0.0, 10.0, 20.0, 30.0], &[]);
    row("distance", "distance", &[0.35, 3.0], &[]);
    row("tremolo", "tremolo", &[0.0, 0.5], &[]);
    row("reflections", "box", &[0.0, 1.0], &[]);
    row("spread", "spread", &[0.0, 180.0], &[]);
    assert!(worst < 3.0, "{worst}");
}

#[test]
fn amp_does_not_alias() {
    // Rotors stopped, so that they add no sidebands.
    let y = rig(&[("speed", 0.0), ("drive", 24.0), ("tone", 16_000.0)]).mono(&sine(3511.0, 0.25, SR, 1.5));
    let a = alias_floor_db(&y[24_000..24_000 + 32_768], 3511.0, SR, 16_000.0);
    println!(" - loudest alias at 24 dB of drive {a:.1} dB");
    assert!(a < -60.0);
}

/// Moving controls must not click or bend the pitch wildly.
#[test]
fn moves_are_smooth() {
    let x = sine(300.0, 0.2, SR, 1.0);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let still = step(&rig(&[("speed", 2.0)]).mono(&x)[4800..]);
    for (id, v) in [("speed", 0.0), ("distance", 3.0), ("spread", 0.0), ("balance", -1.0), ("tremolo", 0.0), ("doppler", 0.0), ("box", 1.0), ("drive", 30.0)] {
        let mut g = rig(&[("speed", 2.0)]);
        g.mono(&x);
        g.set(&[(id, v)]);
        let s = step(&g.mono(&x));
        println!(" - {id}: largest step {s:.4}, steady {still:.4}");
        assert!(s < 2.2 * still, "{id}");
    }
}
#[test]
#[ignore]
fn shots() {
    for p in ["Last chorus", "Pad halo"] {
        ct_test::screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
    }
    let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
    for _ in 0..4 {
        h.frame(vec![]);
    }
    h.save(&screenshot_dir().join("whirl silent.png")).unwrap();
}
/// Processor time for three seconds of music, unaffected by what else the machine is doing.
#[test]
#[ignore]
fn cost() {
    let ns = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.0);
    let (l, r) = music(48_000.0, 3.0, 1);
    for p in std::iter::once(None).chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let mut g = Rig::new(&PLUGIN.def, 48_000.0);
        if let Some(n) = p {
            g.preset(n);
        }
        let t = ns();
        g.run(&l, &r, None, &[]);
        println!(" - {} {:.1} % of a core", p.unwrap_or("Defaults"), (ns() - t) / 3e7);
    }
}
