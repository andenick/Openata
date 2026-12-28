use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, goertzel, partial_hz};
use ct_test::*;
use ct_tine::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
fn plain(values: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("room", 0.0), ("speaker", 0.0), ("drive", 0.0), ("tremolo", 0.0), ("action", 0.0), ("wear", 0.0)]);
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
    for kind in [0.0, 1.0] {
        let mut worst = 0.0f32;
        for key in (36..=96).step_by(5) {
            let y = plain(&[("type", kind)]).note(key, 0.8, 1.2, 1.2).0;
            worst = worst.max(cents(partial_hz(&y[9_600..], key_hz(key), 0.8, SR), key_hz(key)).abs());
        }
        println!(" load type {kind}: worst tuning error {worst:.2} cents");
        assert!(worst < 1.0);
    }
}

#[test]
fn decay_reaches_sixty_db_when_it_says() {
    // Far pickup and a light touch keep the pickup in its straight part.
    let mut rig = plain(&[("decay", 2000.0), ("distance", 6.0), ("offset", 3.0), ("bell", 0.0)]);
    let y = rig.note(48, 0.3, 2.3, 2.3).0;
    let at = |ms: usize| db(rms(&y[ms * 48..ms * 48 + 1_835 * 2]));
    let fell = at(60) - at(2_060);
    println!(" load fell {fell:.1} dB in the 2 s of Decay, want 60");
    assert!((fell - 60.0).abs() < 3.0);
}

/// The point of the instrument: a soft key is nearly pure, a hard one growls.
#[test]
fn growl_grows_with_velocity() {
    for (kind, name) in [(0.0, "tine"), (1.0, "reed")] {
        let upper = |v: f32| {
            let y = plain(&[("type", kind), ("bell", 0.0)]).note(48, v, 0.6, 0.6).0;
            let h = |k: usize| goertzel(&y[4_800..28_800], k as f32 * key_hz(48), SR);
            db((3..=12).map(|k| h(k).powi(2)).sum::<f32>().sqrt() / h(1))
        };
        let (soft, hard) = (upper(0.2), upper(1.0));
        println!(" load {name}: harmonics 3 to 12 at {soft:.1} dB soft, {hard:.1} dB hard");
        assert!(hard - soft > 15.0 && soft < -20.0);
    }
}

#[test]
fn offset_sets_the_octave() {
    let second = |offset: f32| {
        let y = plain(&[("offset", offset), ("bell", 0.0)]).note(48, 0.6, 0.6, 0.6).0;
        let h = |k: f32| goertzel(&y[4_800..28_800], k * key_hz(48), SR);
        db(h(2.0) / h(1.0))
    };
    let (centre, side) = (second(0.0), second(1.2));
    println!(" load second harmonic {centre:+.1} dB with the pickup centred, {side:+.1} dB at 1.2 mm");
    assert!(centre > 20.0 && side < 0.0);
}

#[test]
fn aliases_stay_low() {
    // Hard, close and fully driven, with the bell on top.
    let mut floor = -200.0f32;
    for key in [60, 73, 84, 91] {
        let mut rig = plain(&[("distance", 0.4), ("drive", 30.0), ("bell", 0.0), ("decay", 30_000.0), ("press_to", 1.0), ("press", 1.0)]);
        let z = vec![0.0; 72_000];
        let y = rig.run(&z, &z, None, &[on(0, key, 1.0), press(2_400, key, 1.0)]).0;
        let hz = partial_hz(&y[24_000..], key_hz(key), 0.5, SR);
        let f = ct_dsp::measure::alias_floor_db(&y[24_000..56_768], hz, SR, 16_000.0);
        println!(" load alias floor at key {key}: {f:.1} dB");
        floor = floor.max(f);
    }
    assert!(floor < -60.0);
}

#[test]
fn growl_presses_one_note_only() {
    let run = |v: f32, to: f32| {
        let mut rig = plain(&[("press_to", to), ("bell", 0.0)]);
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 48, 0.6), on(0, 55, 0.6)];
        ev.extend((0..64).map(|k| press(19_200 + k * 300, 55, v * (k + 1) as f32 / 64.0)));
        rig.run(&z, &z, None, &ev).0
    };
    let still = run(0.0, 0.0);
    for (to, name) in [(0.0, "Growl"), (1.0, "Hold")] {
        let pressed = run(1.0, to);
        let level = |y: &[f32], key, k: f32| db(goertzel(&y[60_000..], k * key_hz(key), SR));
        let (own, own3) = (level(&pressed, 55, 1.0) - level(&still, 55, 1.0), level(&pressed, 55, 4.0) - level(&still, 55, 4.0));
        let other = level(&pressed, 48, 1.0) - level(&still, 48, 1.0);
        let step = |y: &[f32]| y.windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
        let rough = step(&pressed[19_200..60_000]) / step(&pressed[60_000..]);
        println!(" load {name}: pressed note {own:+.1} dB, its 4th harmonic {own3:+.1} dB, other note {other:+.2} dB, roughest step {rough:.2}");
        assert!(own3 > 6.0 && other.abs() < 0.5 && rough < 2.0);
    }
}

