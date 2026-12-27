use ct_clearing::space::*;
use ct_dsp::measure;
const SR: f32 = 48_000.0;

pub fn density(ir: &[f32], at: usize) -> f32 {
    let w = 960;
    let s = &ir[at.saturating_sub(w)..at + w];
    let sd = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
    s.iter().filter(|v| v.abs() > sd).count() as f32 / s.len() as f32 / 0.3173
}
#[test]
fn explore() {
    for (size, decay, motion) in [(0.0, 0.4, 0.3), (0.2, 0.8, 0.3), (0.5, 2.0, 0.3), (0.5, 2.0, 0.0), (1.0, 6.0, 0.3)] {
        let mut s = Space::new();
        s.prepare(SR);
        let sh = Shape { size, decay_s: decay, bass: 1.0, damping: 0.0, damp_hz: 5000.0 };
        let n = (SR * decay * 1.6) as usize;
        let (mut e, mut l, mut r) = (vec![], vec![], vec![]);
        let t0 = std::time::Instant::now();
        for i in 0..n {
            if i % 32 == 0 {
                s.set(sh, 0.0, 0.65, motion, false, 32);
            }
            let x = if i == 0 { 1.0 } else { 0.0 };
            let (a, b) = s.tick(x, x);
            e.push(a[0]);
            l.push(b[0]);
            r.push(b[1]);
        }
        let load = t0.elapsed().as_secs_f32() / (n as f32 / SR) * 100.0;
        let ed: Vec<String> = [5, 10, 20, 30, 50, 80, 120, 200].iter().map(|ms| format!("{ms}:{:.2}", density(&l, ms * 48))).collect();
        let rt: Vec<String> = [63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0].iter().map(|f| format!("{:.2}", measure::rt60_band(&l, SR, *f) / decay)).collect();
        // Colour of the late tail: spread of the log spectrum (5.57 dB for Gaussian noise) and the third-octave deviation.
        let a = (0.1 * SR) as usize;
        let seg = &l[a..(a + 65536).min(n)];
        // undo the decay
        let flat: Vec<f32> = seg.iter().enumerate().map(|(i, v)| v * 10f32.powf(3.0 * i as f32 / SR / decay)).collect();
        let sp = measure::spectrum(&flat);
        let hz = SR as f64 / flat.len() as f64;
        let mut third = vec![];
        let mut spread = vec![];
        let mut f = 80.0f64;
        while f < 7000.0 {
            let (lo, hi) = ((f * 0.89 / hz) as usize, (f * 1.12 / hz) as usize + 1);
            let d: Vec<f64> = sp[lo..hi].iter().map(|v| 20.0 * v.log10()).collect();
            let m = d.iter().sum::<f64>() / d.len() as f64;
            spread.push((d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / d.len() as f64).sqrt());
            third.push(10.0 * (sp[lo..hi].iter().map(|v| v * v).sum::<f64>() / (hi - lo) as f64).log10());
            f *= 1.26;
        }
        let m = third.iter().sum::<f64>() / third.len() as f64;
        let dev = third.iter().fold(0.0f64, |a, x| a.max((x - m).abs()));
        let en = 10.0 * l.iter().map(|v| v * v).sum::<f32>().log10();
        let ee = 10.0 * e.iter().map(|v| v * v).sum::<f32>().log10();
        println!("| size {size} decay {decay} motion {motion} load {load:.1}% density {}\n   assert rt/target {}\n   assert third dev {dev:.1} dB spread {:?} energy late {en:.1} early {ee:.1}", ed.join(" "), rt.join(" "), spread.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>());
    }
}
