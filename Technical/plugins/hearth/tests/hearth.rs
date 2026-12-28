use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_hearth::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// Default of the Level knob.
const LEVEL: f32 = 0.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
/// The bare machine: one register, nothing after it.
fn bare(extra: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("ensemble", 0.0), ("space", 0.0), ("age", 0.0), ("low", 0.0), ("high", 0.0), ("middle", 1.0), ("attack", 2.0), ("body", 0.0)]);
    rig.set(extra);
    rig
}
fn play(rig: &mut Rig, secs: f32, ev: &[Timed]) -> (Vec<f32>, Vec<f32>) {
    let z = vec![0.0; (secs * SR) as usize];
    let (l, r) = rig.run(&z, &z, None, ev);
    (l, r)
}

#[test]
fn clocks_are_in_tune_and_age_spreads_them() {
    let off = |age: f32| -> Vec<f32> {
        (60..72)
            .map(|k| {
                let hz = 440.0 * 2f32.powf((k as f32 - 69.0) / 12.0);
                let y = play(&mut bare(&[("age", age)]), 1.2, &[on(0, k, 0.8)]).0;
                cents(partial_hz(&y[9_600..], hz, 0.5, SR), hz)
            })
            .collect()
    };
    let worst = off(0.0).iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let old = off(1.0);
    let sd = (old.iter().map(|v| v * v).sum::<f32>() / 12.0).sqrt();
    println!("new: worst of twelve {worst:.3} ct; worn out: spread {sd:.1} ct, {old:.0?}");
    assert!(worst < 0.1 && (2.5..9.0).contains(&sd));
}

/// All octaves come from one clock, so they never beat.
#[test]
fn octaves_are_locked() {
    let mut rig = bare(&[("age", 1.0)]);
    let y = play(&mut rig, 6.0, &[on(0, 48, 0.8), on(4_801, 60, 0.8), on(9_607, 72, 0.8)]).0;
    let level = |a: usize| goertzel(&y[a..a + 2_400], 1046.5, SR);
    let v: Vec<f32> = (0..9).map(|k| level(20_000 + k * 28_000)).collect();
    let (hi, lo) = v.iter().fold((0.0f32, 9.0f32), |a, v| (a.0.max(*v), a.1.min(*v)));
    println!("shared partial of three octaves varies by {:.2} dB in five seconds", db(hi / lo));
    assert!(db(hi / lo) < 0.7);
}

#[test]
fn the_top_does_not_alias() {
    for key in [84, 96] {
        let mut rig = bare(&[("tone", 1.0), ("high", 1.0), ("brass", 1.0)]);
        let hz = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let y = play(&mut rig, 1.2, &[on(0, key, 1.0)]).0;
        let floor = alias_floor_db(&y[9_600..], hz, SR, 18_000.0);
        println!("key {key}: alias {floor:.0} dB");
        assert!(floor < -70.0);
    }
}

/// Pitch of one line follows the sweep; three lines together never vanish in mono.
#[test]
fn the_ensemble_is_wide_and_survives_mono() {
    let run = |ens: f32, spread: f32| play(&mut bare(&[("ensemble", ens), ("spread", spread)]), 10.0, &[on(0, 57, 0.8), on(0, 64, 0.8)]);
    let dry = run(0.0, 0.0);
    let (l, r) = run(0.7, 1.0);
    let mono = |a: &(Vec<f32>, Vec<f32>)| -> Vec<f32> { a.0.iter().zip(&a.1).map(|(x, y)| 0.5 * (x + y)).collect() };
    let mix = mono(&(l.clone(), r.clone()));
    let clean = mono(&dry);
    let from = 48_000;
    // Average energy of each partial over nine seconds against the bare machine.
    let mut got = vec![];
    for (hz, _) in [(220.0, 0), (440.0, 0), (659.26, 0), (880.0, 0), (1318.5, 0), (1760.0, 0), (2637.0, 0), (3520.0, 0)] {
        let power = |x: &[f32]| (0..60).map(|k| goertzel(&x[from + k * 7000..from + k * 7000 + 6000], hz, SR).powi(2)).sum::<f32>().sqrt();
        got.push(db(power(&mix) / power(&clean)));
    }
    let mean = got.iter().sum::<f32>() / got.len() as f32;
    let low = got.iter().fold(99.0f32, |a, v| a.min(*v));
    let same: f32 = l[from..].iter().zip(&r[from..]).map(|(a, b)| a * b).sum();
    let corr = same / (rms(&l[from..]) * rms(&r[from..]) * (l.len() - from) as f32);
    let peak_to = |x: &[f32]| {
        let v: Vec<f32> = (0..90).map(|k| rms(&x[from + k * 4800..from + (k + 1) * 4800])).collect();
        db(v.iter().fold(0.0f32, |a, b| a.max(*b)) / v.iter().fold(9.0f32, |a, b| a.min(*b)))
    };
    println!("mono partials {got:.1?} dB, deepest {:.1} dB below the mean; left against right {corr:+.2}", mean - low);
    println!("level moves by {:.1} dB in stereo left, {:.1} dB in mono; loudness against dry {:+.1} dB", peak_to(&l), peak_to(&mix), db(rms(&l[from..]) / rms(&dry.0[from..])));
    assert!(mean - low < 6.0 && corr < 0.6);
}

