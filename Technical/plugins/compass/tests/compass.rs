use ct_compass::PLUGIN;
use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// One steady voice at a place on the map, without filter, reverb or movement.
fn still(x: f32, y: f32) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("waves", 1.0), ("x", x), ("y", y), ("path", 0.0), ("wander", 0.0), ("detune", 0.0), ("space", 0.0), ("cutoff", 18_000.0), ("filter_env", 48.0), ("sustain", 1.0), ("resonance", 0.0), ("attack", 1.0), ("velocity", 0.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()))
}

/// A corner holds its own wave and nothing of the others.
#[test]
fn corners_are_pure() {
    let harmonic = |x: f32, y: f32, h: f32| {
        let out = still(x, y).note(48, 0.8, 1.0, 1.0).0;
        let x = &out[12_000..44_768];
        db(goertzel(x, hz(48) * h, SR) / goertzel(x, hz(48), SR))
    };
    let (tri2, tri3) = (harmonic(0.0, 0.0, 2.0), harmonic(0.0, 0.0, 3.0));
    let (saw2, sq2) = (harmonic(0.0, 1.0, 2.0), harmonic(1.0, 0.0, 2.0));
    println!(" load triangle corner: 2nd {tri2:.0} dB, 3rd {tri3:.2} dB (theory -19.08); saw corner: 2nd {saw2:.2} dB (theory -6.02); square corner: 2nd {sq2:.0} dB");
    assert!(tri2 < -70.0 && (tri3 + 19.08).abs() < 0.2 && (saw2 + 6.02).abs() < 0.2 && sq2 < -70.0);
}

/// Loudness over the map, for every set: moving must change the colour, not the mix.
#[test]
fn the_map_is_level() {
    let mut worst = 0.0f32;
    for set in 0..10 {
        let level: Vec<f32> = (0..9)
            .map(|k| {
                let mut rig = still((k % 3) as f32 / 2.0, (k / 3) as f32 / 2.0);
                rig.set(&[("waves", set as f32), ("detune", 8.0)]);
                db(rms(&rig.note(60, 0.8, 0.4, 0.4).0[7_200..]))
            })
            .collect();
        let spread = level.iter().fold(f32::MIN, |a, b| a.max(*b)) - level.iter().fold(f32::MAX, |a, b| a.min(*b));
        println!(" load set {set}: {spread:.1} dB between the loudest and the quietest of nine places");
        worst = worst.max(spread);
    }
    assert!(worst < 7.0);
}

#[test]
fn in_tune_with_bends() {
    for key in [28, 60, 96] {
        let mut rig = still(0.0, 1.0);
        let z = vec![0.0; 96_000];
        let bend = Timed { at: 48_000, note: Note::Bend { semis: 7.0, ch: 0, key: Some(key) } };
        let y = rig.run(&z, &z, None, &[on(0, key, 0.8), bend]).0;
        let up = hz(key) * 2f32.powf(7.0 / 12.0);
        let (a, b) = (cents(partial_hz(&y[8_000..47_000], hz(key), 1.0, SR), hz(key)), cents(partial_hz(&y[56_000..95_000], up, 1.0, SR), up));
        println!(" load key {key}: {a:+.3} cents, bent a fifth {b:+.3} cents");
        assert!(a.abs() < 0.5 && b.abs() < 0.5);
    }
}

#[test]
fn saw_corner_is_clean_high_up() {
    let y = still(0.0, 1.0).note(95, 0.8, 1.0, 1.0).0;
    let floor = alias_floor_db(&y[12_000..44_768], hz(95), SR, 20_000.0);
    println!(" load alias floor of a saw at {:.0} Hz: {floor:.0} dB", hz(95));
    assert!(floor < -80.0);
}

/// Pressing one of two held notes moves that note north and leaves the other alone.
#[test]
fn pressure_steers_one_note() {
    let part = |with: bool, key: u8, h: f32| {
        let mut rig = still(0.0, 0.0);
        rig.set(&[("press", 1.0)]);
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 48, 0.8), on(0, 55, 0.8)];
        if with {
            ev.push(press(24_000, 48, 1.0));
        }
        let y = rig.run(&z, &z, None, &ev).0;
        db(goertzel(&y[48_000..80_768], hz(key) * h, SR))
    };
    let own = part(true, 48, 2.0) - part(true, 48, 1.0);
    let other = part(true, 55, 1.0) - part(false, 55, 1.0);
    println!(" load pressed note: 2nd harmonic rises to {own:.1} dB (saw has -6.0); the other note moves {other:+.3} dB");
    assert!((own + 6.0).abs() < 0.5 && other.abs() < 0.05);
}

