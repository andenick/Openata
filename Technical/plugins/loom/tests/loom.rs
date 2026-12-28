use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz, spectrum};
use ct_loom::PLUGIN;
use ct_loom::waves::{NAMES, WARPS};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
/// One reader, open filter, nothing that moves.
fn bare(extra: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("unison", 1.0), ("space", 0.0), ("motion", 0.0), ("sub", 0.0), ("drive", 0.0), ("cutoff", 18_000.0), ("filter", 1.0), ("resonance", 0.0)]);
    rig.set(&[("filter_env", 0.0), ("env_position", 0.0), ("sustain", 1.0), ("velocity", 0.0), ("key_follow", 0.0)]);
    rig.set(extra);
    rig
}
fn play(rig: &mut Rig, secs: f32, ev: &[Timed]) -> Vec<f32> {
    let z = vec![0.0; (secs * SR) as usize];
    rig.run(&z, &z, None, ev).0
}
/// Centre of the amplitude spectrum in Hz, close to what is heard as brightness.
fn colour(x: &[f32]) -> f32 {
    let x = &x[..32_768.min(x.len())];
    let s = spectrum(x);
    let (mut a, mut b) = (0.0f64, 0.0f64);
    for (k, v) in s.iter().enumerate().skip(1) {
        let p = *v as f64;
        a += p * k as f64;
        b += p;
    }
    (a / b.max(1e-20)) as f32 * SR / ((s.len() - 1) * 2) as f32
}

#[test]
fn tables_are_in_tune_and_even() {
    let mut worst = 0.0f32;
    for (k, name) in NAMES.iter().enumerate() {
        let mut levels = vec![];
        for pos in [0.0, 0.33, 0.66, 1.0] {
            let y = play(&mut bare(&[("table", k as f32), ("position", pos)]), 0.8, &[on(0, 57, 0.8)]);
            levels.push(db(rms(&y[9_600..])));
            // Some places have next to no fundamental: use the strongest low partial.
            let h = (1..=6).max_by(|a, b| goertzel(&y[9_600..], 220.0 * *a as f32, SR).total_cmp(&goertzel(&y[9_600..], 220.0 * *b as f32, SR))).unwrap() as f32;
            worst = worst.max(cents(partial_hz(&y[9_600..], 220.0 * h, 0.3, SR), 220.0 * h).abs());
        }
        let (hi, lo) = levels.iter().fold((-99.0f32, 99.0f32), |a, v| (a.0.max(*v), a.1.min(*v)));
        println!("{name:<9} {levels:.1?} dB");
        assert!(hi - lo < 5.0 && lo > -32.0, "{name}");
    }
    println!("worst tuning {worst:.3} ct");
    assert!(worst < 0.1);
}

#[test]
fn position_moves_every_table() {
    for (k, name) in NAMES.iter().enumerate() {
        let c: Vec<f32> = [0.0, 0.33, 0.66, 1.0].iter().map(|p| colour(&play(&mut bare(&[("table", k as f32), ("position", *p)]), 0.9, &[on(0, 45, 0.8)])[8_000..])).collect();
        println!("{name:<9} spectral centre {c:.0?} Hz");
        let (hi, lo) = c.iter().fold((0.0f32, 9e9f32), |a, v| (a.0.max(*v), a.1.min(*v)));
        assert!(hi > 1.2 * lo, "{name}");
    }
}

#[test]
fn warps_do_not_alias_much() {
    for key in [72, 91] {
        let hz = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let mut line = vec![];
        for (k, name) in WARPS.iter().enumerate() {
            for amount in [0.5, 1.0] {
                let y = play(&mut bare(&[("position", 1.0), ("warp_type", k as f32), ("warp", amount)]), 1.1, &[on(0, key, 0.8)]);
                let floor = alias_floor_db(&y[9_600..], hz, SR, 18_000.0);
                line.push(format!("{name} {floor:.0}"));
                assert!(floor < if k == 0 { -80.0 } else { -45.0 }, "{name} at {amount}: {floor:.0}");
                if k == 0 {
                    break;
                }
            }
        }
        println!("key {key}, half and full warp: {}", line.join(", "));
    }
}

#[test]
fn warp_changes_every_type() {
    let plain = colour(&play(&mut bare(&[("position", 0.2)]), 0.9, &[on(0, 45, 0.8)])[8_000..]);
    for (k, name) in WARPS.iter().enumerate().skip(1) {
        let c = colour(&play(&mut bare(&[("position", 0.2), ("warp_type", k as f32), ("warp", 0.7)]), 0.9, &[on(0, 45, 0.8)])[8_000..]);
        println!("{name}: spectral centre {plain:.0} to {c:.0} Hz");
        assert!(c > 1.1 * plain, "{name}");
    }
}

