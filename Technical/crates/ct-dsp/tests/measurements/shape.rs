use crate::{RATES, show, torture};
use ct_dsp::measure::*;
use ct_dsp::shape::*;
use std::f64::consts::TAU;

fn alias(f: f32, sr: f32, drive: f32, mut tick: impl FnMut(f32) -> f32) -> f32 {
    let y: Vec<f32> = sine(f, sr, (1 << 16) + 4000, drive)
        .iter()
        .map(|&x| tick(x))
        .skip(4000)
        .collect();
    alias_floor_db(&y, f, sr, 20000.0)
}

fn check_antiderivative<S: Shaper>(name: &str, s: S) {
    for i in -400..400 {
        let x = i as f64 * 0.0193 + 0.0031;
        let h = 1e-5;
        let d = (s.ad(x + h) - s.ad(x - h)) / (2.0 * h);
        assert!(
            (d - s.f(x)).abs() < 1e-4,
            "{name} at {x}: {d} vs {}",
            s.f(x)
        );
    }
    let mut a = Adaa1::new(s);
    for x in [0.0, 1e-30, 0.3, 1.0, -0.7, 5.0] {
        a.tick(x);
        let y = a.tick(x);
        assert!(y.is_finite());
    }
}

#[test]
fn adaa_antiderivatives() {
    check_antiderivative("tanh", Tanh);
    check_antiderivative("algebraic", Algebraic);
    check_antiderivative("hard clip", HardClip);
    check_antiderivative("tube", Tube::new(0.6));
    check_antiderivative("sine fold", SineFold);
    check_antiderivative("triangle fold", TriangleFold);
    let mut a = Adaa1::new(Tanh);
    a.tick(0.5);
    assert!((a.tick(0.5) as f64 - 0.5f64.tanh()).abs() < 1e-7);
    // Changing the curve must not spike.
    let mut a = Adaa1::new(Tube::new(0.0));
    for i in 0..10000 {
        a.set_shape(Tube::new(i as f32 * 1e-4));
        assert!(a.tick(0.5 + 1e-3 * (i as f32).sin()).abs() < 2.0);
    }
}

#[test]
fn adaa_reduces_aliasing() {
    let sr = 48000.0;
    let f = 1244.5;
    let mut a = Adaa1::new(HardClip);
    let naive = alias(f, sr, 10.0, |x| shape(&HardClip, x));
    let ad = alias(f, sr, 10.0, |x| a.tick(x));
    show("hard clip alias, plain", naive as f64, "dB");
    show("hard clip alias, ADAA", ad as f64, "at least 5 dB better");
    assert!(ad < naive - 5.0);
    let mut a = Adaa1::new(HardClip);
    let naive = alias(f, 2.0 * sr, 10.0, |x| shape(&HardClip, x));
    let ad = alias(f, 2.0 * sr, 10.0, |x| a.tick(x));
    show("hard clip alias, plain, 96 kHz", naive as f64, "dB");
    show(
        "hard clip alias, ADAA, 96 kHz",
        ad as f64,
        "at least 12 dB better",
    );
    assert!(ad < naive - 12.0);
    let mut a = Adaa1::new(TriangleFold);
    let naive = alias(f, sr, 3.0, |x| shape(&TriangleFold, x));
    let ad = alias(f, sr, 3.0, |x| a.tick(x));
    show("triangle fold alias, plain", naive as f64, "dB");
    show(
        "triangle fold alias, ADAA",
        ad as f64,
        "at least 5 dB better",
    );
    assert!(ad < naive - 5.0);
}

#[test]
fn adaa_with_oversampling_meets_target() {
    // W1: 5003.3 Hz, +20 dB, ADAA tanh at 4x.
    for sr in [44100.0, 48000.0, 96000.0] {
        for phase in [OversamplePhase::Linear, OversamplePhase::LowLatency] {
            let mut o = Oversampler::new();
            o.prepare(sr, 4, phase);
            let mut a = Adaa1::new(Tanh);
            let d = alias(5003.3, sr, 10.0, |x| o.tick(x, |v| a.tick(v)));
            show(
                &format!("tanh +20 dB, ADAA 4x {phase:?} at {sr}"),
                d as f64,
                "< -75 dB",
            );
            assert!(d < -75.0);
        }
    }
}

