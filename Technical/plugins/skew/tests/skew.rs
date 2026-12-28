use ct_skew::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
const LAT: usize = 4;

fn rig(values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(values);
    r
}
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}
/// Hann-windowed amplitude at `hz`.
fn tone(x: &[f32], hz: f32) -> f32 {
    let n = x.len() as f64;
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// Processor time spent by this thread, in seconds; other programs do not count.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 1e-9
}
/// The states a user will see besides the two standard ones, written when CT_SHOTS is set.
#[test]
fn extra_views() {
    if std::env::var_os("CT_SHOTS").is_some() {
        let (x, _) = music(SR, 10.0, 1);
        let mut r = rig(&[]);
        let t = cpu();
        r.mono(&x);
        println!("processor time {:.1} %", (cpu() - t) * 10.0);
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), true, &format!("skew_x{k}.png"));
        }
    }
}


/// A clean pure shift: no feedback, both sides alike.
fn pure(values: &[(&str, f32)]) -> Rig {
    let mut r = rig(&[("feedback", 0.0), ("width", 0.0), ("mix", 1.0)]);
    r.set(values);
    r
}
fn hiss(x: &[f32]) -> f32 {
    db(peak(&above(x)[2400..]))
}
/// What is above 6 kHz.
fn above(x: &[f32]) -> Vec<f32> {
    let mut f = [ct_dsp::filter::Svf::new(), ct_dsp::filter::Svf::new()];
    f.iter_mut().for_each(|f| {
        f.prepare(SR);
        f.set(ct_dsp::filter::SvfMode::Highpass, 6000.0, 0.707, 0.0);
    });
    x.iter().map(|x| f.iter_mut().fold(*x, |x, f| f.tick(x))).collect()
}

#[test]
fn one_sideband_only() {
    for (hz, shift, dir) in [(1000.0, 100.0, 0.0), (1000.0, 100.0, 1.0), (60.0, 25.0, 0.0), (12_000.0, 900.0, 0.0), (440.0, 2.5, 0.0)] {
        let y = pure(&[("shift", shift), ("direction", dir)]).mono(&sine(hz, 0.5, SR, 4.0));
        let y = &y[96_000..];
        let s = if dir == 1.0 { -shift } else { shift };
        let (want, image, leak) = (tone(y, hz + s), tone(y, hz - s), tone(y, hz));
        println!("{hz} Hz {s:+} Hz: level {:+.2} dB, image {:.0} dB, original {:.0} dB", db(want / 0.5), db(image / want), db(leak / want));
        assert!(db(want / 0.5).abs() < 0.1 && db(image / want) < -70.0 && db(leak / want) < -70.0);
    }
}

#[test]
fn flat_at_zero_and_nothing_folds_back() {
    let mut worst = 0.0f32;
    for hz in [30.0, 50.0, 100.0, 440.0, 1000.0, 5000.0, 10_000.0, 15_000.0, 18_000.0] {
        let y = pure(&[("shift", 0.0)]).mono(&sine(hz, 0.5, SR, 2.0));
        let d = db(tone(&y[48_000..], hz) / 0.5);
        println!("  {hz} Hz {d:+.3} dB");
        if hz <= 15_000.0 {
            worst = worst.max(d.abs());
        }
    }
    println!("shift 0: flat within {worst:.3} dB to 15 kHz");
    assert!(worst < 0.1);
    let y = pure(&[("shift", 5000.0)]).mono(&sine(21_500.0, 0.5, SR, 2.0));
    println!("21.5 kHz +5 kHz: {:.0} dB comes back at 21.5 kHz", db(rms(&y[48_000..]) / 0.354));
    assert!(db(rms(&y[48_000..]) / 0.354) < -60.0);
}

