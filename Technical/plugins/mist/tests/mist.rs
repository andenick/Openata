use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz, spectrum};
use ct_mist::PLUGIN;
use ct_mist::sources::{LEN, RATE, bank};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    let t = std::time::Instant::now();
    ct_mist::sources::bank();
    println!("recordings made in {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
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
const PLAIN: [(&str, f32); 7] = [("space", 0.0), ("detune", 0.0), ("sparkle", 0.0), ("body", 0.0), ("tone", 18_000.0), ("wander", 0.0), ("press", 1.0)];

#[test]
fn levels() {
    for src in 0..6 {
        let mut line = format!("source {src}:");
        for key in [36, 48, 60, 72, 84] {
            let y = rig(&[("source", src as f32)]).note(key, 0.8, 2.0, 2.0);
            line += &format!(" {key}: {:.1}", db(both(&y)));
            assert!((-18.5..-8.0).contains(&db(both(&y))), "{line}");
        }
        println!("{line} dBFS peak");
    }
    let mut ev: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 1.0)).collect();
    let plain = db(both(&play(&mut rig(&[]), 2.0, &ev)));
    ev.push(Timed { at: 24_000, note: Note::Pressure { v: 1.0, ch: 0, key: None } });
    let pressed = db(both(&play(&mut rig(&[]), 2.0, &ev)));
    println!("chord at full velocity {plain:.1} dBFS, pressed hard {pressed:.1} dBFS");
    assert!(pressed < 0.0);
}

/// Glass has pure partials, so its pitch can be measured. Every octave uses another recording.
#[test]
fn plays_in_tune_on_every_key() {
    let mut worst = 0.0f32;
    for key in [30, 41, 47, 48, 59, 66, 77, 88, 100] {
        let mut r = rig(&PLAIN);
        r.set(&[("source", 2.0), ("size", 900.0), ("position", 0.0), ("spray", 0.0), ("reverse", 0.0), ("density", 4.0)]);
        let y = r.note(key, 1.0, 4.0, 4.0).0;
        let want = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let off = cents(partial_hz(&y[48_000..], want, 1.0, SR), want);
        println!("key {key}: {off:+.2}");
        worst = worst.max(off.abs());
    }
    println!("worst of nine keys {worst:.2} cents");
    assert!(worst < 5.0);
}

/// Moving through a recording makes it brighter. (Air goes from noise to whistle instead.)
#[test]
fn position_goes_from_dark_to_bright() {
    for src in 0..5 {
        let at = |p: f32| {
            let mut r = rig(&PLAIN);
            r.set(&[("source", src as f32), ("position", p), ("spray", 0.0)]);
            let y = r.note(48, 1.0, 2.0, 2.0).0;
            db(band(&y[24_000..], 1_500.0, 16_000.0) / band(&y[24_000..], 60.0, 16_000.0))
        };
        let (a, b, c) = (at(0.05), at(0.5), at(0.95));
        println!("source {src}: share above 1.5 kHz {a:.1}, {b:.1}, {c:.1} dB");
        assert!(c > a + 6.0, "source {src}");
    }
}

#[test]
fn density_changes_fullness_more_than_level() {
    let level = |d: f32| db(rms(&rig(&PLAIN).set(&[("density", d), ("spray", 0.6)]).note(60, 1.0, 4.0, 4.0).0[24_000..]));
    let v: Vec<f32> = [5.0, 10.0, 20.0, 40.0, 80.0].map(level).to_vec();
    let (lo, hi) = v.iter().fold((0.0f32, -99.0f32), |a, x| (a.0.min(*x), a.1.max(*x)));
    println!("5 to 80 grains per second: {v:.1?} dB, range {:.1} dB", hi - lo);
    assert!(hi - lo < 4.0);
}

/// Grains on sixteenths start with the song, to the chunk.
#[test]
fn timing_locks_to_the_song() {
    let mut r = rig(&PLAIN);
    r.set(&[("timing", 4.0), ("size", 40.0), ("shape", 1.0), ("attack", 3.0), ("source", 3.0)]);
    let y = play(&mut r, 2.0, &[on(0, 60, 1.0)]).0;
    let mut worst = 0usize;
    for k in 1..15 {
        let a = k * 6_000;
        let before = peak(&y[a - 600..a]);
        let top = peak(&y[a..a + 1_000]);
        let start = (0..1_000).find(|i| y[a + i].abs() > 0.1 * top).unwrap();
        assert!(before < 0.05 * top, "gap before step {k}");
        worst = worst.max(start);
    }
    println!("latest grain speaks {:.2} ms after its step", worst as f32 / 48.0);
    assert!(worst < 96);
}

