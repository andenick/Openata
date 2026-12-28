use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz, spectrum};
use ct_orbit::terrain::terrains;
use ct_orbit::{PLUGIN, Path};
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
/// A steady mono orbit that does not travel, turn or fall.
fn still(extra: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("travel", 0.0), ("spin", 0.0), ("fall", 0.0), ("width", 0.0), ("space", 0.0), ("sustain", 1.0), ("attack", 1.0), ("velocity", 0.0)]);
    rig.set(extra);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()))
}
/// Centre of the spectrum in Hz.
fn centroid(x: &[f32]) -> f32 {
    let s = spectrum(x);
    let (a, b) = s.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, m)| (a + i as f64 * m * m, b + m * m));
    (a / b * SR as f64 / x.len() as f64) as f32
}

/// On every terrain the played note is there and in tune, also after a bend.
#[test]
fn in_tune_everywhere() {
    let (mut worst, mut weakest) = (0.0f32, 0.0f32);
    for land in 0..8 {
        for (key, size) in [(31, 0.4), (60, 0.2), (91, 0.1)] {
            let mut rig = still(&[("terrain", land as f32), ("size", size)]);
            let z = vec![0.0; 84_000];
            let bend = Timed { at: 42_000, note: Note::Bend { semis: -5.0, ch: 0, key: Some(key) } };
            let y = rig.run(&z, &z, None, &[on(0, key, 0.8), bend]).0;
            let down = hz(key) * 2f32.powf(-5.0 / 12.0);
            worst = worst.max(cents(partial_hz(&y[6_000..41_000], hz(key), 1.0, SR), hz(key)).abs());
            worst = worst.max(cents(partial_hz(&y[48_000..83_000], down, 1.0, SR), down).abs());
            weakest = weakest.min(db(goertzel(&y[6_000..38_768], hz(key), SR) / rms(&y[6_000..38_768])));
        }
    }
    println!(" load 8 terrains, 3 keys, before and after a bend: at most {worst:.3} cents off; fundamental at least {weakest:.1} dB of the whole");
    assert!(worst < 0.5 && weakest > -14.0);
}

/// The land is worn down as notes rise, so that the wave stays below the top of the band.
#[test]
fn alias_floor() {
    let mut worst = -200.0f32;
    for (key, land) in [(71, 7), (83, 3), (95, 1), (95, 4)] {
        let y = still(&[("terrain", land as f32), ("size", 0.35), ("loops", 0.6), ("petals", 5.0), ("erosion", 0.0), ("body", 0.0)]).note(key, 0.8, 1.0, 1.0).0;
        let floor = alias_floor_db(&y[12_000..44_768], hz(key), SR, 20_000.0);
        println!(" load terrain {land} at {:.0} Hz: alias floor {floor:.0} dB", hz(key));
        worst = worst.max(floor);
    }
    assert!(worst < -60.0);
}

/// Size, place and terrain change the tone, not the loudness.
#[test]
fn level_holds() {
    let level = |s: &[(&str, f32)]| db(rms(&still(s).note(60, 0.8, 0.3, 0.3).0[4_800..]));
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for land in 0..8 {
        for (size, east) in [(0.03, 0.1), (0.15, 0.5), (0.45, 0.8)] {
            let v = level(&[("terrain", land as f32), ("size", size), ("east", east)]);
            (lo, hi) = (lo.min(v), hi.max(v));
        }
    }
    println!(" load over 8 terrains, 3 sizes and places the level moves {:.1} dB", hi - lo);
    assert!(hi - lo < 4.0);
}

/// Pressing widens one orbit: the other note must not notice.
#[test]
fn pressure_widens_one_orbit() {
    let z = vec![0.0; 72_000];
    let run = |keys: &[u8], who: Option<u8>| {
        let ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, 0.8)).chain(who.map(|k| press(12_000, k, 1.0))).collect();
        still(&[("size", 0.12), ("erosion", 0.4)]).run(&z, &z, None, &ev).0
    };
    let both = run(&[48, 55], Some(48));
    let sum: Vec<f32> = run(&[48], Some(48)).iter().zip(run(&[55], None)).map(|(a, b)| a + b).collect();
    let diff: Vec<f32> = both.iter().zip(&sum).map(|(a, b)| a - b).collect();
    let leak = db(rms(&diff[24_000..]) / rms(&both[24_000..]));
    let (before, after) = (centroid(&run(&[48], None)[36_000..68_768]), centroid(&run(&[48], Some(48))[36_000..68_768]));
    println!(" load pressed note moves its centre from {before:.0} to {after:.0} Hz; the other note is untouched to {leak:.0} dB");
    assert!(leak < -90.0 && after > before * 1.3);
}

/// Moving everything at once must not jump: compare the largest step with the brightest still sound.
#[test]
fn moves_are_smooth() {
    let z = vec![0.0; 96_000];
    for (id, a, b) in [("size", 0.05, 0.3), ("east", 0.1, 0.9), ("loops", 0.0, 1.0), ("terrain", 0.0, 4.0), ("petals", 2.0, 7.0)] {
        let held = |v: f32| step(&still(&[(id, v)]).run(&z[..12_000], &z[..12_000], None, &[on(0, 45, 0.8)]).0[7_000..]);
        let loudest = (0..16).map(|k| held(a + (b - a) * k as f32 / 15.0)).fold(0.0, f32::max);
        let mut rig = still(&[(id, a)]);
        let mut y = rig.run(&z[..24_000], &z[..24_000], None, &[on(0, 45, 0.8)]).0;
        for k in 0..20 {
            // Knob steps every 50 ms, as from an encoder.
            let i = rig.shared.index_of(id).unwrap();
            rig.shared.store_plain(i, if k % 2 == 0 { b } else { a });
            y.extend(rig.run(&z[..2_400], &z[..2_400], None, &[]).0);
        }
        let r = step(&y[12_000..]) / loudest;
        println!(" load jumping {id} between {a} and {b}: largest step {r:.2} times the still sound");
        assert!(r < 1.6, "{id}");
    }
}