#[test]
fn unison_is_wide_and_equally_loud() {
    let mut v = vec![];
    for n in [1, 3, 7] {
        let z = vec![0.0; 144_000];
        let mut rig = bare(&[("unison", n as f32), ("position", 0.8), ("spread", 1.0), ("detune", 15.0)]);
        let (l, r) = rig.run(&z, &z, None, &[on(0, 57, 0.8)]);
        let (l, r) = (&l[9_600..], &r[9_600..]);
        let c = l.iter().zip(r).map(|(a, b)| a * b).sum::<f32>() / (rms(l) * rms(r) * l.len() as f32);
        let level = db((rms(l).powi(2) + rms(r).powi(2)).sqrt());
        println!("{n} readers: {level:.1} dB, left against right {c:+.2}, balance {:+.1} dB", db(rms(l) / rms(r)));
        v.push((level, c));
    }
    assert!(v.iter().all(|x| (x.0 - v[0].0).abs() < 3.0) && v[2].1 < 0.6);
}

#[test]
fn filter_slopes_are_what_they_say() {
    for (mode, want) in [(0.0, 24.0), (1.0, 12.0)] {
        let run = |cut: f32| play(&mut bare(&[("position", 1.0), ("filter", mode), ("cutoff", cut)]), 1.2, &[on(0, 45, 0.8)]);
        let (open, shut) = (run(18_000.0), run(300.0));
        let gain = |hz: f32| db(goertzel(&shut[9_600..], hz, SR) / goertzel(&open[9_600..], hz, SR));
        let slope = gain(1760.0) - gain(3520.0);
        println!("filter {want} dB: {slope:.1} dB per octave");
        assert!((slope - want).abs() < 2.5);
    }
}

#[test]
fn a_finger_moves_one_note_only() {
    for (to, name) in [(0.0, "Position"), (1.0, "Warp"), (3.0, "Swell")] {
        let set = [("press_to", to), ("press", if to == 3.0 { 1.0 } else { 0.5 }), ("position", 0.2)];
        let run = |p: f32, other: bool| {
            let mut ev = vec![on(0, 57, 0.8)];
            if other {
                ev.push(on(0, 61, 0.8));
                ev.push(press(24_000, 61, p));
            }
            play(&mut bare(&set), 1.5, &ev)
        };
        let (still, moved) = (run(0.0, true), run(1.0, true));
        let at = |y: &[f32], hz: f32| goertzel(&y[36_000..], hz, SR);
        let own = db((8..20).map(|h| at(&moved, 277.18 * h as f32).powi(2)).sum::<f32>().sqrt() / (8..20).map(|h| at(&still, 277.18 * h as f32).powi(2)).sum::<f32>().sqrt());
        let other = db(at(&moved, 220.0) / at(&still, 220.0));
        println!("{name}: partials 8 to 19 of the pressed note {own:+.1} dB, the other note {other:+.2} dB");
        assert!(own > 5.0 && other.abs() < 0.3);
    }
}

#[test]
fn velocity_changes_the_colour() {
    let run = |v: f32| play(&mut Rig::new(&PLUGIN.def, SR), 1.0, &[on(0, 57, v)]);
    let (soft, hard) = (run(0.25), run(1.0));
    let (a, b) = (colour(&soft), colour(&hard));
    println!("soft {a:.0} Hz, hard {b:.0} Hz, {:+.1} dB", db(rms(&hard) / rms(&soft)));
    assert!(b > 1.25 * a);
}

#[test]
fn levels_leave_room() {
    let one = db(peak(&play(&mut Rig::new(&PLUGIN.def, SR), 1.5, &[on(0, 60, 0.8)])));
    let ev: Vec<Timed> = [41, 48, 55, 60, 64, 67, 72, 76].iter().map(|k| on(0, *k, 1.0)).collect();
    let eight = db(peak(&play(&mut Rig::new(&PLUGIN.def, SR), 1.5, &ev)));
    println!("one note peaks at {one:.1} dBFS, eight at {eight:.1}");
    assert!((-19.0..-8.0).contains(&one) && eight < -0.5);
}

#[test]
fn bend_glide_and_changes_are_clean() {
    let bend = Timed { at: 4_800, note: Note::Bend { semis: -3.0, ch: 0, key: Some(69) } };
    let y = play(&mut bare(&[("position", 0.0)]), 1.0, &[on(0, 69, 0.8), bend]);
    let off = cents(partial_hz(&y[14_000..], 370.0, 0.4, SR), 440.0 * 2f32.powf(-0.25));
    let slope = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    // A ninth note takes a voice from eight, and a pressure sweep goes through the whole table.
    let mut ev: Vec<Timed> = (0..8).map(|k| on(0, 45 + 3 * k, 0.6)).collect();
    ev.push(on(40_000, 71, 0.6));
    let y = play(&mut bare(&[("position", 0.0), ("attack", 20.0)]), 1.2, &ev);
    let steal = slope(&y[39_900..42_000]) / slope(&y[20_000..39_900]);
    let mut ev = vec![on(0, 45, 0.8)];
    ev.extend((1..=127).map(|k| press(12_000 + k * 150, 45, k as f32 / 127.0)));
    let y = play(&mut bare(&[("position", 0.0), ("press", 1.0), ("table", 2.0)]), 1.2, &ev);
    let sweep = slope(&y[12_000..40_000]) / slope(&y[4_000..12_000]).max(slope(&y[44_000..]));
    println!("bend off by {off:+.2} ct; largest step: stealing {steal:.2} times, pressure sweep {sweep:.2} times the held sound's");
    assert!(off.abs() < 0.5 && steal < 1.6 && sweep < 2.0);
}

