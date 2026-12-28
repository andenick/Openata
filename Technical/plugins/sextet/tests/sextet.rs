use ct_core::{Movement, Note, Source, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_sextet::PLUGIN;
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
    rig.set(&[("chorus", 0.0), ("width", 0.0), ("dynamics", 0.0)]);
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
fn every_voice_is_in_tune_and_at_level() {
    for v in 0..12 {
        let mut worst = 0.0f32;
        let mut levels = vec![];
        for key in [36, 60, 84] {
            let mut rig = plain();
            // Carriers alone: changing side bands shift the phase, and so the pitch, by a cent or two.
            rig.set(&[("voice", v as f32), ("brightness", 0.0)]);
            let y = rig.note(key, 0.8, 1.4, 1.4).0;
            worst = worst.max(cents(partial_hz(&y[14_400..47_168], hz(key), 0.5, SR), hz(key)).abs());
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.set(&[("voice", v as f32)]);
            let (l, r) = rig.note(key, 0.8, 1.0, 1.0);
            levels.push(db(peak(&l).max(peak(&r))));
        }
        println!("assert voice {v}: {worst:.2} cents, peaks {levels:.1?} dBFS");
        assert!(worst < 1.0 && levels.iter().all(|l| (-19.5..-9.0).contains(l)));
    }
}

/// Side bands of one modulated pair against Bessel functions.
#[test]
fn side_bands_follow_bessel() {
    let mut rig = plain();
    // Choir: carrier 1 under modulator 2, index 0.75 with a sustain of 0.8. Everything else off.
    rig.set(&[("voice", 10.0), ("ratio_2", 12.0), ("op_3", 0.0), ("op_4", 0.0), ("op_5", 0.0), ("op_6", 0.0), ("press", 0.0)]);
    let y = rig.note(60, 0.8, 5.0, 5.0).0;
    let (x, f) = (&y[192_000..], hz(60));
    let at = |k: f32| goertzel(x, k * f, SR) as f32;
    // Ratio 7: side bands at 1 + 7n and 7n - 1.
    let (c, s1, s2) = (at(1.0), at(8.0), at(15.0));
    let j = |n: i32, z: f32| (0..12).fold((0.0f32, (z / 2.0).powi(n) / (1..=n).product::<i32>().max(1) as f32), |(s, t), k| (s + t, -t * z * z / 4.0 / ((k + 1) * (k + 1 + n)) as f32)).0;
    let z = 0.6;
    let (e1, e2) = (db(s1 / c) - db(j(1, z) / j(0, z)), db(s2 / c) - db(j(2, z) / j(0, z)));
    println!("assert first side band off by {e1:+.3} dB, second by {e2:+.3} dB");
    assert!(e1.abs() < 0.05 && e2.abs() < 0.1);
}

/// Loudest line below 16 kHz that is more than 20 Hz away from every harmonic of `f`, in dB under the
/// loudest of all. Closer lines are the skirts of a harmonic whose level moves during the window.
fn stray(x: &[f32], f: f32) -> f32 {
    let s = ct_dsp::measure::spectrum(x);
    let (mut top, mut other) = (1e-30f64, 1e-30f64);
    for (i, m) in s.iter().enumerate() {
        let hz = i as f64 * SR as f64 / x.len() as f64;
        let k = hz / f as f64;
        top = top.max(*m);
        if hz > 30.0 && hz < 16_000.0 && (k - k.round()).abs() * f as f64 > 20.0 {
            other = other.max(*m);
        }
    }
    (20.0 * (other / top).log10()) as f32
}

/// Early, while modulators are strongest and levels still move, and again when the sound has settled,
/// which only voices from the growl bass on do: the others die away.
#[test]
fn aliasing_is_kept_down() {
    for (name, limits, set) in [("default", [-90.0, -120.0], vec![]), ("wide open", [-65.0, -100.0], vec![("brightness", 1.0), ("feedback", 1.0), ("harmonics", 0.5)])] {
        let mut worst = [(-200.0f32, 0, 0); 2];
        for v in [0, 3, 5, 6, 7, 8, 9, 10] {
            for key in [73, 87, 99] {
                let mut rig = plain();
                rig.set(&[("voice", v as f32), ("press", 0.0)]).set(&set);
                // Half ratios are harmonics of the octave below.
                let f = hz(key) * 0.5;
                let y = rig.note(key, 1.0, 3.5, 3.5).0;
                let settled = if v < 6 { -200.0 } else { alias_floor_db(&y[96_000..161_536], f, SR, 16_000.0) };
                for (w, a) in worst.iter_mut().zip([stray(&y[12_000..77_536], f), settled]) {
                    if a > w.0 {
                        *w = (a, v, key);
                    }
                }
            }
        }
        for ((what, w), limit) in ["early", "settled"].iter().zip(worst).zip(limits) {
            println!("assert alias floor {name}, {what}: {:.0} dB (voice {}, key {})", w.0, w.1, w.2);
            assert!(w.0 < limit);
        }
    }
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

/// Centre of the spectrum in Hz.
fn centre(x: &[f32]) -> f32 {
    let s = ct_dsp::measure::spectrum(x);
    // By amplitude rather than power, or the fundamental decides alone; the floor is left out.
    let top = s.iter().fold(0.0f64, |a, m| a.max(*m));
    let (a, b) = s.iter().enumerate().filter(|(_, m)| **m > 1e-3 * top).fold((0.0, 1e-20), |(a, b), (i, m)| (a + i as f64 * m, b + m));
    (a / b * SR as f64 / x.len() as f64) as f32
}

/// Harmonics to the right is glassier and to the left warmer, whichever voice is chosen.
#[test]
fn harmonics_leans_every_voice() {
    let (mut worst, mut bad) = (0.0f32, false);
    for v in 0..12 {
        let [low, mid, high] = [-1.0, 0.0, 1.0].map(|h| {
            let mut rig = plain();
            rig.set(&[("voice", v as f32), ("harmonics", h)]);
            let y = rig.note(48, 0.8, 1.2, 1.2).0;
            (centre(&y[480..8_672]), db(rms(&y[2_400..42_368])))
        });
        println!("assert voice {v:>2}: centre {:.0}, {:.0}, {:.0} Hz; level {:+.1}, {:+.1} dB against the middle", low.0, mid.0, high.0, low.1 - mid.1, high.1 - mid.1);
        bad |= !(mid.0 > 1.05 * low.0 && high.0 > 1.08 * mid.0);
        worst = worst.max((low.1 - mid.1).abs()).max((high.1 - mid.1).abs());
    }
    assert!(worst < 3.0 && !bad);
}

/// Whole-number ratios make a constant offset inside the voice; none of it may leave the plugin.
#[test]
fn no_constant_offset() {
    let mut worst = 0.0f32;
    for v in 0..12 {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("voice", v as f32)]);
        worst = worst.max(pressed(&mut rig, true).offset);
    }
    println!("assert largest constant offset of twelve pressed voices: {:.0} dB under the sound", -db(worst));
    assert!(worst < 0.06);
}

