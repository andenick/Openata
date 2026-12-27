use crate::{RATES, show};
use ct_dsp::measure::*;
use ct_dsp::meter::*;
use ct_dsp::util::*;

/// Feeds in-phase stereo 1 kHz segments of (seconds, dBFS peak).
fn segments(sr: f32, parts: &[(f32, f32)]) -> LoudnessMeter {
    let mut m = LoudnessMeter::new();
    m.prepare(sr);
    let w = std::f64::consts::TAU * 1000.0 / sr as f64;
    let mut n = 0u64;
    for &(s, level) in parts {
        let a = db_to_lin(level);
        for _ in 0..(s * sr).round() as usize {
            let v = a * (w * n as f64).sin() as f32;
            m.tick(v, v);
            n += 1;
        }
    }
    m
}

#[test]
fn k_weighting_matches_the_standard_at_48k() {
    let [a, b] = k_weighting(48000.0);
    let want = [
        1.53512485958697,
        -2.69169618940638,
        1.19839281085285,
        -1.69065929318241,
        0.73248077421585,
    ];
    let got = [a.b[0], a.b[1], a.b[2], a.a[0], a.a[1]];
    assert!(
        want.iter().zip(got).all(|(w, g)| (w - g).abs() < 1e-8),
        "{got:?}"
    );
    assert!((b.a[0] + 1.99004745483398).abs() < 1e-8 && (b.a[1] - 0.99007225036621).abs() < 1e-8);
}

#[test]
fn loudness_reference_cases() {
    for sr in RATES {
        let check = |name: &str, got: f32, want: f32, tol: f32| {
            show(
                &format!("{name} at {sr}"),
                got as f64,
                &format!("{want} ±{tol}"),
            );
            assert!((got - want).abs() <= tol, "{name} at {sr}: {got}");
        };
        let m = segments(sr, &[(20.0, -23.0)]);
        check("EBU 3341 case 1 I", m.integrated().unwrap(), -23.0, 0.1);
        check("EBU 3341 case 1 M", m.momentary(), -23.0, 0.1);
        check("EBU 3341 case 1 S", m.short_term(), -23.0, 0.1);
        let i = |p: &[(f32, f32)]| segments(sr, p).integrated().unwrap();
        check("EBU 3341 case 2", i(&[(20.0, -33.0)]), -33.0, 0.1);
        check(
            "EBU 3341 case 3",
            i(&[(10.0, -36.0), (60.0, -23.0), (10.0, -36.0)]),
            -23.0,
            0.1,
        );
        check(
            "EBU 3341 case 4",
            i(&[
                (10.0, -72.0),
                (10.0, -36.0),
                (60.0, -23.0),
                (10.0, -36.0),
                (10.0, -72.0),
            ]),
            -23.0,
            0.1,
        );
        check(
            "EBU 3341 case 5",
            i(&[(20.0, -26.0), (20.1, -20.0), (20.0, -26.0)]),
            -23.0,
            0.1,
        );
        let nine: Vec<_> = (0..5)
            .flat_map(|_| [(1.34, -20.0), (1.66, -30.0)])
            .collect();
        check(
            "EBU 3341 case 9 S",
            segments(sr, &nine).short_term(),
            -23.0,
            0.1,
        );
        let twelve: Vec<_> = (0..25)
            .flat_map(|_| [(0.18, -20.0), (0.22, -30.0)])
            .collect();
        check(
            "EBU 3341 case 12 M",
            segments(sr, &twelve).momentary(),
            -23.0,
            0.1,
        );
        for k in [0, 3, 7] {
            let lead = k as f32 * 0.15 + 0.001;
            let m = segments(sr, &[(lead, -150.0), (3.0, -23.0), (1.0, -150.0)]);
            check("EBU 3341 case 10 max S", m.max_short_term(), -23.0, 0.1);
            let lead = k as f32 * 0.02 + 0.001;
            let m = segments(sr, &[(lead, -150.0), (0.4, -23.0), (1.0, -150.0)]);
            check("EBU 3341 case 13 max M", m.max_momentary(), -23.0, 0.1);
        }
        for (n, parts, want) in [
            (1, vec![(20.0, -20.0), (20.0, -30.0)], 10.0),
            (2, vec![(20.0, -20.0), (20.0, -15.0)], 5.0),
            (3, vec![(20.0, -40.0), (20.0, -20.0)], 20.0),
            (
                4,
                vec![
                    (20.0, -50.0),
                    (20.0, -35.0),
                    (20.0, -20.0),
                    (20.0, -35.0),
                    (20.0, -50.0),
                ],
                15.0,
            ),
        ] {
            check(
                &format!("EBU 3342 case {n} LRA"),
                segments(sr, &parts).range(),
                want,
                1.0,
            );
        }
        // ITU: 997 Hz at 0 dBFS in one channel reads -3.01.
        let mut m = LoudnessMeter::new();
        m.prepare(sr);
        sine(997.0, sr, sr as usize * 5, 1.0)
            .iter()
            .for_each(|&x| m.tick_mono(x));
        check(
            "997 Hz 0 dBFS one channel",
            m.integrated().unwrap(),
            -3.01,
            0.05,
        );
        assert!(LoudnessMeter::new().integrated().is_none());
    }
}

