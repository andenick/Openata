//! Offline stereo processor stress test. Run from the repository root:
//!   cargo run --locked --offline -p openata-stack --example stack_stress
//!   cargo run --locked --offline -p openata-stack --example stack_stress -- --perf
//! The default resets each running chain, repeats two seconds and compares every bit.
//! --perf runs three 6 s passes per scene at 48 kHz / 256 frames. Each stdout
//! line is JSON. Only Engine::process is timed, excluding UI and state loading.
//! Automation splits share the original buffer's deadline, even for irregular I/O.
use ct_core::{Transport, clock::LocalTime};
use ct_test::{CountingAlloc, Rig, allocations, peak};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::atomic::Ordering::Relaxed, time::Instant};

#[global_allocator]
static ALLOCATOR: CountingAlloc = CountingAlloc;

const IRREGULAR: &[usize] = &[37, 127, 513, 64, 255, 1024, 91];
const BLOCKS: &[&[usize]] = &[&[64], &[256], &[1024], IRREGULAR];
const RATES: &[usize] = &[44_100, 48_000, 96_000];
type Stereo = (Vec<f32>, Vec<f32>);

// The stress binary has no system-library dependency in Cargo. Linux's
// 64-bit clock_gettime ABI uses two signed longs. On other platforms
// report wall times and leave thread CPU measurements null.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn thread_ns() -> u64 {
    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanos: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(id: i32, out: *mut Timespec) -> i32;
    }
    const CLOCK_THREAD_CPUTIME_ID: i32 = 3;
    let mut t = Timespec {
        seconds: 0,
        nanos: 0,
    };
    // SAFETY: t is a live, aligned output buffer of the Linux ABI size.
    assert_eq!(unsafe { clock_gettime(CLOCK_THREAD_CPUTIME_ID, &mut t) }, 0);
    (t.seconds * 1_000_000_000 + t.nanos) as u64
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn thread_ns() -> u64 {
    0
}

// Two independent test sweeps, stereo impulses and a quiet tail per cycle.
fn stimulus(rate: usize, cycles: usize) -> Stereo {
    let mut out = (vec![0.; 2 * rate * cycles], vec![0.; 2 * rate * cycles]);
    for (i, (l, r)) in out.0.iter_mut().zip(&mut out.1).enumerate() {
        let t = (i % (2 * rate)) as f64 / rate as f64;
        if t < 1.68 {
            let ph = std::f64::consts::TAU * t;
            *l = (0.23 * (ph * (53. + 830. * t)).sin()) as f32;
            *r = (0.19 * (ph * (3721. - 700. * t)).cos()) as f32;
            if i % (rate / 4) == 0 {
                *l += 0.41;
                *r -= 0.27;
            }
        }
    }
    out
}

fn six(r: &mut Rig, effect: usize, x: f32, y: f32, wet: f32) {
    r.preset("Studio path");
    for letter in 'a'..='f' {
        for (field, value) in [
            ("effect", effect as f32),
            ("x", x),
            ("y", y),
            ("mix", wet),
            ("on", 1.),
        ] {
            r.set(&[(&format!("{letter}_{field}"), value)]);
        }
    }
}

fn scenes(r: &mut Rig) -> Vec<(String, Value)> {
    let def = r.engine.def;
    let mut scenes = Vec::new();
    for p in def.library() {
        r.preset(&p.name);
        scenes.push((p.name.clone(), def.project_state(&r.shared)));
    }
    assert!(scenes.len() >= 7, "missing factory sounds");
    // Include six at once for every processor. The fast echo setting lets
    // all six return before the first edit. The maximum lag has its own test.
    for (kind, name) in [
        "drives",
        "low passes",
        "choruses",
        "echoes",
        "rooms",
        "pulses",
        "width stages",
        "compressors",
        "crushers",
    ]
    .iter()
    .enumerate()
    {
        let (x, y) = match kind {
            3 => (0., 1.),
            5 => (0.25, 1.),
            6 => (1., 0.5),
            _ => (1., 1.),
        };
        six(r, kind, x, y, 0.85);
        scenes.push((format!("Six {name}"), def.project_state(&r.shared)));
    }
    scenes
}

