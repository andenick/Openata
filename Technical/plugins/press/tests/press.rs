use ct_dsp::measure::goertzel;
use ct_press::PLUGIN;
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
    r.set(&[("depth", 0.0), ("high_tame", 0.0)]);
    let param = r.shared.index_of("mid_level").unwrap();
    let mut motion = ct_core::Movement::default();
    motion.lfo[0].sync = false;
    motion.lfo[0].hz = 1.0;
    assert!(motion.connect(ct_core::Source::Lfo(0), param, 0.35));
    r.shared.set_movement(motion);
    let x = sine(700.0, 0.08, SR, 10.0);
    let mut trim = vec![];
    for (k, part) in x.chunks(2400).enumerate() {
        r.mono(part);
        if k >= 160 {
            trim.push(r.shared.viz.get(4));
        }
    }
    let (lo, hi) = trim.iter().fold((f32::MAX, f32::MIN), |(a,b), v| (a.min(*v), b.max(*v)));
    assert!(hi - lo < 1.0, "automatic gain chased a 1 Hz route: {lo} to {hi} dB");
    // A deliberate change still has to settle within a few seconds.
    r.shared.set_movement(ct_core::Movement::default());
    r.set(&[("mid_level", -9.0)]);
    r.mono(&x[..96_000]);
    let changed = r.shared.viz.get(4);
    assert!((changed - hi).abs() > 5.0, "real edit left the gain at {changed} dB");
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("level_match", 0.0), ("high_tame", 0.0)]).set(v);
    rig
}
fn amp(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}

/// Splitting and adding again must not colour the sound, even with the splits close together.
#[test]
fn bands_add_up_flat() {
    let mut worst = 0.0f32;
    for (lo, hi) in [(120.0, 2800.0), (500.0, 1000.0)] {
        for hz in [30.0, 90.0, 120.0, 300.0, 500.0, 700.0, 1000.0, 2800.0, 9000.0, 16000.0] {
            let x = sine(hz, 0.5, SR, 1.0);
            let y = rig(&[("depth", 0.0), ("low_split", lo), ("high_split", hi)]).mono(&x);
            worst = worst.max((db(rms(&y[24_000..])) - db(rms(&x[24_000..]))).abs());
        }
    }
    println!("largest deviation {worst:.4} dB");
    assert!(worst < 0.02);
}

#[test]
fn mix_zero_is_the_input() {
    let (l, r) = music(SR, 0.6, 4);
    let y = rig(&[("mix", 0.0), ("depth", 1.0), ("level_match", 1.0)]).run(&l, &r, None, &[]);
    let e = y.0.iter().zip(&l).chain(y.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("largest error at Mix 0: {e:.1e}");
    assert!(e < 1e-6);
}

/// At full push a steady tone must end on the plate of its own band, and stay put between them. The
/// whole output differs a little, because each tone leaks into the neighbouring bands.
#[test]
fn plates_hold_the_level() {
    let (mut worst, mut leak) = (0.0f32, 0.0f32);
    for (b, hz, ceiling, floor) in [(0, 45.0, -28.0, -38.0), (1, 900.0, -30.0, -40.0), (2, 9000.0, -38.0, -50.0)] {
        for (level, want) in [(-6.0, ceiling), (floor - 12.0, floor), (0.5 * (ceiling + floor), 0.5 * (ceiling + floor))] {
            let x = sine(hz, amp(level), SR, 3.0);
            let mut rig = rig(&[("depth", 1.0), ("up", 1.0), ("down", 1.0)]);
            let y = rig.mono(&x);
            let got = rig.shared.viz.get(5 + b) + rig.shared.viz.get(b);
            let all = db(goertzel(&y[96_000..], hz, SR));
            println!("{hz} Hz at {level:.0} dB: band {got:.2}, everything {all:.2}, want {want:.0}");
            worst = worst.max((got - want).abs());
            leak = leak.max((all - want).abs());
        }
    }
    println!("largest error {worst:.2} dB in the band, {leak:.2} dB in the sum");
    assert!(worst < 0.5);
}

#[test]
fn depth_scales_evenly() {
    let out = |depth: f32| {
        let x = sine(900.0, amp(-55.0), SR, 3.0);
        db(rms(&rig(&[("depth", depth), ("up", 1.0)]).mono(&x)[96_000..])) - db(rms(&x[96_000..]))
    };
    let (q, h, f) = (out(0.25), out(0.5), out(1.0));
    println!("lift of a -55 dB tone at Depth 25, 50, 100 %: {q:.2}, {h:.2}, {f:.2} dB");
    assert!((q - 3.75).abs() < 0.2 && (h - 7.5).abs() < 0.2 && (f - 15.0).abs() < 0.3);
}

#[test]
fn noise_stays_down() {
    let x = sine(900.0, amp(-80.0), SR, 2.0);
    let gain = |guard: f32| db(rms(&rig(&[("depth", 1.0), ("up", 1.0), ("noise_guard", guard)]).mono(&x)[48_000..])) - db(rms(&x[48_000..]));
    let (on, off) = (gain(-66.0), gain(-90.0));
    println!("a -80 dB tone moves {on:+.2} dB guarded, {off:+.1} dB unguarded");
    assert!(on.abs() < 0.1 && off > 30.0);
}

/// High tame must act on highs only, and only when they crowd the mids.
#[test]
fn high_tame_only_moves_highs() {
    let (a, b) = (sine(600.0, amp(-30.0), SR, 3.0), sine(8000.0, amp(-56.0), SR, 3.0));
    let x: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a + b).collect();
    let run = |tame: f32| {
        let y = rig(&[("depth", 1.0), ("up", 1.0), ("high_tame", tame), ("high_floor", -28.0)]).mono(&x);
        (db(goertzel(&y[96_000..], 600.0, SR)), db(goertzel(&y[96_000..], 8000.0, SR)))
    };
    let (off, on) = (run(0.0), run(1.0));
    println!("highs {:+.1} dB, mids {:+.2} dB with High tame at 100 %", on.1 - off.1, on.0 - off.0);
    assert!(on.1 - off.1 < -10.0 && (on.0 - off.0).abs() < 0.5);
}