#[test]
fn ring_gives_both_sidebands() {
    let y = pure(&[("shift", 300.0), ("direction", 2.0)]).mono(&sine(1000.0, 0.5, SR, 3.0));
    let y = &y[48_000..];
    let (lo, hi, mid) = (tone(y, 700.0), tone(y, 1300.0), tone(y, 1000.0));
    println!("ring: {:+.2} and {:+.2} dB, original {:.0} dB, loudness {:+.2} dB", db(lo / 0.5), db(hi / 0.5), db(mid / hi), db(rms(y) / 0.3536));
    assert!((db(lo / hi)).abs() < 0.1 && db(mid / hi) < -70.0 && db(rms(y) / 0.3536).abs() < 0.2);
}

/// Echo n must arrive on time, n steps further up, at the feedback's level.
#[test]
fn echoes_climb_in_steps() {
    let mut x = sine(500.0, 0.5, SR, 3.0);
    x.iter_mut().skip(7200).for_each(|x| *x = 0.0);
    let y = pure(&[("shift", 50.0), ("feedback", 0.5), ("delay", 250.0), ("delay_first", 1.0)]).mono(&x);
    for n in 1..5usize {
        let at = 12_000 * n + LAT;
        // Alone in its slot from 20 ms in, so nothing else is measured.
        let part = &y[at + 960..at + 5760];
        let hz = 500.0 + 50.0 * n as f32;
        let level = db(tone(part, hz) / 0.5);
        let start = y[at - 2400..at + 480].iter().position(|v| v.abs() > 0.02).unwrap_or(0) as f32 - 2400.0;
        println!("echo {n}: {hz} Hz at {level:+.2} dB, starts {:+.1} ms from its place", start / 48.0);
        assert!((level + 6.02 * (n - 1) as f32).abs() < 0.3 && start.abs() < 200.0);
    }
}

/// The comb on screen is the one you hear.
#[test]
fn picture_matches_sound() {
    for (v, fb, ms, t, mix) in [(&[("shift", 0.4f32)][..], 0.6, 4.0, 0.0, 0.5), (&[("shift", 0.7), ("direction", 1.0), ("delay", 2.6), ("tone", -0.5), ("feedback", 0.75)], 0.75, 2.6, -0.5, 0.5)] {
        let mut r = rig(v);
        r.set(&[("width", 0.0)]);
        r.mono(&vec![0.0; 40_000]);
        r.set(&[("shift", 0.0)]);
        r.mono(&vec![0.0; 24_000]);
        let mut x = vec![0.0; 1 << 16];
        x[0] = 0.25;
        let turn = r.shared.viz.get(4);
        let y = r.mono(&x);
        let ms = (ms * 48.0f32).round() / 48.0;
        let curve = ct_skew::picture::response(SR, turn, fb, ms, t, mix);
        let mut off = 0.0f32;
        for (hz, want) in curve.iter().filter(|c| c.0 > 40.0 && c.0 < 6000.0).step_by(5) {
            // Measured as drawn: power over a twelfth of an octave.
            let p = (-12..=12).map(|k| {
                let w = std::f64::consts::TAU * (*hz * 2f32.powf(k as f32 / 288.0)) as f64 / SR as f64;
                let (mut a, mut b) = (0.0f64, 0.0f64);
                for (i, y) in y.iter().enumerate().take(24_000) {
                    a += *y as f64 * (w * i as f64).cos();
                    b += *y as f64 * (w * i as f64).sin();
                }
                (a * a + b * b) as f32 * 16.0
            });
            let got = 10.0 * (p.sum::<f32>() / 25.0).log10();
            if *want > -20.0 {
                off = off.max((got - want).abs());
            }
        }
        println!("turn {turn:.2}: drawn comb within {off:.2} dB of the measured one, 40 Hz to 6 kHz");
        assert!(off < 1.0);
    }
}

#[test]
fn full_feedback_stays_put() {
    for (shift, delay, dir) in [(0.0, 3.0, 0.0), (0.3, 5.0, 0.0), (20.0, 120.0, 1.0), (200.0, 10.0, 2.0)] {
        let mut r = rig(&[("shift", shift), ("delay", delay), ("direction", dir), ("feedback", 1.0), ("mix", 1.0)]);
        let (x, _) = music(SR, 4.0, 7);
        let y = r.mono(&x);
        let late = r.mono(&vec![0.0; 192_000]);
        println!("feedback 100 %, {shift} Hz, {delay} ms: peak {:.1} dBFS, 4 s after the input stops {:.0} dBFS", db(peak(&y)), db(peak(&late[170_000..])));
        assert!(peak(&y) < 1.5 && peak(&late) < 1.5);
    }
}

