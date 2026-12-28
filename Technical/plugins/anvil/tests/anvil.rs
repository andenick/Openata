use ct_anvil::PLUGIN;
use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn plain(values: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("room", 0.0), ("box", 0.0), ("grit", 0.0), ("string", 0.0), ("release", 30_000.0)]);
    rig.set(values);
    rig
}
fn key_hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// Pitch error in cents after the attack.
fn off_by(y: &[f32], hz: f32) -> f32 {
    cents(partial_hz(y, hz, 0.8, SR), hz)
}

#[test]
fn every_body_is_in_tune_over_five_octaves() {
    let mut worst = [0.0f32; 3];
    for key in [36, 48, 60, 72, 84, 96] {
        for shape in [0.0, 0.12, 0.25, 0.5, 0.75, 1.0] {
            let struck = plain(&[("shape", shape), ("decay", 6000.0)]).note(key, 0.8, 1.5, 1.5).0;
            worst[0] = worst[0].max(off_by(&struck[12_000..], key_hz(key)).abs());
            let bowed = plain(&[("shape", shape), ("strike", -40.0), ("bow", 0.6)]).note(key, 0.8, 1.5, 1.5).0;
            let c = off_by(&bowed[24_000..], key_hz(key));
            if c.abs() > 1.5 {
                println!(" load bowed key {key} shape {shape}: {c:+.2} cents");
            }
            worst[1] = worst[1].max(c.abs());
        }
        let string = plain(&[("shape", 0.0), ("string", 1.0), ("decay", 6000.0)]).note(key, 0.8, 1.5, 1.5).0;
        worst[2] = worst[2].max(off_by(&string[12_000..], key_hz(key)).abs());
    }
    println!(" load worst error in cents: struck {:.2}, bowed {:.2}, string {:.2}", worst[0], worst[1], worst[2]);
    assert!(worst.iter().all(|c| *c < 3.0));
}

#[test]
fn decay_and_release_last_as_long_as_they_say() {
    for ms in [500.0, 2000.0, 8000.0] {
        // One mode only, so that the slope is that of the lowest partial.
        let y = plain(&[("decay", ms), ("hardness", 0.0), ("position", 0.5)]).note(48, 1.0, 1.4, 1.4).0;
        let span = (ms * 0.25).min(500.0);
        let at = |t: f32| db(rms(&y[(t * 48.0) as usize..((t + 60.0) * 48.0) as usize]));
        let got = 60.0 * span / (at(200.0) - at(200.0 + span));
        println!(" load decay {ms} ms measured {got:.0}");
        assert!((got / ms - 1.0).abs() < 0.05);
    }
    let y = plain(&[("decay", 20_000.0), ("release", 600.0), ("hardness", 0.0)]).note(48, 1.0, 0.5, 1.2).0;
    let at = |ms: usize| db(rms(&y[ms * 48..(ms + 60) * 48]));
    let got = 60.0 * 200.0 / (at(560) - at(760));
    println!(" load release 600 ms measured {got:.0}");
    assert!((got / 600.0 - 1.0).abs() < 0.05);
}

/// Share of the sound above three times the note, in dB.
fn edge(y: &[f32], hz: f32) -> f32 {
    let mut f = ct_dsp::filter::Biquad::new();
    f.prepare(SR);
    f.set(ct_dsp::filter::BiquadCoeffs::highpass(SR, 3.0 * hz, 0.707));
    let high: Vec<f32> = y.iter().map(|x| f.tick(*x)).collect();
    db(rms(&high)) - db(rms(y))
}

#[test]
fn playing_harder_is_brighter() {
    let at = |v: f32| {
        let y = Rig::new(&PLUGIN.def, SR).note(48, v, 0.2, 0.2).0;
        (edge(&y, 130.8), db(peak(&y)))
    };
    let (soft, hard) = (at(0.2), at(1.0));
    println!(" load velocity 0.2 to 1: highs {:+.1} dB relative to the whole, level {:+.1} dB", hard.0 - soft.0, hard.1 - soft.1);
    assert!(hard.0 - soft.0 > 6.0 && hard.1 - soft.1 > 10.0);
}

fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

