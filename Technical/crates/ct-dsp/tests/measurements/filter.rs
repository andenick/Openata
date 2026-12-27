use crate::{RATES, show, torture};
use ct_dsp::Complex;
use ct_dsp::filter::*;
use ct_dsp::measure::*;
use ct_dsp::util::Rng;

/// Largest difference in dB between the claimed and measured response over a frequency grid.
fn response_error(sr: f32, claim: impl Fn(f32) -> f32, mut tick: impl FnMut(f32) -> f32) -> f64 {
    let n = (sr * 1.5) as usize;
    let ir: Vec<f32> = impulse(n).iter().map(|&x| tick(x)).collect();
    [30.0, 100.0, 440.0, 1000.0, 3000.0, 8000.0, 15000.0, 20000.0]
        .iter()
        .map(|&f| {
            let (a, b) = (response(&ir, f, sr).norm(), claim(f) as f64);
            if a.max(b) < 1e-4 {
                0.0
            } else {
                (db(a) - db(b)).abs()
            }
        })
        .fold(0.0, f64::max)
}

const MODES: [SvfMode; 8] = [
    SvfMode::Lowpass,
    SvfMode::Highpass,
    SvfMode::Bandpass,
    SvfMode::Notch,
    SvfMode::Allpass,
    SvfMode::Peak,
    SvfMode::LowShelf,
    SvfMode::HighShelf,
];

#[test]
fn svf_matches_its_drawn_response() {
    let mut worst = 0.0f64;
    for sr in RATES {
        for mode in MODES {
            for (f, q) in [(50.0, 0.7), (1000.0, 5.0), (9000.0, 0.7)] {
                let mut s = Svf::new();
                s.prepare(sr);
                s.set(mode, f, q, 9.0);
                let c = s.clone();
                worst = worst.max(response_error(sr, |f| c.magnitude_at(f), |x| s.tick(x)));
            }
        }
    }
    show("SVF drawn vs measured response", worst, "< 0.05 dB");
    assert!(worst < 0.05);
}

#[test]
fn svf_cutoff_and_gains() {
    let mut worst = 0.0f32;
    for sr in RATES {
        for f in [20.0, 100.0, 1000.0, 5000.0, 18000.0] {
            let mut s = Svf::new();
            s.prepare(sr);
            s.set(SvfMode::Lowpass, f, 10.0, 0.0);
            assert!((db(s.magnitude_at(f) as f64) - 20.0).abs() < 1e-3);
            s.set(SvfMode::Bandpass, f, 10.0, 0.0);
            // Locate the peak of the measured impulse response.
            let ir: Vec<f32> = impulse((sr * 2.0) as usize)
                .iter()
                .map(|&x| s.tick(x))
                .collect();
            let m = |k: f32| response(&ir, f * k, sr).norm();
            let (a, b, c) = (m(0.99), m(1.0), m(1.01));
            let off = 0.5 * (a - c) / (a - 2.0 * b + c) * 0.01;
            worst = worst.max(off.abs() as f32 * 100.0);
        }
        for (mode, dc, hf) in [
            (SvfMode::LowShelf, 12.0, 0.0),
            (SvfMode::HighShelf, 0.0, 12.0),
        ] {
            let mut s = Svf::new();
            s.prepare(sr);
            s.set(mode, 1000.0, 0.707, 12.0);
            assert!((db(s.magnitude_at(5.0) as f64) - dc).abs() < 0.01);
            assert!((db(s.magnitude_at(sr * 0.499) as f64) - hf).abs() < 0.1);
            assert!((db(s.magnitude_at(1000.0) as f64) - 6.0).abs() < 0.01);
        }
    }
    show("SVF centre frequency error", worst as f64, "< 1 %");
    assert!(worst < 1.0);
}

