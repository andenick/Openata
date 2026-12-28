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

/// Half speed falls behind until the tape is used up, after 43 seconds. Then it returns to the present
/// without a jump.
#[test]
fn a_used_up_tape_does_not_click() {
    let run = |to: f32| {
        let mut rig = rig(6.0, 0.0);
        rig.set(&[("press_to", 2.0), ("press", to), ("tail", 1.0), ("tone", 0.0), ("shape", 0.0)]);
        let y = play(&mut rig, 46.0, &[on(0, 47, 0.9), press(12_000, 47, 1.0)]);
        step(&y[41 * 48_000..])
    };
    let r = run(1.0) / run(0.0);
    println!("tape used up: largest step {r:.2} times the plain sound's");
    assert!(r < 1.1);
}

/// How much stronger the 8 ms after each of `count` steps are than the 8 ms before, in dB. What is
/// below -60 dBFS counts as silence: the last turn of a kick may still pass there.
fn strikes(y: &[f32], count: usize) -> Vec<f32> {
    (0..count).map(|k| db(rms(&y[k * STEP + 8..k * STEP + 392]) + 1e-3) - db(rms(&y[(k * STEP).saturating_sub(392)..(k * STEP).max(8) - 8]) + 1e-3)).collect()
}

/// The drawing is the promise: in every engine each drawn step strikes on its place, and a rest is a rest.
#[test]
fn every_engine_plays_what_is_drawn() {
    let drawn = [0, 3, 4, 7, 10, 12, 13, 15];
    for (k, name) in ["Squelch", "Swarm", "Twang", "Chip", "Bell", "Voice", "Fold", "Kit"].iter().enumerate() {
        let mut rig = rig(k as f32, 1.0);
        rig.set(&[("tail", 0.0), ("scale", 0.0)]);
        pattern(&mut rig, std::array::from_fn(|s| if drawn.contains(&s) { 0.25 } else { 0.0 }));
        let mut held = [0.0f32; 16];
        let z = vec![0.0; 375];
        let mut heard = vec![];
        let mut y = vec![];
        for n in 0..32 * 16 {
            y.extend(rig.run(&z, &z, None, if n == 0 { &[Timed { at: 0, note: Note::On { key: 48, vel: 0.9, ch: 0 } }] } else { &[] }).0);
            let now = rig.shared.viz.get(0);
            if now >= 0.0 {
                held[now as usize] += 1.0;
            }
            if heard.last() != Some(&(now as i32)) {
                heard.push(now as i32);
            }
        }
        let up = strikes(&y, 32);
        let (hit, rest): (Vec<(usize, &f32)>, Vec<(usize, &f32)>) = up.iter().enumerate().skip(1).partition(|(s, _)| drawn.contains(&(s % 16)));
        let (weakest, loudest) = (hit.iter().fold(999.0f32, |a, h| a.min(*h.1)), rest.iter().fold(-999.0f32, |a, h| a.max(*h.1)));
        println!("{name:<8} weakest drawn step {weakest:+.0} dB above what came before, loudest rest {loudest:+.0} dB");
        assert!(weakest > 10.0 && loudest < 6.0, "{name}");
        assert_eq!(heard[..32], (0..32).map(|s| s % 16).collect::<Vec<i32>>()[..], "{name}: the picture shows other steps");
    }
}

