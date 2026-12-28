use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_test::*;
use ct_tether::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn plain(values: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("room", 0.0), ("wind", 0.0), ("path", 0.0), ("spread", 0.0), ("cutoff", 18_000.0), ("resonance", 0.0), ("sustain", 1.0)]);
    rig.set(values);
    rig
}
fn key_hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

#[test]
fn in_tune_over_five_octaves() {
    let mut worst = 0.0f32;
    for key in (36..=96).step_by(5) {
        // A nearly still string: only the reading speed decides the pitch.
        let y = plain(&[("motion", 0.03), ("path", 0.4)]).note(key, 0.8, 1.2, 1.2).0;
        worst = worst.max(cents(partial_hz(&y[4_800..], key_hz(key), 0.8, SR), key_hz(key)).abs());
    }
    println!(" load worst tuning error {worst:.2} cents");
    assert!(worst < 3.0);
}

/// Level of the fundamental in windows of 20 ms.
fn first(y: &[f32], hz: f32) -> Vec<f32> {
    y.chunks_exact(960).map(|w| goertzel(w, hz, SR)).collect()
}

#[test]
fn motion_and_settle_are_true() {
    let calm = [("rest", 0.0), ("tension", 0.0), ("stiffness", 0.0), ("hammer", 0.0), ("attack", 1.0), ("velocity", 0.0)];
    let mut rig = plain(&calm);
    rig.set(&[("motion", 1.5), ("settle", 60.0)]);
    let y = first(&rig.note(72, 1.0, 3.0, 3.0).0, key_hz(72));
    // The wave vanishes twice per swing.
    let dips: Vec<usize> = (1..y.len() - 1).filter(|&i| y[i] < y[i - 1] && y[i] <= y[i + 1]).collect();
    let hz = 0.5 * (dips.len() - 1) as f32 / ((dips[dips.len() - 1] - dips[0]) as f32 * 0.02);
    println!(" load Motion 1.5 Hz measured {hz:.2} Hz");
    assert!((hz - 1.5).abs() < 0.06);

    let mut rig = plain(&calm);
    rig.set(&[("motion", 10.0), ("settle", 3.0)]);
    let y = rig.note(72, 1.0, 1.6, 1.6).0;
    let at = |ms: usize| db(rms(&y[ms * 48..(ms + 200) * 48]));
    let got = 60.0 / (at(200) - at(1_200));
    println!(" load Settle 3 s measured {got:.2} s");
    assert!((got - 3.0).abs() < 0.15);
}

#[test]
fn folded_paths_do_not_alias() {
    let mut worst = -200.0f32;
    for kind in 0..4 {
        for key in [73, 91, 103] {
            let y = plain(&[("motion", 0.03), ("path", 1.0), ("path_kind", kind as f32), ("hammer", 1.0), ("rest_level", 1.0), ("tension", 0.0), ("stiffness", 0.0), ("settle", 60.0)]).note(key, 1.0, 1.2, 1.2).0;
            let hz = partial_hz(&y[4_800..], key_hz(key), 0.5, SR);
            // The slow swing itself draws sidebands around each harmonic, which are not aliases.
            worst = worst.max(alias_floor_db(&y[12_000..44_768], hz, SR, 16_000.0));
        }
    }
    println!(" load worst alias floor {worst:.1} dB");
    assert!(worst < -60.0);
}

#[test]
fn pushing_moves_one_note_only() {
    let run = |v: f32| {
        let mut rig = plain(&[("motion", 0.3)]);
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 48, 0.6), on(0, 55, 0.6)];
        ev.extend((0..64).map(|k| press(19_200 + k * 300, 55, v * (k + 1) as f32 / 64.0)));
        rig.run(&z, &z, None, &ev).0
    };
    let (still, pushed) = (run(0.0), run(1.0));
    let level = |y: &[f32], key, k: f32| db(goertzel(&y[60_000..], k * key_hz(key), SR));
    let own = level(&pushed, 55, 5.0) - level(&still, 55, 5.0);
    let other = level(&pushed, 48, 5.0) - level(&still, 48, 5.0);
    let step = |y: &[f32]| y.windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let rough = step(&pushed[19_200..60_000]) / step(&pushed[60_000..]);
    println!(" load 5th harmonic of the pushed note {own:+.1} dB, of the other {other:+.2} dB, roughest step {rough:.2}");
    assert!(own > 6.0 && other.abs() < 0.5 && rough < 1.5);
}

#[test]
fn bend_is_in_tune() {
    let mut rig = plain(&[("motion", 0.03)]);
    let z = vec![0.0; 72_000];
    let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), Timed { at: 4_800, note: Note::Bend { semis: 7.0, ch: 0, key: Some(48) } }]).0;
    let c = cents(partial_hz(&y[24_000..], key_hz(55), 0.8, SR), key_hz(55));
    println!(" load bend of a fifth is off by {c:.2} cents");
    assert!(c.abs() < 1.0);
}