#[test]
fn true_peak_reference_cases() {
    // EBU Tech 3341 cases 15 to 19, tolerance +0.2 / -0.4 dB.
    for (case, div, deg, amp, want) in [
        (15, 4.0, 0.0, 0.5, -6.0),
        (16, 4.0, 45.0, 0.5, -6.0),
        (17, 6.0, 60.0, 0.5, -6.0),
        (18, 8.0, 67.5, 0.5, -6.0),
        (19, 4.0, 45.0, 1.41, 3.0),
    ] {
        let mut t = TruePeak::new();
        // Fade in, so that the start is not itself an inter-sample peak.
        for i in 0..20000 {
            let p = (i as f64 / div + deg / 360.0) * std::f64::consts::TAU;
            t.tick((amp * p.sin() * (i as f64 / 5000.0).min(1.0)) as f32);
        }
        show(
            &format!("EBU 3341 case {case} true peak"),
            t.max_db() as f64,
            &format!("{want} +0.2/-0.4"),
        );
        assert!(t.max_db() < want as f32 + 0.2 && t.max_db() > want as f32 - 0.4);
    }
}

#[test]
fn rms_crest_correlation() {
    for sr in RATES {
        let mut m = LevelMeter::new();
        m.prepare(sr);
        sine(1000.0, sr, sr as usize, 0.5)
            .iter()
            .for_each(|&x| m.tick(x));
        assert!((m.rms_db() + 9.031).abs() < 0.01 && (m.crest_db() - 3.01).abs() < 0.02);
        let (a, b) = (
            white_noise(sr as usize * 3, 1.0, 1),
            white_noise(sr as usize * 3, 1.0, 2),
        );
        let c = |f: &dyn Fn(f32, f32) -> (f32, f32)| {
            let mut c = Correlation::new();
            c.prepare(sr, 300.0);
            a.iter().zip(&b).for_each(|(&a, &b)| {
                let (l, r) = f(a, b);
                c.tick(l, r)
            });
            c.value()
        };
        assert!((c(&|a, _| (a, 0.5 * a)) - 1.0).abs() < 1e-6);
        assert!((c(&|a, _| (a, -a)) + 1.0).abs() < 1e-6);
        assert!(c(&|a, b| (a, b)).abs() < 0.05);
        assert_eq!(c(&|_, _| (0.0, 0.0)), 0.0);
    }
}

#[test]
fn third_octave_levels() {
    for sr in RATES {
        let mut t = ThirdOctave::new();
        t.prepare(sr);
        sine(1000.0, sr, sr as usize * 3, 0.1)
            .iter()
            .for_each(|&x| t.tick(x));
        let l = t.levels_db();
        assert!((l[17] + 23.01).abs() < 0.05, "{}", l[17]);
        assert!(l[15] < -80.0 && l[19] < -80.0);
        // Pink noise is flat across bands.
        t.reset();
        let mut n = Noise::new(2);
        n.prepare(sr);
        (0..sr as usize * 40).for_each(|_| t.tick(n.pink()));
        let l = t.levels_db();
        let mean = l[4..29].iter().sum::<f32>() / 25.0;
        let worst = l[4..29]
            .iter()
            .map(|v| (v - mean).abs())
            .fold(0.0, f32::max);
        show(
            &format!("third-octave flatness on pink noise, 50 Hz to 16 kHz at {sr}"),
            worst as f64,
            "< 1 dB",
        );
        assert!(worst < 1.0, "{l:?}");
    }
}
