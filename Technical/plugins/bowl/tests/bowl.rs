use ct_bowl::PLUGIN;
use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz, spectrum};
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
fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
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
const DRY: [(&str, f32); 2] = [("space", 0.0), ("swirl", 0.0)];

#[test]
fn levels() {
    let mut line = String::new();
    for key in [36, 48, 60, 72, 84, 96] {
        let y = play(&mut rig(&[]), 4.0, &[on(0, key, 0.8)]);
        let z = play(&mut rig(&[]), 4.0, &[on(0, key, 0.8), press(4_800, key, 1.0)]);
        line += &format!("  {key}: {:.1} pressed {:.1}", db(both(&y)), db(both(&z)));
    }
    println!("{line} dBFS peak");
    let mut ev: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 1.0)).collect();
    let plain = db(both(&play(&mut rig(&[]), 4.0, &ev)));
    ev.push(Timed { at: 48_000, note: Note::Pressure { v: 1.0, ch: 0, key: None } });
    let pressed = db(both(&play(&mut rig(&[]), 5.0, &ev)));
    println!("chord at full velocity {plain:.1} dBFS, pressed hard {pressed:.1} dBFS");
    assert!(pressed < 0.0);
}

/// Pressure alone makes the rim sing. Prints how long that takes over the keyboard.
#[test]
fn rubbing_sings_in_tune() {
    let mut worst = 0.0f32;
    for body in 0..6 {
        let mut line = String::new();
        for key in if body == 0 { [40, 52, 64, 76, 88].as_slice() } else { &[46, 76] } {
            let key = *key;
            let mut r = rig(&DRY);
            r.set(&[("bowl", body as f32), ("strike", 0.0), ("rub", 0.0), ("press", 1.0), ("beat", 0.0)]);
            let y = play(&mut r, 3.5, &[on(0, key, 1.0), press(0, key, 0.8)]).0;
            let full = rms(&y[144_000..]);
            let at = (0..400).find(|k| rms(&y[k * 480..k * 480 + 2_400]) > 0.5 * full).unwrap_or(400);
            let off = cents(partial_hz(&y[96_000..], hz(key), 1.0, SR), hz(key));
            worst = worst.max(off.abs());
            let own = db(band(&y[96_000..], hz(key) * 0.97, hz(key) * 1.03) / band(&y[96_000..], 30.0, 20_000.0));
            line += &format!("  {key}: {:.0} dB in {} ms, {off:+.1} ct, note {own:.1} dB", db(full), at * 10);
        }
        println!("{body} {line}");
    }
    println!("worst {worst:.1} cents");
    assert!(worst < 6.0);
}

/// The mallet's way round the rim must not be heard as a wrong note.
#[test]
fn turning_does_not_detune() {
    let mut worst = 0.0f32;
    for (turn, swirl) in [(0.1, 0.0), (0.35, 0.25), (1.5, 0.0), (1.5, 0.25)] {
        let mut line = String::new();
        for (key, force) in [(45, 0.9), (64, 0.25)] {
            let mut r = rig(&DRY);
            r.set(&[("strike", 0.0), ("rub", 0.0), ("press", 1.0), ("beat", 0.0), ("turn", turn), ("swirl", swirl)]);
            let y = play(&mut r, 5.0, &[on(0, key, 1.0), press(0, key, force)]).0;
            let off = cents(partial_hz(&y[96_000..], hz(key), 1.2, SR), hz(key));
            worst = worst.max(off.abs());
            line += &format!("  {key} at {force}: {off:+.1}");
        }
        println!("turn {turn} swirl {swirl} {line} cents");
    }
    assert!(worst < 6.0);
}

