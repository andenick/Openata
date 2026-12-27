use ct_balm::PLUGIN;
use ct_dsp::{filter::*, spectral::Stft};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}
fn pink(secs: f32, rms_db: f32) -> Vec<f32> {
    let mut n = ct_dsp::util::Noise::new(11);
    n.prepare(SR);
    let x: Vec<f32> = (0..(secs * SR) as usize).map(|_| n.pink()).collect();
    let k = 10f32.powf(rms_db / 20.0) / rms(&x);
    x.iter().map(|v| v * k).collect()
}
fn bell(x: &[f32], hz: f32, q: f32, gain: f32) -> Vec<f32> {
    let mut b = Biquad::new();
    b.set(BiquadCoeffs::peak(SR, hz, q, gain));
    x.iter().map(|v| b.tick(*v)).collect()
}
/// Mean power in dB between two frequencies.
fn power(x: &[f32], lo: f32, hi: f32) -> f32 {
    let mut s = Stft::new();
    s.prepare(SR, 4096, 4);
    let (mut sum, mut n) = (0.0f64, 0.0);
    let (a, b) = ((lo / s.bin_hz(1)) as usize, (hi / s.bin_hz(1)).ceil() as usize);
    for v in x {
        s.tick(*v, |bins| {
            sum += bins[a..b].iter().map(|c| c.norm_sqr() as f64).sum::<f64>();
            n += 1.0;
        });
    }
    10.0 * (sum / n + 1e-30).log10() as f32
}
/// A saw through a vowel with vibrato and a hard edge at 3.4 kHz, for want of a singer.
fn voice() -> Vec<f32> {
    let (mut f, mut e) = (FormantBank::new(), Svf::new());
    f.prepare(SR);
    f.set(4.0, 1.0, 1.0);
    e.prepare(SR);
    e.set(SvfMode::Bandpass, 3400.0, 9.0, 0.0);
    let mut p = 0.0f32;
    (0..(4.0 * SR) as usize)
        .map(|i| {
            p = (p + 220.0 * (1.0 + 0.03 * (i as f32 / SR * 5.0 * std::f32::consts::TAU).sin()) / SR).fract();
            let v = 0.3 * (2.0 * p - 1.0);
            f.tick(v) + 0.5 * e.tick(v)
        })
        .collect()
}
/// Output and the input it belongs to, both without the first second.
fn through(v: &[(&str, f32)], x: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let mut r = rig(v);
    let d = r.engine.latency();
    let y = r.mono(x);
    (y[48_000..].to_vec(), x[48_000 - d..x.len() - d].to_vec())
}

#[test]
fn nothing_to_do_is_a_null() {
    let (l, r) = music(SR, 1.5, 4);
    let mut worst = -200.0f32;
    for v in [("depth", 0.0), ("mix", 0.0)] {
        for res in [0.0, 1.0, 2.0] {
            let mut g = rig(&[v, ("resolution", res)]);
            let d = g.engine.latency();
            assert!(d == [1024, 2048, 4096][res as usize]);
            let out = g.run(&l, &r, None, &[]);
            let e = (d + 9600..l.len()).fold(0.0f32, |e, i| e.max((out.0[i] - l[i - d]).abs()).max((out.1[i] - r[i - d]).abs()));
            worst = worst.max(db(e));
        }
    }
    println!(" - assert: Depth 0 or Mix 0 against the delayed input: {worst:.0} dBFS");
    assert!(worst < -110.0);
}

/// Pink noise with a 12 dB ring at 3 kHz: the ring comes down, an octave away nothing happens.
#[test]
fn takes_the_ring_and_leaves_the_rest() {
    let x = bell(&pink(5.0, -24.0), 3000.0, 8.0, 12.0);
    let (y, x) = through(&[], &x);
    let change = |lo: f32, hi: f32| power(&y, lo, hi) - power(&x, lo, hi);
    let (ring, below, above) = (change(2900.0, 3100.0), change(1200.0, 1700.0), change(5000.0, 7000.0));
    println!(" - assert: 12 dB ring {ring:.2} dB, an octave below {below:.2}, above {above:.2} dB");
    assert!(ring < -4.0 && below.abs() < 0.3 && above.abs() < 0.3);
}

