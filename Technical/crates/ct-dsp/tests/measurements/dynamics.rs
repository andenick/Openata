use crate::{RATES, show, torture};
use ct_dsp::dynamics::*;
use ct_dsp::measure::*;
use ct_dsp::util::*;

/// Samples until `f` first becomes true, in ms.
fn time_ms(sr: f32, mut f: impl FnMut() -> bool) -> f32 {
    (1..10_000_000).find(|_| f()).unwrap() as f32 / sr * 1000.0
}

#[test]
fn envelope_times_and_levels() {
    for sr in RATES {
        let mut e = EnvelopeFollower::new(Detector::Peak);
        e.prepare(sr);
        e.set_times(10.0, 100.0);
        let up = time_ms(sr, || e.tick(1.0) >= 0.632);
        for _ in 0..sr as usize {
            e.tick(1.0);
        }
        let down = time_ms(sr, || e.tick(0.0) <= 0.368);
        assert!(
            (up - 10.0).abs() < 0.2 && (down - 100.0).abs() < 1.0,
            "{up} {down}"
        );
        let mut e = EnvelopeFollower::new(Detector::Rms);
        e.prepare(sr);
        e.set_times(20.0, 20.0);
        let mut last = 0.0;
        for x in sine(1000.0, sr, sr as usize, 0.5) {
            last = e.tick(x);
        }
        assert!((lin_to_db(last) + 9.03).abs() < 0.05, "{}", lin_to_db(last));
    }
}

#[test]
fn static_curves() {
    let g = GainComputer::new(-20.0, 4.0, 6.0);
    for (level, want) in [
        (-40.0, 0.0),
        (-23.0, 0.0),
        (-20.0, -0.5625),
        (-17.0, -2.25),
        (0.0, -15.0),
    ] {
        assert!((g.compress_db(level) - want).abs() < 1e-4);
    }
    // The curve has no kinks: slope changes by less than 0.01 per 0.01 dB step.
    let slope = |x: f32| (g.compress_db(x + 0.05) - g.compress_db(x)) as f64 / 0.05;
    for i in 0..4000 {
        let x = -40.0 + i as f32 * 0.01;
        assert!((slope(x + 0.01) - slope(x)).abs() < 0.01);
    }
    assert_eq!(GainComputer::new(-20.0, 1.0, 6.0).compress_db(0.0), 0.0);
    assert!((GainComputer::new(-20.0, f32::INFINITY, 0.0).compress_db(-5.0) + 15.0).abs() < 1e-4);
    assert!((GainComputer::new(-40.0, 2.0, 0.0).expand_db(-50.0) + 10.0).abs() < 1e-4);
    assert_eq!(GainComputer::new(-40.0, 2.0, 0.0).expand_db(-30.0), 0.0);
}

#[test]
fn compressor_reaches_its_static_curve() {
    for sr in RATES {
        for level in [-30.0, -18.0, -10.0, 0.0] {
            let mut c = Compressor::new(Detector::Rms);
            c.prepare(sr);
            c.curve = GainComputer::new(-20.0, 4.0, 6.0);
            c.set_times(10.0, Release::Fixed { ms: 100.0 });
            let mut g = 1.0;
            let amp = db_to_lin(level) * std::f32::consts::SQRT_2;
            for x in sine(2000.0, sr, sr as usize, amp) {
                g = c.tick(x);
            }
            let e = lin_to_db(g) - c.curve.compress_db(level);
            assert!(e.abs() < 0.1, "{level}: {e}");
        }
    }
}

#[test]
fn ballistics() {
    for sr in RATES {
        let mut s = GainSmoother::new();
        s.prepare(sr);
        s.set(10.0, Release::Fixed { ms: 100.0 });
        let a = time_ms(sr, || s.tick(-12.0) <= -12.0 * 0.6321);
        for _ in 0..sr as usize {
            s.tick(-12.0);
        }
        let r = time_ms(sr, || s.tick(0.0) >= -12.0 * 0.3679);
        show(&format!("attack set to 10 ms at {sr}"), a as f64, "±5 %");
        show(&format!("release set to 100 ms at {sr}"), r as f64, "±5 %");
        assert!((a - 10.0).abs() < 0.5 && (r - 100.0).abs() < 5.0);
        // Automatic release: slower after long compression than after a short peak.
        let recover = |release: Release, burst_s: f32, part: f32| {
            let mut s = GainSmoother::new();
            s.prepare(sr);
            s.set(5.0, release);
            for _ in 0..(burst_s * sr) as usize {
                s.tick(-10.0);
            }
            let from = s.gain_db();
            time_ms(sr, || s.tick(0.0) >= from * part)
        };
        let auto = Release::Auto { ms: 80.0 };
        let (short, long) = (recover(auto, 0.02, 0.2), recover(auto, 2.0, 0.2));
        assert!(long > 4.0 * short, "{short} {long}");
        // Opto: half recovers in 40..90 ms, the rest takes at least twice as long after a long burst.
        let half = recover(Release::Opto, 1.0, 0.5);
        let (a, b) = (
            recover(Release::Opto, 1.0, 0.1),
            recover(Release::Opto, 10.0, 0.1),
        );
        show(
            &format!("opto 50 % recovery at {sr}"),
            half as f64,
            "40..90 ms",
        );
        show(
            &format!("opto 90 % recovery after 1 s at {sr}"),
            a as f64,
            "ms",
        );
        show(
            &format!("opto 90 % recovery after 10 s at {sr}"),
            b as f64,
            "ms, at least double",
        );
        assert!((40.0..90.0).contains(&half) && b > 2.0 * a);
    }
}

