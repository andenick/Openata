use ct_core::{Note, Timed};
use ct_test::*;
use ct_reed::PLUGIN;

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
const NAMES: [&str; 4] = ["clarinet", "saxophone", "flute", "brass"];
/// One steady player, no human error, no room, chords.
fn plain(sr: f32, kind: usize) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, sr);
    rig.set(&[("instrument", kind as f32), ("play", 1.0), ("looseness", 0.0), ("vibrato", 0.0), ("room", 0.0), ("air", 0.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

/// Every pipe settles on the played note, from the softest breath to full, at any sample rate.
#[test]
fn plays_in_tune() {
    let mut worst = 0.0f32;
    for (sr, key, breath) in [(44_100.0, 45, 0.3), (48_000.0, 60, 0.05), (48_000.0, 84, 1.0), (96_000.0, 72, 0.6), (192_000.0, 57, 0.4)] {
        for kind in 0..4 {
            let mut rig = plain(sr, kind);
            rig.set(&[("breath", breath)]);
            let y = rig.note(key, 0.75, 1.0, 1.0).0;
            let c = cents(&y[(0.5 * sr) as usize..(0.8 * sr) as usize], key_hz(key), sr);
            assert!(c.abs() <= 2.0, "{} key {key} at {sr} Hz: {c:+.1} cents", NAMES[kind]);
            worst = worst.max(c.abs());
        }
    }
    println!("furthest from the note: {worst:.1} cents");
}

/// No combination of lip and breath leaves a pipe silent, squeaking or an octave off.
#[test]
fn always_speaks() {
    let (mut worst, mut slowest) = (1.0f32, 0);
    for kind in 0..4 {
        for lip in [0.0, 0.4, 1.0] {
            for breath in [0.05, 0.4, 1.0] {
                for key in [38, 57, 76, 88] {
                    let mut rig = plain(SR, kind);
                    rig.set(&[("lip", lip), ("breath", breath), ("dynamics", 0.0), ("attack", 2.0)]);
                    let y = rig.note(key, 0.8, 0.45, 0.45).0;
                    let x = &y[14_400..];
                    let f = key_hz(key);
                    let own = (1..=20).map(|k| f * k as f32).filter(|f| *f < 18_000.0).map(|f| tone(x, f, SR).powi(2) * 0.5).sum::<f32>().sqrt() / rms(x);
                    assert!(own > 0.85, "{} lip {lip} breath {breath} key {key}: only {own:.2} of it is the note", NAMES[kind]);
                    worst = worst.min(own);
                    slowest = slowest.max(y.chunks(480).position(|c| rms(c) > 0.4 * rms(x)).unwrap_or(99));
                }
            }
        }
    }
    println!("at least {:.0} % of the sound is the note; the slowest start takes {} ms", worst * 100.0, slowest * 10);
    assert!(slowest <= 12);
}

/// Each pipe sounds like its own physics.
#[test]
fn pipes_differ() {
    let h = |kind: usize| {
        let y = plain(SR, kind).note(53, 0.75, 1.0, 1.0).0;
        let t: Vec<f32> = (1..=8).map(|k| db(tone(&y[24_000..], key_hz(53) * k as f32, SR))).collect();
        println!("{:9} harmonics {:.0?} dB", NAMES[kind], t);
        t
    };
    let (cane, cone, jet, lips) = (h(0), h(1), h(2), h(3));
    // A straight tube with a reed has weak even harmonics, a cone has all of them, a flute is
    // mostly its fundamental and brass is not.
    assert!(cane[2] - cane[1] > 15.0 && (cone[1] - cone[0]).abs() < 8.0);
    assert!(jet[0] - jet[1] > 12.0 && lips[0] - lips[1] < 12.0);
}

/// Processor time of this thread in seconds, which other programs do not disturb much.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|v| v.parse::<f64>().ok()).map_or(0.0, |ns| ns * 1e-9)
}
/// Eight notes of three players: the most it can be asked to do.
#[test]
fn full_section_fits() {
    let mut rig = plain(SR, 3);
    rig.set(&[("players", 3.0), ("blare", 1.0), ("mute", 0.5), ("room", 0.4)]);
    let z = vec![0.0; 96_000];
    let ev: Vec<Timed> = (0..8).map(|k| on(0, 48 + 3 * k, 0.8)).collect();
    let t = cpu();
    rig.run(&z, &z, None, &ev);
    let load = (cpu() - t) / 2.0 * 100.0;
    println!("24 pipes with mute and blare load one core {load:.0} %");
    assert!(load < 100.0);
}

/// Pressing one of two held notes makes that one louder and brighter and leaves the other alone.
#[test]
fn pressure_belongs_to_one_note() {
    let play = |v: f32| {
        let mut rig = plain(SR, 1);
        let z = vec![0.0; 72_000];
        rig.run(&z, &z, None, &[on(0, 50, 0.6), on(0, 61, 0.6), press(24_000, 61, v)]).0[36_000..].to_vec()
    };
    let (soft, hard) = (play(0.0), play(1.0));
    let part = |y: &[f32], key: u8, a: usize, b: usize| (a..=b).map(|k| tone(y, key_hz(key) * k as f32, SR).powi(2)).sum::<f32>().sqrt();
    let change = |key, a, b| db(part(&hard, key, a, b)) - db(part(&soft, key, a, b));
    let (own, top, other) = (change(61, 1, 2), change(61, 8, 16), change(50, 1, 8));
    println!("pressed note {own:+.1} dB, its upper harmonics {top:+.1} dB, the other note {other:+.2} dB");
    assert!(top > own + 4.0 && own > 3.0 && other.abs() < 0.5);
}

#[test]
fn pressure_sweep_has_no_zipper() {
    let play = |moves: bool| {
        let mut rig = plain(SR, 1);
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
    let mut rig = plain(SR, 1);
    let z = vec![0.0; 48_000];
    let bend = Timed { at: 9_600, note: Note::Bend { semis: 3.5, ch: 0, key: Some(57) } };
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), bend]).0;
    let c = cents(&y[24_000..40_000], key_hz(57) * 2f32.powf(3.5 / 12.0), SR);
    let mut rig = plain(SR, 1);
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
        let mut rig = plain(SR, 1);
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

/// Low breath that a finger blows up to full: every pipe gets stronger, none bursts.
#[test]
fn a_dug_in_chord_is_stronger_but_not_a_burst() {
    for kind in 0..4 {
        for breath in [0.05, 0.45] {
            let set = [("instrument", kind as f32), ("play", 1.0), ("breath", breath), ("press", 1.0)];
            let (rest, hard) = (dug_in(&set, 0.0, 0.0), dug_in(&set, 0.0, 1.0));
            println!("{} at Breath {breath}: four hard keys peak at {rest:+.1} dBFS, pressed at {hard:+.1}", NAMES[kind]);
            assert!(hard < 3.0 && hard > rest, "{} at Breath {breath}: {rest:+.1} to {hard:+.1} dBFS", NAMES[kind]);
        }
    }
}

/// Press depth decides how low a swelling note starts, so a keyboard without pressure can still play it.
#[test]
fn swell_goes_by_its_depth() {
    let level = |depth: f32, v: f32| {
        let mut rig = plain(SR, 1);
        rig.set(&[("press_to", 3.0), ("press", depth), ("breath", 0.95), ("dynamics", 0.0)]);
        let z = vec![0.0; 72_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 57, 0.8), press(9_600, 57, v)]).0[36_000..]))
    };
    let full = level(0.0, 0.0);
    let rest = [0.5, 0.8, 1.0].map(|d| level(d, 0.0) - full);
    let down = [0.5, 0.8, 1.0].map(|d| level(d, 1.0) - full);
    println!("against no swell: at rest {rest:.1?} dB, pressed {down:.1?} dB at depths 50, 80 and 100 %");
    assert!((-16.0..-6.0).contains(&rest[0]) && (-26.0..-12.0).contains(&rest[1]) && rest[2] < -30.0);
    assert!(down.iter().all(|d| d.abs() < 1.5) && level(-1.0, 0.0) - full > -1.5 && level(-1.0, 1.0) - full < -30.0);
}

