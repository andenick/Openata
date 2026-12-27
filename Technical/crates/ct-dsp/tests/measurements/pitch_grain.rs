use crate::{RATES, show, torture};
use ct_dsp::grain::*;
use ct_dsp::measure::*;
use ct_dsp::pitch::*;

fn harmonic_tone(
    f: f32,
    sr: f32,
    n: usize,
    harmonics: std::ops::RangeInclusive<usize>,
) -> Vec<f32> {
    let mut x = vec![0.0; n];
    for h in harmonics {
        if f * (h as f32) < sr * 0.45 {
            for (a, b) in x.iter_mut().zip(sine(f * h as f32, sr, n, 0.4 / h as f32)) {
                *a += b;
            }
        }
    }
    x
}

#[test]
fn yin_accuracy() {
    for sr in RATES {
        let mut worst = 0.0f32;
        for f in [55.0, 82.41, 110.0, 261.63, 440.0, 987.77, 1975.5] {
            let mut y = Yin::new();
            y.prepare(sr, 45.0, 2500.0);
            let mut seen = 0;
            for v in harmonic_tone(f, sr, sr as usize / 2, 1..=8) {
                if y.push(v) {
                    let e = y.estimate().expect("voiced");
                    let c = cents(e.hz, f).abs();
                    worst = worst.max(c);
                    assert!(e.clarity > 0.9);
                    seen += 1;
                }
            }
            assert!(seen > 10);
        }
        show(
            &format!("YIN worst error 55 to 1975 Hz at {sr}"),
            worst as f64,
            "< 1 cent",
        );
        assert!(worst < 1.0);
    }
    let sr = 48000.0;
    let mut y = Yin::new();
    y.prepare(sr, 60.0, 1500.0);
    let (mut voiced, mut total) = (0, 0);
    for v in white_noise(480_000, 0.5, 1) {
        if y.push(v) {
            total += 1;
            voiced += y.estimate().is_some() as i32;
        }
    }
    show(
        "YIN noise frames called voiced",
        100.0 * voiced as f64 / total as f64,
        "< 5 %",
    );
    assert!(voiced * 20 < total);
    for v in harmonic_tone(110.0, sr, 24000, 2..=6) {
        y.push(v);
    }
    assert!(
        cents(y.estimate().unwrap().hz, 110.0).abs() < 3.0,
        "missing fundamental"
    );
}

#[test]
fn grain_shifter_pitch() {
    for sr in [44100.0, 48000.0, 96000.0] {
        for ratio in [0.5, 0.84, 1.122_462, 1.498_307, 2.0] {
            let mut g = GrainShifter::new();
            g.prepare(sr, 30.0);
            g.set_ratio(ratio);
            let n = (sr * 2.0) as usize;
            let y: Vec<f32> = harmonic_tone(196.0, sr, n, 1..=5)
                .iter()
                .map(|&v| g.tick(v))
                .collect();
            let c = cents(
                partial_hz(&y[n / 4..], 196.0 * ratio, 1.0, sr),
                196.0 * ratio,
            );
            show(
                &format!("grain shifter ×{ratio} pitch error at {sr}"),
                c as f64,
                "< 3 cents",
            );
            assert!(c.abs() < 3.0, "{ratio} {sr}: {c}");
            let level = rms(&y[n / 4..]) / rms(&harmonic_tone(196.0, sr, n, 1..=5));
            assert!(db(level as f64).abs() < 1.0, "level {level}");
        }
    }
    let mut g = GrainShifter::new();
    g.prepare(48000.0, 20.0);
    show(
        "grain shifter latency, 20 ms window",
        g.latency() as f64 / 48.0,
        "ms",
    );
}

#[test]
fn frequency_shifter_rejects_the_other_sideband() {
    for sr in RATES {
        let mut worst = f64::MIN;
        for f in [25.0, 60.0, 1000.0, 9000.0, 18000.0] {
            let mut s = FreqShifter::new();
            s.prepare(sr);
            s.set_shift(100.0);
            let n = sr as usize;
            let (up, down): (Vec<f32>, Vec<f32>) =
                sine(f, sr, 2 * n, 0.5).iter().map(|&v| s.tick(v)).unzip();
            let (u, d) = (&up[n..], &down[n..]);
            assert!(db(goertzel(u, f + 100.0, sr) as f64 / 0.5).abs() < 0.05);
            assert!(db(goertzel(d, (f - 100.0).abs(), sr) as f64 / 0.5).abs() < 0.05);
            worst = worst.max(db(goertzel(u, (f - 100.0).abs(), sr) as f64 / 0.5));
            worst = worst.max(db(goertzel(d, f + 100.0, sr) as f64 / 0.5));
        }
        show(
            &format!("frequency shifter image, 25 Hz to 18 kHz, at {sr}"),
            worst,
            "< -70 dB",
        );
        assert!(worst < -70.0, "{worst}");
    }
}

#[test]
fn drift_has_unit_spread() {
    for sr in RATES {
        let mut d = Drift::new(3);
        d.prepare(sr, 4.0);
        let y: Vec<f32> = (0..(sr * 60.0) as usize).map(|_| d.tick()).collect();
        assert!((rms(&y) - 1.0).abs() < 0.25, "{}", rms(&y));
    }
}

