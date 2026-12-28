//! Every measurement on a signal whose answer is known, and on a plugin that is broken on purpose.
//! A measurement that cannot fail here proves nothing anywhere else.

use ct_dsp::measure::white_noise;
use ct_evaluate::limits::*;
use ct_evaluate::measure::*;
use ct_evaluate::{reference, report, useful};
use ct_test::{Rng, db, sine};
use std::f32::consts::TAU;

const SR: f32 = 48_000.0;

fn mono(x: Vec<f32>) -> Stereo {
    (x.clone(), x)
}
fn near(got: f32, want: f32, off: f32, what: &str) {
    assert!((got - want).abs() <= off, "{what}: {got}, expected {want} within {off}");
}
fn hold(s: &Stereo) -> Marks {
    let t = s.0.len() as f32 / SR;
    Marks { held: (0.0, t * 0.7), tail: (t * 0.72, t) }
}
fn profile(s: &Stereo) -> Profile {
    Profile::of(s, SR, hold(s))
}

// ---------------------------------------------------------------------------------------------
// Clicks: the table of report 22, section 3.1

/// Worst of 16 phases for a sine whose level changes after half a second along `shape`, which runs
/// from 0 to 1 and is asked for with the time in seconds since the change.
fn click(from: f32, to: f32, shape: impl Fn(f32) -> f32) -> f32 {
    (0..16)
        .map(|k| {
            let at = 24_000;
            let x: Vec<f32> = (0..48_000)
                .map(|i| {
                    let g = if i < at { from } else { from + (to - from) * shape((i - at) as f32 / SR) };
                    g * (TAU * (220.0 * i as f64 / SR as f64 + k as f64 / 16.0).fract() as f32).sin()
                })
                .collect();
            let s = Splash::of(&mono(x), SR);
            let r = s.click(at - 20, at + 2_880, &[(12_000, 22_000), (36_000, 47_000)]);
            if r.masked { -120.0 } else { r.db }
        })
        .fold(f32::MIN, f32::max)
}

#[test]
fn clicks_read_as_in_the_report() {
    let sudden = |_: f32| 1.0;
    let glide = |t: f32| 1.0 - (-t / 0.012).exp();
    let straight = |t: f32| (t / 0.005).min(1.0);
    let block = |t: f32| (t * SR / 32.0).min(1.0);
    for (what, got, want) in [
        ("0.5 dB, sudden", click(1.0, 0.944, sudden), -46.0),
        ("3 dB, sudden", click(1.0, 0.708, sudden), -32.0),
        ("6 dB, sudden", click(1.0, 0.5, sudden), -27.0),
        ("to silence, sudden", click(1.0, 0.0, sudden), -21.0),
        ("to silence, one block", click(1.0, 0.0, block), -50.0),
        ("to silence, 12 ms glide", click(1.0, 0.0, glide), -77.0),
        ("to silence, straight 5 ms", click(1.0, 0.0, straight), -70.0),
    ] {
        near(got, want, 2.5, what);
    }
}
#[test]
fn a_bright_sound_hides_a_click_and_the_test_says_so() {
    let mut x = white_noise(48_000, 0.5, 3);
    x[24_000] += 0.05;
    let r = Splash::of(&mono(x), SR).click(23_990, 24_100, &[(1_000, 22_000)]);
    assert!(r.masked, "{r:?}");
}

// ---------------------------------------------------------------------------------------------
// Distance: the trial of report 22, section 2.2

