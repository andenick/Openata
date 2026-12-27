use ct_dsp::measure::goertzel;
use ct_pump::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(v);
    rig
}
/// A constant input shows the gain itself.
fn ones(secs: f32) -> Vec<f32> {
    vec![1.0; (SR * secs) as usize]
}

#[test]
fn amount_zero_is_the_input() {
    let (l, r) = music(SR, 1.0, 4);
    let y = rig(&[("amount", 0.0)]).run(&l, &r, None, &[]);
    assert!(y.0 == l && y.1 == r);
}

/// At 120 bpm a quarter is 24000 samples.
#[test]
fn dips_on_the_beat_and_is_back_on_time() {
    let y = rig(&[("amount", 0.75), ("length", 0.5), ("hold", 0.2), ("drop", 5.0)]).mono(&ones(4.0));
    let mut worst = 0.0f32;
    for beat in 1..7 {
        let at = beat * 24_000;
        // Down from the beat until the end of Hold, a tenth of the cycle later.
        for i in [at + 150, at + 2_000] {
            worst = worst.max((db(y[i]) + 12.04).abs());
        }
        worst = worst.max(db(y[at + 12_200]).abs());
    }
    let at = |i: usize| db(y[24_000 + i]);
    println!("on the beat {:.2} dB, 3 ms later {:.2} dB, at the end of Length {:.2} dB; largest error {worst:.3} dB", at(0), at(144), at(12_000));
    assert!(at(0) < -11.8 && worst < 0.1);
}

/// Long enough for drift to show, at an awkward tempo, in awkward blocks.
#[test]
fn stays_locked_to_the_song() {
    let render = |block: usize, start: f64| {
        let mut g = rig(&[("rate", 8.0)]);
        g.block = block;
        g.transport.bpm = 127.3;
        g.transport.beat = start;
        g.mono(&ones(1.0))
    };
    let (a, b, late) = (render(256, 0.0), render(37, 0.0), render(256, 4096.0));
    let diff = |x: &[f32], y: &[f32]| x.iter().zip(y).fold(0.0f32, |m, (p, q)| m.max((p - q).abs()));
    let (blocks, bars) = (diff(&a, &b), diff(&a, &late));
    println!("block sizes differ by {blocks:.1e}, bar 1 and bar 1025 by {bars:.1e}");
    assert!(blocks < 1e-4 && bars < 1e-4);
}

#[test]
fn free_time_is_exact() {
    let y = rig(&[("trigger", 2.0), ("free_time", 730.0), ("drop", 2.0)]).mono(&ones(8.0));
    let dips: Vec<usize> = (1..y.len()).filter(|&i| y[i - 1] > 0.6 && y[i] <= 0.6).collect();
    let ms = (dips[dips.len() - 1] - dips[0]) as f32 / (dips.len() - 1) as f32 / 48.0;
    println!("cycle {ms:.2} ms, want 730");
    assert!((ms - 730.0).abs() < 0.1);
}

/// Kicks at `amp` every 0.41 s over a held bass and hats.
fn kit(amp: f32, secs: f32) -> (Vec<f32>, usize) {
    let every = (0.41 * SR) as usize;
    let n = (secs * SR) as usize;
    let mut rng = Rng(5);
    let x = (0..n)
        .map(|i| {
            let t = (i % every) as f32 / SR;
            let hat = rng.bipolar() * (-(((i + every / 2) % every) as f32 / SR) * 60.0).exp();
            let kick = (std::f32::consts::TAU * (50.0 * t + 4.0 * (1.0 - (-t * 40.0).exp()))).sin() * (-t * 14.0).exp();
            amp * (kick + 0.5 * hat)
        })
        .collect();
    (x, n.div_ceil(every))
}

