use crate::*;
use std::f64::consts::TAU;

const SR: f32 = 48_000.0;

fn sine(hz: f64, amp: f64, secs: f64, sr: f32) -> Vec<f32> {
    (0..(secs * sr as f64) as usize).map(|i| (amp * (TAU * hz * i as f64 / sr as f64).sin()) as f32).collect()
}
fn noise(n: usize, seed: u32) -> Vec<f32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            0.5 * (s as f64 / u32::MAX as f64 * 2.0 - 1.0) as f32
        })
        .collect()
}
fn near(a: Option<f64>, b: f64, tol: f64) {
    let a = a.expect("a value");
    assert!((a - b).abs() <= tol, "{a} is not within {tol} of {b}");
}

/// EBU Tech 3341, test 1 and 2: a stereo 1 kHz sine at -23 and -33 dBFS peak reads the same in LUFS.
#[test]
fn ebu_reference_tone_at_every_sample_rate() {
    for sr in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for level in [-23.0, -33.0] {
            let x = sine(1000.0, 10f64.powf(level / 20.0), 20.0, sr);
            let r = analyse(&x, &x, sr);
            near(r.integrated_lufs, level, 0.1);
            near(r.momentary_max_lufs, level, 0.1);
            near(r.short_term_max_lufs, level, 0.1);
        }
    }
}

/// EBU Tech 3341, test 3: quiet passages fall below the relative gate.
#[test]
fn quiet_passages_are_gated() {
    let tone = |db: f64, s: f64| sine(1000.0, 10f64.powf(db / 20.0), s, SR);
    let x = [tone(-36.0, 10.0), tone(-23.0, 60.0), tone(-36.0, 10.0)].concat();
    near(analyse(&x, &x, SR).integrated_lufs, -23.0, 0.1);
}

#[test]
fn levels_of_a_sine() {
    let x = sine(997.0, 1.0, 2.0, SR);
    let r = analyse(&x, &x, SR);
    near(r.rms_dbfs, -3.01, 0.01);
    near(r.crest_db, 3.01, 0.02);
    near(r.bands[5].db, -3.01, 0.05);
    near(r.third_octaves[17].1, -3.01, 0.05);
    assert!(r.bands[7].db.is_none_or(|d| d < -60.0));
    assert_eq!(r.short_term_max_lufs, None);
}

/// A quarter-rate sine sampled 45 degrees off its crest hides 3 dB between the samples. It fades
/// in and out because an abrupt edge really does overshoot.
#[test]
fn true_peak_sees_between_samples() {
    let x: Vec<f32> = (0..48_000).map(|i| ((i.min(48_000 - i) as f64 / 4800.0).min(1.0) * (TAU * (i as f64 / 4.0 + 0.125)).sin()) as f32).collect();
    let r = analyse(&x, &x, SR);
    near(r.sample_peak_dbfs, -3.01, 0.01);
    near(r.true_peak_dbtp, 0.0, 0.1);
}

#[test]
fn skipping_quiet_parts_finds_the_same_peak() {
    let full = |x: &[f32]| {
        let mut m = ct_dsp::meter::TruePeak::new();
        x.iter().chain(&[0.0; 16]).fold(0.0f32, |p, &v| p.max(m.tick(v))) as f64
    };
    for seed in 1..60 {
        // Bursts of noise and of tones near the top, whose peaks lie between the samples.
        let (mut x, tone) = (noise(3000 + seed as usize * 7, seed), sine(11_000.0 + 150.0 * seed as f64, 0.5, 0.1, SR));
        for (i, v) in x.iter_mut().enumerate() {
            let loud = (i / (40 + seed as usize)).is_multiple_of(5);
            *v = (if seed % 2 == 0 { *v } else { tone[i] }) * if loud { 1.0 } else { 0.05 };
        }
        let y: Vec<f32> = x.iter().rev().map(|v| v * 0.9).collect();
        assert_eq!(levels::true_peak(&x, &y, &|| true), Some(full(&x).max(full(&y))), "{seed}");
    }
}

#[test]
fn stereo_relations() {
    let (a, b) = (noise(96_000, 1), noise(96_000, 77));
    let inv: Vec<f32> = a.iter().map(|x| -x).collect();
    let half: Vec<f32> = a.iter().map(|x| x * 0.5).collect();
    let mono = analyse(&a, &a, SR);
    assert_eq!((mono.correlation, mono.side_to_mid_db), (Some(1.0), None));
    assert_eq!(analyse(&a, &inv, SR).correlation, Some(-1.0));
    near(analyse(&a, &b, SR).correlation, 0.0, 0.03);
    near(analyse(&a, &b, SR).side_to_mid_db, 0.0, 0.2);
    near(analyse(&a, &half, SR).balance_db, -6.02, 0.01);
    near(analyse(&a, &inv, SR).correlation_below_120hz, -1.0, 0.001);
}

#[test]
fn band_powers_add_up_to_the_whole() {
    let x = noise(48_000, 5);
    let r = analyse(&x, &x, SR);
    let sum: f64 = r.bands.iter().filter_map(|b| b.db).map(|d| 10f64.powf(d / 10.0)).sum();
    // White noise up to 24 kHz: 20 kHz of it lies inside the bands.
    near(Some(10.0 * sum.log10()), r.rms_dbfs.unwrap() + 10.0 * (20.0f64 / 24.0).log10(), 0.1);
}