/// Air goes from a clean note to more breath than note, at about the same loudness.
#[test]
fn air_is_heard() {
    for kind in 0..4 {
        let play = |air: f32| {
            let mut rig = plain(SR, kind);
            rig.set(&[("air", air)]);
            let y = rig.note(57, 0.75, 1.6, 1.6).0[24_000..].to_vec();
            let f = key_hz(57);
            let own = (1..=80).map(|k| f * k as f32).filter(|f| *f < 20_000.0).map(|f| tone(&y, f, SR).powi(2) * 0.5).sum::<f32>();
            (100.0 * (1.0 - own / rms(&y).powi(2)), db(rms(&y)))
        };
        let (none, some, full) = (play(0.0), play(0.22), play(1.0));
        println!("{}: breath is {:.1}, {:.1} and {:.0} % of the sound at Air 0, 22 and 100 %; level moves by {:+.1} dB", NAMES[kind], none.0, some.0, full.0, full.1 - none.1);
        assert!(none.0 < 1.5 && (0.3..12.0).contains(&some.0) && (50.0..80.0).contains(&full.0) && (full.1 - none.1).abs() < 2.0);
    }
}

/// A mute changes the colour of the horn and never makes it louder.
#[test]
fn a_mute_is_not_a_boost() {
    let mut worst = (0.0f32, 0.0f32);
    for kind in 0..4 {
        for key in [45, 60, 74] {
            let level = |mute: f32| {
                let mut rig = plain(SR, kind);
                rig.set(&[("mute", mute)]);
                db(rms(&rig.note(key, 0.8, 1.0, 1.0).0[24_000..]))
            };
            let open = level(0.0);
            for m in [0.3, 0.6, 1.0] {
                let d = level(m) - open;
                worst = (worst.0.min(d), worst.1.max(d));
            }
        }
    }
    println!("muting changes the level by {:+.1} to {:+.1} dB", worst.0, worst.1);
    assert!(worst.0 > -4.0 && worst.1 < 1.0);
}

