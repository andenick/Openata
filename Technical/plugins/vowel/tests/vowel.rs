use ct_core::{Note, Timed};
use ct_test::*;
use ct_vowel::PLUGIN;
use ct_vowel::tract::{L0, areas, response, targets};

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// Amplitude at `hz`, Hann window.
fn tone(x: &[f32], hz: f32, sr: f32) -> f32 {
    let (mut c, mut s, n) = (0.0f64, 0.0f64, x.len() as f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}
/// How far the strongest tone within 20 cents of `hz` is from it, in cents.
fn cents(x: &[f32], hz: f32, sr: f32) -> f32 {
    (-40..=40).map(|k| k as f32 * 0.5).max_by(|a, b| tone(x, hz * 2f32.powf(a / 1200.0), sr).total_cmp(&tone(x, hz * 2f32.powf(b / 1200.0), sr))).unwrap()
}
fn key_hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// One steady singer, no human error, no room.
fn plain(sr: f32) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, sr);
    rig.set(&[("singers", 1.0), ("looseness", 0.0), ("vibrato", 0.0), ("breath", 0.0), ("room", 0.0), ("size", L0), ("attack", 3.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

#[test]
fn sings_in_tune_at_any_rate() {
    for (sr, key) in [(44_100.0, 45), (48_000.0, 60), (48_000.0, 84), (96_000.0, 69), (192_000.0, 57)] {
        let y = plain(sr).note(key, 0.8, 1.0, 1.0).0;
        let c = cents(&y[(0.4 * sr) as usize..(0.7 * sr) as usize], key_hz(key), sr);
        println!("key {key} at {sr} Hz: {c:+.1} cents");
        assert!(c.abs() <= 1.0);
    }
}

/// The first two peaks of the tube are where the vowel says they should be, at every corner of the chart.
#[test]
fn vowels_have_the_right_resonances() {
    let mut worst = 0.0f32;
    for (name, front, open) in [("oo", 0.0, 0.0), ("ee", 1.0, 0.0), ("ah", 0.0, 1.0), ("a", 1.0, 1.0), ("uh", 0.5, 0.5), ("eh", 0.9, 0.6)] {
        let a = areas(front, open, 0.4);
        let g = |hz: f32| response(&a, L0, hz);
        let peaks: Vec<f32> = (100..3500).map(|h| h as f32).filter(|h| g(*h) > g(h - 1.0) && g(*h) >= g(h + 1.0)).collect();
        let t = targets(front, open);
        let off = (0..2).map(|k| (peaks[k] / t[k] - 1.0).abs() * 100.0).fold(0.0, f32::max);
        println!("{name}: {:.0} and {:.0} Hz, wanted {:.0} and {:.0}", peaks[0], peaks[1], t[0], t[1]);
        worst = worst.max(off);
    }
    println!("worst error {worst:.1} %");
    assert!(worst < 5.0);
}

/// The formula in the picture and the running tube agree, so the picture tells the truth: from one
/// vowel to another every harmonic changes by what the two curves say.
#[test]
fn picture_matches_the_sound() {
    let f0 = key_hz(45);
    let sung = |front: f32, open: f32| {
        let mut rig = plain(SR);
        rig.set(&[("tongue", front), ("mouth", open), ("size", 15.0)]);
        let y = rig.note(45, 1.0, 1.0, 1.0).0;
        let length = 15.0 * 2f32.powf(15.0 / 12.0 * 0.15);
        let a = areas(front, open, 0.4);
        (1..=40).map(|k| { let hz = f0 * k as f32; db(tone(&y[24_000..], hz, SR)) - db(response(&a, length, hz)) }).collect::<Vec<_>>()
    };
    let (a, b) = (sung(0.1, 0.9), sung(1.0, 0.1));
    let d: Vec<f32> = a.iter().zip(&b).map(|(a, b)| a - b).collect();
    let mean = d.iter().sum::<f32>() / d.len() as f32;
    let off = d.iter().map(|x| (x - mean).abs()).fold(0.0, f32::max);
    println!("40 harmonics up to 4.4 kHz agree within {off:.2} dB");
    assert!(off < 1.5);
}

/// A note that starts on or off a resonance sounds about as loud.
#[test]
fn level_is_even_across_keys_and_vowels() {
    let mut all = vec![];
    for (front, open) in [(0.0, 0.0), (1.0, 0.0), (0.1, 1.0), (0.4, 0.5)] {
        for key in [43, 50, 57, 64, 71, 78] {
            let mut rig = plain(SR);
            rig.set(&[("tongue", front), ("mouth", open)]);
            all.push(db(rms(&rig.note(key, 0.8, 0.8, 0.8).0[14_400..])));
        }
    }
    let (lo, hi) = all.iter().fold((f32::MAX, f32::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    println!("level between {lo:.1} and {hi:.1} dB, {:.1} apart", hi - lo);
    assert!(hi - lo < 13.0);
}

/// Pressing one of two held notes makes that one louder and brighter and leaves the other alone.
#[test]
fn pressure_belongs_to_one_note() {
    let play = |v: f32| {
        let mut rig = plain(SR);
        let z = vec![0.0; 72_000];
        rig.run(&z, &z, None, &[on(0, 50, 0.6), on(0, 61, 0.6), press(24_000, 61, v)]).0[36_000..].to_vec()
    };
    let (soft, hard) = (play(0.0), play(1.0));
    let part = |y: &[f32], key: u8, a: usize, b: usize| (a..=b).map(|k| tone(y, key_hz(key) * k as f32, SR).powi(2)).sum::<f32>().sqrt();
    let change = |key, a, b| db(part(&hard, key, a, b)) - db(part(&soft, key, a, b));
    let (own, top, other) = (change(61, 1, 3), change(61, 6, 14), change(50, 1, 8));
    println!("pressed note {own:+.1} dB, its upper harmonics {top:+.1} dB, the other note {other:+.2} dB");
    assert!(top > own + 3.0 && own > 1.5 && other.abs() < 0.5);
}

#[test]
fn pressure_sweep_has_no_zipper() {
    let play = |moves: bool| {
        let mut rig = plain(SR);
        let z = vec![0.0; 48_000];
        let mut ev = vec![on(0, 57, 0.8)];
        // As coarse as MIDI gets: 127 steps in half a second.
        ev.extend((1..=127).filter(|_| moves).map(|k| press(12_000 + k * 188, 57, k as f32 / 127.0)));
        if !moves { ev.push(press(100, 57, 1.0)); }
        rig.run(&z, &z, None, &ev).0
    };
    let step = |x: &[f32]| x[12_000..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let ratio = step(&play(true)) / step(&play(false));
    println!("sharpest corner while pressing is {ratio:.2} times that of the note held hard");
    assert!(ratio < 1.15);
}

#[test]
fn bend_and_swell() {
    let mut rig = plain(SR);
    let z = vec![0.0; 48_000];
    let bend = Timed { at: 9_600, note: Note::Bend { semis: 3.5, ch: 0, key: Some(57) } };
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), bend]).0;
    let c = cents(&y[24_000..40_000], key_hz(57) * 2f32.powf(3.5 / 12.0), SR);
    let mut rig = plain(SR);
    rig.set(&[("press_to", 3.0), ("press", 1.0)]);
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(24_000, 57, 1.0)]).0;
    let grew = db(rms(&y[36_000..])) - db(rms(&y[12_000..24_000]));
    println!("bend off by {c:.1} cents; swell grows {grew:.0} dB");
    assert!(c.abs() <= 1.0 && grew > 24.0);
}

/// Nine notes on eight voices: the stolen voice must not click.
#[test]
fn stealing_is_silent() {
    let play = |keys: &[u8]| {
        let mut rig = plain(SR);
        let z = vec![0.0; 48_000];
        let ev: Vec<Timed> = keys.iter().enumerate().map(|(i, k)| on(if i < 8 { 0 } else { 24_000 }, *k, 0.8)).collect();
        rig.run(&z, &z, None, &ev).0
    };
    let corner = |x: &[f32]| x.windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let y = play(&[45, 48, 52, 55, 57, 60, 64, 67, 69]);
    let ratio = corner(&y[23_900..24_600]) / corner(&y[12_000..23_900]);
    println!("sharpest corner at the theft is {ratio:.2} times the chord's own");
    assert!(ratio < 1.5);
}

/// Processor time of this thread in seconds, which other programs do not disturb much.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|v| v.parse::<f64>().ok()).map_or(0.0, |ns| ns * 1e-9)
}
/// Eight notes of four singers: the most it can be asked to do.
#[test]
fn full_choir_fits() {
    let mut rig = plain(SR);
    rig.set(&[("singers", 4.0), ("room", 0.4)]);
    let z = vec![0.0; 48_000];
    let ev: Vec<Timed> = (0..8).map(|k| on(0, 45 + 4 * k, 0.8)).collect();
    let t = cpu();
    rig.run(&z, &z, None, &ev);
    let load = (cpu() - t) * 100.0;
    println!("32 singers load one core {load:.0} %");
    assert!(load < 100.0);
}

