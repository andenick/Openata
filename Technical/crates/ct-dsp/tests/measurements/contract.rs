//! Promises that hold for the whole crate, and the smaller methods.

use ct_dsp::measure::*;
use ct_dsp::{delay::*, dynamics::*, filter::*, grain::*, meter::*, osc::*, physical::*, pitch::*};
use ct_dsp::{reverb::*, shape::*, spectral::*, synth::*, util::*};

const SR: f32 = 48000.0;

/// Calls `f` with every kind of number a host or a bug might send.
fn hostile(mut f: impl FnMut(f32)) {
    let values = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        -1.0,
        1e-30,
        1e30,
        0.5,
        1.0,
        7.3,
        440.0,
        1e5,
    ];
    for v in values {
        f(v);
    }
}

/// Ties the closure's argument to the type of `p`.
fn typed<P, F: Fn(&mut P, f32) -> f32>(_: &P, f: F) -> F {
    f
}

/// Unprepared or prepared, with hostile settings: nothing panics, and sane settings followed by a
/// reset always bring back finite output.
macro_rules! contract {
    ($name:literal, $new:expr, |$p:ident| $prepare:expr, |$q:ident, $v:ident| $hostile:expr, |$g:ident| $sane:expr, |$t:ident, $x:ident| $tick:expr) => {{
        for prepared in [false, true] {
            let mut $p = $new;
            if prepared {
                $prepare;
            }
            let mut p = $p;
            let run = typed(&p, |$t, $x| $tick);
            hostile(|$v| {
                let $q = &mut p;
                $hostile;
                for i in 0..200 {
                    run(&mut p, (i as f32 * 0.1).sin());
                }
            });
            let $g = &mut p;
            $sane;
            p.reset();
            for i in 0..5000 {
                let y = run(&mut p, (i as f32 * 0.1).sin() * 0.5);
                assert!(
                    y.is_finite(),
                    "{}: {y} after hostile settings (prepared: {prepared})",
                    $name
                );
            }
        }
    }};
}

