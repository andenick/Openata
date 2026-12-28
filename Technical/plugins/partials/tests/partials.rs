use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_partials::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// Still and centred: no blur, drift, formant or velocity.
fn plain() -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("width", 0.0), ("velocity", 0.0), ("blur", 0.0), ("drift", 0.0), ("formant_depth", 0.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn plays_in_tune_and_at_level() {
    let mut worst = 0.0f32;
    for key in [36, 48, 60, 72, 84, 96] {
        let mut rig = plain();
        rig.set(&[("sustain", 1.0)]);
        let y = rig.note(key, 0.8, 1.2, 1.2).0;
        worst = worst.max(cents(partial_hz(&y[14_400..47_168], hz(key), 0.5, SR), hz(key)).abs());
        let (l, r) = Rig::new(&PLUGIN.def, SR).note(key, 0.8, 1.0, 1.0);
        let p = db(peak(&l).max(peak(&r)));
        println!("assert key {key}: peak {p:.1} dBFS");
        assert!((-19.0..-9.0).contains(&p));
    }
    println!("assert tuning within {worst:.3} cents");
    assert!(worst < 0.5);
}

/// Tilt, odd and even, stretch and the drawn bars, partial by partial.
#[test]
fn spectrum_is_what_the_knobs_say() {
    let held = [("sustain", 1.0), ("fade", 0.0)];
    let play = |set: &[(&str, f32)]| {
        let mut rig = plain();
        rig.set(&held).set(set);
        rig.note(48, 0.8, 1.5, 1.5).0[24_000..].to_vec()
    };
    let f = hz(48);
    let at = |y: &[f32], hz: f32| db(goertzel(y, hz, SR) as f32);
    let y = play(&[("tilt", -9.0)]);
    let tilt = (2..=32).map(|k| (at(&y, k as f32 * f) - at(&y, f) + 9.0 * (k as f32).log2()).abs()).fold(0.0, f32::max);
    let y = play(&[("odd_even", -1.0)]);
    let even = (1..=8).map(|k| at(&y, 2.0 * k as f32 * f) - at(&y, f)).fold(-200.0, f32::max);
    let y = play(&[("morph", 1.0)]);
    let bars = [(3, 0.8f32), (5, 0.65), (8, 0.75), (10, 0.55), (16, 0.45)];
    let drawn = bars.iter().map(|(k, v)| (at(&y, *k as f32 * f) - at(&y, f) - 36.0 * (v - 1.0)).abs()).fold(0.0, f32::max);
    let y = play(&[("stretch", 0.5)]);
    let want = f * 8f32.powf(1.0 + 0.3 * 0.25);
    let stretch = cents(partial_hz(&y, want, 0.5, SR), want).abs();
    println!("assert tilt within {tilt:.2} dB up to partial 32, even partials at {even:.0} dB, drawn bars within {drawn:.2} dB, stretched eighth partial within {stretch:.2} cents");
    assert!(tilt < 0.1 && even < -90.0 && drawn < 0.1 && stretch < 1.0);
}

/// Nothing above hearing is computed, so nothing folds back.
#[test]
fn there_is_no_aliasing() {
    let mut worst = -200.0f32;
    for key in [73, 87, 99, 111] {
        let mut rig = plain();
        // Low enough for the ceiling to do nothing: this is about the oscillators.
        rig.set(&[("tilt", 0.0), ("count", 96.0), ("sustain", 1.0), ("fade", 0.0), ("level", -24.0)]);
        let y = rig.note(key, 1.0, 1.7, 1.7).0;
        worst = worst.max(alias_floor_db(&y[12_000..77_536], hz(key), SR, 20_000.0));
    }
    println!("assert loudest sound between the partials: {worst:.0} dB");
    assert!(worst < -90.0);
}

/// Fade: the eighth partial dies sooner than the first by the promised factor.
#[test]
fn high_partials_fade_first() {
    let mut rig = plain();
    rig.set(&[("fade", 0.5), ("decay", 4000.0), ("sustain", 0.0), ("attack", 0.0)]);
    let y = rig.note(48, 0.8, 1.5, 1.5).0;
    let fall = |k: f32| {
        let l = |a: usize| db(goertzel(&y[a..a + 9_600], k * hz(48), SR) as f32);
        (l(9_600) - l(48_000)) / 0.8
    };
    let (one, eight) = (fall(1.0), fall(8.0));
    // 60 dB in 4 s, and 2^(1.1 x 0.5 x 3) times faster.
    println!("assert first partial falls {one:.1} dB/s, eighth {eight:.1} dB/s");
    assert!((one - 15.0).abs() < 0.5 && (eight / one - 3.14).abs() < 0.15);
}

fn brightness(y: &[f32], f: f32) -> f32 {
    let (mut a, mut b) = (0.0, 0.0);
    for k in 1..40 {
        let p = goertzel(y, k as f32 * f, SR) as f32;
        a += p * k as f32;
        b += p;
    }
    a / b
}

#[test]
fn velocity_changes_timbre() {
    let play = |v: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let y = rig.note(48, v, 1.0, 1.0).0;
        (db(rms(&y[..24_000])), brightness(&y[2_400..12_000], hz(48)))
    };
    let (soft, hard) = (play(0.2), play(1.0));
    println!("assert soft to hard: {:+.1} dB, spectral centre from harmonic {:.2} to {:.2}", hard.0 - soft.0, soft.1, hard.1);
    assert!(hard.1 > 1.5 * soft.1 && hard.0 - soft.0 > 6.0);
}