/// A 220 Hz saw made of sines through a one-pole-like tilt at `cut`, with attack and decay.
fn pluck(hz: f64, phase: f64, cut: f64, attack: f32, decay: f32) -> Stereo {
    let n = (1.5 * SR) as usize;
    let mut x = vec![0.0f64; n];
    let mut h = 1.0;
    while h * hz < 18_000.0 {
        let g = 1.0 / h / (1.0 + (h * hz / cut).powi(2));
        let (s, c) = (std::f64::consts::TAU * h * hz / SR as f64).sin_cos();
        let p = std::f64::consts::TAU * phase * h * h;
        let (mut a, mut b) = (p.cos(), p.sin());
        for v in &mut x {
            *v += g * b;
            (a, b) = (a * c - b * s, a * s + b * c);
        }
        h += 1.0;
    }
    mono(
        x.iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f32 / SR;
                0.2 * *v as f32 * (t / attack).min(1.0) * (-6.91 * (t - attack).max(0.0) / decay).exp()
            })
            .collect(),
    )
}
#[test]
fn steps_agree_with_what_can_be_heard() {
    let one = |hz, phase, cut, attack, decay| {
        let s = pluck(hz, phase, cut, attack, decay);
        Profile::of(&s, SR, Marks { held: (0.0, 1.2), tail: (1.21, 1.5) })
    };
    let base = one(220.0, 0.0, 1500.0, 0.010, 1.5);
    let far = |p: Profile| base.steps_to(&p);
    // Not or hardly heard: about one step or less.
    for (what, p) in [("other phase", one(220.0, 0.31, 1500.0, 0.010, 1.5)), ("cutoff +5 %", one(220.0, 0.0, 1575.0, 0.010, 1.5)), ("pitch +4 cents", one(220.51, 0.0, 1500.0, 0.010, 1.5)), ("decay +15 %", one(220.0, 0.0, 1500.0, 0.010, 1.72))] {
        let s = far(p);
        assert!(s.size() < 1.15, "{what}: {s:?}");
    }
    // Plainly heard, and in the right place.
    for (what, p, part) in [
        ("cutoff doubled", one(220.0, 0.0, 3000.0, 0.010, 1.5), "brightness"),
        ("pitch +50 cents", one(226.45, 0.0, 1500.0, 0.010, 1.5), "pitch"),
        ("attack 60 ms", one(220.0, 0.0, 1500.0, 0.060, 1.5), "attack"),
        ("decay doubled", one(220.0, 0.0, 1500.0, 0.010, 3.0), "decay"),
    ] {
        let s = far(p);
        assert!(s.size() > 2.0, "{what}: {s:?}");
        let v = match part {
            "brightness" => s.bright,
            "pitch" => s.pitch,
            "attack" => s.attack,
            _ => s.decay,
        };
        assert!(v > 1.5, "{what} should show in {part}: {s:?}");
    }
    // Two half tones of cutoff: heard, if not by much.
    let s = far(one(220.0, 0.0, 1684.0, 0.010, 1.5));
    assert!(s.size() > 0.8 && s.size() < 4.0, "{s:?}");
}

/// One overtone out of ten that is louder for 0.3 s of 2.
#[test]
fn one_overtone_that_comes_and_goes_is_found() {
    let organ = |more_db: f32| {
        profile(&mono((0..96_000).map(|i| {
            let t = i as f32 / SR;
            let more = if t < 0.3 { 10f32.powf(more_db / 20.0) } else { 1.0 };
            (1..=10).map(|h| 0.03 * (TAU * 220.0 * h as f32 * t).sin() * if h == 3 { more } else { 1.0 }).sum()
        }).collect()))
    };
    let (flat, up) = (organ(0.0), organ(10.0));
    assert!(largest_band(&flat, &organ(0.0)) < 0.01);
    // The whole gets 10 lg((9 + 10) / 10) = 2.8 dB louder, which is taken off. 3 dB are one step.
    near(largest_band(&flat, &up), (10.0 - 2.8) / 3.0, 0.15, "third overtone");
    // A click of 2 ms at 5 kHz, 20 dB under a tone at 200 Hz, is heard; a tone right beside the
    // loud one, 26 dB under it, is hidden.
    let with = |hz: f32, amp: f32, len: usize| profile(&mono((0..96_000).map(|i| { let t = i as f32 / SR; 0.4 * (TAU * 200.0 * t).sin() + if (20_000..20_000 + len).contains(&i) { amp * (TAU * hz * t).sin() } else { 0.0 } }).collect()));
    let bare = with(5000.0, 0.0, 0);
    let (click, beside) = (bare.steps_to(&with(5000.0, 0.04, 96)), bare.steps_to(&with(215.0, 0.02, 9_600)));
    assert!(click.size() > 2.0 && click.largest() == "one band", "{click:?}");
    assert!(beside.detail < 0.7, "{beside:?}");
    let s = flat.steps_to(&up);
    assert!(s.timbre < 1.0 && s.detail > 2.0 && s.largest() == "one band", "{s:?}");
    // The same noise and other noise: own variation covers it.
    let n = |seed| profile(&mono(white_noise(96_000, 0.2, seed)));
    let own = n(1).steps_to(&n(2)).max(&n(1).steps_to(&n(3)));
    assert!(n(1).steps_to(&n(4)).beyond(&own).size() < 1.0);
}

