use ct_dsp::measure::alias_floor_db;
use ct_dsp::meter::LoudnessMeter;
use ct_test::*;
use ct_tracer::PLUGIN;
use ct_ui::{Headless, vec2};
use std::sync::Arc;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// One bar at 120 bpm.
const BAR: usize = 96_000;
const LATENCY: usize = 82;

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("volume", 0.0), ("filter", 0.0)]).set(v);
    r
}
/// Largest difference between `out` and `input` delayed by the reported latency.
fn error(out: &[f32], input: &[f32]) -> f32 {
    out[LATENCY..].iter().zip(input).fold(0.0, |a, (x, y)| a.max((x - y).abs()))
}
fn loudness(l: &[f32], r: &[f32]) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    l.iter().zip(r).for_each(|(a, b)| m.tick(*a, *b));
    m.integrated().unwrap()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Kick pump", "Side to side", "Broken radio", "Four-bar swell", "Plucked by hits"] {
            screenshot(&PLUGIN, Some(p), true, &format!("tracer_{}.png", p.replace(' ', "_")));
        }
    }
}

#[test]
fn nulls_at_mix_zero_and_with_nothing_to_move() {
    let (l, r) = music(SR, 1.0, 4);
    let mut a = rig(&[("volume", 1.0), ("filter", 1.0), ("pan", 1.0), ("drive", 1.0), ("level", 12.0), ("mix", 0.0)]);
    assert_eq!(a.engine.latency(), LATENCY);
    let mut b = rig(&[]);
    for rig in [&mut a, &mut b] {
        let out = rig.run(&l, &r, None, &[]);
        let e = error(&out.0, &l).max(error(&out.1, &r));
        println!("null error {e:.1e}");
        assert!(e < 1e-6);
    }
}

/// Every factory pattern uses the song position, so bar 1 and bar 101 must sound the same.
#[test]
fn loops_repeat_exactly() {
    let (bar, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = bar.iter().cycle().take(3 * BAR).copied().collect();
    let render = |beat: f64| {
        let mut r = rig(&[("volume", 0.9), ("filter", 0.6), ("pan", 0.4), ("drive", 0.5), ("swing", 0.6), ("spread", 0.2)]);
        r.transport.beat = beat;
        r.run(&x, &x, None, &[]).0
    };
    let (a, b) = (render(0.0), render(400.0));
    let diff = |a: &[f32], b: &[f32]| db(a.iter().zip(b).fold(0.0f32, |m, (x, y)| m.max((x - y).abs())));
    let (next_bar, later) = (diff(&a[BAR..2 * BAR], &a[2 * BAR..]), diff(&a, &b));
    println!("bar to bar {next_bar:.0} dB, bar 1 to bar 101 {later:.0} dB");
    assert!(next_bar < -80.0 && later < -80.0);
}

/// Constant input, so the output is the gain itself.
#[test]
fn volume_follows_the_line() {
    let x = vec![0.5; BAR];
    let y = rig(&[("shape", 2.0), ("volume", 0.75), ("smooth", 0.0)]).mono(&x);
    let worst = (1..32).map(|k| {
        let t = k as f32 / 32.0 + 0.01;
        (y[(t * BAR as f32) as usize + LATENCY] / 0.5 - (1.0 - 0.75 * t)).abs()
    });
    let worst = worst.fold(0.0, f32::max);
    println!("largest gain error {worst:.5}");
    assert!(worst < 0.002);
    // A stepped gate at full depth is silent where it is closed, and a falling line flips.
    let gate = rig(&[("shape", 6.0), ("join", 0.0), ("volume", 1.0), ("smooth", 0.0)]).mono(&x);
    assert!((gate[BAR / 4] - 0.5).abs() < 1e-6 && gate[BAR * 3 / 4].abs() < 1e-6);
    let flipped = rig(&[("shape", 6.0), ("join", 0.0), ("volume", -1.0), ("smooth", 0.0)]).mono(&x);
    assert!(flipped[BAR / 4].abs() < 1e-6 && (flipped[BAR * 3 / 4] - 0.5).abs() < 1e-6);
    // 10 to 90 % of an edge without any smoothing: fast, but not a tick.
    let edge = gate[BAR / 2 - 200..BAR / 2 + 400].iter().filter(|v| **v > 0.05 && **v < 0.45).count();
    println!("gate edge {:.2} ms", edge as f32 / 48.0);
    assert!((30..60).contains(&edge));
}

#[test]
fn pan_keeps_power() {
    let x = sine(1000.0, 0.2, SR, 2.0);
    let (l, r) = rig(&[("shape", 3.0), ("pan", 1.0)]).run(&x, &x, None, &[]);
    let at = |t: f32| {
        let a = (t * BAR as f32) as usize;
        let (a, b) = (rms(&l[a..a + 960]), rms(&r[a..a + 960]));
        (db((a * a + b * b).sqrt()), db(b) - db(a))
    };
    let (start, mid, end) = (at(0.05), at(0.47), at(0.9));
    println!("power {:.2} {:.2} {:.2} dB, right minus left {:.1} {:.1} {:.1} dB", start.0, mid.0, end.0, start.1, mid.1, end.1);
    assert!((start.0 - end.0).abs() < 0.1 && (mid.0 - end.0).abs() < 0.1);
    assert!(start.1 < -15.0 && end.1 > 12.0);
}

/// All points at the top: the saturator is fully on the whole time.
#[test]
fn drive_changes_tone_not_loudness() {
    let ids: Vec<String> = (1..=32).map(|k| format!("p{k:02}")).collect();
    let mut v: Vec<(&str, f32)> = ids.iter().map(|i| (i.as_str(), 1.0)).collect();
    v.push(("shape", 0.0));
    let (l, r) = music(SR, 3.0, 4);
    let run = |d: f32| {
        let mut rig = rig(&v);
        rig.set(&[("drive", d)]);
        let (a, b) = rig.run(&l, &r, None, &[]);
        loudness(&a, &b)
    };
    let clean = run(0.0);
    let change: Vec<f32> = [0.25, 0.5, 1.0].iter().map(|d| run(*d) - clean).collect();
    println!("loudness change at 7, 15 and 30 dB of drive: {change:.1?} LU");
    let mut full = rig(&v);
    full.set(&[("drive", 1.0)]);
    let y = full.mono(&sine(4999.3, 0.5, SR, 1.0));
    let floor = alias_floor_db(&y[8000..8000 + 32768], 4999.3, SR, 20_000.0);
    println!("alias floor {floor:.1} dB for 5 kHz at 30 dB of drive");
    assert!(floor < -80.0);
    assert!(change.iter().all(|c| c.abs() < 3.0));
}

#[test]
fn editing_the_line_does_not_click() {
    let x = sine(110.0, 0.5, SR, 1.0);
    let step = |x: &[f32]| x[2000..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut r = rig(&[("shape", 4.0), ("volume", 0.5), ("length", 11.0)]);
    let before = r.mono(&x);
    let still = step(&before);
    let mut worst = 0.0f32;
    let mut last = *before.last().unwrap();
    for k in 0..40 {
        r.set(&[("shape", (k * 5 % 15) as f32), ("length", (8 + k % 7) as f32), ("offset", (k % 5) as f32 * 0.1)]);
        let y = r.mono(&x[k * 960..(k + 1) * 960]);
        worst = worst.max((y[0] - last).abs()).max(y.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs())));
        last = y[959];
    }
    println!("largest step {:.1} times the steady sound", worst / still);
    assert!(worst / still < 3.0);
}

