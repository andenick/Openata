use ct_core::{Movement, Note, Source, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz, thd};
use ct_bend::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// No chorus, no detuning, no velocity.
fn plain() -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("chorus", 0.0), ("width", 0.0), ("velocity", 0.0), ("detune", 0.0)]);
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
fn every_shape_is_in_tune_and_at_level() {
    for v in 0..8 {
        let (mut worst, mut levels) = (0.0f32, vec![]);
        for key in [36, 60, 84] {
            let mut rig = plain();
            rig.set(&[("shape_a", v as f32), ("blend", 0.0), ("sustain", 1.0), ("sweep", 0.0)]);
            let y = rig.note(key, 0.8, 1.4, 1.4).0;
            worst = worst.max(cents(partial_hz(&y[14_400..47_168], hz(key), 0.5, SR), hz(key)).abs());
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.set(&[("shape_a", v as f32), ("blend", 0.3)]);
            let (l, r) = rig.note(key, 0.8, 1.0, 1.0);
            levels.push(db(peak(&l).max(peak(&r))));
        }
        println!("assert shape {v}: {worst:.2} cents, peaks {levels:.1?} dBFS");
        assert!(worst < 1.0 && levels.iter().all(|l| (-19.5..-8.0).contains(l)));
    }
}

/// At Distortion 0 a line is a sine; opening it fills in the harmonics.
#[test]
fn bends_from_sine_to_bright() {
    for v in 0..5 {
        let play = |d: f32| {
            let mut rig = plain();
            rig.set(&[("shape_a", v as f32), ("blend", 0.0), ("sweep", 0.0), ("resonance", 0.0), ("sustain", 1.0), ("distortion", d)]);
            rig.note(48, 0.8, 1.5, 1.5).0
        };
        let (pure, open) = (play(0.0), play(1.0));
        let rest = db(thd(&pure[24_000..], hz(48), SR, 20) as f32);
        let high = db((8..24).map(|k| goertzel(&open[24_000..], k as f32 * hz(48), SR) as f32).fold(0.0, f32::max) / (goertzel(&open[24_000..], hz(48), SR) as f32));
        println!("assert shape {v}: harmonics {rest:.0} dB when closed, {high:.0} dB above the eighth when open");
        assert!(rest < -90.0 && high > -40.0);
    }
}

#[test]
fn aliasing_is_kept_down() {
    let mut floors = vec![];
    for (name, set) in [("default", vec![]), ("wide open", vec![("distortion", 1.0), ("resonance", 1.0)])] {
        let mut worst = (-200.0f32, 0, 0);
        for v in 0..8 {
            for key in [73, 87, 99] {
                let mut rig = plain();
                rig.set(&[("shape_a", v as f32), ("blend", 0.0), ("sustain", 1.0), ("sweep", 0.0)]).set(&set);
                let f = hz(key);
                let y = rig.note(key, 1.0, 1.7, 1.7).0;
                let a = alias_floor_db(&y[12_000..77_536], f, SR, 16_000.0);
                if a > worst.0 {
                    worst = (a, v, key);
                }
            }
        }
        println!("assert alias floor {name}: {:.0} dB (shape {}, key {})", worst.0, worst.1, worst.2);
        floors.push(worst.0);
    }
    assert!(floors[0] < -80.0 && floors[1] < -60.0);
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

/// Opening Ring changes the sound, not its level.
#[test]
fn ring_keeps_the_level() {
    let mut worst = 0.0f32;
    for (a, b, interval) in [(0, 5, 0.0), (0, 0, 7.0), (1, 2, 14.0), (3, 4, -12.0), (6, 7, 5.0), (0, 2, 14.0)] {
        let levels = [0.0, 0.25, 0.5, 0.75, 1.0].map(|ring| {
            let mut rig = plain();
            rig.set(&[("shape_a", a as f32), ("shape_b", b as f32), ("interval", interval), ("detune", 9.0), ("ring", ring), ("sweep", 0.0), ("sustain", 1.0)]);
            db(rms(&rig.note(48, 0.8, 2.0, 2.0).0[14_400..]))
        });
        let far = levels.iter().map(|l| (l - levels[0]).abs()).fold(0.0, f32::max);
        println!("assert shapes {a} and {b}, {interval:+} semitones: {levels:.1?} dB from Ring 0 to 100 %");
        worst = worst.max(far);
    }
    assert!(worst < 2.5);
}

/// Neither the shapes nor their product leave a constant offset, also while the bend moves.
#[test]
fn no_constant_offset() {
    let mut worst = 0.0f32;
    for a in 0..8 {
        for (ring, interval) in [(0.0, 0.0), (1.0, 0.0), (0.6, 12.0)] {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.set(&[("shape_a", a as f32), ("shape_b", 2.0), ("ring", ring), ("interval", interval), ("sweep", 0.6), ("sweep_time", 2000.0)]);
            let o = pressed(&mut rig, true).offset;
            println!("assert shape {a}, ring {ring}, interval {interval}: offset {:.0} dB under the sound", -db(o));
            worst = worst.max(o);
        }
    }
    assert!(worst < 0.07);
}

/// Digging in brightens every shape; what the thinner wave loses in level stays small.
#[test]
fn pressing_does_not_lose_the_note() {
    for a in 0..8 {
        let play = |v: f32| {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.set(&[("shape_a", a as f32), ("blend", 0.0), ("sweep", 0.0), ("sustain", 1.0), ("width", 0.0)]);
            let z = vec![0.0; 72_000];
            db(rms(&rig.run(&z, &z, None, &[on(0, 48, 0.8), press(9_600, 48, v)]).0[33_600..]))
        };
        let gain = play(1.0) - play(0.0);
        println!("assert shape {a}: full pressure {gain:+.1} dB");
        assert!((-4.5..6.0).contains(&gain));
    }
}

/// A movement turns Tune while a note is held: the pitch goes there, without a click.
#[test]
fn tune_reaches_a_held_note() {
    let mut rig = plain();
    rig.set(&[("sweep", 0.0), ("sustain", 1.0), ("press", 0.0)]);
    let mut m = Movement::default();
    m.connect(Source::Pressure, rig.shared.index_of("tune").unwrap(), 0.25);
    rig.shared.set_movement(m);
    let z = vec![0.0; 120_000];
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(48_000, 57, 1.0)]).0;
    let (before, after) = (cents(partial_hz(&y[9_600..45_000], 220.0, 0.5, SR), 220.0), cents(partial_hz(&y[72_000..], 440.0, 0.5, SR), 440.0));
    let step = step(&y[47_000..60_000]) / step(&y[72_000..]);
    println!("assert A3 {before:+.2} ct; an octave up {after:+.2} ct; largest step on the way {step:.2} times the held sound's");
    assert!(before.abs() < 0.5 && after.abs() < 0.5 && step < 1.2);
}

