use crate::{RATES, show, torture};
use ct_dsp::measure::*;
use ct_dsp::spectral::*;

#[test]
fn stft_reconstructs_perfectly() {
    for (size, overlap) in [(64, 2), (512, 4), (2048, 4), (4096, 8), (1024, 16)] {
        let mut s = Stft::new();
        s.prepare(48000.0, size, overlap);
        assert_eq!(
            (s.latency(), s.bins(), s.hop()),
            (size, size / 2 + 1, size / overlap)
        );
        let x = white_noise(30000, 0.5, 1);
        let y: Vec<f32> = x.iter().map(|&v| s.tick(v, |_| {})).collect();
        let snr = snr_db(&x[size..20000], &y[2 * size..20000 + size]);
        show(
            &format!("STFT {size}/{overlap} reconstruction"),
            snr as f64,
            "> 120 dB",
        );
        assert!(snr > 120.0, "{snr}");
    }
    let mut s = StereoStft::new();
    s.prepare(48000.0, 1024, 4);
    let x = white_noise(8000, 0.5, 1);
    let y: Vec<(f32, f32)> = x
        .iter()
        .map(|&v| s.tick(v, -v, |l, r| l.swap_with_slice(r)))
        .collect();
    assert!(
        y[4000..]
            .iter()
            .zip(&x[4000 - 1024..])
            .all(|(a, b)| (a.0 + b).abs() < 1e-5 && (a.1 - b).abs() < 1e-5)
    );
}

#[test]
fn stft_bins_can_filter_and_measure() {
    let sr = 48000.0;
    let mut s = Stft::new();
    s.prepare(sr, 2048, 4);
    let k = s.amplitude_scale();
    let (mut level, bin) = (0.0, 64);
    let f = s.bin_hz(bin);
    let x: Vec<f32> = sine(f, sr, 48000, 0.25)
        .iter()
        .zip(sine(9000.0, sr, 48000, 0.25))
        .map(|(a, b)| a + b)
        .collect();
    let y: Vec<f32> = x
        .iter()
        .map(|&v| {
            s.tick(v, |b| {
                level = b[bin].norm() * k;
                b[200..].fill(Default::default());
            })
        })
        .collect();
    assert!((level - 0.25).abs() < 1e-3, "{level}");
    let y = &y[8000..];
    assert!((goertzel(y, f, sr) - 0.25).abs() < 1e-3 && goertzel(y, 9000.0, sr) < 1e-5);
}

#[test]
fn phase_vocoder_pitch_level_and_null() {
    let sr = 48000.0;
    let x = sine(440.0, sr, 96000, 0.5);
    let mut worst = (0.0f32, f32::MIN, 0.0f64);
    for ratio in [0.5, 0.75, 0.943_874, 1.059_463, 1.5, 2.0, 3.0] {
        let mut p = PhaseVocoder::<1>::new();
        p.prepare(sr, 2048);
        p.set_ratio(ratio);
        let y: Vec<f32> = x.iter().map(|&v| p.tick(v)).collect();
        let y = &y[96000 - 65536..];
        let c = cents(partial_hz(y, 440.0 * ratio, 2.0, sr), 440.0 * ratio);
        // Spurs: everything that is not the shifted sine.
        let spur = {
            let s = spectrum(y);
            let b = (440.0 * ratio / sr * 65536.0) as usize;
            let m = s
                .iter()
                .enumerate()
                .filter(|(i, _)| i.abs_diff(b) > 10)
                .map(|(_, v)| *v)
                .fold(0.0, f64::max);
            db(m / goertzel(y, 440.0 * ratio, sr) as f64) as f32
        };
        let level = db(goertzel(y, 440.0 * ratio, sr) as f64 / 0.5);
        show(
            &format!("phase vocoder ×{ratio} pitch error"),
            c as f64,
            "< 1 cent",
        );
        show(
            &format!("phase vocoder ×{ratio} worst spur"),
            spur as f64,
            "< -60 dB",
        );
        show(
            &format!("phase vocoder ×{ratio} level error"),
            level,
            "< 0.5 dB",
        );
        worst = (
            worst.0.max(c.abs()),
            worst.1.max(spur),
            worst.2.max(level.abs()),
        );
    }
    assert!(
        worst.0 < 1.0 && worst.1 < -60.0 && worst.2 < 0.5,
        "{worst:?}"
    );
    let mut p = PhaseVocoder::<1>::new();
    p.prepare(sr, 2048);
    let n = white_noise(60000, 0.5, 3);
    let y: Vec<f32> = n.iter().map(|&v| p.tick(v)).collect();
    let l = p.latency();
    let snr = snr_db(&n[4096..50000], &y[4096 + l..50000 + l]);
    show("phase vocoder null at ratio 1", snr as f64, "> 100 dB");
    assert!(snr > 100.0);
}