#[test]
fn hold_never_ends_and_bend_is_in_tune() {
    let mut rig = plain(&[("press_to", 1.0), ("press", 1.0), ("decay", 1500.0)]);
    let z = vec![0.0; 480_000];
    let y = rig.run(&z, &z, None, &[on(0, 60, 0.7), press(4_800, 60, 0.8), Timed { at: 9_600, note: Note::Bend { semis: 2.0, ch: 0, key: Some(60) } }]).0;
    let at = |s: usize| db(rms(&y[s * 48_000..(s + 1) * 48_000]));
    let c = cents(partial_hz(&y[48_000..96_000], key_hz(62), 0.8, SR), key_hz(62));
    println!(" load held level {:.1} dB after 2 s, {:.1} dB after 9 s; bent note off by {c:.2} cents", at(2), at(9));
    assert!((at(2) - at(9)).abs() < 0.5 && at(9) > -30.0 && c.abs() < 1.0);
}

/// A setting of a factory preset in plain units.
fn setting(p: &ct_core::Entry, id: &str) -> f32 {
    let i = PLUGIN.def.params.iter().position(|s| s.id == id).unwrap();
    PLUGIN.def.params[i].to_plain(p.sound.knobs[i])
}
/// Swell takes away as much of the strike as Press depth says. A keyboard without pressure must
/// still play the presets made for pads.
#[test]
fn swell_leaves_a_strike() {
    let play = |to: f32, depth: f32, v: f32| {
        let mut rig = plain(&[("press_to", to), ("press", depth)]);
        let z = vec![0.0; 72_000];
        let y = rig.run(&z, &z, None, &[on(0, 60, 0.8), press(9_600, 60, v)]).0;
        db(rms(&y[2_400..9_600])).max(if v > 0.0 { db(rms(&y[48_000..])) } else { -200.0 })
    };
    let strike = play(0.0, 0.0, 0.0);
    let rest = [0.5, 0.8, 1.0].map(|d| play(4.0, d, 0.0) - strike);
    let pressed = play(4.0, 0.8, 1.0) - strike;
    println!(" load Swell without pressure: {rest:.1?} dB against a full strike at depth 50, 80, 100 %; pressed at 80 % {pressed:+.1} dB");
    assert!((-18.0..-9.0).contains(&rest[1]) && rest[0] > rest[1] + 4.0 && rest[2] < -25.0 && pressed > rest[1] + 8.0);
    for p in PLUGIN.def.library().iter().filter(|p| setting(p, "press_to") == 4.0) {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(&p.name);
        let l = db(peak(&rig.note(60, 0.8, 1.0, 1.0).0));
        println!(" load {} unpressed peaks at {l:.0} dBFS", p.name);
        assert!(l > -30.0, "{} is nearly silent without pressure", p.name);
    }
}

/// The amp sleeps between songs. A knob turned meanwhile must not be lost.
#[test]
fn settings_made_in_silence_count() {
    let highs = |tone: f32| {
        let mut rig = plain(&[("distance", 0.5)]);
        let z = vec![0.0; 24_000];
        rig.run(&z, &z, None, &[]);
        rig.set(&[("tone", tone)]);
        rig.run(&z, &z, None, &[]);
        let y = rig.run(&z, &z, None, &[on(0, 48, 0.9)]).0;
        db(goertzel(&y[4_800..], 12.0 * key_hz(48), SR) / goertzel(&y[4_800..], key_hz(48), SR))
    };
    let change = highs(0.8) - highs(-0.8);
    println!(" load Tone turned in silence moves the twelfth harmonic by {change:.1} dB");
    assert!(change > 6.0);
}

/// Neighbouring keys have their own voice, but the same pitch.
#[test]
fn keys_are_set_up_by_hand() {
    let odd = |wear: f32| {
        let v: Vec<f32> = (48..=60)
            .map(|k| {
                let y = plain(&[("wear", wear), ("bell", 0.0)]).note(k, 0.6, 0.8, 0.8).0;
                let c = cents(partial_hz(&y[4_800..], key_hz(k), 0.8, SR), key_hz(k));
                assert!(c.abs() < 1.0, "key {k} is {c:.2} cents off");
                db(goertzel(&y[4_800..28_800], 2.0 * key_hz(k), SR) / goertzel(&y[4_800..28_800], key_hz(k), SR))
            })
            .collect();
        // Distance of each key from the middle of its neighbours.
        v.windows(3).map(|w| (w[1] - 0.5 * (w[0] + w[2])).abs()).sum::<f32>() / 11.0
    };
    let (even, usual, worn) = (odd(0.0), odd(0.35), odd(1.0));
    println!(" load second harmonic differs from the neighbours by {even:.2}, {usual:.2}, {worn:.2} dB at Wear 0, 35, 100 %");
    assert!(even < 0.3 && usual > 0.5 && worn > 1.5 * usual && usual < 3.0 && worn < 9.0);
}

/// Reeds under a pressing hand must not push the speaker to one side.
#[test]
fn reeds_leave_no_offset() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.preset("Reeds in a school hall");
    let o = db(pressed(&mut rig, false).offset);
    println!(" load four reeds pressed hard: offset {o:.0} dB under the sound");
    assert!(o < -26.0);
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
