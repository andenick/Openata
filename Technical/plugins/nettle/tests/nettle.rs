use ct_core::{Note, Timed};
use ct_nettle::{Diode, PLUGIN, SING, gain_at};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
#[test]
#[ignore = "for looking at"]
fn look() {
    for (k, p) in ["Warehouse", "Round weight", "Whistle tip"].into_iter().enumerate() {
        screenshot(&PLUGIN, Some(p), k % 2 == 0, &format!("nettle_look{k}.png"));
    }
}
#[test]
#[ignore = "numbers for setting levels"]
fn levels() {
    for p in PLUGIN.def.presets {
        let v: Vec<String> = [(36, 0.4), (36, 0.65), (36, 0.8), (36, 1.0), (24, 0.8), (48, 0.8), (60, 0.8)]
            .iter()
            .map(|&(k, v)| {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                rig.preset(p.name);
                format!("{:.1}", db(peak(&rig.note(k, v, 0.4, 0.6).0)))
            })
            .collect();
        println!("{:<16} {}", p.name, v.join("  "));
    }
}

fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn play(set: &[(&str, f32)], secs: f32, notes: &[Timed]) -> (Vec<f32>, Rig) {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(set);
    let z = vec![0.0; (SR * secs) as usize];
    let y = rig.run(&z, &z, None, notes).0;
    (y, rig)
}
fn pitch(x: &[f32]) -> f32 {
    let z: Vec<f32> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    (z.len() - 1) as f32 * SR / (z[z.len() - 1] - z[0])
}
/// A dark patch whose zero crossings are those of the fundamental.
const DARK: &[(&str, f32)] = &[("cutoff", 90.0), ("resonance", 0.0), ("env", 0.0), ("drive", 0.0), ("accent", 0.0), ("sustain", 1.0), ("key_follow", 0.0)];

/// The ladder against its own circuit equation, small signals.
#[test]
fn filter_matches_the_circuit() {
    let mut worst = 0.0f32;
    for (cut, k) in [(200.0, 0.0), (800.0, 8.0), (800.0, 15.0), (4_000.0, 12.0)] {
        for hz in [60.0, 0.5 * cut, 0.9 * cut, cut, 2.0 * cut] {
            let sr = 192_000.0;
            let mut d = Diode::default();
            d.reset();
            let (g, gh) = (Diode::coef(cut, sr), (std::f64::consts::PI * 110.0 / sr as f64).tan());
            let y: Vec<f32> = (0..96_000).map(|i| (d.tick(1e-3 * (std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64).sin(), g, k as f64, gh) * 1e3) as f32).collect();
            let got = db(ct_dsp::measure::goertzel(&y[48_000..], hz, sr) as f32);
            let want = db(gain_at(hz, cut, k, 110.0));
            worst = worst.max((got - want).abs());
        }
    }
    println!("ladder within {worst:.2} dB of the circuit equation");
    assert!(worst < 0.3);
}

/// Where it sings when pushed past the edge, and that it stays bounded.
#[test]
fn sings_in_tune_and_stays_bounded() {
    let sr = 192_000.0;
    for cut in [1_000.0, 4_000.0, 12_000.0] {
        let mut d = Diode::default();
        d.reset();
        let (g, gh) = (Diode::coef(cut, sr), (std::f64::consts::PI * 110.0 / sr as f64).tan());
        let y: Vec<f32> = (0..192_000).map(|i| d.tick(if i < 500 { 0.3 } else { 0.0 }, g, SING as f64 * 1.35, gh) as f32).collect();
        let hz = pitch(&y[96_000..]) * 4.0;
        println!("set {cut} Hz: sings at {hz:.1} Hz, {:+.0} cents, peak {:.2}", 1200.0 * (hz / cut).log2(), peak(&y));
        assert!((hz / cut).log2().abs() < 0.12 && peak(&y) < 2.0);
    }
}