/// Third octaves from 100 Hz to 13 kHz of a rim rubbed by a key alone, in dB of the whole.
fn sung(values: &[(&str, f32)], key: u8) -> Vec<f32> {
    let mut r = rig(&DRY);
    r.set(&[("strike", 0.0), ("rub", 0.6), ("build", 100.0), ("beat", 0.3)]);
    r.set(values);
    let y = play(&mut r, 3.0, &[on(0, key, 0.8)]).0;
    let m = spectrum(&y[144_000 - 65_536..]);
    let bin = SR / 65_536.0;
    let sum = |lo: f32, hi: f32| m[(lo / bin) as usize..(hi / bin) as usize].iter().map(|a| a * a).sum::<f64>();
    let all = sum(60.0, 16_000.0);
    (0..21).map(|i| 100.0 * 2f32.powf(i as f32 / 3.0)).map(|f| (db((sum(f, 1.26 * f) / all).sqrt() as f32)).max(-60.0)).collect()
}
fn apart(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>() / a.len() as f32
}

/// Felt leaves a rubbed rim round and pure, wood makes its high tones sing; every step is heard.
#[test]
fn mallet_changes_a_rubbed_rim() {
    for key in [48, 64, 76] {
        let seen: Vec<Vec<f32>> = [0.0, 0.25, 0.5, 0.75, 1.0].iter().map(|m| sung(&[("mallet", *m)], key)).collect();
        let steps: Vec<f32> = seen.windows(2).map(|w| apart(&w[0], &w[1])).collect();
        // Everything from two octaves above the note upwards.
        let high: Vec<f32> = seen.iter().map(|s| s.iter().enumerate().filter(|(i, _)| 100.0 * 2f32.powf(*i as f32 / 3.0) > 2.2 * hz(key)).map(|(_, d)| 10f32.powf(d / 10.0)).sum::<f32>()).map(|p| 0.5 * db(p)).collect();
        println!("key {key}: each step moves a third octave by {steps:.1?} dB; share above the first overtone {high:.0?} dB");
        assert!(steps.iter().all(|s| *s > 1.0) && high.windows(2).all(|w| w[1] > w[0] + 3.0));
    }
}

/// Bronze, crystal, glass, tin, bell and plate can be told apart when they are only rubbed.
#[test]
fn rubbed_materials_differ() {
    let all: Vec<Vec<f32>> = (0..6).map(|b| sung(&[("bowl", b as f32), ("mallet", 0.5)], 60)).collect();
    let mut least = 99.0f32;
    for a in 0..6 {
        let line: Vec<f32> = (0..a).map(|b| apart(&all[a], &all[b])).collect();
        println!("{a} {line:.1?}");
        least = line.iter().fold(least, |m, d| m.min(*d));
    }
    println!("closest two materials are {least:.1} dB apart in a third octave");
    assert!(least > 2.0);
}

/// Four pads struck hard, pressed and slid: loud, but neither over full scale nor off centre.
#[test]
fn heavy_hands_stay_below_full_scale() {
    for (name, values) in [("struck tin", [("bowl", 3.0), ("strike", 1.0), ("mallet", 1.0), ("rub", 0.0)]), ("rubbed plate", [("bowl", 5.0), ("strike", 0.0), ("mallet", 1.0), ("rub", 1.0)]), ("rubbed crystal", [("bowl", 1.0), ("strike", 0.0), ("mallet", 0.0), ("rub", 0.5)])] {
        let mut r = rig(&values);
        r.set(&[("level", -3.0)]);
        let p = pressed(&mut r, true);
        println!("{name}: peak {:+.1} dBFS, offset {:.0} dB", db(p.peak), db(p.offset));
        assert!(p.peak <= 1.0 && p.offset < 0.1);
    }
}

/// Level in dB of short windows, one every 10 ms.
fn track(x: &[f32]) -> Vec<f32> {
    x.windows(1_440).step_by(480).map(|w| db(rms(w))).collect()
}

/// Ring says how long the lowest tone takes to fall by 60 dB.
#[test]
fn ring_is_as_long_as_asked() {
    for want in [2.0, 6.0, 15.0] {
        let mut r = rig(&DRY);
        r.set(&[("rub", 0.0), ("beat", 0.0), ("overtones", 0.0), ("ring", want), ("mallet", 0.0), ("damp", 0.0)]);
        // Over the first 24 dB, long before the voice counts as silent.
        let (from, to) = (30, 30 + (40.0 * want) as usize);
        let y = play(&mut r, 7.0, &[on(0, 60, 1.0), off(4_800, 60)]).0;
        let t = track(&y);
        let got = 0.6 * (to - from) as f32 / (t[from] - t[to]);
        println!("ring of {want} s asked, {got:.2} s measured");
        assert!((got / want - 1.0).abs() < 0.05);
    }
}

