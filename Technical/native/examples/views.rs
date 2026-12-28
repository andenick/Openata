//! Render both editor themes for every mode after real processing.
use ct_core::{Engine, Kind, Note, Shared, Timed, Transport};
use std::{path::PathBuf, sync::Arc};
fn main() {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/openata-views"));
    let mut count = 0;
    for p in openata::plugins() {
        let d = &p.def;
        let modes = d
            .params
            .iter()
            .find_map(|p| p.host.filter(|h| h.modes > 0).map(|h| h.modes))
            .unwrap_or(1);
        for m in 0..modes {
            let state = Arc::new(Shared::new(d.params));
            if modes > 1 {
                state.store_plain(8, m as f32);
            }
            let mut engine = Engine::new(d, state.clone());
            engine.prepare(48000.);
            let mut l = vec![0.; 12000];
            if d.kind == Kind::Effect {
                for (i, x) in l.iter_mut().enumerate() {
                    *x = (i as f32 * 0.06).sin() * 0.18;
                }
            }
            let mut r = l.clone();
            let notes = [
                Timed {
                    at: 0,
                    note: Note::On { key: 60, ch: 1, vel: 0.75 },
                },
                Timed {
                    at: 0,
                    note: Note::On { key: 67, ch: 2, vel: 0.7 },
                },
                Timed {
                    at: 520,
                    note: Note::Pressure {
                        key: Some(60),
                        ch: 1,
                        v: 0.7,
                    },
                },
                Timed {
                    at: 520,
                    note: Note::Timbre {
                        key: Some(67),
                        ch: 2,
                        v: 0.55,
                    },
                },
            ];
            engine.process(&mut l, &mut r, None, &notes, Transport::default(), &mut vec![]);
            for (theme, dark) in [("light", false), ("dark", true)] {
                let mut preview = ct_ui::Headless::new(p, state.clone(), dark, 1.);
                for _ in 0..3 {
                    preview.frame(vec![]);
                }
                preview.save(&output.join(format!("{}-{}-{theme}.png", d.slug, m + 1))).unwrap();
                count += 1;
            }
        }
    }
    println!("{count} editor views");
}