#[test]
fn overlapping_notes_slide_without_a_new_attack() {
    let set = [DARK, &[("slide_time", 100.0)]].concat();
    let (y, rig) = play(&set, 1.5, &[on(0, 36, 0.6), on(24_000, 48, 0.6), off(26_000, 36)]);
    let (before, mid, after) = (pitch(&y[12_000..24_000]), pitch(&y[25_000..27_000]), pitch(&y[36_000..]));
    let cents = 1200.0 * (after / 130.813).log2();
    println!("{before:.2} Hz, halfway {mid:.1} Hz, arrives {after:.2} Hz ({cents:+.2} cents)");
    assert!(mid > before * 1.15 && mid < after * 0.99 && cents.abs() < 2.0);
    drop(rig);
    // The filter envelope runs on through a slide and starts again after a gap.
    let filter = |notes: &[Timed]| {
        let (_, rig) = play(&[("decay", 400.0), ("key_follow", 0.0)], 0.52, notes);
        rig.shared.viz.get(0)
    };
    let (tied, struck) = (filter(&[on(0, 36, 0.6), on(24_000, 43, 0.6)]), filter(&[on(0, 36, 0.6), off(23_000, 36), on(24_000, 43, 0.6)]));
    println!("filter 20 ms later: {tied:.0} Hz tied, {struck:.0} Hz struck");
    assert!(struck > 2.5 * tied);
}

/// Letting go of the upper note goes back to the one still held.
#[test]
fn trills_fall_back() {
    let (y, _) = play(DARK, 1.2, &[on(0, 36, 0.6), on(16_000, 43, 0.6), off(32_000, 43)]);
    let cents = 1200.0 * (pitch(&y[44_000..]) / 65.406).log2();
    println!("back on C1 within {cents:+.2} cents");
    assert!(cents.abs() < 2.0);
}

/// Accents in a row climb, as the capacitor does not empty between them.
#[test]
fn accents_pile_up() {
    let peak_of = |count: u32| {
        // Sixteenths at 120 bpm.
        let mut ev = vec![];
        for k in 0..count {
            ev.push(on(k * 6_000, 36, 1.0));
            ev.push(off(k * 6_000 + 3_500, 36));
        }
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let z = vec![0.0; count as usize * 6_000 - 2_500];
        rig.block = 64;
        rig.run(&z, &z, None, &ev);
        rig.shared.viz.get(5)
    };
    let (one, four) = (peak_of(1), peak_of(4));
    let st = 12.0 * (four / one).log2();
    println!("fourth accent opens the filter {st:+.1} semitones further than the first ({one:.0} to {four:.0} Hz)");
    assert!(st > 2.0 && st < 14.0);
}

#[test]
fn hits_differ_in_tone_and_level() {
    let tone = |v: f32| {
        let (y, _) = play(&[], 0.3, &[on(0, 36, v)]);
        let hf: Vec<f32> = y.windows(2).map(|w| w[1] - w[0]).collect();
        (db(rms(&y[..9_600])), db(rms(&hf[..9_600]) / rms(&y[..9_600])))
    };
    let (soft, hard) = (tone(0.4), tone(1.0));
    println!("hard against soft: {:+.1} dB louder, {:+.1} dB brighter", hard.0 - soft.0, hard.1 - soft.1);
    assert!(hard.0 - soft.0 > 5.0 && hard.1 - soft.1 > 2.0);
}

#[test]
fn drive_changes_tone_more_than_level() {
    let run = |d: f32| rms(&play(&[("drive", d), ("accent", 0.0)], 0.8, &[on(0, 36, 0.7)]).0[2_400..]);
    let change = db(run(30.0) / run(0.0));
    println!("30 dB of drive changes the level by {change:+.1} dB");
    assert!(change.abs() < 4.0);
}

/// Strongest line that belongs to no harmonic, playing a high note through full overdrive.
#[test]
fn alias_floor() {
    let mut worst = -200.0f32;
    for key in [60u8, 79, 91] {
        let (y, _) = play(&[("cutoff", 8000.0), ("env", 0.0), ("resonance", 0.5), ("drive", 24.0), ("wave", 0.0), ("sustain", 1.0), ("accent", 0.0)], 2.4, &[on(0, key, 0.8)]);
        let f0 = 440.0 * 2f32.powf((key as f32 - 69.0) / 12.0);
        let a = ct_dsp::measure::alias_floor_db(&y[24_000..], f0, SR, 16_000.0) as f32;
        println!("{f0:.0} Hz: aliases at {a:.0} dB");
        worst = worst.max(a);
    }
    assert!(worst < -60.0);
}

