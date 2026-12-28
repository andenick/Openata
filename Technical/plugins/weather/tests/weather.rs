use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz, spectrum};
use ct_test::*;
use ct_weather::PLUGIN;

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
const WIND_ONLY: [(&str, f32); 5] = [("rain", 0.0), ("space", 0.0), ("gusts", 0.0), ("wind", 0.8), ("splash", 0.0)];

#[test]
fn levels() {
    for name in ["", "wind", "rain"] {
        let mut line = format!("{name:>5}");
        for key in [36, 48, 60, 72, 84] {
            let mut r = rig(&[]);
            match name {
                "wind" => { r.set(&[("rain", 0.0)]); }
                "rain" => { r.set(&[("wind", 0.0)]); }
                _ => {}
            }
            let y = r.note(key, 0.8, 3.0, 3.0);
            line += &format!("  {key}: {:.1}/{:.1}", db(both(&y)), db(rms(&y.0[48_000..])));
        }
        println!("{line} dBFS peak/rms");
    }
    let mut ev: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 1.0)).collect();
    let plain = db(both(&play(&mut rig(&[]), 3.0, &ev)));
    ev.push(Timed { at: 24_000, note: Note::Pressure { v: 1.0, ch: 0, key: None } });
    let pressed = db(both(&play(&mut rig(&[]), 3.0, &ev)));
    println!("chord at full velocity {plain:.1} dBFS, pressed hard {pressed:.1} dBFS");
    assert!(plain < -1.0 && pressed < 3.0);
}

/// Rain is made of single hits, so the sum may be uneven, but no hit may be a bang. Every surface,
/// a downpour and a storm at once, four pads pressed to the bottom.
#[test]
fn storms_stay_in_the_room() {
    let mut worst = (0.0f32, String::new());
    for (k, name) in ["Water", "Glass", "Tin", "Wood", "Leaves", "Embers"].iter().enumerate() {
        for (density, colour) in [(4.0, 0.5), (40.0, 1.0), (150.0, 0.8)] {
            let mut r = rig(&[("surface", k as f32), ("density", density), ("colour", colour), ("rain", 1.0), ("wind", 0.0), ("ring", 600.0), ("press", 1.0)]);
            let mut ev: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 1.0)).collect();
            ev.extend([48, 55, 60, 64].map(|k| press(9_600, k, 1.0)));
            let y = play(&mut r, 4.0, &ev);
            let (top, level) = (both(&y), rms(&y.0[24_000..]));
            println!("{name:>7} at {density:>3} drops, colour {colour}: peak {:+.1} dBFS, {:.1} dB above its level", db(top), db(top / level));
            if top > worst.0 {
                worst = (top, format!("{name} at {density}"));
            }
        }
    }
    let mut r = rig(&[("wind", 1.0), ("gusts", 1.0), ("gust_speed", 3.0), ("focus", 0.2), ("rain", 0.0), ("press", 1.0)]);
    let mut ev: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 1.0)).collect();
    ev.extend([48, 55, 60, 64].map(|k| press(9_600, k, 1.0)));
    let gale = db(both(&play(&mut r, 6.0, &ev)));
    println!("loudest rain under four pressed pads {:+.1} dBFS ({}), a full gale {gale:+.1}", db(worst.0), worst.1);
    assert!(db(worst.0) < 5.0 && gale < 5.0);
}

/// Focus: from a band two octaves wide to a whistle, at the same loudness.
#[test]
fn focus_narrows_without_changing_level() {
    let mut levels = vec![];
    for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let mut r = rig(&WIND_ONLY);
        r.set(&[("focus", f), ("colour", 0.0), ("width", 0.0)]);
        let y = r.note(69, 1.0, 6.0, 6.0).0;
        let x = &y[48_000..];
        let near = db(band(x, 415.0, 466.0) / band(x, 20.0, 20_000.0));
        levels.push(db(rms(x)));
        println!("focus {f}: {near:.1} dB of it within a semitone of A, level {:.1} dB", levels[levels.len() - 1]);
        if f == 1.0 {
            let off = cents(partial_hz(x, 440.0, 1.0, SR), 440.0);
            println!("whistle is {off:+.2} cents off");
            assert!(near > -1.0 && off.abs() < 5.0);
        }
    }
    let spread = levels.iter().fold(-99.0f32, |a, b| a.max(*b)) - levels.iter().fold(99.0f32, |a, b| a.min(*b));
    println!("level moves {spread:.1} dB over the whole range");
    assert!(spread < 4.0);
}