/// Playing harder and pressing harder open the sound, besides making it louder.
#[test]
fn touch_changes_timbre() {
    let air = |x: &[f32]| db(band(x, 1_500.0, 12_000.0) / band(x, 100.0, 12_000.0));
    let at = |v: f32| air(&rig(&[]).note(48, v, 1.5, 1.5).0[12_000..]);
    let (soft, hard) = (at(0.3), at(1.0));
    let y = play(&mut rig(&[]), 3.0, &[on(0, 48, 0.7), press(72_000, 48, 1.0)]).0;
    let (rest, pressed) = (&y[24_000..72_000], &y[90_000..]);
    let louder = db(rms(pressed)) - db(rms(rest));
    println!("share above 1.5 kHz: velocity 0.3 to 1 {soft:.1} to {hard:.1} dB; pressing {:.1} to {:.1} dB, {louder:+.1} dB louder", air(rest), air(pressed));
    assert!(hard > soft + 5.0 && air(pressed) > air(rest) + 5.0 && louder < 9.0);
}

/// Pressure belongs to one key: the other note of a pair stays as it was.
#[test]
fn pressure_is_per_note_and_smooth() {
    let set = [("press_to", 1.0), ("press", 1.0), ("space", 0.0), ("sparkle", 0.0), ("size", 400.0), ("spray", 0.0), ("wander", 0.0), ("source", 2.0), ("position", 0.0)];
    let mut ev = vec![on(0, 48, 1.0), on(0, 66, 1.0), press(10, 66, 0.5)];
    ev.extend((0..40).map(|k| press(48_000 + k * 600, 48, (k + 1) as f32 / 40.0)));
    let y = play(&mut rig(&set), 3.0, &ev).0;
    let left_alone = play(&mut rig(&set), 3.0, &ev[..3]).0;
    let tone = |x: &[f32], hz: f32| db(band(&x[96_000..128_000], hz * 0.97, hz * 1.03));
    let own = tone(&y, 130.8) - tone(&left_alone, 130.8);
    let other = tone(&y, 370.0) - tone(&left_alone, 370.0);
    println!("pressed note {own:+.1} dB, the other {other:+.2} dB");
    assert!(own > 25.0 && other.abs() < 0.1);
    // The same note held at full pressure sets how steep the wave is by itself.
    let still = play(&mut rig(&set), 3.0, &[on(0, 48, 1.0), press(10, 48, 1.0)]).0;
    let sweep = play(&mut rig(&set), 3.0, &ev.iter().copied().filter(|t| !matches!(t.note, Note::On { key: 66, .. } | Note::Pressure { key: Some(66), .. })).collect::<Vec<_>>()).0;
    let ratio = step(&sweep) / step(&still);
    println!("largest step in the sweep {ratio:.2} times that of the note held");
    assert!(ratio < 1.3);
}

#[test]
fn bend_moves_sounding_grains_in_tune() {
    let mut r = rig(&PLAIN);
    r.set(&[("source", 2.0), ("position", 0.0), ("size", 900.0), ("density", 4.0), ("spray", 0.0), ("reverse", 0.0)]);
    let y = play(&mut r, 3.0, &[on(0, 57, 1.0), Timed { at: 24_000, note: Note::Bend { semis: 3.0, ch: 0, key: Some(57) } }]).0;
    let want = 220.0 * 2f32.powf(3.0 / 12.0);
    let off = cents(partial_hz(&y[26_000..62_000], want, 1.0, SR), want);
    println!("bent by 3 semitones, off by {off:.2} cents, from 40 ms after the bend");
    assert!(off.abs() < 6.0);
}

/// Nine notes on eight voices: the stolen note must fade, not snap.
#[test]
fn stealing_a_voice_does_not_click() {
    let mut set = PLAIN.to_vec();
    set.extend([("source", 2.0), ("position", 0.0), ("release", 5_000.0), ("attack", 60.0)]);
    let mut ev: Vec<Timed> = (0..8).map(|k| on(k * 10, 40 + k as u8, 1.0)).collect();
    let still = play(&mut rig(&set), 1.5, &ev).0;
    ev.push(on(48_000, 50, 1.0));
    let taken = play(&mut rig(&set), 1.5, &ev).0;
    let ratio = step(&taken[47_900..49_000]) / step(&still[24_000..]);
    println!("largest step at the theft {ratio:.2} times that of the chord");
    assert!(ratio < 1.5);
}

