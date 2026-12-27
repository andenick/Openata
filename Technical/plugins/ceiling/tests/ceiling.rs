use ct_ceiling::PLUGIN;
use ct_dsp::measure::{goertzel, white_noise};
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

/// Independent true-peak meter: 23 points per sample from a 96-tap Kaiser sinc (beta 9). Shares no
/// code with the limiter, whose own detector uses other points.
fn true_peak(x: &[f32]) -> f32 {
    const T: usize = 96;
    const P: usize = 23;
    let bessel = |x: f64| (1..30).fold((1.0f64, 1.0f64), |(s, t), k| { let t = t * (x / 2.0 / k as f64).powi(2); (s + t, t) }).0;
    let table: Vec<Vec<f32>> = (0..P)
        .map(|p| {
            let w: Vec<f64> = (0..T)
                .map(|i| {
                    let d = i as f64 - (T / 2) as f64 + 1.0 - p as f64 / P as f64;
                    let s = if d.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * d).sin() / (std::f64::consts::PI * d) };
                    s * bessel(9.0 * (1.0 - (d / (T / 2) as f64).powi(2)).max(0.0).sqrt()) / bessel(9.0)
                })
                .collect();
            w.iter().map(|v| *v as f32).collect()
        })
        .collect();
    // Only places near a high sample can hold the peak.
    let top = peak(x);
    let mut m = top;
    for i in 0..x.len() - T {
        if x[i + T / 2 - 1].abs().max(x[i + T / 2].abs()) > 0.5 * top {
            for t in &table {
                m = m.max(t.iter().zip(&x[i..i + T]).map(|(a, b)| a * b).sum::<f32>().abs());
            }
        }
    }
    db(m)
}

/// The promise. Signals chosen to have peaks between samples, or to provoke gain changes that make
/// new ones; every one 12 dB or more into the ceiling.
#[test]
fn true_peak_ceiling_holds() {
    let n = 48_000;
    let quarter: Vec<f32> = (0..n).map(|i| if (i / 2) % 2 == 0 { 0.7 } else { -0.7 }).collect();
    let square: Vec<f32> = (0..n).map(|i| if (i * 997 / 24_000) % 2 == 0 { 1.0 } else { -1.0 }).collect();
    let noise: Vec<f32> = white_noise(n, 4.0, 3).iter().map(|v| v.clamp(-1.0, 1.0)).collect();
    let mut bursts = sine(11_025.0, 1.0, SR, 1.0);
    bursts.iter_mut().enumerate().for_each(|(i, v)| *v *= if (i / 480) % 3 == 0 { 1.0 } else { 0.05 });
    let mut spikes = white_noise(n, 0.05, 9);
    (0..n).step_by(701).for_each(|i| spikes[i] = if i % 2 == 0 { 1.0 } else { -1.0 });
    let sweep: Vec<f32> = (0..n).map(|i| (std::f64::consts::TAU * (20.0 * (i as f64 / SR as f64) + 11_900.0 * (i as f64 / SR as f64).powi(2))).sin() as f32).collect();
    let drums = music(SR, 1.0, 5).0;
    let mut worst = (-99.0f32, String::new());
    for (name, x) in [("fs/4 at 45 degrees", quarter), ("square", square), ("clipped noise", noise), ("11 kHz bursts", bursts), ("spikes", spikes), ("sweep to 24 kHz", sweep), ("music", drums)] {
        let mut line = format!("{name:<20}");
        for (set, v) in [
            ("default", vec![]),
            ("fast", vec![("release", 5.0), ("smooth", 0.0), ("clip", 0.0)]),
            ("clip", vec![("release", 5.0), ("clip", 1.0), ("link", 0.0)]),
        ] {
            let mut r = rig(&v);
            r.set(&[("drive", 18.0), ("ceiling", -1.0)]);
            let y = r.mono(&x);
            let over = true_peak(&y) + 1.0;
            line += &format!("  {set} {over:+.3}");
            if over > worst.0 {
                worst = (over, format!("{name}, {set}"));
            }
        }
        println!("{line} dB over");
    }
    println!("worst overshoot {:+.3} dB ({})", worst.0, worst.1);
    assert!(worst.0 < 0.05, "{worst:?}");
}

