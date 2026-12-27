//! Plays every kit and measures it, reading kits.json as it is on disk.
//! usage: kits [--levels] [--docs] [part of a kit's name]
//!   --levels  set each track's fader so that the parts are balanced, and write kits.json
//!   --docs    write Technical/docs/KITS.md

use ct_analysis::analyse;
use ct_core::Timed;
use ct_kits::{GROUPS, Kit, LIVE_LATENCY, Track, read};
use ct_test::{Rig, db, music, off, on, peak};
use std::collections::HashMap;
use std::fmt::Write;
use std::sync::atomic::Ordering::Relaxed;

const SR: f32 = 48_000.0;
const BEATS: f32 = 16.0;
type Stereo = (Vec<f32>, Vec<f32>);

/// Loudness each part is balanced to, in LUFS. The kick leads, returns sit behind.
fn target(part: &str) -> f64 {
    match part {
        "kick" => -17.0,
        "bass" | "audio" => -18.0,
        "lead" => -20.0,
        "chords" | "hits" => -22.0,
        "pad" => -23.0,
        "drone" => -25.0,
        _ => -28.0,
    }
}

/// A plain part in A minor: (beat, length in beats, key, velocity).
fn notes(part: &str, bpm: f32) -> Vec<Timed> {
    let mut n: Vec<(f32, f32, u8, f32)> = vec![];
    for bar in 0..4 {
        let (b, up) = (bar as f32 * 4.0, [0, 0, 5, 3][bar]);
        match part {
            "kick" => n.extend((0..4).map(|k| (b + k as f32, 0.5, 36, 0.9))),
            "bass" => n.extend([(0.5, 0.4), (1.5, 0.9), (2.75, 0.3), (3.5, 0.45)].map(|(t, l)| (b + t, l, 33 + up, 0.8))),
            "lead" => n.extend([(0.0, 69), (0.75, 72), (1.5, 76), (2.5, 74), (3.25, 67)].map(|(t, k)| (b + t, 0.6, k, 0.7))),
            "hits" => n.extend([(1.0, 0.8), (2.5, 0.5), (3.0, 0.9)].map(|(t, v)| (b + t, 0.4, 57, v))),
            "chords" => n.extend([0.0, 1.5].iter().flat_map(|t| [57, 60, 64].map(|k| (b + t, 1.0, k + up, 0.7)))),
            "pad" => n.extend([57, 60, 64, 67].map(|k| (b, 3.8, k + up, 0.7))),
            "drone" if bar == 0 => n.push((0.0, 15.5, 45, 0.8)),
            _ => {}
        }
    }
    let at = |beat: f32| (beat * 60.0 / bpm * SR) as u32;
    let mut v: Vec<Timed> = vec![];
    for (t, len, key, vel) in n {
        v.push(on(at(t), key, vel));
        // Many kits are played by pressure, so lean into every note.
        v.extend((1..=8).map(|k| Timed { at: at(t + len * 0.1 * k as f32), note: ct_core::Note::Pressure { v: 0.1 * k as f32, ch: 0, key: Some(key) } }));
        v.push(off(at(t + len), key));
    }
    v.sort_by_key(|t| t.at);
    v
}

fn mix(into: &mut Stereo, from: &Stereo, gain_db: f32) {
    let g = 10f32.powf(gain_db / 20.0);
    into.0.iter_mut().zip(&from.0).for_each(|(a, b)| *a += b * g);
    into.1.iter_mut().zip(&from.1).for_each(|(a, b)| *a += b * g);
}