/// An even row of overtones is no resonance, whatever the pitch; one overtone 12 dB too loud is.
#[test]
fn harmonics_are_left_alone() {
    let mut worst = 0.0f32;
    let mut raised = f32::MAX;
    for f in [82.4f32, 110.0, 220.0, 440.0, 880.0] {
        let tone = |loud: f32| -> Vec<f32> {
            let k_loud = (3300.0 / f).round() as usize;
            (0..(3.0 * SR) as usize)
                .map(|i| {
                    (1..=(12_000.0 / f) as usize)
                        .map(|k| 0.08 / k as f32 * if k == k_loud { loud } else { 1.0 } * ((i as f64 * (f * k as f32) as f64 / SR as f64).fract() as f32 * std::f32::consts::TAU + k as f32 * 1.7).sin())
                        .sum()
                })
                .collect()
        };
        let k = (3300.0 / f).round() * f;
        let (y, x) = through(&[], &tone(1.0));
        worst = worst.max((db(rms(&y)) - db(rms(&x))).abs()).max((power(&y, 1500.0, 9000.0) - power(&x, 1500.0, 9000.0)).abs());
        if f < 800.0 {
            assert!(worst < 0.2, "{f} Hz: {worst}");
        }
        let (y, x) = through(&[], &tone(4.0));
        raised = raised.min(power(&x, k - 40.0, k + 40.0) - power(&y, k - 40.0, k + 40.0));
    }
    let (y, x) = through(&[("sharpness", 0.8)], &voice());
    println!(" - assert: sung vowel: {:.1} dB at 2 to 5 kHz, {:.2} dB overall", power(&y, 2000.0, 5000.0) - power(&x, 2000.0, 5000.0), db(rms(&y)) - db(rms(&x)));
    println!(" - assert: even overtones change by less than 0.2 dB to 440 Hz, {worst:.2} dB at 880 Hz, one raised by 12 dB comes down by {raised:.1} dB at least");
    assert!(worst < 2.5 && raised > 4.0);
}

/// What Delta plays plus what the plugin plays is the input.
#[test]
fn delta_is_exactly_the_rest() {
    let (l, r) = music(SR, 2.0, 5);
    let v = [("depth", 18.0), ("selectivity", 2.0), ("focus_width", 8.0)];
    let mut a = rig(&v);
    let mut b = rig(&v);
    b.set(&[("delta", 1.0)]);
    let d = a.engine.latency();
    let (a, b) = (a.run(&l, &r, None, &[]).0, b.run(&l, &r, None, &[]).0);
    let e = (d..l.len()).fold(0.0f32, |e, i| e.max((a[i] + b[i] - l[i - d]).abs()));
    println!(" - assert: residue {:.0} dBFS, delta itself {:.0} dBFS RMS", db(e), db(rms(&b)));
    assert!(db(e) < -110.0 && db(rms(&b)) > -60.0);
}

/// Musical noise is bins that flicker on and off by chance. It shows as heavier tails of the
/// short-time power, measured as the ratio of kurtosis after and before (Uemura et al. 2008):
/// 1 is none, spectral subtraction makes 2 and more.
#[test]
fn no_musical_noise() {
    let kurtosis = |x: &[f32], lo: f32, hi: f32| {
        let mut s = Stft::new();
        s.prepare(SR, 1024, 2);
        let (a, b) = ((lo / s.bin_hz(1)) as usize, (hi / s.bin_hz(1)).ceil() as usize);
        let mut m = vec![(0.0f64, 0.0f64); b - a];
        let mut n = 0.0;
        for v in x {
            s.tick(*v, |bins| {
                n += 1.0;
                for (m, c) in m.iter_mut().zip(&bins[a..b]) {
                    let p = c.norm_sqr() as f64;
                    m.0 += p * p;
                    m.1 += p * p * p * p;
                }
            });
        }
        m.iter().map(|m| n * m.1 / (m.0 * m.0)).sum::<f64>() / m.len() as f64
    };
    let x = pink(12.0, -24.0);
    let wild = [("depth", 24.0), ("selectivity", 0.0), ("recovery", 20.0), ("sharpness", 1.0)];
    let mut all = vec![];
    for (v, x, lo, hi) in [(&[][..], x.clone(), 1500.0, 8000.0), (&wild, x.clone(), 1500.0, 8000.0), (&[], bell(&x, 3000.0, 8.0, 12.0), 2900.0, 3100.0), (&wild, bell(&x, 3000.0, 8.0, 12.0), 2900.0, 3100.0)] {
        let (y, x) = through(v, &x);
        all.push((kurtosis(&y, lo, hi) / kurtosis(&x, lo, hi), power(&y, lo, hi) - power(&x, lo, hi)));
    }
    println!(" - assert: kurtosis ratio, level change: plain noise {:.2?}, all knobs extreme {:.2?}; on a 12 dB ring {:.2?}, extreme {:.2?}", all[0], all[1], all[2], all[3]);
    assert!(all[0].1.abs() < 0.2 && all.iter().all(|a| (0.7..1.2).contains(&a.0)));
}