#[test]
fn filters_survive_random_modulation() {
    let mut r = Rng::new(3);
    let f = |r: &mut Rng| 20.0 * 1000f32.powf(r.uniform());
    for sr in RATES {
        for mode in MODES {
            let mut s = Svf::new();
            s.prepare(sr);
            let y: Vec<f32> = (0..200_000)
                .map(|_| {
                    s.set(mode, f(&mut r), 20.0, 24.0 * r.bipolar());
                    s.tick(r.bipolar())
                })
                .collect();
            // Shelves with random ±24 dB gain can multiply level each time gains and state disagree.
            let limit = if matches!(mode, SvfMode::LowShelf | SvfMode::HighShelf | SvfMode::Peak) {
                1e4
            } else {
                100.0
            };
            assert!(is_sane(&y, limit), "{mode:?} {}", peak(&y));
        }
        let mut l = Ladder::new();
        l.prepare(sr);
        l.set_drive_db(24.0);
        let y: Vec<f32> = (0..200_000)
            .map(|_| {
                l.set(f(&mut r), 1.2 * r.uniform());
                l.tick(r.bipolar())
            })
            .collect();
        assert!(is_sane(&y, 20.0), "ladder {}", peak(&y));
        let mut d = DiodeSvf::new();
        d.prepare(sr);
        let y: Vec<f32> = (0..200_000)
            .map(|_| {
                d.set(f(&mut r), 1.2 * r.uniform());
                d.tick(r.bipolar())
            })
            .collect();
        assert!(is_sane(&y, 50.0), "diode {}", peak(&y));
    }
}

#[test]
fn svf_decays_to_exact_silence() {
    let mut s = Svf::new();
    s.prepare(48000.0);
    s.set(SvfMode::Lowpass, 200.0, 5.0, 0.0);
    s.tick(1.0);
    let y: Vec<f32> = (0..480_000).map(|_| s.tick(0.0)).collect();
    assert_eq!(y[479_999], 0.0);
}

type Design = fn(f32) -> BiquadCoeffs;