/// Peak of four keys struck at full velocity and pressed to the bottom, in dBFS, before the ceiling can act: played
/// with Level 24 dB down, and the 24 dB added again.
fn dug_in(set: &[(&str, f32)], level: f32, v: f32) -> f32 {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(set).set(&[("level", level - 24.0)]);
    let z = vec![0.0; 72_000];
    let keys = [48, 55, 60, 64];
    let mut ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, 1.0)).collect();
    ev.extend((1..=40).filter(|_| v > 0.0).flat_map(|i| keys.map(|k| press(9_600 + 480 * i, k, v * i as f32 / 40.0))));
    let (l, r) = rig.run(&z, &z, None, &ev);
    db(peak(&l).max(peak(&r))) + 24.0
}

/// Opening the mouth and firming the folds adds treble and resonance. The singer holds back for it.
#[test]
fn a_dug_in_chord_is_stronger_but_not_a_burst() {
    for (name, set) in [
        ("default", vec![]),
        ("Sing out 100 %", vec![("press", 1.0)]),
        ("Sing out 100 % from a hum", vec![("press", 1.0), ("nose", 1.0), ("mouth", 0.0)]),
        ("Sing out 100 % from oo", vec![("press", 1.0), ("tongue", 0.0), ("mouth", 0.0)]),
        ("Sing out 100 % from ee, tense", vec![("press", 1.0), ("tongue", 1.0), ("mouth", 0.0), ("tension", 0.8), ("singers", 1.0)]),
    ] {
        let (rest, hard) = (dug_in(&set, 0.0, 0.0), dug_in(&set, 0.0, 1.0));
        println!("{name}: four hard keys peak at {rest:+.1} dBFS, pressed at {hard:+.1}");
        assert!(hard < 6.0, "{name}: {rest:+.1} to {hard:+.1} dBFS");
    }
}

