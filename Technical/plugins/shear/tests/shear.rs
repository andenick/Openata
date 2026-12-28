use ct_dsp::measure::{alias_floor_db, goertzel};
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_shear::{ALIAS_DB, INTO, PLUGIN};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("ceiling", 0.0), ("low_guard", 0.0), ("knee", 0.0)]);
    r.set(v);
    r
}
/// Peak after 8 times oversampling, in dB.
fn true_peak(x: &[f32]) -> f32 {
    let mut os = Oversampler::new();
    os.prepare(SR, 8, OversamplePhase::Linear);
    let mut p = 0.0f32;
    for &v in x {
        os.tick(v, |u| {
            p = p.max(u.abs());
            u
        });
    }
    db(p)
}

/// The published table: strongest false tone against how far a 5 kHz sine is driven into a hard clip.
#[test]
fn alias_floor_is_as_published() {
    let mut worst = -999.0f32;
    for (q, name) in ["Live", "High", "Best"].into_iter().enumerate() {
        let mut line = format!("{name:<5}");
        for (k, into) in INTO.into_iter().enumerate() {
            // A sine at the ceiling, driven past it.
            let mut r = rig(&[("drive", into), ("quality", q as f32)]);
            let y = r.mono(&sine(5003.3, 1.0, SR, 2.0));
            let floor = alias_floor_db(&y[16_000..16_000 + 65_536], 5003.3, SR, 20_000.0);
            line += &format!(" {floor:7.1}");
            worst = worst.max(floor - ALIAS_DB[q][k]);
        }
        println!("{line}   dB at {INTO:?} dB into the ceiling");
    }
    assert!(worst < 1.0, "{worst:.1} dB worse than published");
}

/// Under the knee the signal passes bit for bit, and Mix 0 is the input at any setting.
#[test]
fn untouched_under_the_ceiling() {
    let (l, r) = music(SR, 1.0, 4); // peaks at -6 dBFS
    for q in 0..3 {
        for v in [vec![("drive", 0.0), ("knee", 3.0), ("low_guard", 1.0)], vec![("drive", 24.0), ("low_guard", 1.0), ("mix", 0.0)]] {
            let mut rig = rig(&v);
            rig.set(&[("quality", q as f32)]);
            let lat = rig.engine.latency();
            let y = rig.run(&l, &r, None, &[]);
            assert!(y.0[lat..].iter().zip(&l).chain(y.1[lat..].iter().zip(&r)).all(|(a, b)| a == b), "quality {q}, {v:?} changed the signal");
        }
    }
}

#[test]
fn ceiling_holds_closely_or_strictly() {
    let (a, b) = music(SR, 2.0, 5);
    for (q, name) in ["Live", "High", "Best"].into_iter().enumerate() {
        let run = |strict: f32, x: (&[f32], &[f32])| {
            let mut r = rig(&[("drive", 14.0), ("ceiling", -3.0), ("quality", q as f32), ("strict", strict), ("knee", 1.5)]);
            let y = r.run(x.0, x.1, None, &[]);
            (db(peak(&y.0)) + 3.0, true_peak(&y.0) + 3.0)
        };
        let s = sine(5003.3, 0.5, SR, 1.0);
        let (mix, tone, held) = (run(0.0, (&a, &b)), run(0.0, (&s, &s)), run(1.0, (&s, &s)));
        println!("{name}: music, 8 dB in: sample {:+.2} true {:+.2} dB over; 5 kHz, 11 dB in: sample {:+.2} true {:+.2}; strict: sample {:+.3} true {:+.2}", mix.0, mix.1, tone.0, tone.1, held.0, held.1);
        assert!(held.0 < 0.001 && mix.0 < 1.8, "{name}");
    }
}

#[test]
fn bright_snare_keeps_the_soft_ceiling_at_every_quality() {
    let mut rng = Rng(91);
    let x: Vec<_> = (0..24_000).map(|i| 0.7 * rng.bipolar() * (-(i % 6000) as f32 / 950.0).exp()).collect();
    for quality in [0.0, 1.0, 2.0] {
        let settings = [("drive", 6.0), ("ceiling", -18.0), ("quality", quality)];
        let mut r = rig(&settings);
        let out = r.mono(&x);
        let over = db(peak(&out)) + 18.0;
        assert!((-1.0..1.0).contains(&over), "quality {quality}, peak {over:+.2} dB over");
        let removed = rig(&settings).set(&[("listen", 1.0)]).mono(&x);
        let lat = r.engine.latency();
        let err = out[lat..].iter().zip(&removed[lat..]).zip(&x).fold(0.0f32, |m, ((y, z), a)| m.max((y + z - a * 10f32.powf(0.3)).abs()));
        assert!(err < 1e-5);
    }
}

