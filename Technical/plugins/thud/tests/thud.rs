use ct_core::{Note, Timed};
use ct_test::*;
use ct_thud::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// Frequency from the time between rising zero crossings.
fn pitch(x: &[f32]) -> f32 {
    let z: Vec<f32> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    (z.len() - 1) as f32 * SR / (z[z.len() - 1] - z[0])
}
fn plain(rig: &mut Rig) {
    rig.set(&[("click", 0.0), ("drive", 0.0), ("tone", 18_000.0), ("decay", 4000.0), ("hold", 400.0), ("key_follow", 1.0)]);
}

#[test]
fn rests_in_tune_and_follows_keys() {
    for (key, want) in [(36, 49.0), (48, 98.0), (43, 49.0 * 2f32.powf(7.0 / 12.0))] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        plain(&mut rig);
        let y = rig.note(key, 0.8, 0.1, 1.5).0;
        let cents = 1200.0 * (pitch(&y[24_000..]) / want).log2();
        println!("key {key}: {cents:+.2} cents");
        assert!(cents.abs() < 2.0);
    }
}

/// Drum Rack pads send C3 unless told otherwise, so a kick must not depend on the key.
#[test]
fn kicks_sound_the_same_on_every_pad() {
    for name in ["Club kick", "Deep and round", "Techno tunnel", "Tight and dry", "Wood beater", "Zap tom"] {
        let hit = |key| {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.preset(name);
            rig.note(key, 0.8, 0.1, 0.5).0
        };
        assert!(hit(36) == hit(60), "{name} changes with the key");
    }
}

/// The two basses play the note of the key: C1 is 32.7 Hz, two octaves up is 130.8 Hz.
#[test]
fn basses_are_in_tune() {
    for name in ["808 bass", "Drill slide"] {
        for (key, want) in [(36, 32.703), (60, 130.813)] {
            let mut rig = Rig::new(&PLUGIN.def, SR);
            rig.preset(name);
            rig.set(&[("drive", 0.0), ("click", 0.0)]);
            let cents = 1200.0 * (pitch(&rig.note(key, 0.8, 1.0, 1.0).0[19_200..43_200]) / want).log2();
            println!("{name} key {key}: {cents:+.1} cents");
            assert!(cents.abs() < 5.0);
        }
    }
}

#[test]
fn decay_is_sixty_db() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("decay", 1000.0), ("hold", 0.0)]);
    let y = rig.note(36, 1.0, 0.1, 1.6).0;
    let at = |ms: usize| db(peak(&y[ms * 48..(ms + 21) * 48]));
    let fell = at(200) - at(700);
    println!("fell {fell:.2} dB in 500 ms, want 30");
    assert!((fell - 30.0).abs() < 1.0);
}

#[test]
fn drive_adds_harmonics_not_level() {
    let level = |d: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        plain(&mut rig);
        rig.set(&[("drive", d)]);
        db(peak(&rig.note(36, 1.0, 0.1, 0.4).0))
    };
    let change = level(30.0) - level(0.0);
    println!("peak moves {change:+.2} dB over 30 dB of drive");
    assert!(change.abs() < 1.5);
}

/// Hitting again while the first hit rings must not jump.
#[test]
fn retrigger_does_not_click() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("punch", 0.0)]);
    let z = vec![0.0; 24_000];
    let once = rig.run(&z, &z, None, &[on(0, 36, 1.0)]).0;
    rig.engine.reset();
    let twice = rig.run(&z, &z, None, &[on(0, 36, 1.0), on(9_300, 36, 1.0)]).0;
    let step = |x: &[f32]| x[2000..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&twice) / step(&once);
    println!("largest step {ratio:.1} times the steady tone");
    assert!(ratio < 6.0);
}

#[test]
fn overlapping_notes_glide() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("punch", 0.0), ("glide", 200.0), ("tune", 60.0)]);
    let z = vec![0.0; 72_000];
    let y = rig.run(&z, &z, None, &[on(0, 36, 1.0), on(24_000, 48, 1.0)]).0;
    let (mid, end) = (pitch(&y[26_000..30_000]), pitch(&y[60_000..]));
    assert!(mid > 64.0 && mid < 115.0, "halfway at {mid:.1} Hz");
    assert!((end - 120.0).abs() < 0.5, "arrives at {end:.1} Hz");
}

/// Holding a pad and pressing repeats the hit in sixteenths; letting the pressure go stops it.
#[test]
fn pressing_rolls_in_time() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("decay", 60.0), ("hold", 0.0)]);
    let z = vec![0.0; 96_000];
    let press = |at, v| Timed { at, note: Note::Pressure { v, ch: 0, key: Some(36) } };
    let y = rig.run(&z, &z, None, &[on(0, 36, 1.0), press(3_000, 0.6), press(51_000, 0.0)]).0;
    // At 120 bpm a sixteenth is 6,000 samples.
    let loud = |k: usize| peak(&y[k * 6_000 + 40..k * 6_000 + 1_500]);
    let hits: Vec<usize> = (0..16).filter(|k| loud(*k) > 0.1).collect();
    println!("hits on sixteenths {hits:?}");
    assert_eq!(hits, (0..9).collect::<Vec<_>>());
}

#[test]
fn per_note_bend_is_in_tune() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    plain(&mut rig);
    rig.set(&[("punch", 0.0), ("tune", 60.0)]);
    let z = vec![0.0; 48_000];
    let y = rig.run(&z, &z, None, &[on(0, 36, 1.0), Timed { at: 4_800, note: Note::Bend { semis: 7.0, ch: 0, key: Some(36) } }]).0;
    let cents = 1200.0 * (pitch(&y[12_000..]) / (60.0 * 2f32.powf(7.0 / 12.0))).log2();
    println!("bend off by {cents:.2} cents");
    assert!(cents.abs() < 2.0);
}

/// A palm on the skin takes sound away for good. Lifting it must not bring the boom back.
#[test]
fn damping_is_final() {
    let play = |to: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        plain(&mut rig);
        rig.set(&[("punch", 0.0), ("hold", 0.0), ("press_to", to), ("press", 1.0)]);
        let z = vec![0.0; 72_000];
        let press = |at, v| Timed { at, note: Note::Pressure { v, ch: 0, key: Some(36) } };
        rig.run(&z, &z, None, &[on(0, 36, 1.0), press(12_000, 0.8), press(24_000, 0.0)]).0
    };
    let (free, damped) = (play(1.0), play(3.0));
    let at = |y: &[f32], s: usize| db(rms(&y[s..s + 4_800]));
    let (under, after, open) = (at(&damped, 19_000), at(&damped, 36_000), at(&free, 36_000));
    println!("pressed {under:.0} dB, a quarter second after lifting {after:.0} dB, never touched {open:.0} dB");
    assert!(after < under - 4.0 && after < open - 8.0);
}