/// Played without pressure, the swell preset is quiet but there.
#[test]
fn the_swell_is_heard_without_pressure() {
    let play = |p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Breath and bow");
        let z = vec![0.0; 96_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 48, 0.8), press(9_600, 48, p)]).0[48_000..]))
    };
    let (rest, full) = (play(0.0), play(1.0));
    println!("assert Breath and bow: {rest:.1} dB untouched, {full:.1} dB pressed");
    assert!(rest > -42.0 && (10.0..20.0).contains(&(full - rest)));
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
    let own = brightness(&pressed[48_000..], hz(48)) / brightness(&rest[48_000..], hz(48));
    let (own, other) = (own, change(hz(54)).abs().max(change(2.0 * hz(54)).abs()));
    let steps = step(&pressed[24_000..36_000]) / step(&pressed[60_000..]);
    println!("assert spectral centre of the pressed note {own:.2} times higher, the other note {other:.2} dB, largest step in the sweep {steps:.2} times the held sound");
    assert!(own > 1.3 && other < 0.1 && steps < 1.5);
}

#[test]
fn bends_one_note_in_tune() {
    let mut rig = plain();
    rig.set(&[("sweep", 0.0)]);
    let z = vec![0.0; 72_000];
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), Timed { at: 9_600, note: Note::Bend { semis: 7.0, ch: 0, key: Some(60) } }]).0;
    let c = cents(partial_hz(&y[24_000..], hz(67), 0.5, SR), hz(67));
    println!("assert bend off by {c:+.3} cents");
    assert!(c.abs() < 1.0);
}

/// More notes than voices, and a new voice chosen under held notes: no jumps.
#[test]
fn stealing_and_switching_do_not_click() {
    let set = [("sustain", 1.0), ("sweep", 0.0), ("release", 100.0)];
    let mut rig = plain();
    rig.set(&set);
    let z = vec![0.0; 72_000];
    let chord: Vec<Timed> = (0..10).map(|k| on(0, 48 + k, 0.8)).collect();
    // Chords held still set the scale.
    let mut still = step(&rig.run(&z, &z, None, &chord).0[24_000..]);
    let mut rig = plain();
    rig.set(&set).set(&[("shape_a", 1.0)]);
    still = still.max(step(&rig.run(&z, &z, None, &chord).0[24_000..]));
    let mut rig = plain();
    rig.set(&set);
    let mut more = chord.clone();
    more.extend((0..10).map(|k| on(30_000 + 700 * k, 36 + k as u8, 0.8)));
    let steal = step(&rig.run(&z, &z, None, &more).0[24_000..]);
    let mut rig = plain();
    rig.set(&set);
    let a = rig.run(&z[..30_000], &z[..30_000], None, &chord).0;
    rig.set(&[("shape_a", 1.0)]);
    let b = rig.run(&z[..30_000], &z[..30_000], None, &[]).0;
    let switch = step(&[&a[29_000..], &b[..]].concat());
    println!("assert largest step against a held chord: stealing {:.2}, switching voice {:.2}", steal / still, switch / still);
    assert!(steal < 1.8 * still && switch < 1.8 * still);
}

/// Not a test: pictures with notes held. `CT_SCREENSHOTS=/tmp/x cargo test -p ct-sextet -- --ignored look`
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (k, name) in ["Plastic sunset", "Rubber band", "Whistling comb", "Glass organ"].into_iter().enumerate() {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(name);
        let z = vec![0.0; 9_600];
        rig.run(&z, &z, None, &[on(0, 48, 0.9), on(0, 60, 0.9)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), k % 2 == 0, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("bend_{k}.png"))).unwrap();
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
        rig.set(&[("attack", 0.5), ("release", 5.0)]);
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
