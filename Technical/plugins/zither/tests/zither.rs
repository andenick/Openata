use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_test::*;
use ct_zither::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// One dry string without its neighbours.
fn plain(values: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("room", 0.0), ("box", 0.0), ("sympathy", 0.0), ("course", 0.0), ("twang", 0.0)]);
    rig.set(values);
    rig
}
fn key_hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn run(rig: &mut Rig, seconds: f32, ev: &[Timed]) -> Vec<f32> {
    let z = vec![0.0; (seconds * SR) as usize];
    rig.run(&z, &z, None, ev).0
}
/// Level of one tone, in dB, over 0.2 s from `at` seconds.
fn tone(y: &[f32], hz: f32, at: f32) -> f32 {
    let i = (at * SR) as usize;
    db(goertzel(&y[i..i + 9_600], hz, SR))
}

#[test]
fn in_tune_over_five_octaves() {
    let mut worst = 0.0f32;
    for sr in [44_100.0, 96_000.0] {
        for key in (36..=96).step_by(10) {
            let mut rig = Rig::new(&PLUGIN.def, sr);
            rig.set(&[("room", 0.0), ("box", 0.0), ("sympathy", 0.0), ("course", 0.0), ("twang", 0.0)]);
            let y = rig.note(key, 0.8, 1.2, 1.2).0;
            worst = worst.max(cents(partial_hz(&y[(0.1 * sr) as usize..], key_hz(key), 0.8, sr), key_hz(key)).abs());
        }
    }
    println!(" load worst tuning error {worst:.2} cents");
    assert!(worst < 3.0);
}

#[test]
fn decay_and_release_are_true() {
    for (ms, wait) in [(500.0, 0.25), (3_000.0, 1.5), (12_000.0, 3.0)] {
        let y = run(&mut plain(&[("decay", ms), ("tone", 0.4)]), wait + 0.5, &[on(0, 48, 0.8)]);
        let got = 60_000.0 * wait / (tone(&y, key_hz(48), 0.1) - tone(&y, key_hz(48), 0.1 + wait));
        println!(" load Decay {ms} ms measured {got:.0} ms");
        assert!((got / ms - 1.0).abs() < 0.08);
    }
    let y = run(&mut plain(&[("release", 800.0)]), 1.2, &[on(0, 48, 0.8), off(9_600, 48)]);
    let got = 60_000.0 * 0.4 / (tone(&y, key_hz(48), 0.3) - tone(&y, key_hz(48), 0.7));
    println!(" load Release 800 ms measured {got:.0} ms");
    assert!((got / 800.0 - 1.0).abs() < 0.08);
}

#[test]
fn silent_strings_answer_their_scale() {
    // What still rings a second after a short note, for every key of one octave, C major.
    let ring = |key: u8| {
        let mut rig = plain(&[("sympathy", 1.0), ("release", 60.0), ("halo", 8.0)]);
        let y = run(&mut rig, 1.6, &[on(0, key, 0.8), off(12_000, key)]);
        db(rms(&y[60_000..]) / rms(&y[2_400..12_000]))
    };
    let level: Vec<f32> = (60..72).map(ring).collect();
    let mean = |set: &[usize]| set.iter().map(|k| level[*k]).sum::<f32>() / set.len() as f32;
    let (inside, outside) = (mean(&[0, 2, 4, 5, 7, 9, 11]), mean(&[1, 3, 6, 8, 10]));
    let weakest = [0usize, 2, 4, 5, 7, 9, 11].iter().map(|k| level[*k]).fold(0.0, f32::min);
    // The overtones of the silent strings answer too: the third of B is an F sharp. So the gap has a limit.
    println!(" load halo a second later: notes in the scale {inside:.1} dB (weakest {weakest:.1}), outside {outside:.1} dB, each {level:.1?}");
    assert!(inside - outside > 10.0 && inside > -40.0);
}

#[test]
fn pressing_bends_one_note_only() {
    let mut rig = plain(&[("press", 0.5), ("decay", 20_000.0)]);
    let mut ev = vec![on(0, 48, 0.7), on(0, 55, 0.7)];
    ev.extend((0..64).map(|k| press(14_400 + k * 150, 55, (k + 1) as f32 / 64.0)));
    let y = run(&mut rig, 2.0, &ev);
    let end = &y[48_000..];
    let (bent, other) = (cents(partial_hz(end, key_hz(57), 0.6, SR), key_hz(57)), cents(partial_hz(end, key_hz(48), 0.6, SR), key_hz(48)));
    // Clicks show in the second difference: nothing during the bend may be rougher than the pluck's own ringing.
    let step = |y: &[f32]| y.windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let rough = step(&y[14_400..24_000]) / step(&y[9_600..14_400]);
    println!(" load full press at 50 %: {bent:+.2} cents from a whole tone, other note {other:+.2} cents, roughest step {rough:.2}");
    assert!(bent.abs() < 3.0 && other.abs() < 1.0 && rough < 1.3);
}