/// A movement turns Tune while a note is held: the pitch goes there, without a click.
#[test]
fn tune_reaches_a_held_note() {
    let mut rig = plain();
    rig.set(&[("voice", 9.0), ("brightness", 0.0), ("press", 0.0)]);
    let mut m = Movement::default();
    m.connect(Source::Pressure, rig.shared.index_of("tune").unwrap(), 0.25);
    rig.shared.set_movement(m);
    let z = vec![0.0; 144_000];
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(72_000, 57, 1.0)]).0;
    let (before, after) = (cents(partial_hz(&y[38_000..70_000], 220.0, 0.5, SR), 220.0), cents(partial_hz(&y[96_000..], 440.0, 0.5, SR), 440.0));
    let step = step(&y[71_000..84_000]) / step(&y[96_000..]);
    println!("assert A3 {before:+.2} ct; an octave up {after:+.2} ct; largest step on the way {step:.2} times the held sound's");
    assert!(before.abs() < 0.5 && after.abs() < 0.5 && step < 1.2);
}

/// Played without pressure, the swell preset is quiet but there.
#[test]
fn the_swell_is_heard_without_pressure() {
    let play = |p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Brass from nothing");
        let z = vec![0.0; 96_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 48, 0.8), press(9_600, 48, p)]).0[48_000..]))
    };
    let (rest, full) = (play(0.0), play(1.0));
    println!("assert Brass from nothing: {rest:.1} dB untouched, {full:.1} dB pressed");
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
    let (own, other) = (change(3.0 * hz(48)), change(hz(54)).abs().max(change(2.0 * hz(54)).abs()));
    let steps = step(&pressed[24_000..36_000]) / step(&pressed[60_000..]);
    println!("assert third harmonic of the pressed note {own:+.1} dB, the other note {other:.2} dB, largest step in the sweep {steps:.2} times the held sound");
    assert!(own > 12.0 && other < 0.1 && steps < 1.5);
}