/// Runs one track's chain. Returns the sound and its delay in samples.
fn play(k: &Kit, t: &Track, input: Stereo, done: &HashMap<String, Stereo>, bad: &mut Vec<String>) -> (Stereo, usize) {
    let (mut x, mut late) = (input, 0);
    for (slug, preset) in t.slots() {
        let d = &ct_registry::find(slug).unwrap().def;
        let e = d.library().iter().find(|e| e.name == preset).unwrap();
        let mut rig = Rig::new(d, SR);
        rig.block = 128;
        rig.transport.bpm = k.bpm as _;
        rig.transport.playing = true;
        for (i, v) in e.sound.knobs.iter().enumerate() {
            rig.shared.store_norm(i, *v);
        }
        rig.shared.set_movement(e.sound.movement);
        rig.shared.snap.store(true, Relaxed);
        late += rig.engine.latency();
        let side = t.sidechain.get(slug).and_then(|s| done.get(s));
        let ev = if d.kind == ct_core::Kind::Instrument { notes(&t.part, k.bpm) } else { vec![] };
        x = rig.run(&x.0, &x.1, side.map(|s| (&s.0[..], &s.1[..])), &ev);
        if rig.shared.viz.faults.load(Relaxed) > 0 {
            bad.push(format!("{}: {slug} on {} produced NaN", k.name, t.track));
        }
    }
    (x, late)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (set, docs) = (args.iter().any(|a| a == "--levels"), args.iter().any(|a| a == "--docs"));
    let only = args.iter().find(|a| !a.starts_with("--")).map(|s| s.to_lowercase());
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut kits = read(&std::fs::read_to_string(here.join("kits.json")).unwrap()).expect("kits.json");
    let mut bad: Vec<String> = kits.iter().flat_map(|k| k.problems()).collect();
    let mut table: HashMap<String, (Vec<usize>, String)> = HashMap::new();
    if !bad.is_empty() {
        println!("{}", bad.join("\n"));
        std::process::exit(1);
    }
    for k in &mut kits {
        if only.as_ref().is_some_and(|o| !k.name.to_lowercase().contains(o)) {
            continue;
        }
        let missing = k.missing().join(", ");
        if !missing.is_empty() {
            println!("{:<28} waits for {missing}", k.name);
            continue;
        }
        let n = (BEATS * 60.0 / k.bpm * SR) as usize;
        let silent = || (vec![0.0; n], vec![0.0; n]);
        let (mut lates, mut report, mut wrong) = (vec![], String::new(), vec![]);
        let (mut lufs, mut pk) = (0.0, 0.0);
        // Balanced a second and third time with everything lower, if a fader would have to go
        // above 0 dB or the whole would clip.
        let mut trim = 0.0f32;
        for _ in 0..if set { 3 } else { 1 } {
            (lates, report, wrong) = (vec![], format!("{} ({} bpm)\n", k.name, k.bpm), vec![]);
            let (mut done, mut sum) = (HashMap::new(), silent());
            for i in 0..k.tracks.len() {
                let t = k.tracks[i].clone();
                let input = match t.part.as_str() {
                    "audio" => music(SR, n as f32 / SR + 0.1, 11 + i as u64),
                    "return" | "master" => sum.clone(),
                    _ => silent(),
                };
                let input = (input.0[..n].to_vec(), input.1[..n].to_vec());
                let (x, late) = play(k, &t, input, &done, &mut wrong);
                lates.push(late);
                let lufs = analyse(&x.0, &x.1, SR).integrated_lufs.unwrap_or(-120.0);
                if lufs < -55.0 {
                    wrong.push(format!("{}: {} is silent ({lufs:.0} LUFS)", k.name, t.track));
                }
                if k.group == "Play it live" && late > LIVE_LATENCY {
                    wrong.push(format!("{}: {} is {late} samples late", k.name, t.track));
                }
                if set && k.tracks.len() == 1 {
                    // A finishing chain sets its own loudness.
                    k.tracks[i].level = 0.0;
                } else if set && t.part != "master" {
                    k.tracks[i].level = ((target(&t.part) - lufs) as f32 - trim).clamp(-40.0, 12.0).round() + 0.0;
                }
                let level = k.tracks[i].level;
                let _ = writeln!(report, "  {:<13}{:<8}{:>7.1} LUFS{:>7.1} dBFS{:>6.0} dB fader{:>7} samples late", t.track, t.part, lufs, db(peak(&x.0).max(peak(&x.1))), level, late);
                if t.part == "master" {
                    sum = silent();
                }
                mix(&mut sum, &x, level);
                done.insert(t.track.clone(), x);
            }
            lufs = analyse(&sum.0, &sum.1, SR).integrated_lufs.unwrap_or(-120.0);
            pk = db(peak(&sum.0).max(peak(&sum.1)));
            let _ = writeln!(report, "  {:<21}{lufs:>7.1} LUFS{pk:>7.1} dBFS", "together");
            let highest = k.tracks.iter().fold(-99.0f32, |m, t| m.max(t.level));
            let more = highest.max(if pk > -1.0 { pk + 1.0 } else { 0.0 }).ceil();
            if more <= 0.0 {
                break;
            }
            trim += more;
        }
        println!("{report}");
        bad.append(&mut wrong);
        if pk > 0.0 {
            bad.push(format!("{}: the whole kit peaks at {pk:+.1} dBFS", k.name));
        }
        if k.tracks.iter().any(|t| t.level > 0.0) {
            bad.push(format!("{}: a fader is above 0 dB", k.name));
        }
        table.insert(k.name.clone(), (lates, format!("Together {lufs:.1} LUFS, peak {pk:.1} dBFS with test parts.")));
    }
    if set {
        // One track per line, so that people can edit the file and changes are easy to read.
        let j = |v: &dyn erased::Json| v.json();
        let mut s = String::from("{\"kits\": [\n");
        for (i, k) in kits.iter().enumerate() {
            let mut head = k.clone();
            head.tracks.clear();
            let _ = writeln!(s, " {}[", j(&head).trim_end_matches("[]}"));
            for (n, t) in k.tracks.iter().enumerate() {
                let _ = writeln!(s, "  {}{}", j(t), if n + 1 < k.tracks.len() { "," } else { "" });
            }
            let _ = writeln!(s, " ]}}{}", if i + 1 < kits.len() { "," } else { "" });
        }
        s.push_str("]}\n");
        std::fs::write(here.join("kits.json"), s).unwrap();
    }
    if docs {
        std::fs::write(here.join("../../docs/KITS.md"), page(&kits, &table)).unwrap();
    }
    if !bad.is_empty() {
        println!("Mistakes:\n - {}", bad.join("\n - "));
        std::process::exit(1);
    }
}

