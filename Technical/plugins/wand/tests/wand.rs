use ct_core::{Note, Timed};
use ct_test::*;
use ct_wand::PLUGIN;
use ct_wand::scale::{SCALES, Scale};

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
/// One bare line without human error or room.
fn plain(sr: f32) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, sr);
    rig.set(&[("looseness", 0.0), ("vibrato", 0.0), ("room", 0.0), ("double", 0.0), ("air", 0.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn bend(at: u32, key: u8, semis: f32) -> Timed {
    Timed { at, note: Note::Bend { semis, ch: 0, key: Some(key) } }
}
/// Pitch in semitones every 2 ms, as the plugin reports it.
fn track(rig: &mut Rig, secs: f32, notes: &[Timed]) -> Vec<f32> {
    let z = [0.0; 96];
    (0..(secs * 500.0) as u32)
        .map(|k| {
            let now: Vec<Timed> = notes.iter().filter(|n| n.at / 96 == k).map(|n| Timed { at: n.at % 96, note: n.note.clone() }).collect();
            rig.run(&z, &z, None, &now);
            rig.shared.viz.get(7)
        })
        .collect()
}

/// Every key plays its own note, in the scale or not, with any Snap.
#[test]
fn keys_are_in_tune() {
    let mut worst = 0.0f32;
    for (sr, key, snap) in [(44_100.0, 45, 0.0), (48_000.0, 58, 1.0), (48_000.0, 61, 0.5), (96_000.0, 72, 1.0), (192_000.0, 84, 0.7)] {
        let mut rig = plain(sr);
        rig.set(&[("snap", snap)]);
        let y = rig.note(key, 0.8, 1.0, 1.0).0;
        let c = cents(&y[(0.4 * sr) as usize..(0.7 * sr) as usize], key_hz(key), sr);
        worst = worst.max(c.abs());
    }
    println!("furthest key from its note: {worst:.1} cents");
    assert!(worst <= 0.5);
}

/// The map from hand to pitch never goes backwards, does nothing at 0 and only gives notes of the
/// scale at 100.
#[test]
fn snap_maps_well() {
    for (i, (name, _)) in SCALES.iter().enumerate() {
        let s = Scale::new(2, i);
        for snap in [0.0, 0.3, 0.7, 0.95, 1.0] {
            let mut last = f32::MIN;
            for k in 0..4800 {
                let p = 30.0 + k as f32 * 0.01;
                let q = s.snap(p, snap, None, None);
                assert!(q >= last - 1e-3, "{name} runs backwards at {p}");
                assert!(snap > 0.0 || q == p);
                let near = (s.pitch(s.below(q + 0.01)) - q).abs();
                assert!(snap < 1.0 || near < 0.01, "{name}: {q} is not in the scale");
                last = q;
            }
        }
    }
    // A hand trembling by a quarter tone around the border between two notes stays on one of them.
    let s = Scale::new(0, 1);
    let (mut now, mut flips) = (60.0f32, 0);
    for k in 0..400 {
        let next = s.snap(61.0 + 0.09 * (k as f32 * 0.7).sin(), 1.0, None, Some(now));
        flips += (next != now) as u32;
        now = next;
    }
    println!("a trembling hand changes the note {flips} times in 400 looks");
    assert!(flips <= 1);
}

/// Legato notes slide: exactly in Glide time, without a jump and without overshoot.
#[test]
fn legato_slides() {
    let mut rig = plain(SR);
    rig.set(&[("glide", 200.0)]);
    let t = track(&mut rig, 1.0, &[on(0, 57, 0.8), on(24_000, 69, 0.8)]);
    let jump = t.windows(2).skip(5).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    let start = t.iter().position(|p| *p > 57.02).unwrap();
    let end = t.iter().position(|p| *p > 68.98).unwrap();
    println!("an octave takes {} ms, at most {jump:.2} semitones in 2 ms, ends at {:.3}", (end - start) * 2, t[499]);
    assert!((150..=205).contains(&((end - start) * 2)) && jump < 0.25 && (t[499] - 69.0).abs() < 0.005);
    assert!(t.iter().all(|p| (56.99..=69.01).contains(p)));
}

/// No key at all: Hand is the pitch, Lift the volume, and it follows at once.
#[test]
fn a_hand_plays_it() {
    let mut rig = plain(SR);
    rig.set(&[("snap", 0.0), ("lowest", 48.0), ("octaves", 2.0), ("hand", 0.5)]);
    let z = vec![0.0; 24_000];
    assert!(peak(&rig.run(&z, &z, None, &[]).0) == 0.0, "sounds although nobody lifted a hand");
    rig.set(&[("lift", 0.8)]);
    let y = rig.run(&z, &z, None, &[]).0;
    let up = y.chunks(48).position(|c| peak(c) > 0.3 * peak(&y)).unwrap();
    let c = cents(&y[9_600..], key_hz(60), SR);
    rig.set(&[("hand", 0.75)]);
    let t = track(&mut rig, 0.4, &[]);
    let there = t.iter().position(|p| *p > 60.0 + 0.9 * 6.0).unwrap() * 2;
    println!("sounds after {up} ms, {c:+.1} cents off; a jump of the hand is 90 % done after {there} ms");
    assert!(up < 60 && c.abs() <= 0.5 && there <= 80 && (t[199] - 66.0).abs() < 0.01);
}

/// A finger that slides along a pad: free with Snap at 0, in the scale with Snap at 100, and quick.
#[test]
fn bends_find_the_scale() {
    let go = |snap: f32, semis: f32| {
        let mut rig = plain(SR);
        rig.set(&[("snap", snap), ("root", 9.0), ("scale", 7.0)]);
        track(&mut rig, 0.8, &[on(0, 57, 0.8), bend(24_000, 57, semis)])
    };
    let (free, stepped, small) = (go(0.0, 3.4), go(1.0, 3.4), go(1.0, 0.8));
    let quick = free[250..].iter().position(|p| *p > 57.0 + 0.9 * 3.4).unwrap() * 2;
    println!("a bend of 3.4 gives {:.3} free and {:.3} snapped; it is 90 % there after {quick} ms", free[399] - 57.0, stepped[399] - 57.0);
    assert!((free[399] - 60.4).abs() < 0.01 && (stepped[399] - 60.0).abs() < 0.01 && (small[399] - 57.0).abs() < 0.01);
    assert!(quick <= 16);
}

/// The other parts stand on notes of the scale and move in parallel with the first.
#[test]
fn harmony_stays_in_the_scale() {
    let s = Scale::new(0, 1);
    for (p, third, fifth) in [(60.0, 64.0, 67.0), (62.0, 65.0, 69.0), (71.0, 74.0, 77.0)] {
        assert_eq!((s.along(p, 2), s.along(p, 4)), (third, fifth));
    }
    let mut last = s.along(60.0, 2);
    for k in 0..1200 {
        let q = s.along(60.0 + k as f32 * 0.01, 2);
        assert!(q >= last && q - last < 0.03);
        last = q;
    }
    let mut rig = plain(SR);
    rig.set(&[("harmony", 3.0), ("scale", 1.0), ("root", 0.0)]);
    let y = rig.note(62, 0.8, 1.0, 1.0).0;
    let level = |k: u8| db(tone(&y[19_200..], key_hz(k), SR));
    println!("D with F and A: {:.0}, {:.0} and {:.0} dB; F# would be {:.0}", level(62), level(65), level(69), level(66));
    assert!(level(65) > level(66) + 30.0 && level(69) > level(68) + 30.0);
}

/// Pressure opens the tone, does it without steps, and only on the key that sounds.
#[test]
fn pressure_is_the_volume() {
    let play = |set: &[(&str, f32)], ev: &[Timed]| {
        let mut rig = plain(SR);
        rig.set(set);
        let z = vec![0.0; 72_000];
        rig.run(&z, &z, None, ev).0
    };
    let change = |a: &[f32], b: &[f32], k: u8, h: f32| db(tone(&a[40_000..], key_hz(k) * h, SR)) - db(tone(&b[40_000..], key_hz(k) * h, SR));
    let soft = play(&[], &[on(0, 57, 0.8)]);
    let hard = play(&[], &[on(0, 57, 0.8), press(24_000, 57, 1.0)]);
    let other = play(&[], &[on(0, 57, 0.8), press(24_000, 64, 1.0)]);
    let same = soft.iter().zip(&other).all(|(a, b)| a == b);
    let (own, top) = (change(&hard, &soft, 57, 1.0), change(&hard, &soft, 57, 7.0));
    println!("fundamental {own:+.1} dB, seventh harmonic {top:+.1} dB; pressing another key changes nothing: {same}");
    assert!(own > 4.0 && top > own + 6.0 && same);

    let mut ev = vec![on(0, 57, 0.8)];
    ev.extend((1..=127).map(|k| press(12_000 + k * 188, 57, k as f32 / 127.0)));
    let step = |x: &[f32]| x[12_000..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let ratio = step(&play(&[], &ev)) / step(&play(&[], &[on(0, 57, 0.8), press(100, 57, 1.0)]));
    println!("sharpest corner while pressing is {ratio:.2} times that of the note held hard");
    assert!(ratio < 1.15);

    let swell = |depth: f32| {
        let y = play(&[("press_to", 3.0), ("press", depth)], &[on(0, 57, 0.8), press(36_000, 57, 1.0)]);
        (db(rms(&y[24_000..36_000])), db(rms(&y[48_000..])))
    };
    let (part, all, plain) = (swell(0.8), swell(1.0), db(rms(&soft[24_000..36_000])));
    println!("swell grows {:.0} dB at depth 80 %, {:.0} dB at 100 %; unpressed it is {:.0} and {:.0} dB below Volume", part.1 - part.0, all.1 - all.0, plain - part.0, plain - all.0);
    assert!(all.1 - all.0 > 24.0 && part.1 - part.0 > 10.0 && plain - part.0 < 16.0 && (part.1 - all.1).abs() < 1.0);
}

/// Tune shifts what sounds, not the scale: exactly, in all parts, and in the middle of a note.
#[test]
fn tune_bends_a_held_note() {
    let mut rig = plain(SR);
    rig.set(&[("snap", 1.0), ("harmony", 1.0), ("scale", 7.0), ("root", 9.0)]);
    let z = vec![0.0; 48_000];
    rig.run(&z, &z, None, &[on(0, 57, 0.8)]);
    rig.set(&[("tune", 5.4)]);
    let y = rig.run(&z, &z, None, &[]).0;
    let want = key_hz(57) * 2f32.powf(5.4 / 12.0);
    let (own, below) = (cents(&y[12_000..], want, SR), cents(&y[12_000..], 0.5 * want, SR));
    println!("a held A3 tuned up by 5.4 semitones is {own:+.1} cents off, the octave below it {below:+.1}");
    assert!(own.abs() <= 0.5 && below.abs() <= 0.5);

    // The built-in movement reaches it while the note is held, without steps.
    let mut rig = plain(SR);
    let mut m = ct_core::Movement::default();
    (m.lfo[0].sync, m.lfo[0].hz) = (false, 1.0);
    let at = PLUGIN.def.params.iter().position(|p| p.id == "tune").unwrap();
    assert!(m.connect(ct_core::Source::Lfo(0), at, 0.25));
    rig.shared.set_movement(m);
    let t = track(&mut rig, 2.0, &[on(0, 57, 0.8)]);
    let (lo, hi) = t[250..].iter().fold((200.0f32, 0.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
    let jump = t[250..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    println!("an LFO at depth 25 % moves it from {lo:.1} to {hi:.1}, at most {jump:.2} semitones in 2 ms");
    assert!((hi - 69.0).abs() < 0.3 && (lo - 45.0).abs() < 0.3 && jump < 0.25);
}

/// A setting of a factory preset in plain units.
fn setting(p: &ct_core::Entry, id: &str) -> f32 {
    let i = PLUGIN.def.params.iter().position(|s| s.id == id).unwrap();
    PLUGIN.def.params[i].to_plain(p.sound.knobs[i])
}
/// Presets made for pads must play on a keyboard without pressure too.
#[test]
fn swell_presets_play_without_pressure() {
    for p in PLUGIN.def.library().iter().filter(|p| setting(p, "press_to") == 3.0) {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(&p.name);
        let l = db(peak(&rig.note(60, 0.8, 1.0, 1.0).0));
        println!("{} unpressed peaks at {l:.0} dBFS", p.name);
        assert!(l > -32.0, "{} is nearly silent without pressure", p.name);
    }
}