/// Independent 16x true-peak measurement by windowed-sinc interpolation, 64 taps.
fn true_peak_16x(x: &[f32]) -> f32 {
    let half = 32i32;
    let taps: Vec<Vec<f64>> = (0..16)
        .map(|p| {
            let f = p as f64 / 16.0;
            (-half + 1..=half)
                .map(|k| {
                    let t = k as f64 - f;
                    let s = if t.abs() < 1e-9 {
                        1.0
                    } else {
                        (std::f64::consts::PI * t).sin() / (std::f64::consts::PI * t)
                    };
                    s * (0.5 + 0.5 * (std::f64::consts::PI * t / (half as f64 + 1.0)).cos())
                })
                .collect()
        })
        .collect();
    let mut m = 0.0f64;
    for i in half as usize..x.len() - half as usize {
        for t in &taps {
            let v: f64 = t
                .iter()
                .enumerate()
                .map(|(j, c)| c * x[i + 1 + j - half as usize] as f64)
                .sum();
            m = m.max(v.abs());
        }
    }
    m as f32
}

#[test]
fn limiter_never_exceeds_the_ceiling() {
    let mut worst_tp = f32::MIN;
    for sr in RATES {
        for lookahead in [0.1, 1.0, 5.0] {
            for tp in [false, true] {
                let n = 100_000;
                let noise = white_noise(n, 4.0, 1);
                let mut spikes = white_noise(n, 0.3, 2);
                for i in (0..n).step_by(777) {
                    spikes[i] = 8.0;
                }
                let square: Vec<f32> = (0..n)
                    .map(|i| if (i / 37) % 2 == 0 { 4.0 } else { -4.0 })
                    .collect();
                // White noise reaches Nyquist, where interpolators disagree; real material stops at 20 kHz.
                let mut band = noise.clone();
                let mut cut = ct_dsp::filter::Biquad::new();
                for q in [0.51, 0.6, 0.9, 2.56] {
                    cut.reset();
                    cut.set(ct_dsp::filter::BiquadCoeffs::lowpass(sr, sr * 0.4, q));
                    band.iter_mut().for_each(|v| *v = cut.tick(*v));
                }
                let tone = sine(sr / 4.0 + 1.0, sr, n, 4.0);
                for (name, x) in [
                    ("white noise", noise),
                    ("noise below 0.4 fs", band),
                    ("spikes", spikes),
                    ("square", square),
                    ("fs/4", tone),
                ] {
                    let mut l = Limiter::new();
                    l.set_true_peak(tp);
                    l.prepare(sr, lookahead);
                    l.set_ceiling_db(-1.0);
                    l.set_release_ms(50.0);
                    let c = db_to_lin(-1.0);
                    let y: Vec<f32> = x.iter().map(|&v| l.tick(v, -0.5 * v).0).collect();
                    assert!(peak(&y) <= c, "{name} {sr} {lookahead} {tp}: {}", peak(&y));
                    if tp && sr == 48000.0 {
                        let over = lin_to_db(true_peak_16x(&y[..60000])) + 1.0;
                        show(
                            &format!("limiter true peak over ceiling, {name}, {lookahead} ms"),
                            over as f64,
                            "dB on a 16x meter",
                        );
                        if name != "white noise" {
                            worst_tp = worst_tp.max(over);
                        }
                        assert!(over < 0.25);
                    }
                }
            }
        }
    }
    show(
        "limiter worst true-peak overshoot except white noise",
        worst_tp as f64,
        "< 0.1 dB",
    );
    assert!(worst_tp < 0.1);
}

#[test]
fn limiter_is_transparent_below_threshold_and_latency_is_exact() {
    for sr in RATES {
        for ms in [0.5, 3.0] {
            let mut l = Limiter::new();
            l.prepare(sr, ms);
            let x = white_noise(20000, 0.5, 4);
            let y: Vec<f32> = x.iter().map(|&v| l.tick(v, v).1).collect();
            let d = l.latency();
            assert!(
                y[d..].iter().zip(&x).all(|(a, b)| a == b),
                "not transparent at {sr}"
            );
        }
    }
}

