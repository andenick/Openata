use ct_core::{Movement, Note, Source, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz, spectrum};
use ct_test::*;
use ct_vesper::PLUGIN;
use ct_vesper::voice::{Filter, Taps, Tune, Warp};

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// One plain oscillator through an open filter.
fn plain(rig: &mut Rig) {
    rig.set(&[
        ("mix", 0.0),
        ("detune", 0.0),
        ("cutoff", 18_000.0),
        ("env", 0.0),
        ("resonance", 0.0),
        ("drive", 0.0),
        ("attack", 1.0),
        ("release", 20.0),
        ("sustain", 1.0),
        ("drift", 0.0),
    ]);
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

/// The same key twelve times in a row falls on twelve voices.
#[test]
fn drift_spreads_the_tuning_of_twelve_voices() {
    let spread = |drift: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        plain(&mut rig);
        rig.set(&[("drift", drift), ("width", 0.0)]);
        let ct: Vec<f32> = (0..12)
            .map(|_| {
                let y = rig.note(69, 0.8, 0.7, 0.9).0;
                cents(partial_hz(&y[4_000..33_000], 440.0, 1.0, SR), 440.0)
            })
            .collect();
        let mean = ct.iter().sum::<f32>() / 12.0;
        let sd = (ct.iter().map(|c| (c - mean).powi(2)).sum::<f32>() / 12.0).sqrt();
        println!("drift {drift}: mean {mean:+.2} ct, deviation {sd:.2} ct, range {:+.1} to {:+.1}", ct.iter().fold(9e9f32, |a, b| a.min(*b)), ct.iter().fold(-9e9f32, |a, b| a.max(*b)));
        sd
    };
    assert!(spread(0.0) < 0.05);
    let (normal, full) = (spread(0.35), spread(1.0));
    assert!((1.5..5.0).contains(&normal) && (6.0..14.0).contains(&full));
}

fn tuned(fc: f32, res: f32) -> Tune {
    Tune::new([Warp::new(96_000.0).at(fc.log2()); 4], [res; 4])
}
const FOUR: Taps = Taps { four: 1.0, low: 0.0, band: 0.0, high: 0.0 };
const TWO: Taps = Taps { four: 0.0, low: 1.0, band: 0.0, high: 0.0 };

#[test]
fn both_slopes_measure_as_named() {
    for (taps, slope, name) in [(FOUR, 24.0, "24 dB"), (TWO, 12.0, "12 dB")] {
        let gain = |hz: f32| {
            let (mut f, t) = (Filter::default(), tuned(500.0, 0.0));
            let y: Vec<f32> = (0..96_000).map(|i| f.tick([1e-3 * (std::f64::consts::TAU * hz as f64 * i as f64 / 96_000.0).sin() as f32; 4], &t, &taps)[3]).collect();
            db(goertzel(&y[48_000..], hz, 96_000.0) as f32 / 1e-3)
        };
        let fall = gain(4000.0) - gain(8000.0);
        println!("{name}: {:+.2} dB at 50 Hz, {:+.2} at cutoff, {fall:.1} dB per octave", gain(50.0), gain(500.0));
        assert!((fall - slope).abs() < 1.0 && gain(50.0).abs() < 0.7);
    }
}

#[test]
fn filter_sings_in_tune() {
    for (taps, name, most) in [(FOUR, "24 dB", 1.0), (TWO, "12 dB", 3.0)] {
        for fc in [55.0f32, 220.0, 880.0, 3520.0, 7040.0] {
            let (mut f, t) = (Filter::default(), tuned(fc, 1.0));
            let y: Vec<f32> = (0..192_000).map(|i| f.tick([if i < 50 { 0.05 } else { 0.0 }; 4], &t, &taps)[1]).collect();
            let y = &y[130_000..];
            let off = cents(partial_hz(y, fc, 1.0, 96_000.0), fc);
            let level = db(peak(y));
            println!("{name} at {fc} Hz: {off:+.2} ct, {level:+.1} dB");
            assert!(off.abs() < most && level > -30.0 && level < 9.0);
        }
    }
}

#[test]
fn a_high_saw_stays_clean() {
    for (sr, key) in [(48_000.0, 107), (48_000.0, 95), (44_100.0, 107)] {
        let mut rig = Rig::new(&PLUGIN.def, sr);
        plain(&mut rig);
        let y = rig.note(key, 0.8, 1.9, 2.0).0;
        let f0 = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let floor = alias_floor_db(&y[9_600..80_000], f0, sr, 20_000.0);
        println!("saw at {f0:.0} Hz, {sr} Hz: alias {floor:.0} dB");
        assert!(floor < -60.0);
    }
}

