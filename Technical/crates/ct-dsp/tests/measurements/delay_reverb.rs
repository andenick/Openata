use crate::{RATES, show, torture};
use ct_dsp::delay::*;
use ct_dsp::measure::*;
use ct_dsp::reverb::*;

#[test]
fn delay_reads_are_exact_at_whole_samples() {
    let mut d = DelayLine::with_capacity(100);
    for i in 0..500 {
        d.push(i as f32);
        if i >= 100 {
            assert_eq!(d.read(0), i as f32);
            assert_eq!(d.read(100), (i - 100) as f32);
            assert!((d.read_linear(41.25) - (i as f32 - 41.25)).abs() < 1e-3);
            assert!((d.read_cubic(41.25) - (i as f32 - 41.25)).abs() < 1e-3);
            assert_eq!(d.read(5000), (i - 100) as f32);
        }
    }
}

#[test]
fn fractional_delay_accuracy() {
    let sr = 48000.0;
    for f in [100.0, 1000.0, 5000.0] {
        let x = sine(f, sr, 48000, 1.0);
        let mut d = DelayLine::with_capacity(64);
        let mut t = Thiran::new();
        t.set_delay_at(0.8, f, sr);
        let (mut c, mut a) = (Vec::new(), Vec::new());
        for &v in &x {
            d.push(v);
            c.push(d.read_cubic(10.5));
            a.push(t.tick(d.read(10)));
        }
        for (name, y, want) in [("cubic", &c, 10.5), ("Thiran", &a, 10.8)] {
            let h = tone(&y[4800..], f, sr) / tone(&x[4800..], f, sr);
            let w = std::f64::consts::TAU * f as f64 / sr as f64;
            let turns = -h.arg() / std::f64::consts::TAU;
            let whole = (want * w / std::f64::consts::TAU - turns).round();
            let got = (turns + whole) * std::f64::consts::TAU / w;
            assert!((got - want).abs() < 2e-3, "{name} {f}: {got}");
            if name == "Thiran" {
                assert!(db(h.norm()).abs() < 1e-3);
            }
        }
    }
}

#[test]
fn multitap_and_mod_delay() {
    for sr in RATES {
        let mut m = MultiTap::new();
        m.prepare(sr, 100.0);
        m.set_taps(&[
            Tap {
                time_ms: 10.0,
                gain: 1.0,
                pan: -1.0,
            },
            Tap {
                time_ms: 20.0,
                gain: 0.5,
                pan: 1.0,
            },
        ]);
        m.reset();
        let y: Vec<(f32, f32)> = impulse(8192).iter().map(|&x| m.tick(x)).collect();
        let (a, b) = ((0.01 * sr) as usize, (0.02 * sr) as usize);
        assert!((y[a].0 - 1.0).abs() < 1e-3 && (y[b].1 - 0.5).abs() < 1e-3);

        let mut d = ModDelay::new(1);
        d.prepare(sr, 50.0);
        d.set(10.0, 0.0, 1.0, 0.5);
        d.reset();
        let y: Vec<f32> = impulse(8192).iter().map(|&x| d.tick(x)).collect();
        assert!(
            (y[a] - 1.0).abs() < 1e-3 && (y[2 * a] - 0.5).abs() < 2e-3,
            "{} {}",
            y[a],
            y[2 * a]
        );
        // Vibrato depth: ±1 ms at 1 Hz shifts pitch by up to 2π·0.001 = 0.63 %.
        d.set(10.0, 1.0, 1.0, 0.0);
        d.reset();
        let y: Vec<f32> = sine(1000.0, sr, sr as usize, 1.0)
            .iter()
            .map(|&x| d.tick(x))
            .collect();
        assert!(is_sane(&y, 1.01));
    }
}

fn fdn_ir<const N: usize>(sr: f32, seconds: f32, setup: impl Fn(&mut Fdn<N>)) -> Vec<f32> {
    let mut f = Fdn::<N>::new();
    f.prepare(sr, 60.0);
    setup(&mut f);
    f.reset();
    impulse((sr * seconds) as usize)
        .iter()
        .map(|&x| f.tick(x, x).0)
        .collect()
}

