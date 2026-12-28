use ct_chorale::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
const LAT: usize = 1280;

fn rig(values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(values);
    r
}
/// One added voice alone, without any human touch.
fn solo(interval: f32, values: &[(&str, f32)]) -> Rig {
    let mut r = rig(&[("voice_1", interval), ("voice_2", 0.0), ("humanise", 0.0), ("spread", 0.0), ("mix", 1.0), ("formant_follow", 0.0), ("tune", 0.0), ("breath", 1.0)]);
    r.set(values);
    r
}
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}
/// Hann-windowed amplitude at `hz`.
fn tone(x: &[f32], hz: f64) -> f32 {
    let n = x.len() as f64;
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz * i as f64 / SR as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}
fn hz(note: f32) -> f64 {
    440.0 * ((note as f64 - 69.0) / 12.0).exp2()
}
/// A sung vowel: pulses through three resonances. `pitch` gives a MIDI note for every second.
fn sing(pitch: impl Fn(f32) -> f32, formants: [f32; 3], secs: f32) -> Vec<f32> {
    let mut f = formants.map(|_| [0.0f64; 2]);
    let mut phase = 0.0f64;
    let n = (secs * SR) as usize;
    let mut y = vec![];
    for i in 0..n {
        let inc = hz(pitch(i as f32 / SR)) / SR as f64;
        phase += inc;
        // Band-limited pulse train: a polynomial-corrected saw, leaking.
        phase -= phase.floor();
        let mut saw = 1.0 - 2.0 * phase;
        if phase < inc {
            let t = phase / inc;
            saw += t + t - t * t - 1.0;
        } else if phase > 1.0 - inc {
            let t = (phase - 1.0) / inc;
            saw += t * t + t + t + 1.0;
        }
        let mut out = 0.0;
        for (k, s) in f.iter_mut().enumerate() {
            let (w, bw) = (std::f64::consts::TAU * formants[k] as f64 / SR as f64, [70.0, 90.0, 130.0][k]);
            let r = (-std::f64::consts::PI * bw / SR as f64).exp();
            let v = saw * (1.0 - r) + 2.0 * r * w.cos() * s[0] - r * r * s[1];
            *s = [v, s[0]];
            out += v * [1.0, 0.7, 0.35][k];
        }
        y.push(out as f32);
    }
    let p = peak(&y);
    y.iter().map(|v| v * 0.5 / p).collect()
}
/// Levels of the first harmonics up to 3.5 kHz, in dB.
fn harmonics(x: &[f32], note: f32) -> Vec<(f64, f32)> {
    (1..).map(|k| k as f64 * hz(note)).take_while(|f| *f < 3500.0).map(|f| (f, db(tone(x, f)))).collect()
}
/// Where the energy sits between two frequencies.
fn centre(h: &[(f64, f32)], lo: f64, hi: f64) -> f64 {
    let (mut a, mut b) = (0.0, 0.0);
    for (f, l) in h.iter().filter(|h| h.0 > lo && h.0 < hi) {
        let p = 10f64.powf(*l as f64 / 10.0);
        a += p * f;
        b += p;
    }
    a / b
}
/// The pitch that gives the most energy on the first eight harmonics, near a guess.
fn pitch_of(x: &[f32], near: f32) -> f32 {
    let x = &x[..x.len().min(9600)];
    let score = |n: f32| (1..=6).map(|k| tone(x, hz(n) * k as f64).powi(2)).sum::<f32>();
    let (mut c, mut step) = (near, 0.05);
    while step > 0.0005 {
        c = [c - 2.0 * step, c - step, c, c + step, c + 2.0 * step].into_iter().max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap();
        step *= 0.6;
    }
    c
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn low_range_tracks_the_bottom_of_a_four_string_bass() {
    for key in [28.0, 29.0, 30.0] {
        let mut r = solo(15.0, &[("range", 0.0), ("scale", 7.0)]);
        // PSOLA keeps the source spectrum. Give the bass a second partial to carry the octave.
        let mut x = sine(hz(key) as f32, 0.25, SR, 1.5);
        for (s, v) in x.iter_mut().zip(sine(hz(key + 12.0) as f32, 0.1, SR, 1.5)) {
            *s += v;
        }
        let y = r.mono(&x);
        let lead = r.shared.viz.get(0);
        assert!((lead - key).abs() < 0.05, "key {key}, detected {lead}");
        let octave = hz(key + 12.0);
        let heard = tone(&y[24_000..], octave);
        assert!(heard > 0.02 && heard > 5.0 * tone(&y[24_000..], hz(key + 13.0)), "key {key}, octave level {heard}");
        assert_eq!(r.engine.latency(), 2400);
    }
}

const VOWEL: [f32; 3] = [600.0, 1100.0, 2500.0];

/// The states a user will see besides the two standard ones, written when CT_SHOTS is set.
#[test]
fn extra_views() {
    if std::env::var_os("CT_SHOTS").is_none() {
        return;
    }
    let tune = [64.0, 62.0, 60.0, 62.0, 64.0, 64.0, 64.0, 62.0, 62.0, 62.0, 64.0, 67.0, 67.0];
    let x = sing(|t| tune[((t / 0.4) as usize).min(12)] - 1.5 * (1.0 - (t % 0.4) * 14.0).max(0.0) + 0.3 * (t * 34.0).sin() * ((t % 0.4) * 3.0).min(1.0), VOWEL, 5.1);
    let mut r = rig(&[]);
    let t = cpu();
    r.mono(&x);
    println!("processor time {:.1} %", (cpu() - t) * 100.0 / 5.1);
    for (k, p) in [None].into_iter().chain(PLUGIN.def.presets.iter().map(Some)).enumerate() {
        for sung in [true, false] {
            if !sung && k > 1 {
                continue;
            }
            let mut r = rig(&[]);
            if let Some(p) = p {
                r.preset(p.name);
                r.shared.with_history(|h| h.preset = Some(p.name.to_string()));
            }
            if sung {
                r.mono(&x);
            }
            let mut h = ct_ui::Headless::new(&PLUGIN, r.shared.clone(), true, 2.0);
            (0..6).for_each(|_| h.frame(vec![]));
            h.save(&screenshot_dir().join(format!("chorale_x{}.png", if sung { k } else { 20 + k }))).unwrap();
        }
    }
}
/// Processor time spent by this thread, in seconds; other programs do not count.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 1e-9
}

