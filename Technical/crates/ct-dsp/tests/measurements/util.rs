use crate::{RATES, show};
use ct_dsp::measure::*;
use ct_dsp::util::*;

#[test]
fn conversions() {
    assert!((db_to_lin(6.0206) - 2.0).abs() < 1e-4);
    assert!((lin_to_db(0.5) + 6.0206).abs() < 1e-3);
    assert_eq!(lin_to_db(0.0), -200.0);
    assert!((midi_to_hz(69.0) - 440.0).abs() < 1e-4);
    assert!((midi_to_hz(60.0) - 261.6256).abs() < 1e-3);
    assert!((hz_to_midi(880.0) - 81.0).abs() < 1e-5);
    assert!((semitones_to_ratio(12.0) - 2.0).abs() < 1e-6);
}

#[test]
fn fast_math_error_is_as_documented() {
    let (mut t, mut t3, mut s, mut r) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for i in -200_000..=200_000 {
        let x = i as f64 * 1e-4;
        let e = (fast_tanh(x as f32) as f64 - (x as f32 as f64).tanh()).abs();
        t = t.max(e);
        if x.abs() < 3.0 {
            t3 = t3.max(e);
        }
        let p = x / 20.0;
        s = s.max(
            (sin_turns(p as f32) as f64 - (std::f64::consts::TAU * p as f32 as f64).sin()).abs(),
        );
        let a = p * std::f64::consts::TAU;
        r = r.max((fast_sin(a as f32) as f64 - (a as f32 as f64).sin()).abs());
    }
    show("fast_tanh max error", t, "< 1e-4");
    eprintln!("MEASURED fast_tanh |x|<3 {t3:.2e}, sin_turns {s:.2e}, fast_sin {r:.2e}");
    assert!(t < 1e-4 && t3 < 2e-6 && s < 4e-7 && r < 1e-6);
}

fn slope_db_per_octave(color: NoiseColor, sr: f32) -> (f64, f64) {
    let mut n = Noise::new(5);
    n.prepare(sr);
    let x: Vec<f32> = (0..1 << 20).map(|_| n.tick(color)).collect();
    let mags = spectrum(&x);
    let bin = sr as f64 / x.len() as f64;
    // Mean power density per octave from 62.5 Hz to 8 kHz.
    let oct: Vec<f64> = (0..7)
        .map(|o| {
            let lo = (62.5 * f64::powi(2.0, o) / bin) as usize;
            10.0 * (mags[lo..2 * lo].iter().map(|m| m * m).sum::<f64>() / lo as f64).log10()
        })
        .collect();
    ((oct[6] - oct[0]) / 6.0, rms(&x) as f64)
}

#[test]
fn noise_slopes() {
    for sr in RATES {
        for (c, want) in [
            (NoiseColor::White, 0.0),
            (NoiseColor::Pink, -3.01),
            (NoiseColor::Brown, -6.02),
        ] {
            let (slope, level) = slope_db_per_octave(c, sr);
            show(&format!("{c:?} noise slope at {sr}"), slope, "±0.15 dB/oct");
            assert!((slope - want).abs() < 0.15, "{c:?} {slope}");
            let expect = if c == NoiseColor::White { 0.577 } else { 0.2 };
            assert!((level / expect - 1.0).abs() < 0.12, "{c:?} rms {level}");
        }
    }
}

#[test]
fn rng_is_uniform_and_repeatable() {
    let (mut a, mut b) = (Rng::new(9), Rng::new(9));
    let x: Vec<f32> = (0..200_000).map(|_| a.uniform()).collect();
    assert!((0..1000).all(|i| b.uniform() == x[i]));
    assert!(x.iter().all(|v| (0.0..1.0).contains(v)));
    let mean = x.iter().sum::<f32>() / x.len() as f32;
    assert!((mean - 0.5).abs() < 0.003);
    let g: Vec<f32> = (0..200_000).map(|_| a.gaussian()).collect();
    assert!((rms(&g) - 1.0).abs() < 0.01);
}