/// The two halves of a pair cancel as often as Beat says.
#[test]
fn beats_come_at_the_rate_asked() {
    for want in [0.8, 2.0, 6.0] {
        let mut r = rig(&DRY);
        r.set(&[("rub", 0.0), ("beat", want), ("overtones", 0.0), ("ring", 40.0), ("mallet", 0.0)]);
        let y = play(&mut r, 10.0, &[on(0, 60, 1.0)]).0;
        let t = &track(&y)[50..];
        let dips: Vec<usize> = (3..t.len() - 3).filter(|&i| t[i] < t[i - 1] && t[i] <= t[i + 1] && t[i] < db(rms(&y)) - 8.0).collect();
        let got = 100.0 * (dips.len() - 1) as f32 / (dips[dips.len() - 1] - dips[0]) as f32;
        println!("{want} beats a second asked, {got:.2} measured");
        assert!((got / want - 1.0).abs() < 0.03);
    }
}

/// The mallet leaves and the bowl goes on: no jump in level, then the slow decay of Ring.
#[test]
fn letting_go_lets_it_ring() {
    let mut r = rig(&DRY);
    r.set(&[("strike", 0.0), ("rub", 0.0), ("press", 1.0), ("beat", 0.0), ("ring", 8.0), ("damp", 0.0), ("edge", 0.0), ("scrape", 0.0)]);
    let y = play(&mut r, 6.0, &[on(0, 60, 1.0), press(0, 60, 0.9), press(144_000, 60, 0.0), off(146_400, 60)]).0;
    let t = track(&y);
    let (sung, after, late) = (t[290], t[310], t[560]);
    println!("singing {sung:.1} dB, 0.1 s after letting go {after:.1} dB, 2.6 s after {late:.1} dB");
    assert!((sung - after).abs() < 3.0 && after - late > 12.0 && after - late < 26.0);
    let mut r = rig(&DRY);
    r.set(&[("damp", 1.0)]);
    let y = play(&mut r, 3.0, &[on(0, 60, 1.0), off(48_000, 60)]).0;
    let t = track(&y);
    println!("a firm hand takes it from {:.1} to {:.1} dB in 0.15 s", t[95], t[115]);
    assert!(t[115] < t[95] - 45.0);
}

#[test]
fn touch_changes_timbre() {
    let air = |x: &[f32]| db(band(x, 400.0, 16_000.0) / band(x, 60.0, 16_000.0));
    let at = |v: f32| air(&rig(&[("rub", 0.0)]).note(55, v, 1.0, 1.0).0);
    let (soft, hard) = (at(0.25), at(1.0));
    let sung = |v: f32| {
        let y = play(&mut rig(&[("strike", 0.0)]), 5.0, &[on(0, 55, 1.0), press(0, 55, v)]).0;
        (air(&y[144_000..]), db(rms(&y[144_000..])))
    };
    let (gentle, firm) = (sung(0.15), sung(1.0));
    println!("share above 400 Hz: velocity 0.25 to 1 {soft:.1} to {hard:.1} dB; rubbing gently to firmly {:.1} to {:.1} dB, {:+.1} dB louder", gentle.0, firm.0, firm.1 - gentle.1);
    assert!(hard > soft + 5.0 && firm.0 > gentle.0 + 3.0 && firm.1 > gentle.1 + 6.0);
}