#[test]
fn pitch_is_right_and_formants_stay() {
    for (interval, semis) in [(12.0, 7.0), (11.0, 5.0), (15.0, 12.0), (4.0, -7.0), (1.0, -12.0), (8.0, 0.0)] {
        let x = sing(|_| 48.0, VOWEL, 1.5);
        let y = solo(interval, &[("scale", 7.0)]).mono(&x);
        let part = &y[36_000..60_000];
        let got = pitch_of(part, 48.0 + semis);
        // Compare with the same vowel really sung at that pitch.
        let real = sing(|_| 48.0 + semis, VOWEL, 1.5);
        let (a, b) = (harmonics(part, 48.0 + semis), harmonics(&real[36_000..60_000], 48.0 + semis));
        let gain = a.iter().zip(&b).map(|(a, b)| a.1 - b.1).sum::<f32>() / a.len() as f32;
        let off = (a.iter().zip(&b).map(|(a, b)| (a.1 - b.1 - gain).powi(2)).sum::<f32>() / a.len() as f32).sqrt();
        let (f1, f2) = (centre(&a, 200.0, 900.0) / centre(&b, 200.0, 900.0), centre(&a, 900.0, 1700.0) / centre(&b, 900.0, 1700.0));
        let cents = (got - 48.0 - semis) * 100.0;
        println!("{semis:+} st: {cents:+.2} cents, level {:+.1} dB, formants {:+.1} % and {:+.1} %, harmonics {off:.1} dB from a sung note", db(rms(part) / rms(&x[36_000..60_000])), 100.0 * (f1 - 1.0), 100.0 * (f2 - 1.0));
        assert!(cents.abs() < 1.0 && off < 3.0);
    }
}

#[test]
fn formants_move_alone() {
    let x = sing(|_| 48.0, VOWEL, 1.5);
    for st in [-5.0, 4.0] {
        let y = solo(8.0, &[("formant", st)]).mono(&x);
        let part = &y[36_000..60_000];
        let k = (st / 12.0).exp2();
        let real = sing(|_| 48.0, VOWEL.map(|f| f * k), 1.5);
        let (a, b) = (harmonics(part, 48.0), harmonics(&real[36_000..60_000], 48.0));
        let (lo, hi) = (200.0 * k as f64, 900.0 * k as f64);
        println!("formant {st:+} st: pitch {:+.2} cents, first formant {:+.1} % from where it should be, level {:+.1} dB", (pitch_of(part, 48.0) - 48.0) * 100.0, 100.0 * (centre(&a, lo, hi) / centre(&b, lo, hi) - 1.0), db(rms(part) / rms(&x[36_000..60_000])));
        assert!((centre(&a, lo, hi) / centre(&b, lo, hi) - 1.0).abs() < 0.2 && (pitch_of(part, 48.0) - 48.0).abs() < 0.01);
    }
}

/// C D E F G A B C with a third above must give E F G A B C D E.
#[test]
fn thirds_follow_the_scale() {
    for (scale, tune, melody, want) in [(0.0, 0.0, [60, 62, 64, 65, 67, 69, 71, 72], [64, 65, 67, 69, 71, 72, 74, 76]), (1.0, 1.0, [60, 62, 63, 65, 67, 68, 70, 72], [63, 65, 67, 68, 70, 72, 74, 75])] {
        // Sung 20 cents flat: Tune at 100 % must put the third right.
        let x = sing(|t| melody[((t / 0.4) as usize).min(7)] as f32 - 0.2, VOWEL, 3.2);
        let y = solo(10.0, &[("scale", scale), ("tune", tune)]).mono(&x);
        let mut off = vec![];
        for (k, w) in want.iter().enumerate() {
            let part = &y[LAT + k * 19_200 + 6000..(LAT + (k + 1) * 19_200 - 1200).min(y.len())];
            off.push((pitch_of(part, *w as f32 - 0.2 * (1.0 - tune)) - *w as f32) * 100.0);
        }
        println!("scale {scale}, tune {tune}: cents from the right notes {off:.1?}");
        assert!(off.iter().all(|o| (o + 20.0 * (1.0 - tune)).abs() < 3.0));
    }
}

