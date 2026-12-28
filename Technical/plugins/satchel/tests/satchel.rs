use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_satchel::PLUGIN;
use ct_satchel::seq::{SCALES, snap};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// Samples in a sixteenth at 120 bpm.
const STEP: usize = 6_000;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn rig(engine: f32, mode: f32) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("engine", engine), ("mode", mode), ("space", 0.0), ("swing", 0.0), ("motion", 0.0)]);
    rig
}
fn play(rig: &mut Rig, secs: f32, ev: &[Timed]) -> Vec<f32> {
    let z = vec![0.0; (secs * SR) as usize];
    rig.run(&z, &z, None, ev).0
}
fn pattern(rig: &mut Rig, gates: [f32; 16]) {
    for (k, g) in gates.iter().enumerate() {
        rig.set(&[(&format!("gate_{}", k + 1), *g), (&format!("pitch_{}", k + 1), 0.0), (&format!("accent_{}", k + 1), 0.8)]);
    }
}
/// Samples at which sound begins after at least 5 ms of near silence.
fn onsets(x: &[f32]) -> Vec<usize> {
    let (mut quiet, mut v) = (999, vec![]);
    for (i, s) in x.iter().enumerate() {
        if s.abs() < 1e-3 {
            quiet += 1;
        } else {
            if quiet > 240 {
                v.push(i);
            }
            quiet = 0;
        }
    }
    v
}

#[test]
fn steps_land_on_the_grid_and_swing_by_the_book() {
    for swing in [0.0f32, 0.66] {
        let mut rig = rig(3.0, 1.0);
        rig.set(&[("tail", 0.0), ("swing", swing), ("length", 8.0)]);
        let mut g = [0.0; 16];
        for k in [0, 1, 3, 6] {
            g[k] = 0.3;
        }
        pattern(&mut rig, g);
        let y = play(&mut rig, 2.0, &[on(0, 60, 1.0)]);
        let late = (0.5 * swing * STEP as f32) as usize;
        let want: Vec<usize> = [0, 1, 3, 6, 8, 9, 11, 14].iter().map(|k| k * STEP + if k % 2 == 1 { late } else { 0 }).collect();
        let got = onsets(&y);
        let worst = got.iter().zip(&want).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        println!("swing {swing}: {} onsets, worst {worst} samples from the grid", got.len());
        assert!(got.len() == want.len() && worst < 40);
    }
}

/// A finger that comes down between two steps, on a rest, is heard at once.
#[test]
fn the_first_key_sounds_at_once() {
    let mut rig = rig(3.0, 1.0);
    pattern(&mut rig, [0.0, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0]);
    let at = 3_500;
    let y = play(&mut rig, 0.5, &[on(at as u32, 60, 1.0)]);
    let first = y.iter().position(|v| v.abs() > 1e-3).unwrap();
    println!("sound {} samples after the key", first - at);
    assert!(first - at < 48);
}

#[test]
fn patterns_follow_the_key_and_the_scale() {
    for s in 0..SCALES.len() {
        for semis in -12..=12 {
            let to = snap(semis, s);
            assert!(SCALES[s].1.contains(&to.rem_euclid(12)) && (to - semis).abs() <= 2, "{} moves {semis} to {to}", SCALES[s].0);
        }
    }
    // Sequenced a fifth higher, drawn an octave up.
    let mut rig = rig(3.0, 1.0);
    pattern(&mut rig, [1.0; 16]);
    rig.set(&[("pitch_1", 12.0), ("length", 1.0), ("rate", 0.0), ("tail", 1.0)]);
    let y = play(&mut rig, 0.45, &[on(0, 52, 0.8)]);
    let hz = 440.0 * 2f32.powf((64.0 - 69.0) / 12.0);
    let off = cents(partial_hz(&y[4_000..], hz, 1.0, SR), hz);
    println!("step an octave up is off by {off:+.2} ct");
    assert!(off.abs() < 1.0);
}

#[test]
fn engines_are_in_tune_and_equally_loud() {
    let mut levels = vec![];
    for (k, name) in ["Squelch", "Swarm", "Twang", "Chip", "Bell", "Voice", "Fold", "Kit"].iter().enumerate() {
        let mut rig = rig(k as f32, 0.0);
        rig.set(&[("shape", 0.0), ("tail", 0.7)]);
        let key = if k == 7 { 36 } else { 57 };
        let y = play(&mut rig, 1.5, &[on(0, key, 0.8)]);
        let level = db(peak(&y));
        let off = if k == 7 { 0.0 } else { cents(partial_hz(&y[6_000..], 220.0, 0.8, SR), 220.0) };
        println!("{name:<8} peak {level:+.1} dBFS, {:+.1} dB RMS in 300 ms, {off:+.2} ct", db(rms(&y[..14_400])));
        levels.push(level);
        assert!(off.abs() < 3.0, "{name} is out of tune");
        assert!((-19.0..-8.0).contains(&level), "{name} at {level:.1}");
    }
}