#[test]
fn bend_is_in_tune_and_pressure_opens_smoothly() {
    let bend = Timed { at: 9_600, note: Note::Bend { semis: 7.0, ch: 0, key: Some(36) } };
    let (y, _) = play(DARK, 1.0, &[on(0, 36, 0.6), bend]);
    let cents = 1200.0 * (pitch(&y[20_000..]) / 97.999).log2();
    println!("bend of 7 semitones is off by {cents:+.2} cents");
    assert!(cents.abs() < 2.0);

    // The same held note, still and with a pressure sweep in MIDI's coarse steps.
    let sweep: Vec<Timed> = std::iter::once(on(0, 36, 0.6)).chain((0..64).map(|k| press(24_000 + k * 300, 36, k as f32 / 63.0))).collect();
    let set = [("resonance", 0.3), ("drive", 0.0), ("wave", 1.0), ("env", 0.0), ("sustain", 1.0)];
    let (moved, rig) = play(&set, 1.0, &sweep);
    let open = rig.shared.viz.get(0);
    let mut end = set.to_vec();
    end.push(("cutoff", 260.0 * 4.0));
    let still = play(&end, 1.0, &sweep[..1]).0;
    let step = |x: &[f32]| x[20_000..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&moved) / step(&still);
    println!("full pressure opens the filter to {open:.0} Hz; largest step {ratio:.2} times the open note held still");
    assert!(open > 900.0 && ratio < 1.6);
}

/// One finger's pressure must not act through a key that is not the one sounding.
#[test]
fn only_the_sounding_key_presses() {
    let base = [on(0, 36, 0.6), on(12_000, 43, 0.6)];
    let with = |key: u8| {
        let mut ev = base.to_vec();
        ev.extend((0..40).map(|k| press(24_000 + k * 200, key, k as f32 / 39.0)));
        play(&[], 1.0, &ev).0
    };
    let still = play(&[], 1.0, &base).0;
    let diff = |a: &[f32]| db(rms(&a[34_000..].iter().zip(&still[34_000..]).map(|(a, b)| a - b).collect::<Vec<_>>()) / rms(&still[34_000..]));
    let (other, own) = (diff(&with(36)), diff(&with(43)));
    println!("pressure on the covered key changes the sound by {other:.0} dB, on the sounding key by {own:+.0} dB");
    assert!(other < -100.0 && own > -10.0);
}

/// With Press to on Swell the finger is the volume.
#[test]
fn swell_is_played_by_pressure() {
    let set = [("press_to", 3.0), ("press", 1.0), ("accent", 0.0), ("sustain", 1.0), ("env", 0.0), ("drive", 0.0)];
    let level = |v: f32| {
        let y = play(&set, 0.8, &[on(0, 36, 0.8), press(100, 36, v)]).0;
        db(rms(&y[19_200..]))
    };
    let (none, half, full) = (level(0.0), level(0.5), level(1.0));
    println!("no pressure {none:.0} dB, half {half:.1} dB, full {full:.1} dB");
    assert!(none < -90.0 && full - half > 4.0 && full > -26.0);
}

/// Played without pressure, the swell preset is quiet but there.
#[test]
fn the_swell_is_heard_without_pressure() {
    let play = |p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Breathing pad");
        let z = vec![0.0; 96_000];
        let on = Timed { at: 0, note: Note::On { key: 40, vel: 0.8, ch: 0 } };
        db(rms(&rig.run(&z, &z, None, &[on, press(9_600, 40, p)]).0[48_000..]))
    };
    let (rest, full) = (play(0.0), play(1.0));
    println!("assert Breathing pad: {rest:.1} dB untouched, {full:.1} dB pressed");
    assert!(rest > -36.0 && (9.0..20.0).contains(&(full - rest)));
}

/// After the last note the output becomes exactly zero, which is also when the filters stop working.
#[test]
fn silence_is_silent() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let y = rig.note(40, 1.0, 0.3, 3.0).0;
    let last = y.iter().rposition(|v| *v != 0.0).unwrap_or(0);
    let step = (last - 200..last).map(|i| (y[i + 1] - y[i]).abs()).fold(0.0, f32::max);
    println!("assert silent after {:.2} s, last step {:.0} dB", last as f32 / SR, db(step));
    assert!((last as f32) < 2.5 * SR && step < 1e-5);
}