#[test]
fn every_key_sounds_and_chords_stay_civil() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let one = play(&mut rig, 2.5, &[on(0, 60, 0.8)]);
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let ev: Vec<Timed> = [36, 43, 48, 52, 55, 60, 64, 67, 71, 76].iter().map(|k| on(0, *k, 1.0)).collect();
    let ten = play(&mut rig, 2.5, &ev);
    let mut rig = bare(&[]);
    let ev: Vec<Timed> = (0..24).map(|k| on(0, 48 + k, 0.8)).collect();
    let all = play(&mut rig, 1.5, &ev).0;
    let quiet = (0..24).map(|k| db(goertzel(&all[24_000..], 440.0 * 2f32.powf((48.0 + k as f32 - 69.0) / 12.0), SR))).fold(99.0f32, f32::min);
    println!("one key peaks at {:.1} dBFS, ten at {:.1}; quietest of 24 keys {quiet:.1} dB", db(peak(&one.0)), db(peak(&ten.0)));
    assert!((-19.0..-8.0).contains(&db(peak(&one.0))) && db(peak(&ten.0)) < -0.5 && quiet > -50.0);
}

#[test]
fn a_finger_moves_one_key_only() {
    for (to, name, partial, least) in [(0.0, "Brightness", 6.0, 6.0), (1.0, "Octave", 2.0, 2.0), (2.0, "Swell", 1.0, 20.0)] {
        let mut rig = bare(&[("press_to", to), ("press", if to == 0.0 { 0.5 } else { 1.0 })]);
        let y = play(&mut rig, 2.0, &[on(0, 57, 0.8), on(0, 61, 0.8), press(48_000, 61, 1.0)]).0;
        let change = |hz: f32| db(goertzel(&y[64_000..90_000], hz, SR) / goertzel(&y[20_000..46_000], hz, SR));
        let (own, other) = (change(277.18 * partial), change(220.0 * partial));
        println!("{name}: partial {partial} of the pressed key {own:+.1} dB, of the other {other:+.2} dB");
        assert!(own > least && other.abs() < 0.5);
    }
}

#[test]
fn velocity_changes_the_colour() {
    let run = |v: f32| play(&mut bare(&[]), 1.0, &[on(0, 57, v)]).0;
    let ratio = |y: &[f32], hz: f32| goertzel(&y[12_000..], hz, SR) / goertzel(&y[12_000..], 220.0, SR);
    let (soft, hard) = (run(0.25), run(1.0));
    println!("hard against soft: {:+.1} dB, eighth partial {:+.1} dB more", db(rms(&hard) / rms(&soft)), db(ratio(&hard, 1760.0) / ratio(&soft, 1760.0)));
    assert!(db(ratio(&hard, 1760.0) / ratio(&soft, 1760.0)) > 2.0);
}

#[test]
fn bend_is_exact_and_per_key() {
    let mut rig = bare(&[]);
    let bend = Timed { at: 4_800, note: Note::Bend { semis: 1.0, ch: 0, key: Some(69) } };
    let y = play(&mut rig, 1.5, &[on(0, 69, 0.8), on(0, 61, 0.8), bend]).0;
    let own = cents(partial_hz(&y[14_000..], 466.16, 0.3, SR), 440.0 * 2f32.powf(1.0 / 12.0));
    let other = cents(partial_hz(&y[14_000..], 277.18, 0.3, SR), 440.0 * 2f32.powf(-8.0 / 12.0));
    println!("bent key off by {own:+.2} ct, the other by {other:+.2} ct");
    assert!(own.abs() < 0.5 && other.abs() < 0.5);
}