/// Whichever pad holds it, a beat is the beat that was drawn: the kick stays a kick.
#[test]
fn a_beat_is_the_same_from_every_pad() {
    let bright = |key: u8| -> Vec<bool> {
        let mut rig = rig(7.0, 1.0);
        rig.set(&[("tail", 0.0), ("scale", 4.0)]);
        // Kick, closed hat, tight snare, closed hat, over and over.
        pattern(&mut rig, [0.5; 16]);
        for k in 0..16 {
            rig.set(&[(&format!("pitch_{}", k + 1), [0.0, 5.0, 0.0, 5.0][k % 4])]);
        }
        let y = play(&mut rig, 1.0, &[on(0, key, 0.9)]);
        let change = |x: &[f32]| rms(&x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / rms(x);
        (0..8).map(|k| change(&y[k * STEP + 100..k * STEP + 3_000]) > 0.4).collect()
    };
    let want: Vec<bool> = (0..8).map(|k| k % 2 == 1).collect();
    let right = (36..60).filter(|k| bright(*k) == want).count();
    println!("{right} of 24 pads play the beat as drawn");
    assert_eq!(right, 24);
}

/// Fingers and pedal in every order: when all are up, the pattern stops.
#[test]
fn nothing_keeps_running_after_the_hands() {
    let pedal = |at: u32, v: f32| Timed { at, note: Note::Cc { cc: 64, v, ch: 0 } };
    let left = |ev: &[Timed]| {
        let mut rig = rig(3.0, 1.0);
        rig.set(&[("tail", 0.0)]);
        rms(&play(&mut rig, 3.0, ev)[96_000..])
    };
    let one = left(&[pedal(0, 1.0), on(100, 48, 0.8), off(9_000, 48), pedal(20_000, 0.0)]);
    let two = left(&[pedal(0, 1.0), on(100, 48, 0.8), on(200, 55, 0.8), off(9_000, 48), pedal(20_000, 0.0), off(30_000, 55)]);
    println!("one second after everything was let go: {:.0} dBFS, with a finger down while the pedal rose {:.0} dBFS", db(one), db(two));
    assert!(one < 1e-3 && two < 1e-3);
}

/// Latch needs a way out that a hand can find: the pad that started the pattern stops it.
#[test]
fn the_same_pad_stops_a_latched_pattern() {
    let mut r = rig(3.0, 2.0);
    r.set(&[("tail", 0.0)]);
    let y = play(&mut r, 4.0, &[on(0, 48, 0.8), off(4_000, 48), on(96_000, 48, 0.8), off(100_000, 48)]);
    let (runs, rests) = (rms(&y[48_000..96_000]), rms(&y[120_000..]));
    // A new chord that begins with the old pad is a chord, not a stop.
    let mut r = rig(3.0, 2.0);
    r.set(&[("tail", 0.0)]);
    let y = play(&mut r, 4.0, &[on(0, 48, 0.8), off(4_000, 48), on(96_000, 48, 0.8), on(97_000, 55, 0.8), off(110_000, 48), off(110_000, 55)]);
    let line = |hz: f32| db(goertzel(&y[144_000..], hz, SR));
    println!("latched {:.0} dBFS, after a second tap {:.0} dBFS; the chord's two notes at {:.0} and {:.0} dB", db(runs), db(rests), line(130.81), line(196.0));
    assert!(runs > 0.01 && rests < 1e-3 && line(130.81) > -55.0 && line(196.0) > -55.0);
}

/// With the song stopped there is no place to be in, so a pattern begins at its beginning.
#[test]
fn a_stopped_song_starts_patterns_at_step_one() {
    let mut rig = rig(3.0, 1.0);
    rig.transport.playing = false;
    let z = vec![0.0; 14_321];
    rig.run(&z, &z, None, &[]);
    rig.run(&z[..64], &z[..64], None, &[on(10, 48, 0.8)]);
    let first = rig.shared.viz.get(0);
    rig.run(&z[..6_000], &z[..6_000], None, &[]);
    let second = rig.shared.viz.get(0);
    println!("stopped song: the key starts step {first}, a sixteenth later step {second}");
    assert!(first == 0.0 && second == 1.0);
}

/// Holding a pad is how a pattern is played, so the weight of a resting finger and the bump of a
/// strike must not punch anything in.
#[test]
fn a_resting_finger_does_not_punch() {
    for (k, name) in ["Stutter", "Dive", "Half speed", "Crush"].iter().enumerate() {
        let run = |ev: &[Timed]| {
            let mut rig = rig(3.0, 1.0);
            rig.set(&[("press_to", k as f32)]);
            play(&mut rig, 1.5, &[&[on(0, 48, 0.9)], ev].concat())
        };
        let plain = run(&[]);
        let differs = |y: Vec<f32>| db(rms(&y.iter().zip(&plain).map(|(a, b)| a - b).collect::<Vec<_>>()) / rms(&plain));
        let rest = differs(run(&[press(1_000, 48, 0.25)]));
        let bump = differs(run(&[press(100, 48, 0.9), press(2_400, 48, 0.6), press(4_300, 48, 0.2)]));
        let full = differs(run(&[press(20_000, 48, 1.0)]));
        println!("{name}: a resting finger changes {rest:.0} dB, a hard strike {bump:.0} dB, a full press {full:.0} dB");
        assert!(rest < -80.0 && bump < -80.0 && full > -12.0);
    }
}

/// With Swell the finger is already down when a step starts, so the step must not fade in again.
#[test]
fn swelled_steps_keep_their_attack() {
    let front = |to: f32| {
        let mut rig = rig(3.0, 1.0);
        rig.set(&[("press_to", to), ("press", 0.8), ("tail", 0.2)]);
        pattern(&mut rig, [0.4; 16]);
        let y = play(&mut rig, 2.0, &[on(0, 60, 0.9), press(4_000, 60, 1.0)]);
        (8..15).map(|k| rms(&y[k * STEP..k * STEP + 192]) / rms(&y[k * STEP + 960..k * STEP + 1_920])).sum::<f32>() / 7.0
    };
    // Against the same pattern with the pressure effect switched off.
    let (swell, plain) = (front(4.0), {
        let mut rig = rig(3.0, 1.0);
        rig.set(&[("press", 0.0), ("tail", 0.2)]);
        pattern(&mut rig, [0.4; 16]);
        let y = play(&mut rig, 2.0, &[on(0, 60, 0.9), press(4_000, 60, 1.0)]);
        (8..15).map(|k| rms(&y[k * STEP..k * STEP + 192]) / rms(&y[k * STEP + 960..k * STEP + 1_920])).sum::<f32>() / 7.0
    });
    println!("first 4 ms of a step against its body: plain {:.1} dB, swelled {:.1} dB", db(plain), db(swell));
    assert!((db(plain) - db(swell)).abs() < 1.0);
}

/// Movement may change the engine while notes ring. The old sound must not be cut off with a click.
#[test]
fn changing_the_engine_does_not_click() {
    let run = |a: f32, b: f32| {
        let mut rig = rig(a, 1.0);
        rig.set(&[("tail", 1.0), ("tone", 0.0), ("shape", 0.0)]);
        pattern(&mut rig, std::array::from_fn(|k| if k % 4 == 0 { 1.0 } else { 0.0 }));
        let mut y = play(&mut rig, 0.45, &[on(0, 45, 0.9)]);
        rig.shared.store_plain(rig.shared.index_of("engine").unwrap(), b);
        y.extend(play(&mut rig, 0.5, &[]));
        y
    };
    let mut worst = (0.0f32, String::new());
    for (a, b) in [(4.0, 6.0), (6.0, 4.0), (1.0, 4.0), (5.0, 6.0), (4.0, 1.0)] {
        // The new note's own first step is allowed; the end of the old one is not.
        let own = step(&run(a, a)[23_000..]).max(step(&run(b, b)[23_000..]));
        let r = step(&run(a, b)[23_000..]) / own;
        if r > worst.0 {
            worst = (r, format!("{a} to {b}"));
        }
    }
    println!("engine change on ringing notes: largest step {:.1} times the plain sounds' ({})", worst.0, worst.1);
    assert!(worst.0 < 1.15);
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

/// A constant offset is inaudible, but it eats headroom and clicks when it goes. The short loops of a
/// stutter and the resonance of a dive must not leave one behind.
#[test]
fn a_punch_leaves_no_offset() {
    for (engine, name) in [(0.0, "Squelch"), (6.0, "Fold")] {
        for (to, punch) in [(0.0, "Stutter"), (1.0, "Dive"), (4.0, "Swell")] {
            let mut rig = rig(engine, 0.0);
            rig.set(&[("tone", 0.35), ("shape", 0.5), ("tail", 0.6), ("press_to", to), ("press", 1.0)]);
            let off = db(pressed(&mut rig, false).offset);
            println!("{name}, {punch} pressed down: offset {off:.0} dB against the sound");
            assert!(off < -26.0, "{name} {punch}");
        }
    }
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
#[test]
fn a_taken_voice_keeps_its_new_note() {
    const VOICES: u8 = 8;
    let at = |t: f32| (t * SR) as u32;
    let mut worst = (f32::MAX, 0.0f32);
    for step in 0..72 {
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let t = 0.06 + step as f32 * 32.0 / SR;
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("mode", 0.0), ("tail", 0.0), ("space", 0.0)]);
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