/// Eight clicks into a held chord: the line must start eight times, at once.
#[test]
fn hits_start_the_line() {
    let mut key = vec![0.0; 2 * BAR];
    for k in 0..8 {
        for i in 0..2000 {
            key[k * 24_000 + 1000 + i] = 0.6 * (-(i as f32) / 300.0).exp() * if i % 60 < 30 { 1.0 } else { -1.0 };
        }
    }
    let x = vec![0.3; 2 * BAR];
    let mut r = rig(&[("shape", 2.0), ("run", 3.0), ("length", 8.0), ("volume", 1.0), ("smooth", 0.0)]);
    let y = r.run(&x, &x, Some((&key, &key)), &[]).0;
    let hits = r.shared.viz.get(6);
    let first = y[1000..].iter().position(|v| *v > 0.27).unwrap() as f32 - LATENCY as f32;
    let before = peak(&y[..1000]);
    println!("{hits} hits, open {:.1} ms after the first, {before:.3} before it", first / 48.0);
    assert!(hits == 8.0 && first / 48.0 < 6.0 && before < 0.02);
}

/// The low band must pass a full-depth gate untouched.
#[test]
fn keep_below_holds_the_bass() {
    let level = |hz: f32| {
        let x = sine(hz, 0.5, SR, 2.0);
        let y = rig(&[("shape", 6.0), ("join", 0.0), ("volume", 1.0), ("keep_below", 150.0)]).mono(&x);
        db(rms(&y[60_000..90_000])) - db(rms(&x))
    };
    let (low, high) = (level(40.0), level(1500.0));
    println!("while the gate is shut: 40 Hz {low:.2} dB, 1.5 kHz {high:.0} dB");
    assert!(low.abs() < 0.5 && high < -60.0);
}

#[test]
fn drawing_in_the_picture_writes_points() {
    let shared = Arc::new(ct_core::Shared::new(PLUGIN.def.params));
    let mut h = Headless::new(&PLUGIN, shared.clone(), true, 1.0);
    h.frame(vec![]);
    let field = ct_ui::editor::layout(&PLUGIN).hero;
    let at = |x: f32, y: f32| field.min + vec2(22.0 + x * 578.0, 20.0 + y * 180.0);
    let plain = |id: &str| shared.plain(shared.index_of(id).unwrap());
    let untouched = plain("p30");
    // Left to right, top to bottom, over the first three quarters.
    h.drag(at(0.01, 0.0), at(0.75, 1.0), Default::default());
    let pts: Vec<f32> = (1..=24).map(|k| plain(&format!("p{k:02}"))).collect();
    println!("{pts:.2?}");
    assert_eq!(plain("shape"), 0.0);
    assert!(pts.windows(2).all(|w| w[1] < w[0] + 0.01) && pts[0] > 0.9 && pts[23] < 0.1);
    assert!((plain("p30") - untouched).abs() > 1e-3, "the rest of the factory line is copied");
    shared.undo();
    assert_eq!(plain("shape"), 8.0);
}

#[test]
fn load_with_everything_on() {
    let (l, r) = music(SR, 2.0, 4);
    let load = |v: &[(&str, f32)]| {
        let mut best = f32::MAX;
        for _ in 0..3 {
            let mut rig = rig(v);
            let t = std::time::Instant::now();
            rig.run(&l, &r, None, &[]);
            best = best.min(t.elapsed().as_secs_f32() / 2.0);
        }
        best * 100.0
    };
    let (none, filter, drive) = (load(&[]), load(&[("filter", 1.0)]), load(&[("drive", 1.0)]));
    let all = load(&[("volume", 1.0), ("filter", 1.0), ("pan", 1.0), ("drive", 1.0), ("keep_below", 150.0), ("spread", 0.2)]);
    println!("load: nothing {none:.1} %, filter {filter:.1} %, drive {drive:.1} %, everything {all:.1} %");
    // Loose, because other builds may share the machine. NOTES has the figures from a quiet run.
    assert!(all < 80.0);
}