/// A 50 Hz note 8 dB into the ceiling with a quiet high tone on it.
#[test]
fn low_guard_keeps_bass_clean() {
    let x: Vec<f32> = sine(50.0, 0.9, SR, 2.0).iter().zip(sine(3000.0, 0.05, SR, 2.0)).map(|(a, b)| a + b).collect();
    let run = |g: f32| {
        let mut r = rig(&[("drive", 8.0), ("low_guard", g), ("knee", 1.5)]);
        let y = r.mono(&x);
        let y = &y[48_000..96_000];
        let f = goertzel(y, 50.0, SR);
        let buzz: f32 = (3..40).map(|h| goertzel(y, 50.0 * h as f32, SR).powi(2)).sum::<f32>().sqrt();
        let side = goertzel(y, 2900.0, SR).max(goertzel(y, 3100.0, SR));
        (db(buzz / f), db(side / goertzel(y, 3000.0, SR)))
    };
    let (off, on) = (run(0.0), run(1.0));
    println!("harmonics of a 50 Hz note: {:.1} dB without guard, {:.1} dB with; tone on top: sidebands {:.1} to {:.1} dB", off.0, on.0, off.1, on.1);
    assert!(on.0 < off.0 - 20.0 && on.1 < off.1 - 15.0);
}

#[test]
fn match_level_holds_loudness() {
    let (a, b) = music(SR, 2.0, 5);
    let lufs = |x: &(Vec<f32>, Vec<f32>)| {
        let mut m = ct_dsp::meter::LoudnessMeter::new();
        m.prepare(SR);
        x.0.iter().zip(&x.1).for_each(|(l, r)| m.tick(*l, *r));
        m.integrated().unwrap()
    };
    let base = lufs(&(a.clone(), b.clone()));
    let mut worst = 0.0f32;
    for d in [0.0, 6.0, 12.0] {
        let mut r = rig(&[("drive", d), ("match", 1.0), ("low_guard", 0.35)]);
        let c = lufs(&r.run(&a, &b, None, &[])) - base;
        println!("drive {d} dB with Match level: loudness {c:+.2} LU");
        worst = worst.max(c.abs());
    }
    assert!(worst < 1.5);
}

/// Shaved off plus output is the driven input.
#[test]
fn shaved_off_is_the_difference() {
    let (a, b) = music(SR, 1.0, 5);
    let run = |n: f32| rig(&[("drive", 12.0), ("low_guard", 0.5), ("listen", n)]).run(&a, &b, None, &[]).0;
    let (out, off) = (run(0.0), run(1.0));
    let lat = rig(&[]).engine.latency();
    let g = 10f32.powf(0.6);
    let err = (0..a.len() - lat).fold(0.0f32, |m, i| m.max((out[i + lat] + off[i + lat] - a[i] * g).abs()));
    println!("output + shaved off - driven input: {:.0} dBFS", db(err));
    assert!(err < 1e-5);
}

#[test]
fn switching_does_not_click() {
    let x = sine(150.0, 0.4, SR, 1.2);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let run = |moving: bool| {
        let mut r = rig(&[("drive", 6.0), ("knee", 6.0)]);
        r.block = 480;
        let mut out = vec![];
        for k in 0..100 {
            if moving && k > 10 && k % 6 == 0 {
                let i = |r: &Rig, id: &str| r.shared.index_of(id).unwrap();
                let s = r.shared.clone();
                s.store_plain(i(&r, "quality"), ((k / 6) % 3) as f32);
                s.store_plain(i(&r, "match"), ((k / 6) % 2) as f32);
                s.store_plain(i(&r, "low_guard"), ((k / 6) % 2) as f32);
            }
            let y = r.mono(&x[k * 480..k * 480 + 480]);
            out.extend(y);
        }
        step(&out[4800..])
    };
    let ratio = run(true) / run(false);
    println!("largest step while switching quality, match and guard: {ratio:.2} times that of the steady sound");
    assert!(ratio < 1.5, "{ratio}");
}

/// Extra views, only when a folder is given.
#[test]
fn views() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Round and warm", "808 without buzz", "Snare to the wall"] {
            screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
        }
        let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join("silent.png")).unwrap();
    }
}