/// The default patch as it is played.
#[test]
fn level_and_dynamics() {
    let z = vec![0.0; 72_000];
    let play = |keys: &[u8], vel: f32, p: f32| {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        let ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, vel)).chain(keys.iter().map(|k| press(9_600, *k, p))).collect();
        rig.run(&z, &z, None, &ev).0
    };
    let (one, four) = (db(peak(&play(&[60], 0.8, 0.0))), db(peak(&play(&[48, 60, 64, 67], 1.0, 1.0))));
    let bright = |vel, p| centroid(&play(&[55], vel, p)[19_200..51_968]);
    let (soft, hard, pressed) = (bright(0.25, 0.0), bright(1.0, 0.0), bright(0.25, 1.0));
    println!(" load one note peaks at {one:.1} dBFS, four hard pressed ones at {four:.1}; centre of the spectrum: soft {soft:.0} Hz, hard {hard:.0} Hz, soft but pressed {pressed:.0} Hz");
    assert!((-18.0..-9.0).contains(&one) && four < 0.0);
    assert!(hard > soft * 1.2 && pressed > soft * 1.2);
}

/// The land is turned up where it is flat, or a small orbit there would be silent. A note thrown
/// from flat ground onto a hill, by a finger, a knob or a movement, must not take that gain along.
#[test]
fn leaving_flat_ground_does_not_shout() {
    let z = vec![0.0; 24_000];
    let (mut worst, mut loudest) = (0.0f32, 0.0f32);
    for (k, land) in terrains().iter().enumerate() {
        // The flattest and the steepest place for a small orbit.
        let steep = |x: f32, y: f32| Path::new([x, y], 0.02, 1.0, 0.0, 0.0).survey(land, 3, 0.5).dev;
        let places: Vec<[f32; 2]> = (0..400).map(|i| [(i % 20) as f32 / 20.0, (i / 20) as f32 / 20.0]).collect();
        let by = |a: &&[f32; 2], b: &&[f32; 2]| steep(a[0], a[1]).total_cmp(&steep(b[0], b[1]));
        let (flat, hill) = (places.iter().min_by(by).unwrap(), places.iter().max_by(by).unwrap());
        for (from, to) in [((flat, 0.01), (hill, 0.01)), ((flat, 0.01), (hill, 0.5)), ((flat, 0.01), (flat, 0.5))] {
            let set = |(at, size): (&[f32; 2], f32)| [("terrain", k as f32), ("erosion", 0.1), ("east", at[0]), ("north", at[1]), ("size", size)];
            let held = |s: (&[f32; 2], f32)| peak(&still(&set(s)).run(&z, &z, None, &[on(0, 45, 0.8)]).0);
            let calm = held(from).max(held(to));
            let mut rig = still(&set(from));
            let mut y = rig.run(&z, &z, None, &[on(0, 45, 0.8)]).0;
            for n in 0..12 {
                for (id, v) in set(if n % 2 == 0 { to } else { from }) {
                    rig.shared.store_plain(rig.shared.index_of(id).unwrap(), v);
                }
                // Odd lengths, so that the jumps meet the wave at different places.
                y.extend(rig.run(&z[..2_477], &z[..2_477], None, &[]).0);
            }
            worst = worst.max(peak(&y) / calm);
            loudest = loudest.max(peak(&y));
        }
    }
    println!(" load thrown from flat ground onto hills, one note peaks {:+.1} dB above the same note held, at most {:.1} dBFS", db(worst), db(loudest));
    assert!(db(worst) < 4.0 && db(loudest) < -4.0);
}

/// Four hands' worth of everything: random jumps of place, size, terrain and touch.
#[test]
fn nothing_runs_away_under_the_hands() {
    let mut rng = Rng(77);
    let mut loudest = 0.0f32;
    let z = vec![0.0; 1_900];
    for land in 0..8 {
        let mut rig = still(&[("terrain", land as f32), ("fall", 2.0), ("slide", 1.0), ("press", 1.0), ("velocity", 1.0), ("width", 1.0)]);
        let keys = [36, 43, 55, 64];
        rig.run(&z, &z, None, &keys.map(|k| on(0, k, 1.0)));
        for _ in 0..80 {
            for id in ["size", "east", "north", "loops", "erosion", "stretch"] {
                rig.shared.store_norm(rig.shared.index_of(id).unwrap(), if rng.next_f32() < 0.3 { 0.0 } else { rng.next_f32() });
            }
            let ev: Vec<Timed> = keys.iter().flat_map(|k| [press(0, *k, rng.next_f32()), Timed { at: 0, note: Note::Timbre { v: rng.next_f32(), ch: 0, key: Some(*k) } }]).collect();
            loudest = loudest.max(peak(&rig.run(&z, &z, None, &ev).0));
        }
    }
    println!(" load four notes under random hands peak at {:+.1} dBFS", db(loudest));
    assert!(db(loudest) < 5.0);
}

/// Not a test: more views, into the folder named by CT_SCREENSHOTS.
#[test]
#[ignore = "draws pictures"]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("orbit_{}.png", p.name.replace(' ', "_")));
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
