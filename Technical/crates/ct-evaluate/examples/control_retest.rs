//! Revisit the controls at the top of both historical failure lists. Preserve
//! the original fixtures, then give the direct and step routes the same events.
//! cargo run --locked -p ct-evaluate --example control_retest -- [slug ...]
#[cfg(not(feature = "suite"))]
fn main() {
    eprintln!("Build this example with the suite feature.");
}

#[cfg(feature = "suite")]
fn main() {
    retest::run()
}

#[cfg(feature = "suite")]
mod retest {
    use ct_core::{Kind, Movement, Source};
    use ct_evaluate::{
        case::{Calm, disturb, low_key},
        measure::{Splash, Stereo},
        stage::{SR, Setting, Stage},
    };
    use ct_test::{off, on, sine};

    // Frozen labels and presets from Outputs/evaluation/{evaluation.csv,cards/*.txt}.
    // The first and second controls may differ on the same plugin.
    const FIXTURES: &[(&str, &str, &str, &str)] = &[
        ("backline", "default", "Gate", "Treble"),
        ("bend", "Warehouse floor", "Width", "Width"),
        ("bowl", "Skin to bone", "Swirl", "Swirl"),
        ("ceiling", "default", "Ceiling", "Ceiling"),
        ("chorale", "default", "Spread", "Spread"),
        ("clearing", "default", "Size", "Decay"),
        ("compass", "Engine room", "Resonance", "Resonance"),
        ("ember", "default", "Clean above", "Focus"),
        ("hearth", "Wool blanket", "Ensemble", "Spread"),
        ("hollow", "Bamboo thump", "Feedback", "Tone"),
        ("keepsake", "default", "Follow", "Tone"),
        ("mosaic", "Growl under the palm", "Sub", "Sub"),
        ("nettle", "Dry pluck", "Drive", "Drive"),
        ("orchard", "default", "Diffuse", "Diffuse"),
        ("palm", "default", "Buzz", "Tone"),
        ("pixel", "Slap from below", "Bits", "Attack"),
        ("rudiment", "default", "Tone", "Tone"),
        ("skew", "default", "Delay", "Delay"),
        ("slowtime", "default", "Tone", "Tone"),
        ("spiral", "default", "Depth", "Env"),
        ("sway", "default", "Tone", "Tone"),
        ("sympathy", "default", "Decay", "Decay"),
        ("thicket", "Two-stroke sub", "Root", "Root"),
        ("tine", "Played by pressure", "Tone", "Tone"),
        ("vesper", "Round bottom bass", "Filter drive", "Filter drive"),
        ("wand", "Rubber sub", "Voice", "Voice"),
        ("weather", "Eye of the needle", "Focus", "Width"),
        ("zither", "Fingerstyle on nylon", "Tune", "Tune"),
    ];
    const PERIOD: usize = 12_000;
    const GLIDE_PCT: [usize; 5] = [0, 1, 2, 5, 10];

    fn steps(base: &Setting, i: usize, glide: f32) -> Setting {
        let mut s = base.with(i, 0.5);
        for (k, v) in s.movement.steps.iter_mut().enumerate() {
            *v = if k % 2 == 0 { 1. } else { -1. };
        }
        s.movement.step_glide = glide;
        s.movement.step_length = 11;
        assert!(s.movement.connect(Source::Steps, i, 0.35));
        s
    }

    fn fmt(value: Option<f32>) -> String {
        value.map_or_else(|| "masked".into(), |v| format!("{v:.2}"))
    }

    // Repeat the published Q3 and M3 windows on one specific continuous control.
    fn historical(st: &Stage, calm: &Calm, i: usize) -> [Option<f32>; 2] {
        let base = calm.setting.knobs[i];
        let to = [0., 0.5, 1., 0.25, 0.75, base];
        let (x, events, gap) = disturb(st, calm, &calm.setting, to.len(), |rig, k| rig.shared.store_norm(i, to[k]));
        let detector = Splash::of(&x, SR);
        let q = events
            .into_iter()
            .enumerate()
            .filter_map(|(k, a)| {
                let before = if k == 0 { base } else { to[k - 1] };
                let r = detector.click(a, a + 2880, &[(a - 3840, a - 384), (a + 6240, a + gap.min(PERIOD) - 384)]);
                (!r.masked && before != to[k]).then_some(r.db)
            })
            .max_by(f32::total_cmp);
        let s = steps(&calm.setting, i, 0.);
        let (x, ..) = disturb(
            st,
            &Calm {
                setting: s.clone(),
                holds: true,
            },
            &s,
            6,
            |_, _| {},
        );
        let detector = Splash::of(&x, SR);
        let m = (1..8)
            .filter_map(|k| {
                let a = k * PERIOD;
                let r = detector.click(a - 48, a + 1200, &[(a - 5000, a - 200), (a + 5000, a + 11000)]);
                (!r.masked).then_some(r.db)
            })
            .max_by(f32::total_cmp);
        [q, m]
    }