#[test]
fn hostile_settings_never_panic_or_stick() {
    contract!(
        "osc",
        Osc::new(Wave::Square),
        |p| p.prepare(SR),
        |p, v| {
            p.set_freq(v);
            p.set_pulse_width(v);
            p.set_phase(v)
        },
        |p| {
            p.set_freq(100.0);
            p.set_pulse_width(0.5);
            p.set_phase(0.0)
        },
        |p, x| p.tick_sync((x > 0.9).then_some(x))
    );
    contract!(
        "supersaw",
        SuperSaw::new(1),
        |p| p.prepare(SR),
        |p, v| {
            p.set_freq(v);
            p.set(v, v, v)
        },
        |p| {
            p.set(0.5, 0.5, 0.5);
            p.set_freq(100.0)
        },
        |p, x| p.tick().0 + 0.0 * x
    );
    let table = Wavetable::classic();
    contract!(
        "wavetable",
        WavetableOsc::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set_freq(v);
            p.set_position(v);
            p.set_phase(v)
        },
        |p| {
            p.set_freq(100.0);
            p.set_position(0.2);
            p.set_phase(0.0)
        },
        |p, x| p.tick_pm(&table, x)
    );
    contract!(
        "lfo",
        Lfo::new(1),
        |p| p.prepare(SR),
        |p, v| {
            p.set_rate(v);
            p.set_phase_offset(v);
            p.sync_to_beats(v as f64, 99);
            p.set_division(99, v)
        },
        |p| {
            p.set_rate(1.0);
            p.set_phase_offset(0.0)
        },
        |p, x| p.tick() + p.peek(x)
    );
    contract!(
        "svf",
        Svf::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set(SvfMode::Peak, v, v, v);
            p.set_freq(v)
        },
        |p| p.set(SvfMode::Lowpass, 1000.0, 1.0, 0.0),
        |p, x| p.tick(x)
    );
    contract!(
        "onepole",
        OnePole::new(),
        |p| p.prepare(SR),
        |p, v| p.set_freq(v),
        |p| p.set_freq(100.0),
        |p, x| p.tick_ap(x)
    );
    contract!(
        "comb",
        Comb::new(),
        |p| p.prepare(SR, 20.0),
        |p, v| p.set(v, v, v, v),
        |p| p.set(100.0, 0.5, 0.5, 0.5),
        |p, x| p.tick(x)
    );
    contract!(
        "ladder",
        Ladder::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set(v, v);
            p.set_drive_db(v);
            p.set_bass_compensation(v)
        },
        |p| {
            p.set_drive_db(0.0);
            p.set_bass_compensation(0.5);
            p.set(1000.0, 0.5)
        },
        |p, x| p.tick(x)
    );
    contract!(
        "diode",
        DiodeSvf::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set(v, v);
            p.set_drive_db(v)
        },
        |p| {
            p.set_drive_db(0.0);
            p.set(1000.0, 0.5)
        },
        |p, x| p.tick(x)
    );
    contract!(
        "lr4",
        LinkwitzRiley4::new(),
        |p| p.prepare(SR),
        |p, v| p.set_freq(v),
        |p| p.set_freq(500.0),
        |p, x| p.tick(x).0
    );
    contract!(
        "crossover",
        Crossover::new(),
        |p| p.prepare(SR, &[100.0, 1000.0]),
        |p, v| p.set_freqs(&[v; 12]),
        |p| p.set_freqs(&[500.0]),
        |p, x| p.tick(x)[0]
    );
    contract!(
        "tilt",
        TiltEq::new(),
        |p| p.prepare(SR),
        |p, v| p.set(v, v),
        |p| p.set(500.0, 3.0),
        |p, x| p.tick(x)
    );
    contract!(
        "formant",
        FormantBank::new(),
        |p| p.prepare(SR),
        |p, v| p.set(v, v, v),
        |p| p.set(1.0, 1.0, 1.0),
        |p, x| p.tick(x)
    );
    contract!(
        "compressor",
        Compressor::new(Detector::Rms),
        |p| p.prepare(SR),
        |p, v| {
            p.curve = GainComputer::new(v, v, v);
            p.set_times(v, Release::Auto { ms: v })
        },
        |p| {
            p.curve = GainComputer::new(-20.0, 4.0, 6.0);
            p.set_times(5.0, Release::Fixed { ms: 50.0 })
        },
        |p, x| p.tick(x)
    );
    contract!(
        "limiter",
        Limiter::new(),
        |p| p.prepare(SR, 2.0),
        |p, v| {
            p.set_ceiling_db(v);
            p.set_release_ms(v)
        },
        |p| {
            p.set_ceiling_db(-1.0);
            p.set_release_ms(50.0)
        },
        |p, x| p.tick(x, x).0
    );
    contract!(
        "gate",
        Gate::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set_threshold(v, v, v);
            p.set_times(v, v, v)
        },
        |p| {
            p.set_threshold(-40.0, 6.0, 60.0);
            p.set_times(1.0, 1.0, 1.0)
        },
        |p, x| p.tick(x)
    );
    contract!(
        "transient",
        TransientDetector::new(),
        |p| p.prepare(SR),
        |p, v| p.set_sensitivity(v, v),
        |p| p.set_sensitivity(6.0, -60.0),
        |p, x| p.tick(x).attack_db
    );
    contract!(
        "hysteresis",
        Hysteresis::new(),
        |p| p.prepare(SR),
        |p, v| p.set(v, v),
        |p| p.set(6.0, 0.5),
        |p, x| p.tick(x)
    );
    contract!(
        "bitcrush",
        Bitcrush::new(),
        |p| p.prepare(SR),
        |p, v| p.set(v, v, true),
        |p| p.set(8.0, 9000.0, true),
        |p, x| p.tick(x)
    );
    contract!(
        "oversampler",
        Oversampler::new(),
        |p| p.prepare(SR, 4, OversamplePhase::Linear),
        |p, v| {
            p.tick(v, |x| x);
        },
        |p| p.reset(),
        |p, x| p.tick(x, |v| v)
    );
    contract!(
        "multitap",
        MultiTap::new(),
        |p| p.prepare(SR, 100.0),
        |p, v| p.set_taps(
            &[Tap {
                time_ms: v,
                gain: 1.0,
                pan: v
            }; 20]
        ),
        |p| p.set_taps(&[Tap {
            time_ms: 10.0,
            gain: 1.0,
            pan: 0.0
        }]),
        |p, x| p.tick(x).0
    );
    contract!(
        "moddelay",
        ModDelay::new(1),
        |p| p.prepare(SR, 100.0),
        |p, v| p.set(v, v, v, v),
        |p| p.set(10.0, 1.0, 1.0, 0.5),
        |p, x| p.tick(x)
    );
    contract!(
        "fdn",
        Fdn8::new(),
        |p| p.prepare(SR, 50.0),
        |p, v| {
            p.set_size(v);
            p.set_modulation(v);
            p.set_decay(Decay {
                low_s: v,
                mid_s: v,
                high_s: v,
                low_hz: v,
                high_hz: v,
            })
        },
        |p| {
            p.set_size(0.5);
            p.set_modulation(0.1);
            p.set_decay(Decay::flat(1.0))
        },
        |p, x| p.tick(x, x).0
    );
    contract!(
        "diffuser",
        Diffuser::new(),
        |p| p.prepare(SR, &[1.0, 2.0]),
        |p, v| p.set_amount(v),
        |p| p.set_amount(0.6),
        |p, x| p.tick(x)
    );
    contract!(
        "plate",
        Plate::new(),
        |p| p.prepare(SR),
        |p, v| p.set(v, v, v, v, v),
        |p| p.set(1.0, 5.0, 9000.0, 5000.0, 0.5),
        |p, x| p.tick(x, x).0
    );
    contract!(
        "early",
        EarlyReflections::new(),
        |p| p.prepare(SR),
        |p, v| p.set_room(&Room {
            size_m: [v; 3],
            source: [v; 3],
            listener: [v; 3],
            reflection: v,
            damping_hz: v
        }),
        |p| p.set_room(&Room::default()),
        |p, x| p.tick(x).0
    );
    contract!(
        "vocoder",
        PhaseVocoder::<1>::new(),
        |p| p.prepare(SR, 128),
        |p, v| p.set_ratio(v),
        |p| p.set_ratio(1.3),
        |p, x| p.tick(x)
    );
    contract!(
        "freeze",
        SpectralFreeze::new(1),
        |p| p.prepare(SR, 128),
        |p, v| {
            p.set_drift(v);
            p.set_frozen(true)
        },
        |p| p.set_drift(0.1),
        |p, x| p.tick(x)
    );
    contract!(
        "yin",
        Yin::new(),
        |p| p.prepare(SR, 100.0, 1000.0),
        |p, v| p.set_threshold(v),
        |p| p.set_threshold(0.15),
        |p, x| {
            p.push(x);
            p.estimate().map_or(0.0, |e| e.hz)
        }
    );
    contract!(
        "grain shifter",
        GrainShifter::new(),
        |p| p.prepare(SR, 30.0),
        |p, v| p.set_ratio(v),
        |p| p.set_ratio(1.3),
        |p, x| p.tick(x)
    );
    contract!(
        "frequency shifter",
        FreqShifter::new(),
        |p| p.prepare(SR),
        |p, v| p.set_shift(v),
        |p| p.set_shift(9.0),
        |p, x| p.tick(x).0
    );
    contract!(
        "grains",
        GrainEngine::new(1),
        |p| p.prepare(SR, 0.5),
        |p, v| {
            p.params = GrainParams {
                position_s: v,
                spray_s: v,
                size_s: v,
                density_hz: v,
                jitter: v,
                pitch: v,
                pitch_spread: v,
                pan_spread: v,
                reverse: v,
                shape: v,
            };
            p.trigger()
        },
        |p| p.params = GrainParams::default(),
        |p, x| p.tick(x, x).0
    );
    contract!(
        "string",
        KarplusString::new(1),
        |p| p.prepare(SR, 30.0),
        |p, v| {
            p.set_freq(v);
            p.set_decay(v, v);
            p.pluck(v, v, v)
        },
        |p| {
            p.set_decay(1.0, 0.5);
            p.set_freq(200.0)
        },
        |p, x| p.tick(x)
    );
    contract!(
        "modes",
        ModalBank::new(),
        |p| p.prepare(SR, 8),
        |p, v| {
            p.set_shape(ModalShape::Bell, v, v, v, v, 99);
            p.set_mode(3, v, v, v)
        },
        |p| p.set_shape(ModalShape::Bar, 200.0, 1.0, 1.0, 0.2, 8),
        |p, x| p.tick(x)
    );
    contract!(
        "bow",
        BowedString::new(),
        |p| p.prepare(SR, 30.0),
        |p, v| {
            p.set_freq(v);
            p.set_bow(v, v, v)
        },
        |p| {
            p.set_freq(200.0);
            p.set_bow(0.5, 0.5, 0.1)
        },
        |p, x| p.tick() + 0.0 * x
    );
    contract!(
        "reed",
        ReedTube::new(1),
        |p| p.prepare(SR, 30.0),
        |p, v| {
            p.set_freq(v);
            p.set_breath(v, v, v)
        },
        |p| {
            p.set_freq(200.0);
            p.set_breath(0.6, 0.1, 0.5)
        },
        |p, x| p.tick() + 0.0 * x
    );
    contract!(
        "adsr",
        Adsr::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set(v, v, v, v);
            p.trigger()
        },
        |p| p.set(1.0, 1.0, 0.5, 1.0),
        |p, x| p.tick() + 0.0 * x
    );
    contract!(
        "allocator",
        VoiceAllocator::<4>::new(),
        |p| p.prepare(SR),
        |p, v| {
            p.set_glide_ms(v);
            p.note_on(255, v);
            p.voice_finished(99)
        },
        |p| p.set_glide_ms(5.0),
        |p, x| {
            p.tick();
            p.pitch(0) + p.gain(99) + p.pitch(99) + 0.0 * x
        }
    );
}