#[test]
fn bends_one_note_in_tune() {
    let mut rig = plain();
    rig.set(&[("voice", 10.0)]);
    let z = vec![0.0; 72_000];
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), Timed { at: 9_600, note: Note::Bend { semis: 7.0, ch: 0, key: Some(60) } }]).0;
    let c = cents(partial_hz(&y[24_000..], hz(67), 0.5, SR), hz(67));
    println!("assert bend off by {c:+.3} cents");
    assert!(c.abs() < 1.0);
}

/// More notes than voices, and a new voice chosen under held notes: no jumps.
#[test]
fn stealing_and_switching_do_not_click() {
    let set = [("voice", 7.0), ("brightness", 0.2)];
    let mut rig = plain();
    rig.set(&set);
    let z = vec![0.0; 72_000];
    let chord: Vec<Timed> = (0..12).map(|k| on(0, 48 + k, 0.8)).collect();
    // Chords held still set the scale.
    let mut still = step(&rig.run(&z, &z, None, &chord).0[24_000..]);
    let mut rig = plain();
    rig.set(&set).set(&[("voice", 9.0)]);
    still = still.max(step(&rig.run(&z, &z, None, &chord).0[24_000..]));
    let mut rig = plain();
    rig.set(&set);
    let mut more = chord.clone();
    more.extend((0..12).map(|k| on(30_000 + 700 * k, 36 + k as u8, 0.8)));
    let steal = step(&rig.run(&z, &z, None, &more).0[24_000..]);
    let mut rig = plain();
    rig.set(&set);
    let a = rig.run(&z[..30_000], &z[..30_000], None, &chord).0;
    rig.set(&[("voice", 9.0)]);
    let b = rig.run(&z[..30_000], &z[..30_000], None, &[]).0;
    let switch = step(&[&a[29_000..], &b[..]].concat());
    println!("assert largest step against a held chord: stealing {:.2}, switching voice {:.2}", steal / still, switch / still);
    assert!(steal < 1.8 * still && switch < 1.8 * still);
}

/// Not a test: pictures with notes held. `CT_SCREENSHOTS=/tmp/x cargo test -p ct-sextet -- --ignored look`
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (k, name) in ["Ballad keys", "Lean and growl", "Rubber line", "Scrap metal"].into_iter().enumerate() {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(name);
        let z = vec![0.0; 9_600];
        rig.run(&z, &z, None, &[on(0, 48, 0.9), on(0, 60, 0.9)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), k % 2 == 0, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("sextet_{k}.png"))).unwrap();
    }
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
#[test]
fn a_taken_voice_keeps_its_new_note() {
    const VOICES: u8 = 12;
    let at = |t: f32| (t * SR) as u32;
    let mut worst = (f32::MAX, 0.0f32);
    for step in 0..72 {
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let t = 0.06 + step as f32 * 32.0 / SR;
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("attack", 0.0), ("release", 0.1)]);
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