/// Two notes held, one pressed: that one sings, the other keeps dying away.
#[test]
fn pressure_bows_only_the_pressed_note() {
    let run = |v: f32| {
        let mut rig = plain(&[("decay", 6000.0), ("shape", 0.25)]);
        let z = vec![0.0; 144_000];
        let mut ev = vec![on(0, 48, 0.8), on(0, 55, 0.8)];
        ev.extend((0..64).map(|k| press(24_000 + k * 300, 55, v * k as f32 / 63.0)));
        rig.run(&z, &z, None, &ev).0
    };
    let (still, sung) = (run(0.0), run(1.0));
    let level = |y: &[f32], key| db(ct_dsp::measure::goertzel(&y[96_000..], key_hz(key), SR));
    let (own, other) = (level(&sung, 55) - level(&still, 55), level(&sung, 48) - level(&still, 48));
    let step = |y: &[f32]| y[24_000..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let steady = sung[96_000..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    println!(" load pressed note {own:+.1} dB, other note {other:+.2} dB, roughest step {:.2} times the steady tone", step(&sung) / steady);
    assert!(own > 20.0 && other.abs() < 0.5 && step(&sung) < 1.5 * steady);
}

#[test]
fn bow_holds_its_level() {
    for shape in [0.0, 0.25, 1.0] {
        let y = plain(&[("shape", shape), ("strike", -40.0), ("bow", 0.5), ("decay", 3000.0)]).note(55, 0.8, 9.0, 9.0).0;
        let at = |s: usize| db(rms(&y[s * 48_000..(s + 1) * 48_000]));
        println!(" load shape {shape}: level each second {:.1?}", (0..9).map(at).collect::<Vec<_>>());
        let speaks = (0..180).find(|k| db(rms(&y[k * 2_400..k * 2_400 + 2_400])) > at(8) - 6.0).unwrap_or(180) * 50;
        println!(" load speaks after {speaks} ms");
        assert!((at(2) - at(8)).abs() < 1.5 && at(8) > -40.0 && speaks < 700);
    }
}

#[test]
fn per_note_bend_is_in_tune() {
    for string in [0.0, 1.0] {
        let mut rig = plain(&[("decay", 8000.0), ("string", string)]);
        let z = vec![0.0; 96_000];
        let y = rig.run(&z, &z, None, &[on(0, 48, 0.8), Timed { at: 4_800, note: Note::Bend { semis: 7.0, ch: 0, key: Some(48) } }]).0;
        let c = off_by(&y[24_000..], key_hz(55));
        println!(" load bend of a fifth is off by {c:.2} cents with string {string}");
        assert!(c.abs() < 3.0);
    }
}

/// The hottest settings on every body and key stay bounded. Level at -36 dB keeps the output limiter
/// out of it.
#[test]
fn nothing_runs_away() {
    let mut top = 0.0f32;
    for shape in [0.0, 0.3, 0.5, 0.8, 1.0] {
        for key in [12, 40, 70, 100, 124] {
            for string in [0.0, 0.5, 1.0] {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                rig.set(&[("shape", shape), ("string", string), ("bow", 1.0), ("scrape", 1.0), ("hardness", 1.0), ("bright", 1.0), ("decay", 30_000.0), ("press", 1.0), ("room", 0.0), ("strike", 6.0), ("level", -36.0)]);
                let z = vec![0.0; 48_000];
                let y = rig.run(&z, &z, None, &[on(0, key, 1.0), press(4_800, key, 1.0)]).0;
                top = top.max(peak(&y));
            }
        }
    }
    println!(" load loudest corner peaks at {:+.1} dBFS before the limiter", db(top) + 36.0);
    assert!(db(top) + 36.0 < 18.0);
}

/// Share of what lies between the harmonics, in dB: hiss, or a note that is not held.
fn hiss(y: &[f32], hz: f32) -> f32 {
    let x = &y[y.len() - 65_536..];
    let bin = SR as f64 / x.len() as f64;
    let (mut all, mut off) = (1e-12, 0.0);
    for (i, a) in ct_dsp::measure::spectrum(x).iter().enumerate() {
        let f = i as f64 * bin;
        if (0.5 * hz as f64..16_000.0).contains(&f) {
            all += a * a;
            let k = (f / hz as f64).round();
            if (f - k * hz as f64).abs() > 4.0 + 0.006 * k * hz as f64 {
                off += a * a;
            }
        }
    }
    db((off / all).sqrt() as f32)
}

/// The bow holds a note with any amount of String, and in tune.
#[test]
fn bow_holds_a_string() {
    let mut worst = (-200.0f32, 0.0f32);
    for string in [0.0, 0.18, 0.4, 0.6, 0.8, 1.0] {
        let mut row = vec![];
        for key in [36, 60, 84] {
            let y = plain(&[("shape", 0.0), ("string", string), ("strike", -40.0), ("bow", 0.6), ("release", 900.0)]).note(key, 0.8, 2.5, 2.5).0;
            let (h, c) = (hiss(&y, key_hz(key)), off_by(&y[60_000..], key_hz(key)));
            row.push((h, c, db(rms(&y[60_000..]))));
            worst = (worst.0.max(h), worst.1.max(c.abs()));
        }
        println!(" load String {string}: hiss in dB, cents, level in dB {row:.1?}");
        let level = row.iter().map(|r| r.2).sum::<f32>() / 3.0;
        assert!((-28.0..-12.0).contains(&level));
    }
    assert!(worst.0 < -20.0 && worst.1 < 6.0);
}

/// Pressing a struck string, as Press to does by default, keeps it singing.
#[test]
fn pressure_bows_a_struck_string() {
    let run = |v: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Hammered wire");
        let z = vec![0.0; 120_000];
        rig.run(&z, &z, None, &[on(0, 52, 0.8), press(9_600, 52, v)]).0
    };
    let (still, sung) = (run(0.0), run(1.0));
    let (more, h) = (db(rms(&sung[96_000..]) / rms(&still[96_000..])), hiss(&sung, key_hz(52)));
    println!(" load a pressed wire: {more:+.1} dB after 2 s, hiss {h:.1} dB");
    assert!(more > 12.0 && h < -20.0);
}

/// Swell at 80 % still plays on a keyboard without pressure.
#[test]
fn swell_plays_without_pressure() {
    for name in ["Played by pressure", "Only the finger"] {
        let level = |v: f32| {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.preset(name);
            let z = vec![0.0; 144_000];
            db(rms(&rig.run(&z, &z, None, &[on(0, 57, 0.8), press(4_800, 57, v)]).0[96_000..]))
        };
        let (rest, full) = (level(0.0), level(1.0));
        println!(" load {name}: without pressure {rest:.1} dB, with all of it {full:.1} dB");
        assert!(rest > -42.0 && (8.0..24.0).contains(&(full - rest)));
    }
}

/// Four loud notes together are turned down, not bent out of shape.
#[test]
fn loud_chords_stay_clean() {
    let play = |level: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("level", level), ("shape", 1.0), ("hardness", 0.2), ("decay", 9_000.0), ("string", 0.0)]);
        let z = vec![0.0; 48_000];
        rig.run(&z, &z, None, &[on(0, 48, 1.0), on(0, 55, 1.0), on(0, 60, 1.0), on(0, 64, 1.0)]).0
    };
    let (quiet, loud) = (play(-24.0), play(9.0));
    // What is left of the loud chord once the quiet one, at the best level for each 5 ms, is taken out.
    let (mut left, mut all) = (0.0, 1e-12);
    for (a, b) in quiet.chunks(240).zip(loud.chunks(240)) {
        let g = a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>() / a.iter().map(|a| a * a).sum::<f32>().max(1e-12);
        left += a.iter().zip(b).map(|(a, b)| (b - g * a).powi(2)).sum::<f32>();
        all += b.iter().map(|b| b * b).sum::<f32>();
    }
    let bent = db((left / all).sqrt());
    println!(" load a hard chord with Level up: {:+.1} dBFS, {bent:.1} dB of it is distortion", db(peak(&loud)));
    assert!(peak(&loud) < 1.0 && bent < -28.0);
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
        rig.set(&[("release", 30.0), ("room", 0.0)]);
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