// Millisecond offsets within each two-second cycle. The burst changes
// routing every 2 ms, inside the 5 ms fade. State swaps and history stay
// outside the simulated callback. Parameter writes use the host API.
fn events(rate: usize, cycles: usize) -> Vec<(usize, usize)> {
    let mut times = vec![800, 850, 900, 950];
    times.extend((960..1160).step_by(2));
    times.extend([1160, 1220, 1300, 1400, 1500]);
    let mut events = vec![];
    for cycle in 0..cycles {
        for &ms in &times {
            events.push((cycle * 2 * rate + ms * rate / 1000, ms));
        }
    }
    events
}

fn change(r: &mut Rig, ms: usize, saved: &Value, transport: &mut Transport) {
    let sh = &r.shared;
    let index = |id| sh.index_of(id).unwrap();
    match ms {
        800 => {
            sh.checkpoint("Reorder");
            let order = index("order");
            sh.edit_plain(order, (sh.plain(order) + 6.) % 720.);
        }
        850 => assert_eq!(sh.undo().as_deref(), Some("Reorder")),
        900 => assert_eq!(sh.redo().as_deref(), Some("Reorder")),
        950 => {
            transport.bpm = 153.;
            transport.beats_per_bar = 3.;
        }
        960..1160 => {
            let k = (ms - 960) / 2;
            // Touch every continuous control, including both global ones.
            for (i, s) in r.engine.def.params.iter().enumerate() {
                if s.steps().is_none() {
                    sh.store_norm(i, ((i * 17 + k * 29) % 101) as f32 / 100.);
                }
            }
            // Order is a stored, nonautomatable edit. Interrupt unfinished moves.
            sh.store_plain(index("order"), ((k * 113) % 720) as f32);
            let slot = k % 6;
            let first = 9 + 4 * slot;
            sh.store_plain(first, ((k / 6 + slot) % 9) as f32);
            sh.store_plain(first + 1, if (k / 6) % 3 == 0 { 0. } else { 1. });
        }
        1160 => {
            assert!(sh.set_clock(Some(LocalTime {
                bpm: 134.,
                numerator: 7,
                denominator: 8
            })));
            transport.playing = false;
        }
        1220 => {
            let other = if saved["params"]["a_on"] == 0. {
                "Two clocks"
            } else {
                "Blank canvas"
            };
            r.preset(other);
            assert!(r.shared.clock.local().is_some());
        }
        1300 => {
            assert!(sh.set_clock(None));
            transport.playing = true;
            transport.beat = 4.5;
        }
        1400 => {
            r.engine.def.restore_project(sh, saved).unwrap();
            assert_eq!(&r.engine.def.project_state(sh), saved);
        }
        1500 => {
            transport.bpm = 120.;
            transport.beats_per_bar = 4.;
            transport.beat = 0.;
        }
        _ => unreachable!(),
    }
    while r.shared.edits.pop().is_some() {}
}

#[derive(Default)]
struct Stats {
    calls: usize,
    allocations: usize,
    wall: f64,
    cpu_ns: u64,
    peak: f32,
    load: Vec<f64>,
    late: BTreeSet<usize>,
    cpu_load: Vec<f64>,
    cpu_late: BTreeSet<usize>,
}

struct Case<'a> {
    rate: usize,
    blocks: &'a [usize],
    saved: &'a Value,
    input: &'a Stereo,
    schedule: &'a [(usize, usize)],
}