/// Resting weight must not detune: 15 % pressure stays under a fifth of a semitone.
#[test]
fn light_touch_stays_in_tune() {
    let y = run(&mut plain(&[]), 1.5, &[on(0, 60, 0.7), press(4_800, 60, 0.15)]);
    let c = cents(partial_hz(&y[24_000..], key_hz(60), 0.6, SR), key_hz(60));
    println!(" load 15 % pressure bends {c:.1} cents");
    assert!(c.abs() < 20.0);
}

#[test]
fn bending_does_not_dull_the_string() {
    let ring = |depth: f32| {
        let mut ev = vec![on(0, 57, 0.8)];
        // Vibrato of a semitone each way, six times a second, for a second, and back in tune.
        ev.extend((0..200).map(|k| Timed { at: 9_600 + k * 240, note: Note::Bend { semis: depth * (k as f32 * 0.005 * 6.0 * std::f32::consts::TAU).sin(), ch: 0, key: Some(57) } }));
        ev.push(Timed { at: 57_600, note: Note::Bend { semis: 0.0, ch: 0, key: Some(57) } });
        run(&mut plain(&[("tone", 0.8), ("decay", 12_000.0)]), 1.8, &ev)
    };
    let (still, waved) = (ring(0.0), ring(1.0));
    let mut worst = 0.0f32;
    for k in [1.0, 5.0, 10.0, 15.0] {
        let d = tone(&waved, k * key_hz(57), 1.5) - tone(&still, k * key_hz(57), 1.5);
        println!(" load harmonic {k} after a second of wide vibrato {d:+.1} dB");
        worst = worst.min(d);
    }
    assert!(worst > -4.0);
}

#[test]
fn harder_is_brighter() {
    let share = |v: f32| {
        let y = run(&mut plain(&[]), 0.5, &[on(0, 48, v)]);
        let high: f32 = (8..20).map(|k| goertzel(&y[960..10_560], k as f32 * key_hz(48), SR).powi(2)).sum();
        let low: f32 = (1..4).map(|k| goertzel(&y[960..10_560], k as f32 * key_hz(48), SR).powi(2)).sum();
        (db((high / low).sqrt()), db(peak(&y)))
    };
    let (soft, hard) = (share(0.2), share(1.0));
    println!(" load velocity 0.2 to 1: highs against lows {:+.1} dB, level {:+.1} dB", hard.0 - soft.0, hard.1 - soft.1);
    assert!(hard.0 - soft.0 > 6.0 && hard.1 - soft.1 > 10.0);
}

#[test]
fn buzz_adds_overtones_without_aliases() {
    let play = |buzz: f32, key| run(&mut plain(&[("buzz", buzz), ("tone", 0.3), ("decay", 9_000.0)]), 2.5, &[on(0, key, 0.9)]);
    // The share of the bright harmonics two seconds in, when a plain string has long lost them.
    let high = |y: &[f32]| db((10..30).map(|k| goertzel(&y[96_000..115_200], k as f32 * key_hz(45), SR).powi(2)).sum::<f32>().sqrt() / rms(&y[96_000..115_200]));
    let more = high(&play(1.0, 45)) - high(&play(0.0, 45));
    let y = play(1.0, 84);
    let floor = alias_floor_db(&y[12_000..44_768], partial_hz(&y[12_000..], key_hz(84), 0.6, SR), SR, 16_000.0);
    println!(" load Buzz: harmonics 10 to 30 two seconds in {more:+.1} dB, alias floor at C5 {floor:.1} dB");
    assert!(more > 6.0 && floor < -50.0);
}

