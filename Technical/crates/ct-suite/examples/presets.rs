//! Checks and measures a plugin's presets.json as it is on disk.
//! usage: presets <slug> ["Preset name"]

use ct_analysis::analyse;
use ct_core::{Entry, Kind, Note, PluginDef, Timed};
use ct_test::{Rig, db, music, on, peak, phrase, rms};

const SR: f32 = 48_000.0;
const SECS: f32 = 6.0;

fn render(d: &'static PluginDef, e: &Entry, press: f32) -> (Vec<f32>, Vec<f32>, bool) {
    let mut rig = Rig::new(d, SR);
    for (i, v) in e.sound.knobs.iter().enumerate() {
        rig.shared.store_norm(i, *v);
    }
    rig.shared.set_movement(e.sound.movement);
    rig.shared.snap.store(true, std::sync::atomic::Ordering::Relaxed);
    rig.block = 128;
    let (l, r) = if d.kind == Kind::Effect {
        let (l, r) = music(SR, SECS, 11);
        let side = d.sidechain.then(|| music(SR, SECS, 18));
        rig.run(&l, &r, side.as_ref().map(|(a, b)| (&a[..], &b[..])), &[])
    } else {
        // Two bars of chords, then one long note that shows attack, movement and pressure.
        let z = vec![0.0; (SR * SECS) as usize];
        let mut ev = phrase(SR, 2.0);
        let at = (2.5 * SR) as u32;
        ev.push(on(at, 48, 0.8));
        if press > 0.0 {
            ev.extend((0..40).map(|k| Timed { at: at + 14_400 + k * 480, note: Note::Pressure { v: press * (k + 1) as f32 / 40.0, ch: 0, key: Some(48) } }));
        }
        rig.run(&z, &z, None, &ev)
    };
    let bad = rig.shared.viz.faults.load(std::sync::atomic::Ordering::Relaxed) > 0;
    (l, r, bad)
}

/// Level in dB in steps of 50 ms.
fn levels(x: &[f32]) -> Vec<f32> {
    x.chunks(2_400).map(|c| db(rms(c).max(1e-6))).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(p) = args.first().and_then(|s| ct_registry::find(s)) else {
        eprintln!("usage: presets <slug> [preset]\nplugins: {}", ct_registry::all().iter().map(|p| p.def.slug).collect::<Vec<_>>().join(" "));
        std::process::exit(2);
    };
    let d = &p.def;
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins").join(d.slug).join("presets.json");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let (all, mut bad) = d.read_library_with(&text);
    println!("{:<29}{:<17}{:>6}{:>7}{:>9}{:>7}{:>8}{:>7}{:>8}", "preset", "group", "LUFS", "peak", "centre", "width", "attack", "moves", "press");
    for (k, e) in all.iter().enumerate() {
        if args.get(1).is_some_and(|n| !n.eq_ignore_ascii_case(&e.name)) {
            continue;
        }
        if e.name.len() > 28 {
            bad.push(format!("{}: name longer than 28 characters", e.name));
        }
        if !(10..=110).contains(&e.desc.len()) {
            bad.push(format!("{}: description needs 10 to 110 characters, has {}", e.name, e.desc.len()));
        }
        for o in &all[k + 1..] {
            let far = e.sound.knobs.iter().zip(&o.sound.knobs).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            if far < 0.02 && e.sound.movement == o.sound.movement {
                bad.push(format!("{} and {} are the same sound", e.name, o.name));
            }
        }
        let (l, r, fault) = render(d, e, 0.0);
        let pk = peak(&l).max(peak(&r));
        if fault {
            bad.push(format!("{}: NaN in the sound", e.name));
        }
        if d.kind != Kind::Midi && rms(&l).max(rms(&r)) < 1e-4 {
            bad.push(format!("{}: silent", e.name));
            continue;
        }
        // The standard battery listens for one second, so a slow start fails there.
        let first = SR as usize;
        if d.kind != Kind::Midi && rms(&l[..first]).max(rms(&r[..first])) < 1e-4 {
            bad.push(format!("{}: silent for the first second", e.name));
        }
        if pk > 1.58 {
            bad.push(format!("{}: peaks at {:+.1} dBFS, the limit is +4", e.name, db(pk)));
        }
        let a = analyse(&l, &r, SR);
        let (mid, side): (Vec<f32>, Vec<f32>) = l.iter().zip(&r).map(|(l, r)| ((l + r) * 0.5, (l - r) * 0.5)).unzip();
        let width = 100.0 * rms(&side) / (rms(&mid) + rms(&side)).max(1e-9);
        let held = if d.kind == Kind::Effect { 0 } else { (2.5 * SR) as usize };
        let lv = levels(&mid[held..]);
        // Time to come within 3 dB of the loudest moment of the held note.
        let top = lv.iter().fold(-120.0f32, |a, b| a.max(*b));
        let attack = lv.iter().position(|v| *v > top - 3.0).unwrap_or(0) * 50;
        // Movement: spread of brightness between eighth notes, in octaves.
        let bright: Vec<f32> = mid[held..].chunks_exact(12_000).filter(|c| rms(c) > 1e-4).filter_map(|c| analyse(c, c, SR).centroid_hz).map(|h| (h as f32).log2()).collect();
        let mean = bright.iter().sum::<f32>() / bright.len().max(1) as f32;
        let moves = (bright.iter().map(|b| (b - mean).powi(2)).sum::<f32>() / bright.len().max(1) as f32).sqrt();
        let press = if d.kind == Kind::Instrument {
            let hard = render(d, e, 1.0).0;
            let from = held + 40_000;
            let diff: Vec<f32> = l[from..].iter().zip(&hard[from..]).map(|(a, b)| a - b).collect();
            format!("{:+.0} dB", db(rms(&diff).max(1e-6) / rms(&l[from..]).max(1e-6)))
        } else {
            String::new()
        };
        println!(
            "{:<29}{:<17}{:>6.1}{:>7.1}{:>7.0}Hz{:>6.0}%{:>6}ms{:>7.2}{:>8}",
            e.name, e.group, a.integrated_lufs.unwrap_or(-120.0), db(pk), a.centroid_hz.unwrap_or(0.0), width, attack, moves, press
        );
        if args.len() > 1 {
            println!("\n{}\ntags: {}\nmovement: {}", e.desc, e.tags.join(", "), e.sound.movement.save(d.params));
        }
    }
    let mut groups: Vec<(&str, usize)> = vec![];
    for e in &all {
        match groups.last_mut() {
            Some((g, n)) if *g == e.group => *n += 1,
            _ => groups.push((&e.group, 1)),
        }
    }
    println!("\n{} presets: {}", all.len(), groups.iter().map(|(g, n)| format!("{g} {n}")).collect::<Vec<_>>().join(", "));
    println!("attack in 50 ms steps; moves is the spread of brightness in octaves; press is the change caused by full pressure");
    if bad.is_empty() {
        println!("No mistakes.");
    } else {
        println!("\nMistakes:\n - {}", bad.join("\n - "));
        std::process::exit(1);
    }
}
