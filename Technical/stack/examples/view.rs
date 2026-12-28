//! Render the actual editor to a PNG after processing a stereo test signal.
//! cargo run -p openata-stack --example view -- [output.png] [--roomy] [--classic]
//!     [--short] [--flat] [--light] [--preset "Two clocks"] [--scale 2] [--alternates]
//! cargo run -p openata-stack --example view -- --bench target/stack-timing.csv
use ct_ui::{Headless, Prefs};

#[global_allocator]
static ALLOC: ct_test::CountingAlloc = ct_test::CountingAlloc;
fn main() {
    let mut file = None;
    let mut preset = "Studio path".to_string();
    let mut prefs = Prefs::default();
    let mut scale = 2.;
    let mut alternate = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bench" => return bench(args.next().expect("expected path to CSV")),
            "--light" => prefs.dark = false,
            "--roomy" => prefs.rack.roomy = true,
            "--short" => prefs.rack.short = true,
            "--classic" => prefs.rack.classic = true,
            "--flat" => prefs.rack.flat = true,
            "--preset" => preset = args.next().expect("expected preset name"),
            "--scale" => {
                scale = args
                    .next()
                    .expect("expected scale")
                    .parse::<f32>()
                    .expect("expected numeric scale")
            }
            "--alternates" => alternate = true,
            path if !path.starts_with('-') && file.is_none() => file = Some(arg),
            _ => panic!("Unrecognised argument {arg}"),
        }
    }
    assert!((0.75..=4.).contains(&scale));
    let path = std::path::absolute(file.unwrap_or_else(|| "fx-stack.png".into())).unwrap();
    let plugin = openata_stack::plugins()[0];
    let mut rig = ct_test::Rig::new(&plugin.def, 48000.);
    rig.preset(&preset);
    if alternate {
        rig.set(&[
            ("a_effect", 1.),
            ("b_effect", 5.),
            ("c_effect", 8.),
            ("d_on", 0.),
            ("e_on", 0.),
            ("f_on", 0.),
        ]);
    } else {
        rig.shared.with_history(|h| h.preset = Some(preset.clone()));
    }
    let (a, b) = ct_test::music(48000., 1.95, 3);
    rig.run(&a, &b, None, &[]);
    let mut view = Headless::with_prefs(plugin, rig.shared.clone(), prefs, scale);
    for _ in 0..4 {
        view.frame(vec![]);
    }
    view.save(&path).expect("save editor image");
    println!("{}", path.display());
}

/// Measure editor construction of draw lists on another thread alongside
/// 256-frame audio blocks. The rendezvous is outside both timers. This uses
/// synthetic frame scheduling, with no GPU, VST3/CLAP wrapper or DAW.
fn bench(path: String) {
    use ct_ui::{
        egui::{Event, PointerButton},
        pos2,
    };
    use std::{
        io::{BufWriter, Write},
        sync::mpsc::sync_channel,
        time::Instant,
    };
    const N: usize = 256;
    const SR: usize = 48000;
    const BLOCKS: usize = 375; // 2 seconds
    const LIMIT: u128 = N as u128 * 1_000_000_000 / SR as u128;
    let plugin = openata_stack::plugins()[0];
    let mut csv = BufWriter::new(std::fs::File::create(path).expect("create benchmark CSV"));
    writeln!(
        csv,
        "case,pass,rate,start,frames,wall_ns,cpu_ns,allocations,late,ui_ns,ui_cpu_ns,ui_allocations,matched"
    )
    .unwrap();
    let ns = |start: f64| ((ct_test::cpu_seconds() - start) * 1e9) as u128;
    let (input_l, input_r) = ct_test::music(SR as f32, 2., 23);
    let mut reference = None;
    for pass in 1..=3 {
        for mode in ["closed", "idle", "drag", "resize"] {
            let mut rig = ct_test::Rig::new(&plugin.def, SR as f32);
            rig.preset("Studio path");
            let mut out = Vec::with_capacity(8192);
            let (mut l, mut r) = (input_l.clone(), input_r.clone());
            let mut late = 0;
            let mut total_alloc = 0;
            let shared = rig.shared.clone();
            let (trigger, frames) = sync_channel::<usize>(0);
            let (reply, results) = sync_channel(0);
            let worker = std::thread::spawn(move || {
                let mut view = (mode != "closed").then(|| Headless::new(plugin, shared, true, 1.));
                if let Some(ui) = &mut view {
                    for _ in 0..4 {
                        ui.frame(vec![]);
                    }
                    if mode == "drag" {
                        let pos = pos2(21., 94.);
                        ui.frame(vec![Event::PointerMoved(pos)]);
                        ui.frame(vec![Event::PointerButton {
                            pos,
                            pressed: true,
                            button: PointerButton::Primary,
                            modifiers: Default::default(),
                        }]);
                    }
                }
                for frame in frames {
                    let metrics = if let Some(ui) = &mut view {
                        let before = ct_test::allocations();
                        let cpu = ct_test::cpu_seconds();
                        let start = Instant::now();
                        let mut events = vec![];
                        if mode == "drag" {
                            // Move the insertion marker without committing a
                            // reorder, keeping audio identical to the baseline.
                            events.push(Event::PointerMoved(pos2(21., 94. + (frame % 12) as f32 * 40.)));
                        }
                        if mode == "resize" {
                            ui.editor.request_size(1., frame % 2 == 0);
                            ui.editor.acknowledge_resize(true);
                        }
                        ui.frame(events);
                        (start.elapsed().as_nanos(), ns(cpu), ct_test::allocations() - before)
                    } else {
                        (0, 0, 0)
                    };
                    reply.send(metrics).unwrap();
                }
            });
            let fps = if mode == "idle" { 30 } else { 60 };
            let mut next = 0;
            for k in 0..BLOCKS {
                let pos = k * N;
                let sample_range = pos..pos + N;
                rig.transport.beat = pos as f64 * 2. / SR as f64;
                out.clear();
                let frame = pos * fps / SR;
                let draw = frame >= next;
                if draw {
                    trigger.send(frame).unwrap();
                    next = frame + 1;
                }
                let a = ct_test::allocations();
                let c = ct_test::cpu_seconds();
                let t = Instant::now();
                rig.engine.process(
                    &mut l[sample_range.clone()],
                    &mut r[sample_range.clone()],
                    None,
                    &[],
                    rig.transport,
                    &mut out,
                );
                let wall = t.elapsed().as_nanos();
                let cpu = ns(c);
                let allocations = ct_test::allocations() - a;
                total_alloc += allocations;
                let miss = u8::from(wall > LIMIT);
                late += miss as usize;
                let (ui, ui_cpu, ui_alloc) = if draw { results.recv().unwrap() } else { (0, 0, 0) };
                let matched = reference.as_ref().is_none_or(|(a, b): &(Vec<f32>, Vec<f32>)| {
                    a[sample_range.clone()] == l[sample_range.clone()] && b[sample_range.clone()] == r[sample_range]
                });
                writeln!(
                    csv,
                    "{mode},{pass},{SR},{pos},{N},{wall},{cpu},{allocations},{miss},{ui},{ui_cpu},{ui_alloc},{}",
                    u8::from(matched)
                )
                .unwrap();
                assert!(matched, "audio changed at frame {pos} in {mode}");
            }
            drop(trigger);
            worker.join().unwrap();
            if reference.is_none() {
                reference = Some((l, r));
            }
            assert_eq!(total_alloc, 0, "allocations on audio thread");
            println!("{mode} pass {pass} · {late}/{BLOCKS} late audio blocks · {total_alloc} audio allocations");
        }
    }
    csv.flush().unwrap();
}
