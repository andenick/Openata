//! Measurement only: numbers with units and statements of fact. Nothing here says whether a sound
//! is good.
//!
//! Levels are `None` when there is no signal to measure, never minus infinity or zero. All numbers
//! are rounded to two decimals, which is finer than anyone hears and keeps JSON short.

mod compare;
mod levels;
mod pitch;
mod spectrum;

pub use compare::{BandChange, Difference, compare};
pub use pitch::{Pitch, note_name};

use serde::{Deserialize, Serialize};

/// Edges of the ten bands in Hz: octaves from 50 Hz up, with a wider band at each end.
pub const EDGES: [f64; 11] = [20.0, 50.0, 100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0, 12_800.0, 20_000.0];
/// Anything quieter counts as silence.
const SILENCE_DB: f64 = -100.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub low_hz: f64,
    pub high_hz: f64,
    /// RMS level inside the band, averaged over both channels.
    pub db: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub seconds: f64,
    pub sample_rate: f64,
    /// ITU-R BS.1770 with both gates. Shorter than 400 ms, it is the ungated level of the whole.
    pub integrated_lufs: Option<f64>,
    /// Loudest 3 s. `None` for shorter audio.
    pub short_term_max_lufs: Option<f64>,
    /// Loudest 400 ms.
    pub momentary_max_lufs: Option<f64>,
    /// EBU loudness range. `None` under 10 s; settles after about a minute.
    pub loudness_range_lu: Option<f64>,
    pub true_peak_dbtp: Option<f64>,
    pub sample_peak_dbfs: Option<f64>,
    /// Average of both channels. A full-scale sine reads -3.01.
    pub rms_dbfs: Option<f64>,
    /// Sample peak minus RMS.
    pub crest_db: Option<f64>,
    /// 1 is mono, 0 unrelated, -1 cancels in mono.
    pub correlation: Option<f64>,
    pub correlation_below_120hz: Option<f64>,
    /// Level of the sides relative to the middle; `None` if either is silent.
    pub side_to_mid_db: Option<f64>,
    /// Right minus left.
    pub balance_db: Option<f64>,
    /// Mean of the channel that is further from zero.
    pub dc_offset: f64,
    /// Samples at or beyond full scale, both channels.
    pub clipped_samples: u64,
    pub bands: Vec<Band>,
    /// Nominal centre frequency and level.
    pub third_octaves: Vec<(f64, Option<f64>)>,
    /// Balance point of the magnitude spectrum: higher means brighter.
    pub centroid_hz: Option<f64>,
    /// Only when most of the loud part agrees on one pitch.
    pub pitch: Option<Pitch>,
    /// Sudden rises in level, roughly the number of hits or plucks.
    pub onsets: u64,
}

/// The two numbers that say whether something is too loud.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub integrated_lufs: Option<f64>,
    pub true_peak_dbtp: Option<f64>,
}
impl Level {
    pub fn louder(self, other: Self) -> Self {
        let max = |a: Option<f64>, b: Option<f64>| a.into_iter().chain(b).reduce(f64::max);
        Self { integrated_lufs: max(self.integrated_lufs, other.integrated_lufs), true_peak_dbtp: max(self.true_peak_dbtp, other.true_peak_dbtp) }
    }
}

impl Report {
    pub fn level(&self) -> Level {
        Level { integrated_lufs: self.integrated_lufs, true_peak_dbtp: self.true_peak_dbtp }
    }
    pub fn is_silent(&self) -> bool {
        self.rms_dbfs.is_none()
    }
    /// Whether anyone could hear a change in this band: within 60 dB of the total.
    pub fn audible(&self, band: usize) -> bool {
        self.bands[band].db.zip(self.rms_dbfs).is_some_and(|(b, all)| b > all - 60.0)
    }
    /// Facts about this recording alone that usually matter.
    pub fn warnings(&self) -> Vec<String> {
        let mut w = vec![];
        if self.is_silent() {
            w.push("Silent.".to_string());
        }
        if self.clipped_samples > 0 {
            w.push(format!("{} samples at or beyond full scale.", self.clipped_samples));
        }
        if let Some(t) = self.true_peak_dbtp.filter(|t| *t > 0.0) {
            w.push(format!("True peak is {t:+.1} dBTP, above full scale."));
        }
        if self.dc_offset.abs() >= 0.005 {
            w.push(format!("DC offset of {:.1} % of full scale.", self.dc_offset * 100.0));
        }
        if let Some(c) = self.correlation.filter(|c| *c < 0.0) {
            w.push(format!("Correlation is {c:.2}: left and right partly cancel in mono."));
        }
        w
    }
}

