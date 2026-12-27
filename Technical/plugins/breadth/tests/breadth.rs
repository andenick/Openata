use ct_breadth::PLUGIN;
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
/// What a mono sum really loses, from finished audio: average speaker power against mono power.
fn lost(l: &[f32], r: &[f32]) -> f32 {
    let mono: Vec<f32> = l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect();
    db(((rms(l).powi(2) + rms(r).powi(2)) / 2.0).sqrt()) - db(rms(&mono))
}

/// The promise: whatever the settings, the mono sum is the same sound.
#[test]
fn mono_sum_never_changes() {
    let (l, r) = music(SR, 1.5, 4);
    let mut worst = 0.0f32;
    for v in [
        vec![("width", 2.0), ("high", 2.0)],
        vec![("low", 0.0), ("spread", 1.0)],
        vec![("width", 1.7), ("spread", 0.7), ("guard", 1.0), ("most_lost", 0.5)],
    ] {
        let y = rig(&v).run(&l, &r, None, &[]);
        let d: Vec<f32> = (0..l.len()).map(|i| 0.5 * (y.0[i] + y.1[i]) - 0.5 * (l[i] + r[i])).collect();
        worst = worst.max(peak(&d));
    }
    println!("mono sum differs by at most {:.0} dBFS", db(worst));
    assert!(worst < 1e-6);
    let y = rig(&[]).run(&l, &r, None, &[]);
    assert!(y.0 == l && y.1 == r, "defaults are bit-exact");
}

/// Published loss against the loss measured on the audio itself.
#[test]
fn readings_match_the_audio() {
    let (a, b) = (white_noise(96_000, 0.3, 1), white_noise(96_000, 0.3, 2));
    let quiet: Vec<f32> = a.iter().map(|v| 0.2 * v).collect();
    let anti: Vec<f32> = a.iter().zip(&b).map(|(a, b)| -0.8 * a + 0.2 * b).collect();
    for (name, l, r, width) in [("unrelated sides", &a, &b, 1.0), ("mostly one side", &a, &quiet, 1.0), ("nearly opposite", &a, &anti, 1.0), ("unrelated, 200 %", &a, &b, 2.0), ("unrelated, 50 %", &a, &b, 0.5), ("mono", &a, &a, 2.0)] {
        let mut g = rig(&[("width", width)]);
        let y = g.run(l, r, None, &[]);
        let (told, real) = (g.shared.viz.get(3), lost(&y.0[48_000..], &y.1[48_000..]));
        println!("{name:<18} published {told:.2} dB, measured {real:.2} dB");
        assert!((told - real).abs() < 0.3);
    }
}

#[test]
fn ranges_are_separate() {
    let hz = [45.0, 90.0, 900.0, 8_000.0, 16_000.0];
    let l: Vec<f32> = (0..96_000).map(|i| hz.iter().map(|f| 0.08 * (std::f64::consts::TAU * *f as f64 * i as f64 / SR as f64).sin() as f32).sum()).collect();
    let r: Vec<f32> = l.iter().map(|v| -v).collect();
    let side = |v: &[(&str, f32)]| {
        let y = rig(v).run(&l, &r, None, &[]);
        hz.map(|f| db(goertzel(&y.0[48_000..], f, SR) / goertzel(&l[48_000..], f, SR)))
    };
    let (bass, top) = (side(&[("low", 0.0)]), side(&[("high", 2.0)]));
    println!("sides at 45, 90, 900, 8k, 16k Hz with Low 0 % at 180 Hz: {bass:+.1?} dB");
    println!("the same with High 200 % at 4 kHz: {top:+.1?} dB");
    assert!(bass[0] < -20.0 && bass[1] < -10.0 && bass[2] > -1.0 && bass[3].abs() < 0.1);
    assert!((top[4] - 6.0).abs() < 0.5 && top[1].abs() < 0.2 && top[2].abs() < 2.5);
}

#[test]
fn spread_makes_two_even_sides_from_mono() {
    let x = white_noise(144_000, 0.3, 7);
    let y = rig(&[("spread", 1.0)]).run(&x, &x, None, &[]);
    let (l, r) = (&y.0[9_600..], &y.1[9_600..]);
    let corr = l.iter().zip(r).map(|(a, b)| a * b).sum::<f32>() / (rms(l) * rms(r) * l.len() as f32);
    let (lean, loss) = (db(rms(l)) - db(rms(r)), lost(l, r));
    println!("Spread 100 % on mono noise: correlation {corr:+.2}, left against right {lean:+.2} dB, lost in mono {loss:.2} dB");
    assert!(corr < 0.2 && lean.abs() < 1.0 && loss < 3.5);
}

#[test]
fn guard_holds_the_limit() {
    let (a, b) = (white_noise(192_000, 0.3, 1), white_noise(192_000, 0.3, 2));
    for most in [1.0, 2.0, 3.0] {
        let mut g = rig(&[("width", 2.0), ("guard", 1.0), ("most_lost", most)]);
        let y = g.run(&a, &b, None, &[]);
        let real = lost(&y.0[96_000..], &y.1[96_000..]);
        let bands: Vec<f32> = (0..3).map(|k| g.shared.viz.get(k)).collect();
        println!("Guard at {most} dB: lost {real:.2} dB in all, ranges {bands:.2?} (7.0 dB without)");
        assert!(real < most + 0.3 && real > most - 0.7 && bands.iter().all(|b| *b < most + 0.8));
    }
}

/// Extra views, only when a folder is given.
#[test]
fn views() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Wide pad", "Club and phone safe"] {
            screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
        }
        let mut g = rig(&[("low_below", 50.0), ("high_above", 12_000.0), ("low", 2.0), ("high", 2.0)]);
        let (l, r) = music(SR, 1.9, 3);
        g.run(&l, &r, None, &[]);
        let mut h = ct_ui::Headless::new(&PLUGIN, g.shared.clone(), true, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join("edges.png")).unwrap();
        let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join("silent.png")).unwrap();
    }
}