mod erased {
    pub trait Json {
        fn json(&self) -> String;
    }
    impl<T: serde::Serialize> Json for T {
        fn json(&self) -> String {
            serde_json::to_string(self).unwrap()
        }
    }
}

fn page(kits: &[Kit], table: &HashMap<String, (Vec<usize>, String)>) -> String {
    let mut s = String::from(
        "# Kits\n\n<!-- Written by Technical/crates/ct-kits/examples/kits.rs from kits.json. Do not edit. -->\n\n\
         A kit is a set of presets, across several plugins, meant to be used together. Make one track per row, load the plugins from left to right, choose the named preset in each, and set the fader. \
         Returns take sends from the other tracks; Master goes on the main track.\n\n\
         Faders and loudness come from playing simple test parts through each kit, not from listening. Kits marked \"not measured yet\" use instruments that are still being finished, so they have no fader positions yet.\n",
    );
    for g in GROUPS {
        let _ = writeln!(s, "\n## {g}");
        for k in kits.iter().filter(|k| k.group == g) {
            let m = table.get(&k.name);
            let _ = writeln!(s, "\n### {}\n\n{}. {} bpm. {}\n", k.name, k.desc, k.bpm, m.map_or("Not measured yet.", |m| &m.1));
            let _ = writeln!(s, "| Track | Plugins and presets | Fader | Delay | How to use it |\n|---|---|---|---|---|");
            for (i, t) in k.tracks.iter().enumerate() {
                let chain: Vec<String> = t
                    .slots()
                    .map(|(slug, p)| {
                        let mut name = ct_registry::find(slug).map_or_else(|| slug[..1].to_uppercase() + &slug[1..], |p| p.def.name.to_string());
                        if let Some(from) = t.sidechain.get(slug) {
                            let _ = write!(name, " (sidechain: {from})");
                        }
                        format!("**{name}** {p}")
                    })
                    .collect();
                let late = m.map_or("".into(), |m| format!("{:.1} ms", m.0[i] as f32 / SR * 1000.0));
                let _ = writeln!(s, "| {} | {} | {} | {late} | {} |", t.track, chain.join(" → "), if m.is_some() { format!("{:+.0} dB", t.level) } else { String::new() }, t.play);
            }
        }
    }
    s
}