pub(crate) fn round(x: f64) -> f64 {
    // Adding zero turns -0.0 into 0.0.
    (x * 100.0).round() / 100.0 + 0.0
}
/// Mean square to dB, `None` for silence.
pub(crate) fn power_db(p: f64) -> Option<f64> {
    let db = 10.0 * p.max(1e-30).log10();
    (db > SILENCE_DB).then_some(db)
}

/// Measure a stereo recording. Pass the same slice twice for mono.
pub fn analyse(l: &[f32], r: &[f32], sr: f32) -> Report {
    analyse_while(l, r, sr, &|| true).expect("nothing asked to stop")
}

/// Only the level, several times faster than [`analyse_while`].
pub fn level_while(l: &[f32], r: &[f32], sr: f32, go: &dyn Fn() -> bool) -> Option<Level> {
    let tp = levels::true_peak(l, go)?.max(levels::true_peak(r, go)?);
    let lufs = levels::loudness(l, r, sr).integrated;
    Some(Level { integrated_lufs: lufs.map(round), true_peak_dbtp: power_db(tp * tp).map(round) })
}

/// Like [`analyse`], but gives up soon after `go` returns false.
pub fn analyse_while(l: &[f32], r: &[f32], sr: f32, go: &dyn Fn() -> bool) -> Option<Report> {
    let n = l.len().min(r.len());
    let (l, r, fs) = (&l[..n], &r[..n], sr as f64);
    let lv = levels::basic(l, r);
    let loud = levels::loudness(l, r, sr);
    if !go() {
        return None;
    }
    let tp = levels::true_peak(l, go)?.max(levels::true_peak(r, go)?);
    let sp = spectrum::measure(l, r, fs, go)?;
    let pitch = if power_db(lv.mean_square).is_some() { pitch::estimate(l, r, sr) } else { None };
    if !go() {
        return None;
    }
    let peak_db = power_db(lv.peak * lv.peak);
    let rms_db = power_db(lv.mean_square);
    let r2 = |x: Option<f64>| x.map(round);
    Some(Report {
        seconds: round(n as f64 / fs),
        sample_rate: fs,
        integrated_lufs: r2(loud.integrated),
        short_term_max_lufs: r2(loud.short_max),
        momentary_max_lufs: r2(loud.momentary_max),
        loudness_range_lu: r2(loud.range),
        true_peak_dbtp: r2(power_db(tp * tp)),
        sample_peak_dbfs: r2(peak_db),
        rms_dbfs: r2(rms_db),
        crest_db: r2(peak_db.zip(rms_db).map(|(p, r)| p - r)),
        correlation: r2(lv.correlation),
        correlation_below_120hz: r2(sp.low_correlation),
        side_to_mid_db: r2(power_db(lv.side).zip(power_db(lv.mid)).map(|(s, m)| s - m)),
        balance_db: r2(power_db(lv.right).zip(power_db(lv.left)).map(|(r, l)| r - l)),
        dc_offset: (lv.dc * 1e5).round() / 1e5 + 0.0,
        clipped_samples: lv.clipped,
        bands: EDGES
            .windows(2)
            .map(|e| Band { low_hz: e[0], high_hz: e[1], db: r2(power_db(sp.power(e[0], e[1]))) })
            .collect(),
        third_octaves: spectrum::THIRDS
            .iter()
            .map(|&f| (f, r2(power_db(sp.power(f * 2f64.powf(-1.0 / 6.0), f * 2f64.powf(1.0 / 6.0))))))
            .collect(),
        centroid_hz: if rms_db.is_some() { sp.centroid().map(f64::round) } else { None },
        pitch,
        onsets: levels::onsets(l, r, fs),
    })
}

#[cfg(test)]
mod tests;