#[test]
fn tube_makes_even_harmonics() {
    let sr = 48000.0;
    let x = sine(1000.0, sr, 48000, 0.5);
    let even = |bias: f32| {
        let s = Tube::new(bias);
        let y: Vec<f32> = x.iter().map(|&v| shape(&s, v)).collect();
        goertzel(&y, 2000.0, sr) / goertzel(&y, 1000.0, sr)
    };
    assert!(even(0.0) < 1e-5 && even(0.5) > 0.05);
}

#[test]
fn oversampler_round_trip_and_latency() {
    for factor in [1, 2, 4, 8] {
        let mut o = Oversampler::new();
        o.prepare(48000.0, factor, OversamplePhase::Linear);
        assert_eq!(o.factor(), factor);
        let ir: Vec<f32> = impulse(4096).iter().map(|&x| o.tick(x, |v| v)).collect();
        let at = ir
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .unwrap()
            .0;
        assert_eq!(at, o.latency(), "{factor}x");
        // The impulse contains energy near Nyquist that is rightly removed, so null a 1 kHz tone.
        let x = sine(1000.0, 48000.0, 48000, 0.5);
        o.reset();
        let y: Vec<f32> = x.iter().map(|&x| o.tick(x, |v| v)).collect();
        let l = o.latency();
        let null = snr_db(&x[2000..40000], &y[2000 + l..40000 + l]);
        show(
            &format!("oversampler {factor}x linear latency"),
            l as f64,
            "samples",
        );
        show(
            &format!("oversampler {factor}x linear null"),
            null as f64,
            "> 90 dB",
        );
        assert!(null > 90.0);
        if factor > 1 {
            let mut o = Oversampler::new();
            o.prepare(48000.0, factor, OversamplePhase::LowLatency);
            let ir: Vec<f32> = impulse(8192).iter().map(|&x| o.tick(x, |v| v)).collect();
            let d = phase_delay(response(&ir, 500.0, 48000.0), 500.0, 48000.0);
            show(
                &format!("oversampler {factor}x low-latency delay"),
                d,
                "samples",
            );
            assert!(
                (d - o.latency() as f64).abs() <= 0.51,
                "{d} vs {}",
                o.latency()
            );
            for f in [20.0, 1000.0, 10000.0, 20000.0] {
                assert!(db(response(&ir, f, 48000.0).norm()).abs() < 0.01);
            }
        }
        for f in [20.0, 1000.0, 10000.0, 20000.0] {
            assert!(
                db(response(&ir, f, 48000.0).norm()).abs() < 0.01,
                "{factor}x {f}"
            );
        }
    }
}

#[test]
fn oversampler_stopband() {
    // Images: with a tone in, look at the high-rate signal. Decimation: inject a tone inside.
    let sr = 48000.0f32;
    for phase in [OversamplePhase::Linear, OversamplePhase::LowLatency] {
        for factor in [2usize, 4, 8] {
            let mut o = Oversampler::new();
            o.prepare(sr, factor, phase);
            let hi = sr * factor as f32;
            let mut image = f32::MIN;
            for f in [997.0, 9000.0, 19500.0] {
                o.reset();
                let mut inner = Vec::new();
                for x in sine(f, sr, 20000, 1.0) {
                    o.tick(x, |v| {
                        inner.push(v);
                        v
                    });
                }
                let x = &inner[inner.len() / 5..];
                for k in 1..factor as i32 {
                    for s in [-1.0, 1.0] {
                        let g = k as f32 * sr + s * f;
                        if g < hi * 0.5 {
                            image = image.max(db(goertzel(x, g, hi) as f64) as f32);
                        }
                    }
                }
            }
            let mut fold = f32::MIN;
            let mut f = sr * 0.5465;
            while f < hi * 0.499 {
                o.reset();
                let mut n = 0u64;
                let y: Vec<f32> = (0..12000)
                    .map(|_| {
                        o.tick(0.0, |_| {
                            n += 1;
                            (TAU * f as f64 / hi as f64 * n as f64).sin() as f32
                        })
                    })
                    .collect();
                fold = fold.max(db(rms(&y[4000..]) as f64 * std::f64::consts::SQRT_2) as f32);
                f *= 1.037;
            }
            show(
                &format!("{factor}x {phase:?} worst image"),
                image as f64,
                "< -95 dB",
            );
            show(
                &format!("{factor}x {phase:?} worst fold-back"),
                fold as f64,
                "< -95 dB",
            );
            assert!(
                image < -95.0 && fold < -95.0,
                "{factor}x {phase:?}: {image} {fold}"
            );
        }
    }
}