/// Everything that adds energy at once: long strings, full sympathy, bow, tremolo and shimmer.
#[test]
fn nothing_runs_away() {
    let mut top = -200.0f32;
    for to in [1.0, 2.0, 4.0] {
        for tone in [0.0, 1.0] {
            {
                let scale = 8.0;
                let mut rig = Rig::new(&PLUGIN.def, SR);
                rig.set(&[("level", -36.0), ("decay", 30_000.0), ("release", 30_000.0), ("halo", 30.0), ("sympathy", 1.0), ("tone", tone), ("scale", scale), ("press_to", to), ("press", 1.0), ("buzz", 1.0), ("box", 1.0), ("room", 1.0)]);
                let mut ev: Vec<Timed> = [36, 43, 48, 55].iter().flat_map(|k| [on(0, *k, 1.0), press(480, *k, 1.0)]).collect();
                ev.sort_by_key(|e| e.at);
                let y = run(&mut rig, 6.0, &ev);
                let (mid, end) = (peak(&y[144_000..192_000]), peak(&y[240_000..]));
                println!(" load to {to} tone {tone} scale {scale}: {:+.1} then {:+.1} dBFS", db(mid) + 36.0, db(end) + 36.0);
                assert!(end < 1.5 * mid + 1e-4);
                top = top.max(db(peak(&y)) + 36.0);
            }
        }
    }
    println!(" load loudest corner {top:+.1} dBFS before the limiter");
    assert!(top < 18.0);
}

#[test]
fn swell_speaks_quickly_and_in_tune() {
    for key in [36u8, 60, 84] {
        let mut ev = vec![on(0, key, 0.5)];
        ev.extend((0..20).map(|k| press(480 + k * 120, key, 0.7 * (k + 1) as f32 / 20.0)));
        let y = run(&mut plain(&[("press_to", 4.0), ("press", 0.75)]), 3.0, &ev);
        let c = cents(partial_hz(&y[96_000..], key_hz(key), 0.8, SR), key_hz(key));
        let end = rms(&y[96_000..]);
        let at = (0..60).find(|k| rms(&y[k * 1_200..(k + 1) * 1_200]) > 0.7 * end).unwrap_or(99) as f32 * 25.0;
        println!(" load bowed key {key}: {c:+.2} cents, {:.1} dB, there after {at} ms", db(end));
        assert!(c.abs() < 5.0 && at < 900.0);
    }
}

#[test]
fn strumming_rings_the_strings() {
    let play = |slide: f32| {
        let mut rig = plain(&[("slide_to", 1.0), ("slide", 1.0), ("sympathy", 0.0), ("release", 30.0)]);
        let mut ev = vec![on(0, 60, 0.3), Timed { at: 0, note: Note::Timbre { v: 0.0, ch: 0, key: Some(60) } }];
        ev.extend((0..100).map(|k| Timed { at: 9_600 + k * 200, note: Note::Timbre { v: slide * k as f32 / 100.0, ch: 0, key: Some(60) } }));
        ev.push(off(30_000, 60));
        db(rms(&run(&mut rig, 1.2, &ev)[36_000..]))
    };
    let (still, strum) = (play(0.0), play(1.0));
    println!(" load strum over the strings {strum:.1} dB, resting finger {still:.1} dB");
    assert!(strum > still + 30.0);
}

/// Not a check: a table of level and colour for every preset, for tuning by eye.
#[test]
#[ignore = "prints a survey"]
fn survey() {
    let centroid = |x: &[f32]| {
        let s = ct_dsp::measure::spectrum(&x[..8192]);
        let (a, b) = s.iter().enumerate().fold((0.0, 1e-12), |(a, b), (i, m)| (a + i as f64 * m, b + m));
        a / b * SR as f64 / 8192.0
    };
    let mut names = vec!["default"];
    names.extend(PLUGIN.def.presets.iter().map(|p| p.name));
    for name in names {
        let make = || {
            let mut r = Rig::new(&PLUGIN.def, SR);
            if name != "default" {
                r.preset(name);
            }
            r
        };
        print!(" load {name:<18}");
        for key in [36, 48, 60, 72, 84] {
            let y = make().note(key, 0.8, 1.0, 1.5).0;
            print!(" {:>4.0}/{:<4.0}", db(peak(&y)), centroid(&y));
        }
        let z = vec![0.0; 72_000];
        let chord: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 0.8)).collect();
        let y = make().run(&z, &z, None, &chord).0;
        print!(" chord {:>4.0}", db(peak(&y)));
        for v in [0.2, 0.5, 1.0] {
            let y = make().note(60, v, 1.0, 1.0).0;
            print!(" v{v} {:.0}/{:.0}", db(peak(&y)), centroid(&y));
        }
        let mut ev = vec![on(0, 60, 0.8)];
        ev.extend((0..50).map(|k| Timed { at: 24_000 + k * 240, note: Note::Pressure { v: (k + 1) as f32 / 50.0, ch: 0, key: Some(60) } }));
        let y = make().run(&z, &z, None, &ev).0;
        println!(" press {:.0} to {:.0} dB c{:.0}", db(rms(&y[18_000..24_000])), db(rms(&y[60_000..])), centroid(&y[60_000..]));
    }
}
