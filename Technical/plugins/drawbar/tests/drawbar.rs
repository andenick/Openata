use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, goertzel, partial_hz};
use ct_drawbar::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
const BARS: [&str; 9] = ["bar_16", "bar_5_1_3", "bar_8", "bar_4", "bar_2_2_3", "bar_2", "bar_1_3_5", "bar_1_1_3", "bar_1"];

fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// The generator alone: no speaker, vibrato, click, percussion, leakage or drive.
fn bare(bars: [f32; 9]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("cabinet", 0.0), ("vibrato", 0.0), ("click", 0.0), ("percussion", 0.0), ("leakage", 0.0), ("velocity", 0.0), ("drive", 0.0), ("level", -20.0)]);
    for (id, v) in BARS.iter().zip(bars) {
        rig.set(&[(id, v)]);
    }
    rig
}
fn only(bar: usize, v: f32) -> [f32; 9] {
    std::array::from_fn(|i| if i == bar { v } else { 0.0 })
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}
fn level(x: &[f32], f: f32) -> f32 {
    db(goertzel(x, f, SR) as f32)
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// The gears are not equal temperament, and should not be: at most 0.7 cents away.
#[test]
fn gears_are_in_tune() {
    let mut worst = 0.0f32;
    for key in 48..60 {
        let y = bare(only(2, 8.0)).note(key, 0.8, 1.2, 1.2).0;
        worst = worst.max(cents(partial_hz(&y[9_600..42_368], hz(key), 0.5, SR), hz(key)).abs());
    }
    println!("assert worst note of the octave is {worst:.2} cents from equal temperament");
    assert!((0.3..0.8).contains(&worst));
}

#[test]
fn drawbars_step_by_three_decibels() {
    let at = |v: f32| level(&bare(only(2, v)).note(60, 0.8, 1.0, 1.0).0[12_000..], hz(60));
    let full = at(8.0);
    let steps: Vec<f32> = (1..8).rev().map(|v| at(v as f32) - full).collect();
    println!("assert steps below 8: {steps:.2?} dB");
    assert!(steps.iter().enumerate().all(|(k, s)| (s + 3.0 * (k + 1) as f32).abs() < 0.35));
    // Bars by their pitch.
    // The fifth harmonic is borrowed from an equal-tempered third.
    let ratio = [0.5, 1.5, 1.0, 2.0, 3.0, 4.0, 5.04, 6.0, 8.0];
    for (b, r) in ratio.into_iter().enumerate() {
        let y = bare(only(b, 8.0)).note(60, 0.8, 1.0, 1.0).0;
        let f = partial_hz(&y[12_000..44_768], r * hz(60), 0.6, SR);
        assert!((f / (r * hz(60)) - 1.0).abs() < 0.0012, "bar {b} at {f}");
    }
}

/// Two keys an octave apart share a wheel: they add in phase, whenever the second is struck.
#[test]
fn wheels_are_phase_locked() {
    let mut worst = 0.0f32;
    let alone = level(&bare(only(3, 6.0)).note(48, 0.8, 2.0, 2.0).0[60_000..], hz(60));
    for late in [9_601u32, 10_007, 10_391] {
        let mut rig = bare(only(3, 6.0));
        rig.set(&[("bar_8", 6.0)]);
        let z = vec![0.0; 96_000];
        let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), on(late, 60, 0.8)]).0;
        worst = worst.max((level(&y[60_000..], hz(60)) - alone - 6.02).abs());
    }
    println!("assert a shared wheel gains 6 dB less {worst:.2} dB, whatever the moment");
    assert!(worst < 1.0);
}

#[test]
fn percussion_needs_a_clear_keyboard() {
    let mut rig = bare(only(0, 3.0));
    rig.set(&[("percussion", 1.0), ("perc_decay", 200.0)]);
    let z = vec![0.0; 144_000];
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), on(48_000, 64, 0.8), off(90_000, 60), off(90_000, 64), on(96_000, 64, 0.8)]).0;
    let third = |at: usize, key: u8| level(&y[at..at + 4_800], 3.0 * hz(key));
    let (first, tied, detached) = (third(480, 60), third(48_480, 64), third(96_480, 64));
    println!("assert ping {first:.0} dB on the first note, {tied:.0} dB when tied, {detached:.0} dB when detached");
    assert!(first - tied > 40.0 && (detached - first).abs() < 2.0);
}