#[test]
fn fdn_rt60_is_accurate() {
    let mut worst = 0.0f32;
    for sr in RATES {
        for mix in [FdnMix::Hadamard, FdnMix::Householder] {
            for t in [0.5, 2.0] {
                let ir = fdn_ir::<8>(sr, t * 1.5, |f| {
                    f.set_mix(mix);
                    f.set_decay(Decay::flat(t));
                });
                for band in [500.0, 1000.0, 4000.0] {
                    let e = (rt60_band(&ir, sr, band) / t - 1.0) * 100.0;
                    worst = worst.max(e.abs());
                }
            }
        }
        // Frequency-dependent decay, 16 lines, reduced size.
        let d = Decay {
            low_s: 3.0,
            mid_s: 2.0,
            high_s: 0.8,
            low_hz: 200.0,
            high_hz: 4000.0,
        };
        let ir = fdn_ir::<16>(sr, 5.0, |f| {
            f.set_decay(d);
            f.set_size(0.6);
        });
        // Scooped: mids shortest.
        let scoop = Decay {
            low_s: 3.0,
            mid_s: 1.0,
            high_s: 2.0,
            low_hz: 200.0,
            high_hz: 5000.0,
        };
        let ir2 = fdn_ir::<16>(sr, 5.0, |f| f.set_decay(scoop));
        assert!(
            (rt60_band(&ir2, sr, 1000.0) - 1.0).abs() < 0.15,
            "{}",
            rt60_band(&ir2, sr, 1000.0)
        );
        for (band, want) in [(40.0, 3.0), (900.0, 2.0), (16000.0, 0.8)] {
            let got = rt60_band(&ir, sr, band);
            show(
                &format!("FDN16 RT60 at {band} Hz, {sr}, set {want} s"),
                got as f64,
                "±12 %",
            );
            assert!((got / want - 1.0).abs() < 0.12, "{band}: {got}");
        }
    }
    show("FDN8 flat RT60 worst error", worst as f64, "< 4 %");
    assert!(worst < 4.0);
}

#[test]
fn fdn_freeze_and_modulation() {
    let sr = 48000.0;
    let mut f = Fdn8::new();
    f.prepare(sr, 60.0);
    f.set_decay(Decay::flat(4.0));
    for x in white_noise(48000, 0.3, 1) {
        f.tick(x, -x);
    }
    f.set_freeze(true);
    let mut level = |s: usize| {
        let y: Vec<f32> = (0..s * 48000).map(|_| f.tick(1.0, 1.0).0).collect();
        rms(&y[y.len() - 48000..])
    };
    let (a, b) = (level(1), level(60));
    show("FDN freeze drift over 60 s", db((b / a) as f64), "< 0.1 dB");
    assert!(db((b / a) as f64).abs() < 0.1);
    // Modulated: bounded, and decay in the midrange still right.
    let ir = fdn_ir::<8>(sr, 3.0, |f| {
        f.set_decay(Decay::flat(2.0));
        f.set_modulation(0.3);
    });
    let t = rt60_band(&ir, sr, 1000.0);
    show("FDN8 modulated RT60 at 1 kHz, set 2 s", t as f64, "±10 %");
    assert!((t - 2.0).abs() < 0.2);
}

#[test]
fn diffuser_is_allpass() {
    for sr in RATES {
        let mut d = Diffuser::new();
        d.prepare(sr, &[4.7, 3.6, 12.7, 9.3]);
        let ir: Vec<f32> = impulse(sr as usize).iter().map(|&x| d.tick(x)).collect();
        for f in [50.0, 432.1, 3000.0, 15000.0] {
            assert!(db(response(&ir, f, sr).norm()).abs() < 0.01);
        }
        assert!(peak(&ir) < 0.5);
    }
}

#[test]
fn plate_decay_and_decorrelation() {
    let mut times = Vec::new();
    for sr in RATES {
        for want in [1.0, 3.0] {
            let mut p = Plate::new();
            p.prepare(sr);
            p.set(want, 0.0, 20000.0, 20000.0, 0.0);
            let (l, r): (Vec<f32>, Vec<f32>) = impulse((sr * want * 1.5) as usize)
                .iter()
                .map(|&x| p.tick(x, x))
                .unzip();
            let t = rt60_band(&l, sr, 500.0);
            show(
                &format!("plate RT60 at 500 Hz, {sr}, set {want} s"),
                t as f64,
                "±10 %",
            );
            assert!((t / want - 1.0).abs() < 0.10);
            times.push(t / want);
            let k = sr as usize / 5;
            let dot: f32 = l[k..].iter().zip(&r[k..]).map(|(a, b)| a * b).sum();
            let c = dot / (rms(&l[k..]) * rms(&r[k..]) * (l.len() - k) as f32);
            assert!(c.abs() < 0.3, "correlation {c}");
        }
    }
    let (lo, hi) = times
        .iter()
        .fold((9.0f32, 0.0f32), |a, &t| (a.0.min(t), a.1.max(t)));
    show(
        "plate RT60 spread over sample rates",
        ((hi / lo - 1.0) * 100.0) as f64,
        "%",
    );
}