#[test]
fn dc_block_and_smoothers() {
    for sr in RATES {
        let mut d = DcBlock::new();
        d.prepare(sr);
        let g = gain_at(5.0, sr, sr as usize, |x| d.tick(x)).norm();
        assert!((db(g) + 3.01).abs() < 0.02, "corner {}", db(g));
        let mut d = DcBlock::new();
        d.prepare(sr);
        let last = (0..sr as usize * 2).map(|_| d.tick(1.0)).last().unwrap();
        assert!(last.abs() < 1e-6);

        let mut s = OnePoleSmoother::new(0.0);
        s.prepare(sr, 10.0);
        let n = (0.01 * sr) as usize;
        let v = (0..n).map(|_| s.tick(1.0)).last().unwrap();
        assert!((v - 0.632).abs() < 0.002, "{v}");

        let mut r = Ramp::new(0.0);
        r.prepare(sr, 10.0);
        r.set_target(0.3);
        let n = (0.01 * sr).round() as usize;
        let y: Vec<f32> = (0..n).map(|_| r.tick()).collect();
        assert!(y[n - 2] < 0.3 && y[n - 1] == 0.3 && !r.is_moving());
    }
}

#[test]
fn pan_laws_and_mid_side() {
    for i in -100..=100 {
        let p = i as f32 / 100.0;
        let (l, r) = PanLaw::EqualPower.gains(p);
        assert!((l * l + r * r - 1.0).abs() < 1e-6);
        let (l, r) = PanLaw::Linear.gains(p);
        assert!((l + r - 1.0).abs() < 1e-6);
    }
    assert!((lin_to_db(PanLaw::Minus4_5.gains(0.0).0) + 4.515).abs() < 0.01);
    assert_eq!(PanLaw::Balance.gains(0.0), (1.0, 1.0));
    let (m, s) = ms_encode(0.25, -0.5);
    assert_eq!(ms_decode(m, s), (0.25, -0.5));
}

#[test]
fn measurement_helpers_are_themselves_right() {
    let sr = 48000.0;
    let x: Vec<f32> = sine(1000.7, sr, 65536, 0.5)
        .iter()
        .zip(sine(2001.4, sr, 65536, 0.005))
        .map(|(a, b)| a + b)
        .collect();
    assert!((goertzel(&x, 1000.7, sr) - 0.5).abs() < 1e-5);
    assert!((thd(&x, 1000.7, sr, 5) - 0.01).abs() < 1e-5);
    assert!(cents(partial_hz(&x, 1010.0, 1.0, sr), 1000.7).abs() < 0.01);
    let noise = white_noise(96000, 1.0, 1);
    let ir: Vec<f32> = noise
        .iter()
        .enumerate()
        .map(|(i, v)| v * 10f32.powf(-3.0 * i as f32 / (0.8 * sr)))
        .collect();
    assert!((rt60(&ir, sr) - 0.8).abs() < 0.01);
}

/// The limits written at the fast functions, over every range a level can have.
#[test]
fn fast_functions_keep_their_accuracy() {
    let (mut log, mut db, mut exp, mut lin) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for i in 0..400_000 {
        let e = -100.0 + 0.0005 * i as f64;
        let x = e.exp2() as f32;
        log = log.max((fast_log2(x) as f64 - (x as f64).log2()).abs());
        // Relative to the level where that is large: no f32 is finer than that.
        let want = 10.0 * (x as f64).log10();
        db = db.max((fast_power_db(x) as f64 - want).abs() / want.abs().max(30.0));
        let e = e as f32;
        exp = exp.max((fast_exp2(e) as f64 / (e as f64).exp2() - 1.0).abs());
        lin = lin.max((fast_db_to_lin(e) as f64 / 10f64.powf(e as f64 / 20.0) - 1.0).abs());
    }
    show("fast_log2 error * 1e6", log * 1e6, "< 10");
    show("fast_exp2 relative error * 1e6", exp * 1e6, "< 1");
    show("fast_power_db error per dB * 1e6", db * 1e6, "< 1");
    show("fast_db_to_lin relative error * 1e6", lin * 1e6, "< 3");
    assert!(log < 1e-5 && exp < 1e-6 && db < 1e-6 && lin < 3e-6);
    assert!(fast_exp2(-1000.0) > 0.0 && fast_exp2(-1000.0) < 1e-37);
}
