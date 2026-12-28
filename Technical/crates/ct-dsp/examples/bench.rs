//! Prints the cost of each processor in ns per sample and as a share of one core at 48 kHz.
//! `cargo run --release -p ct-dsp --example bench`

use ct_dsp::{delay::*, dynamics::*, filter::*, grain::*, meter::*, osc::*, physical::*, pitch::*};
use ct_dsp::{reverb::*, shape::*, spectral::*, util::*};
use std::hint::black_box;
use std::time::Instant;

fn time(name: &str, mut tick: impl FnMut(f32) -> f32) {
    let x = ct_dsp::measure::white_noise(48000, 0.5, 1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for &v in &x {
            black_box(tick(black_box(v)));
        }
        best = best.min(t.elapsed().as_secs_f64() * 1e9 / x.len() as f64);
    }
    println!("{name:38} {best:8.1} ns {:7.3} %", best * 48000.0 / 1e7);
}

fn main() {
    const SR: f32 = 48000.0;
    let mut o = Osc::new(Wave::Saw);
    time("Osc saw 440 Hz", |_| o.tick());
    let mut s = SuperSaw::new(1);
    time("SuperSaw 440 Hz", |_| s.tick().0);
    let (t, mut w) = (Wavetable::classic(), WavetableOsc::new());
    w.set_position(0.5);
    time("WavetableOsc, morphing", |_| w.tick(&t));
    let mut f = Svf::new();
    time("Svf, fixed", |x| f.tick(x));
    time("Svf, set() every sample", |x| {
        f.set(SvfMode::Lowpass, 1000.0 + 500.0 * x, 1.0, 0.0);
        f.tick(x)
    });
    let mut b = Biquad::new();
    b.set(BiquadCoeffs::peak(SR, 1000.0, 1.0, 6.0));
    time("Biquad", |x| b.tick(x));
    let mut l = Ladder::new();
    l.set(1000.0, 0.8);
    time("Ladder", |x| l.tick(x));
    let mut d = DiodeSvf::new();
    d.set(1000.0, 0.8);
    time("DiodeSvf", |x| d.tick(x));
    let mut c = Crossover::new();
    c.prepare(SR, &[200.0, 1000.0, 5000.0]);
    time("Crossover, 4 bands", |x| c.tick(x)[1]);
    let mut c = Compressor::new(Detector::Rms);
    time("Compressor", |x| c.tick(x));
    let mut l = Limiter::new();
    time("Limiter, stereo, true peak", |x| l.tick(3.0 * x, x).0);
    l.set_true_peak(false);
    l.prepare(SR, 5.0);
    time("Limiter, stereo, sample peak", |x| l.tick(3.0 * x, x).0);
    let mut a = Adaa1::new(Tanh);
    time("Adaa1<Tanh>", |x| a.tick(4.0 * x));
    let mut h = Hysteresis::new();
    time("Hysteresis", |x| h.tick(x));
    for phase in [OversamplePhase::Linear, OversamplePhase::LowLatency] {
        for factor in [2, 4, 8] {
            let mut o = Oversampler::new();
            o.prepare(SR, factor, phase);
            time(&format!("Oversampler {factor}x {phase:?}"), |x| {
                o.tick(x, |v| v)
            });
        }
    }
    let mut m = ModDelay::new(1);
    m.prepare(SR, 50.0);
    m.set(10.0, 2.0, 1.0, 0.3);
    time("ModDelay", |x| m.tick(x));
    let mut f = Fdn8::new();
    f.prepare(SR, 60.0);
    time("Fdn8", |x| f.tick(x, x).0);
    let mut f = Fdn16::new();
    f.prepare(SR, 60.0);
    time("Fdn16", |x| f.tick(x, x).0);
    f.set_modulation(0.3);
    time("Fdn16, modulated", |x| f.tick(x, x).0);
    let mut p = Plate::new();
    p.prepare(SR);
    time("Plate", |x| p.tick(x, x).0);
    let mut s = Stft::new();
    s.prepare(SR, 2048, 4);
    time("Stft 2048, 4x (average)", |x| s.tick(x, |_| {}));
    let mut p = PhaseVocoder::<1>::new();
    p.set_ratio(1.5);
    time("PhaseVocoder 2048 (average)", |x| p.tick(x));
    let mut g = GrainShifter::new();
    g.set_ratio(1.5);
    time("GrainShifter", |x| g.tick(x));
    let mut f = FreqShifter::new();
    f.set_shift(50.0);
    time("FreqShifter", |x| f.tick(x).0);
    let mut y = Yin::new();
    time("Yin (average)", |x| y.push(x) as i32 as f32);
    let mut g = GrainEngine::new(1);
    g.prepare(SR, 2.0);
    g.params = GrainParams {
        size_s: 0.2,
        density_hz: 160.0,
        spray_s: 0.5,
        ..Default::default()
    };
    time("GrainEngine, 32 grains", |x| g.tick(x, x).0);
    let mut k = KarplusString::new(1);
    k.pluck(1.0, 0.2, 0.5);
    time("KarplusString", |_| k.tick(0.0));
    let mut m = ModalBank::new();
    m.prepare(SR, 32);
    m.set_shape(ModalShape::Bar, 100.0, 5.0, 0.2, 0.3, 32);
    time("ModalBank, 32 modes", |x| m.tick(x));
    let mut l = LoudnessMeter::new();
    time("LoudnessMeter, stereo", |x| {
        l.tick(x, x);
        x
    });
    let mut n = Noise::new(1);
    time("Noise pink", |_| n.pink());
}
