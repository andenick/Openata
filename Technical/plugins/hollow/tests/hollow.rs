use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz, spectrum};
use ct_hollow::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(values);
    r
}
fn play(r: &mut Rig, secs: f32, ev: &[Timed]) -> (Vec<f32>, Vec<f32>) {
    let z = vec![0.0; (secs * SR) as usize];
    r.run(&z, &z, None, ev)
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn both(y: &(Vec<f32>, Vec<f32>)) -> f32 {
    peak(&y.0).max(peak(&y.1))
}
fn band(x: &[f32], lo: f32, hi: f32) -> f32 {
    let bin = SR / x.len() as f32;
    spectrum(x).iter().enumerate().filter(|(i, _)| (lo..hi).contains(&(*i as f32 * bin))).map(|(_, m)| m * m).sum::<f64>().sqrt() as f32
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()))
}

#[test]
fn levels() {
    let mut line = String::new();
    for key in [28, 36, 48, 60, 72] {
        let y = rig(&[]).note(key, 0.8, 4.0, 4.0);
        line += &format!("  {key}: {:.1}/{:.1}", db(both(&y)), db(rms(&y.0[48_000..])));
    }
    println!("{line} dBFS peak/rms");
    let mut ev: Vec<Timed> = [36, 43, 48, 52].iter().map(|k| on(0, *k, 1.0)).collect();
    let plain = db(both(&play(&mut rig(&[]), 4.0, &ev)));
    ev.push(Timed { at: 48_000, note: Note::Pressure { v: 1.0, ch: 0, key: None } });
    let pressed = db(both(&play(&mut rig(&[]), 4.0, &ev)));
    println!("chord at full velocity {plain:.1} dBFS, pressed hard {pressed:.1} dBFS");
    assert!(pressed < 0.0);
}

/// One key, one oscillator, nothing bending it: the pitch is the note. A pair bends without moving it.
#[test]
fn the_note_stays_the_note() {
    let plain = [("drift", 0.0), ("detune", 0.0), ("space", 0.0), ("feedback", 0.0), ("voicing", 0.0), ("shape", 0.0), ("grit", 0.0), ("tone", 16_000.0)];
    let mut worst = 0.0f32;
    for (n, cross) in [(1.0, 0.0), (2.0, 0.3), (6.0, 0.6)] {
        for key in [33, 48, 64] {
            let mut r = rig(&plain);
            r.set(&[("voices", n), ("cross", cross)]);
            let y = r.note(key, 1.0, 3.0, 3.0).0;
            let want = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
            let off = cents(partial_hz(&y[48_000..], want, 0.8, SR), want);
            worst = worst.max(off.abs());
        }
    }
    println!("worst of nine cases {worst:.2} cents");
    assert!(worst < 2.0);
}

/// Cross makes overtones. Grit adds more, and neither is a volume knob.
#[test]
fn cross_and_grit_change_tone_not_level() {
    let at = |id: &str, v: f32| {
        // Alone: with Cross up there are overtones already and Grit adds few of its own.
        let y = rig(&[("drift", 0.0), ("feedback", 0.0), ("space", 0.0), ("tone", 8_000.0), ("cross", 0.0), ("shape", 0.0), (id, v)]).note(40, 1.0, 5.0, 5.0).0;
        let x = &y[48_000..];
        // What can be heard, without a constant part: that one once hid how much Cross took away.
        let heard = band(x, 20.0, 12_000.0);
        (db(heard), db(band(x, 500.0, 12_000.0) / heard))
    };
    for (id, a, b) in [("cross", 0.0, 0.9), ("grit", 0.0, 24.0)] {
        let (lo, hi) = (at(id, a), at(id, b));
        println!("{id} {a} to {b}: level {:+.1} dB, share above 500 Hz {:.1} to {:.1} dB", hi.0 - lo.0, lo.1, hi.1);
        assert!(hi.1 > lo.1 + 6.0 && (hi.0 - lo.0).abs() < 4.0);
    }
}

/// Bent phases reach far up. What folds back shows below a high note, where nothing belongs.
#[test]
fn alias_floor() {
    let y = rig(&[("drift", 0.0), ("detune", 0.0), ("space", 0.0), ("feedback", 0.0), ("voicing", 0.0), ("cross", 0.6), ("tone", 16_000.0), ("grit", 12.0)]).note(88, 1.0, 3.0, 3.0).0;
    let x = &y[48_000..];
    let floor = db(band(x, 60.0, 1_150.0) / band(x, 1_200.0, 20_000.0));
    println!("below a 1.3 kHz note at 60 % Cross and 12 dB of Grit: {floor:.1} dB");
    assert!(floor < -50.0);
}

