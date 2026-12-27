use ct_test::*;
use ct_tide::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in PLUGIN.def.presets {
            screenshot(&PLUGIN, Some(p.name), true, &format!("tide_{}.png", p.name.replace(' ', "_")));
        }
    }
}

const BASE: &[(&str, f32)] = &[("beat", 9.0), ("depth", 1.0), ("pan", 0.0), ("keep_loudness", 0.0)];
fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(BASE).set(v);
    r
}
/// Level of every 5 ms, in dB.
fn levels(x: &[f32]) -> Vec<f32> {
    x.chunks(240).map(|c| db(rms(c))).collect()
}

#[test]
fn depth_zero_is_a_wire() {
    let (l, r) = music(SR, 1.0, 4);
    let out = rig(&[("depth", 0.0), ("pan", 0.7), ("harmonic", 0.6), ("keep_loudness", 1.0)]).run(&l, &r, None, &[]);
    let e = out.0.iter().zip(&l).chain(out.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("null error {e:.1e}");
    assert!(e < 1e-6);
}

/// Constant input shows the gain itself: the top on every eighth, 6 dB down half way at depth 50 %.
#[test]
fn depth_and_timing_are_exact() {
    let x = vec![0.5; 96_000];
    let y = rig(&[("depth", 0.5)]).mono(&x);
    let tops: Vec<usize> = (1..y.len() - 1).filter(|&i| i > 6000 && y[i] >= y[i - 1] && y[i] > y[i + 1] && y[i] > 0.4).collect();
    let late = tops.iter().map(|&i| i as f32 - (i as f32 / 12_000.0).round() * 12_000.0).fold(0.0f32, |a, d| a.max(d.abs()));
    let floor = y[6000..].iter().fold(1.0f32, |a, v| a.min(*v));
    println!("{} tops, at most {:.2} ms from the eighths; trough {:.2} dB", tops.len(), late / 48.0, db(floor / 0.5));
    assert!(tops.len() == 7 && late < 96.0);
    assert!((db(floor / 0.5) + 6.02).abs() < 0.05);
}

#[test]
fn locked_swings_repeat_exactly() {
    let (one, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = one.iter().chain(&one).copied().collect();
    let render = |beat: f64| {
        let mut r = rig(&[("beat", 18.0), ("shape", 0.5), ("pan", 1.0), ("harmonic", 0.4), ("drift", 1.0)]);
        r.transport.beat = beat;
        r.mono(&x)
    };
    let (a, b) = (render(0.0), render(800.0));
    let d = db(a[1000..].iter().zip(&b[1000..]).fold(0.0f32, |m, (x, y)| m.max((x - y).abs())));
    let bars = db(a[48_000..96_000].iter().zip(&a[144_000..]).fold(0.0f32, |m, (x, y)| m.max((x - y).abs())));
    println!("bar 1 against bar 201 {d:.0} dB, against bar 2 {bars:.0} dB");
    assert!(d < -100.0 && bars < -90.0);
}

/// Correlated input, full pan: the power of both sides together must hold still.
#[test]
fn auto_pan_keeps_power() {
    let x = sine(1000.0, 0.3, SR, 2.0);
    let (l, r) = rig(&[("pan", 1.0), ("beat", 12.0)]).run(&x, &x, None, &[]);
    let p: Vec<f32> = l.chunks(480).zip(r.chunks(480)).skip(10).map(|(a, b)| db((rms(a).powi(2) + rms(b).powi(2)).sqrt())).collect();
    let (lo, hi) = p.iter().fold((0.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    let sides: Vec<f32> = l.chunks(480).zip(r.chunks(480)).skip(10).map(|(a, b)| db(rms(a)) - db(rms(b))).collect();
    let swing = sides.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    println!("total power moves {:.2} dB while the sides differ by up to {swing:.0} dB", hi - lo);
    assert!(hi - lo < 0.2 && swing > 20.0);
}

#[test]
fn harmonic_swaps_lows_and_highs() {
    let run = |hz: f32, h: f32| levels(&rig(&[("harmonic", h), ("beat", 15.0), ("depth", 0.8)]).mono(&sine(hz, 0.3, SR, 2.0)));
    let (low, high) = (run(110.0, 1.0), run(4400.0, 1.0));
    // Middle of the swing (beat 1 of a half note) against its start.
    let (at0, at1) = (200, 300);
    println!("on the beat 110 Hz is {:+.1} dB and 4.4 kHz {:+.1} dB against half a swing later", low[at0] - low[at1], high[at0] - high[at1]);
    assert!(low[at0] - low[at1] > 10.0 && high[at0] - high[at1] < -10.0);
    // A tone at the split stays much steadier than under plain tremolo.
    let range = |v: &[f32]| v[20..].iter().fold(-99.0f32, |a, b| a.max(*b)) - v[20..].iter().fold(99.0f32, |a, b| a.min(*b));
    let (plain, harmonic) = (range(&run(700.0, 0.0)), range(&run(700.0, 1.0)));
    println!("a 700 Hz tone moves {plain:.1} dB plain and {harmonic:.1} dB harmonic");
    assert!(harmonic < 0.4 * plain);
}

/// Loudness over whole swings, pink-like music, for several depths and shapes.
#[test]
fn keeps_loudness() {
    let x: Vec<f32> = sine(440.0, 0.2, SR, 2.0);
    let level = |v: &[(&str, f32)]| {
        let (l, r) = rig(&[("keep_loudness", 1.0)]).set(v).run(&x, &x, None, &[]);
        db((0.5 * (rms(&l).powi(2) + rms(&r).powi(2))).sqrt())
    };
    let still = level(&[("depth", 0.0)]);
    let mut worst = 0.0f32;
    for v in [[0.5, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.5, 0.9], [0.8, 0.3, -0.4]] {
        let d = level(&[("depth", v[0]), ("pan", v[1]), ("shape", v[2])]) - still;
        println!("depth {} pan {} shape {}: {d:+.2} dB", v[0], v[1], v[2]);
        worst = worst.max(d.abs());
    }
    assert!(worst < 0.5);
}

#[test]
fn hard_chop_does_not_tick() {
    let x = sine(110.0, 0.5, SR, 2.0);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let y = rig(&[("shape", 1.0)]).mono(&x);
    let ratio = step(&y) / step(&x);
    println!("largest step {ratio:.2} times the tone's own");
    assert!(ratio < 2.5);
}

/// Loud playing pushes through when Touch is negative, and swings more when it is positive.
#[test]
fn touch_follows_playing() {
    let range = |amp: f32, touch: f32| {
        let v = levels(&rig(&[("touch", touch), ("depth", 0.8), ("beat", 12.0)]).mono(&sine(440.0, amp, SR, 2.0)));
        v[100..].iter().fold(-99.0f32, |a, b| a.max(*b)) - v[100..].iter().fold(99.0f32, |a, b| a.min(*b))
    };
    let got = [range(0.5, 1.0), range(0.01, 1.0), range(0.5, -1.0), range(0.01, -1.0)];
    println!("swing in dB: right loud {:.1}, quiet {:.1}; left loud {:.1}, quiet {:.1}", got[0], got[1], got[2], got[3]);
    assert!(got[0] > 12.0 && got[1] < 1.0 && got[2] < 1.0 && got[3] > 12.0);
}
