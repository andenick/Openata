//! Reproducible offline soak. See Technical/docs/NATIVE_STRESS.md for the test conditions.
use ct_core::{Engine, Kind, Note, PluginDef, Shared, Timed, Transport};
use serde_json::{Value, json};
use std::{
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Instant,
};

#[global_allocator]
static ALLOCATOR: ct_test::CountingAlloc = ct_test::CountingAlloc;

const BLOCKS: [usize; 6] = [37, 64, 128, 257, 511, 1024];

fn check_ids() {
    let lock: Value = serde_json::from_str(include_str!("../ids.lock")).unwrap();
    let rows = lock["tools"].as_array().unwrap();
    assert_eq!((rows.len(), openata::plugins().len()), (54, 54));
    for (row, tool) in rows.iter().zip(openata::plugins()) {
        let d = &tool.def;
        let slots: Vec<_> = d.params.iter().enumerate().filter_map(|(i,p)| {
            p.host_id(i).map(|id| json!({"number":id, "id":p.id, "name":p.name, "entries":p.steps().map(|x|x+1)}))
        }).collect();
        assert_eq!(
            row,
            &json!({"tool":d.slug, "id":d.clap_id(), "slots":slots}),
            "host contract {}",
            d.slug
        );
    }
}

fn score(rate: usize, seconds: usize) -> Vec<Timed> {
    let mut notes = vec![];
    for cycle in 0..seconds / 2 {
        let mut at = |ms: usize, note| {
            notes.push(Timed {
                at: ((cycle * 2 * rate) + ms * rate / 1000) as u32,
                note,
            })
        };
        for base in [0, 500, 1000] {
            for finger in 0..10 {
                let ch = finger + 1;
                let key = 36 + ((finger as usize * 7 + cycle * 3 + base / 100) % 48) as u8;
                at(base + finger as usize * 3, Note::On { key, ch, vel: 0.86 });
                at(
                    base + 65,
                    Note::Pressure {
                        key: Some(key),
                        ch,
                        v: 0.9,
                    },
                );
                at(
                    base + 93,
                    Note::Bend {
                        key: Some(key),
                        ch,
                        semis: if ch % 2 == 0 { 2.5 } else { -1.5 },
                    },
                );
                at(
                    base + 111,
                    Note::Timbre {
                        key: Some(key),
                        ch,
                        v: 0.67,
                    },
                );
                at(
                    base + if ch % 2 == 0 { 166 } else { 247 },
                    Note::Off { key, ch, vel: 0.33 },
                );
            }
            at(
                base + 145,
                Note::Cc {
                    cc: 64,
                    ch: 0,
                    v: 1.,
                },
            );
            at(
                base + 248,
                Note::Cc {
                    cc: 64,
                    ch: 0,
                    v: 0.,
                },
            );
        }
        if cycle % 2 == 1 {
            at(1511, Note::AllOff);
        }
    }
    notes.push(Timed {
        at: ((seconds * rate) - rate / 5) as u32,
        note: Note::SoundOff,
    });
    notes.sort_by_key(|e| e.at);
    notes
}