/// The loop may howl while a note is held. It stays bounded, and it dies when the note does.
#[test]
fn the_loop_sings_and_stops() {
    let mut r = rig(&[("feedback", 1.0), ("space", 0.0), ("release", 300.0), ("press", 1.0)]);
    let y = play(&mut r, 14.0, &[on(0, 40, 1.0), press(4_000, 40, 1.0), off(288_000, 40)]).0;
    let (held, later) = (db(rms(&y[240_000..288_000])), db(rms(&y[624_000..])));
    println!("full feedback: peak {:.1} dBFS, held {held:.1} dB, 7 to 8 s after release {later:.1} dB", db(peak(&y)));
    assert!(peak(&y) < 1.0 && held > -30.0 && later < held - 45.0);
}

#[test]
fn chords_slide_and_hold_latches() {
    let set = [("drift", 0.0), ("detune", 0.0), ("space", 0.0), ("feedback", 0.0), ("voicing", 0.0), ("cross", 0.0), ("shape", 0.0), ("hold", 1.0), ("glide", 600.0)];
    let mut r = rig(&set);
    let y = play(&mut r, 5.0, &[on(0, 57, 1.0), off(4_800, 57), on(96_000, 64, 1.0), off(100_000, 64)]).0;
    let kept = db(rms(&y[80_000..96_000]));
    let half = partial_hz(&y[100_000..104_800], 270.0, 5.0, SR);
    let end = cents(partial_hz(&y[168_000..], 329.63, 1.0, SR), 329.63);
    println!("held without fingers at {kept:.1} dB; on its way at {half:.0} Hz, arrives {end:+.1} cents off");
    assert!(kept > -40.0 && (225.0..325.0).contains(&half) && end.abs() < 5.0);
}

#[test]
fn touch_changes_timbre_and_is_smooth() {
    let air = |x: &[f32]| db(band(x, 400.0, 12_000.0) / band(x, 20.0, 12_000.0));
    let at = |v: f32| air(&rig(&[("drift", 0.0)]).note(40, v, 4.0, 4.0).0[96_000..]);
    let (soft, hard) = (at(0.3), at(1.0));
    let mut ev = vec![on(0, 40, 0.7)];
    let y = play(&mut rig(&[("drift", 0.0)]), 8.0, &[on(0, 40, 0.7), press(192_000, 40, 1.0)]).0;
    let (rest, pressed) = (&y[96_000..192_000], &y[216_000..]);
    let louder = db(rms(pressed)) - db(rms(rest));
    println!("share above 400 Hz: velocity 0.3 to 1 {soft:.1} to {hard:.1} dB; pressing {:.1} to {:.1} dB, {louder:+.1} dB louder", air(rest), air(pressed));
    ev.extend((0..64).map(|k| press(96_000 + k * 400, 40, (k + 1) as f32 / 64.0)));
    let sweep = step(&play(&mut rig(&[]), 4.0, &ev).0[96_000..]);
    let still = step(&play(&mut rig(&[]), 4.0, &[on(0, 40, 0.7), press(10, 40, 1.0)]).0[96_000..]);
    println!("largest step in a pressure sweep {:.2} times that of the note held hard", sweep / still);
    assert!(hard > soft + 5.0 && air(pressed) > air(rest) + 5.0 && louder < 9.0 && sweep / still < 1.3);
}

/// With the oscillators uncoupled, a finger moves its own note only.
#[test]
fn pressure_and_bend_belong_to_a_key() {
    let set = [("press_to", 1.0), ("press", 1.0), ("space", 0.0), ("feedback", 0.0), ("cross", 0.0), ("drift", 0.0), ("detune", 0.0), ("grit", 0.0), ("shape", 0.0), ("voices", 2.0)];
    let ev = [on(0, 48, 1.0), on(0, 66, 1.0), press(10, 66, 0.5), press(48_000, 48, 1.0), Timed { at: 48_000, note: Note::Bend { semis: 2.0, ch: 0, key: Some(66) } }];
    let y = play(&mut rig(&set), 3.0, &ev).0;
    let z = play(&mut rig(&set), 3.0, &ev[..3]).0;
    let tone = |x: &[f32], hz: f32| db(band(&x[72_000..], hz * 0.97, hz * 1.03));
    let own = tone(&y, 130.8) - tone(&z, 130.8);
    let up = 370.0 * 2f32.powf(2.0 / 12.0);
    let other = tone(&y, up) - tone(&z, 370.0);
    let off = cents(partial_hz(&y[72_000..], up, 0.8, SR), 415.305);
    println!("pressed note {own:+.1} dB, the other {other:+.1} dB; its bend is {off:+.2} cents off");
    assert!(own > 20.0 && other.abs() < 1.5 && off.abs() < 2.0);
}