/// The most a patch can ask for.
#[test]
fn seven_readers_on_eight_voices() {
    let mut rig = bare(&[("unison", 7.0), ("warp_type", 1.0), ("warp", 0.4), ("filter", 0.0), ("space", 0.3)]);
    let ev: Vec<Timed> = (0..8).map(|k| on(0, 45 + 3 * k, 0.6)).collect();
    let mut best = 9.0f64;
    for _ in 0..4 {
        let t = cpu_seconds();
        play(&mut rig, 1.0, &ev);
        best = best.min(cpu_seconds() - t);
    }
    println!("56 warped readers take {:.0} % of a core", best * 100.0);
}

/// Not a test: pictures while playing, for reviewing the drawing.
#[test]
#[ignore = "draws pictures"]
fn look() {
    for (preset, dark) in [("", true), ("Says something", false), ("Hard edge", true), ("Glass harbour", true)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        if !preset.is_empty() {
            rig.preset(preset);
        }
        if preset != "Hard edge" {
            play(&mut rig, 0.4, &[on(0, 45, 0.9), on(0, 57, 0.7), on(0, 64, 0.8), press(3_000, 64, 1.0), press(3_000, 57, 0.4)]);
        }
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        (0..6).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("loom_{}.png", if preset.is_empty() { "default".into() } else { preset.replace(' ', "_") }))).unwrap();
    }
}

#[test]
fn tables_are_quick_to_make() {
    let t = cpu_seconds();
    let names: Vec<&str> = ct_loom::waves::BANKS.iter().map(|b| b.name).collect();
    println!("{} tables ready after {:.0} ms", names.len(), (cpu_seconds() - t) * 1e3);
    assert_eq!(names, NAMES);
}

/// Constant part of a sound as a share of the whole.
fn offset(x: &[f32]) -> f32 {
    (x.iter().sum::<f32>() / x.len() as f32).abs() / rms(x)
}

/// A warped wave no longer spends half its time above zero. The difference is inaudible, but it
/// eats headroom and thumps when it comes and goes, so none of it may reach the output.
#[test]
fn warps_leave_no_offset() {
    let mut worst = (0.0f32, String::new());
    let mut thump = (0.0f32, String::new());
    let mut cases: Vec<(f32, usize, f32, f32)> = vec![(1.0, 0, 0.0, 24.0)];
    for table in [0.0, 1.0, 5.0] {
        for k in 1..WARPS.len() {
            cases.extend([(table, k, 0.4, 0.0), (table, k, 0.8, 0.0), (table, k, 1.0, 6.0)]);
        }
    }
    for (table, k, amount, drive) in cases {
        let name = format!("{} {amount} on {} with {drive} dB of drive", WARPS[k], NAMES[table as usize]);
        let y = play(&mut bare(&[("table", table), ("position", 0.6), ("warp_type", k as f32), ("warp", amount), ("drive", drive)]), 1.1, &[on(0, 45, 0.8)]);
        // Eleven periods in 100 ms at the start, then fifty.
        let (start, held) = (offset(&y[..4_800]), offset(&y[24_000..45_818]));
        if held > worst.0 {
            worst = (held, name.clone());
        }
        if start > thump.0 {
            thump = (start, name);
        }
    }
    println!("largest offset of a held note {:.1} dB under it ({}), in the first 100 ms {:.1} dB ({})", db(worst.0), worst.1, db(thump.0), thump.1);
    assert!(db(worst.0) < -40.0 && db(thump.0) < -18.0);
}

/// Taking the offset out must not take the bass with it.
#[test]
fn the_lowest_string_keeps_its_weight() {
    // The first wave of Stairs is almost a sine.
    let at = |key: u8, hz: f32| db(goertzel(&play(&mut bare(&[("table", 4.0), ("position", 0.0), ("filter", 1.0)]), 2.0, &[on(0, key, 0.8)])[48_000..], hz, SR));
    let (low, mid) = (at(28, 41.203), at(64, 329.63));
    println!("41 Hz against 330 Hz: {:+.2} dB", low - mid);
    assert!((low - mid).abs() < 0.3);
}

/// Once the last tail has gone, nothing is computed any more, and the next note is as loud as the first.
#[test]
fn rests_when_it_is_silent() {
    let mut r = Rig::new(&PLUGIN.def, SR);
    let y = play(&mut r, 11.0, &[on(0, 60, 1.0), off(48000, 60), on(480000, 60, 1.0)]);
    let (first, gap, again) = (&y[..48000], &y[456000..480000], &y[480000..]);
    let change = db(rms(again)) - db(rms(first));
    println!("loudest sample of the gap {:.1e}; the next note is {change:+.1} dB louder", peak(gap));
    assert!(gap.iter().all(|v| *v == 0.0) && change.abs() < 3.0);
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
        rig.set(&[("attack", 0.5), ("release", 5.0), ("space", 0.0)]);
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
