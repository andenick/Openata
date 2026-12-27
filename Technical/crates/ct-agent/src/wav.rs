//! WAV files in and out.

use ct_bridge::{Error, clean, offline::Audio};
use std::fs::OpenOptions;
use std::io::{BufWriter, ErrorKind};
use std::path::Path;

pub fn read(path: &Path) -> Result<Audio, Error> {
    let bad = |e: String| Error::new("bad_file", format!("Cannot read {}: {}.", path.display(), clean(&e, 200)));
    let mut f = hound::WavReader::open(path).map_err(|e| bad(e.to_string()))?;
    let spec = f.spec();
    let channels = spec.channels as usize;
    if !(8000..=384_000).contains(&spec.sample_rate) {
        return Err(bad(format!("a sample rate of {} Hz is not supported", spec.sample_rate)));
    }
    let all: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => f.samples::<f32>().collect::<Result<_, _>>(),
        hound::SampleFormat::Int => {
            let scale = 0.5f32.powi(spec.bits_per_sample as i32 - 1);
            f.samples::<i32>().map(|s| s.map(|s| s as f32 * scale)).collect()
        }
    }
    .map_err(|e| bad(e.to_string()))?;
    if all.iter().any(|x| !x.is_finite()) {
        return Err(bad("it contains values that are not numbers".into()));
    }
    // Mono plays on both sides; channels after the second are ignored.
    let side = |c: usize| all.iter().skip(c.min(channels - 1)).step_by(channels).copied().collect();
    Ok(Audio { l: side(0), r: side(1), sr: spec.sample_rate as f32 })
}

/// 32-bit float, so nothing above full scale is lost. Refuses to replace a file unless told to.
pub fn write(path: &Path, a: &Audio, overwrite: bool) -> Result<(), Error> {
    let bad = |e: String| Error::new("not_written", format!("Cannot write {}: {e}.", path.display()));
    if overwrite && let Err(e) = std::fs::remove_file(path)
        && e.kind() != ErrorKind::NotFound
    {
        return Err(bad(e.to_string()));
    }
    // `create_new` never follows a link, so a file name cannot lead out of its folder.
    let file = OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => {
            Error::new("exists", format!("{} exists already. Choose another name or set overwrite.", path.display()))
        }
        _ => bad(e.to_string()),
    })?;
    let spec = hound::WavSpec { channels: 2, sample_rate: a.sr as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let save = || -> Result<(), hound::Error> {
        let mut w = hound::WavWriter::new(BufWriter::new(file), spec)?;
        for (l, r) in a.l.iter().zip(&a.r) {
            w.write_sample(*l)?;
            w.write_sample(*r)?;
        }
        w.finalize()
    };
    save().map_err(|e| {
        let _ = std::fs::remove_file(path);
        bad(e.to_string())
    })
}