#[test]
fn single_numbers_of_a_profile() {
    // 0.25 of a sine at 1 kHz is -15.05 dBFS rms per channel; two such channels read 3 dB more
    // than one, and the K filter adds 0.0 at 1 kHz after its constant: -12.05 LUFS (BS.1770).
    let s = mono(sine(1000.0, 0.25, SR, 2.0));
    let p = profile(&s);
    near(p.lufs, -12.05, 0.1, "loudness");
    near(p.peak_db, -12.04, 0.1, "true peak");
    near(p.bright.unwrap().exp2(), 1000.0, 10.0, "brightness of a sine is its pitch");
    near(1200.0 * (p.pitch.unwrap() / 1000.0).log2(), 0.0, 0.1, "pitch in cents");
    near(p.width, 0.0, 1e-4, "width of mono");
    assert_eq!(p.decay_s, Some(60.0), "a steady tone does not fall");

    let far = (white_noise(96_000, 0.2, 1), white_noise(96_000, 0.2, 2));
    near(profile(&far).width, 0.5, 0.01, "width of unrelated channels");
    let x = white_noise(96_000, 0.2, 1);
    near(profile(&(x.clone(), x.iter().map(|v| -v).collect())).width, 1.0, 0.001, "width of opposite channels");

    // 60 dB in 0.8 s; attack straight over 40 ms, which takes 24.3 from 10 to 71 % of the size.
    let y = |attack: f32, fall: f32| -> Stereo { mono((0..96_000).map(|i| { let t = i as f32 / SR; 0.5 * (TAU * 440.0 * t).sin() * (t / attack).min(1.0) * 10f32.powf(-3.0 * (t - attack).max(0.0) / fall) }).collect()) };
    near(profile(&y(0.002, 0.8)).decay_s.unwrap(), 0.8, 0.02, "decay");
    near(profile(&y(0.04, 60.0)).attack_ms.unwrap(), 24.3, 3.0, "attack");
    near(profile(&y(0.4, 60.0)).attack_ms.unwrap(), 243.0, 8.0, "slow attack");
    assert!(profile(&mono(vec![0.0; 48_000])).is_silent());

    // A tremolo of 3 dB each way at 6 Hz is 2.12 dB rms, all in the band from 4 to 8 Hz.
    let p = profile(&mono((0..96_000).map(|i| { let t = i as f32 / SR; 0.3 * (TAU * 440.0 * t).sin() * 10f32.powf(0.15 * (TAU * 6.0 * t).sin()) }).collect()));
    near(p.sway[1], 2.12, 0.1, "tremolo");
    assert!(p.sway[0] < 0.1 && p.sway[2] < 0.25 && p.sway[3] < 0.1, "{:?}", p.sway);
    // From side to side at 3 Hz, 3 dB up here while 3 dB down there: 4.24 dB rms between the sides.
    let pan = |hz: f32, d: f32| -> Stereo {
        let side = |s: f32| (0..96_000).map(|i| { let t = i as f32 / SR; 0.3 * (TAU * 440.0 * t).sin() * 10f32.powf(s * d / 20.0 * (TAU * hz * t).sin()) }).collect();
        (side(1.0), side(-1.0))
    };
    let p = profile(&pan(3.0, 3.0));
    near(p.swing[0], 4.24, 0.15, "swing from side to side");
    assert!(p.swing[1] < 0.25 && p.swing[2] < 0.1 && p.swing[3] < 0.1, "{:?}", p.swing);
    assert!(profile(&pan(3.0, 0.0)).swing.iter().all(|v| *v < 0.01), "a still sound does not swing");
    // Slow and quick swinging are two sounds, wherever each begins.
    let s = p.steps_to(&profile(&pan(5.0, 3.0)));
    assert!(s.sway.abs() > 3.0, "{s:?}");
    // A vibrato of 20 cents each way at 5 Hz on a buzz with ten harmonics: 14.1 cents rms.
    let buzz = |depth: f64| {
        let mut ph = 0.0f64;
        mono((0..96_000).map(|i| {
            ph += 220.0 * (depth / 1200.0 * (std::f64::consts::TAU * 5.0 * i as f64 / SR as f64).sin()).exp2() / SR as f64;
            (1..=10).map(|h| (std::f64::consts::TAU * (h as f64 * ph).fract()).sin() / h as f64).sum::<f64>() as f32 * 0.2
        }).collect())
    };
    near(profile(&buzz(20.0)).vibrato.unwrap(), 14.1, 0.8, "vibrato");
    assert!(profile(&buzz(0.0)).vibrato.unwrap() < 0.1, "none");
    let s = profile(&buzz(0.0)).steps_to(&profile(&buzz(20.0)));
    assert!(s.size() > 3.0 && s.largest() == "wobble", "{s:?}");
}