/// A whistle stops: the reduction decays with the labelled time.
#[test]
fn recovery_time() {
    let mut x = pink(4.0, -40.0);
    for (i, v) in sine(3000.0, 0.1, SR, 2.0).iter().enumerate() {
        x[i] += v;
    }
    let mut got = vec![];
    for ms in [100.0f32, 600.0] {
        let mut r = rig(&[("recovery", ms), ("depth", 12.0)]);
        r.block = 128;
        let cut: Vec<f32> = x.chunks(128).map(|b| { r.mono(b); r.shared.viz.curve(1, 173) }).collect();
        let start = (2.0 * SR / 128.0) as usize;
        let full = cut[start];
        assert!(full > 8.0, "{full}");
        // Between 80 and 30 % only the release is at work.
        let at = |k: f32| cut[start..].iter().position(|c| *c < full * k).unwrap() as f32 * 128.0 / SR * 1000.0;
        got.push((at(0.3) - at(0.8)) / (0.8f32 / 0.3).ln());
    }
    println!(" - assert: 100 and 600 ms measure {got:.0?} ms");
    assert!((got[0] - 100.0).abs() < 25.0 && (got[1] - 600.0).abs() < 90.0);
}

/// Processor time of this thread, which other builds on the machine do not inflate.
#[test]
fn processor_time() {
    let cpu = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
    let (l, r) = music(SR, 3.0, 4);
    let mut g = rig(&[]);
    let Some(t) = cpu() else { return };
    g.run(&l, &r, None, &[]);
    let load = (cpu().unwrap() - t) * 1e-9 / 3.0 * 100.0;
    println!(" - assert: {load:.1} % of a core");
    assert!(load < 15.0);
}

/// A drag in the picture lands where the pointer lands.
#[test]
fn picture_can_be_dragged() {
    use ct_ui::{Headless, pos2, vec2};
    let shared = std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params));
    let get = |id: &str| shared.plain(shared.index_of(id).unwrap());
    let mut h = Headless::new(&PLUGIN, shared.clone(), true, 1.0);
    h.frame(vec![]);
    let r = ct_ui::editor::layout(&PLUGIN).hero.shrink2(vec2(18.0, 14.0));
    let (left, top, w, tall) = (r.left() + 30.0, r.top() + 24.0, r.width() - 30.0, r.height() - 41.0);
    let at = |hz: f32, db: f32| pos2(left + (hz / 20.0).log10() / 3.0 * w, top + (db / 24.0).powf(0.65) * 0.66 * tall);
    h.drag(at(3500.0, 10.0), at(2000.0, 6.0), Default::default());
    h.drag(at(500.0, 3.0), at(1000.0, 3.0), Default::default());
    println!(" - assert: dropped at 2000 Hz, 6 dB, 2 octaves: {:.0} Hz, {:.2} dB, {:.2}", get("focus"), get("depth"), get("focus_width"));
    assert!((get("focus") - 2000.0).abs() < 25.0 && (get("depth") - 6.0).abs() < 0.1 && (get("focus_width") - 2.0).abs() < 0.05);
}

/// More views, only when asked for: `CT_SCREENSHOTS=dir`.
#[test]
fn extra_pictures() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        screenshot(&PLUGIN, None, true, "balm_d.png");
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), k % 2 == 0, &format!("balm_{k}.png"));
        }
    }
}
