use ct_dsp::measure::{alias_floor_db, goertzel, tone};
use ct_dsp::meter::LoudnessMeter;
use ct_reel::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
/// Still and silent, so that single properties can be measured.
const STILL: [(&str, f32); 4] = [("wow", 0.0), ("flutter", 0.0), ("hiss", -90.0), ("azimuth", 0.0)];

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&STILL).set(v);
    r
}
fn lufs(x: &(Vec<f32>, Vec<f32>)) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    x.0.iter().zip(&x.1).for_each(|(a, b)| m.tick(*a, *b));
    m.integrated().unwrap()
}
/// Pitch error of a 1 kHz tone over time, in cents.
fn demodulate(y: &[f32]) -> Vec<f32> {
    let hop = 480;
    let ph: Vec<f64> = y
        .chunks_exact(hop)
        .enumerate()
        .map(|(k, c)| tone(c, 1000.0, SR).arg() - (k * hop) as f64 * 0.0)
        .collect();
    ph.windows(2)
        .map(|w| {
            // 480 samples hold ten whole periods, so a steady tone keeps its phase.
            let d = (w[1] - w[0] + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            (1200.0 * (1.0 + d / (std::f64::consts::TAU * 10.0)).log2()) as f32
        })
        .collect()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn mix_zero_nulls_with_reported_latency() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = Rig::new(&PLUGIN.def, SR);
    g.set(&[("mix", 0.0), ("wow", 30.0)]);
    let lat = g.engine.latency();
    let out = g.run(&l, &r, None, &[]);
    let err = out.0[lat..].iter().zip(&l).chain(out.1[lat..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!(" - latency {lat} samples, null error {err:.1e}");
    assert!(err < 1e-6);
}

/// The wet path must arrive when the host is told it does.
#[test]
fn wet_path_is_as_late_as_reported() {
    let mut x = vec![0.0; 9600];
    x[1000] = 0.25;
    let mut g = rig(&[("drive", 0.0), ("bump", 0.0), ("speed", 0.0)]);
    let lat = g.engine.latency();
    let y = g.mono(&x);
    let at = (0..y.len()).max_by(|&a, &b| y[a].abs().total_cmp(&y[b].abs())).unwrap();
    println!(" - impulse arrives {} samples after the input, reported {lat}", at - 1000);
    assert!((at as i32 - 1000 - lat as i32).abs() <= 1);
}

#[test]
fn wow_and_flutter_reach_the_stated_cents() {
    let x = sine(1000.0, 0.2, SR, 6.0);
    for (id, set) in [("wow", 10.0), ("wow", 40.0), ("flutter", 10.0)] {
        let y = rig(&[(id, set), ("drive", -6.0), ("wow_rate", 0.7), ("flutter_rate", 6.0)]).mono(&x);
        let mut c: Vec<f32> = demodulate(&y[48_000..]).iter().map(|v| v.abs()).collect();
        c.sort_by(f32::total_cmp);
        let max = c[c.len() * 99 / 100];
        println!(" - {id} {set} ct: measured {max:.1} ct");
        assert!((max / set - 0.95).abs() < 0.2, "{id}: {max}");
    }
}

/// No drift: after ten seconds of heavy wow the average pitch is still right.
#[test]
fn average_pitch_is_exact() {
    let x = sine(1000.0, 0.2, SR, 9.0);
    let c = demodulate(&rig(&[("wow", 30.0), ("wow_rate", 1.0)]).mono(&x)[96_000..]);
    let mean = c[..600].iter().sum::<f32>() / 600.0;
    println!(" - mean pitch error {mean:+.3} ct with 30 ct of wow");
    assert!(mean.abs() < 0.5);
}

/// Treble loss follows exp(-kd) sinc(kg/2). Compare speeds at 10 kHz, relative to 1 kHz.
#[test]
fn slower_tape_loses_treble_by_the_formula() {
    let expect = |ips: f32, hz: f32| {
        let k = std::f32::consts::TAU * hz / (ips * 25_400.0);
        20.0 * ((-k * 0.5).exp() * (2.0 * k).sin() / (2.0 * k)).log10()
    };
    for (k, ips) in [30.0, 15.0, 7.5, 3.75].into_iter().enumerate() {
        let g = |hz: f32| {
            let x = sine(hz, 0.004, SR, 0.6);
            let y = rig(&[("speed", k as f32), ("bump", 0.0), ("drive", -12.0)]).mono(&x);
            db(goertzel(&y[9600..], hz, SR) / 0.004)
        };
        let got = g(10_000.0) - g(1000.0);
        let want = expect(ips, 10_000.0) - expect(ips, 1000.0);
        println!(" - {ips} ips: 10 kHz is {got:.1} dB against 1 kHz, formula {want:.1}");
        assert!((got - want).abs() < 1.0);
    }
}

#[test]
fn head_bump_is_where_it_says() {
    let g = |bump: f32, hz: f32| {
        let y = rig(&[("bump", bump), ("drive", -12.0)]).mono(&sine(hz, 0.01, SR, 1.5));
        db(goertzel(&y[24_000..], hz, SR))
    };
    let lift = g(1.0, 60.0) - g(0.0, 60.0);
    println!(" - lift at 60 Hz, 15 ips: {lift:.2} dB");
    assert!((lift - 3.1).abs() < 0.4);
}

#[test]
fn drive_changes_tone_not_loudness() {
    let x = music(SR, 2.0, 4);
    let l: Vec<f32> = [-12.0, -4.0, 4.0, 12.0, 24.0].iter().map(|&d| lufs(&rig(&[("drive", d)]).run(&x.0, &x.1, None, &[])) - lufs(&x)).collect();
    println!(" - loudness change at -12/-4/4/12/24 dB: {l:.2?} LU");
    let (lo, hi) = l.iter().fold((9.0f32, -9.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(hi - lo < 2.0 && lo > -2.0 && hi < 2.0);
    let third = |d: f32| {
        let y = rig(&[("drive", d)]).mono(&sine(300.0, 0.25, SR, 0.8));
        db(goertzel(&y[14_400..], 900.0, SR) / goertzel(&y[14_400..], 300.0, SR))
    };
    let t = [-12.0, 0.0, 12.0, 24.0].map(third);
    println!(" - third harmonic at -12/0/12/24 dB: {t:.1?} dB");
    assert!(t.windows(2).all(|w| w[1] > w[0]));
}

/// Slow tape saturates treble first: the reason it tames esses.
#[test]
fn treble_saturates_before_bass_on_slow_tape() {
    let squash = |hz: f32| {
        let g = |a: f32| {
            let y = rig(&[("speed", 3.0), ("drive", 6.0)]).mono(&sine(hz, a, SR, 0.5));
            db(goertzel(&y[9600..], hz, SR) / a)
        };
        g(0.05) - g(0.5)
    };
    let (lo, hi) = (squash(400.0), squash(6000.0));
    println!(" - compression over 20 dB: {lo:.1} dB at 400 Hz, {hi:.1} dB at 6 kHz");
    assert!(hi > lo + 3.0);
}

#[test]
fn alias_floor_and_hiss_level() {
    let a = [4.0, 12.0, 24.0].map(|d| {
        let y = rig(&[("drive", d)]).mono(&sine(5003.3, 0.5, SR, 1.5));
        alias_floor_db(&y[24_000..24_000 + 32_768], 5003.3, SR, 20_000.0)
    });
    let y = rig(&[("hiss", -50.0)]).mono(&vec![0.0; 96_000]);
    let n = db(rms(&y[48_000..]));
    println!(" - loudest alias at 4/12/24 dB drive {a:.1?} dB; hiss set to -50 dB measures {n:.1} dBFS RMS");
    assert!(a[0] < -60.0 && (n + 50.0).abs() < 1.5);
}

#[test]
fn changing_speed_does_not_click() {
    let x = sine(200.0, 0.3, SR, 1.0);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let still = step(&rig(&[]).mono(&x)[24_000..]);
    let mut g = rig(&[]);
    g.mono(&x);
    g.shared.store_plain(1, 4.0);
    g.shared.store_plain(8, 1.0);
    let s = step(&g.mono(&x));
    println!(" - largest step {s:.4}, steady {still:.4}");
    assert!(s < 1.6 * still);
}
#[test]
#[ignore]
fn shots() {
    for p in ["Portable cassette", "Lost in the attic"] {
        ct_test::screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
    }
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