#[test]
fn pitch_is_named_and_noise_has_none() {
    for (hz, name) in [(55.0, "A0"), (261.63, "C3"), (440.0, "A3"), (1760.0, "A5")] {
        let x: Vec<f32> = (1..=5).map(|h| sine(hz * h as f64, 0.3 / h as f64, 1.0, SR)).reduce(|a, b| a.iter().zip(&b).map(|(a, b)| a + b).collect()).unwrap();
        let p = analyse(&x, &x, SR).pitch.unwrap_or_else(|| panic!("no pitch at {hz}"));
        assert_eq!(p.note, name);
        assert!((1200.0 * (p.hz / hz).log2()).abs() < 3.0, "{} for {hz}", p.hz);
    }
    assert_eq!(analyse(&noise(48_000, 3), &noise(48_000, 4), SR).pitch, None);
}

#[test]
fn onsets_count_hits() {
    let mut x = vec![0.0f32; 96_000];
    for k in 0..8 {
        for (i, v) in noise(4000, k + 1).iter().enumerate() {
            x[k as usize * 12_000 + 500 + i] = v * (-(i as f32) / 800.0).exp();
        }
    }
    assert_eq!(analyse(&x, &x, SR).onsets, 8);
    assert_eq!(analyse(&sine(200.0, 0.5, 1.0, SR), &sine(200.0, 0.5, 1.0, SR), SR).onsets, 1);
}

#[test]
fn silence_empty_and_tiny_inputs_give_none_not_infinity() {
    for n in [0, 1, 100, 48_000] {
        let r = analyse(&vec![0.0; n], &vec![0.0; n], SR);
        assert!(r.is_silent() && r.integrated_lufs.is_none() && r.correlation.is_none() && r.centroid_hz.is_none());
        assert_eq!(r.warnings(), ["Silent."]);
        let text = serde_json::to_string(&r).unwrap();
        assert_eq!(serde_json::from_str::<Report>(&text).unwrap(), r);
    }
    let click = [1.0f32];
    assert!(analyse(&click, &click, SR).integrated_lufs.is_some());
}

/// Gain alone must not look like a change of tone.
#[test]
fn gain_is_loudness_not_tone() {
    let x = noise(96_000, 9);
    let y: Vec<f32> = x.iter().map(|v| v * 0.5).collect();
    let d = compare(&analyse(&x, &x, SR), &analyse(&y, &y, SR));
    near(d.loudness_lu, -6.02, 0.01);
    assert!(d.bands.iter().all(|b| b.matched_db.is_some_and(|m| m.abs() < 0.03)));
    assert_eq!(d.observations, ["6.0 LU quieter overall."]);
}

#[test]
fn a_cut_is_described_where_it_is() {
    let parts = |g: f64| -> Vec<f32> {
        let freqs = [70.0, 140.0, 283.0, 565.0, 1131.0, 2262.0, 4525.0];
        let all: Vec<Vec<f32>> = freqs.iter().map(|&f| sine(f, if f == 283.0 { 0.1 * g } else { 0.1 }, 2.0, SR)).collect();
        (0..all[0].len()).map(|i| all.iter().map(|v| v[i]).sum()).collect()
    };
    let (a, b) = (parts(1.0), parts(10f64.powf(-6.0 / 20.0)));
    let d = compare(&analyse(&a, &a, SR), &analyse(&b, &b, SR));
    let said = d.observations.join(" ");
    assert!(said.contains("dB less at 200-400 Hz after matching loudness."), "{said}");
    near(d.bands[3].db, -6.0, 0.05);
}

/// Numbers about sound nobody hears would only mislead.
#[test]
fn inaudible_bands_have_no_difference() {
    let with_hiss = |g: f32| -> Vec<f32> { sine(70.0, 0.5, 2.0, SR).iter().zip(noise(96_000, 4)).map(|(s, n)| s + g * n).collect() };
    let (a, b) = (with_hiss(2e-4), with_hiss(4e-4));
    let d = compare(&analyse(&a, &a, SR), &analyse(&b, &b, SR));
    assert!(d.bands[8].db.is_none() && d.bands[1].db.is_some());
    assert_eq!(d.observations.len(), 1, "{:?}", d.observations);
    let c = with_hiss(3e-2);
    assert!(compare(&analyse(&a, &a, SR), &analyse(&c, &c, SR)).bands[8].db.is_some_and(|x| x > 20.0));
}

#[test]
fn stops_when_asked() {
    let x = noise(48_000, 2);
    assert!(analyse_while(&x, &x, SR, &|| false).is_none());
}

/// Not a benchmark, a tripwire: the bridge measures up to 30 s at a time.
#[test]
#[ignore]
fn speed() {
    let x = noise(30 * 48_000, 2);
    let t = std::time::Instant::now();
    analyse(&x, &x, SR);
    println!("30 s of stereo in {:?}", t.elapsed());
}