#[test]
fn early_reflections_follow_geometry() {
    for sr in RATES {
        let mut e = EarlyReflections::new();
        e.prepare(sr);
        // Source and listener on the centre line, 2 m apart: the floor and ceiling images arrive
        // together, after sqrt(2² + 4²) - 2 m.
        e.set_room(&Room {
            size_m: [8.0, 10.0, 4.0],
            source: [0.5, 0.6, 0.5],
            listener: [0.5, 0.4, 0.5],
            reflection: 0.5,
            damping_hz: 20000.0,
        });
        assert_eq!(e.taps().len(), 24);
        let want = ((20f32.sqrt() - 2.0) / 343.0 * sr) as u32;
        let gain = 2.0 / 20f32.sqrt() * 0.5 * std::f32::consts::FRAC_1_SQRT_2;
        let hits = e
            .taps()
            .iter()
            .filter(|t| t.0.abs_diff(want) <= 1 && (t.1 - gain).abs() < 1e-3)
            .count();
        assert_eq!(hits, 2);
        let y: Vec<f32> = impulse(sr as usize / 2)
            .iter()
            .map(|&x| e.tick(x).0)
            .collect();
        assert!(y[..want as usize - 1].iter().all(|v| *v == 0.0) && peak(&y) > 0.1);
    }
}

#[test]
fn delays_and_reverbs_survive_torture() {
    torture(
        "fdn",
        20.0,
        || {
            let mut f = Fdn16::new();
            f.prepare(48000.0, 50.0);
            f.set_modulation(5.0);
            f.set_decay(Decay::flat(30.0));
            f
        },
        |f, x| f.tick(x, x).0,
    );
    torture(
        "plate",
        40.0,
        || {
            let mut p = Plate::new();
            p.prepare(48000.0);
            p.set(60.0, 20.0, 20000.0, 20000.0, 1.0);
            p
        },
        |p, x| p.tick(x, x).0,
    );
    torture(
        "early",
        10.0,
        || {
            let mut e = EarlyReflections::new();
            e.prepare(48000.0);
            e
        },
        |e, x| e.tick(x).0,
    );
    torture(
        "mod delay",
        110.0,
        || {
            let mut d = ModDelay::new(1);
            d.prepare(48000.0, 20.0);
            d.set(5.0, 5.0, 9.0, 0.99);
            d
        },
        |d, x| d.tick(x),
    );
    // Unprepared types must not panic.
    let _ = (
        Fdn8::new().tick(1.0, 1.0),
        Plate::new().tick(1.0, 1.0),
        EarlyReflections::new().tick(1.0),
    );
    let _ = (
        ModDelay::new(1).tick(1.0),
        MultiTap::new().tick(1.0),
        Diffuser::new().tick(1.0),
    );
}

#[test]
fn reverb_parameters_can_move_while_sounding() {
    let sr = 48000.0;
    let mut r = ct_dsp::util::Rng::new(1);
    let mut f = Fdn8::new();
    f.prepare(sr, 80.0);
    let mut m = MultiTap::new();
    m.prepare(sr, 200.0);
    for i in 0..480_000 {
        if i % 512 == 0 {
            f.set_size(r.uniform());
            f.set_decay(Decay {
                low_s: 20.0 * r.uniform(),
                mid_s: 20.0 * r.uniform(),
                high_s: 20.0 * r.uniform(),
                low_hz: 200.0,
                high_hz: 5000.0,
            });
            m.set_taps(
                &[Tap {
                    time_ms: 200.0 * r.uniform(),
                    gain: 1.0,
                    pan: r.bipolar(),
                }][..(i / 512) % 2],
            );
        }
        let x = 0.3 * r.bipolar();
        let (y, z) = (f.tick(x, x), m.tick(x));
        assert!(y.0.abs() < 20.0 && z.0.abs() < 1.0, "{y:?} {z:?}");
    }
    // A finished tail is exactly silent, so nothing burns CPU on denormals.
    f.set_decay(Decay::flat(0.2));
    let last = (0..480_000).map(|_| f.tick(0.0, 0.0).0).last().unwrap();
    assert_eq!(last, 0.0);
}