/// Whatever lands below the fundamental of a high note is alias or interpolation error.
#[test]
fn high_notes_stay_clean() {
    let mut r = rig(&PLAIN);
    r.set(&[("source", 3.0), ("position", 1.0), ("size", 900.0), ("density", 10.0), ("sparkle", 1.0), ("interval", 1.0)]);
    let y = r.note(80, 1.0, 2.0, 2.0).0;
    let x = &y[24_000..];
    let floor = db(band(x, 30.0, 3_000.0) / band(x, 3_000.0, 20_000.0));
    println!("alias and interpolation below a 3.3 kHz note: {floor:.1} dB");
    assert!(floor < -50.0);
}

/// Loudness of a held pure note wanders far less than a cloud of unrelated grains would (which
/// follows Rayleigh statistics and has a spread of 5.6 dB).
#[test]
fn held_notes_do_not_warble() {
    for (src, name) in [(0, "strings"), (1, "choir"), (2, "glass"), (4, "bells")] {
        let mut r = rig(&[("source", src as f32), ("space", 0.0), ("width", 0.0), ("sparkle", 0.0), ("body", 0.0)]);
        let y = r.note(60, 0.9, 8.0, 8.0).0;
        let v: Vec<f32> = y[24_000..].chunks_exact(2_400).map(|c| db(rms(c))).collect();
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        let spread = (v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / v.len() as f32).sqrt();
        println!("{name}: level spread {spread:.2} dB");
        assert!(spread < 3.0);
    }
}

/// Constant part of a sound as a share of the whole.
fn offset(x: &[f32]) -> f32 {
    (x.iter().sum::<f32>() / x.len() as f32).abs() / rms(x)
}

/// Grains that start at either end of the recording have to play it, not rest on its last sample.
/// The recordings themselves are not equally loud everywhere, so their own level is taken off.
#[test]
fn grains_play_on_at_both_ends() {
    let (mut worst, mut quiet) = ((0.0f32, String::new()), (0.0f32, String::new()));
    for src in [0.0, 2.0, 3.0] {
        for (size, reverse) in [(60.0, 0.0), (250.0, 0.5), (900.0, 1.0)] {
            for key in [31, 48, 67] {
                let at = |p: f32| {
                    let mut r = rig(&PLAIN);
                    r.set(&[("source", src), ("position", p), ("size", size), ("reverse", reverse), ("press", 0.0)]);
                    let y = r.note(key, 1.0, 2.0, 2.0).0;
                    (y[24_000..].chunks_exact(21_600).map(offset).fold(0.0, f32::max), db(rms(&y[24_000..])))
                };
                let (root, rate) = bank().pick(440.0 * 2f32.powf((key as f32 - 69.0) / 12.0));
                let travel = size * 0.001 * RATE * rate;
                let own = |p: f32| {
                    let from = (p * LEN as f32 - travel * 0.5).clamp(0.0, LEN as f32 - travel) as usize;
                    db(rms(&bank().recording(src as usize, root)[from..from + travel as usize]))
                };
                let middle = at(0.5).1 - own(0.5);
                for p in [0.0, 1.0] {
                    let end = at(p);
                    let name = format!("source {src}, key {key}, {size} ms, position {p}");
                    if end.0 > worst.0 {
                        worst = (end.0, name.clone());
                    }
                    let less = end.1 - own(p) - middle;
                    if less < quiet.0 {
                        quiet = (less, name);
                    }
                }
            }
        }
    }
    println!("largest offset at the ends {:.0} dB under the sound ({}); quietest end {:+.1} dB against the middle, for what is recorded there ({})", db(worst.0), worst.1, quiet.0, quiet.1);
    assert!(db(worst.0) < -40.0 && quiet.0 > -6.0);
}

/// Once the last tail has gone the room rests too, and the next note is as loud as the first.
#[test]
fn rests_when_it_is_silent() {
    let mut r = rig(&[("release", 50.0), ("attack", 20.0), ("space_decay", 0.4)]);
    let y = play(&mut r, 7.0, &[on(0, 60, 1.0), off(48000, 60), on(288000, 60, 1.0)]).0;
    let (first, gap, again) = (&y[..48000], &y[264000..288000], &y[288000..]);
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