#[test]
fn odd_prepare_arguments_are_accepted() {
    for sr in [1.0, 8000.0, 768_000.0] {
        DelayLine::new().prepare(sr, -5.0);
        Comb::new().prepare(sr, 0.0);
        MultiTap::new().prepare(sr, 0.0);
        ModDelay::new(1).prepare(sr, 0.0);
        Fdn8::new().prepare(sr, 0.0);
        Diffuser::new().prepare(sr, &[]);
        Plate::new().prepare(sr);
        EarlyReflections::new().prepare(sr);
        Limiter::new().prepare(sr, 0.0);
        Crossover::new().prepare(sr, &[]);
        Oversampler::new().prepare(sr, 0, OversamplePhase::Linear);
        Stft::new().prepare(sr, 0, 0);
        PhaseVocoder::<1>::new().prepare(sr, 0);
        SpectralFreeze::new(1).prepare(sr, 0);
        SpectrumAnalyzer::new().prepare(sr, 0);
        Yin::new().prepare(sr, 100.0, 50.0);
        GrainShifter::new().prepare(sr, 0.0);
        FreqShifter::new().prepare(sr);
        GrainEngine::new(1).prepare(sr, 0.0);
        ModalBank::new().prepare(sr, 0);
        KarplusString::new(1).prepare(sr, 0.5);
        BowedString::new().prepare(sr, 0.5);
        ReedTube::new(1).prepare(sr, 0.5);
        LoudnessMeter::new().prepare(sr);
        ThirdOctave::new().prepare(sr);
        LevelMeter::new().prepare(sr);
    }
}