#[test]
fn offset_and_noise() {
    let s = mono(sine(55.0, 0.5, SR, 1.013).iter().map(|v| v + 0.001).collect());
    near(offset(&s), -60.0, 0.2, "offset of a thousandth under a low note cut off anywhere");
    assert!(offset(&mono(sine(55.0, 0.5, SR, 1.013))) < -90.0);
    // A-weighting is 0 dB at 1 kHz, -19.1 at 100 Hz (IEC 61672).
    near(noise_dba(&mono(sine(1000.0, 1.0, SR, 1.0)), SR), 0.0, 0.05, "full sine at 1 kHz");
    near(noise_dba(&mono(sine(100.0, 1.0, SR, 1.0)), SR), -19.1, 0.2, "full sine at 100 Hz");
    // White noise of 1e-4 rms, even up to 24 kHz. Weighted power by adding up the curve.
    let r = 1e-4f32;
    let x: Vec<f32> = { let w = white_noise(480_000, 1.0, 4); let g = r / ct_test::rms(&w); w.iter().map(|v| v * g).collect() };
    let mean: f64 = (0..20_000).map(|f| a_weight(f as f64).powi(2)).sum::<f64>() / 24_000.0;
    // Against a sine at full scale, whose rms is -3.01 dBFS.
    near(noise_dba(&mono(x), SR), db(r) + 3.01 + power_db(mean), 0.3, "white noise");
}

// ---------------------------------------------------------------------------------------------
// False tones

/// Every harmonic of a saw below half the sample rate, plus the ones above folded back.
fn saw(hz: f64, sr: f64, n: usize) -> Vec<f32> {
    (0..n).map(|i| (2.0 * (hz * i as f64 / sr).fract() - 1.0) as f32 * 0.5).collect()
}
#[test]
fn false_tones_of_a_naive_saw_and_of_one_added_line() {
    let (n, m) = (32_768, 131_072);
    let clean = |sr: f64, n: usize, extra: f64| -> Vec<f32> {
        (0..n)
            .map(|i| {
                let t = i as f64 / sr;
                let mut v = 0.0;
                for h in 1..=9 {
                    v += (std::f64::consts::TAU * 1867.0 * h as f64 * t).sin() / h as f64;
                }
                (0.4 * v + extra * (std::f64::consts::TAU * 3000.0 * t).sin()) as f32
            })
            .collect()
    };
    let b = clean(192_000.0, m, 0.0);
    // Nothing false: nothing found.
    assert!(false_tones(&clean(48_000.0, n, 0.0), SR, &b, 192_000.0).0 < -100.0);
    // One line of known size: against the A-weighted sum of the others.
    let e = 0.004;
    let all: f64 = (1..=9).map(|h| (0.4 / h as f64 * a_weight(1867.0 * h as f64)).powi(2)).sum();
    let (got, at) = false_tones(&clean(48_000.0, n, e), SR, &b, 192_000.0);
    near(at, 3000.0, 1.5, "where it lies");
    near(got, power_db((e * a_weight(3000.0)).powi(2) / all), 0.3, "added line");

    // A saw sampled as it comes folds everything above 24 kHz. Harmonic h has size 1 / (pi h).
    let hz = 3520.7;
    let (x, y) = (saw(hz, 48_000.0, n), saw(hz, 192_000.0, m));
    let (mut good, mut bad) = (0.0, 0.0);
    for h in 1..400 {
        let f = hz * h as f64;
        let r = f.rem_euclid(48_000.0);
        let f2 = r.min(48_000.0 - r);
        if f2 > 20_000.0 {
            continue;
        }
        let p = (a_weight(f2) / h as f64).powi(2);
        if f < 24_000.0 { good += p } else { bad += p }
    }
    // The copy at 192 kHz folds too, only much less, and hides a few lines.
    near(false_tones(&x, SR, &y, 192_000.0).0, power_db(bad / (good + bad)), 1.5, "naive saw");
}