/// The ceiling holds whatever the knobs say.
#[test]
fn the_ceiling_holds() {
    let mut rig = plain(SR, 1);
    rig.set(&[("level", 6.0), ("press", 1.0)]);
    let y = pressed(&mut rig, true).peak;
    println!("loudest peak at Level +6 dB: {:.2} dBFS", db(y));
    assert!(y > 0.6 && y <= 0.945);
}

/// A clarinet's tube likes the twelfth almost as well as the note. No key may slip there while it is held, and none
/// may stay silent, whatever lip and bell are set to.
#[test]
fn the_clarinet_keeps_to_its_note() {
    let (mut worst, mut softest) = (0.0f32, 0.0f32);
    for (lip, bell) in [(0.0, 0.5), (0.4, 0.5), (0.4, 0.9), (1.0, 0.0)] {
        for key in [54, 57, 58, 68, 70, 78, 84] {
            for breath in [0.05, 0.25, 0.42, 0.7, 1.0] {
                let mut rig = plain(SR, 0);
                rig.set(&[("lip", lip), ("bell", bell), ("breath", breath)]);
                let y = rig.note(key, 0.8, 0.7, 0.7).0[19_200..33_600].to_vec();
                let level = db(rms(&y));
                assert!(level > -50.0, "lip {lip} bell {bell} breath {breath} key {key}: {level:.0} dBFS");
                // Without the note itself the period would be a third as long.
                let own = db(tone(&y, key_hz(key), SR)) - level;
                assert!(own > -25.0, "lip {lip} bell {bell} breath {breath} key {key}: the note is {own:.0} dB under the sound");
                (worst, softest) = (worst.min(own), softest.min(level));
            }
        }
    }
    println!("the note itself is never more than {:.0} dB under the whole sound; softest key {softest:.0} dBFS", -worst);
}

/// The same key struck again while it sounds: the old note ends in a short fade. A cut is an edge, and the fourth
/// difference shows edges and hardly anything else.
#[test]
fn striking_a_sounding_key_does_not_click() {
    let mut worst = 0.0f32;
    for preset in ["Cup mute after midnight", "Flute by the window", "Slow clarinets"] {
        for key in [41, 53, 67] {
            for again in [0.083f32, 0.21, 0.45] {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                rig.preset(preset);
                let still = vec![0.0; (0.6 * SR) as usize];
                let at = (again * SR) as u32;
                let y = rig.run(&still, &still, None, &[on(0, key, 0.9), on(at, key, 0.9)]).0;
                let edge = y[at as usize - 4..at as usize + 480].windows(5).map(|w| (w[0] - 4.0 * w[1] + 6.0 * w[2] - 4.0 * w[3] + w[4]).abs()).fold(0.0, f32::max);
                println!("{preset}, key {key} again after {again} s: {:.1} dB", db(edge));
                worst = worst.max(edge);
            }
        }
    }
    // Without the fade: 0.5 and 0.9.
    assert!(worst < 0.04);
}