#[test]
fn small_helpers() {
    for shape in [
        ModalShape::Harmonic,
        ModalShape::OddHarmonic,
        ModalShape::Bar,
        ModalShape::Membrane,
        ModalShape::Bell,
    ] {
        assert!((0..64).all(|i| shape.ratio(i + 1) > shape.ratio(i)));
    }
    assert_eq!(
        (
            lerp(2.0, 4.0, 0.25),
            smoothstep(0.5),
            smoothstep(-3.0),
            smoothstep(9.0)
        ),
        (2.5, 0.5, 0.0, 1.0)
    );
    assert_eq!(
        (flush(1e-300), flush(f64::NAN), flush(-0.5), flush32(1e-39)),
        (0.0, 0.0, -0.5, 0.0)
    );
    assert!((voice_gain(4.0) - 0.5).abs() < 1e-6);
    assert!(
        (time_coef(10.0, SR) - (1.0 - (-1.0f64 / 480.0).exp())).abs() < 1e-9
            && time_coef(0.0, SR) == 1.0
    );
    for m in [0.0, 0.3, 1.0] {
        let (d, w) = mix_equal_power(m);
        assert!((d * d + w * w - 1.0).abs() < 1e-5);
    }
    assert_eq!(stereo_width(1.0, 0.0, 0.0), (0.5, 0.5));
    assert_eq!(stereo_width(0.75, 0.25, 1.0), (0.75, 0.25));
    assert_eq!(
        (
            hermite(0.0, 1.0, 2.0, 3.0, 0.5),
            hermite(9.0, 1.0, 2.0, -9.0, 0.0)
        ),
        (1.5, 1.0)
    );
    let mut dc = DcBlock::new();
    dc.prepare_with_cutoff(SR, 100.0);
    let g = gain_at(100.0, SR, 20000, |x| dc.tick(x)).norm();
    assert!((db(g) + 3.01).abs() < 0.05);
    let quarter = DIVISIONS.iter().position(|d| d.0 == "1/4").unwrap();
    assert_eq!(
        (
            division_hz(quarter, 120.0),
            division_seconds(quarter, 120.0)
        ),
        (2.0, 0.5)
    );
    let mut lfo = Lfo::new(1);
    lfo.prepare(SR);
    lfo.set_shape(LfoShape::SawUp);
    lfo.set_division(quarter, 120.0);
    let y: Vec<f32> = (0..48000).map(|_| lfo.tick()).collect();
    assert_eq!(
        y.windows(2).filter(|w| w[1] < w[0]).count(),
        1 + (y[0] > y[1]) as usize
    );
    lfo.set_phase_offset(0.0);
    lfo.sync_to_beats(7.25, quarter);
    assert!((lfo.peek(0.0) + 0.5).abs() < 1e-5);
}

