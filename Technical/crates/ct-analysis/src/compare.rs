use crate::{Report, round};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BandChange {
    pub low_hz: f64,
    pub high_hz: f64,
    pub db: Option<f64>,
    /// After removing the overall loudness difference, so gain does not look like tone.
    pub matched_db: Option<f64>,
}

/// Second recording minus the first. `None` where either side has nothing to measure.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub loudness_lu: Option<f64>,
    pub true_peak_db: Option<f64>,
    pub true_peak_matched_db: Option<f64>,
    pub rms_db: Option<f64>,
    pub crest_db: Option<f64>,
    pub correlation: Option<f64>,
    pub side_to_mid_db: Option<f64>,
    pub balance_db: Option<f64>,
    /// Positive is brighter.
    pub centroid_octaves: Option<f64>,
    pub onsets: i64,
    pub bands: Vec<BandChange>,
    /// Facts in plain words, largest tonal changes first. Never a judgement.
    pub observations: Vec<String>,
}

pub fn compare(before: &Report, after: &Report) -> Difference {
    let sub = |f: fn(&Report) -> Option<f64>| f(after).zip(f(before)).map(|(a, b)| round(a - b));
    let loudness = sub(|r| r.integrated_lufs);
    let matched = |d: Option<f64>| d.zip(loudness).map(|(d, l)| round(d - l));
    let true_peak = sub(|r| r.true_peak_dbtp);
    let mut d = Difference {
        loudness_lu: loudness,
        true_peak_db: true_peak,
        true_peak_matched_db: matched(true_peak),
        rms_db: sub(|r| r.rms_dbfs),
        crest_db: sub(|r| r.crest_db),
        correlation: sub(|r| r.correlation),
        side_to_mid_db: sub(|r| r.side_to_mid_db),
        balance_db: sub(|r| r.balance_db),
        centroid_octaves: after.centroid_hz.zip(before.centroid_hz).map(|(a, b)| round((a / b).log2())),
        onsets: after.onsets as i64 - before.onsets as i64,
        bands: before
            .bands
            .iter()
            .zip(&after.bands)
            .map(|(b, a)| {
                let db = a.db.zip(b.db).map(|(a, b)| round(a - b));
                BandChange { low_hz: b.low_hz, high_hz: b.high_hz, db, matched_db: matched(db) }
            })
            .collect(),
        observations: vec![],
    };
    d.observations = observe(before, after, &d);
    d
}

fn hz(low: f64, high: f64) -> String {
    let k = |f: f64| round(f / 1000.0);
    match (low >= 1000.0, high >= 1000.0) {
        (true, _) => format!("{}-{} kHz", k(low), k(high)),
        (_, true) => format!("{low} Hz-{} kHz", k(high)),
        _ => format!("{low}-{high} Hz"),
    }
}
fn more(d: f64) -> &'static str {
    if d > 0.0 { "more" } else { "less" }
}

fn observe(before: &Report, after: &Report, d: &Difference) -> Vec<String> {
    match (before.is_silent(), after.is_silent()) {
        (true, true) => return vec!["Both are silent.".into()],
        (false, true) => return vec!["The first has sound and the second is silent.".into()],
        (true, false) => return vec!["The first is silent and the second has sound.".into()],
        _ => {}
    }
    let mut out = vec![];
    if let Some(l) = d.loudness_lu.filter(|l| l.abs() >= 0.2) {
        out.push(format!("{:.1} LU {} overall.", l.abs(), if l > 0.0 { "louder" } else { "quieter" }));
    }
    out.extend(tone(before, after, d));
    if let Some(c) = d.crest_db.filter(|c| c.abs() >= 0.5) {
        out.push(format!("Peaks stand {:.1} dB {} above the average level.", c.abs(), if c > 0.0 { "further" } else { "less" }));
    }
    if let (Some(a), Some(b)) = (after.correlation, before.correlation)
        && (a - b).abs() >= 0.05
    {
        let way = if a > b { "more" } else { "less" };
        out.push(format!("Left and right are {way} alike: correlation {b:.2} to {a:.2}."));
    }
    if let Some(s) = d.side_to_mid_db.filter(|s| s.abs() >= 0.5) {
        out.push(format!("{:.1} dB {} side signal relative to the middle.", s.abs(), more(s)));
    }
    match (before.side_to_mid_db, after.side_to_mid_db) {
        (Some(_), None) if after.correlation.is_some_and(|c| c > 0.99) => out.push("Now mono.".into()),
        (None, Some(_)) if before.correlation.is_some_and(|c| c > 0.99) => out.push("Was mono, now has side signal.".into()),
        _ => {}
    }
    if let Some(b) = d.balance_db.filter(|b| b.abs() >= 0.5) {
        out.push(format!("Balance moved {:.1} dB to the {}.", b.abs(), if b > 0.0 { "right" } else { "left" }));
    }
    match (&before.pitch, &after.pitch) {
        (Some(b), Some(a)) if 1200.0 * (a.hz / b.hz).log2().abs() >= 5.0 => {
            out.push(format!("Pitch moved from {} ({:.1} Hz) to {} ({:.1} Hz).", b.note, b.hz, a.note, a.hz));
        }
        _ => {}
    }
    if d.onsets.unsigned_abs() >= 2 && d.onsets.unsigned_abs() * 5 >= before.onsets {
        out.push(format!("Hits detected: {} before, {} after.", before.onsets, after.onsets));
    }
    let known = before.warnings();
    out.extend(after.warnings().into_iter().filter(|w| !known.contains(w)).map(|w| format!("After: {w}")));
    if out.is_empty() {
        out.push("No difference above 0.2 LU, 1 dB in any band or 0.05 in correlation.".into());
    }
    out
}

/// Neighbouring bands that moved the same way become one statement.
fn tone(before: &Report, after: &Report, d: &Difference) -> Vec<String> {
    // A band 60 dB under the total is not something anyone hears change.
    let floor = |r: &Report| r.rms_dbfs.unwrap_or(0.0) - 60.0;
    let (fb, fa) = (floor(before), floor(after));
    let mut runs: Vec<(f64, f64, f64, f64)> = vec![];
    let mut open = false;
    for (c, (b, a)) in d.bands.iter().zip(before.bands.iter().zip(&after.bands)) {
        let heard = b.db.is_some_and(|x| x > fb) || a.db.is_some_and(|x| x > fa);
        let Some(m) = c.matched_db.filter(|m| heard && m.abs() >= 1.0) else {
            open = false;
            continue;
        };
        match runs.last_mut() {
            Some((_, high, lo, hi)) if open && (*lo > 0.0) == (m > 0.0) => {
                *high = c.high_hz;
                *lo = if m.abs() < lo.abs() { m } else { *lo };
                *hi = if m.abs() > hi.abs() { m } else { *hi };
            }
            _ => runs.push((c.low_hz, c.high_hz, m, m)),
        }
        open = true;
    }
    runs.sort_by(|a, b| b.3.abs().total_cmp(&a.3.abs()));
    runs.truncate(4);
    runs.iter()
        .map(|&(low, high, small, big)| {
            let amount = if big.abs() - small.abs() < 0.5 {
                format!("{:.1}", big.abs())
            } else {
                format!("{:.1} to {:.1}", small.abs(), big.abs())
            };
            format!("{amount} dB {} at {} after matching loudness.", more(big), hz(low, high))
        })
        .collect()
}