/// Constant part of a sound as a share of the whole.
fn offset(x: &[f32]) -> f32 {
    (x.iter().sum::<f32>() / x.len() as f32).abs() / rms(x)
}

/// Oscillators of the same pitch that bend each other lean to one side, and what goes into the lean
/// is missing from the sound. Cross must leave neither an offset nor a hole.
#[test]
fn cross_leaves_no_offset_and_no_hole() {
    let (mut worst, mut hole) = ((0.0f32, String::new()), (0.0f32, String::new()));
    // Pairs lean most: without the make-up they lose 2.5 dB with Voicing at Fifths.
    let mut pairs = 0.0f32;
    for (voicing, name) in [(0.0, "Unison"), (1.0, "Octaves"), (2.0, "Fifths")] {
        for wiring in [0.0, 1.0, 2.0, 3.0] {
            let at = |cross: f32| {
                let mut r = rig(&[("voicing", voicing), ("wiring", wiring), ("cross", cross), ("drift", 0.0), ("space", 0.0), ("feedback", 0.0), ("tone", 8_000.0), ("grit", 0.0), ("attack", 5.0)]);
                let y = r.note(45, 1.0, 5.0, 5.0).0;
                let x = &y[48_000..];
                (x.chunks_exact(21_600).map(offset).fold(0.0, f32::max), db(band(x, 25.0, 16_000.0)))
            };
            let calm = at(0.0);
            for cross in [0.3, 0.6, 1.0] {
                let v = at(cross);
                let name = format!("{name}, {}, Cross {cross}", ["Ring", "Pairs", "Star", "Web"][wiring as usize]);
                println!("{name}: offset {:.0} dB, level {:+.1} dB", db(v.0), v.1 - calm.1);
                if v.0 > worst.0 {
                    worst = (v.0, name.clone());
                }
                if wiring == 1.0 {
                    pairs = pairs.min(v.1 - calm.1);
                }
                if v.1 - calm.1 < hole.0 {
                    hole = (v.1 - calm.1, name);
                }
            }
        }
    }
    println!("largest offset {:.0} dB under the sound ({}), largest loss {:.1} dB ({}), of Pairs {pairs:.1} dB", db(worst.0), worst.1, hole.0, hole.1);
    assert!(db(worst.0) < -20.0 && hole.0 > -3.0 && pairs > -2.0);
}

/// Once the last tail has gone the room rests too, and the next note is as loud as the first.
#[test]
fn rests_when_it_is_silent() {
    let mut r = rig(&[("release", 50.0), ("attack", 20.0), ("space_decay", 0.4), ("feedback", 0.2), ("drift", 0.0)]);
    let y = play(&mut r, 9.0, &[on(0, 60, 1.0), off(48000, 60), on(384000, 60, 1.0)]).0;
    let (first, gap, again) = (&y[..48000], &y[360000..384000], &y[384000..]);
    let change = db(rms(again)) - db(rms(first));
    // Time for a tenth of a second, the quickest of many.
    let mut time = |ev: &[Timed]| {
        play(&mut r, 3.0, ev);
        (0..20).map(|_| { let t = cpu_seconds(); play(&mut r, 0.1, &[]); cpu_seconds() - t }).fold(f64::MAX, f64::min)
    };
    let (quiet, busy) = (time(&[Timed { at: 0, note: Note::AllOff }]), time(&[on(0, 60, 1.0)]));
    println!("loudest sample of the gap {:.1e}; the next note is {change:+.1} dB louder; silence costs {:.0} % of a note", peak(gap), 100.0 * quiet / busy);
    assert!(gap.iter().all(|v| *v == 0.0) && change.abs() < 3.0 && quiet < 0.3 * busy);
}