#[test]
fn holds_at_other_rates() {
    for sr in [44_100.0, 96_000.0] {
        let n = sr as usize / 2;
        let x: Vec<f32> = white_noise(n, 4.0, 3).iter().map(|v| v.clamp(-1.0, 1.0)).collect();
        let mut r = Rig::new(&PLUGIN.def, sr);
        r.set(&[("drive", 12.0), ("release", 10.0)]);
        let over = true_peak(&r.mono(&x)) + 1.0;
        println!("clipped noise at {sr} Hz: {over:+.3} dB over");
        assert!(over < 0.05);
    }
}

#[test]
fn untouched_below_the_ceiling() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = rig(&[("drive", 0.0), ("smooth", 1.0), ("clip", 1.0)]);
    let lat = g.engine.latency();
    let y = g.run(&l, &r, None, &[]);
    assert!(y.0[lat..].iter().zip(&l).chain(y.1[lat..].iter().zip(&r)).all(|(a, b)| a == b));
}

/// Two steady tones into limiting: what appears that was not there.
#[test]
fn bass_stays_clean() {
    let x = sine(50.0, 0.9, SR, 3.0);
    let thd = |v: &[(&str, f32)]| {
        let mut r = rig(v);
        r.set(&[("drive", 7.0)]);
        let y = r.mono(&x);
        let y = &y[96_000..];
        db((2..20).map(|k| goertzel(y, 50.0 * k as f32, SR).powi(2)).sum::<f32>().sqrt() / goertzel(y, 50.0, SR))
    };
    let (default, fast, smooth, clip) = (thd(&[]), thd(&[("release", 5.0), ("smooth", 0.0), ("clip", 0.0)]), thd(&[("release", 200.0), ("smooth", 1.0), ("clip", 0.0)]), thd(&[("clip", 1.0)]));
    println!("50 Hz, 7 dB into limiting: distortion {default:.0} dB at defaults, {fast:.0} fast, {smooth:.0} smooth, {clip:.0} all clipped");
    assert!(smooth < -50.0 && default < -20.0);
}

#[test]
fn link_moves_both_sides_or_one() {
    let hot = sine(1000.0, 0.9, SR, 1.0);
    let quiet = sine(400.0, 0.1, SR, 1.0);
    let moved = |link: f32| {
        let mut r = rig(&[("drive", 12.0), ("link", link), ("smooth", 0.0), ("clip", 0.0)]);
        let y = r.run(&hot, &quiet, None, &[]);
        db(rms(&y.1[24_000..])) - db(rms(&quiet[24_000..])) - 12.0
    };
    let (own, both) = (moved(0.0), moved(1.0));
    println!("quiet side while the other limits by 12 dB: {own:+.2} dB unlinked, {both:+.2} dB linked");
    assert!(own.abs() < 0.05 && both < -11.0);
}

/// Following the helper twice must land on the target.
#[test]
fn helper_reaches_the_target() {
    let (l, r) = music(SR, 4.0, 5);
    let mut drive = 0.0;
    for step in 0..3 {
        let mut g = rig(&[("drive", drive), ("target", -12.0)]);
        g.run(&l, &r, None, &[]);
        let (loud, more) = (g.shared.viz.get(2), g.shared.viz.get(4));
        println!("step {step}: Drive {drive:.1} dB gives {loud:.2} LUFS, helper says {more:+.2} dB");
        if step == 2 {
            assert!((loud + 12.0).abs() < 0.5, "{loud}");
        }
        drive = (drive + more).clamp(0.0, 24.0);
    }
}

/// Extra views, only when a folder is given.
#[test]
fn views() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Club master", "Safety net", "Flattened"] {
            screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
        }
        let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join("silent.png")).unwrap();
    }
}