// ---------------------------------------------------------------------------------------------

#[test]
fn only_lines_that_stay_count_as_false() {
    let tone = |sr: f32, n: usize, side: f64| -> Vec<f32> { (0..n).map(|i| { let t = i as f64 / sr as f64; let s = |f: f64| (std::f64::consts::TAU * (f * t).fract()).sin(); (0.5 * s(1000.0) + 0.005 * s(side)) as f32 }).collect() };
    let n = 32_768;
    let (fold, voice, later) = (tone(SR, n, 3891.0), tone(SR, n, 3960.0), tone(SR, n, 4030.0));
    let clean = |f: f64| tone(192_000.0, 4 * n, f);
    // Folded back: the same place each time, and not there at 192 kHz.
    let (v, at) = lasting_false_tones(&[&fold, &fold], SR, &[&clean(1000.0), &clean(1000.0)], 192_000.0);
    near(v, -39.0, 1.5, "a line of one hundredth, weighted");
    near(at, 3891.0, 2.0, "its place");
    // A voice that wanders is somewhere else at the next start.
    assert!(lasting_false_tones(&[&voice, &later], SR, &[&clean(1000.0)], 192_000.0).0 < -100.0);
    assert!(lasting_false_tones(&[&voice], SR, &[&clean(1000.0), &clean(3960.0)], 192_000.0).0 < -100.0);
    assert!(lasting_false_tones(&[&voice], SR, &[&clean(1000.0)], 192_000.0).0 > -42.0, "one start alone cannot know");
    // A partial that is there at 192 kHz too, only 7 dB softer, is a true one.
    let soft: Vec<f32> = clean(3891.0).iter().zip(clean(1000.0)).map(|(a, b)| 0.45 * a + 0.55 * b).collect();
    assert!(lasting_false_tones(&[&fold], SR, &[&soft], 192_000.0).0 < -100.0);
}

#[test]
fn delays_are_exact_to_the_sample() {
    let x = white_noise(24_000, 0.2, 5);
    for d in [0usize, 1, 64, 2048, 9_999] {
        let mut y = vec![0.0; d];
        y.extend(&x[..24_000 - d]);
        let (at, like) = delay(&x, &y, 16_000);
        near(at, d as f32, 0.01, "delay");
        assert!(like > 0.7, "{like}");
    }
    // Half a sample: two neighbours, equally strong.
    let y: Vec<f32> = (0..24_000).map(|i| 0.5 * (x[i.max(10) - 10] + x[i.max(11) - 11])).collect();
    near(delay(&x, &y, 16_000).0, 10.5, 0.05, "half a sample");
    let (_, like) = delay(&x, &white_noise(24_000, 0.2, 6), 16_000);
    assert!(like < 0.1, "unrelated noise has no delay: {like}");
}

