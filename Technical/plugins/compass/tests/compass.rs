use ct_compass::PLUGIN;
use ct_core::{Movement, Note, Source, Timed};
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

/// Loudness of a left and right channel in short windows, in dB: the loudest and the quietest.
fn swing(y: &(Vec<f32>, Vec<f32>), window: usize) -> f32 {
    let v: Vec<f32> = y.0.chunks_exact(window).zip(y.1.chunks_exact(window)).map(|(l, r)| 10.0 * (rms(l).powi(2) + rms(r).powi(2)).log10()).collect();
    v.iter().fold(f32::MIN, |a, b| a.max(*b)) - v.iter().fold(f32::MAX, |a, b| a.min(*b))
}
/// Low-pass at 24 dB per octave, forwards only.
fn below(x: &[f32], hz: f32) -> Vec<f32> {
    let mut f = [ct_dsp::filter::Svf::new(), ct_dsp::filter::Svf::new()];
    for (f, q) in f.iter_mut().zip([0.541, 1.307]) {
        f.prepare(SR);
        f.set(ct_dsp::filter::SvfMode::Lowpass, hz, q, 0.0);
    }
    x.iter().map(|v| f.iter_mut().fold(*v, |v, f| f.tick(v))).collect()
}

/// Detune widens step by step, leaves the bass in the middle, and does not pull a note to one side.
#[test]
fn detune_widens_and_the_bass_stays() {
    let play = |cents: f32| {
        let mut rig = still(0.0, 1.0);
        rig.set(&[("detune", cents)]);
        rig.note(36, 0.8, 4.0, 4.0)
    };
    let mut last = -1.0;
    for cents in [0.0, 2.0, 5.0, 12.0, 25.0, 50.0] {
        let (l, r) = play(cents);
        let part = |l: &[f32], r: &[f32]| {
            let (m, s): (Vec<f32>, Vec<f32>) = l.iter().zip(r).map(|(a, b)| (a + b, a - b)).unzip();
            100.0 * rms(&s) / (rms(&m) + rms(&s))
        };
        let (wide, bass) = (part(&l, &r), part(&below(&l, 110.0), &below(&r, 110.0)));
        let lean = db(rms(&l) / rms(&r));
        println!(" load detune {cents:>2} ct: width {wide:>2.0} %, below 110 Hz {bass:.0} %; left against right {lean:+.1} dB");
        assert!(wide > last && wide < 48.0 && bass < 12.0 && lean.abs() < 1.0);
        assert!(cents > 0.0 || l == r, "not mono without detune");
        last = wide + 0.5;
    }
}

/// Between the corners the sound neither swells nor dips, whatever Detune says.
#[test]
fn mixed_corners_hold_their_level() {
    let mut worst = 0.0f32;
    for set in 0..10 {
        let mut most = 0.0f32;
        for (x, y) in [(0.5, 0.5), (0.0, 0.5), (0.5, 1.0), (0.3, 0.7)] {
            let mut rig = still(x, y);
            rig.set(&[("waves", set as f32), ("detune", 12.0)]);
            let (l, r) = rig.note(48, 0.8, 4.0, 4.0);
            most = most.max(swing(&(l[4_800..].to_vec(), r[4_800..].to_vec()), 4_800));
        }
        println!(" load set {set}: level moves by {most:.1} dB while a mixed note is held");
        worst = worst.max(most);
    }
    assert!(worst < 3.0);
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
    assert!(worst < 5.0);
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

/// Pressing for Path speed also works in time with the song: twice the pace, still on the beat.
#[test]
fn pressure_doubles_a_walk_in_time() {
    let repeats = |p: f32| {
        let mut rig = still(0.1, 0.1);
        rig.set(&[("path", 1.0), ("path_time", 520.0), ("path_sync", 1.0), ("press_to", 4.0), ("press", 0.34)]);
        let z = vec![0.0; 120_000];
        let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(9_600, 57, p)]).0;
        let level = |at: usize| db(goertzel(&y[at..at + 2_400], 440.0, SR));
        // Half a beat later: the same place at double pace, another one otherwise.
        (0..4).map(|k| (level(48_000 + k * 3_000) - level(60_000 + k * 3_000)).abs()).fold(0.0f32, f32::max)
    };
    let (rest, pressed) = (repeats(0.0), repeats(1.0));
    println!(" load second harmonic half a beat later: {rest:.1} dB away untouched, {pressed:.2} dB pressed");
    assert!(rest > 3.0 && pressed < 0.3);
}

/// A movement turns Tune while a note is held: the pitch goes there, without a click.
#[test]
fn tune_reaches_a_held_note() {
    let mut rig = still(0.0, 1.0);
    rig.set(&[("press", 0.0)]);
    let mut m = Movement::default();
    m.connect(Source::Pressure, rig.shared.index_of("tune").unwrap(), 0.25);
    rig.shared.set_movement(m);
    let z = vec![0.0; 120_000];
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(48_000, 57, 1.0)]).0;
    let (before, after) = (cents(partial_hz(&y[9_600..45_000], 220.0, 1.0, SR), 220.0), cents(partial_hz(&y[72_000..], 440.0, 1.0, SR), 440.0));
    let step = step(&y[47_000..60_000]) / step(&y[72_000..]);
    println!(" load A3 {before:+.2} ct; an octave up {after:+.2} ct; largest step on the way {step:.2} times the held sound's");
    assert!(before.abs() < 0.5 && after.abs() < 0.5 && step < 1.2);
}

/// Played without pressure, the swell preset is quiet but there.
#[test]
fn the_swell_is_heard_without_pressure() {
    let play = |p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset("Pressed choir");
        let z = vec![0.0; 96_000];
        db(rms(&rig.run(&z, &z, None, &[on(0, 48, 0.8), press(9_600, 48, p)]).0[48_000..]))
    };
    let (rest, full) = (play(0.0), play(1.0));
    println!(" load Pressed choir: {rest:.1} dB untouched, {full:.1} dB pressed");
    assert!(rest > -40.0 && (10.0..20.0).contains(&(full - rest)));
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

/// Hosts store automation by a parameter's place in the list, so new ones only go to the end.
#[test]
fn old_parameters_keep_their_place() {
    let old = "x y waves path path_time cutoff detune release sw_wave se_wave nw_wave ne_wave sw_tune se_tune nw_tune ne_tune path_mode path_sync wander press_to press slide_to slide velocity attack decay sustain resonance filter_env voices glide space level p1_x p1_y p2_x p2_y p3_x p3_y p4_x p4_y";
    for (i, id) in old.split(' ').enumerate() {
        assert_eq!(PLUGIN.def.params[i].id, id);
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
        rig.set(&[("attack", 1.0), ("release", 10.0), ("space", 0.0)]);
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