#[test]
fn sidechain_ducks_once_per_kick_at_any_level() {
    for amp in [0.8, 0.05] {
        let (kick, count) = kit(amp, 4.0);
        let mut g = rig(&[("trigger", 1.0), ("length", 0.5), ("drop", 3.0), ("amount", 0.9)]);
        let x = ones(4.0);
        let y = g.run(&x, &x, Some((&kick, &kick)), &[]).0;
        let hits = g.shared.viz.get(4) as usize;
        let every = (0.41 * SR) as usize;
        let late = (1..count).map(|k| y[k * every..].iter().position(|v| *v < 0.55).unwrap() as f32 / 48.0).fold(0.0f32, f32::max);
        println!("kick at {:.0} dB: {hits} ducks for {count} kicks, halfway down after {late:.1} ms", db(amp));
        assert_eq!(hits, count);
        assert!(late < 8.0);
    }
}

#[test]
fn steady_bass_in_the_sidechain_does_not_trigger() {
    let bass = sine(45.0, 0.5, SR, 4.0);
    let mut g = rig(&[("trigger", 1.0)]);
    g.run(&ones(4.0), &ones(4.0), Some((&bass, &bass)), &[]);
    let hits = g.shared.viz.get(4);
    println!("{hits} hits in 4 s of a steady 45 Hz note");
    assert!(hits <= 1.0);
}

#[test]
fn unconnected_sidechain_follows_the_beat() {
    let x = ones(2.0);
    let beat = rig(&[]).mono(&x);
    let mut g = rig(&[("trigger", 1.0)]);
    let y = g.mono(&x);
    assert!(beat == y);
    assert_eq!(g.shared.viz.get(3), 2.0);
}

#[test]
fn highs_can_stay_still() {
    let (lo, hi) = (sine(60.0, 0.3, SR, 0.5), sine(5000.0, 0.3, SR, 0.5));
    let x: Vec<f32> = lo.iter().zip(&hi).map(|(a, b)| a + b).collect();
    // Hold for almost the whole cycle, to measure the bottom.
    let y = rig(&[("highs", 0.0), ("split", 300.0), ("amount", 0.75), ("length", 1.0), ("hold", 0.9)]).mono(&x);
    let part = 9_600..19_200;
    let g = |hz: f32| db(goertzel(&y[part.clone()], hz, SR)) - db(goertzel(&x[part.clone()], hz, SR));
    let (l, h) = (g(60.0), g(5000.0));
    println!("60 Hz {l:.2} dB, 5 kHz {h:.3} dB");
    assert!((l + 12.04).abs() < 0.3 && h.abs() < 0.05);
}

/// Largest change of gain from one sample to the next, in normal use and when the song jumps.
#[test]
fn never_steps() {
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let normal = step(&rig(&[("amount", 1.0), ("drop", 6.0)]).mono(&ones(2.0)));
    let mut g = rig(&[("amount", 1.0), ("length", 1.0)]);
    let mut y = g.mono(&ones(0.45));
    g.transport.beat = 8.02;
    y.extend(g.mono(&ones(0.3)));
    let i = g.shared.index_of("length").unwrap();
    for k in 0..20 {
        g.shared.store_norm(i, (k % 2) as f32);
        y.extend(g.mono(&ones(0.013)));
    }
    let jump = step(&y);
    println!("largest step {normal:.4} in normal use, {jump:.4} when the song or Length jumps");
    assert!(normal < 0.01 && jump < 0.04);
}

/// More views for people working on the picture: `CT_SCREENSHOTS=dir cargo test -- --ignored views`.
#[test]
#[ignore]
fn views() {
    static LATE: ct_core::Preset = ct_core::Preset { name: "Late", desc: "only for this picture", values: &[("offset", 60.0), ("highs", 0.4)] };
    static P: ct_ui::Plugin = ct_ui::Plugin { def: ct_core::PluginDef { presets: &[LATE], ..PLUGIN.def }, ..PLUGIN };
    screenshot(&P, Some("Late"), true, "pump_a_late.png");
    for p in PLUGIN.def.presets {
        screenshot(&PLUGIN, Some(p.name), true, &format!("pump_{}.png", p.name.replace(' ', "_")));
    }
}