    #[derive(Clone, Copy)]
    enum Route {
        Direct,
        Steps(usize),
        Still,
    }

    fn paired(st: &Stage, calm: &Calm, i: usize, route: Route) -> [Option<f32>; 2] {
        let setting = match route {
            Route::Steps(pct) => steps(&calm.setting, i, pct as f32 / 100.),
            _ => calm.setting.with(i, 0.85),
        };
        let frames = 8 * PERIOD;
        let input = if st.def().kind == Kind::Effect {
            sine(220., 0.25, SR, frames as f32 / SR)
        } else {
            vec![0.; frames]
        };
        let sound: Stereo = st.with(&setting, |rig| {
            let mut out = (Vec::with_capacity(frames), Vec::with_capacity(frames));
            let key = low_key(st);
            for k in 0..8 {
                // Identical host block boundaries. Avoid floating-point beat drift.
                rig.transport.beat = k as f64 * 0.5;
                if matches!(route, Route::Direct) {
                    rig.shared.store_norm(i, if k % 2 == 0 { 0.85 } else { 0.15 })
                }
                let mut notes = vec![];
                if !calm.holds {
                    notes.extend([off(6000, key), on(6000, key, 0.6)]);
                } else if k == 0 {
                    notes.push(on(0, key, 0.6));
                }
                let x = &input[k * PERIOD..(k + 1) * PERIOD];
                let (l, r) = rig.run(x, x, st.def().sidechain.then_some((x, x)), &notes);
                out.0.extend(l);
                out.1.extend(r);
            }
            out
        });
        let detector = Splash::of(&sound, SR);
        // Glide fills the END of the preceding step. Keep the original comparison
        // and also measure the entire longest ramp, using identical windows even
        // at 0%. The quiet window ends 8 ms before the longest possible ramp.
        let lead = PERIOD * GLIDE_PCT.iter().max().unwrap() / 100;
        [0, lead].map(|early| {
            (1..8)
                .filter_map(|k| {
                    let a = k * PERIOD;
                    let v = detector.click(a - early - 48, a + 2880, &[(a - 4800, a - early - 384), (a + 3600, a + 5400)]);
                    (!v.masked).then_some(v.db)
                })
                .max_by(f32::total_cmp)
        })
    }

    pub fn run() {
        let filter: Vec<_> = std::env::args().skip(1).collect();
        for slug in &filter {
            assert!(FIXTURES.iter().any(|f| f.0 == slug), "No paired fixture for {slug}");
        }
        let columns = GLIDE_PCT.map(|pct| format!("glide_{pct}pct")).join("\t");
        println!("plugin\tcontrol\thistorical_q3\thistorical_m3\tpaired_direct\tpaired_steps\tstill\twide_direct\twide_still\t{columns}");
        for &(slug, preset, q, m) in FIXTURES {
            if !filter.is_empty() && !filter.iter().any(|s| s == slug) {
                continue;
            }
            let plugin = ct_registry::find(slug).unwrap();
            let st = Stage::new(plugin, 1);
            let mut setting = if preset == "default" {
                Setting::start(st.def())
            } else {
                Setting::of(st.def().library().iter().find(|e| e.name == preset).unwrap())
            };
            setting.movement = Movement::default();
            let calm = Calm {
                setting,
                holds: !matches!(slug, "palm" | "rudiment"),
            };
            for name in [q, m].into_iter().take(if q == m { 1 } else { 2 }) {
                let i = st
                    .def()
                    .params
                    .iter()
                    .position(|p| p.name == name)
                    .unwrap_or_else(|| panic!("missing {slug} {name}"));
                assert!(st.def().params[i].steps().is_none());
                let old = historical(&st, &calm, i);
                let mut cells = old.map(fmt).to_vec();
                let direct = paired(&st, &calm, i, Route::Direct);
                let still = paired(&st, &calm, i, Route::Still);
                let glide = GLIDE_PCT.map(|pct| paired(&st, &calm, i, Route::Steps(pct)));
                cells.extend([direct[0], glide[0][0], still[0], direct[1], still[1]].map(fmt));
                cells.extend(glide.map(|db| fmt(db[1])));
                println!("{slug}\t{name}\t{}", cells.join("\t"));
            }
        }
    }
}