#[test]
fn pressure_and_bend_belong_to_a_key() {
    let mut r = rig(&DRY);
    let set = [("strike", 0.0), ("rub", 0.0), ("press", 1.0), ("beat", 0.0)];
    r.set(&set);
    let ev = [on(0, 50, 1.0), on(0, 67, 1.0), press(0, 67, 0.4), press(48_000, 50, 0.9), Timed { at: 48_000, note: Note::Bend { semis: -1.0, ch: 0, key: Some(50) } }];
    let y = play(&mut r, 5.0, &ev).0;
    let mut r = rig(&DRY);
    r.set(&set);
    let z = play(&mut r, 5.0, &ev[..3]).0;
    let tone = |x: &[f32], hz: f32| db(band(&x[168_000..], hz * 0.98, hz * 1.02));
    let own = tone(&y, hz(49)) - tone(&z, hz(49));
    let other = tone(&y, hz(67)) - tone(&z, hz(67));
    let off = cents(partial_hz(&y[168_000..], hz(49), 1.0, SR), hz(49));
    println!("pressed note {own:+.1} dB, the other {other:+.2} dB; bent a semitone down it is {off:+.1} cents off");
    assert!(own > 40.0 && other.abs() < 0.5 && off.abs() < 6.0);
}

#[test]
fn sweeps_and_theft_do_not_click() {
    let mut ev = vec![on(0, 60, 0.6)];
    ev.extend((0..64).map(|k| press(24_000 + k * 500, 60, (k + 1) as f32 / 64.0)));
    let sweep = step(&play(&mut rig(&[("scrape", 0.0)]), 3.0, &ev).0[20_000..]);
    let still = step(&play(&mut rig(&[("scrape", 0.0)]), 3.0, &[on(0, 60, 0.6), press(10, 60, 1.0)]).0[96_000..]);
    let set = [("strike", 0.0), ("rub", 0.6), ("damp", 0.0), ("scrape", 0.0)];
    let mut ev: Vec<Timed> = (0..8).map(|k| on(k * 10, 60 + k as u8, 1.0)).collect();
    let chord = step(&play(&mut rig(&set), 2.5, &ev).0[48_000..]);
    ev.push(on(96_000, 70, 1.0));
    let taken = step(&play(&mut rig(&set), 2.5, &ev).0[95_900..98_000]);
    println!("largest step: pressure sweep {:.2} times the firm note, theft {:.2} times the chord", sweep / still, taken / chord);
    assert!(sweep / still < 1.5 && taken / chord < 1.2);
}

/// Sticking and slipping makes a jagged wave. What folds back would show below the note.
#[test]
fn alias_floor() {
    let mut r = rig(&DRY);
    r.set(&[("strike", 0.0), ("press", 1.0), ("edge", 1.0), ("scrape", 0.0), ("mallet", 1.0), ("beat", 0.0)]);
    let y = play(&mut r, 4.0, &[on(0, 91, 1.0), press(0, 91, 1.0)]).0;
    let x = &y[96_000..];
    let floor = db(band(x, 60.0, 1_400.0) / band(x, 1_450.0, 20_000.0));
    println!("below a 1.57 kHz note rubbed as hard as possible: {floor:.1} dB");
    assert!(floor < -40.0);
}

/// The same finger gives the same loudness on every key, whatever the mallet did before.
#[test]
fn rubbing_is_even() {
    let mut all = Vec::new();
    for (turn, beat) in [(0.1, 1.3), (0.35, 0.0), (0.35, 1.3), (1.5, 5.0)] {
        let mut line = String::new();
        for key in [40, 64, 88] {
            let mut r = rig(&DRY);
            r.set(&[("strike", 0.0), ("rub", 0.0), ("press", 1.0), ("turn", turn), ("beat", beat), ("edge", 0.0), ("scrape", 0.0)]);
            let y = play(&mut r, 6.0, &[on(0, key, 1.0), press(0, key, 0.8)]);
            let at = |s: usize| {
                let w = s * 48_000..(s + 1) * 48_000;
                db((rms(&y.0[w.clone()]).powi(2) + rms(&y.1[w]).powi(2)).sqrt())
            };
            line += &format!("  {key}: {:.1} {:.1}", at(2), at(5));
            all.extend([at(2), at(5)]);
        }
        println!("turn {turn} beat {beat}, after 2 s and 5 s {line} dB");
    }
    let (lo, hi) = all.iter().fold((0.0f32, -99.0f32), |a, v| (a.0.min(*v), a.1.max(*v)));
    println!("spread {:.1} dB", hi - lo);
    assert!(hi - lo < 3.5);
}