#[test]
fn low_bypass_and_mix_leave_things_alone() {
    let x: Vec<f32> = sine(50.0, 0.3, SR, 3.0).iter().zip(&sine(2000.0, 0.3, SR, 3.0)).map(|(a, b)| a + b).collect();
    let y = pure(&[("shift", 100.0), ("low_bypass", 200.0)]).mono(&x);
    let y = &y[48_000..];
    println!("low bypass 200 Hz: 50 Hz {:+.2} dB, 2 kHz moved to 2.1 kHz {:+.2} dB, 50 Hz shifted copy {:.0} dB", db(tone(y, 50.0) / 0.3), db(tone(y, 2100.0) / 0.3), db(tone(y, 150.0) / 0.3));
    assert!(db(tone(y, 50.0) / 0.3).abs() < 0.2 && db(tone(y, 2100.0) / 0.3).abs() < 0.1);
    let (x, _) = music(SR, 2.0, 3);
    let y = rig(&[("mix", 0.0), ("low_bypass", 200.0), ("tone", 1.0), ("feedback", 0.9)]).mono(&x);
    let e = worst(&y[LAT..], &x);
    println!("mix 0: residual {:.0} dBFS", db(e));
    assert!(db(e) < -120.0);
}

#[test]
fn turning_knobs_does_not_click() {
    let mut r = rig(&[("mix", 1.0), ("feedback", 0.4), ("shift", 30.0)]);
    let mut rng = Rng(9);
    let x = sine(220.0, 0.4, SR, 8.0);
    let moves: [(&str, &[f32]); 6] = [("direction", &[0.0, 1.0, 2.0]), ("delay_first", &[0.0, 1.0]), ("low_bypass", &[20.0, 80.0]), ("shift", &[5.0, 30.0, 60.0]), ("tone", &[-0.5, 0.0, 0.2]), ("width", &[0.0, 0.5, 1.0])];
    let mut y = vec![];
    for part in x.chunks(2400) {
        let (id, v) = moves[(rng.next_f32() * 5.99) as usize];
        let to = v[(rng.next_f32() * (v.len() as f32 - 0.01)) as usize];
        r.set(&[(id, to)]);
        y.extend(r.mono(part));
    }
    println!("random changes: {:.0} dB above 6 kHz", hiss(&y) + 8.0);
    assert!(hiss(&y) + 8.0 < -38.0);
}

/// Large jumps must not drag a read head through hundreds of milliseconds
/// of feedback audio in a few samples. Use the same two positions for both paths.
#[test]
fn wide_delay_jumps_keep_a_low_tone_clean() {
    let x = sine(220.0, 0.25, SR, 2.0);
    for steps in [false, true] {
        let mut r = rig(&[]);
        let delay = r.shared.index_of("delay").unwrap();
        if steps {
            let mut movement = ct_core::Movement::default();
            for (i, v) in movement.steps.iter_mut().enumerate() {
                *v = if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            movement.step_glide = 0.0;
            movement.step_length = 11;
            assert!(movement.connect(ct_core::Source::Steps, delay, 0.35));
            r.shared.set_movement(movement);
            r.shared.store_norm(delay, 0.5);
        }
        let mut y = Vec::new();
        for (i, block) in x.chunks(12_000).enumerate() {
            r.transport.beat = i as f64 * 0.5;
            if !steps {
                r.shared.store_norm(delay, if i % 2 == 0 { 0.85 } else { 0.15 });
            }
            y.extend(r.mono(block));
        }
        let level = db(peak(&y));
        let excess = hiss(&y) - level;
        println!("Steps {steps}, delay jump high band {excess:.1} dB relative to peak");
        assert!(level > -30.0 && excess < -55.0);
    }
}