/// A hard touch is louder and has more click in its first milliseconds.
#[test]
fn velocity_changes_the_attack() {
    let play = |v: f32| {
        let mut rig = bare([8.0, 8.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        rig.set(&[("velocity", 0.8), ("click", 0.7), ("release", 12.0)]);
        let y = rig.note(48, v, 0.8, 0.8).0;
        // Differences of differences leave the click and little of the low wheels.
        let edge: Vec<f32> = y[..1_440].windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect();
        (db(rms(&y[14_400..])), db(peak(&edge)))
    };
    let (soft, hard) = (play(0.2), play(1.0));
    println!("assert soft to hard: held sound {:+.1} dB, click {:+.1} dB", hard.0 - soft.0, hard.1 - soft.1);
    assert!(hard.0 - soft.0 > 2.0 && hard.1 - soft.1 > hard.0 - soft.0 + 3.0);
}

/// Speed change of both rotors through the meters.
#[test]
fn rotors_have_inertia() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let z = vec![0.0; 4_800];
    rig.run(&z, &z, None, &[]);
    rig.set(&[("rotor", 2.0)]);
    let mut t = [0.0f32; 2];
    for k in 1..80 {
        rig.run(&z, &z, None, &[]);
        for (i, (from, to)) in [(48.0, 405.0), (40.0, 342.0)].into_iter().enumerate() {
            if t[i] == 0.0 && rig.shared.viz.get(i) > from + 0.95 * (to - from) {
                t[i] = k as f32 * 0.1;
            }
        }
    }
    println!("assert horn is at speed after {:.1} s, drum after {:.1} s", t[0], t[1]);
    assert!((0.8..1.3).contains(&t[0]) && (4.5..6.5).contains(&t[1]));
}

/// Pressure opens the bars of one key only.
#[test]
fn pressure_belongs_to_one_finger() {
    let play = |v: f32| {
        let mut rig = bare([4.0, 0.0, 6.0, 3.0, 2.0, 1.0, 0.0, 0.0, 0.0]);
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 48, 0.8), on(0, 54, 0.8)];
        ev.extend((0..100).map(|k| press(24_000 + 96 * k, 48, v * (k + 1) as f32 / 100.0)));
        rig.run(&z, &z, None, &ev).0
    };
    let (rest, pressed) = (play(0.0), play(1.0));
    let change = |f: f32| level(&pressed[48_000..], f) - level(&rest[48_000..], f);
    let (own, other) = (change(4.0 * hz(48)), change(4.0 * hz(54)).abs());
    let steps = step(&pressed[24_000..36_000]) / step(&pressed[60_000..]);
    println!("assert 2 foot of the pressed key {own:+.1} dB, of the other {other:.2} dB, largest step in the sweep {steps:.2} times the held sound");
    assert!(own > 5.0 && other < 0.1 && steps < 1.3);
}

/// A bent key leaves the common shaft without a jump, in tune, and leaves the others alone.
#[test]
fn bends_one_note_in_tune() {
    let mut rig = bare(only(2, 8.0));
    let z = vec![0.0; 96_000];
    let bend = |at, semis| Timed { at, note: Note::Bend { semis, ch: 0, key: Some(60) } };
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), on(0, 54, 0.8), bend(24_000, 7.0)]).0;
    let plain = bare(only(2, 8.0)).note(60, 0.8, 1.0, 1.0).0;
    let from = partial_hz(&plain[12_000..44_768], hz(60), 0.5, SR);
    let c = cents(partial_hz(&y[36_000..68_768], hz(67), 0.5, SR), from * 2f32.powf(7.0 / 12.0));
    let jump = step(&y[23_900..26_000]) / step(&y[40_000..]);
    println!("assert bend off by {c:+.3} cents, largest step {jump:.2} times the held sound");
    assert!(c.abs() < 1.0 && jump < 1.2);
}

#[test]
fn drive_growls_without_getting_louder() {
    let play = |d: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("drive", d), ("rotor", 0.0)]);
        let z = vec![0.0; 48_000];
        let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), on(0, 55, 0.8), on(0, 64, 0.8)]).0;
        db(rms(&y[12_000..]))
    };
    let l: Vec<f32> = [0.0, 12.0, 24.0, 36.0].into_iter().map(play).collect();
    println!("assert level at 0, 12, 24, 36 dB of drive: {l:.1?} dB");
    assert!(l.iter().all(|v| (v - l[0]).abs() < 3.0));
}

#[test]
fn plays_at_a_sensible_level() {
    for key in [36, 48, 60, 72, 84] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let (l, r) = rig.note(key, 0.8, 1.0, 1.0);
        let p = db(peak(&l).max(peak(&r)));
        println!("assert key {key}: peak {p:.1} dBFS");
        assert!((-19.0..-9.0).contains(&p));
    }
}