#[test]
fn high_notes_do_not_alias_badly() {
    // Fold carries a sub-octave.
    for (k, name, f0, key) in [(0.0, "Squelch", 523.25, 72), (0.0, "Squelch", 2093.0, 96), (6.0, "Fold", 261.63, 72), (6.0, "Fold", 1046.5, 96)] {
        let mut rig = rig(k, 0.0);
        rig.set(&[("tone", 1.0), ("shape", 1.0), ("tail", 1.0)]);
        let y = play(&mut rig, 1.5, &[on(0, key, 1.0)]);
        let floor = alias_floor_db(&y[9_600..], f0, SR, 18_000.0);
        println!("{name} at key {key}: alias {floor:.0} dB");
        assert!(floor < -45.0);
    }
}

#[test]
fn stutter_repeats_exactly_and_returns_to_the_pattern() {
    let run = |p: f32| {
        let mut rig = rig(3.0, 1.0);
        let mut ev = vec![on(0, 48, 0.9)];
        if p > 0.0 {
            ev.push(press(50_000, 48, p));
            ev.push(press(90_000, 48, 0.0));
        }
        play(&mut rig, 3.0, &ev)
    };
    let (plain, hard) = (run(0.0), run(0.6));
    // At 60 % the loop is a thirty-second note: 3,000 samples.
    let (a, b) = (&hard[62_000..65_000], &hard[68_000..71_000]);
    let diff: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    println!("loop against itself two rounds later {:.0} dB", db(rms(&diff) / rms(a)));
    assert!(rms(a) > 0.01 && db(rms(&diff) / rms(a)) < -60.0);
    let after: Vec<f32> = plain[94_000..].iter().zip(&hard[94_000..]).map(|(x, y)| x - y).collect();
    println!("80 ms after letting go, difference from never pressing {:.0} dB", db(rms(&after) / rms(&plain[94_000..])));
    assert!(db(rms(&after) / rms(&plain[94_000..])) < -80.0);
}

#[test]
fn half_speed_is_an_octave() {
    let mut rig = rig(3.0, 0.0);
    rig.set(&[("press_to", 2.0), ("tail", 1.0), ("tone", 0.2)]);
    let y = play(&mut rig, 2.5, &[on(0, 69, 0.9), press(12_000, 69, 1.0)]);
    let off = cents(partial_hz(&y[48_000..], 220.0, 1.0, SR), 220.0);
    println!("half speed is {off:+.1} ct from an octave down");
    assert!(off.abs() < 3.0);
}

fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn punching_in_does_not_click() {
    // A soft held bell: anything sudden stands out.
    for (k, name) in [(0.0, "Stutter"), (1.0, "Dive"), (2.0, "Half speed"), (4.0, "Swell")] {
        let run = |p: f32| {
            let mut rig = rig(4.0, 0.0);
            rig.set(&[("press_to", k), ("press", 1.0), ("tail", 1.0), ("tone", 0.0), ("shape", 0.0)]);
            let mut ev = vec![on(0, 57, 0.8)];
            ev.extend((1..=60).map(|j| press(20_000 + j * 200, 57, p * j as f32 / 60.0)));
            ev.extend((1..=60).map(|j| press(50_000 + j * 200, 57, p * (1.0 - j as f32 / 60.0))));
            play(&mut rig, 1.6, &ev)
        };
        let ratio = step(&run(1.0)[19_000..]) / step(&run(0.0)[19_000..]).max(if k == 4.0 { 0.004 } else { 0.0 });
        println!("{name}: largest step {ratio:.1} times the plain sound's");
        assert!(ratio < 8.0);
    }
}

#[test]
fn swell_answers_only_the_pressed_finger() {
    let mut rig = rig(3.0, 0.0);
    rig.set(&[("press_to", 4.0), ("press", 1.0), ("tail", 0.8)]);
    let y = play(&mut rig, 2.0, &[on(0, 57, 0.8), on(0, 64, 0.8), press(48_000, 64, 1.0)]);
    let change = |hz: f32| db(goertzel(&y[60_000..84_000], hz, SR) / goertzel(&y[24_000..46_000], hz, SR));
    let (own, other) = (change(329.63), change(220.0));
    println!("pressed key {own:+.1} dB, the other {other:+.1} dB");
    assert!(own > 20.0 && other.abs() < 6.0);
}

#[test]
fn bend_moves_the_sequence_in_tune() {
    let mut rig = rig(3.0, 0.0);
    rig.set(&[("tail", 1.0)]);
    let bend = Timed { at: 4_800, note: Note::Bend { semis: -2.0, ch: 0, key: Some(69) } };
    let y = play(&mut rig, 1.0, &[on(0, 69, 0.8), bend]);
    let off = cents(partial_hz(&y[14_000..], 392.0, 0.5, SR), 440.0 * 2f32.powf(-2.0 / 12.0));
    println!("bent by two semitones, off by {off:+.2} ct");
    assert!(off.abs() < 1.0);
}

/// Not a test: pictures while playing, for reviewing the drawing.
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (preset, p, dark) in [("Marble run", 0.9, true), ("Kit in a bag", 0.0, false), ("Rubber walk", 0.3, true)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(preset);
        play(&mut rig, 0.8, &[on(0, 48, 0.9), press(30_000, 48, p)]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        (0..6).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("satchel_{}.png", preset.replace(' ', "_")))).unwrap();
    }
}
