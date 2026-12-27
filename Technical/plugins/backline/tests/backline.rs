use ct_backline::PLUGIN;
use ct_dsp::measure::{alias_floor_db, goertzel, thd};
use ct_dsp::meter::LoudnessMeter;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
const AMPS: [&str; 4] = ["Clean", "Crunch", "Lead", "Bass"];

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("room", 0.0)]).set(v);
    r
}
/// Plucked power chords, peaking at -12 dBFS.
fn guitar(secs: f32) -> Vec<f32> {
    let mut v: Vec<f32> = (0..(secs * SR) as usize)
        .map(|i| {
            let (t, p) = (i as f32 / SR, (i % 24_000) as f32 / SR);
            let root = if i % 48_000 < 24_000 { 82.4 } else { 110.0 };
            let mut s = 0.0;
            for (f, a) in [(root, 1.0), (root * 1.5, 0.8), (root * 2.0, 0.7)] {
                for n in 1..7 {
                    let n = n as f32;
                    s += a * (std::f32::consts::TAU * f * n * t).sin() / n * (-p * (1.5 + n)).exp();
                }
            }
            s
        })
        .collect();
    let k = 0.25 / peak(&v);
    v.iter_mut().for_each(|x| *x *= k);
    v
}
fn lufs(x: &[f32]) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    x.iter().for_each(|a| m.tick(*a, *a));
    m.integrated().unwrap()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn mix_zero_nulls_with_reported_latency() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = rig(&[("mix", 0.0), ("gain", 10.0), ("room", 0.5)]);
    let lat = g.engine.latency();
    let out = g.run(&l, &r, None, &[]);
    let err = out.0[lat..].iter().zip(&l).chain(out.1[lat..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!(" - latency {lat}, error {err:.1e}");
    assert!(err < 1e-6);
}

#[test]
fn gain_and_master_hold_loudness() {
    let x = guitar(2.0);
    let dry = lufs(&x);
    for (k, name) in AMPS.iter().enumerate() {
        let g: Vec<f32> = [0.0, 3.0, 6.0, 10.0].iter().map(|&g| lufs(&rig(&[("amp", k as f32), ("gain", g)]).mono(&x)) - dry).collect();
        let m: Vec<f32> = [0.0, 10.0].iter().map(|&m| lufs(&rig(&[("amp", k as f32), ("master", m)]).mono(&x)) - dry).collect();
        println!(" - {name}: gain 0/3/6/10 {g:+.1?} LU, master 0/10 {m:+.1?} LU");
        assert!(g.iter().chain(&m).all(|v| v.abs() < 4.0));
    }
}

#[test]
fn cabinets_are_equally_loud() {
    let x = guitar(2.0);
    let v: Vec<f32> = (0..6).map(|k| lufs(&rig(&[("cabinet", k as f32)]).mono(&x))).collect();
    let (lo, hi) = v.iter().fold((0.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    println!(" - loudness by cabinet {v:.1?} LUFS");
    assert!(hi - lo < 4.0);
}

/// Playing softer must clean the sound up, and each amp must be hotter than the one before.
#[test]
fn distortion_follows_touch_and_amp() {
    let d = |amp: f32, level: f32| {
        let y = rig(&[("amp", amp), ("cabinet", 5.0)]).mono(&sine(220.0, level, SR, 1.2));
        100.0 * thd(&y[24_000..], 220.0, SR, 12)
    };
    let table: Vec<[f32; 2]> = (0..4).map(|k| [d(k as f32, 0.02), d(k as f32, 0.25)]).collect();
    for (t, name) in table.iter().zip(AMPS) {
        println!(" - {name} at Gain 5: {:.1} % distortion soft (-34 dBFS), {:.1} % hard (-12 dBFS)", t[0], t[1]);
    }
    assert!(table[0][1] < table[1][1] && table[1][1] < table[2][1]);
    assert!(table[..2].iter().all(|t| t[1] > 2.0 * t[0]));
}

#[test]
fn alias_floor_of_a_high_note() {
    for (k, name) in AMPS.iter().enumerate() {
        // The highest fretted note's third harmonic region, played hard.
        let y = rig(&[("amp", k as f32), ("gain", 8.0), ("cabinet", 5.0)]).mono(&sine(2637.7, 0.25, SR, 1.5));
        let a = alias_floor_db(&y[24_000..24_000 + 32_768], 2637.7, SR, 16_000.0);
        println!(" - {name}: loudest alias {a:.1} dB");
        assert!(a < -60.0, "{name} {a}");
    }
}

#[test]
fn cabinet_rolls_off_and_mic_darkens() {
    let g = |cab: f32, mic: f32, hz: f32| {
        let y = rig(&[("amp", 0.0), ("gain", 0.0), ("master", 0.0), ("cabinet", cab), ("mic", mic)]).mono(&sine(hz, 0.02, SR, 0.7));
        db(goertzel(&y[14_400..], hz, SR) / 0.02)
    };
    let raw = [1000.0, 10_000.0].map(|hz| g(5.0, 0.0, hz));
    for k in 0..4 {
        let (mid, high) = (g(k as f32, 0.35, 1000.0) - raw[0], g(k as f32, 0.35, 10_000.0) - raw[1]);
        let (centre, edge) = (g(k as f32, 0.0, 4000.0), g(k as f32, 1.0, 4000.0));
        println!(" - cabinet {k}: 10 kHz {:.0} dB against 1 kHz; edge is {:.1} dB darker than centre at 4 kHz", high - mid, centre - edge);
        assert!(high - mid < -18.0 && centre - edge > 5.0);
    }
}

#[test]
fn gate_closes_on_noise_and_opens_on_notes() {
    let mut rng = Rng(77);
    let noise: Vec<f32> = (0..48_000).map(|_| 0.0006 * rng.bipolar()).collect();
    let quiet = |g: f32| db(rms(&rig(&[("amp", 2.0), ("gain", 8.0), ("gate", g)]).mono(&noise)[24_000..]));
    let (open, shut) = (quiet(-90.0), quiet(-55.0));
    let x = guitar(1.0);
    let (a, b) = (rig(&[("amp", 2.0)]).mono(&x), rig(&[("amp", 2.0), ("gate", -55.0)]).mono(&x));
    let lost = db(rms(&a)) - db(rms(&b));
    println!(" - amp noise {open:.0} dBFS open, {shut:.0} dBFS gated; notes lose {lost:.2} dB");
    assert!(open - shut > 40.0 && lost < 0.5);
}

/// A hard hit pulls the supply down, and it recovers.
#[test]
fn sag_compresses_and_recovers() {
    let mut x = sine(110.0, 0.5, SR, 0.4);
    x.extend(sine(110.0, 0.02, SR, 1.0));
    let early_late = |sag: f32| {
        let y = rig(&[("amp", 0.0), ("gain", 5.0), ("master", 8.0), ("sag", sag), ("cabinet", 5.0)]).mono(&x);
        let at = |s: f32| db(rms(&y[(s * SR) as usize..((s + 0.05) * SR) as usize]));
        at(1.2) - at(0.42)
    };
    let (none, full) = (early_late(0.0), early_late(1.0));
    println!(" - quiet note after a loud one swells by {none:.1} dB without sag, {full:.1} dB with");
    assert!(full - none > 1.5);
}

#[test]
fn switching_does_not_click() {
    let x = sine(150.0, 0.2, SR, 1.0);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    for (id, i, to) in [("amp", 0, 2.0), ("cabinet", 5, 2.0)] {
        let mut g = rig(&[("cabinet", 1.0)]);
        let still = step(&g.mono(&x)[24_000..]);
        g.shared.store_plain(i, to);
        let y = g.mono(&x);
        let (s, after) = (step(&y[..9600]), step(&y[24_000..]));
        println!(" - {id}: largest step {s:.4}, before {still:.4}, after {after:.4}");
        assert!(s < 1.4 * still.max(after));
    }
}
#[test]
#[ignore]
fn shots() {
    for p in ["Tight and modern", "Glass clean"] {
        ct_test::screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
    }
    // Before anything has played.
    let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
    for _ in 0..4 {
        h.frame(vec![]);
    }
    h.save(&screenshot_dir().join("silent.png")).unwrap();
}
/// Processor time for three seconds of music, unaffected by what else the machine is doing.
#[test]
#[ignore]
fn cost() {
    let ns = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.0);
    let (l, r) = music(48_000.0, 3.0, 1);
    for p in std::iter::once(None).chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let mut g = Rig::new(&PLUGIN.def, 48_000.0);
        if let Some(n) = p {
            g.preset(n);
        }
        let t = ns();
        g.run(&l, &r, None, &[]);
        println!(" - {} {:.1} % of a core", p.unwrap_or("Defaults"), (ns() - t) / 3e7);
    }
}