#[test]
fn grains_reproduce_and_transpose() {
    let sr = 48000.0;
    let mut g = GrainEngine::new(1);
    g.prepare(sr, 2.0);
    g.params = GrainParams {
        size_s: 0.1,
        density_hz: 40.0,
        ..Default::default()
    };
    let x = sine(500.0, sr, 144_000, 0.5);
    let y: Vec<f32> = x.iter().map(|&v| g.tick(v, v).0).collect();
    let y = &y[144_000 - 65536..];
    let level = db(goertzel(y, 500.0, sr) as f64 / 0.5);
    let side = [460.0, 540.0]
        .map(|f| db(goertzel(y, f, sr) as f64 / 0.5))
        .into_iter()
        .fold(f64::MIN, f64::max);
    show("grain cloud level error", level, "±0.1 dB");
    show("grain cloud sidebands at the grain rate", side, "< -80 dB");
    assert!(level.abs() < 0.1 && side < -80.0);

    // Transposed by a fifth with random timing: energy moves to 750 Hz.
    let mut g = GrainEngine::new(2);
    g.prepare(sr, 2.0);
    g.params = GrainParams {
        pitch: 1.5,
        spray_s: 0.3,
        jitter: 0.5,
        ..Default::default()
    };
    let y: Vec<f32> = x.iter().map(|&v| g.tick(v, v).0).collect();
    let (b, bins) = (spectrum(&y[60000..]), y.len() - 60000);
    let at = |lo: f32, hi: f32| {
        let k = bins as f32 / sr;
        b[(lo * k) as usize..(hi * k) as usize]
            .iter()
            .map(|v| v * v)
            .sum::<f64>()
    };
    assert!(at(720.0, 780.0) > 100.0 * at(470.0, 530.0));
}

#[test]
fn grain_level_is_steady_over_density() {
    let sr = 48000.0;
    let mut levels = Vec::new();
    for density in [10.0, 40.0, 160.0, 640.0] {
        let mut g = GrainEngine::new(1);
        g.prepare(sr, 4.0);
        g.params = GrainParams {
            size_s: 0.2,
            density_hz: density,
            spray_s: 1.0,
            jitter: 1.0,
            ..Default::default()
        };
        let y: Vec<f32> = white_noise(480_000, 0.5, 5)
            .iter()
            .map(|&v| g.tick(v, v).0)
            .collect();
        let l = db(rms(&y[240_000..]) as f64);
        show(
            &format!("scattered grain level at {density}/s"),
            l,
            "within 2 dB",
        );
        levels.push(l);
        assert!(g.active() <= GrainEngine::MAX_GRAINS);
    }
    let (lo, hi) = levels
        .iter()
        .fold((99.0f64, -99.0f64), |a, &l| (a.0.min(l), a.1.max(l)));
    assert!(hi - lo < 2.0, "{levels:?}");
}

#[test]
fn pitch_and_grain_survive_torture() {
    torture(
        "grain shifter",
        3.0,
        || {
            let mut g = GrainShifter::new();
            g.set_ratio(4.0);
            g
        },
        |g, x| g.tick(x),
    );
    torture(
        "grain shifter down",
        3.0,
        || {
            let mut g = GrainShifter::new();
            g.set_ratio(0.25);
            g
        },
        |g, x| g.tick(x),
    );
    torture(
        "frequency shifter",
        8.0,
        || {
            let mut g = FreqShifter::new();
            g.set_shift(5000.0);
            g
        },
        |g, x| g.tick(x).0,
    );
    let wild = GrainParams {
        position_s: 0.0,
        spray_s: 9.0,
        size_s: 2.0,
        density_hz: 1000.0,
        jitter: 1.0,
        pitch: 8.0,
        pitch_spread: 24.0,
        pan_spread: 1.0,
        reverse: 0.5,
        shape: 1.0,
    };
    torture(
        "grains",
        30.0,
        || {
            let mut g = GrainEngine::new(1);
            g.prepare(48000.0, 0.5);
            g.params = wild;
            g
        },
        |g, x| g.tick(x, x).0,
    );
    let mut y = Yin::new();
    for (_, x) in torture_signals(24000) {
        for v in x {
            y.push(v);
            assert!(y.estimate().is_none_or(|e| e.hz.is_finite()));
        }
    }
    let _ = GrainEngine::new(1).tick(1.0, 1.0);
}

#[test]
fn zero_shift_is_flat() {
    for sr in RATES {
        let mut s = FreqShifter::new();
        s.prepare(sr);
        let ir: Vec<f32> = impulse(sr as usize * 2)
            .iter()
            .map(|&x| s.tick(x).0)
            .collect();
        for f in [20.0, 100.0, 1000.0, 10000.0, 20000.0] {
            assert!(db(response(&ir, f, sr).norm()).abs() < 0.05);
        }
    }
}

/// Long periods widen the search around each multiple, which once read past the end.
#[test]
fn yin_stays_inside_its_buffers_at_every_pitch() {
    for sr in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
        for low in [27.0f32, 60.0, 100.0] {
            let mut y = Yin::new();
            y.prepare(sr, low, 1000.0);
            let mut p = 0.0f32;
            let n = y.latency() * 24;
            for i in 0..n {
                let hz = low * 0.9 * 6.0f32.powf(i as f32 / n as f32);
                p = (p + hz / sr).fract();
                y.push((p * std::f32::consts::TAU).sin() * 0.5);
            }
        }
    }
}