/// Two held notes, pressure on the lower one only.
#[test]
fn pressure_belongs_to_one_finger() {
    let play = |v: f32| {
        let mut rig = plain();
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 48, 0.8), on(0, 54, 0.8)];
        ev.extend((0..100).map(|k| press(24_000 + 96 * k, 48, v * (k + 1) as f32 / 100.0)));
        rig.run(&z, &z, None, &ev).0
    };
    let (rest, pressed) = (play(0.0), play(1.0));
    let change = |f: f32| db(goertzel(&pressed[48_000..], f, SR) as f32) - db(goertzel(&rest[48_000..], f, SR) as f32);
    let (own, other) = (change(12.0 * hz(48)), change(hz(54)).abs().max(change(2.0 * hz(54)).abs()));
    let steps = step(&pressed[24_000..36_000]) / step(&pressed[60_000..]);
    println!("assert twelfth partial of the pressed note {own:+.1} dB, the other note {other:.2} dB, largest step in the sweep {steps:.2} times the held sound");
    assert!(own > 9.0 && other < 0.1 && steps < 1.5);
}

#[test]
fn bends_one_note_in_tune() {
    let mut rig = plain();
    rig.set(&[("sustain", 1.0)]);
    let z = vec![0.0; 72_000];
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), Timed { at: 9_600, note: Note::Bend { semis: 7.0, ch: 0, key: Some(60) } }]).0;
    let c = cents(partial_hz(&y[24_000..], hz(67), 0.5, SR), hz(67));
    println!("assert bend off by {c:+.3} cents");
    assert!(c.abs() < 1.0);
}

