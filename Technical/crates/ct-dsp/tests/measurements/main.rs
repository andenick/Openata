//! Measurement tests. Run with `--nocapture` to see the measured numbers.

mod contract;
mod delay_reverb;
mod dynamics;
mod filter;
mod meter;
mod osc;
mod pitch_grain;
mod shape;
mod spectral;
mod synth;
mod util;

pub const RATES: [f32; 4] = [44100.0, 48000.0, 96000.0, 192000.0];

/// Prints a measured value next to the limit it was tested against.
pub fn show(what: &str, value: f64, limit: &str) {
    eprintln!("MEASURED {what}: {value:.4} ({limit})");
}

/// Feeds every torture signal through a fresh processor and checks the output stays bounded.
pub fn torture<P>(
    name: &str,
    limit: f32,
    make: impl Fn() -> P,
    mut tick: impl FnMut(&mut P, f32) -> f32,
) {
    for (signal, x) in ct_dsp::measure::torture_signals(24000) {
        let mut p = make();
        let y: Vec<f32> = x.iter().map(|&v| tick(&mut p, v)).collect();
        assert!(
            ct_dsp::measure::is_sane(&y, limit),
            "{name} with {signal}: peak {}",
            ct_dsp::measure::peak(&y)
        );
        // One NaN and one infinity must not poison the state for good.
        tick(&mut p, f32::NAN);
        tick(&mut p, f32::INFINITY);
        let tail: Vec<f32> = (0..96000).map(|_| tick(&mut p, 0.0)).collect();
        assert!(
            ct_dsp::measure::is_sane(&tail[48000..], limit),
            "{name}: did not recover after NaN"
        );
    }
}