#[test]
fn breath_passes_and_edges_do_not_click() {
    let mut rng = Rng(5);
    let x: Vec<f32> = (0..96_000).map(|_| 0.2 * rng.bipolar()).collect();
    let y = solo(12.0, &[]).mono(&x);
    println!("noise through one voice: residual {:.0} dBFS", db(worst(&y[LAT + 4800..], &x[4800..])));
    // Vowels between hisses, as in words.
    let v = sing(|t| 50.0 + 3.0 * (t * 2.0).sin(), VOWEL, 4.0);
    let x: Vec<f32> = v.iter().enumerate().map(|(i, v)| {
        let t = (i as f32 / SR * 2.5).fract();
        let g = ((0.6 - t) * 12.0).clamp(0.0, 1.0) * (t * 20.0).min(1.0);
        v * g + 0.02 * rng.bipolar() * (1.0 - g)
    }).collect();
    let y = solo(10.0, &[]).mono(&x);
    let step = |x: &[f32]| x.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max);
    println!("sharpest corner: input {:.3}, output {:.3}", step(&x), step(&y));
    assert!(step(&y) < 2.0 * step(&x));
}

#[test]
fn mix_zero_is_the_input() {
    let (x, _) = music(SR, 3.0, 3);
    let y = rig(&[("mix", 0.0)]).mono(&x);
    println!("mix 0: residual {:.0} dBFS", db(worst(&y[LAT..], &x)));
    assert!(db(worst(&y[LAT..], &x)) < -120.0);
}

/// Leaps, scoops and vibrato must not send the voices an octave away.
#[test]
fn no_octave_slips() {
    let tune = [64.0, 57.0, 60.0, 72.0, 60.0, 48.0, 55.0, 67.0];
    let mut rng = Rng(3);
    let x: Vec<f32> = sing(|t| tune[((t / 0.4) as usize).min(7)] - 1.5 * (1.0 - (t % 0.4) * 14.0).max(0.0) + 0.4 * (t * 34.0).sin(), VOWEL, 3.2).iter().map(|x| x + 0.004 * rng.bipolar()).collect();
    let mut r = solo(8.0, &[]);
    r.block = 480;
    let (mut wrong, mut gaps) = (0, 0);
    for (k, part) in x.chunks(480).enumerate() {
        r.mono(part);
        let (t, heard) = (k as f32 * 0.01, r.shared.viz.get(1));
        let near = |t: f32| (heard - tune[((t.max(0.0) / 0.4) as usize).min(7)]).abs() < 2.5;
        // Late by the plugin's delay, plus the time a change takes to be heard.
        if k > 8 && !(near(t - 0.02) || near(t - 0.075)) {
            if heard > 0.0 { wrong += 1 } else { gaps += 1 }
        }
    }
    println!("melody with leaps up to an octave: wrong note {wrong}, no note {gaps} of 312 times");
    assert!(wrong <= 1 && gaps <= 16);
}

/// Unsteady pitch and breath noise, as in a real throat: the harmony must not get rougher than
/// the lead itself is.
#[test]
fn rough_voices_stay_smooth() {
    let mut rng = Rng(11);
    let mut wobble = 0.0;
    let bend: Vec<f32> = (0..4800).map(|_| { wobble = 0.97 * wobble + 0.03 * rng.bipolar(); 1.2 * wobble }).collect();
    let sung = |note: f32, rng: &mut Rng| -> Vec<f32> { sing(|t| note + bend[((t * 1000.0) as usize).min(4799)] + 0.3 * (t * 35.0).sin(), VOWEL, 3.0).iter().map(|x| x + 0.01 * rng.bipolar()).collect() };
    let x = sung(52.0, &mut rng);
    let real = sung(59.0, &mut rng);
    let y = solo(12.0, &[("scale", 7.0)]).mono(&x);
    // Loudness over 20 ms windows: how much it flutters.
    let flutter = |x: &[f32]| {
        let e: Vec<f32> = x[24_000..].chunks_exact(960).map(|c| db(rms(c))).collect();
        let m = e.iter().sum::<f32>() / e.len() as f32;
        (e.iter().map(|e| (e - m).powi(2)).sum::<f32>() / e.len() as f32).sqrt()
    };
    println!("loudness flutter: lead {:.2} dB, harmony {:.2} dB, a real singer on that note {:.2} dB", flutter(&x), flutter(&y), flutter(&real));
    assert!(flutter(&y) < flutter(&real) + 1.0);
}