#[test]
fn wobbles() {
    let curve: Vec<f32> = (0..1200).map(|i| -20.0 - 0.01 * i as f32 + 3.0 * (TAU * 5.3 * i as f32 * 0.005).sin()).collect();
    let (r, d) = wobble(&curve, 0.005, 1.0, 12.0).unwrap();
    near(r, 5.3, 0.002, "rate");
    near(d, 3.0, 0.03, "depth");
}

// ---------------------------------------------------------------------------------------------
// The readers behind the simulation tests

#[test]
fn partials_of_strings_rods_and_mouths() {
    let ring = |f: &[(f32, f32)], t: f32| -> Vec<f32> { (0..(t * SR) as usize).map(|i| f.iter().map(|(f, a)| a * ((*f as f64 * i as f64 / SR as f64).fract() as f32 * TAU).sin()).sum()).collect() };
    // A stiff string with B = 0.0003: partial 10 lies 26 cents high (report 22, S2).
    let string: Vec<(f32, f32)> = (1..=20).map(|n| { let n = n as f32; (110.0 * n * (1.0 + 0.0003 * n * n).sqrt(), 0.1 / n) }).collect();
    let (f0, b, left, n) = reference::stiffness(&ring(&string, 1.5), 110.0, 20, SR).unwrap();
    near(f0, 110.0, 0.01, "pitch of the string");
    near(b, 0.0003, 0.000_005, "stiffness");
    assert!(left < 0.2 && n == 20, "{left} {n}");
    // Partials that do not follow the law are noticed.
    let mut bent = string.clone();
    bent[11].0 *= 1.006;
    assert!(reference::stiffness(&ring(&bent, 1.5), 110.0, 20, SR).unwrap().2 > 5.0);

    // A rod at 7.3 times the note, 40 dB down, between whole multiples that are stronger.
    let mut rod: Vec<(f32, f32)> = (1..=10).map(|n| (200.0 * n as f32, 0.3 / (n * n) as f32)).collect();
    rod.push((1460.0, 0.003));
    let (f, l) = reference::odd_partial(&ring(&rod, 0.7), 200.0, 1100.0, 1700.0, None, SR).unwrap();
    near(f / 200.0, 7.3, 0.005, "ratio of the rod");
    near(l, -40.0, 0.5, "its level");
    rod.pop();
    assert!(reference::odd_partial(&ring(&rod, 0.7), 200.0, 1100.0, 1700.0, None, SR).is_none(), "whole multiples are not partials of a rod");
    // A third partial at 20.4 behind a mix of the second with the thirteenth multiple.
    rod.extend([(1460.0, 0.01), (4060.0, 0.002), (4080.0, 0.001)]);
    let (f, _) = reference::odd_partial(&ring(&rod, 0.7), 200.0, 3500.0, 4600.0, Some(7.3), SR).unwrap();
    near(f / 200.0, 20.4, 0.005, "third partial");

    // A buzz sliding up an octave through resonances at 270, 780 and 2300 Hz, every harmonic as
    // strong as the resonances make it at its frequency. The singer holds back where a low harmonic
    // meets a resonance, which moves the loudest moment of every harmonic.
    let shape = |f: f64| -> f64 { [(270.0, 60.0), (780.0, 70.0), (2300.0, 90.0)].iter().map(|(c, w)| 1.0 / (1.0 + ((f - c) / (0.5 * w)).powi(2)).sqrt()).sum() };
    let f0 = |t: f32| 65.4 * (t / 6.0).exp2();
    let mut y = vec![0.0f32; (6.0 * SR) as usize];
    let mut ph = 0.0f64;
    for (i, v) in y.iter_mut().enumerate() {
        let f = f0(i as f32 / SR) as f64;
        ph += f / SR as f64;
        let hold = (1..=6).map(|h| (shape(h as f64 * f) / h as f64).powi(2)).sum::<f64>().powf(-0.42);
        *v = (1..=50).map(|h| h as f64).map(|h| shape(h * f) / h * (std::f64::consts::TAU * (h * ph).fract()).sin()).sum::<f64>() as f32 * 0.1 * hold as f32;
    }
    let curve = reference::throat_curve(&y, SR, &f0, &|_| 1.0);
    for (guess, want) in [(260.0, 270.0), (850.0, 780.0), (2200.0, 2300.0)] {
        let got = reference::resonance(&curve, guess).unwrap();
        near(got / want, 1.0, 0.008, "resonance");
    }
    assert!(reference::resonance(&curve, 1500.0).is_none(), "nothing there");
}

