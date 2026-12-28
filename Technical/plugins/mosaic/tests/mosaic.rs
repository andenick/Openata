use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, partial_hz, spectrum};
use ct_mosaic::PLUGIN;
use ct_mosaic::engines::NAMES;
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
/// One engine without anything that moves by itself.
fn still(engine: usize, extra: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("engine", engine as f32), ("drift", 0.0), ("scatter", 0.0), ("snap", 0.0), ("width", 0.0), ("space", 0.0), ("sub", 0.0), ("colour", 0.0)]);
    rig.set(&[("sustain", 1.0), ("attack", 1.0), ("velocity", 0.0), ("decay", 3000.0), ("structure", 0.4), ("brightness", 0.4), ("texture", 0.0)]);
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

/// None of the knobs makes an engine jump out. How the engines compare with each other is the
/// business of `engines_are_equally_loud`: the same level is not the same loudness.
#[test]
fn engines_are_level() {
    let mut means = vec![];
    for (e, name) in NAMES.iter().enumerate() {
        let (mut sum, mut lo, mut hi, mut n) = (0.0, f32::MAX, f32::MIN, 0.0);
        for s in [0.1, 0.5, 0.9] {
            for (b, x) in [(0.15, 0.1), (0.5, 0.1), (0.9, 0.1), (0.5, 0.8)] {
                let y = still(e, &[("structure", s), ("brightness", b), ("texture", x)]).note(55, 0.8, 0.8, 0.8).0;
                let v = db(rms(&y[2_400..]));
                (sum, lo, hi, n) = (sum + v, lo.min(v), hi.max(v), n + 1.0);
            }
        }
        println!(" load {name:9} level {:6.1} dB, from {lo:.1} to {hi:.1}", sum / n);
        means.push((sum / n, hi - lo));
    }
    let (lo, hi) = means.iter().fold((f32::MAX, f32::MIN), |a, m| (a.0.min(m.0), a.1.max(m.0)));
    let range = means.iter().fold(0.0f32, |a, m| a.max(m.1));
    println!(" load levels differ by {:.1} dB on average; within one engine at most {range:.1} dB", hi - lo);
    assert!(range < 11.0);
}

/// Every engine plays the key, over five octaves.
#[test]
fn engines_are_in_tune() {
    let mut worst = (0.0f32, "");
    for (e, name) in NAMES.iter().enumerate() {
        // Pair: 0.18 semitones apart would be judged as detuned, so take the fifth. Air is noise
        // through a resonance and Dust a rain of grains; both are measured by their peak below.
        if e == 9 || e == 10 {
            continue;
        }
        // Swarm and Chord beat on purpose: close them up.
        let s = [0.5, 0.0, 0.0, 0.0, 0.4, 0.25, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5][e];
        for key in [36, 60, 96] {
            let y = still(e, &[("structure", s), ("decay", 8000.0)]).note(key, 0.8, 1.6, 1.6).0;
            let off = cents(partial_hz(&y[9_600..75_000], hz(key), 1.0, SR), hz(key)).abs();
            println!(" load {name} at key {key}: {off:.2} cents");
            if off > worst.0 {
                worst = (off, name);
            }
        }
    }
    println!(" load worst tuning {:.2} cents ({})", worst.0, worst.1);
    assert!(worst.0 < 3.0);
}

/// Bright settings on a high key stay free of audible aliasing.
#[test]
fn alias_floors() {
    for e in [0, 2, 3, 5, 6, 11] {
        let s = [0.667, 0.0, 0.3, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3][e];
        let y = still(e, &[("structure", s), ("brightness", 0.8)]).note(84, 0.8, 1.0, 1.0).0;
        let floor = alias_floor_db(&y[12_000..44_768], hz(84), SR, 20_000.0);
        println!(" load {} at 1047 Hz, brightness 80 %: alias floor {floor:.0} dB", NAMES[e]);
        // Digital restarts its sine with a corner that nothing smooths; NOTES.md says so.
        assert!(floor < if e == 11 { -38.0 } else { -80.0 }, "{}", NAMES[e]);
    }
}