#[test]
fn pressure_sweep_has_no_steps() {
    let sweep = |to: f32| {
        let mut rig = still(0.2, 0.2);
        rig.set(&[("press_to", to), ("cutoff", 1500.0), ("filter_env", 0.0)]);
        let z = vec![0.0; 96_000];
        let mut ev = vec![on(0, 45, 0.8)];
        ev.extend((0..128).map(|k| press(24_000 + k * 300, 45, k as f32 / 127.0)));
        let y = rig.run(&z, &z, None, &ev).0;
        let mut held = still(0.2, 0.2);
        held.set(&[("press_to", to), ("cutoff", 1500.0), ("filter_env", 0.0)]);
        let end = held.run(&z, &z, None, &[on(0, 45, 0.8), press(100, 45, 1.0)]).0;
        step(&y[23_000..]) / step(&end[48_000..])
    };
    for to in 0..4 {
        let r = sweep(to as f32);
        println!(" load largest step while pressing (destination {to}): {r:.2} times the held sound");
        assert!(r < 1.3);
    }
}

/// With In time on, a loop of one beat repeats exactly with the beat.
#[test]
fn walk_follows_the_song() {
    let mut rig = still(0.1, 0.1);
    rig.set(&[("path", 1.0), ("path_time", 520.0), ("path_sync", 1.0)]);
    let z = vec![0.0; 120_000];
    // 48 Hz-multiple pitch is not available from keys, so compare the harmonic balance instead.
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8)]).0;
    let level = |at: usize| db(goertzel(&y[at..at + 2_400], 440.0, SR));
    let mut worst = 0.0f32;
    let mut moved = 0.0f32;
    for k in 0..8 {
        let at = 48_000 + k * 3_000;
        worst = worst.max((level(at) - level(at + 24_000)).abs());
        moved = moved.max((level(at) - level(48_000)).abs());
    }
    println!(" load second harmonic moves {moved:.1} dB within a beat and returns within {worst:.2} dB a beat later");
    assert!(worst < 0.3 && moved > 6.0);
}

/// Twelve notes on eight voices: the stolen ones must fade, not snap.
#[test]
fn stealing_does_not_click() {
    let mut rig = still(0.0, 0.0);
    let z = vec![0.0; 72_000];
    let ev: Vec<Timed> = (0..12).map(|k| on(k * 5_000, 76 - 3 * k as u8, 0.8)).collect();
    let y = rig.run(&z, &z, None, &ev).0;
    let (before, during) = (step(&y[36_500..40_000]), step(&y[40_000..60_000]));
    println!(" load largest step while stealing: {:.2} times the eight notes before", during / before);
    assert!(during < before * 1.6);
}

/// Centre of the spectrum in Hz: how bright a sound is.
fn centroid(x: &[f32]) -> f32 {
    let s = ct_dsp::measure::spectrum(x);
    let (a, b) = s.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, m)| (a + i as f64 * m * m, b + m * m));
    (a / b * SR as f64 / x.len() as f64) as f32
}

/// The default patch as it is played: level of a note and a chord, and what velocity and pressure
/// do to brightness.
#[test]
fn level_and_dynamics() {
    let z = vec![0.0; 72_000];
    let play = |keys: &[u8], vel: f32, p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let mut ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, vel)).collect();
        ev.extend(keys.iter().map(|k| press(9_600, *k, p)));
        rig.run(&z, &z, None, &ev).0
    };
    let (one, four) = (db(peak(&play(&[60], 0.8, 0.0))), db(peak(&play(&[48, 60, 64, 67], 1.0, 1.0))));
    let bright = |vel, p| centroid(&play(&[55], vel, p)[19_200..51_968]);
    let (soft, hard, pressed) = (bright(0.25, 0.0), bright(1.0, 0.0), bright(0.25, 1.0));
    println!(" load one note peaks at {one:.1} dBFS, four hard pressed ones at {four:.1}; centre of the spectrum: soft {soft:.0} Hz, hard {hard:.0} Hz, soft but pressed {pressed:.0} Hz");
    assert!((-18.0..-9.0).contains(&one) && four < 0.0);
    assert!(hard > soft * 1.15 && pressed > soft * 1.25);
}