/// The shower keeps the rate on the knob, and each drop is a real event.
#[test]
fn drops_fall_as_often_as_asked() {
    for want in [3.0, 12.0, 60.0] {
        let mut r = rig(&[("wind", 0.0), ("gusts", 0.0), ("splash", 0.0), ("density", want), ("attack", 3.0)]);
        let z = vec![0.0; 4_800];
        r.run(&z, &z, None, &[on(0, 60, 1.0)]);
        let mut sum = 0.0;
        for k in 0..240 {
            r.run(&z, &z, None, &[]);
            if k >= 40 {
                sum += r.shared.viz.get(1);
            }
        }
        let got = sum / 200.0;
        println!("{want} drops per second asked, {got:.1} counted over 20 s");
        assert!((got / want - 1.0).abs() < 0.2);
    }
}

#[test]
fn the_first_drop_lands_on_the_note() {
    let mut worst = 0.0f32;
    for key in [40, 57, 72, 84] {
        let y = rig(&[("wind", 0.0), ("density", 0.3), ("surface", 1.0), ("ring", 9_000.0), ("drop_octave", 0.0), ("space", 0.0), ("splash", 0.0)]).note(key, 1.0, 1.0, 1.0).0;
        let want = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        worst = worst.max(cents(partial_hz(&y[4_800..], want, 0.8, SR), want).abs());
    }
    println!("glass drops are within {worst:.2} cents");
    assert!(worst < 1.0);
}

#[test]
fn touch_changes_timbre() {
    let air = |x: &[f32]| db(band(x, 330.0, 15_000.0) / band(x, 60.0, 15_000.0));
    let set = [("gusts", 0.0), ("rain", 0.0)];
    let at = |v: f32| air(&rig(&set).note(48, v, 3.0, 3.0).0[12_000..]);
    let (soft, hard) = (at(0.3), at(1.0));
    let y = play(&mut rig(&set), 6.0, &[on(0, 48, 0.7), press(144_000, 48, 1.0)]).0;
    let (rest, pressed) = (&y[24_000..144_000], &y[156_000..]);
    let louder = db(rms(pressed)) - db(rms(rest));
    println!("share of the wind above the third harmonic: velocity 0.3 to 1 {soft:.1} to {hard:.1} dB; pressing {:.1} to {:.1} dB, {louder:+.1} dB louder", air(rest), air(pressed));
    assert!(hard > soft + 5.0 && air(pressed) > air(rest) + 5.0 && louder < 10.0);
}

#[test]
fn pressure_is_per_note_and_smooth() {
    let set = [("press_to", 1.0), ("press", 1.0), ("space", 0.0), ("rain", 0.0), ("focus", 1.0), ("gusts", 0.0), ("colour", 0.0)];
    let mut ev = vec![on(0, 48, 1.0), on(0, 66, 1.0), press(10, 66, 0.5)];
    ev.extend((0..40).map(|k| press(48_000 + k * 600, 48, (k + 1) as f32 / 40.0)));
    let y = play(&mut rig(&set), 3.0, &ev).0;
    let left_alone = play(&mut rig(&set), 3.0, &ev[..3]).0;
    let tone = |x: &[f32], hz: f32| db(band(&x[96_000..], hz * 0.97, hz * 1.03));
    let own = tone(&y, 130.8) - tone(&left_alone, 130.8);
    let other = tone(&y, 370.0) - tone(&left_alone, 370.0);
    let still = play(&mut rig(&set), 3.0, &[on(0, 48, 1.0), press(10, 48, 1.0)]).0;
    let one: Vec<Timed> = ev.iter().copied().filter(|t| !matches!(t.note, Note::On { key: 66, .. } | Note::Pressure { key: Some(66), .. })).collect();
    let ratio = step(&play(&mut rig(&set), 3.0, &one).0) / step(&still);
    println!("pressed note {own:+.1} dB, the other {other:+.2} dB; largest step in the sweep {ratio:.2} times that of the note held");
    assert!(own > 25.0 && other.abs() < 0.1 && ratio < 1.2);
}

#[test]
fn bend_and_theft() {
    let set = [("focus", 1.0), ("rain", 0.0), ("space", 0.0), ("gusts", 0.0), ("colour", 0.0), ("release", 5_000.0)];
    let y = play(&mut rig(&set), 4.0, &[on(0, 57, 1.0), Timed { at: 24_000, note: Note::Bend { semis: 5.0, ch: 0, key: Some(57) } }]).0;
    let want = 220.0 * 2f32.powf(5.0 / 12.0);
    let off = cents(partial_hz(&y[36_000..], want, 1.0, SR), want);
    let mut ev: Vec<Timed> = (0..8).map(|k| on(k * 10, 60 + k as u8, 1.0)).collect();
    let still = play(&mut rig(&set), 1.5, &ev).0;
    ev.push(on(48_000, 70, 1.0));
    let taken = play(&mut rig(&set), 1.5, &ev).0;
    let ratio = step(&taken[47_900..49_000]) / step(&still[24_000..]);
    println!("a bend of 5 semitones is {off:+.1} cents off; largest step when a voice is taken {ratio:.2} times that of the chord");
    assert!(off.abs() < 5.0 && ratio < 1.5);
}
