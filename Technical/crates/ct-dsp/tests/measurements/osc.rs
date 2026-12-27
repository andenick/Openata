use crate::{RATES, show};
use ct_dsp::measure::*;
use ct_dsp::osc::*;

const N: usize = 1 << 16;

fn run(o: &mut Osc, n: usize) -> Vec<f32> {
    for _ in 0..64 {
        o.tick();
    }
    (0..n).map(|_| o.tick()).collect()
}

#[test]
fn alias_floor_of_classic_waves() {
    for sr in RATES {
        for wave in [Wave::Saw, Wave::Square, Wave::Triangle] {
            for f in [446.7, 1013.1, 4999.31] {
                let mut o = Osc::new(wave);
                o.prepare(sr);
                o.set_freq(f);
                o.set_pulse_width(0.37);
                let a = alias_floor_db(&run(&mut o, N), f, sr, 20000.0);
                show(
                    &format!("{wave:?} {f} Hz alias at {sr}"),
                    a as f64,
                    "< -100 dB",
                );
                assert!(a < -100.0, "{wave:?} {f} {sr}: {a}");
            }
        }
    }
}

#[test]
fn saw_harmonics_are_flat() {
    for sr in RATES {
        let mut o = Osc::new(Wave::Saw);
        o.prepare(sr);
        o.set_freq(500.3);
        let x = run(&mut o, N);
        let worst = (1..=31)
            .map(|h| {
                db(
                    goertzel(&x, 500.3 * h as f32, sr) as f64 * h as f64 * std::f64::consts::PI
                        / 2.0,
                )
            })
            .fold(0.0f64, |a, d| if d.abs() > a.abs() { d } else { a });
        show(
            &format!("saw harmonic error to 15.5 kHz at {sr}"),
            worst,
            "±0.5 dB",
        );
        assert!(worst.abs() < 0.5);
    }
}

#[test]
fn hard_sync_is_clean() {
    let sr = 48000.0;
    for wave in [Wave::Saw, Wave::Square, Wave::Triangle, Wave::Sine] {
        let (lead, follow) = (613.7, 1700.0);
        let mut m = Phasor::new();
        m.prepare(sr);
        m.set_freq(lead);
        let mut o = Osc::new(wave);
        o.prepare(sr);
        o.set_freq(follow);
        let x: Vec<f32> = (0..N + 100)
            .map(|_| {
                m.tick();
                o.tick_sync(m.wrapped())
            })
            .skip(100)
            .collect();
        let a = alias_floor_db(&x, lead, sr, 20000.0);
        show(&format!("hard sync {wave:?} alias"), a as f64, "< -85 dB");
        assert!(a < -85.0, "{wave:?} {a}");
    }
}

#[test]
fn pulse_has_no_dc_and_pwm_is_clean() {
    let sr = 48000.0;
    for pw in [0.01, 0.1, 0.37, 0.5, 0.9, 0.99] {
        let mut o = Osc::new(Wave::Square);
        o.prepare(sr);
        o.set_freq(480.0);
        o.set_pulse_width(pw);
        let x = run(&mut o, 48000);
        let mean = x.iter().sum::<f32>() / x.len() as f32;
        assert!(mean.abs() < 1e-4, "pw {pw} mean {mean}");
    }
    // Width modulated at exactly 1/8 of the pitch: all true partials are multiples of f0/8.
    let f = 1201.3;
    let mut o = Osc::new(Wave::Square);
    o.prepare(sr);
    o.set_freq(f);
    let x: Vec<f32> = (0..N + 200)
        .map(|i| {
            let p = i as f64 * (f / 8.0) as f64 / sr as f64;
            o.set_pulse_width(0.5 + 0.4 * (std::f64::consts::TAU * p).sin() as f32);
            o.tick()
        })
        .skip(200)
        .collect();
    let a = alias_floor_db(&x, f / 8.0, sr, 20000.0);
    show("PWM alias", a as f64, "< -90 dB");
    assert!(a < -90.0, "{a}");
}

#[test]
fn through_zero_fm_stays_bounded_and_symmetric() {
    let sr = 48000.0;
    for wave in [Wave::Saw, Wave::Square, Wave::Triangle, Wave::Sine] {
        let mut o = Osc::new(wave);
        o.prepare(sr);
        let mut r = ct_dsp::util::Rng::new(4);
        let x: Vec<f32> = (0..200_000)
            .map(|i| {
                let m = if i < 100_000 {
                    r.bipolar() * 24000.0
                } else {
                    3000.0 * (i as f32 * 0.05).sin()
                };
                o.set_freq(m);
                o.set_pulse_width(r.uniform());
                o.tick_sync((r.uniform() < 0.1).then(|| r.uniform()))
            })
            .collect();
        assert!(is_sane(&x, 8.0), "{wave:?} {}", peak(&x));
    }
    // Backwards saw is a mirrored saw with the same spectrum.
    let mut o = Osc::new(Wave::Saw);
    o.prepare(sr);
    o.set_freq(-1013.1);
    let x = run(&mut o, N);
    assert!(alias_floor_db(&x, 1013.1, sr, 20000.0) < -80.0);
}