/// Energy-weighted mean frequency.
fn centre(x: &[f32]) -> f32 {
    let s = spectrum(x);
    let hz = SR / 2.0 / (s.len() - 1) as f32;
    let (mut a, mut b) = (0.0f64, 1e-20f64);
    for (k, m) in s.iter().enumerate() {
        let p = (*m as f64).powi(2);
        a += p * (k as f32 * hz) as f64;
        b += p;
    }
    (a / b) as f32
}

#[test]
fn velocity_and_pressure_change_the_tone() {
    let play = |vel: f32, p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let z = vec![0.0; 48_000];
        rig.run(&z, &z, None, &[on(0, 48, vel), press(9_600, 48, p)]).0
    };
    let (soft, hard, pushed) = (play(0.25, 0.0), play(1.0, 0.0), play(0.25, 1.0));
    let (a, b) = (centre(&soft[1_000..9_000]), centre(&hard[1_000..9_000]));
    let (c, d) = (centre(&soft[24_000..]), centre(&pushed[24_000..]));
    println!("velocity 0.25 to 1: {:+.1} dB, centre {a:.0} to {b:.0} Hz", db(rms(&hard[1_000..9_000]) / rms(&soft[1_000..9_000])));
    println!("pressure 0 to 1: {:+.1} dB, centre {c:.0} to {d:.0} Hz", db(rms(&pushed[24_000..]) / rms(&soft[24_000..])));
    assert!(b > a * 1.2 && d > c * 1.4);
}

fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn pressure_acts_on_its_own_note_without_steps() {
    let run = |events: &[Timed]| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("drift", 0.0), ("detune", 0.0), ("wave_2", 0.0)]);
        let z = vec![0.0; 72_000];
        rig.run(&z, &z, None, events).0
    };
    let mut ev = vec![on(0, 45, 0.8), on(0, 64, 0.8)];
    let still = run(&ev);
    // 128 MIDI steps over 300 ms.
    ev.extend((1..128).map(|k| press(24_000 + k * 112, 64, k as f32 / 127.0)));
    let moved = run(&ev);
    // The fourth harmonic of A2 is a 440 Hz the other note does not have.
    let change = |hz: f32| db((goertzel(&moved[48_000..], hz, SR) / goertzel(&still[48_000..], hz, SR)) as f32);
    let (own, other) = (change(329.63 * 5.0), change(110.0 * 4.0));
    println!("pressed note's fifth harmonic {own:+.1} dB, the other note {other:+.2} dB");
    let ratio = step(&moved[24_000..40_000]) / step(&moved[48_000..]);
    println!("largest step in the sweep {ratio:.2} times the steady sound's");
    assert!(own > 6.0 && other.abs() < 0.3 && ratio < 1.15);
}

#[test]
fn bend_is_per_note_and_in_tune() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    let z = vec![0.0; 96_000];
    let bend = Timed { at: 9_600, note: Note::Bend { semis: 1.5, ch: 0, key: Some(69) } };
    let y = rig.run(&z, &z, None, &[on(0, 69, 0.8), on(0, 52, 0.8), bend]).0;
    let up = cents(partial_hz(&y[24_000..], 480.0, 0.5, SR), 440.0 * 2f32.powf(1.5 / 12.0));
    let other = cents(partial_hz(&y[24_000..], 164.8, 0.5, SR), 440.0 * 2f32.powf(-17.0 / 12.0));
    println!("bent note {up:+.3} ct, other {other:+.3} ct");
    assert!(up.abs() < 0.5 && other.abs() < 0.5);
}

/// A thirteenth note takes over the oldest voice without a fade and without a click.
#[test]
fn stealing_does_not_click() {
    let run = |steal: bool| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("width", 0.0), ("cutoff", 300.0), ("env", 0.0), ("attack", 30.0)]);
        let z = vec![0.0; 48_000];
        let mut ev: Vec<Timed> = (0..12).map(|k| on(0, 36 + 2 * k, 0.8)).collect();
        if steal {
            ev.push(on(30_000, 61, 0.8));
        }
        rig.run(&z, &z, None, &ev).0
    };
    let ratio = step(&run(true)[29_000..34_000]) / step(&run(false)[20_000..]);
    println!("largest step when stealing {ratio:.2} times the held chord's");
    assert!(ratio < 1.3);
}