#[test]
fn level_match_holds_loudness() {
    let (l, r) = music(SR, 8.0, 4);
    let loud = |a: &[f32], b: &[f32]| {
        let mut m = ct_dsp::meter::LoudnessMeter::new();
        m.prepare(SR);
        a.iter().zip(b).skip(192_000).for_each(|(a, b)| m.tick(*a, *b));
        m.integrated().unwrap()
    };
    let dry = loud(&l, &r);
    let mut worst = 0.0f32;
    for depth in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let go = |m: f32| {
            let y = Rig::new(&PLUGIN.def, SR).set(&[("depth", depth), ("level_match", m)]).run(&l, &r, None, &[]);
            loud(&y.0, &y.1) - dry
        };
        let (on, off) = (go(1.0), go(0.0));
        println!("Depth {depth}: {on:+.2} LU matched, {off:+.2} LU without");
        worst = worst.max(on.abs());
    }
    assert!(worst < 1.0);
}

/// A loud hit after a quiet passage meets full lift. It must not come out as a spike.
#[test]
fn lift_lets_go_before_it_spikes() {
    let mut x = sine(900.0, amp(-50.0), SR, 2.0);
    x.extend(sine(900.0, 0.25, SR, 0.5));
    let y = rig(&[("depth", 1.0), ("up", 1.0), ("down", 0.0)]).mono(&x);
    let over = db(peak(&y[96_000..])) - db(0.25);
    let ms = y[96_000..].chunks(53).position(|c| db(peak(c)) - db(0.25) < 3.0).unwrap() as f32 * 1.1;
    println!("first cycle overshoots {over:.1} dB, under 3 dB after {ms:.1} ms");
    assert!(ms < 5.0);
}

#[test]
fn moving_controls_do_not_click() {
    let x = sine(200.0, 0.4, SR, 1.0);
    let rough = |y: &[f32]| y[9_600..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let still = rough(&x);
    for id in ["depth", "mix", "low_split", "high_split", "low_level", "listen", "mid_ceiling"] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let i = rig.shared.index_of(id).unwrap();
        let mut y = vec![];
        for (k, b) in x.chunks(480).enumerate() {
            rig.shared.store_norm(i, if k / 25 % 2 == 0 { 0.0 } else { 0.7 });
            y.extend(rig.mono(b));
        }
        let ratio = rough(&y) / still / (peak(&y) / 0.4).max(1.0);
        println!("{id}: {ratio:.1} times the still tone");
        assert!(ratio < 8.0, "{id} clicks");
    }
}

/// More views for people working on the picture: `CT_SCREENSHOTS=dir cargo test -- --ignored views`.
#[test]
#[ignore]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("press_{}.png", p.name.replace(' ', "_")));
    }
}
