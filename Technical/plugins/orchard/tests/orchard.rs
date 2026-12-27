use ct_dsp::measure;
use ct_orchard::{PLUGIN, colour::*};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// One clean, centred, undiffused echo per loop at 1/8 (250 ms at 120 bpm), nothing else.
const PLAIN: &[(&str, f32)] = &[
    ("mix", 1.0), ("steps", 1.0), ("tap_1", 1.0), ("feedback", 0.0), ("character", 0.0), ("tone", 0.0), ("low_cut", 20.0),
    ("diffuse", 0.0), ("wobble", 0.0), ("duck", 0.0), ("ping_pong", 0.0),
];
fn rig(sr: f32, extra: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, sr);
    r.set(PLAIN).set(extra);
    r
}
fn impulse(n: usize, v: f32) -> Vec<f32> {
    let mut x = vec![0.0; n];
    x[0] = v;
    x
}
fn loudest(x: &[f32]) -> usize {
    (0..x.len()).max_by(|&a, &b| x[a].abs().total_cmp(&x[b].abs())).unwrap_or(0)
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn dry_is_untouched_at_mix_zero() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = Rig::new(&PLUGIN.def, SR);
    g.set(&[("mix", 0.0)]);
    let y = g.run(&l, &r, None, &[]);
    let err = y.0.iter().zip(&l).chain(y.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("mix 0 error {err:.1e}");
    assert!(err < 1e-6);
}

#[test]
fn echoes_land_on_the_beat() {
    for sr in [44_100.0, SR, 96_000.0] {
        let want = (0.25 * sr) as usize;
        for kind in 0..5 {
            let y = rig(sr, &[("character", kind as f32), ("feedback", 0.5)]).mono(&impulse(want * 7 / 2, 0.5));
            let (a, b) = (loudest(&y[..want * 3 / 2]), want * 3 / 2 + loudest(&y[want * 3 / 2..want * 5 / 2]));
            let late = [a as i32 - want as i32, b as i32 - 2 * want as i32];
            if sr == SR || kind == 0 {
                println!("{sr} Hz {:?}: first echo {} samples late, second {}", KINDS[kind], late[0], late[1]);
            }
            // Filters round the impulse, which moves its peak by a fraction of a millisecond per pass.
            let room = if kind == 0 { 0.0 } else { 0.0003 * sr };
            assert!(late[0].abs() as f32 <= room && late[1].abs() as f32 <= 2.0 * room);
        }
    }
}

#[test]
fn pattern_and_feedback_have_the_levels_on_the_knobs() {
    let y = rig(SR, &[("steps", 3.0), ("tap_1", 0.4), ("tap_2", 0.0), ("tap_3", 1.0), ("feedback", 0.5)]).mono(&impulse(120_000, 0.5));
    let at = |k: usize| y[k * 12_000] / 0.5;
    let (a, b, c, d, e) = (at(1), at(2), at(3), at(4), at(6));
    println!("steps 1 to 6: {a:.3} {b:.3} {c:.3} {d:.3} .. {e:.3}");
    let k = c; // the first low cut takes a sliver off an impulse
    assert!((a / k - 0.4f32.powf(1.5)).abs() < 0.01 && b.abs() < 0.01 && k > 0.98 && (e / k - 0.5).abs() < 0.01);
}

/// The crowns are drawn from `response_db`; it must be what one pass does.
#[test]
fn drawn_tone_is_the_real_tone() {
    let mut worst = 0.0f32;
    for (kind, tone) in [(0, -0.5), (0, 0.5), (1, 0.0), (2, 0.0), (3, 0.0), (4, 0.0)] {
        let pass = Pass { kind: KINDS[kind], tone, low_cut: 100.0, drive_db: 0.0 };
        let y = rig(SR, &[("character", kind as f32), ("tone", tone), ("low_cut", 100.0)]).mono(&impulse(24_000, 0.001));
        let mut c = Colour::new();
        c.set_kind(KINDS[kind]);
        c.set_drive(0.0);
        let makeup = c.makeup();
        for hz in [60.0, 100.0, 400.0, 1000.0, 3000.0, 6000.0] {
            let got = db(measure::response(&y, hz, SR).norm() as f32 / 0.001 / makeup);
            let want = pass.response_db(hz);
            // Ten bits cannot carry an impulse this small, so Digital is left out.
            if want > -24.0 && kind != 3 {
                if (got - want).abs() > 0.7 {
                    println!("{:?} tone {tone} at {hz} Hz: drawn {want:.1} dB, measured {got:.1}", KINDS[kind]);
                }
                worst = worst.max((got - want).abs());
            }
        }
    }
    println!("largest gap between drawn and measured response {worst:.2} dB");
    assert!(worst < 1.5);
}

#[test]
fn feedback_above_one_builds_but_stays_bounded() {
    for kind in 0..5 {
        let (l, r) = music(SR, 1.0, 2);
        let mut g = rig(SR, &[("character", kind as f32), ("feedback", 1.1), ("free", 1.0), ("free_time", 60.0), ("drive", 12.0)]);
        g.run(&l, &r, None, &[]);
        let z = vec![0.0; (20.0 * SR) as usize];
        let y = g.mono(&z);
        let (end, pk) = (db(rms(&y[y.len() - 48_000..])), db(peak(&y)));
        println!("{:?} at 110 %: after 20 s {end:.1} dBFS rms, highest peak {pk:.1}", KINDS[kind]);
        assert!(pk < 6.0);
        let mut g = rig(SR, &[("character", kind as f32), ("feedback", 0.9), ("free", 1.0), ("free_time", 60.0), ("drive", 24.0)]);
        g.run(&l, &r, None, &[]);
        assert!(db(rms(&g.mono(&z)[(19.0 * SR) as usize..])) < -80.0, "90 % never dies");
    }
}

#[test]
fn drive_keeps_level_and_alias_low() {
    let x = sine(220.0, 0.28, SR, 1.5);
    for kind in [1, 2, 4] {
        let level = |d: f32| db(rms(&rig(SR, &[("character", kind as f32), ("drive", d)]).mono(&x)[36_000..]));
        let change = level(24.0) - level(0.0);
        let f0 = 4999.31;
        // The character alone: speed drift would show up as sidebands.
        let mut c = Chain::new();
        c.prepare(SR);
        c.set(Pass { kind: KINDS[kind], tone: 0.0, low_cut: 20.0, drive_db: 24.0 });
        let y: Vec<f32> = measure::sine(f0, SR, 100_000, 0.5).iter().map(|&v| c.tick([v, v])[0]).collect();
        let alias = measure::alias_floor_db(&y[y.len() - 65_536..], f0, SR, 20_000.0);
        println!("{:?}: level moves {change:+.1} dB over 24 dB of drive, alias of a 5 kHz sine at full drive {alias:.0} dB", KINDS[kind]);
        assert!(change.abs() < 4.5 && alias < -50.0);
    }
}

#[test]
fn changes_do_not_click() {
    let x = sine(220.0, 0.4, SR, 0.4);
    let base = [("feedback", 0.5), ("steps", 2.0), ("tap_1", 0.7), ("tap_2", 1.0)];
    for (id, v) in [("time", 7.0), ("steps", 5.0), ("character", 2.0), ("reverse", 1.0), ("diffuse", 0.8), ("ping_pong", 1.0), ("tone", -0.7), ("drive", 18.0), ("wobble", 1.0)] {
        let mut g = rig(SR, &base);
        g.mono(&sine(220.0, 0.4, SR, 2.0));
        let calm = step(&g.mono(&x));
        let i = g.shared.index_of(id).expect("parameter");
        g.shared.store_plain(i, v);
        let ratio = step(&g.mono(&x)) / calm;
        println!("{id} to {v}: largest step {ratio:.2} times the steady one");
        assert!(ratio < 3.0);
    }
}

#[test]
fn slide_bends_pitch_and_a_plain_change_does_not() {
    let highest = |slide: f32| {
        let mut g = rig(SR, &[("slide", slide), ("time", 8.0)]);
        let x = sine(440.0, 0.4, SR, 6.0);
        g.mono(&x[..96_000]);
        g.set(&[]);
        let i = g.shared.index_of("time").expect("parameter");
        g.shared.store_plain(i, 5.0);
        let y = g.mono(&x[96_000..120_000]);
        // Shortest time between rising zero crossings, away from the crossfade.
        let z: Vec<usize> = (3000..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).collect();
        z.windows(2).map(|w| SR / (w[1] - w[0]) as f32).fold(0.0f32, f32::max)
    };
    let (slid, plain) = (highest(1.0), highest(0.0));
    println!("halving the time: pitch peaks at {slid:.0} Hz with slide, {plain:.0} without, from 440");
    assert!(slid > 700.0 && plain < 446.0);
}

#[test]
fn reverse_plays_each_step_backwards() {
    let x = measure::white_noise(48_000, 0.3, 3);
    let y = rig(SR, &[("reverse", 1.0)]).mono(&x);
    // Step 3 of the output should be step 2 of the input, mirrored.
    let mirrored: Vec<f32> = (0..11_000).map(|i| y[24_500 + i]).collect();
    let best = (-40i32..40).map(|o| {
        let s: Vec<f32> = (0..11_000).map(|i| x[(24_000 - 500 - i as i32 + o) as usize]).collect();
        mirrored.iter().zip(&s).map(|(a, b)| a * b).sum::<f32>() / (rms(&s) * rms(&mirrored) * s.len() as f32)
    });
    let c = best.fold(0.0f32, f32::max);
    println!("correlation with the mirrored input {c:.4}");
    assert!(c > 0.99);
}

#[test]
fn diffusion_smears_without_moving_the_echo() {
    let centre = |d: f32| {
        let y = rig(SR, &[("diffuse", d), ("feedback", 0.6), ("steps", 2.0), ("tap_2", 0.0)]).mono(&impulse(40_000, 0.5));
        let e: f32 = y.iter().map(|v| v * v).sum();
        let at = |lo: usize, hi: usize| {
            let (e, m) = (lo..hi).fold((0.0f32, 0.0f32), |(e, m), i| (e + y[i] * y[i], m + y[i] * y[i] * i as f32));
            let c = m / e;
            (c / 48.0, ((lo..hi).map(|i| y[i] * y[i] * (i as f32 - c).powi(2)).sum::<f32>() / e).sqrt() / 48.0)
        };
        (at(6_000, 24_000), at(30_000, 40_000), db(e.sqrt()))
    };
    let (a, b) = (centre(0.0), centre(1.0));
    println!("first echo at {:.1} ms, width {:.1} ms; diffused {:.1} ms, width {:.1} ms; second {:.1} ms, width {:.1} ms; level {:+.1} dB", a.0.0, a.0.1, b.0.0, b.0.1, b.1.0, b.1.1, b.2 - a.2);
    assert!((b.0.0 - 250.0).abs() < 8.0 && b.0.1 > 5.0 && b.1.1 > b.0.1 && (b.2 - a.2).abs() < 1.5);
}

#[test]
fn duck_steps_back_and_returns() {
    let mut x = sine(440.0, 0.4, SR, 1.5);
    x.resize(96_000, 0.0);
    let run = |v: f32| rig(SR, &[("feedback", 0.4), ("duck", v), ("duck_return", 150.0)]).mono(&x);
    let (open, ducked) = (run(0.0), run(12.0));
    let diff = |k: std::ops::Range<usize>| db(rms(&ducked[k.clone()])) - db(rms(&open[k]));
    let (during, gap) = (diff(30_000..70_000), diff(88_000..96_000));
    println!("12 dB duck: {during:.1} dB while playing, {gap:.1} dB in the gap");
    assert!((-12.5..-9.0).contains(&during) && gap > -1.5);
}