fn run(d: &'static PluginDef, rate: usize, seconds: usize) -> bool {
    let sr = rate as f32;
    let instrument = d.kind == Kind::Instrument;
    let shared = Arc::new(Shared::new(d.params));
    let mut engine = Engine::new(d, shared.clone());
    engine.prepare(sr);
    let selector = d.params.iter().position(|p| p.is_selector());
    let modes = selector.map_or(1, |i| d.params[i].host.unwrap().modes);
    let chord = shared
        .index_of("chord")
        .filter(|&i| d.params[i].max() == 20.);
    let strum = shared.index_of("strum");
    let notes = score(rate, seconds);
    let mut events = Vec::with_capacity(1024);
    let mut out = Vec::with_capacity(1024);
    let mut l = [0f32; 1024];
    let mut r = l;
    let mut side = l;
    let (mut frame, mut it, mut blocks, mut switches) = (0usize, 0usize, 0usize, 0usize);
    let (mut peak, mut stopped) = (0f32, 0f32);
    let mut allocations = 0;
    let mut load = Vec::new();
    let mut elapsed = 0.;
    let mut bad_output = false;
    let mut missed_ups = 0;
    let mut checked = false;
    let mut touched = 0u64;
    let mut max_latency = 0;
    let mut last_cycle = None;
    while frame < rate * seconds {
        let ms = frame * 1000 / rate;
        let cycle = ms / 2000;
        let pos = ms % 2000;
        let mut n = BLOCKS[blocks % BLOCKS.len()].min(rate * seconds - frame);
        // Reverse the transition during its 30 ms fade. Both key and pedal
        // releases land in that brief interval, regardless of host block size.
        if let Some(i) = selector {
            // A host can split a buffer to apply automation at the exact sample.
            for change in [0, 235, 255, 2000] {
                let at = cycle * 2 * rate + (change * rate).div_ceil(1000);
                if at > frame {
                    n = n.min(at - frame);
                    break;
                }
            }
            let m = if (235..255).contains(&pos) {
                cycle + 1
            } else if pos < 400 {
                cycle
            } else {
                cycle + (pos - 400) / 123
            };
            if m % modes != shared.mode() {
                shared.store_plain(i, (m % modes) as f32);
                switches += 1;
            }
        }
        touched |= 1 << shared.mode();
        if last_cycle != Some(cycle) {
            if let Some(i) = chord {
                shared.store_plain(i, [0., 13., 17., 4.][cycle % 4]);
            }
            if let Some(i) = strum {
                shared.store_plain(i, [0., 125., -90., 30.][cycle % 4]);
            }
            last_cycle = Some(cycle);
            checked = false;
        }
        if !checked && pos >= 1400 {
            missed_ups += (0..128).filter(|k| shared.viz.key_down(*k)).count();
            checked = true;
        }
        let mut playing = frame < rate * seconds - rate / 5;
        if pos >= 1700 {
            playing = false;
        }
        l[..n].fill(0.);
        r[..n].fill(0.);
        if !instrument && playing {
            for j in 0..n {
                let s = (frame + j) as f32 / sr;
                let hit = if (frame + j) % (rate / 4) == 0 {
                    0.35
                } else {
                    0.
                };
                l[j] = hit + 0.13 * (s * 777.).sin() + 0.055 * (s * 4777.).sin();
                r[j] = 0.05 * (s * 3097.).sin() - 0.7 * l[j];
                side[j] = 0.2 * (s * 452.).sin() + hit;
            }
        }
        let bus = d.sidechain && playing && pos >= 500;
        events.clear();
        while it < notes.len() && (notes[it].at as usize) < frame + n {
            let mut e = notes[it];
            e.at -= frame as u32;
            events.push(e);
            it += 1;
        }
        out.clear();
        let transport = Transport {
            playing,
            beat: (frame % (2 * rate)) as f64 * 2. / rate as f64,
            ..Default::default()
        };
        let before = ct_test::allocations();
        let clock = Instant::now();
        engine.process(
            &mut l[..n],
            &mut r[..n],
            bus.then_some((&side[..n], &side[..n])),
            &events,
            transport,
            &mut out,
        );
        let duration = clock.elapsed().as_secs_f64();
        allocations += ct_test::allocations() - before;
        elapsed += duration;
        load.push(100. * duration * rate as f64 / n as f64);
        max_latency = max_latency.max(engine.latency());
        for &s in l[..n].iter().chain(&r[..n]) {
            bad_output |= !s.is_finite();
            peak = peak.max(s.abs());
            if frame >= seconds * rate - rate / 10 {
                stopped = stopped.max(s.abs());
            }
        }
        blocks += 1;
        frame += n;
    }
    load.sort_unstable_by(f64::total_cmp);
    let faults = shared.viz.faults.load(Relaxed);
    let ok = !bad_output
        && allocations == 0
        && faults == 0
        && missed_ups == 0
        && touched.count_ones() as usize == modes
        && peak > 1e-6
        && (!instrument || (stopped < 1e-6 && peak <= 1.));
    println!(
        "{},{rate},{seconds},{blocks},{switches},{allocations},{faults},{missed_ups},{peak:.7},{stopped:.7},{max_latency},{:.3},{:.3},{}",
        d.slug,
        100. * elapsed / seconds as f64,
        load[load.len() * 99 / 100],
        if ok { "ok" } else { "FAIL" }
    );
    ok
}

fn main() {
    let mut seconds = 12;
    let mut rates = vec![44100, 48000, 96000];
    let mut tools = vec![];
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seconds" => seconds = args.next().unwrap().parse().unwrap(),
            "--rate" => rates = vec![args.next().unwrap().parse().unwrap()],
            _ => tools.push(arg),
        }
    }
    assert!(
        (4..=3600).contains(&seconds) && seconds % 2 == 0,
        "use an even duration of 4 to 3600 seconds"
    );
    assert!(rates.iter().all(|r| (44100..=192000).contains(r)));
    check_ids();
    for name in &tools {
        assert!(
            openata::plugins().iter().any(|p| p.def.slug == name),
            "unknown tool {name}"
        );
    }
    println!(
        "tool,rate,seconds,blocks,switches,allocations,faults,missed_ups,peak,final_peak,latency_frames,mean_wall_pct,p99_wall_pct,result"
    );
    let mut bad = 0;
    for tool in openata::plugins() {
        if tools.is_empty() || tools.iter().any(|name| name == tool.def.slug) {
            for &rate in &rates {
                if !run(&tool.def, rate, seconds) {
                    bad += 1;
                }
            }
        }
    }
    assert_eq!(bad, 0, "inspect the FAIL rows");
}