impl Case<'_> {
    fn render(&self, r: &mut Rig) -> (Stereo, Stats) {
        let rate = self.rate;
        r.engine.reset();
        r.engine.rewind_clock();
        r.shared.with_history(|h| *h = Default::default());
        r.engine.def.restore_project(&r.shared, self.saved).unwrap();
        let mut signal = self.input.clone();
        let mut transport = Transport {
            playing: true,
            ..Default::default()
        };
        let mut output = Vec::with_capacity(32);
        let mut stats = Stats::default();
        let mut next = 0;
        let mut start = 0;
        while start < signal.0.len() {
            let n = self.blocks[stats.load.len() % self.blocks.len()].min(signal.0.len() - start);
            let mut pos = start;
            let mut duration = 0.;
            let previous_cpu = stats.cpu_ns;
            while pos < start + n {
                if let Some(&(at, ms)) = self.schedule.get(next)
                    && at == pos
                {
                    change(r, ms, self.saved, &mut transport);
                    next += 1;
                }
                let end = (start + n).min(self.schedule.get(next).map_or(usize::MAX, |e| e.0));
                assert!(end > pos);
                let left = &mut signal.0[pos..end];
                let right = &mut signal.1[pos..end];
                let before = allocations();
                let cpu = thread_ns();
                let clock = Instant::now();
                r.engine
                    .process(left, right, None, &[], transport, &mut output);
                duration += clock.elapsed().as_secs_f64();
                stats.cpu_ns += thread_ns() - cpu;
                stats.allocations += allocations() - before;
                stats.calls += 1;
                assert!(output.is_empty());
                assert_eq!(r.engine.latency(), 0);
                assert!(left.iter().chain(right.iter()).all(|x| x.is_finite()));
                stats.peak = stats.peak.max(peak(left)).max(peak(right));
                // Check the actual transport seen by the engine, not just the
                // host values submitted to it. Local time survives sound recall.
                let (bpm, bar) = if r.shared.clock.local().is_some() {
                    (134., 3.5)
                } else {
                    (transport.bpm as f32, transport.beats_per_bar as f32)
                };
                assert_eq!(r.shared.viz.bpm.get(), bpm);
                assert_eq!(r.shared.clock.beats_per_bar.get(), bar);
                transport.beat += (end - pos) as f64 * transport.bpm / (60. * rate as f64);
                pos = end;
            }
            let load = duration * rate as f64 / n as f64 * 100.;
            let cpu_load = (stats.cpu_ns - previous_cpu) as f64 * 1e-7 * rate as f64 / n as f64;
            stats.load.push(load);
            stats.cpu_load.push(cpu_load);
            if load > 100. {
                stats.late.insert(start);
            }
            if cpu_load > 100. {
                stats.cpu_late.insert(start);
            }
            stats.wall += duration;
            start += n;
        }
        assert_eq!(next, self.schedule.len());
        assert_eq!(&r.engine.def.project_state(&r.shared), self.saved);
        assert_eq!(
            r.shared.viz.faults.load(Relaxed),
            0,
            "processor triggered a nonfinite reset"
        );
        assert_eq!(stats.allocations, 0, "heap traffic during processing");
        assert!(stats.peak <= 1.201, "unexpected peak {}", stats.peak);
        let initial = 4 * rate / 5;
        assert!(
            peak(&signal.0[..initial]) > 1e-6 && peak(&signal.1[..initial]) > 1e-6,
            "a channel went silent before automation"
        );
        (signal, stats)
    }

    fn run(&self, r: &mut Rig, name: &str, passes: usize) -> Value {
        let mut reference: Option<Stereo> = None;
        let mut loads = vec![];
        let mut cpu_loads = vec![];
        let mut cpus = vec![];
        let mut walls = vec![];
        let mut calls = 0;
        let mut peak = 0f32;
        let mut late = 0;
        let mut cpu_late = 0;
        let mut seen = BTreeSet::new();
        let mut repeated = BTreeSet::new();
        let mut seen_cpu = BTreeSet::new();
        let mut repeated_cpu = BTreeSet::new();
        let seconds = self.input.0.len() as f64 / self.rate as f64;
        for _ in 0..passes {
            let (actual, stats) = self.render(r);
            if let Some((left, right)) = &reference {
                for (ch, (x, y)) in [(left, &actual.0), (right, &actual.1)].iter().enumerate() {
                    if let Some(i) = y
                        .iter()
                        .zip(x.iter())
                        .position(|(a, b)| a.to_bits() != b.to_bits())
                    {
                        panic!(
                            "{name} {} Hz {:?} ch {ch} at {i}: {} vs {}",
                            self.rate, self.blocks, x[i], y[i]
                        );
                    }
                }
            } else {
                reference = Some(actual);
            }
            late += stats.late.len();
            repeated.extend(stats.late.intersection(&seen).copied());
            seen.extend(&stats.late);
            calls += stats.calls;
            peak = peak.max(stats.peak);
            loads.extend(stats.load);
            cpu_late += stats.cpu_late.len();
            repeated_cpu.extend(stats.cpu_late.intersection(&seen_cpu).copied());
            seen_cpu.extend(&stats.cpu_late);
            cpu_loads.extend(stats.cpu_load);
            cpus.push(stats.cpu_ns as f64 * 1e-7 / seconds);
            walls.push(100. * stats.wall / seconds);
        }
        loads.sort_unstable_by(f64::total_cmp);
        cpu_loads.sort_unstable_by(f64::total_cmp);
        cpus.sort_unstable_by(f64::total_cmp);
        walls.sort_unstable_by(f64::total_cmp);
        let median = |v: &[f64]| (v[(passes - 1) / 2] + v[passes / 2]) / 2.;
        let timed = median(&cpus) > 0.;
        let p99 = (99 * loads.len()).div_ceil(100) - 1;
        json!({
            "scene":name, "rate":self.rate, "blocks":self.blocks, "passes":passes,
            "stereo_frames":self.input.0.len()*passes, "buffers":loads.len(),
            "calls":calls, "peak":peak, "process_allocations":0, "faults":0,
            "bit_exact_replays":passes-1, "median_wall_pct":median(&walls),
            "median_thread_cpu_pct":timed.then(||median(&cpus)),
            "p99_deadline_pct":loads[p99],
            "worst_deadline_pct":loads[loads.len()-1], "late_buffers":late,
            "repeated_late_buffer_starts":repeated,
            "p99_cpu_deadline_pct":timed.then_some(cpu_loads[p99]),
            "worst_cpu_deadline_pct":timed.then_some(cpu_loads[cpu_loads.len()-1]),
            "cpu_late_buffers":timed.then_some(cpu_late),
            "repeated_cpu_late_starts":timed.then_some(repeated_cpu),
        })
    }
}