/// Share of what lies between the harmonics, in dB: a still wave has none, a tossed one much.
fn unrest(y: &[f32], hz: f32) -> f32 {
    let x = &y[y.len() - 65_536..];
    let m = ct_dsp::measure::spectrum(x);
    let bin = SR as f64 / x.len() as f64;
    let (mut all, mut off) = (1e-12, 0.0);
    for (i, a) in m.iter().enumerate() {
        let f = i as f64 * bin;
        if (0.5 * hz as f64..12_000.0).contains(&f) {
            all += a * a;
            if (f - (f / hz as f64).round() * hz as f64).abs() > 2.5 {
                off += a * a;
            }
        }
    }
    db((off / all).sqrt() as f32)
}

/// Storm must be felt from the first touch to the last: more restless with every step, and louder.
#[test]
fn storm_grows_with_pressure() {
    for key in [48, 60] {
        let seen: Vec<(f32, f32)> = [0.0, 0.33, 0.67, 1.0]
            .iter()
            .map(|v| {
                let mut rig = plain(&[("press_to", 1.0), ("press", 1.0), ("cutoff", 3_200.0), ("motion", 0.45)]);
                let z = vec![0.0; 144_000];
                let y = rig.run(&z, &z, None, &[on(0, key, 0.8), press(9_600, key, *v)]).0;
                (unrest(&y, key_hz(key)), db(rms(&y[78_464..])))
            })
            .collect();
        println!(" load key {key}: between the harmonics, and level, in dB {seen:.1?}");
        assert!(seen.windows(2).all(|w| w[1].0 > w[0].0 + 0.5 && w[1].1 > w[0].1 + 0.5));
        assert!(seen[3].0 > seen[0].0 + 15.0 && seen[3].1 > seen[0].1 + 4.0 && seen[3].1 < seen[0].1 + 14.0);
    }
}

/// Swell at 80 % still plays on a keyboard without pressure.
#[test]
fn swell_plays_without_pressure() {
    let level = |v: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Played by pressure");
        let z = vec![0.0; 96_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 57, 0.8), press(4_800, 57, v)]).0[48_000..]))
    };
    let (rest, full) = (level(0.0), level(1.0));
    println!(" load without pressure {rest:.1} dB, with all of it {full:.1} dB");
    assert!(rest > -45.0 && (10.0..20.0).contains(&(full - rest)));
}

/// Eight strings take turns, so that no block of 32 samples has to move all of them.
#[test]
fn chords_do_not_work_in_bursts() {
    const N: usize = 750;
    let mut best = [f64::MAX; N];
    for _ in 0..6 {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let ev: Vec<Timed> = (0..8).map(|k| on(0, 40 + 5 * k, 0.8)).collect();
        let mut out = Vec::with_capacity(4_096);
        for (b, best) in best.iter_mut().enumerate() {
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            let t = cpu_seconds();
            rig.engine.process(&mut l, &mut r, None, if b == 0 { &ev } else { &[] }, rig.transport, &mut out);
            *best = best.min(cpu_seconds() - t);
        }
    }
    let mean = best[8..].iter().sum::<f64>() / (N - 8) as f64;
    // The very longest may have been disturbed by another program every time.
    let mut sorted = best[8..].to_vec();
    sorted.sort_by(f64::total_cmp);
    let worst = sorted[sorted.len() - 8];
    println!(" load eight notes, blocks of 32: {:.1} % on average, {:.1} % in the longest", mean * 1.5e5, worst * 1.5e5);
    assert!(worst < 2.0 * mean);
}

/// Any string, from slack to a steel rod in a gale, stays within bounds for ten seconds.
#[test]
fn no_string_runs_away() {
    let mut top = -200.0f32;
    for motion in [0.03, 3.0, 30.0] {
        for tension in [0.0, 1.0] {
            for stiffness in [0.0, 1.0] {
                for (wind, to) in [(1.0, 1.0), (0.0, 1.0), (0.0, 0.0)] {
                    let mut rig = plain(&[("motion", motion), ("tension", tension), ("stiffness", stiffness), ("wind", wind), ("settle", 60.0), ("press_to", to), ("press", 1.0), ("level", -36.0)]);
                    let z = vec![0.0; 240_000];
                    let y = rig.run(&z, &z, None, &[on(0, 48, 1.0), press(4_800, 48, 1.0)]).0;
                    top = top.max(db(peak(&y)) + 36.0);
                }
            }
        }
    }
    println!(" load loudest corner {top:+.1} dBFS before the limiter");
    assert!(top < 12.0);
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
        rig.set(&[("attack", 1.0), ("release", 5.0), ("room", 0.0)]);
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