/// Press depth decides how low a swelling note starts, so a keyboard without pressure can still play it.
#[test]
fn swell_goes_by_its_depth() {
    let level = |depth: f32, v: f32| {
        let mut rig = plain(SR);
        rig.set(&[("press_to", 3.0), ("press", depth)]);
        let z = vec![0.0; 72_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 57, 0.8), press(9_600, 57, v)]).0[36_000..]))
    };
    let full = level(0.0, 0.0);
    let rest = [0.5, 0.8, 1.0, -1.0].map(|d| level(d, 0.0) - full);
    let down = [0.5, 0.8, 1.0, -1.0].map(|d| level(d, 1.0) - full);
    println!("against no swell: at rest {rest:.1?} dB, pressed {down:.1?} dB at depths 50, 80, 100 and -100 %");
    assert!((-8.0..-4.0).contains(&rest[0]) && (-16.0..-10.0).contains(&rest[1]) && rest[2] < -24.0 && rest[3].abs() < 1.0);
    assert!(down[..3].iter().all(|d| d.abs() < 1.0) && down[3] < -24.0);
}

/// The ceiling holds whatever the knobs say.
#[test]
fn the_ceiling_holds() {
    let mut rig = plain(SR);
    rig.set(&[("level", 6.0), ("press", 1.0)]);
    let y = pressed(&mut rig, true).peak;
    println!("loudest peak at Level +6 dB: {:.2} dBFS", db(y));
    assert!(y > 0.6 && y <= 0.945);
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
#[test]
fn a_taken_voice_keeps_its_new_note() {
    const VOICES: u8 = 8;
    let at = |t: f32| (t * SR) as u32;
    let mut worst = (f32::MAX, 0.0f32);
    for step in 0..72 {
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let t = 0.06 + step as f32 * 32.0 / SR;
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("attack", 3.0), ("release", 20.0), ("room", 0.0), ("vibrato", 0.0), ("looseness", 0.0)]);
        let mut ev: Vec<Timed> = (0..VOICES).flat_map(|i| [on(0, 36 + 2 * i, 0.8), off(at(if i < 3 { 0.06 } else { t + 0.02 }), 36 + 2 * i)]).collect();
        // Only the last of the new keys is held, so that it can be heard alone.
        ev.extend((VOICES..VOICES + 3).flat_map(|i| [on(at(t), 36 + 2 * i, 0.8), off(at(t + if i == VOICES + 2 { 0.3 } else { 0.02 }), 36 + 2 * i)]));
        ev.sort_by_key(|e| e.at);
        let still = vec![0.0; at(0.9) as usize];
        let y = rig.run(&still, &still, None, &ev).0;
        let level = |a: f32, b: f32| rms(&y[at(t + a) as usize..at(t + b) as usize]);
        worst = (worst.0.min(level(0.2, 0.28)), worst.1.max(level(0.6, 0.7)));
    }
    println!("the new note is at least at {:.0} dB and leaves at most {:.0} dB behind", db(worst.0), db(worst.1));
    assert!(worst.0 > 0.003 && worst.1 < 0.000_3);
}