#[test]
fn small_methods() {
    // The three outputs of the SVF match their separate modes.
    let mut multi = Svf::new();
    multi.prepare(SR);
    multi.set(SvfMode::Lowpass, 900.0, 2.0, 0.0);
    let mut single = [SvfMode::Lowpass, SvfMode::Bandpass, SvfMode::Highpass].map(|m| {
        let mut f = Svf::new();
        f.prepare(SR);
        f.set(m, 900.0, 2.0, 0.0);
        f
    });
    let mut pole = OnePole::new();
    pole.prepare(SR);
    pole.set_freq(700.0);
    for x in white_noise(5000, 1.0, 1) {
        let o = multi.tick_multi(x);
        let s = single.each_mut().map(|f| f.tick(x));
        assert!(
            (o.lp - s[0]).abs() < 1e-5 && (o.bp - s[1]).abs() < 1e-5 && (o.hp - s[2]).abs() < 1e-5
        );
        let (l, h) = pole.tick_both(x);
        assert!((l + h - x).abs() < 1e-6);
    }
    // Block and sample processing agree.
    let mut a = Oversampler::new();
    a.prepare(SR, 4, OversamplePhase::LowLatency);
    let mut b = a.clone();
    let x = white_noise(1000, 0.5, 2);
    let mut block = x.clone();
    a.process(&mut block, |v| v.tanh());
    assert!(
        x.iter()
            .zip(&block)
            .all(|(&x, &y)| b.tick(x, |v| v.tanh()) == y)
    );
    // A diffuser is allpass.
    let mut d = Diffuser::new();
    d.prepare(SR, &[4.7, 3.6, 12.7]);
    d.set_amount(0.7);
    let ir: Vec<f32> = impulse(96000).iter().map(|&x| d.tick(x)).collect();
    for f in [50.0, 700.0, 9000.0] {
        assert!(db(response(&ir, f, SR).norm()).abs() < 0.01);
    }
    // The quadrature pair has equal levels and a quarter turn between them.
    let mut q = FreqShifter::new();
    q.prepare(SR);
    let (i, q): (Vec<f32>, Vec<f32>) = sine(700.0, SR, 48000, 1.0)
        .iter()
        .map(|&x| q.quadrature(x))
        .unzip();
    let r = tone(&i[9000..], 700.0, SR) / tone(&q[9000..], 700.0, SR);
    assert!(
        (r.norm() - 1.0).abs() < 1e-3 && (r.arg().abs() - std::f64::consts::FRAC_PI_2).abs() < 1e-3
    );
    // Wavetable from explicit harmonics.
    let c = |re| ct_dsp::Complex::new(re, 0.0);
    let t = Wavetable::from_spectra(&[vec![c(1.0), c(0.0), c(0.5)]]);
    let mut w = WavetableOsc::new();
    w.prepare(SR);
    w.set_freq(500.0);
    let y: Vec<f32> = (0..48000).map(|_| w.tick(&t)).collect();
    let h = [500.0, 1000.0, 1500.0].map(|f| goertzel(&y, f, SR));
    assert!(
        (h[0] - 1.0).abs() < 1e-3 && h[1] < 1e-4 && (h[2] - 0.5).abs() < 1e-3,
        "{h:?}"
    );
    // Zero phase modulation changes nothing.
    let (mut p, mut q) = (w.clone(), w.clone());
    assert!((0..500).all(|_| p.tick(&t) == q.tick_pm(&t, 0.0)));
    // Everything off means everything, pedal or not.
    let mut va = VoiceAllocator::<4>::new();
    va.prepare(SR);
    va.set_pedal(true);
    (60..63).for_each(|n| va.note_on(n, 1.0));
    va.all_notes_off();
    let e: Vec<_> = std::iter::from_fn(|| va.next_event()).collect();
    assert_eq!(
        e.iter()
            .filter(|e| matches!(e, VoiceEvent::Release { .. }))
            .count(),
        3,
        "{e:?}"
    );
    // Fewer modes, less sound.
    let mut m = ModalBank::new();
    m.prepare(SR, 4);
    (0..4).for_each(|i| m.set_mode(i, 500.0 * (i + 1) as f32, 5.0, 0.2));
    m.set_count(1);
    let y: Vec<f32> = impulse(48000).iter().map(|&x| m.tick(x)).collect();
    assert!(goertzel(&y, 500.0, SR) > 0.05 && goertzel(&y, 1000.0, SR) < 1e-3);
    assert!((ThirdOctave::center_hz(20) - 1995.26).abs() < 0.1);
}