#[test]
fn turning_speakers_and_worn_tape() {
    // Pulses once a turn, speeding up from 0.8 to 6.7 turns a second with a time constant of 1 s.
    let (mut ph, mut speed) = (0.0f64, 0.8f64);
    let x: Vec<f32> = (0..(10.0 * SR) as usize)
        .map(|i| {
            if i > 96_000 {
                speed += (6.7 - speed) / SR as f64;
            }
            ph += speed / SR as f64;
            let g = 0.3 + 0.7 * (0.5 + 0.5 * (std::f64::consts::TAU * ph).cos()).powi(2);
            (g * (std::f64::consts::TAU * 3000.0 * i as f64 / SR as f64).sin()) as f32
        })
        .collect();
    let t = reference::turns(&x, SR);
    let last = t.windows(2).next_back().unwrap();
    near(1.0 / (last[1] - last[0]), 6.7, 0.15, "last speed");
    // 95 % of 6.7 is reached after ln(5.9 / 0.335) = 2.87 s.
    let w = t.windows(2).find(|w| w[0] > 2.0 && 1.0 / (w[1] - w[0]) > 0.95 * 6.7).unwrap();
    near(w[1] - 2.0, 2.87, 0.3, "time to 95 %");

    // 6 cents each way at 4 Hz.
    let mut ph = 0.0f64;
    let y: Vec<f32> = (0..(4.0 * SR) as usize)
        .map(|i| {
            let c = 6.0 * (std::f64::consts::TAU * 4.0 * i as f64 / SR as f64).sin();
            ph += 3150.0 * (c / 1200.0).exp2() / SR as f64;
            (std::f64::consts::TAU * ph).sin() as f32
        })
        .collect();
    let c = reference::demodulate(&y[4_800..], 3150.0, 48, SR);
    let (r, d) = wobble(&c, 0.001, 0.5, 30.0).unwrap();
    near(r, 4.0, 0.01, "wow rate");
    near(d, 6.0, 0.1, "wow depth");
}

// ---------------------------------------------------------------------------------------------

#[test]
fn being_heard_in_a_mix() {
    let bed = profile(useful::backing());
    let of = |x: Vec<f32>| useful::heard_share(&profile(&mono(x)), &bed, 6.0);
    // A tone where the backing has nothing much is heard; the backing itself, 6 LU lower, never is.
    let lone = of(sine(6000.0, 0.2, SR, 2.5));
    assert!(lone > 0.5, "{lone}");
    let twin = useful::heard_share(&bed, &bed, 6.0);
    assert!(twin < 0.01, "{twin}");
}
#[test]
fn pads_that_move_and_pads_that_stand_still() {
    let n = (12.0 * SR) as usize;
    let still = mono(sine(220.0, 0.2, SR, 12.0));
    assert!(useful::movement(&still).0 < 0.2, "{:?}", useful::movement(&still));
    // Falling steadily is not movement; 3 dB up and down every four seconds is, 6 steps from end
    // to end.
    let fade = mono((0..n).map(|i| still.0[i] * 10f32.powf(-0.5 * i as f32 / n as f32)).collect());
    assert!(useful::movement(&fade).0 < 0.5, "{:?}", useful::movement(&fade));
    let sway = mono((0..n).map(|i| still.0[i] * 10f32.powf(0.15 * (TAU * i as f32 / SR / 4.0).sin())).collect());
    let (s, what) = useful::movement(&sway);
    assert_eq!(what, "level");
    // The straight line that is taken off tilts so few waves a little.
    near(s, 6.0, 1.0, "swing in steps");
}

