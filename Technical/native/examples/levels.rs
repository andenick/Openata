//! Compare the additional preset bank at two playing intensities. Only
//! measurements leave the process. Never select an external sample here.
use ct_core::{Engine, Kind, Note, Shared, Timed, Transport};
use serde_json::{Value, json};
use std::{
    f32::consts::TAU,
    sync::{Arc, atomic::Ordering::Relaxed},
};

const SR: usize = 48000;
fn main() {
    assert!(
        std::env::var_os("OPENATA_SAMPLER_WAV").is_none(),
        "Unset OPENATA_SAMPLER_WAV for repeatable measurements"
    );
    let source: Value = serde_json::from_str(include_str!("../presets.json")).unwrap();
    let mut rows = Vec::new();
    for (slug, bank) in source.as_object().unwrap() {
        let d = &openata::plugins().iter().find(|p| p.def.slug == slug).unwrap().def;
        let library = d.library();
        for entry in bank.as_array().unwrap() {
            let name = entry["name"].as_str().unwrap();
            let patch = library.iter().find(|e| e.name == name).unwrap();
            let measure = |hard: bool| {
                let sh = Arc::new(Shared::new(d.params));
                sh.apply_sound("Measure", &patch.sound, None);
                let mut engine = Engine::new(d, sh.clone());
                engine.prepare(SR as f32);
                let mut left = vec![0.; 4 * SR];
                let mut right = left.clone();
                let mut notes = Vec::new();
                if d.kind == Kind::Effect {
                    // Same stereo decaying two-tone and impulse at both levels, 3 s of tail.
                    for i in 0..SR {
                        let t = i as f32 / SR as f32;
                        let x = if i == 0 {
                            0.5
                        } else {
                            (TAU * 220. * t).sin() * 0.23 + (TAU * 1921. * t).sin() * 0.09
                        };
                        left[i] = x * (-3. * t).exp() * if hard { 1. } else { 0.5 };
                        right[i] = 0.72 * left[i];
                    }
                } else {
                    let root = if slug == "fm-bass-drums" || entry["group"] == "Slices" {
                        36
                    } else {
                        60
                    };
                    for i in 0..if hard { 10 } else { 1 } {
                        let key = root + i;
                        let ch = 1 + i;
                        notes.push(Timed {
                            at: 0,
                            note: Note::On {
                                key,
                                ch,
                                vel: if hard { 1. } else { 0.72 },
                            },
                        });
                        if hard {
                            notes.push(Timed {
                                at: 960,
                                note: Note::Pressure {
                                    ch,
                                    key: Some(key),
                                    v: 1.,
                                },
                            });
                        }
                        notes.push(Timed {
                            at: SR as u32,
                            note: Note::Off { key, ch, vel: 0.5 },
                        });
                    }
                    notes.sort_by_key(|n| n.at);
                }
                engine.process(
                    &mut left,
                    &mut right,
                    None,
                    &notes,
                    Transport {
                        playing: true,
                        ..Default::default()
                    },
                    &mut vec![],
                );
                assert_eq!(sh.viz.faults.load(Relaxed), 0, "{slug} / {name}");
                assert!(left.iter().chain(&right).all(|v| v.is_finite()));
                let level = ct_analysis::level_while(&left, &right, SR as f32, &|| true).unwrap();
                json!({"lufs":level.integrated_lufs,"dbtp":level.true_peak_dbtp})
            };
            rows.push(json!({"tool":slug,"name":name,"effect":d.kind==Kind::Effect,"normal":measure(false),"strong":measure(true)}));
        }
    }
    assert_eq!(rows.len(), 60);
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
}