/// Thirty-three keys on thirty-two slots, and a fast repeat: no steps beyond the wave's own.
#[test]
fn stealing_and_repeats_do_not_click() {
    let slope = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut rig = bare(&[("tone", 0.0), ("attack", 30.0), ("release", 200.0)]);
    let mut ev: Vec<Timed> = (0..32).map(|k| on(0, 30 + k, 0.5)).collect();
    ev.push(on(48_000, 70, 0.5));
    let y = play(&mut rig, 2.0, &ev).0;
    let steal = slope(&y[47_900..50_000]) / slope(&y[24_000..47_900]);
    let mut rig = bare(&[("tone", 0.0), ("attack", 30.0), ("release", 200.0)]);
    let y = play(&mut rig, 1.0, &[on(0, 57, 0.8), off(20_000, 57), on(21_000, 57, 0.8), off(30_000, 57)]).0;
    let again = slope(&y[19_900..30_100]) / slope(&y[10_000..19_900]);
    println!("largest step while stealing {steal:.2} times the held chord's, repeating {again:.2} times");
    assert!(steal < 1.6 && again < 1.3);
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

/// Registers colour the sound: one or all of them, about as loud.
#[test]
fn registers_do_not_add_up_in_level() {
    let play = |low: f32, middle: f32, high: f32, brass: f32| {
        let mut rig = bare(&[("low", low), ("middle", middle), ("high", high), ("brass", brass)]);
        let y = play(&mut rig, 1.5, &[on(0, 48, 0.8), on(0, 55, 0.8), on(0, 60, 0.8), on(0, 64, 0.8)]).0;
        db(rms(&y[24_000..]))
    };
    let all = [(1.0, 0.0, 0.0, 0.0), (0.0, 1.0, 0.0, 0.0), (0.0, 0.0, 1.0, 0.0), (0.0, 0.0, 0.0, 1.0), (0.5, 0.8, 0.5, 0.0), (1.0, 1.0, 1.0, 0.0), (1.0, 1.0, 1.0, 1.0)].map(|(a, b, c, d)| play(a, b, c, d));
    let (lo, hi) = all.iter().fold((99.0f32, -99.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
    println!("cello, strings, violin, brass, a mix, three, all four: {all:.1?} dB, {:.1} apart", hi - lo);
    assert!(hi - lo < 8.0);
}

/// Pressure brightens, doubles or swells a chord without a burst.
#[test]
fn a_dug_in_chord_is_stronger_but_not_a_burst() {
    for (name, most, set) in [
        ("default", 6.0, vec![]),
        ("Brightness 100 %", 6.0, vec![("press", 1.0)]),
        ("Octave 100 %", 6.0, vec![("press_to", 1.0), ("press", 1.0)]),
        ("Brightness 100 %, all registers", 9.0, vec![("press", 1.0), ("low", 1.0), ("middle", 1.0), ("high", 1.0), ("brass", 1.0)]),
    ] {
        let (rest, hard) = (dug_in(&set, LEVEL, 0.0), dug_in(&set, LEVEL, 1.0));
        println!("{name}: four hard keys peak at {rest:+.1} dBFS, pressed at {hard:+.1}");
        assert!(hard < most && hard - rest < 10.0, "{name}: {rest:+.1} to {hard:+.1} dBFS");
    }
}

/// Not a test: pictures while playing, for reviewing the drawing.
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (preset, dark) in [("", true), ("Left in the attic", false), ("Clocks only", true)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        if !preset.is_empty() {
            rig.preset(preset);
        }
        play(&mut rig, 1.5, &[on(0, 41, 0.9), on(0, 53, 0.7), on(0, 60, 0.7), on(0, 69, 0.9), on(0, 76, 0.9), press(9_000, 76, 1.0), press(9_000, 60, 0.4)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        (0..6).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("hearth_{}.png", if preset.is_empty() { "default".into() } else { preset.replace(' ', "_") }))).unwrap();
    }
}
#[test]
fn the_ceiling_holds() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("level", 6.0), ("press", 1.0)]);
    let y = pressed(&mut rig, true).peak;
    println!("loudest peak at Level +6 dB: {:.2} dBFS", db(y));
    assert!(y > 0.6 && y <= 0.945);
}
/// The ensemble and the room once cost as much in silence as under a chord.
#[test]
fn it_rests_in_silence_and_wakes_cleanly() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("release", 60.0), ("space", 0.3)]);
    let first = play(&mut rig, 1.0, &[on(0, 60, 0.8), off(24_000, 60)]).0;
    let mut quiet = play(&mut rig, 12.0, &[]).0;
    let quiet = quiet.split_off(quiet.len() - 48_000);
    let spent = |rig: &mut Rig, ev: &[Timed]| {
        let t = cpu_seconds();
        let y = play(rig, 2.0, ev).0;
        (cpu_seconds() - t, y)
    };
    let (idle, _) = spent(&mut rig, &[]);
    let (busy, again) = spent(&mut rig, &[on(0, 60, 0.8)]);
    let step = |y: &[f32]| y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    println!("silence costs {:.0} % of one held key; steepest step of the note after it {:.2} times the first", 100.0 * idle / busy, step(&again[..24_000]) / step(&first[..24_000]));
    assert!(quiet.iter().all(|v| *v == 0.0) && idle < 0.4 * busy && step(&again[..24_000]) < 1.5 * step(&first[..24_000]));
}
