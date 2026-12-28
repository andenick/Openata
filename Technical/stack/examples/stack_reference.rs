//! Deterministic interleaved stereo f32le test signals for the Max parity tests.
//! Run with a new output directory. Each fresh engine starts on beat zero, 120 BPM, 4/4.
use ct_test::Rig;
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

const RATE: usize = 48000;

fn dump(path: &Path, left: &[f32], right: &[f32]) -> std::io::Result<()> {
    let mut file = BufWriter::new(File::create_new(path)?);
    for (l, r) in left.iter().zip(right) {
        assert!(l.is_finite() && r.is_finite());
        file.write_all(&l.to_le_bytes())?;
        file.write_all(&r.to_le_bytes())?;
    }
    file.flush()
}

fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .expect("supply an empty output directory");
    let out = Path::new(&path);
    std::fs::create_dir_all(out)?;
    let d = &openata_stack::plugins()[0].def;
    let mut l = vec![0.; RATE];
    let mut r = l.clone();
    l[0] = 0.5;
    r[0] = -0.25;
    for prefix in ["", "tone-"] {
        if !prefix.is_empty() {
            // Independent swept sines, a stereo DC step, then silence to expose tails.
            for i in 0..30000 {
                let t = i as f64 / RATE as f64;
                let ph = t * std::f64::consts::TAU;
                l[i] = (0.39 * (ph * (81.0 + 940.0 * t)).sin()) as f32;
                r[i] = (0.24 * (ph * (5420.0 - 3800.0 * t)).cos()) as f32;
            }
            l[20000..24000].fill(0.27);
            r[20000..24000].fill(-0.11);
            dump(&out.join("source.f32"), &l, &r)?;
        }
        for (i, entry) in d.library().iter().enumerate() {
            let mut rig = Rig::new(d, RATE as f32);
            let (a, b) = rig.preset(&entry.name).run(&l, &r, None, &[]);
            dump(&out.join(format!("{prefix}{i}.f32")), &a, &b)?;
        }
    }
    Ok(())
}
