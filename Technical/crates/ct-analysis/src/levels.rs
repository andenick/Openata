//! Time-domain measurements.

use crate::{SILENCE_DB, power_db};
use ct_dsp::meter::{LoudnessMeter, TruePeak};

pub struct Basic {
    pub peak: f64,
    /// Mean over both channels.
    pub mean_square: f64,
    pub left: f64,
    pub right: f64,
    pub mid: f64,
    pub side: f64,
    pub correlation: Option<f64>,
    pub dc: f64,
    pub clipped: u64,
}

pub fn basic(l: &[f32], r: &[f32]) -> Basic {
    let (mut ll, mut rr, mut lr, mut sl, mut sr) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
    let (mut peak, mut clipped) = (0.0f64, 0);
    for (&a, &b) in l.iter().zip(r) {
        let (a, b) = (a as f64, b as f64);
        ll += a * a;
        rr += b * b;
        lr += a * b;
        sl += a;
        sr += b;
        peak = peak.max(a.abs()).max(b.abs());
        clipped += (a.abs() >= 1.0) as u64 + (b.abs() >= 1.0) as u64;
    }
    let n = l.len().max(1) as f64;
    let (left, right, cross) = (ll / n, rr / n, lr / n);
    let both = power_db(left).is_some() && power_db(right).is_some();
    let (dl, dr) = (sl / n, sr / n);
    Basic {
        peak,
        mean_square: 0.5 * (left + right),
        left,
        right,
        mid: (0.25 * (left + right + 2.0 * cross)).max(0.0),
        side: (0.25 * (left + right - 2.0 * cross)).max(0.0),
        correlation: both.then(|| (cross / (left * right).sqrt()).clamp(-1.0, 1.0)),
        dc: if dl.abs() > dr.abs() { dl } else { dr },
        clipped,
    }
}

pub struct Loudness {
    pub integrated: Option<f64>,
    pub range: Option<f64>,
    pub short_max: Option<f64>,
    pub momentary_max: Option<f64>,
}

pub fn loudness(l: &[f32], r: &[f32], sr: f32) -> Loudness {
    let mut m = LoudnessMeter::new();
    m.prepare(sr);
    for (&l, &r) in l.iter().zip(r) {
        m.tick(l, r);
    }
    let secs = l.len() as f64 / sr as f64;
    let heard = |v: f32| (v as f64 > SILENCE_DB).then_some(v as f64);
    if secs < 0.4 {
        // Fill the 400 ms window with silence, then undo the dilution.
        for _ in l.len()..(0.41 * sr) as usize {
            m.tick(0.0, 0.0);
        }
        let whole = heard(m.max_momentary()).map(|v| v + 10.0 * (0.4 / secs).log10());
        return Loudness { integrated: whole, range: None, short_max: None, momentary_max: whole };
    }
    Loudness {
        integrated: m.integrated().map(f64::from),
        range: (secs >= 10.0).then(|| m.range() as f64),
        short_max: if secs >= 3.0 { heard(m.max_short_term()) } else { None },
        momentary_max: heard(m.max_momentary()),
    }
}

/// Linear, of the louder channel. `None` if told to stop.
///
/// Interpolates only where that can beat the loudest sample.
pub fn true_peak(l: &[f32], r: &[f32], go: &dyn Fn() -> bool) -> Option<f64> {
    /// How late the interpolator reports.
    const LATE: usize = 16;
    /// More than the interpolator can add to the loudest sample it sees (1.96 times is its limit).
    const GAIN: f32 = 2.0;
    const BLOCK: usize = 64;
    let top = |x: &[f32]| x.iter().fold(0.0f32, |p, v| p.max(v.abs()));
    let mut peak = top(l).max(top(r));
    for x in [l, r] {
        let mut m = TruePeak::new();
        let mut fed = 0;
        for start in (0..x.len() + LATE).step_by(BLOCK) {
            if start % (BLOCK << 10) == 0 && !go() {
                return None;
            }
            let (from, end) = (start.saturating_sub(LATE), start + BLOCK);
            if top(&x[from.min(x.len())..end.min(x.len())]) * GAIN <= peak {
                continue;
            }
            let at = |i: usize| x.get(i).copied().unwrap_or(0.0);
            // After a gap, what came just before has to go in again. It cannot be the peak.
            if fed != start {
                for i in from..start {
                    m.tick(at(i));
                }
            }
            peak = (start..end).fold(peak, |p, i| p.max(m.tick(at(i))));
            fed = end;
        }
    }
    Some(peak as f64)
}

/// Counts jumps of 9 dB or more within about 20 ms, at least 50 ms apart and no more than 40 dB
/// below the loudest moment. Differencing first keeps bass from hiding quiet hits.
pub fn onsets(l: &[f32], r: &[f32], fs: f64) -> u64 {
    let hop = (fs * 0.005).round().max(1.0) as usize;
    let mut last = 0.0;
    let mono: Vec<f32> = l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect();
    let env: Vec<f64> = mono
        .chunks(hop)
        .map(|c| {
            let e: f64 = c
                .iter()
                .map(|&x| {
                    let d = x as f64 - last;
                    last = x as f64;
                    d * d + 1e-3 * last * last
                })
                .sum();
            10.0 * (e / hop as f64).max(1e-14).log10()
        })
        .collect();
    let top = env.iter().copied().fold(f64::MIN, f64::max);
    if top < -100.0 {
        return 0;
    }
    let (mut count, mut quiet_until) = (0, 0);
    for t in 0..env.len() {
        let before = env[t.saturating_sub(4)..t].iter().copied().fold(-140.0, f64::max);
        if t >= quiet_until && env[t] > top - 40.0 && env[t] - before >= 9.0 {
            count += 1;
            quiet_until = t + 10;
        }
    }
    count
}