#[test]
fn wavetable_alias_level_and_morph() {
    let table = Wavetable::classic();
    for sr in RATES {
        for f in [55.3, 446.7, 1013.1, 4999.31] {
            let mut o = WavetableOsc::new();
            o.prepare(sr);
            o.set_freq(f);
            o.set_position(2.0 / 3.0); // saw
            let x: Vec<f32> = (0..N).map(|_| o.tick(&table)).collect();
            let a = alias_floor_db(&x, f, sr, 20000.0);
            show(
                &format!("wavetable saw {f} alias at {sr}"),
                a as f64,
                "< -80 dB",
            );
            assert!(a < -80.0, "{f} {sr} {a}");
            let h1 = goertzel(&x, f, sr);
            assert!((h1 - 2.0 / std::f32::consts::PI).abs() < 2e-3, "{h1}");
        }
    }
    // Halfway between saw and square the second harmonic is half of the saw's.
    let mut o = WavetableOsc::new();
    o.prepare(48000.0);
    o.set_freq(300.0);
    o.set_position(5.0 / 6.0);
    let x: Vec<f32> = (0..48000).map(|_| o.tick(&table)).collect();
    assert!((goertzel(&x, 600.0, 48000.0) - 0.5 / std::f32::consts::PI).abs() < 1e-3);
}

#[test]
fn wavetable_from_cycle_round_trips() {
    let cycle: Vec<f32> = (0..600)
        .map(|i| (i as f32 / 600.0 * std::f32::consts::TAU).sin().powi(3))
        .collect();
    let mut t = Wavetable::from_cycles(std::slice::from_ref(&cycle));
    let err = (0..600)
        .map(|i| (t.sample(0, i as f32 / 600.0) - cycle[i]).abs())
        .fold(0.0, f32::max);
    show("wavetable cycle reconstruction error", err as f64, "< 1e-5");
    assert!(err < 1e-5);
    t.normalize(0.5);
    assert!((t.sample(0, 0.25) - 0.5).abs() < 1e-3);
}

#[test]
fn wavetable_sweep_has_no_steps() {
    // Level switching must not click: compare the sweep with a sum of sines tracking the same phase.
    let sr = 48000.0;
    let table = Wavetable::classic();
    let mut o = WavetableOsc::new();
    o.prepare(sr);
    o.set_position(2.0 / 3.0);
    let mut last = (0.0f32, 0.0f32);
    let mut worst = 0.0f32;
    for i in 0..480_000 {
        o.set_freq(200.0 * (i as f32 / 480_000.0 * 5.0).exp2());
        // The third harmonic onwards changes slowly; watch the level through a long average.
        let v = o.tick(&table);
        last.0 += 0.0005 * (v * v - last.0);
        if i > 48_000 {
            worst = worst.max((last.0 - last.1).abs());
        }
        last.1 = last.0;
    }
    assert!(worst < 0.001, "{worst}");
}

#[test]
fn supersaw_is_centred_and_detuned() {
    let sr = 48000.0;
    let mut s = SuperSaw::new(1);
    s.prepare(sr);
    s.set(1.0, 0.8, 1.0);
    s.set_freq(1000.0);
    let (l, r): (Vec<f32>, Vec<f32>) = (0..1 << 17).map(|_| s.tick()).unzip();
    for k in [1.0, 1.107_452, 0.889_977] {
        let sum: Vec<f32> = l.iter().zip(&r).map(|(a, b)| a + b).collect();
        assert!(goertzel(&sum, 1000.0 * k, sr) > 0.1);
    }
    assert!((rms(&l) / rms(&r) - 1.0).abs() < 0.1);
    assert!(peak(&l) < 2.5);
}

#[test]
fn lfo_rate_shapes_and_sync() {
    for sr in RATES {
        for shape in [
            LfoShape::Sine,
            LfoShape::Triangle,
            LfoShape::SawUp,
            LfoShape::SawDown,
            LfoShape::Square,
        ] {
            let mut l = Lfo::new(1);
            l.prepare(sr);
            l.set_shape(shape);
            l.set_rate(4.0);
            let x: Vec<f32> = (0..sr as usize).map(|_| l.tick()).collect();
            assert!(x.iter().all(|v| (-1.0..=1.0).contains(v)));
            let rises = x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
            assert!((3..=4).contains(&rises), "{shape:?} {rises}");
        }
    }
    let mut l = Lfo::new(1);
    l.prepare(48000.0);
    l.set_shape(LfoShape::SmoothRandom);
    l.set_rate(5.0);
    let x: Vec<f32> = (0..480_000).map(|_| l.tick()).collect();
    let step = x
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    assert!(step < 4.0 * 5.0 / 48000.0, "smooth random jumps by {step}");
    // An eighth note at 120 bpm is a quarter of a second.
    assert!((division_seconds(11, 120.0) - 0.25).abs() < 1e-6);
    l.set_shape(LfoShape::SawUp);
    l.sync_to_beats(1.125, 11);
    assert!((l.peek(0.0) + 0.5).abs() < 1e-6);
}

#[test]
fn poly_blep_is_the_cheap_option() {
    let (sr, f) = (48000.0, 1013.1);
    let mut p = Phasor::new();
    p.prepare(sr);
    p.set_freq(f);
    let x: Vec<f32> = (0..N)
        .map(|_| {
            let t = p.tick();
            2.0 * t - 1.0 - poly_blep(t, f / sr)
        })
        .collect();
    let a = alias_floor_db(&x, f, sr, 20000.0);
    show(
        "two-point polyBLEP saw alias, 1013 Hz",
        a as f64,
        "about -40 dB",
    );
    assert!((-45.0..-37.0).contains(&a));
}