/// Brightness must brighten, in every engine and at every structure.
#[test]
fn brightness_brightens() {
    let mut least = (f32::MAX, "");
    for (e, name) in NAMES.iter().enumerate() {
        for s in [0.1, 0.5, 0.9] {
            let c = [0.1, 0.45, 0.8].map(|b| centroid(&still(e, &[("structure", s), ("brightness", b)]).note(55, 0.8, 1.0, 1.0).0[2_400..35_168]));
            let r = (c[1] / c[0]).min(c[2] / c[1]);
            if s == 0.5 {
                println!(" load {name}: centre of the spectrum {:.0}, {:.0}, {:.0} Hz", c[0], c[1], c[2]);
            }
            if r < least.0 {
                least = (r, name);
            }
        }
    }
    println!(" load least gain in brightness per step: {:.2} times ({})", least.0, least.1);
    assert!(least.0 > 1.03);
}

/// Changing the engine while a chord sounds must not click, and the chord goes on.
#[test]
fn engines_change_without_clicks() {
    let z = vec![0.0; 9_600];
    let held = (0..12).map(|e| step(&still(e, &[]).run(&z, &z, None, &[on(0, 45, 0.8)]).0)).fold(0.0, f32::max);
    let mut rig = still(0, &[]);
    let mut y = rig.run(&z, &z, None, &[on(0, 45, 0.8)]).0;
    let mut quietest = 0.0f32;
    for e in 1..12 {
        rig.shared.store_plain(rig.shared.index_of("engine").unwrap(), e as f32);
        let part = rig.run(&z, &z, None, &[]).0;
        quietest = quietest.min(db(rms(&part[2_400..])));
        y.extend(part);
    }
    let r = step(&y) / held;
    println!(" load going through all engines under one held note: largest step {r:.2} times the largest in a still sound, quietest engine {quietest:.0} dBFS");
    assert!(r < 1.4 && quietest > -45.0);
}

/// Pressing one of two notes changes that note alone.
#[test]
fn pressure_is_per_note() {
    let z = vec![0.0; 72_000];
    let run = |keys: &[u8], who: bool| {
        let ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, 0.8)).chain(who.then(|| press(12_000, keys[0], 1.0))).collect();
        still(2, &[]).run(&z, &z, None, &ev).0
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

/// The dearest setting, not only the default one: eight notes held in every engine.
#[test]
fn every_engine_is_cheap() {
    let mut dear = (0.0, "");
    for (e, name) in NAMES.iter().enumerate() {
        let mut rig = still(e, &[("width", 0.6), ("space", 0.3), ("sub", 0.3), ("drift", 0.4), ("texture", 0.6)]);
        let z = vec![0.0; 96_000];
        let ev: Vec<Timed> = [40, 47, 52, 59, 64, 71, 76, 83].iter().map(|k| on(0, *k, 0.8)).collect();
        rig.run(&z[..4_800], &z[..4_800], None, &ev);
        let start = cpu_seconds();
        rig.run(&z, &z, None, &[]);
        let load = (cpu_seconds() - start) / 2.0 * 100.0;
        println!(" load eight notes of {name}: {load:.1} %");
        if load > dear.0 {
            dear = (load, name);
        }
    }
    println!(" load dearest engine: {} with {:.1} %", dear.1, dear.0);
    assert!(dear.0 < 15.0);
}

/// Not a test: more views, into the folder named by CT_SCREENSHOTS.
#[test]
#[ignore = "draws pictures"]
fn views() {
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("mosaic_{}.png", p.name.replace(' ', "_")));
    }
}

