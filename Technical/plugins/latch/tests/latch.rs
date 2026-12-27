use ct_latch::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("lookahead", 0.0)]).set(v);
    rig
}
fn amp(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

#[test]
fn transparent_until_threshold_is_raised() {
    let (l, r) = music(SR, 1.0, 4);
    for look in [0.0, 1.0, 10.0] {
        let mut g = rig(&[("lookahead", look)]);
        let lat = g.engine.latency();
        let y = g.run(&l, &r, None, &[]);
        let e = (lat..l.len()).map(|i| (y.0[i] - l[i - lat]).abs()).fold(0.0f32, f32::max);
        println!("look ahead {look} ms, latency {lat}: error {e:.1e}");
        assert_eq!(lat, (look * 48.0) as usize);
        assert!(e < 1e-6);
    }
}

/// A tone that rises and falls by 1 dB a second in level: where does the gate change its mind?
#[test]
fn opens_and_closes_at_the_stated_levels() {
    let n = (SR * 8.0) as usize;
    let level = |i: usize| if i < n / 2 { -40.0 + 5.0 * i as f32 / SR } else { -20.0 - 5.0 * (i - n / 2) as f32 / SR };
    let x: Vec<f32> = sine(1000.0, 1.0, SR, 8.0).iter().enumerate().map(|(i, v)| v * amp(level(i))).collect();
    let y = rig(&[("threshold", -30.0), ("hysteresis", 6.0), ("hold", 0.0), ("range", 80.0), ("attack", 0.05), ("release", 5.0)]).mono(&x);
    let loud: Vec<bool> = y.chunks(48).zip(x.chunks(48)).map(|(y, x)| peak(y) > 0.5 * peak(x)).collect();
    let up = level(loud.iter().position(|v| *v).unwrap() * 48);
    let down = level(loud.iter().rposition(|v| *v).unwrap() * 48);
    println!("opens at {up:.2} dB, closes at {down:.2} dB, want -30 and -36");
    assert!((up + 30.0).abs() < 0.1 && (down + 36.0).abs() < 0.2);
}

/// Gain is read from a constant signal, sample by sample.
#[test]
fn times_and_range_are_exact() {
    let (a, b) = (12_000, 24_000);
    let x: Vec<f32> = (0..72_000).map(|i| if (a..b).contains(&i) { 0.5 } else { 0.001 }).collect();
    let y = rig(&[("threshold", -20.0), ("range", 30.0), ("attack", 5.0), ("hold", 100.0), ("release", 200.0)]).mono(&x);
    let g: Vec<f32> = y.iter().zip(&x).map(|(y, x)| db(y / x)).collect();
    let ms = |n: usize| n as f32 / 48.0;
    let opened = ms(g[a..].iter().position(|v| *v > -0.001).unwrap());
    let started = ms(g[b..].iter().position(|v| *v < -0.05).unwrap());
    let shut = ms(g[b..].iter().position(|v| *v < -29.99).unwrap());
    println!("opens in {opened:.2} ms; starts closing after {started:.1} ms; closed {:.1} ms later at {:.2} dB", shut - started, g[71_000]);
    assert!((opened - 5.0).abs() < 0.2);
    // The detector looks back over 6 to 12 ms.
    assert!(started > 100.0 && started < 113.0);
    assert!((shut - started - 200.0).abs() < 2.0);
    assert!((g[71_000] + 30.0).abs() < 0.01);
}

#[test]
fn hysteresis_stops_flutter() {
    // A ringing note whose level wobbles by 3 dB, five times a second, around the threshold.
    let x: Vec<f32> = sine(110.0, 1.0, SR, 3.0)
        .iter()
        .enumerate()
        .map(|(i, v)| v * amp(-30.0 + 1.5 * (std::f32::consts::TAU * 5.0 * i as f32 / SR).sin()))
        .collect();
    let openings = |h: f32| {
        let y = rig(&[("threshold", -30.0), ("hysteresis", h), ("hold", 0.0), ("attack", 0.5), ("release", 10.0), ("range", 60.0)]).mono(&x);
        let on: Vec<bool> = y.chunks(960).map(|c| peak(c) > amp(-40.0)).collect();
        on.windows(2).filter(|w| w[1] && !w[0]).count() + on[0] as usize
    };
    let (without, with) = (openings(0.0), openings(4.0));
    println!("{without} openings without hysteresis, {with} with 4 dB");
    assert!(without >= 10 && with == 1);
}

/// Energy of the first 3 ms of a hit that comes through, against the hit itself.
#[test]
fn look_ahead_keeps_the_edge() {
    let mut x = vec![0.0; 24_000];
    x.extend((0..12_000).map(|i| (i as f32 * 0.9).sin() * (-(i as f32) / 1500.0).exp() * 0.7));
    let kept = |look: f32| {
        let mut g = rig(&[("threshold", -20.0), ("attack", 2.0), ("lookahead", look), ("range", 80.0)]);
        let lat = g.engine.latency();
        let y = g.mono(&x);
        db(rms(&y[24_000 + lat..24_144 + lat])) - db(rms(&x[24_000..24_144]))
    };
    let (none, two) = (kept(0.0), kept(2.0));
    println!("2 ms attack: first 3 ms lose {none:.1} dB without look ahead, {two:.2} dB with 2 ms");
    assert!(none < -2.0 && two > -0.1);
}

#[test]
fn key_filter_ignores_the_wrong_drum() {
    let (kick, hat) = (sine(60.0, 0.7, SR, 1.0), sine(7000.0, 0.4, SR, 1.0));
    let gain = |x: &[f32]| {
        let y = rig(&[("threshold", -24.0), ("range", 60.0), ("key_high_cut", 150.0)]).mono(x);
        db(rms(&y[24_000..])) - db(rms(&x[24_000..]))
    };
    let (k, t) = (gain(&kick), gain(&hat));
    println!("60 Hz passes at {k:.2} dB, 7 kHz at {t:.1} dB");
    assert!(k > -0.01 && t < -59.0);
}

/// Expander: every dB under the threshold costs `ratio - 1` dB more.
#[test]
fn expander_slope() {
    for (level, want) in [(-35.0, -5.0), (-38.0, -8.0), (-60.0, -20.0)] {
        let x = sine(1000.0, amp(level), SR, 1.0);
        let y = rig(&[("threshold", -30.0), ("ratio", 2.0), ("range", 20.0)]).mono(&x);
        let g = db(rms(&y[36_000..])) - db(rms(&x[36_000..]));
        println!("{level} dB in: {g:.2} dB, want {want}");
        assert!((g - want).abs() < 0.1);
    }
}

#[test]
fn sidechain_opens_it_and_missing_falls_back() {
    let pad = sine(300.0, 0.02, SR, 1.0);
    let hit = sine(100.0, 0.7, SR, 1.0);
    let still = vec![0.0; hit.len()];
    let v = [("threshold", -20.0), ("range", 50.0), ("key", 1.0)];
    let g = |x: &[f32], y: Vec<f32>| db(rms(&y[36_000..])) - db(rms(&x[36_000..]));
    let on = g(&pad, rig(&v).run(&pad, &pad, Some((&hit, &hit)), &[]).0);
    let shut = g(&hit, rig(&v).run(&hit, &hit, Some((&still, &still)), &[]).0);
    let mut alone = rig(&v);
    let own = g(&hit, alone.mono(&hit));
    println!("quiet pad with a loud key {on:.2} dB; loud input with a silent key {shut:.1} dB; no key connected {own:.2} dB");
    assert!(on > -0.01 && (shut + 50.0).abs() < 0.1 && own > -0.01);
    assert_eq!(alone.shared.viz.get(6), 2.0);
}

#[test]
fn level_meters_find_the_gap() {
    // Hits at -8 dB over bleed at -45 dB.
    let hits = sine(200.0, 1.0, SR, 8.0);
    let x: Vec<f32> = hits.iter().enumerate().map(|(i, v)| v * if i % 24_000 < 6_000 { amp(-8.0) } else { amp(-45.0) }).collect();
    let mut g = rig(&[]);
    g.mono(&x);
    let (q, l) = (g.shared.viz.get(3), g.shared.viz.get(4));
    println!("quiet {q:.1} dB, loud {l:.1} dB, true values -45 and -8");
    assert!((q + 45.0).abs() < 3.0 && (l + 8.0).abs() < 4.0);
}

#[test]
fn moving_controls_do_not_click() {
    let x = sine(200.0, 0.4, SR, 1.0);
    let rough = |y: &[f32]| y[9_600..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let still = rough(&x);
    for id in ["threshold", "range", "listen", "key_low_cut", "lookahead"] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("threshold", -4.0), ("attack", 5.0), ("release", 60.0), ("range", 20.0)]);
        let i = rig.shared.index_of(id).unwrap();
        let mut y = vec![];
        for (k, b) in x.chunks(480).enumerate() {
            rig.shared.store_norm(i, if k / 25 % 2 == 0 { 0.1 } else { 1.0 });
            y.extend(rig.mono(b));
        }
        let ratio = rough(&y) / still;
        println!("{id}: {ratio:.1} times the still tone");
        assert!(ratio < 8.0, "{id} clicks");
    }
}

/// More views for people working on the picture: `CT_SCREENSHOTS=dir cargo test -- --ignored views`.
#[test]
#[ignore]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("latch_{}.png", p.name.replace(' ', "_")));
    }
}