// A fully wet, six-stage echo can conceal 24 seconds of audio. Check that
// the same idle shortcut used by the host cannot eat the first return, then
// reset with a second impulse still in flight and require complete silence.
fn long_tail() {
    const RATE: usize = 48_000;
    const FIRST: usize = 24 * RATE;
    let mut r = Rig::new(&openata_stack::plugins()[0].def, RATE as f32);
    six(&mut r, 3, 1., 0., 1.);
    let mut transport = Transport {
        playing: true,
        bpm: 40.,
        ..Default::default()
    };
    let mut out = Vec::with_capacity(32);
    assert!(r.engine.tail() >= 24.);
    for reset in [false, true] {
        if reset {
            r.engine.reset();
        }
        let mut pos = 0;
        while pos <= FIRST {
            let mut l = [0.; 256];
            let mut rr = [0.; 256];
            if !reset && (pos == 0 || pos == 2 * RATE) {
                l[0] = 0.5;
                rr[0] = -0.25;
            }
            let before = allocations();
            assert!(!r.engine.rest(&mut l, &mut rr, None, transport));
            r.engine
                .process(&mut l, &mut rr, None, &[], transport, &mut out);
            assert_eq!(allocations(), before);
            assert!(r.engine.tail() >= 24.);
            for i in 0..l.len() {
                let expected = if !reset && pos + i == FIRST {
                    (0.5, -0.25)
                } else {
                    (0., 0.)
                };
                assert_eq!(
                    (l[i], rr[i]),
                    expected,
                    "frame {} after reset={reset}",
                    pos + i
                );
            }
            pos += l.len();
            transport.beat += l.len() as f64 * transport.bpm / (60. * RATE as f64);
        }
    }
    assert_eq!(r.shared.viz.faults.load(Relaxed), 0);
}

// Investigate a particular 96 kHz / 64-frame deadline across 32 fresh passes.
// Compare its worst timing against the positions that actually run late most often.
fn focus(name: &str, frame: usize) {
    const RATE: usize = 96000;
    const BLOCK: usize = 64;
    assert!(frame < RATE * 2 && frame.is_multiple_of(BLOCK));
    let mut r = Rig::new(&openata_stack::plugins()[0].def, RATE as f32);
    let (_, saved) = scenes(&mut r)
        .into_iter()
        .find(|(n, _)| n == name)
        .expect("unknown scene");
    let case = Case {
        rate: RATE,
        blocks: &[BLOCK],
        input: &stimulus(RATE, 1),
        schedule: &events(RATE, 1),
        saved: &saved,
    };
    let mut counts = vec![0; 2 * RATE / BLOCK];
    let mut here = Vec::new();
    let mut here_cpu = Vec::new();
    let mut reference = None;
    for _ in 0..32 {
        let (stereo, stats) = case.render(&mut r);
        if let Some(first) = &reference {
            assert_eq!(first, &stereo);
        } else {
            reference = Some(stereo);
        }
        for pos in stats.late {
            counts[pos / BLOCK] += 1;
        }
        here.push(stats.load[frame / BLOCK]);
        here_cpu.push(stats.cpu_load[frame / BLOCK]);
    }
    let most = counts.iter().max().unwrap();
    let worst: Vec<_> = counts
        .iter()
        .enumerate()
        .filter_map(|(i, n)| (*n > 0 && n == most).then_some(i * BLOCK))
        .collect();
    println!(
        "{}",
        json!({"scene":name,"frame":frame,"passes":32,"buffers":32*counts.len(),
        "late":counts.iter().sum::<usize>(),"late_here":counts[frame/BLOCK],"max_late_count":most,
        "most_frequent_starts":worst,"wall_percent_here":here,"cpu_percent_here":here_cpu})
    );
}

