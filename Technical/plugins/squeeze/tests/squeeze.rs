use ct_dsp::measure::{alias_floor_db, thd};
use ct_squeeze::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn movement_does_not_keep_restarting_level_match() {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("threshold", -35.0), ("ratio", 8.0), ("release", 30.0)]);
    let param = r.shared.index_of("threshold").unwrap();
    let mut motion = ct_core::Movement::default();
    motion.lfo[0].sync = false;
    motion.lfo[0].hz = 1.0;
    assert!(motion.connect(ct_core::Source::Lfo(0), param, 0.17));
    r.shared.set_movement(motion);
    let x = sine(700.0, 0.08, SR, 10.0);
    let mut trim = vec![];
    for (k, part) in x.chunks(2400).enumerate() {
        r.mono(part);
        if k >= 160 {
            trim.push(r.shared.viz.get(3));
        }
    }
    let (lo, hi) = trim.iter().fold((f32::MAX, f32::MIN), |(a,b), v| (a.min(*v), b.max(*v)));
    assert!(hi - lo < 1.0, "automatic gain chased a 1 Hz route: {lo} to {hi} dB");
    // A deliberate change still has to settle within a few seconds.
    r.shared.set_movement(ct_core::Movement::default());
    r.set(&[("threshold", -18.0)]);
    r.mono(&x[..96_000]);
    let changed = r.shared.viz.get(3);
    assert!((changed - hi).abs() > 5.0, "real edit left the gain at {changed} dB");
}

/// Exact mode: no filter on the detector, no level match, clean.
fn exact(v: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("low_cut", 20.0), ("level_match", 0.0), ("character", 0.0), ("knee", 6.0)]).set(v);
    rig
}

#[test]
fn static_curve_is_exact() {
    let mut worst = 0.0f32;
    for (level, want) in [(-40.0f32, 0.0f32), (-23.0, 0.0), (-20.0, -0.75 * 6.0 / 8.0), (-17.0, -2.25), (-2.0, -13.5)] {
        let x = sine(1000.0, 10f32.powf(level / 20.0), SR, 1.5);
        let y = exact(&[("threshold", -20.0), ("ratio", 4.0), ("attack", 1.0), ("release", 1000.0)]).mono(&x);
        let got = db(rms(&y[48_000..])) - db(rms(&x[48_000..]));
        println!("{level} dB in: {got:.3} dB, want {want:.3}");
        worst = worst.max((got - want).abs());
    }
    println!("largest curve error {worst:.3} dB");
    assert!(worst < 0.1);
}

/// Gain in dB for a level step made of a constant signal, which shows the gain sample by sample.
fn steps(rig: &mut Rig, loud: f32) -> (Vec<f32>, usize, usize) {
    let lat = rig.engine.latency();
    let (a, b) = (24_000, 24_000 + (loud * SR) as usize);
    let x: Vec<f32> = (0..b + 144_000).map(|i| if i >= a && i < b { 0.5 } else { 0.01 }).collect();
    let y = rig.mono(&x);
    let g = (lat..x.len()).map(|i| db(y[i].abs()) - db(x[i - lat])).collect();
    (g, a, b)
}
/// Milliseconds to 63 % of the way.
fn time_to(g: &[f32], from: f32, to: f32) -> f32 {
    let goal = from + 0.632 * (to - from);
    g.iter().position(|v| (v - from).abs() >= (goal - from).abs()).unwrap() as f32 / SR * 1000.0
}

#[test]
fn attack_and_release_times() {
    let mut rig = exact(&[("threshold", -18.0), ("ratio", 4.0), ("attack", 10.0), ("release", 100.0)]);
    let (g, a, b) = steps(&mut rig, 0.5);
    let deep = g[b - 10];
    let (at, re) = (time_to(&g[a..], 0.0, deep), time_to(&g[b..], deep, 0.0));
    println!("attack {at:.2} ms, release {re:.1} ms, depth {deep:.2} dB");
    assert!((at - 10.0).abs() < 0.5);
    assert!((re - 100.0).abs() < 15.0);
}

#[test]
fn character_changes_the_timing() {
    let base = [("threshold", -18.0), ("ratio", 4.0), ("attack", 10.0), ("release", 100.0), ("colour", 0.0)];
    let mut rig = exact(&base);
    rig.set(&[("character", 1.0)]);
    let (g, a, b) = steps(&mut rig, 0.5);
    let fet = time_to(&g[a..], 0.0, g[b - 10]);
    let ninety = |loud: f32| {
        let mut rig = exact(&base);
        rig.set(&[("character", 0.5)]);
        let (g, _, b) = steps(&mut rig, loud);
        let deep = g[b - 10];
        let at = |f: f32| g[b..].iter().position(|v| *v >= deep * (1.0 - f)).unwrap() as f32 / SR * 1000.0;
        (at(0.5), at(0.9))
    };
    let (short, long) = (ninety(0.2), ninety(8.0));
    println!("FET attack at 4:1 {fet:.2} ms; optical release to 50/90 %: {short:.0?} ms after 0.2 s, {long:.0?} ms after 8 s");
    assert!((fet - 2.5).abs() < 0.3);
    assert!(long.1 > 2.0 * short.1);
}

