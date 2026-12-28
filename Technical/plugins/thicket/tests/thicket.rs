use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, partial_hz, spectrum};
use ct_thicket::PLUGIN;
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
/// One steady setting without anything that moves by itself.
fn still(extra: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("wind", 0.0), ("flare", 0.0), ("branch", 0.0), ("graft", 0.0), ("herd", 0.0), ("root", 0.0), ("space", 0.0), ("calm", 0.0)]);
    rig.set(&[("sustain", 1.0), ("attack", 1.0), ("velocity", 0.0), ("cutoff", 18_000.0), ("resonance", 0.0)]);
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

/// How much of a sound repeats after `period` samples: 1 = everything, 0 = nothing.
fn repeats(x: &[f32], period: f32) -> f32 {
    let (i, f) = (period as usize, period.fract());
    let n = x.len() - i - 2;
    let (mut xy, mut xx, mut yy) = (0.0f64, 0.0f64, 0.0f64);
    for k in 0..n {
        let y = (x[k + i] + f * (x[k + i + 1] - x[k + i])) as f64;
        let x = x[k] as f64;
        (xy, xx, yy) = (xy + x * y, xx + x * x, yy + y * y);
    }
    (xy / (xx * yy).sqrt()) as f32
}

/// The main claim: from purr to storm, on every key, also after a bend, the pitch holds.
#[test]
fn chaos_stays_in_tune() {
    let mut worst = 0.0f32;
    for edge in [0.0, 0.3, 0.45, 0.6, 0.8, 1.0] {
        let mut here = 0.0f32;
        for key in [28, 48, 69, 93] {
            let z = vec![0.0; 192_000];
            let bend = Timed { at: 96_000, note: Note::Bend { semis: 7.0, ch: 0, key: Some(key) } };
            let y = still(&[("edge", edge)]).run(&z, &z, None, &[on(0, key, 0.8), bend]).0;
            let up = hz(key) * 2f32.powf(7.0 / 12.0);
            here = here.max(cents(partial_hz(&y[9_600..95_000], hz(key), 1.0, SR), hz(key)).abs());
            here = here.max(cents(partial_hz(&y[105_600..191_000], up, 1.0, SR), up).abs());
        }
        println!(" load edge {edge:.2}: at most {here:.2} cents off over four keys and bends");
        worst = worst.max(here);
    }
    assert!(worst < 5.0);
}

/// Leash is a choice: at its default the pitch of every quarter second is right even in a storm,
/// near zero the same storm strays.
#[test]
fn leash_lets_go() {
    let spread = |leash: f32| {
        let y = still(&[("edge", 0.95), ("leash", leash)]).note(57, 0.8, 4.0, 4.0).0;
        let far: Vec<f32> = y[24_000..].chunks_exact(12_000).map(|w| cents(partial_hz(w, hz(57), 6.0, SR), hz(57))).collect();
        far.iter().fold(0.0f32, |a, c| a.max(c.abs()))
    };
    let (held, middle, free) = (spread(0.85), spread(0.4), spread(0.0));
    println!(" load farthest quarter second of a storm: {held:.1} cents at Leash 85 %, {middle:.1} at 40 %, {free:.1} at 0 %");
    assert!(held < 15.0 && free > 25.0);
}

/// Purr repeats every cycle, growl every second one, storm never.
#[test]
fn edge_goes_from_purr_to_storm() {
    let p = SR / hz(57);
    let see = |edge: f32| {
        let y = still(&[("edge", edge), ("bite", 0.5)]).note(57, 0.8, 1.6, 1.6).0;
        [1.0, 2.0, 4.0].map(|k| repeats(&y[24_000..], k * p))
    };
    let (purr, growl, storm) = (see(0.2), see(0.42), see(0.95));
    println!(" load alike after 1, 2 and 4 cycles: purr {purr:.3?}, growl {growl:.3?}, storm {storm:.3?}");
    assert!(purr[0] > 0.999 && growl[0] < 0.97 && growl[1] > 0.995 && storm.iter().all(|r| *r < 0.93));
}

/// Loudness holds while Edge, Bite and the key change.
#[test]
fn level_holds() {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for edge in [0.0, 0.35, 0.6, 1.0] {
        for bite in [0.0, 0.5, 1.0] {
            let v = db(rms(&still(&[("edge", edge), ("bite", bite)]).note(50, 0.8, 1.0, 1.0).0[9_600..]));
            (lo, hi) = (lo.min(v), hi.max(v));
        }
    }
    println!(" load over Edge and Bite the level moves {:.1} dB", hi - lo);
    assert!(hi - lo < 5.0);
}

/// Loudness as the ear weighs it, in dB.
fn loudness(x: &[f32]) -> f32 {
    let mut m = ct_dsp::meter::LoudnessMeter::new();
    m.prepare(SR);
    x.iter().for_each(|v| m.tick(*v, *v));
    m.integrated().unwrap_or(-99.0)
}

/// Bite spreads a note upwards, and the filter then takes away what it spread. The level must not
/// go with it: the knob, a press or a slide should change the colour.
#[test]
fn bite_keeps_the_level() {
    let mut worst = 0.0f32;
    for edge in [0.2, 0.42, 0.9] {
        for cutoff in [900.0, 3_200.0, 12_000.0] {
            for key in [36, 50, 64] {
                let level: Vec<f32> = (0..=4)
                    .map(|b| loudness(&still(&[("edge", edge), ("cutoff", cutoff), ("bite", b as f32 * 0.25)]).note(key, 0.8, 1.2, 1.2).0[9_600..]))
                    .collect();
                let off = level.iter().map(|v| (v - level[0]).abs()).fold(0.0, f32::max);
                worst = worst.max(off);
                println!(" edge {edge:.2}, cutoff {cutoff:>6.0}, key {key}: {}", level.iter().map(|v| format!("{v:.1} ")).collect::<String>());
            }
        }
    }
    println!(" load Bite from end to end moves the loudness by {worst:.1} dB at most, over three edges, cutoffs and keys");
    assert!(worst < 3.0);
}