#[test]
fn gate_hysteresis_and_hold() {
    let sr = 48000.0;
    let mut g = Gate::new();
    g.prepare(sr);
    g.set_threshold(-30.0, 10.0, 60.0);
    g.set_times(1.0, 100.0, 50.0);
    let mut run = |db: f32, ms: f32| {
        let mut v = 0.0;
        for i in 0..(ms * 48.0) as usize {
            v = g.tick(db_to_lin(db) * if i % 2 == 0 { 1.0 } else { -1.0 });
        }
        lin_to_db(v)
    };
    assert!(
        (run(-35.0, 500.0) + 60.0).abs() < 0.1,
        "below threshold stays shut"
    );
    assert!(run(-29.0, 5.0) > -0.1, "opens quickly");
    assert!(
        run(-35.0, 1000.0) > -0.1,
        "stays open inside the hysteresis"
    );
    assert!(run(-80.0, 90.0) > -0.1, "holds");
    assert!(run(-80.0, 1000.0) < -59.0, "then closes");
}

#[test]
fn transient_detector() {
    for sr in RATES {
        let hit = |level: f32| -> Vec<Transient> {
            let mut t = TransientDetector::new();
            t.prepare(sr);
            (0..sr as usize)
                .map(|i| {
                    let s = i as f32 / sr;
                    t.tick(level * (-s * 8.0).exp() * (s * 200.0 * std::f32::consts::TAU).cos())
                })
                .collect()
        };
        let (loud, quiet) = (hit(1.0), hit(0.01));
        let top = |v: &[Transient]| v.iter().map(|t| t.attack_db).fold(0.0, f32::max);
        assert!(top(&loud) > 12.0 && (top(&loud) - top(&quiet)).abs() < 1.5);
        assert_eq!(loud.iter().filter(|t| t.onset).count(), 1);
        // Short hits in quick succession, each a new beginning; and a swell, which is one.
        let onsets = |level: &dyn Fn(f32) -> f32| {
            let mut t = TransientDetector::new();
            t.prepare(sr);
            let wave = |s: f32| (s * 1000.0 * std::f32::consts::TAU).sin();
            (0..sr as usize)
                .filter(|i| {
                    let s = *i as f32 / sr;
                    t.tick(level(s) * wave(s)).onset
                })
                .count()
        };
        assert_eq!(onsets(&|s| (-(s % 0.125) * 300.0).exp()), 8);
        assert_eq!(onsets(&|s| (0.01 * (s * 40.0).exp()).min(1.0)), 1);
        assert!(
            loud[sr as usize / 4..]
                .iter()
                .map(|t| t.sustain_db)
                .fold(0.0, f32::max)
                > 3.0
        );
        // A steady low tone must not modulate the gain.
        let mut t = TransientDetector::new();
        t.prepare(sr);
        let y: Vec<f32> = sine(100.0, sr, sr as usize * 2, 0.5)
            .iter()
            .map(|&x| t.tick(x).attack_db)
            .collect();
        let tail = &y[sr as usize..];
        let ripple = tail.iter().fold(0.0f32, |a, &v| a.max(v))
            - tail.iter().fold(99.0f32, |a, &v| a.min(v));
        show(
            &format!("transient ripple on steady 100 Hz at {sr}"),
            ripple as f64,
            "< 0.3 dB",
        );
        assert!(ripple < 0.3);
    }
}

#[test]
fn dynamics_survive_torture() {
    torture(
        "follower",
        1.1,
        || EnvelopeFollower::new(Detector::Rms),
        |e, x| e.tick(x),
    );
    torture("limiter", 1.0, Limiter::new, |l, x| l.tick(x * 100.0, x).0);
    torture("gate", 1.0, Gate::new, |g, x| g.tick(x));
    torture("transient", 25.0, TransientDetector::new, |t, x| {
        t.tick(x).attack_db
    });
    for release in [
        Release::Fixed { ms: 0.0 },
        Release::Auto { ms: 50.0 },
        Release::Opto,
    ] {
        torture(
            "compressor",
            1.0,
            || {
                let mut c = Compressor::new(Detector::Peak);
                c.set_times(0.0, release);
                c
            },
            |c, x| c.tick(x),
        );
    }
}

/// Both ceilings: clean below their knee, never past full scale, and back within half a second.
#[test]
fn guards_hold_hard_chords() {
    use ct_dsp::guard::*;
    let sr = 48_000.0;
    let mut by_sample = |x: &mut [f32]| {
        let mut g = Guard::new();
        g.prepare(sr);
        x.iter_mut().for_each(|x| *x = g.tick(*x, 0.0).0);
    };
    let mut by_chunk = |x: &mut [f32]| {
        let mut g = ChunkGuard::new();
        x.chunks_mut(32).for_each(|c| g.run(c, &mut [0.0; 32][..c.len()], sr));
    };
    let guards: [&mut dyn FnMut(&mut [f32]); 2] = [&mut by_sample, &mut by_chunk];
    for guard in guards {
        let level = |i: usize| if (4_800..9_600).contains(&i) { 3.0 } else { 0.5 };
        let x: Vec<f32> = sine(110.0, sr, 48_000, 1.0).iter().enumerate().map(|(i, x)| x * level(i)).collect();
        let mut y = x.clone();
        guard(&mut y);
        assert_eq!(x[..4_800], y[..4_800]);
        assert_eq!(x[40_000..], y[40_000..]);
        let top = peak(&y);
        assert!((0.85..1.0).contains(&top), "{top}");
    }
}
