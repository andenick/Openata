use ct_dsp::measure::{alias_floor_db, goertzel};
use ct_dsp::meter::LoudnessMeter;
use ct_ember::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
const LAT: usize = 82;
const NAMES: [&str; 6] = ["Smooth", "Tube", "Iron", "Diode", "Fuzz", "Fold"];

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}
fn lufs(x: &(Vec<f32>, Vec<f32>)) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    x.0.iter().zip(&x.1).for_each(|(a, b)| m.tick(*a, *b));
    m.integrated().unwrap()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn mix_zero_nulls_with_reported_latency() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = rig(&[("mix", 0.0), ("drive", 30.0), ("character", 4.0), ("clean_below", 200.0)]);
    assert_eq!(g.engine.latency(), LAT);
    let out = g.run(&l, &r, None, &[]);
    let err = out.0[LAT..].iter().zip(&l).chain(out.1[LAT..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    assert!(err < 1e-6, "error {err}");
}

/// The claim: Drive from 0 to 36 dB in every character moves integrated loudness by less than 1 LU.
#[test]
fn loudness_holds_within_1_lu() {
    let x = music(SR, 5.0, 4);
    let dry = lufs(&x);
    let mut worst = 0.0f32;
    for (k, name) in NAMES.iter().enumerate() {
        let d: Vec<f32> = [0.0, 12.0, 24.0, 36.0].iter().map(|&d| lufs(&rig(&[("character", k as f32), ("drive", d)]).run(&x.0, &x.1, None, &[])) - dry).collect();
        println!(" - {name}: loudness change at 0/12/24/36 dB {d:.2?} LU");
        worst = d.iter().fold(worst, |a, v| a.max(v.abs()));
    }
    assert!(worst < 1.0, "worst {worst:.2} LU");
}

/// Fixed match on the same music: less exact, but with no movement.
#[test]
fn fixed_match_is_static_and_close() {
    let x = music(SR, 3.0, 4);
    let dry = lufs(&x);
    let mut worst = 0.0f32;
    for (k, name) in NAMES.iter().enumerate() {
        for d in [6.0, 18.0, 30.0] {
            let v = lufs(&rig(&[("character", k as f32), ("drive", d), ("match", 1.0)]).run(&x.0, &x.1, None, &[])) - dry;
            println!(" - {name} {d} dB fixed: {v:+.2} LU");
            worst = worst.max(v.abs());
        }
    }
    assert!(worst < 4.0, "worst {worst:.2} LU");
}

#[test]
fn alias_floor_of_a_5_khz_sine() {
    let x = sine(5003.3, 0.5, SR, 2.0);
    for (k, name) in NAMES.iter().enumerate() {
        for (drive, limit) in [(20.0, -75.0), (36.0, -65.0)] {
            let y = rig(&[("character", k as f32), ("drive", drive), ("bias", 0.3)]).mono(&x);
            let a = alias_floor_db(&y[30_000..30_000 + 65_536 / 2], 5003.3, SR, 20_000.0);
            println!(" - {name} at {drive} dB: loudest alias {a:.1} dB");
            assert!(a < limit, "{name} at {drive} dB drive: {a:.1} dB");
        }
    }
}

/// Bias must raise the octave, and Smooth without it must have none.
#[test]
fn bias_makes_even_harmonics() {
    let x = sine(220.0, 0.25, SR, 1.5);
    let second = |bias: f32| {
        let y = &rig(&[("character", 0.0), ("bias", bias)]).mono(&x)[24_000..];
        db(goertzel(y, 440.0, SR) / goertzel(y, 220.0, SR))
    };
    let (none, some) = (second(0.0), second(0.6));
    println!(" - second harmonic {none:.0} dB without bias, {some:.1} dB at 60 %");
    assert!(none < -90.0 && some > -26.0, "{none:.1} {some:.1}");
}

/// Iron saturates with flux, so equal levels distort far more at 50 Hz than at 2 kHz.
#[test]
fn iron_spares_the_highs() {
    let third = |hz: f32| {
        let y = &rig(&[("character", 2.0), ("drive", 9.0), ("bias", 0.0)]).mono(&sine(hz, 0.35, SR, 1.5))[24_000..];
        db(goertzel(y, 3.0 * hz, SR) / goertzel(y, hz, SR))
    };
    let (lo, hi) = (third(50.0), third(2000.0));
    println!(" - third harmonic {lo:.1} dB at 50 Hz, {hi:.1} dB at 2 kHz");
    assert!(lo - hi > 15.0);
}

#[test]
fn clean_below_protects_the_bass() {
    let x: Vec<f32> = sine(60.0, 0.4, SR, 1.5).iter().zip(sine(1000.0, 0.1, SR, 1.5)).map(|(a, b)| a + b).collect();
    let dirt = |f: f32| {
        let y = &rig(&[("character", 0.0), ("drive", 18.0), ("clean_below", f)]).mono(&x)[24_000..];
        // Intermodulation of the bass on the 1 kHz tone, and the bass's own harmonic.
        (db(goertzel(y, 180.0, SR) / goertzel(y, 60.0, SR)), db(goertzel(y, 880.0, SR) / goertzel(y, 1000.0, SR)))
    };
    let (off, on) = (dirt(20.0), dirt(300.0));
    println!(" - third harmonic of 60 Hz {:.1} to {:.1} dB, intermodulation {:.1} to {:.1} dB", off.0, on.0, off.1, on.1);
    assert!(off.0 - on.0 > 20.0 && off.1 - on.1 > 15.0);
}

/// Dynamics to the right returns the crest factor that Drive took.
#[test]
fn dynamics_gives_the_punch_back() {
    let x = music(SR, 4.0, 4);
    // Range between the loudest and the median 20 ms of the signal.
    let swing = |x: &[f32]| {
        let mut e: Vec<f32> = x[SR as usize..].chunks(960).map(|c| db(rms(c))).collect();
        e.sort_by(f32::total_cmp);
        e[e.len() - 2] - e[e.len() / 4]
    };
    let get = |d: f32| swing(&rig(&[("drive", 24.0), ("character", 0.0), ("dynamics", d)]).run(&x.0, &x.1, None, &[]).0);
    let (dry, left, mid, right) = (swing(&x.0), get(-1.0), get(0.0), get(1.0));
    println!(" - swing: dry {dry:.1} dB, left {left:.1}, centre {mid:.1}, right {right:.1}");
    assert!((right - dry).abs() < 1.0 && left < mid - 1.0 && mid < dry - 3.0);
}

/// Changing character crossfades: no jump larger than the steady sound has anyway.
#[test]
fn switching_character_does_not_click() {
    let x = sine(110.0, 0.3, SR, 1.0);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    for (a, b) in [(0.0, 3.0), (1.0, 5.0), (2.0, 4.0)] {
        let still = [a, b].map(|k| step(&rig(&[("character", k)]).mono(&x)[24_000..]));
        let mut g = rig(&[("character", a)]);
        g.mono(&x);
        g.shared.store_plain(1, b);
        let y = g.mono(&x);
        let s = step(&y[..12_000]);
        let limit = still[0].max(still[1]);
        println!(" - {} to {}: largest step {s:.4}, steady {limit:.4}", NAMES[a as usize], NAMES[b as usize]);
        assert!(s < 1.6 * limit);
    }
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