/// A purring high note has nothing between its harmonics.
#[test]
fn alias_floor() {
    let mut worst = -200.0f32;
    for (key, bite) in [(72, 1.0), (84, 1.0), (96, 1.0), (96, 0.0)] {
        let y = still(&[("edge", 0.25), ("bite", bite)]).note(key, 0.8, 1.2, 1.2).0;
        let floor = alias_floor_db(&y[19_200..51_968], hz(key), SR, 20_000.0);
        println!(" load key {key}, bite {bite}: alias floor {floor:.0} dB");
        worst = worst.max(floor);
    }
    assert!(worst < -60.0);
}

/// The two sides of a stormy note are strangers unless Herd pulls them together. Not measured at an
/// Edge of 76 or 89 %: there both sides repeat the same few turns and may fall together by chance.
#[test]
fn herd_gathers_the_sides() {
    let alike = |edge: f32, herd: f32| {
        let (l, r) = still(&[("edge", edge), ("herd", herd), ("bite", 0.5)]).note(45, 0.8, 2.0, 2.0);
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
        let (l, r) = (&l[48_000..], &r[48_000..]);
        dot(l, r) / (dot(l, l) * dot(r, r)).sqrt()
    };
    let (purr, wild, held) = (alike(0.2, 0.0), alike(0.83, 0.0), alike(0.83, 1.0));
    println!(" load left and right are alike: purr {purr:.3}, storm {wild:.3}, storm with Herd {held:.3}");
    assert!(purr > 0.99 && wild < 0.95 && held > 0.99);
}

/// Extreme jumps of every main knob must neither blow up nor click.
#[test]
fn jumps_are_bounded() {
    let z = vec![0.0; 2_400];
    let base: &[(&str, f32)] = &[("branch", 0.6), ("graft", 1.0), ("bite", 0.6)];
    // The same two notes held still, at the brightest settings that the jumps visit.
    let y = vec![0.0; 28_800];
    let held = [(0.0, 0.0), (0.0, 1.0), (0.5, 1.0), (1.0, 1.0)].map(|(edge, graft)| step(&{
        let mut rig = still(base);
        rig.set(&[("edge", edge), ("graft", graft), ("bite", 1.0)]);
        rig.run(&y, &y, None, &[on(0, 45, 0.8), on(0, 88, 0.8)]).0
    }));
    let loudest = held.into_iter().fold(0.0, f32::max);
    let mut rig = still(base);
    let mut y = rig.run(&z, &z, None, &[on(0, 45, 0.8), on(0, 88, 0.8)]).0;
    for k in 0..60 {
        for (n, id) in ["edge", "bite", "graft", "herd", "leash"].iter().enumerate() {
            rig.shared.store_plain(rig.shared.index_of(id).unwrap(), if (k >> n) & 1 == 0 { 1.0 } else { 0.0 });
        }
        rig.shared.store_plain(rig.shared.index_of("interval").unwrap(), (k % 6) as f32);
        y.extend(rig.run(&z, &z, None, &[]).0);
    }
    let r = step(&y) / loudest;
    println!(" load jumping five knobs and the interval 60 times: peak {:.1} dBFS, largest step {r:.2} times a still sound", db(peak(&y)));
    assert!(peak(&y) < 1.0 && r < 1.6);
}

/// Pressing one of two notes changes that note alone.
#[test]
fn pressure_is_per_note() {
    let z = vec![0.0; 72_000];
    let run = |keys: &[u8], who: bool| {
        let ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, 0.8)).chain(who.then(|| press(12_000, keys[0], 1.0))).collect();
        still(&[]).run(&z, &z, None, &ev).0
    };
    let sum: Vec<f32> = run(&[48], true).iter().zip(run(&[55], false)).map(|(a, b)| a + b).collect();
    let both = run(&[48, 55], true);
    let diff: Vec<f32> = both.iter().zip(&sum).map(|(a, b)| a - b).collect();
    let leak = db(rms(&diff[24_000..]) / rms(&both[24_000..]));
    println!(" load pressing one of two notes changes the other by {leak:.0} dB");
    assert!(leak < -80.0);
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

/// High keys and a full storm need more steps per sample: the dearest case.
#[test]
fn high_storms_are_affordable() {
    let mut rig = still(&[("edge", 1.0), ("branch", 0.6), ("graft", 0.5), ("interval", 5.0), ("space", 0.3)]);
    let z = vec![0.0; 96_000];
    let ev: Vec<Timed> = [72, 76, 79, 84, 88, 91, 96, 100].iter().map(|k| on(0, *k, 0.8)).collect();
    rig.run(&z[..4_800], &z[..4_800], None, &ev);
    let start = cpu_seconds();
    rig.run(&z, &z, None, &[]);
    let load = (cpu_seconds() - start) / 2.0 * 100.0;
    println!(" load eight notes from C5 to E7 in a full storm, Branch two octaves up: {load:.1} %");
    assert!(load < 40.0);
}

/// Not a test: more views, into the folder named by CT_SCREENSHOTS.
#[test]
#[ignore = "draws pictures"]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("thicket_{}.png", p.name.replace(' ', "_")));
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