#[test]
fn drive_holds_the_level() {
    let level = |d: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("drive", d), ("drift", 0.0)]);
        let y = rig.note(48, 0.8, 1.0, 1.0).0;
        (db(rms(&y[2_000..])), centre(&y[2_000..]))
    };
    let (a, b, c) = (level(0.0), level(9.0), level(24.0));
    println!("0, 9, 24 dB of drive: {:.1}, {:.1}, {:.1} dB; centre {:.0}, {:.0}, {:.0} Hz", a.0, b.0, c.0, a.1, b.1, c.1);
    assert!((a.0 - c.0).abs() < 3.0 && (a.0 - b.0).abs() < 3.0);
}

#[test]
fn one_note_and_a_chord_sit_at_the_right_level() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let one = rig.note(60, 0.8, 1.0, 1.0);
    let one = db(peak(&one.0).max(peak(&one.1)));
    rig.engine.reset();
    let z = vec![0.0; 48_000];
    let y = rig.run(&z, &z, None, &[on(0, 48, 1.0), on(0, 60, 1.0), on(0, 64, 1.0), on(0, 67, 1.0)]);
    let four = db(peak(&y.0).max(peak(&y.1)));
    println!("one note {one:.1} dBFS, four at full velocity {four:.1} dBFS");
    assert!((-18.0..-9.0).contains(&one) && four < -0.5);
}

/// A movement turns Tune while a note is held: the pitch goes there, without a click.
#[test]
fn tune_reaches_a_held_note() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("press", 0.0)]);
    let mut m = Movement::default();
    m.connect(Source::Pressure, rig.shared.index_of("tune").unwrap(), 0.25);
    rig.shared.set_movement(m);
    let z = vec![0.0; 120_000];
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(48_000, 57, 1.0)]).0;
    let (before, after) = (cents(partial_hz(&y[9_600..45_000], 220.0, 1.0, SR), 220.0), cents(partial_hz(&y[72_000..], 440.0, 1.0, SR), 440.0));
    let step = step(&y[47_000..60_000]) / step(&y[72_000..]);
    println!("A3 {before:+.2} ct; an octave up {after:+.2} ct; largest step on the way {step:.2} times the held sound's");
    assert!(before.abs() < 0.5 && after.abs() < 0.5 && step < 1.1);
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("tune", -24.0)]);
    let y = rig.note(69, 0.8, 1.0, 1.0).0;
    let low = cents(partial_hz(&y[9_600..], 110.0, 1.0, SR), 110.0);
    println!("Tune -24 on A4: {low:+.2} ct from 110 Hz");
    assert!(low.abs() < 0.5);
}

/// Every destination of a finger does something, also where the patch has nothing for it to act on.
#[test]
fn fingers_are_never_without_effect() {
    let play = |set: &[(&str, f32)], at: f32, p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        plain(&mut rig);
        rig.set(&[("press", 0.0), ("slide", 0.0), ("pulse_motion", 0.0)]);
        rig.set(set);
        let z = vec![0.0; 96_000];
        let slide = Timed { at: 9_600, note: Note::Timbre { v: at, ch: 0, key: Some(45) } };
        rig.run(&z, &z, None, &[on(0, 45, 0.8), slide, press(9_600, 45, p)]).0[48_000..].to_vec()
    };
    let line = |x: &[f32], h: f32| goertzel(x, 110.0 * h, SR) as f32;
    // How far the first ten harmonics move apart, root of the mean square.
    let change = |a: &[f32], b: &[f32]| ((1..=10).map(|h| db(line(a, h as f32).max(1e-5) / line(b, h as f32).max(1e-5)).powi(2)).sum::<f32>() / 10.0).sqrt();
    for (wave, name) in [(0.0, "saw"), (3.0, "triangle")] {
        let set = [("wave_1", wave), ("wave_2", wave), ("slide_to", 1.0), ("slide", 0.8)];
        let other = [set[0], set[1], set[2], ("slide", -0.8)];
        let (rest, up, down) = (play(&set, 0.0, 0.0), play(&set, 1.0, 0.0), play(&other, 1.0, 0.0));
        let (d, back, level) = (change(&up, &rest), change(&down, &rest), db(rms(&up) / rms(&rest)));
        println!("slide to Pulse width on a {name}: harmonics move {d:.1} dB, {back:.1} dB with negative depth, level {level:+.1} dB");
        assert!(d > 3.0 && back > 3.0 && level.abs() < 3.0);
    }
    let set = [("slide_to", 2.0), ("slide", 0.8)];
    let cross = change(&play(&set, 1.0, 0.0), &play(&set, 0.0, 0.0));
    // Two oscillators apart beat: the fundamental does not stay level.
    let set = [("press_to", 3.0), ("press", 1.0)];
    let beat = |x: &[f32]| {
        let v: Vec<f32> = x.chunks_exact(2_400).map(rms).collect();
        db(v.iter().fold(0.0f32, |a, b| a.max(*b)) / v.iter().fold(9.0f32, |a, b| a.min(*b)))
    };
    let (still, apart) = (beat(&play(&set, 0.0, 0.0)), beat(&play(&set, 0.0, 1.0)));
    println!("slide to Cross mod with Balance 0 %: harmonics move {cross:.1} dB; press to Detune: level beats by {still:.1} dB at rest, {apart:.1} dB pressed");
    assert!(cross > 2.5 && still < 1.0 && apart > 3.0);
}

