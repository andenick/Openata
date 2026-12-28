//! One line per factory preset of every plugin: a checksum of its sound (and of the notes a MIDI plugin
//! sends), peak, loudness and latency.
//! Two versions with equal lines sound the same to the last bit. For the same machine and compiler
//! only: another processor may round otherwise.
//! `cargo run --profile tools -p ct-suite --example fingerprint > Technical/data/fingerprints.csv`
//! usage: fingerprint [--audio DIR] [slug ...]     DIR gets the samples too, as raw f32, left and right in turn

use ct_analysis::analyse;
use ct_core::{Entry, Family, Kind, Note, PluginDef, Timed};
use ct_test::{Rig, db, music, off, on, peak, play};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const SR: f32 = 48_000.0;
const SECS: f32 = 4.0;

/// A second and a half of the usual phrase; a quick run of twelve overlapping keys, more than most
/// instruments have voices for; and one long note that is pressed, slid and bent.
fn notes(d: &PluginDef) -> Vec<Timed> {
    let at = |s: f32| (s * SR) as u32;
    let mut v = play(d, SR, 1.5);
    let drum = d.family == Family::Drum;
    for k in 0..12u8 {
        let key = if drum { 36 + k } else { 43 + 3 * k };
        v.push(on(at(1.6 + 0.03 * k as f32), key, 0.5 + 0.04 * k as f32));
        v.push(off(at(2.1 + 0.01 * k as f32), key));
    }
    let key = if drum { 38 } else { 50 };
    v.push(on(at(2.5), key, 0.8));
    for k in 0..40u32 {
        let (t, x) = (at(2.7) + k * 480, k as f32 / 40.0);
        v.push(Timed { at: t, note: Note::Pressure { v: x, ch: 0, key: Some(key) } });
        v.push(Timed { at: t, note: Note::Timbre { v: 0.5 + 0.4 * x, ch: 0, key: Some(key) } });
        v.push(Timed { at: t, note: Note::Bend { semis: 2.0 * x, ch: 0, key: Some(key) } });
    }
    v.push(off(at(3.4), key));
    v.sort_by_key(|t| t.at);
    v
}

fn line(d: &'static PluginDef, k: usize, e: &Entry, dir: Option<&PathBuf>) -> String {
    let mut rig = Rig::new(d, SR);
    rig.block = 128;
    rig.preset(&e.name);
    let (l, r) = if d.kind == Kind::Effect {
        let (l, r) = music(SR, SECS, 11);
        let side = d.sidechain.then(|| music(SR, SECS, 18));
        rig.run(&l, &r, side.as_ref().map(|(a, b)| (&a[..], &b[..])), &[])
    } else {
        let z = vec![0.0; (SR * SECS) as usize];
        rig.run(&z, &z, None, &notes(d))
    };
    // FNV-1a over whole samples. Adding zero makes one number of the two zeros.
    let samples = || l.iter().zip(&r).flat_map(|(a, b)| [a + 0.0, b + 0.0]);
    let sent = rig.midi.iter().flat_map(|t| format!("{t:?}").into_bytes()).map(u32::from);
    let sum = samples().map(f32::to_bits).chain(sent).fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x as u64).wrapping_mul(0x0100_0000_01b3));
    if let Some(dir) = dir {
        let bytes: Vec<u8> = samples().flat_map(f32::to_le_bytes).collect();
        std::fs::write(dir.join(format!("{}.{k:03}.f32", d.slug)), bytes).expect("the folder can be written to");
    }
    let lufs = analyse(&l, &r, SR).integrated_lufs.unwrap_or(-120.0);
    format!("{},\"{}\",{sum:016x},{:.2},{lufs:.2},{}", d.slug, e.name, db(peak(&l).max(peak(&r))), rig.engine.latency())
}

fn main() {
    let mut only: Vec<String> = std::env::args().skip(1).collect();
    let dir = only.iter().position(|a| a == "--audio").map(|i| PathBuf::from(only.drain(i..i + 2).nth(1).unwrap()));
    if let Some(d) = &dir {
        std::fs::create_dir_all(d).expect("the folder can be made");
    }
    let jobs: Vec<_> = ct_registry::all()
        .iter()
        .filter(|p| only.is_empty() || only.iter().any(|o| o == p.def.slug))
        .flat_map(|p| p.def.library().iter().enumerate().map(|(k, e)| (&p.def, k, e)))
        .collect();
    println!("slug,preset,checksum,peak_dbfs,lufs,latency_samples");
    let next = AtomicUsize::new(0);
    let mut lines: Vec<(usize, String)> = std::thread::scope(|s| {
        let work = || {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Relaxed);
                let Some((d, k, e)) = jobs.get(i) else { return mine };
                mine.push((i, line(d, *k, e, dir.as_ref())));
            }
        };
        let all: Vec<_> = (0..3).map(|_| s.spawn(work)).collect();
        all.into_iter().flat_map(|t| t.join().expect("no panic")).collect()
    });
    lines.sort();
    lines.iter().for_each(|(_, l)| println!("{l}"));
}