/// The reason to trust your ears while turning Threshold.
#[test]
fn level_match_holds_loudness() {
    let (l, r) = music(SR, 8.0, 4);
    let loud = |y: &(Vec<f32>, Vec<f32>)| {
        let mut m = ct_dsp::meter::LoudnessMeter::new();
        m.prepare(SR);
        for i in 192_000..l.len() {
            m.tick(y.0[i], y.1[i]);
        }
        m.integrated().unwrap()
    };
    let dry = loud(&(l.clone(), r.clone()));
    let mut worst = 0.0f32;
    for (t, c) in [(-10.0, 0.0), (-25.0, 0.0), (-40.0, 0.0), (-55.0, 0.0), (-30.0, 0.5), (-30.0, 1.0)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("threshold", t), ("ratio", 6.0), ("character", c)]);
        let d = loud(&rig.run(&l, &r, None, &[])) - dry;
        println!("threshold {t}, character {c}: {d:+.2} LU, reduction {:.1} dB", rig.shared.viz.get(1));
        worst = worst.max(d.abs());
    }
    assert!(worst < 1.0, "{worst:.2} LU off");
}

#[test]
fn clean_is_clean_and_colour_is_oversampled() {
    let run = |hz: f32, amp: f32, c: f32| {
        let x = sine(hz, amp, SR, 2.0);
        let y = exact(&[("threshold", -20.0), ("ratio", 4.0), ("attack", 20.0), ("release", 1500.0), ("character", c)]).mono(&x);
        y[48_000..].to_vec()
    };
    let clean = db(thd(&run(1000.0, 0.5, 0.0), 1000.0, SR, 8));
    let opto = 100.0 * thd(&run(1000.0, 0.5, 0.5), 1000.0, SR, 8);
    let fet = 100.0 * thd(&run(1000.0, 0.5, 1.0), 1000.0, SR, 8);
    // Range pins the gain, so only the colour stage can make new tones.
    let x = sine(4999.31, 1.0, SR, 2.0);
    let y = exact(&[("threshold", -20.0), ("ratio", 20.0), ("range", 12.0), ("release", 1500.0), ("character", 1.0)]).mono(&x);
    let alias = alias_floor_db(&y[48_000..], 4999.31, SR, 20_000.0);
    println!("THD clean {clean:.0} dB, optical {opto:.2} %, FET {fet:.2} %; alias of a 5 kHz tone at FET {alias:.0} dB");
    assert!(clean < -80.0);
    assert!(opto > 0.2 && fet > opto);
    assert!(alias < -80.0);
}

#[test]
fn mix_zero_nulls_at_every_look_ahead() {
    let (l, r) = music(SR, 0.6, 4);
    for look in [0.0, 1.3, 10.0] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("mix", 0.0), ("character", 1.0), ("threshold", -50.0), ("lookahead", look)]);
        let lat = rig.engine.latency();
        let y = rig.run(&l, &r, None, &[]);
        let e = (lat..l.len()).map(|i| (y.0[i] - l[i - lat]).abs()).fold(0.0f32, f32::max);
        println!("look ahead {look} ms, latency {lat}: error {e:.1e}");
        assert!(e < 1e-6);
    }
}

#[test]
fn sidechain_takes_over_and_falls_back() {
    let quiet = sine(500.0, 0.05, SR, 1.0);
    let loud = sine(500.0, 0.7, SR, 1.0);
    let v = [("threshold", -20.0), ("ratio", 4.0), ("key", 1.0)];
    let g = |y: Vec<f32>| db(rms(&y[36_000..])) - db(rms(&quiet[36_000..]));
    let keyed = g(exact(&v).run(&quiet, &quiet, Some((&loud, &loud)), &[]).0);
    let mut rig = exact(&v);
    let alone = g(rig.mono(&quiet));
    let own = db(rms(&rig.mono(&loud)[36_000..])) - db(rms(&loud[36_000..]));
    println!("keyed {keyed:.1} dB, unconnected {alone:.2} dB on quiet and {own:.1} dB on loud input");
    assert!((keyed + 12.7).abs() < 0.5 && alone.abs() < 0.05 && (own - keyed).abs() < 0.5);
    assert_eq!(rig.shared.viz.get(4), 2.0);
}

/// Sweep every continuous macro while a tone plays; compare the largest second difference with the
/// same tone held still.
#[test]
fn moving_controls_do_not_click() {
    let x = sine(200.0, 0.5, SR, 1.0);
    let rough = |y: &[f32]| y[9_600..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let still = rough(&x);
    for id in ["threshold", "ratio", "character", "output", "mix", "low_cut", "lookahead"] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("colour", 0.0)]);
        let i = rig.shared.index_of(id).unwrap();
        let mut y = vec![];
        for (k, b) in x.chunks(480).enumerate() {
            rig.shared.store_norm(i, if k / 25 % 2 == 0 { 0.2 } else { 0.7 });
            y.extend(rig.mono(b));
        }
        let ratio = rough(&y) / still / (peak(&y) / 0.5).max(1.0);
        println!("{id}: {ratio:.1} times the still tone");
        assert!(ratio < 8.0, "{id} clicks");
    }
}

/// More views for people working on the picture: `CT_SCREENSHOTS=dir cargo test -- --ignored views`.
#[test]
#[ignore]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("squeeze_{}.png", p.name.replace(' ', "_")));
    }
}