/// Played without pressure, the swell preset is quiet but there.
#[test]
fn the_swell_is_heard_without_pressure() {
    let play = |p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Rises under the hand");
        let z = vec![0.0; 96_000];
        let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), press(9_600, 48, p)]);
        db(rms(&y.0[48_000..]))
    };
    let (rest, full) = (play(0.0), play(1.0));
    println!("Rises under the hand: {rest:.1} dB untouched, {full:.1} dB pressed");
    assert!(rest > -40.0 && (12.0..24.0).contains(&(full - rest)));
}

/// Lopsided waves through a saturating amplifier leave no constant offset behind.
#[test]
fn saturation_leaves_no_offset() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("wave_1", 1.0), ("pulse_width", 0.1), ("pulse_motion", 0.0), ("drive", 18.0), ("cutoff", 3000.0), ("width", 0.0)]);
    let y = &rig.note(48, 1.0, 1.0, 1.0).0[14_400..];
    let offset = (y.iter().sum::<f32>() / y.len() as f32).abs() / rms(y);
    println!("narrow pulse at 18 dB of drive: constant offset {:.0} dB under the sound", -db(offset));
    assert!(offset < 0.03);
}

/// A pluck gives its voice back once it is 80 dB down.
#[test]
fn a_faded_pluck_frees_its_voice() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("sustain", 0.0), ("decay", 500.0)]);
    let y = rig.note(60, 1.0, 1.0, 1.0).0;
    let last = y.iter().rposition(|v| v.abs() > 0.0).unwrap_or(0) as f32 / SR;
    let level = db(rms(&y[(last * SR) as usize - 480..(last * SR) as usize]) / rms(&y[480..2_400]));
    println!("a pluck of 500 ms computes for {:.0} ms and ends {level:.0} dB down", last * 1000.0);
    assert!(last < 0.72 && level < -70.0);
}

/// Solo with sync: the pitch is that of the first oscillator wherever the second goes.
#[test]
fn sync_keeps_the_pitch() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("sync", 1.0), ("wave_2", 0.0), ("mix", 1.0), ("pitch_2", 8.0)]);
    let y = rig.note(57, 0.8, 1.0, 1.0).0;
    let off = cents(partial_hz(&y[9_600..], 220.0, 0.5, SR), 220.0);
    let foreign = db((goertzel(&y[9_600..], 349.23, SR) / goertzel(&y[9_600..], 220.0, SR)) as f32);
    println!("synced pitch off by {off:+.3} ct, unsynced pitch of oscillator 2 at {foreign:.0} dB");
    assert!(off.abs() < 0.5 && foreign < -60.0);
}

#[test]
fn silence_after_release_costs_nothing() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let y = rig.note(60, 1.0, 0.2, 1.2).0;
    assert_eq!(peak(&y[52_000..]), 0.0, "rings on");
}

/// Not a test: pictures of held chords, for reviewing the drawing.
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (preset, dark) in [(None, true), (Some("Wide open strings"), false), (Some("Solo of twelve"), true)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        if let Some(p) = preset {
            rig.preset(p);
        }
        let z = vec![0.0; 24_000];
        rig.run(&z, &z, None, &[on(0, 45, 0.9), on(4_000, 57, 0.6), on(8_000, 60, 0.8), on(16_000, 64, 1.0), on(20_000, 69, 0.7)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        (0..6).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("vesper_look_{}.png", preset.unwrap_or("default").replace(' ', "_")))).unwrap();
    }
}

/// Hosts store automation by a parameter's place in the list, so new ones only go to the end.
#[test]
fn old_parameters_keep_their_place() {
    let old = "cutoff resonance env detune attack release drift width wave_1 wave_2 pitch_2 pulse_width pulse_motion mix sync cross_mod pitch_sweep filter_type drive key_follow filter_attack filter_decay filter_sustain decay sustain velocity voices glide level press_to press slide_to slide sub noise";
    for (i, id) in old.split(' ').enumerate() {
        assert_eq!(PLUGIN.def.params[i].id, id);
    }
}
