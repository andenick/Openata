use ct_dsp::measure::{goertzel, white_noise};
use ct_hush::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}

/// A made-up vowel: 130 Hz harmonics with formants at 700, 1200 and 2600 Hz, and some air on top.
fn vowel(n: usize) -> Vec<f32> {
    let mut out = vec![0.0; n];
    for k in 1..90 {
        let f = 130.0 * k as f32;
        let near = |c: f32, w: f32, a: f32| a / (1.0 + ((f - c) / w).powi(2));
        let a = near(700.0, 90.0, 1.0) + near(1200.0, 110.0, 0.5) + near(2600.0, 160.0, 0.25) + near(130.0, 200.0, 0.6) + 0.004;
        out.iter_mut().enumerate().for_each(|(i, v)| *v += 0.2 * a * (std::f32::consts::TAU * f * i as f32 / SR + k as f32 * k as f32).sin());
    }
    out
}
/// A made-up ess: noise between roughly 5 and 10 kHz.
fn ess(n: usize) -> Vec<f32> {
    use ct_dsp::filter::{Svf, SvfMode};
    let mut f = [Svf::new(), Svf::new()];
    f.iter_mut().for_each(|f| {
        f.prepare(SR);
        f.set(SvfMode::Bandpass, 7000.0, 1.4, 0.0)
    });
    white_noise(n, 0.35, 5).iter().map(|v| f.iter_mut().fold(*v, |x, f| f.tick(x))).collect()
}
/// 300 ms vowel, 120 ms ess, repeated. Returns the sound and where each ess starts.
fn words() -> (Vec<f32>, Vec<usize>) {
    let (v, s) = (vowel(14_400), ess(5_760));
    let mut x = vec![];
    let mut at = vec![];
    for _ in 0..4 {
        x.extend(v.iter().enumerate().map(|(i, v)| v * ((14_400 - i) as f32 / 720.0).min(i as f32 / 720.0).min(1.0)));
        at.push(x.len());
        x.extend(s.iter().enumerate().map(|(i, v)| v * ((5_760 - i) as f32 / 480.0).min(i as f32 / 240.0).min(1.0)));
    }
    (x, at)
}
/// Level change in dB of output against delayed input over a stretch.
fn change(x: &[f32], y: &[f32], lat: usize, a: usize, b: usize) -> f32 {
    db(rms(&y[a + lat..b + lat])) - db(rms(&x[a..b]))
}

#[test]
fn esses_go_down_and_vowels_stay() {
    let (x, at) = words();
    for (mode, name) in [(0.0, "Band"), (1.0, "Above"), (2.0, "All")] {
        let mut r = rig(&[("mode", mode), ("amount", 10.0), ("width", 2.0)]);
        let lat = r.engine.latency();
        let mut y = r.mono(&x);
        y.extend([0.0; 200]);
        let s = at[1];
        let (hit, start, vow) = (change(&x, &y, lat, s + 960, s + 4_800), change(&x, &y, lat, s, s + 240), change(&x, &y, lat, s + 9_000, s + 18_000));
        println!("{name}: ess {hit:+.1} dB, its first 5 ms {start:+.1} dB, vowel {vow:+.2} dB (Amount 10)");
        assert!(hit < -7.0 && hit > -10.5 && start < -5.0 && vow.abs() < 0.1);
    }
}

#[test]
fn works_the_same_at_any_level() {
    let (x, at) = words();
    let s = at[2];
    let at_gain = |g: f32| {
        let q: Vec<f32> = x.iter().map(|v| v * db_lin(g)).collect();
        let mut r = rig(&[]);
        let lat = r.engine.latency();
        change(&q, &r.mono(&q), lat, s + 480, s + 4_800)
    };
    let (loud, soft, gone) = (at_gain(6.0), at_gain(-30.0), at_gain(-70.0));
    println!("ess change at +6 dB {loud:+.2}, 30 dB down {soft:+.2}, 70 dB down {gone:+.2} (under Ignore below)");
    assert!((loud - soft).abs() < 0.2 && gone.abs() < 0.05 && loud < -4.0);
}
fn db_lin(v: f32) -> f32 {
    10f32.powf(v / 20.0)
}