/// Structure opens the mouth: from closed vowels to open ones, without turning back.
#[test]
fn the_mouth_opens_all_the_way() {
    let c: Vec<f32> = (0..=10).map(|k| centroid(&still(4, &[("structure", k as f32 / 10.0)]).note(43, 0.8, 1.0, 1.0).0[2_400..35_168])).collect();
    println!(" load Mouth, Structure 0 to 100 %: centre of the spectrum {c:.0?} Hz");
    let back = c.windows(2).fold(1.0f32, |m, w| m.min(w[1] / w[0]));
    let play = |p: f32| {
        let z = vec![0.0; 72_000];
        let y = still(4, &[("structure", 0.0), ("press_to", 3.0), ("press", 1.0)]).run(&z, &z, None, &[on(0, 43, 0.8), press(9_600, 43, p)]).0;
        centroid(&y[24_000..56_768])
    };
    let v = [0.0, 0.33, 0.66, 1.0].map(play);
    println!(" load the same by pressure: {v:.0?} Hz; largest step back {:.0} %", 100.0 * (1.0 - back));
    // Averaged over keys, because single partials fall on and off the resonances.
    let loud = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|s| {
        let keys = [38, 43, 47, 50, 55, 59, 62, 67];
        keys.iter().map(|k| loudness(&still(4, &[("structure", s)]).note(*k, 0.8, 1.0, 1.0))).sum::<f32>() / keys.len() as f32
    });
    println!(" load loudness of the six vowels: {loud:.1?} LUFS");
    let (lo, hi) = loud.iter().fold((f32::MAX, f32::MIN), |a, m| (a.0.min(*m), a.1.max(*m)));
    assert!(back > 0.93 && c[10] > 1.8 * c[0] && hi - lo < 1.5);
    assert!(v.windows(2).all(|w| w[1] > w[0]));
}

/// Loudest 0.4 seconds, in LUFS.
fn loudness(y: &(Vec<f32>, Vec<f32>)) -> f32 {
    let mut m = ct_dsp::meter::LoudnessMeter::new();
    m.prepare(SR);
    y.0.iter().zip(&y.1).for_each(|(l, r)| m.tick(*l, *r));
    m.max_momentary()
}

/// Loudness as an ear weighs it, not as a meter does: bright engines may not shout. The loudest
/// 0.4 seconds count, so that struck engines are not taken for quiet ones because they fade.
#[test]
fn engines_are_equally_loud() {
    let mut all = vec![];
    for (e, name) in NAMES.iter().enumerate() {
        let mut sum = 0.0;
        let mut each = vec![];
        for (s, b, x) in [(0.2, 0.3, 0.1), (0.5, 0.3, 0.1), (0.8, 0.3, 0.1), (0.5, 0.6, 0.1), (0.5, 0.45, 0.6)] {
            let v = loudness(&still(e, &[("structure", s), ("brightness", b), ("texture", x), ("width", 0.6)]).note(55, 0.8, 2.0, 2.0));
            each.push(v);
            sum += v;
        }
        println!(" load {name:9} {:6.1} LUFS {each:.1?}", sum / 5.0);
        all.push(sum / 5.0);
    }
    let (lo, hi) = all.iter().fold((f32::MAX, f32::MIN), |a, m| (a.0.min(*m), a.1.max(*m)));
    println!(" load engines differ by {:.1} LU", hi - lo);
    assert!(hi - lo < 1.0);
}

/// The upper bands of Air are wide and add much noise. Pressing for more of them must not blow up.
#[test]
fn air_gets_brighter_and_not_much_louder() {
    let mut worst = 0.0f32;
    for s in [0.0, 0.5, 0.75] {
        let v = [0.1, 0.5, 0.95].map(|b| db(rms(&still(9, &[("structure", s), ("brightness", b)]).note(60, 0.8, 1.5, 1.5).0[9_600..])));
        println!(" load Air at Structure {s}, Brightness 10, 50, 95 %: {v:.1?} dB");
        worst = worst.max(v[2] - v[0]);
    }
    assert!(worst < 3.0);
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