#[test]
fn limits_letters_and_tables() {
    assert!(Limit::AtMost(-60.0).holds(-60.0) && !Limit::AtMost(-60.0).holds(-59.9));
    assert!(Limit::Between(1.0, 2.0).holds(1.5) && !Limit::Between(1.0, 2.0).holds(2.1));
    assert!(!Limit::AtMost(1.0).holds(f32::NAN), "a broken number never passes");
    assert_eq!(report::row("Q1", f32::NAN, "").verdict, report::Verdict::Fail);
    let mut ids: Vec<&str> = TESTS.iter().map(|t| t.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), TESTS.len(), "two tests share an id");
    let card = report::Card {
        slug: "x".into(),
        name: "X".into(),
        kind: "effect".into(),
        when: "2026-12-28 02:00".into(),
        rows: vec![report::row("Q1", -40.0, "a, \"quoted\" note"), report::row("Q2", -120.0, ""), report::skip("U1", "none")],
        more: String::new(),
        cost: String::new(),
    };
    let back = report::read(&format!("{}\n{}", report::HEADER, report::csv(&card)));
    assert_eq!(back.len(), 3);
    assert_eq!((back[0].note.as_str(), back[0].value, back[0].result.as_str()), ("a, \"quoted\" note", Some(-40.0), "fail"));
    assert_eq!((back[2].value, back[2].result.as_str()), (None, "skip"));
    assert_eq!((card.letter(Theme::Quality), card.letter(Theme::Usefulness)), ("B", "-"));
}

#[test]
fn own_spread_is_taken_off() {
    let a = Steps { level: 3.0, bright: -2.0, ..Default::default() };
    let own = Steps { level: 1.0, bright: 5.0, ..Default::default() };
    let d = a.beyond(&own);
    assert_eq!((d.level, d.bright, d.size(), d.largest()), (2.0, -0.0, 2.0, "level"));
    let _ = Rng(1);
}

#[test]
fn a_tremolo_is_heard_through_drums() {
    // The mean size of a sine of 3 dB is 6 / pi = 1.91 dB, which is 3.8 steps of half a dB.
    let make = |beats: bool, depth: f32| -> Stereo {
        mono((0..115_200).map(|i| {
            let t = i as f32 / SR;
            let hit = if beats { 10f32.powf(-1.2 * (t * 4.0).fract()) } else { 1.0 };
            0.3 * hit * (TAU * 440.0 * t).sin() * 10f32.powf(depth / 20.0 * (TAU * 6.0 * t).sin())
        }).collect())
    };
    let m = Marks { held: (0.0, 0.0), tail: (2.3, 2.4) };
    let steps = |beats: bool, depth: f32| Profile::of(&make(beats, 0.0), SR, m).steps_to(&Profile::of(&make(beats, depth), SR, m));
    assert_eq!(steps(true, 0.0).size(), 0.0);
    for beats in [false, true] {
        let s = steps(beats, 3.0);
        // Less with drums, because the quiet ends of the beats do not count.
        assert!((3.2..4.3).contains(&s.sway.abs()), "{beats} {s:?}");
        assert!(steps(beats, 0.3).size() < 1.0, "a third of a dB is nothing: {beats} {:?}", steps(beats, 0.3));
    }
}

#[test]
fn what_is_left_after_letting_go() {
    // A steady 1 kHz tone that falls by 60 dB in `d` seconds: the mean power of its tail is an integral.
    let tone = |d: f32| {
        let n = (1.5 * SR) as usize;
        mono((0..n).map(|i| { let t = i as f32 / SR; 0.5 * 10f32.powf(-3.0 * t / d) * (std::f32::consts::TAU * 1000.0 * t).sin() }).collect())
    };
    let left = |d: f32| Profile::of(&tone(d), SR, Marks { held: (0.0, 1.0), tail: (1.0, 1.5) }).left_db;
    let want = |d: f64| {
        let k = 6.0 * std::f64::consts::LN_10 / d;
        10.0 * (0.125 * ((-k).exp() - (-1.5 * k).exp()) / (0.5 * k)).log10()
    };
    for d in [0.8f32, 1.5, 4.0] {
        near(left(d), want(d as f64) as f32, 0.3, "mean level of the tail");
    }
}