#[test]
fn look_ahead_catches_the_start() {
    let (x, at) = words();
    let run = |v: f32| {
        let mut r = rig(&[("amount", 10.0), ("mode", 2.0), ("look_ahead", v)]);
        let lat = r.engine.latency();
        change(&x, &r.mono(&x), lat, at[1], at[1] + 144)
    };
    let (with, without) = (run(1.0), run(0.0));
    println!("first 3 ms of an ess, All, Amount 10: {with:+.1} dB with look-ahead, {without:+.1} dB without");
    assert!(with < without - 3.0);
}

/// Full reduction must be Amount at the centre and leave the rest alone.
#[test]
fn depth_and_reach() {
    let x: Vec<f32> = (0..48_000).map(|i| (0..5).map(|k| [0.02, 0.02, 0.3, 0.02, 0.02][k] * (std::f32::consts::TAU * [300.0, 1500.0, 7000.0, 10_000.0, 14_000.0][k] * i as f32 / SR).sin()).sum()).collect();
    for (mode, name) in [(0.0, "Band"), (1.0, "Above"), (2.0, "All")] {
        let mut r = rig(&[("mode", mode), ("amount", 12.0)]);
        let y = r.mono(&x);
        let g: Vec<f32> = [300.0, 1500.0, 7000.0, 10_000.0, 14_000.0].map(|f| db(goertzel(&y[24_000..], f, SR) / goertzel(&x[24_000..], f, SR))).to_vec();
        println!("{name:<6} 12 dB: 300 Hz {:+.2}, 1.5 kHz {:+.2}, 7 kHz {:+.2}, 10 kHz {:+.2}, 14 kHz {:+.2}", g[0], g[1], g[2], g[3], g[4]);
        match mode as u8 {
            0 => assert!((g[2] + 12.0).abs() < 0.2 && g[0].abs() < 0.1 && g[1].abs() < 0.6),
            1 => assert!((g[4] + 12.0).abs() < 1.0 && g[0].abs() < 0.1),
            _ => assert!(g.iter().all(|g| (g + 12.0).abs() < 0.2)),
        }
    }
}

#[test]
fn nothing_changes_without_esses() {
    let mut x = vowel(48_000);
    x.iter_mut().take(960).enumerate().for_each(|(i, v)| *v *= i as f32 / 960.0);
    let mut r = rig(&[]);
    let lat = r.engine.latency();
    let y = r.mono(&x);
    assert!(y[lat..].iter().zip(&x).all(|(a, b)| a == b), "vowel passes bit for bit");
    let mut r = rig(&[("look_ahead", 0.0), ("mix", 0.0)]);
    let (w, _) = words();
    assert!(r.engine.latency() == 0 && r.mono(&w) == w, "Mix 0 passes bit for bit");
}

#[test]
fn taken_off_is_the_difference() {
    let (x, _) = words();
    let run = |v: f32| rig(&[("listen", v), ("mode", 1.0)]).mono(&x);
    let (y, off) = (run(0.0), run(2.0));
    let lat = rig(&[]).engine.latency();
    let left: Vec<f32> = (lat..x.len()).map(|i| y[i] + off[i] - x[i - lat]).collect();
    println!("output + taken off - input: {:.0} dBFS", db(peak(&left)));
    assert!(peak(&left) < 1e-6 && rms(&off) > 1e-3);
}

/// Extra views, only when a folder is given.
#[test]
fn views() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Hi-hat tamer", "Whole voice ducking"] {
            screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
        }
        let (x, _) = words();
        let mut r = rig(&[]);
        r.mono(&x);
        for (sh, name) in [(r.shared.clone(), "words"), (std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), "silent")] {
            let mut h = ct_ui::Headless::new(&PLUGIN, sh, true, 2.0);
            (0..4).for_each(|_| h.frame(vec![]));
            h.save(&screenshot_dir().join(format!("{name}.png"))).unwrap();
        }
    }
}