fn main() {
    let perf = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--perf" => true,
        [flag, name, start] if flag == "--focus" => {
            return focus(name, start.parse().expect("frame"));
        }
        _ => panic!("Usage: stack_stress [--perf | --focus SCENE START_FRAME]"),
    };
    let (passes, cycles) = if perf { (3, 3) } else { (2, 1) };
    let rates = if perf { &[48_000][..] } else { RATES };
    let patterns = if perf { &BLOCKS[1..2] } else { BLOCKS };
    let mut count = 0;
    let mut frames = 0;
    let mut buffers = 0;
    let mut late = 0;
    let mut repeated = 0;
    let mut cpu_late = 0;
    let mut cpu_repeated = 0;
    let mut timed = true;
    let mut peak = 0f64;
    for &rate in rates {
        let input = stimulus(rate, cycles);
        let schedule = events(rate, cycles);
        let mut r = Rig::new(&openata_stack::plugins()[0].def, rate as f32);
        for (name, saved) in scenes(&mut r) {
            for &blocks in patterns {
                let case = Case {
                    rate,
                    blocks,
                    saved: &saved,
                    input: &input,
                    schedule: &schedule,
                };
                let result = case.run(&mut r, &name, passes);
                frames += input.0.len() * passes;
                buffers += result["buffers"].as_u64().unwrap();
                late += result["late_buffers"].as_u64().unwrap();
                timed &= result["cpu_late_buffers"].is_number();
                cpu_late += result["cpu_late_buffers"].as_u64().unwrap_or_default();
                cpu_repeated += result["repeated_cpu_late_starts"]
                    .as_array()
                    .map_or(0, Vec::len);
                repeated += result["repeated_late_buffer_starts"]
                    .as_array()
                    .unwrap()
                    .len();
                peak = peak.max(result["peak"].as_f64().unwrap());
                count += 1;
                println!("{result}");
            }
        }
    }
    long_tail();
    println!(
        "{}",
        json!({
            "cases":count, "passes":count*passes, "bit_exact_replays":count*(passes-1),
            "stereo_frames":frames, "buffers":buffers, "late_buffers":late,
            "repeated_late_positions":repeated, "peak":peak,
            "cpu_late_buffers":timed.then_some(cpu_late),
            "repeated_cpu_late_positions":timed.then_some(cpu_repeated),
            "process_allocations":0, "faults":0, "six_echo_24s_return_and_reset":true,
        })
    );
}

#[test]
fn rapid_edits_obey_the_original_host_buffer_budget() {
    let rate = 44_100;
    let input = stimulus(rate, 1);
    let schedule = events(rate, 1);
    let mut r = Rig::new(&openata_stack::plugins()[0].def, rate as f32);
    let (name, saved) = scenes(&mut r)
        .into_iter()
        .find(|(name, _)| name == "Six rooms")
        .unwrap();
    let case = Case {
        rate,
        blocks: &[1024],
        saved: &saved,
        input: &input,
        schedule: &schedule,
    };
    let result = case.run(&mut r, &name, 2);
    let expected = 2 * input.0.len().div_ceil(1024);
    let extra = schedule
        .iter()
        .filter(|(frame, _)| frame % 1024 != 0)
        .count();
    assert_eq!(result["buffers"], expected);
    assert_eq!(result["calls"], expected + 2 * extra);
    assert_eq!(result["bit_exact_replays"], 1);
}

#[test]
fn maximum_delay_returns_after_24_seconds_and_reset_clears_it() {
    long_tail();
}