#[test]
fn hysteresis_loop_level_and_harmonics() {
    let loop_area = |width: f32| {
        let mut h = Hysteresis::new();
        h.set(0.0, width);
        let x = sine(100.0, 48000.0, 960, 0.7);
        let y: Vec<f32> = x.iter().map(|&v| h.tick(v)).collect();
        (481..960)
            .map(|i| (y[i] * (x[i] - x[i - 1])) as f64)
            .sum::<f64>()
            .abs()
    };
    assert!(loop_area(1.0) > 2.0 * loop_area(0.1) && loop_area(1.0) > 0.05);
    let mut last = 0.0;
    for drive in [-6.0, 0.0, 6.0, 12.0] {
        let mut out = Vec::new();
        for sr in [48000.0, 192000.0] {
            let mut h = Hysteresis::new();
            h.prepare(sr);
            h.set(drive, 0.5);
            let y: Vec<f32> = sine(100.0, sr, sr as usize, 0.25)
                .iter()
                .map(|&v| h.tick(v))
                .collect();
            let y = &y[sr as usize / 2..];
            let level = db(goertzel(y, 100.0, sr) as f64 / 0.25);
            assert!(level.abs() < 0.1, "makeup off by {level} dB");
            assert!((y.iter().sum::<f32>() / y.len() as f32).abs() < 1e-3);
            out.push(goertzel(y, 300.0, sr) / goertzel(y, 100.0, sr));
        }
        show(
            &format!("hysteresis third harmonic at {drive} dB drive"),
            out[0] as f64,
            "ratio, rising",
        );
        assert!(
            (out[0] / out[1] - 1.0).abs() < 0.02,
            "rate dependent: {out:?}"
        );
        assert!(out[0] > last);
        last = out[0];
    }
}

#[test]
fn bitcrush_quantises_and_holds() {
    let mut b = Bitcrush::new();
    b.prepare(48000.0);
    b.set(4.0, 12000.0, false);
    let y: Vec<f32> = sine(100.0, 48000.0, 4800, 0.9)
        .iter()
        .map(|&x| b.tick(x))
        .collect();
    assert!(y.iter().all(|v| (v * 8.0).fract() == 0.0));
    assert!(y.chunks(4).all(|c| c.iter().all(|v| *v == c[0])));
    b.set(24.0, 48000.0, false);
    assert!((b.tick(0.123_456) - 0.123_456).abs() < 1e-6);
}

#[test]
fn shapers_survive_torture() {
    torture(
        "adaa tanh",
        1.0,
        || Adaa1::new(Tanh),
        |a, x| a.tick(x * 1e6),
    );
    torture(
        "adaa clip",
        1.0001,
        || Adaa1::new(HardClip),
        |a, x| a.tick(x * 100.0),
    );
    torture(
        "adaa fold",
        1.0001,
        || Adaa1::new(TriangleFold),
        |a, x| a.tick(x * 30.0),
    );
    torture(
        "hysteresis",
        50.0,
        || {
            let mut h = Hysteresis::new();
            h.set(40.0, 1.0);
            h
        },
        |h, x| h.tick(x),
    );
    for phase in [OversamplePhase::Linear, OversamplePhase::LowLatency] {
        for sr in RATES {
            torture(
                "oversampler",
                2.5,
                || {
                    let mut o = Oversampler::new();
                    o.prepare(sr, 8, phase);
                    o
                },
                |o, x| o.tick(if x.is_finite() { x } else { 0.0 }, |v| v),
            );
        }
    }
}

#[test]
fn hysteresis_settings_change_without_a_step() {
    let mut h = Hysteresis::new();
    let x = sine(50.0, 96_000.0, 40_000, 0.5);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let y: Vec<f32> = x
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            if i % 1000 == 500 {
                h.set(0.0, if i % 2000 < 1000 { 0.9 } else { 0.1 });
            }
            h.tick(v)
        })
        .collect();
    let mut still = Hysteresis::new();
    still.set(0.0, 0.9);
    let calm: Vec<f32> = x.iter().map(|&v| still.tick(v)).collect();
    let (moved, calm) = (step(&y), step(&calm));
    show("hysteresis step at a new width", (moved / calm) as f64, "times the steepest step of the sound, < 10");
    assert!(moved < 10.0 * calm);
}