/// One high wheel through the overdriven amp: what is not a harmonic is aliasing.
#[test]
fn the_amp_does_not_alias() {
    let mut worst = -200.0f32;
    for key in [85, 90, 95] {
        let mut rig = bare(only(2, 8.0));
        rig.set(&[("drive", 30.0), ("level", 0.0)]);
        let y = rig.note(key, 0.8, 1.8, 1.8).0;
        let f = partial_hz(&y[12_000..77_536], hz(key), 0.3, SR);
        worst = worst.max(ct_dsp::measure::alias_floor_db(&y[12_000..77_536], f, SR, 16_000.0));
    }
    println!("assert loudest alias at 30 dB of drive: {worst:.0} dB");
    assert!(worst < -70.0);
}

/// A setting of a factory preset in plain units.
fn setting(p: &ct_core::Entry, id: &str) -> f32 {
    let i = PLUGIN.def.params.iter().position(|s| s.id == id).unwrap();
    PLUGIN.def.params[i].to_plain(p.sound.knobs[i])
}
/// The organs made for pads must play on a keyboard without pressure too.
#[test]
fn swell_presets_play_without_pressure() {
    for p in PLUGIN.def.library().iter().filter(|p| setting(p, "press_to") == 2.0 && setting(p, "press") > 0.0) {
        let play = |v: f32| {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.preset(&p.name);
            let z = vec![0.0; 72_000];
            let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), on(0, 55, 0.8), press(100, 48, v), press(100, 55, v)]).0;
            db(rms(&y[24_000..]))
        };
        let (rest, full) = (play(0.0), play(1.0));
        println!("assert {}: {rest:.1} dB at rest, {full:.1} dB under full pressure", p.name);
        assert!(rest > -36.0 && full - rest > 8.0 && full - rest < 18.0);
    }
}

/// The scanner's line of coils darkens along its way, so vibrato is also a tremolo of the top.
#[test]
fn vibrato_pulses_in_the_top() {
    let swing = |key: u8, bar: usize, mode: f32| {
        let mut rig = bare(only(bar, 8.0));
        rig.set(&[("vibrato", mode)]);
        let y = rig.note(key, 0.8, 1.5, 1.5).0;
        let l: Vec<f32> = y[24_000..67_200].chunks(1_200).map(|c| db(rms(c))).collect();
        l.iter().fold(-200.0f32, |a, v| a.max(*v)) - l.iter().fold(200.0f32, |a, v| a.min(*v))
    };
    let (top, low, off) = (swing(90, 5, 3.0), swing(60, 2, 3.0), swing(90, 5, 0.0));
    println!("assert Vibrato 3 swings 5.9 kHz by {top:.1} dB and 262 Hz by {low:.1} dB; off {off:.2} dB");
    assert!((1.5..5.0).contains(&top) && low < 0.8 && off < 0.1);
}

/// With nothing to play the amp and the speaker rest. Neither falling asleep nor waking clicks.
#[test]
fn rests_and_wakes_without_a_click() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("click", 0.0), ("percussion", 0.0), ("bar_1", 0.0)]);
    let z = vec![0.0; 192_000];
    let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), off(48_000, 48), on(144_000, 48, 0.8)]).0;
    let (first, gap, again) = (step(&y[..48_000]), peak(&y[96_000..144_000]), step(&y[144_000..]));
    println!("assert silence at {:.0} dBFS, second start steps {:.2} times the first", db(gap), again / first);
    assert!(gap < 1e-6 && again < 1.3 * first);
}

/// Not a test: pictures with keys held.
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (k, name) in ["Smoky club", "Sunday shout", "Slow whistle", "House stab"].into_iter().enumerate() {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(name);
        let z = vec![0.0; 9_600];
        rig.run(&z, &z, None, &[on(0, 48, 0.9), on(0, 60, 0.9), press(4_000, 60, 0.6)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), k % 2 == 0, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("drawbar_{k}.png"))).unwrap();
    }
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
#[test]
fn a_taken_voice_keeps_its_new_note() {
    const VOICES: u8 = 24;
    let at = |t: f32| (t * SR) as u32;
    let mut worst = (f32::MAX, 0.0f32);
    for step in 0..72 {
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let t = 0.06 + step as f32 * 32.0 / SR;
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("release", 3.0), ("vibrato", 0.0)]);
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