#[test]
fn biquads_match_their_drawn_response() {
    let designs: [Design; 11] = [
        |sr| BiquadCoeffs::lowpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::highpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::bandpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::notch(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::allpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::peak(sr, 900.0, 2.0, -9.0),
        |sr| BiquadCoeffs::low_shelf(sr, 900.0, 0.7, 9.0),
        |sr| BiquadCoeffs::high_shelf(sr, 900.0, 0.7, 9.0),
        |sr| BiquadCoeffs::matched_lowpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::matched_highpass(sr, 900.0, 2.0),
        |sr| BiquadCoeffs::matched_peak(sr, 900.0, 2.0, 9.0),
    ];
    for sr in RATES {
        for d in designs {
            let mut b = Biquad::new();
            b.prepare(sr);
            b.set(d(sr));
            let c = b.clone();
            assert!(response_error(sr, |f| c.magnitude_at(f), |x| b.tick(x)) < 0.05);
        }
        // Cookbook and SVF describe the same bilinear filters.
        let mut s = Svf::new();
        s.prepare(sr);
        for f in [50.0, 700.0, 6000.0] {
            s.set(SvfMode::HighShelf, 900.0, 0.7, 9.0);
            assert!((s.magnitude_at(f) - designs[7](sr).magnitude_at(f, sr)).abs() < 1e-4);
            s.set(SvfMode::Peak, 900.0, 2.0, -9.0);
            assert!((s.magnitude_at(f) - designs[5](sr).magnitude_at(f, sr)).abs() < 1e-4);
        }
    }
}

fn analog(kind: usize, f: f32, f0: f32, q: f64, gain_db: f64) -> f64 {
    let s = Complex::new(0.0, (f / f0) as f64);
    let one = Complex::new(1.0, 0.0);
    let a = 10f64.powf(gain_db / 40.0);
    let h = match kind {
        0 => one / (s * s + s / q + 1.0),
        1 => s * s / (s * s + s / q + 1.0),
        2 => (s / q) / (s * s + s / q + 1.0),
        _ => (s * s + s * (a / q) + 1.0) / (s * s + s / (a * q) + 1.0),
    };
    db(h.norm())
}

#[test]
fn matched_biquads_follow_the_analogue_curve() {
    let sr = 48000.0;
    let mut worst = [0.0f64; 5];
    for f0 in [100.0, 1000.0, 5000.0, 10000.0, 16000.0] {
        for q in [0.707, 2.0, 8.0] {
            let c = [
                BiquadCoeffs::matched_lowpass(sr, f0, q),
                BiquadCoeffs::matched_highpass(sr, f0, q),
                BiquadCoeffs::matched_bandpass(sr, f0, q),
                BiquadCoeffs::matched_peak(sr, f0, q, 12.0),
                BiquadCoeffs::matched_peak(sr, f0, q, -12.0),
            ];
            for (kind, c) in c.iter().enumerate() {
                let r = (1.0 - c.a[1]).min(1.0 + c.a[1] - c.a[0].abs());
                assert!(r > 0.0, "unstable {kind} {f0} {q}");
                for i in 0..200 {
                    let f = 20.0 * 1000f32.powf(i as f32 / 199.0);
                    let want = analog(kind, f, f0, q as f64, if kind == 4 { -12.0 } else { 12.0 });
                    if want > -40.0 {
                        worst[kind] =
                            worst[kind].max((db(c.magnitude_at(f, sr) as f64) - want).abs());
                    }
                }
            }
        }
    }
    for (n, w) in ["lowpass", "highpass", "bandpass", "boost", "cut"]
        .iter()
        .zip(worst)
    {
        show(
            &format!("matched {n} deviation from analogue to 20 kHz"),
            w,
            "dB",
        );
    }
    assert!(
        worst[0] < 1.5 && worst[3] < 0.7 && worst[4] < 0.7,
        "{worst:?}"
    );
    assert_eq!(
        BiquadCoeffs::matched_peak(sr, 1000.0, 1.0, 0.0),
        BiquadCoeffs::IDENTITY
    );
    let low = BiquadCoeffs::matched_peak(192000.0, 20.0, 10.0, 12.0);
    assert!((db(low.magnitude_at(20.0, 192000.0) as f64) - 12.0).abs() < 0.05);
}

#[test]
fn one_pole_comb_tilt_formant_responses() {
    for sr in RATES {
        let mut o = OnePole::new();
        o.prepare(sr);
        o.set_freq(2000.0);
        let c = o.clone();
        assert!((db(c.magnitude_at(2000.0) as f64) + 3.0103).abs() < 1e-3);
        assert!(response_error(sr, |f| c.magnitude_at(f), |x| o.tick_lp(x)) < 0.02);
        let mut o = c.clone();
        assert!(response_error(sr, |f| c.magnitude_hp_at(f), |x| o.tick_hp(x)) < 0.02);
        let mut o = c.clone();
        assert!(response_error(sr, |_| 1.0, |x| o.tick_ap(x)) < 0.02);

        let mut t = TiltEq::new();
        t.prepare(sr);
        t.set(700.0, 6.0);
        let c = t.clone();
        assert!(c.magnitude_at(700.0).log10().abs() < 1e-5);
        assert!((db(c.magnitude_at(1.0) as f64) + 6.0).abs() < 0.01);
        assert!((db(c.magnitude_at(sr * 0.499) as f64) - 6.0).abs() < 0.01);
        assert!(response_error(sr, |f| c.magnitude_at(f), |x| t.tick(x)) < 0.02);

        let mut c = Comb::new();
        c.prepare(sr, 50.0);
        c.set(sr / 200.0, 0.9, 0.0, 0.3);
        let d = c.clone();
        let e = [100.0, 317.0, 950.0, 2000.0].iter().fold(0.0f64, |a, &f| {
            let ir: Vec<f32> = {
                let mut c = d.clone();
                impulse(sr as usize).iter().map(|&x| c.tick(x)).collect()
            };
            a.max((db(response(&ir, f, sr).norm()) - db(d.magnitude_at(f) as f64)).abs())
        });
        assert!(e < 0.6, "comb {e}");

        let mut b = FormantBank::new();
        b.prepare(sr);
        for (i, vowel) in VOWELS.iter().enumerate() {
            b.set(i as f32, 1.0, 1.0);
            // The first formant of each vowel is a local maximum near its table value.
            let f = vowel.freq[0];
            let m = |k: f32| b.magnitude_at(f * k);
            assert!(m(1.0) > m(0.75) && m(1.0) > m(1.3), "{}", vowel.name);
        }
        let c = b.clone();
        assert!(response_error(sr, |f| c.magnitude_at(f), |x| b.tick(x)) < 0.05);
    }
}

#[test]
fn ladder_linear_response_and_slope() {
    let modes = [
        LadderMode::Lp24,
        LadderMode::Lp18,
        LadderMode::Lp12,
        LadderMode::Lp6,
        LadderMode::Bp12,
        LadderMode::Bp24,
        LadderMode::Hp12,
        LadderMode::Hp24,
    ];
    let mut worst = 0.0f64;
    for sr in RATES {
        for mode in modes {
            let mut l = Ladder::new();
            l.prepare(sr);
            l.set_mode(mode);
            l.set(1200.0, 0.6);
            l.set_drive_db(-60.0); // small-signal regime
            let c = l.clone();
            worst = worst.max(response_error(sr, |f| c.magnitude_at(f), |x| l.tick(x)));
        }
    }
    show("ladder small-signal vs drawn response", worst, "< 0.1 dB");
    assert!(worst < 0.1);
    let mut l = Ladder::new();
    l.prepare(48000.0);
    l.set(500.0, 0.0);
    let slope = db(l.magnitude_at(2000.0) as f64) - db(l.magnitude_at(4000.0) as f64);
    show("ladder slope 4fc to 8fc", slope, "23..25 dB/oct");
    assert!((23.0..25.0).contains(&slope));
    // Full bass compensation keeps DC at unity whatever the resonance.
    l.set_bass_compensation(1.0);
    l.set(500.0, 0.9);
    assert!((l.magnitude_at(1.0) - 1.0).abs() < 1e-3);
}

#[test]
fn ladder_self_oscillation_is_in_tune() {
    let mut worst = 0.0f32;
    for sr in RATES {
        for f in [100.0, 440.0, 1000.0, 5000.0] {
            let mut l = Ladder::new();
            l.prepare(sr);
            l.set(f, 1.05);
            if f == 1000.0 {
                l.set(f, 1.2);
            }
            l.tick(0.1);
            let y: Vec<f32> = (0..(sr * 3.0) as usize).map(|_| l.tick(0.0)).collect();
            let y = &y[(sr * 2.0) as usize..];
            assert!(peak(y) < 2.0 && peak(y) > 0.05, "{f} {sr}: {}", peak(y));
            let c = cents(partial_hz(y, f, 1.0, sr), f);
            show(
                &format!("ladder self-oscillation {f} Hz at {sr}"),
                c as f64,
                "cents",
            );
            worst = worst.max(c.abs());
        }
    }
    assert!(worst < 5.0, "{worst} cents");
}

#[test]
fn diode_svf_behaviour() {
    for sr in RATES {
        for mode in [
            DiodeSvfMode::Lowpass,
            DiodeSvfMode::Bandpass,
            DiodeSvfMode::Highpass,
        ] {
            let mut d = DiodeSvf::new();
            d.prepare(sr);
            d.set_mode(mode);
            d.set_drive_db(-60.0);
            d.set(1200.0, 0.8);
            let c = d.clone();
            assert!(response_error(sr, |f| c.magnitude_at(f), |x| d.tick(x)) < 0.1);
        }
    }
    // Loud signals lose resonance, quiet ones do not.
    let peak_gain = |amp: f32| {
        let mut d = DiodeSvf::new();
        d.prepare(48000.0);
        d.set(1000.0, 0.95);
        let y: Vec<f32> = sine(1000.0, 48000.0, 48000, amp)
            .iter()
            .map(|&x| d.tick(x))
            .collect();
        db((goertzel(&y[24000..], 1000.0, 48000.0) / amp) as f64)
    };
    let (quiet, loud) = (peak_gain(0.001), peak_gain(1.0));
    show("diode SVF resonance, -60 dBFS input", quiet, "about 20 dB");
    show("diode SVF resonance, 0 dBFS input", loud, "much lower");
    assert!((quiet - 20.0).abs() < 0.3 && loud < 8.0);
    let mut d = DiodeSvf::new();
    d.set(1000.0, 1.1);
    d.tick(0.1);
    let y: Vec<f32> = (0..96000).map(|_| d.tick(0.0)).collect();
    assert!(peak(&y[48000..]) > 0.1 && peak(&y) < 5.0);
}

#[test]
fn crossover_sums_flat() {
    let mut worst = 0.0f64;
    for sr in RATES {
        let sets: [&[f32]; 4] = [
            &[1000.0],
            &[1000.0, 2000.0],
            &[200.0, 400.0, 800.0, 1600.0, 3200.0],
            &[60.0, 150.0, 400.0, 1000.0, 2500.0, 6000.0, 12000.0],
        ];
        for freqs in sets {
            let mut c = Crossover::new();
            c.prepare(sr, freqs);
            assert_eq!(c.bands(), freqs.len() + 1);
            let ir: Vec<f32> = impulse(sr as usize)
                .iter()
                .map(|&x| c.tick(x).iter().sum::<f32>())
                .collect();
            for i in 0..100 {
                let f = 20.0 * 1000f32.powf(i as f32 / 99.0);
                worst = worst.max(db(response(&ir, f, sr).norm()).abs());
            }
            for (i, &f) in freqs.iter().enumerate() {
                if freqs.len() == 1 {
                    assert!((db(c.magnitude_at(i, f) as f64) + 6.02).abs() < 0.01);
                }
            }
        }
    }
    show("crossover sum ripple, 2 to 8 bands", worst, "< 0.01 dB");
    assert!(worst < 0.01);
    // Drawn band curves are the measured ones.
    let mut c = Crossover::new();
    c.prepare(48000.0, &[300.0, 3000.0]);
    let d = c.clone();
    let e = response_error(48000.0, |f| d.magnitude_at(1, f), |x| c.tick(x)[1]);
    assert!(e < 0.05, "{e}");
}

#[test]
fn filters_survive_torture() {
    torture(
        "svf",
        100.0,
        || {
            let mut s = Svf::new();
            s.set(SvfMode::Lowpass, 30.0, 20.0, 0.0);
            s
        },
        |s, x| s.tick(x),
    );
    torture(
        "biquad",
        100.0,
        || {
            let mut s = Biquad::new();
            s.set(BiquadCoeffs::lowpass(48000.0, 30.0, 20.0));
            s
        },
        |s, x| s.tick(x),
    );
    torture(
        "ladder",
        20.0,
        || {
            let mut s = Ladder::new();
            s.set(20000.0, 1.2);
            s.set_drive_db(40.0);
            s
        },
        |s, x| s.tick(x),
    );
    torture(
        "diode",
        20.0,
        || {
            let mut s = DiodeSvf::new();
            s.set(20000.0, 1.2);
            s.set_drive_db(40.0);
            s
        },
        |s, x| s.tick(x),
    );
    torture(
        "comb",
        1100.0,
        || {
            let mut s = Comb::new();
            s.prepare(48000.0, 20.0);
            s.set(100.0, 0.999, 0.999, 0.0);
            s
        },
        |s, x| s.tick(x),
    );
    torture(
        "crossover",
        10.0,
        || {
            let mut s = Crossover::new();
            s.prepare(48000.0, &[100.0, 200.0, 20000.0]);
            s
        },
        |s, x| s.tick(x).iter().sum(),
    );
}