#[test]
fn phase_vocoder_keeps_attacks_and_stereo() {
    let sr = 48000.0;
    let mut p = PhaseVocoder::<1>::new();
    p.prepare(sr, 2048);
    p.set_ratio(1.5);
    let x: Vec<f32> = (0..96000)
        .map(|i| if i % 12000 < 4 { 1.0 } else { 0.0 })
        .collect();
    let y: Vec<f32> = x.iter().map(|&v| p.tick(v)).collect();
    show(
        "phase vocoder click ×1.5 peak",
        peak(&y[12000..]) as f64,
        "> 0.5",
    );
    assert!(peak(&y[12000..]) > 0.5);
    // A source panned to one side keeps its level ratio and phase.
    let mut p = StereoPhaseVocoder::new();
    p.prepare(sr, 2048);
    p.set_ratio(1.26);
    let y: Vec<(f32, f32)> = white_noise(96000, 0.5, 9)
        .iter()
        .map(|&v| p.tick(v, -0.5 * v))
        .collect();
    assert!(y[8000..].iter().all(|(l, r)| (r + 0.5 * l).abs() < 1e-4));
}

#[test]
fn freeze_sustains_level_and_pitch() {
    let sr = 48000.0;
    let mut f = SpectralFreeze::new(1);
    f.prepare(sr, 4096);
    f.set_drift(0.0);
    for v in sine(440.0, sr, 30000, 0.5) {
        f.tick(v);
    }
    f.set_frozen(true);
    // The capture happens at the next frame, while the note still sounds.
    for v in &sine(440.0, sr, 60000, 0.5)[30000..32000] {
        f.tick(*v);
    }
    let y: Vec<f32> = (0..480_000).map(|_| f.tick(0.0)).collect();
    let end = &y[480_000 - 65536..];
    let level = db(goertzel(end, 440.0, sr) as f64 / 0.5);
    let c = cents(partial_hz(end, 440.0, 1.0, sr), 440.0);
    show("freeze level after 10 s", level, "±0.2 dB");
    show("freeze pitch after 10 s", c as f64, "±1 cent");
    assert!(level.abs() < 0.2 && c.abs() < 1.0);
    f.set_frozen(false);
    let y: Vec<f32> = (0..20000).map(|_| f.tick(0.0)).collect();
    assert!(peak(&y[10000..]) < 1e-6);
}

#[test]
fn analyzer_reads_levels() {
    for sr in RATES {
        let mut a = SpectrumAnalyzer::new();
        a.prepare(sr, 8192);
        let f = a.bin_hz(700);
        for v in sine(f, sr, 20000, 0.1) {
            a.push(v);
        }
        a.update(1.0);
        assert!((a.levels_db()[700] + 20.0).abs() < 0.01);
        assert!((a.level_between(f * 0.9, f * 1.1) + 20.0).abs() < 0.01);
        assert!(a.level_between(f * 3.0, f * 4.0) < -100.0);
        for _ in 0..8192 {
            a.push(0.0);
        }
        a.update(3.0);
        assert!((a.levels_db()[700] + 23.0).abs() < 0.01);
    }
}

#[test]
fn spectral_survives_torture() {
    torture("stft", 2.0, Stft::new, |s, x| s.tick(x, |_| {}));
    for r in [0.25, 1.7, 4.0] {
        torture(
            "vocoder",
            6.0,
            || {
                let mut p = PhaseVocoder::<1>::new();
                p.prepare(48000.0, 512);
                p.set_ratio(r);
                p
            },
            |s, x| s.tick(x),
        );
    }
    torture(
        "freeze",
        6.0,
        || {
            let mut f = SpectralFreeze::new(1);
            f.set_frozen(true);
            f.set_drift(1.0);
            f
        },
        |s, x| s.tick(x),
    );
}

#[test]
fn phase_vocoder_keeps_chords_balanced() {
    let sr = 48000.0;
    let notes = [220.0, 277.18, 329.63, 440.0, 1046.5, 3520.0];
    let x: Vec<f32> = (0..96000)
        .map(|i| {
            notes
                .iter()
                .map(|f| 0.1 * (std::f64::consts::TAU * f * i as f64 / sr as f64).sin() as f32)
                .sum()
        })
        .collect();
    let mut p = PhaseVocoder::<1>::new();
    p.prepare(sr, 4096);
    p.set_ratio(1.334_84);
    let y: Vec<f32> = x.iter().map(|&v| p.tick(v)).collect();
    let y = &y[96000 - 65536..];
    let mut worst = 0.0f64;
    for f in notes {
        let want = f as f32 * 1.334_84;
        worst = worst.max(db(goertzel(y, want, sr) as f64 / 0.1).abs());
        assert!(cents(partial_hz(y, want, 0.3, sr), want).abs() < 1.0);
    }
    show(
        "phase vocoder partial level error in a chord",
        worst,
        "< 1 dB",
    );
    assert!(worst < 1.0);
}