/// More notes than voices, and another spectrum chosen under held notes: no jumps.
#[test]
fn stealing_and_switching_do_not_click() {
    let set = [("sustain", 1.0), ("release", 100.0), ("fade", 0.0)];
    let mut rig = plain();
    rig.set(&set);
    let z = vec![0.0; 72_000];
    let chord: Vec<Timed> = (0..10).map(|k| on(0, 48 + k, 0.8)).collect();
    // Chords held still set the scale.
    let mut still = step(&rig.run(&z, &z, None, &chord).0[24_000..]);
    let mut rig = plain();
    rig.set(&set).set(&[("morph", 1.0)]);
    still = still.max(step(&rig.run(&z, &z, None, &chord).0[24_000..]));
    let mut rig = plain();
    rig.set(&set);
    let mut more = chord.clone();
    more.extend((0..10).map(|k| on(30_000 + 700 * k, 36 + k as u8, 0.8)));
    let steal = step(&rig.run(&z, &z, None, &more).0[24_000..]);
    let mut rig = plain();
    rig.set(&set);
    let a = rig.run(&z[..30_000], &z[..30_000], None, &chord).0;
    rig.set(&[("morph", 1.0)]);
    let b = rig.run(&z[..30_000], &z[..30_000], None, &[]).0;
    let switch = step(&[&a[29_000..], &b[..]].concat());
    println!("assert largest step against a held chord: stealing {:.2}, jumping from shaped to drawn {:.2}", steal / still, switch / still);
    assert!(steal < 1.8 * still && switch < 1.8 * still);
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

/// What the finger brightens is taken back in level, so the hardest chord stays a chord and not a burst.
#[test]
fn a_dug_in_chord_is_stronger_but_not_a_burst() {
    // A formant of 30 dB on level partials is a peak of its own before anything is pressed.
    for (name, most, set) in [
        ("default", 6.0, vec![]),
        ("Brightness 100 %", 6.0, vec![("press", 1.0)]),
        ("Brightness 100 %, Formant depth 30 dB", 12.0, vec![("press", 1.0), ("formant_depth", 30.0), ("tilt", 0.0)]),
        ("Formant 100 %, depth 30 dB", 12.0, vec![("press_to", 1.0), ("press", 1.0), ("formant_depth", 30.0)]),
    ] {
        let (rest, hard) = (dug_in(&set, -11.0, 0.0), dug_in(&set, -11.0, 1.0));
        println!("assert {name}: four hard keys peak at {rest:+.1} dBFS, pressed at {hard:+.1}");
        assert!(hard < most && hard - rest < 8.0, "{name}: {rest:+.1} to {hard:+.1} dBFS");
    }
}

/// The ceiling holds whatever the knobs say, and does nothing to a chord below it.
#[test]
fn the_ceiling_holds() {
    let play = |level: f32| {
        let mut rig = plain();
        rig.set(&[("sustain", 1.0), ("level", level)]);
        let z = vec![0.0; 48_000];
        rig.run(&z, &z, None, &[on(0, 48, 1.0), on(0, 55, 1.0), on(0, 60, 1.0), on(0, 64, 1.0)]).0
    };
    let (low, high) = (play(-20.0), play(6.0));
    let same = play(-26.0).iter().zip(&low).map(|(a, b)| (a * 10f32.powf(0.3) - b).abs()).fold(0.0, f32::max);
    println!("assert peak at Level +6 dB {:.2} dBFS, change below the knee {:.0} dB", db(peak(&high)), db(same));
    assert!(peak(&high) <= 0.945 && peak(&low) < 0.6 && same < 1e-4);
}

/// Not a test: pictures with notes held. `CT_SCREENSHOTS=/tmp/x cargo test -p ct-sextet -- --ignored look`
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (k, name) in ["Morning glass", "Many voices", "Drawn organ", "Bent bells"].into_iter().enumerate() {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(name);
        let z = vec![0.0; 9_600];
        rig.run(&z, &z, None, &[on(0, 48, 0.9), on(0, 60, 0.9)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), k % 2 == 0, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("partials_{k}.png"))).unwrap();
    }
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
#[test]
fn a_taken_voice_keeps_its_new_note() {
    const VOICES: u8 = 10;
    let at = |t: f32| (t * SR) as u32;
    let mut worst = (f32::MAX, 0.0f32);
    for step in 0..72 {
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let t = 0.06 + step as f32 * 32.0 / SR;
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("attack", 0.0), ("release", 5.0)]);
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
