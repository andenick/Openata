use ct_core::{Note, Timed};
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
        assert!(worst < 1.0 && levels.iter().all(|l| (-19.5..-9.0).contains(l)));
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
