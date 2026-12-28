use ct_dsp::spectral::Stft;
use ct_sieve::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
const CLEAN: &str = "Clean steady hiss";

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}
fn noise(secs: f32, rms_db: f32) -> Vec<f32> {
    let mut n = ct_dsp::util::Noise::new(11);
    n.prepare(SR);
    let x: Vec<f32> = (0..(secs * SR) as usize).map(|_| n.pink()).collect();
    let k = 10f32.powf(rms_db / 20.0) / rms(&x);
    x.iter().map(|v| v * k).collect()
}
fn add(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(a, b)| a + b).collect()
}
/// Power by bin of a 4096 FFT, and the kurtosis of each bin over time.
fn bins(x: &[f32]) -> (Vec<f64>, Vec<f64>) {
    let mut s = Stft::new();
    s.prepare(SR, 4096, 4);
    let mut m = vec![(0.0f64, 0.0f64); 2049];
    let mut n = 0.0;
    for v in x {
        s.tick(*v, |b| {
            n += 1.0;
            for (m, c) in m.iter_mut().zip(b.iter()) {
                let p = c.norm_sqr() as f64;
                m.0 += p;
                m.1 += p * p;
            }
        });
    }
    (m.iter().map(|m| m.0 / n).collect(), m.iter().map(|m| n * m.1 / (m.0 * m.0 + 1e-60)).collect())
}
fn band(p: &[f64], lo: f32, hi: f32) -> f32 {
    let k = |hz: f32| (hz * 4096.0 / SR) as usize;
    10.0 * (p[k(lo)..k(hi)].iter().sum::<f64>() + 1e-30).log10() as f32
}

#[test]
fn an_open_gate_is_a_null() {
    let (l, r) = music(SR, 1.5, 4);
    let mut worst = -200.0f32;
    for v in [("mix", 0.0), ("threshold", -90.0)] {
        for res in 0..4 {
            let mut g = rig(&[("contrast", 0.0), v, ("resolution", res as f32), ("threshold_mode", 1.0), ("attack", 1.0)]);
            let d = g.engine.latency();
            assert!(d == 1024 << res);
            let out = g.run(&l, &r, None, &[]);
            // At -90 dBFS only what is quieter still can change.
            let e = (d + 12_000..l.len()).fold(0.0f32, |e, i| e.max((out.0[i] - l[i - d]).abs()).max((out.1[i] - r[i - d]).abs()));
            worst = worst.max(db(e));
            assert!(db(e) < if v.0 == "mix" { -190.0 } else { -75.0 }, "{v:?} {res}: {}", db(e));
        }
    }
    println!(" - assert: open gate against the delayed input {worst:.0} dBFS, Mix 0 exact");
}

/// Keep Quiet plays exactly what Keep Loud throws away.
#[test]
fn loud_and_quiet_make_a_whole() {
    let (l, r) = music(SR, 1.5, 5);
    let v = [("threshold", -25.0)];
    let mut a = rig(&v);
    let mut b = rig(&v);
    b.set(&[("keep", 1.0)]);
    let d = a.engine.latency();
    let (a, b) = (a.run(&l, &r, None, &[]).0, b.run(&l, &r, None, &[]).0);
    let e = (d..l.len()).fold(0.0f32, |e, i| e.max((a[i] + b[i] - l[i - d]).abs()));
    println!(" - assert: residue {:.0} dBFS, the parts {:.0} and {:.0} dBFS RMS", db(e), db(rms(&a)), db(rms(&b)));
    assert!(db(e) < -110.0 && db(rms(&b)) > -60.0);
}

/// The cleaning preset on a tone at -20 dBFS over hiss at -40: hiss down 12 dB, tone unchanged,
/// and the hiss that is left does not twitter. Kurtosis ratio 1 is no musical noise; bare spectral
/// gating makes ten and more, which the second number shows.
#[test]
fn cleaning_without_musical_noise() {
    let hiss = noise(8.0, -40.0);
    let x = add(&hiss, &sine(1000.0, 0.1414, SR, 8.0));
    let run = |v: &[(&str, f32)], x: &[f32]| {
        let mut g = rig(&[]);
        g.preset(CLEAN);
        // Pink noise falls by 3 dB per octave; the threshold sits 8 dB over its bins.
        g.set(&[("tilt", 3.0), ("threshold", -53.0)]).set(v);
        g.mono(x)[48_000..].to_vec()
    };
    let y = run(&[], &x);
    let ((px, kx), (py, ky)) = (bins(&x[48_000..]), bins(&y));
    let down = band(&px, 2000.0, 12_000.0) - band(&py, 2000.0, 12_000.0);
    let tone = band(&py, 980.0, 1020.0) - band(&px, 980.0, 1020.0);
    let k = |hz: f32| (hz * 4096.0 / SR) as usize;
    let ratio = |a: &[f64], b: &[f64]| a[k(2000.0)..k(12_000.0)].iter().sum::<f64>() / b[k(2000.0)..k(12_000.0)].iter().sum::<f64>();
    let bare = bins(&run(&[("smooth", 0.0), ("range", 60.0), ("contrast", 1.0), ("release", 5.0), ("attack", 1.0)], &x)).1;
    println!(" - assert: hiss {down:.1} dB down, tone {tone:.2} dB, kurtosis ratio {:.2}; without Smooth and with 60 dB Range {:.1}", ratio(&ky, &kx), ratio(&bare, &kx));
    assert!(down > 12.0 && tone.abs() < 0.5 && ratio(&ky, &kx) < 1.3);
}

/// Times are what the labels say: nine tenths of the way open, and closed.
#[test]
fn attack_and_release() {
    // Fast on this resolution cannot be faster than the frame, so 200 and 500 ms are measured.
    let mut g = rig(&[("attack", 200.0), ("release", 500.0), ("threshold", -30.0), ("threshold_mode", 1.0), ("contrast", 1.0), ("resolution", 0.0), ("smooth", 0.0)]);
    let quiet = sine(1500.0, 0.001, SR, 1.0);
    let loud = sine(1500.0, 0.25, SR, 2.0);
    let x: Vec<f32> = [quiet.clone(), loud, quiet.clone(), quiet].concat();
    let y = g.mono(&x);
    let d = 1024;
    let gain: Vec<f32> = (d..x.len()).step_by(128).map(|i| rms(&y[i..(i + 128).min(y.len())]) / rms(&x[i - d..(i - d + 128).min(x.len() - d)]).max(1e-9)).collect();
    let ms = 128.0 / SR * 1000.0;
    let (on, off) = ((SR / 128.0) as usize, (3.0 * SR / 128.0) as usize);
    let a = gain[on..].iter().position(|g| *g > 0.9).unwrap() as f32 * ms;
    let r = gain[off + 8..].iter().position(|g| *g < 0.1).unwrap() as f32 * ms + 8.0 * ms;
    println!(" - assert: attack {a:.0} ms for 200, release {r:.0} ms for 500");
    assert!((a - 200.0).abs() < 20.0 && (r - 500.0).abs() < 40.0);
}

#[test]
fn outside_the_limits_nothing_changes() {
    let x = noise(3.0, -30.0);
    let y = rig(&[("low", 500.0), ("high", 4000.0), ("threshold", 0.0), ("threshold_mode", 1.0), ("scramble", 1.0)]).mono(&x);
    let (a, b) = (bins(&x[24_000..]).0, bins(&y[24_000..]).0);
    let (below, above, inside) = (band(&b, 100.0, 400.0) - band(&a, 100.0, 400.0), band(&b, 5000.0, 15_000.0) - band(&a, 5000.0, 15_000.0), band(&b, 700.0, 3000.0) - band(&a, 700.0, 3000.0));
    println!(" - assert: below {below:.2}, above {above:.2}, inside {inside:.0} dB");
    assert!(below.abs() < 0.2 && above.abs() < 0.2 && inside < -30.0);
}

#[test]
fn scramble_does_not_drop_upper_notes_into_the_sub_bass() {
    let mut x = sine(55.0, 0.001, SR, 5.0);
    for f in [190.0, 300.0, 470.0, 730.0] {
        for (s, v) in x.iter_mut().zip(sine(f, 0.15, SR, 5.0)) {
            *s += v;
        }
    }
    let level = |amount| {
        let mut y = rig(&[("threshold", -75.0), ("scramble", amount), ("scramble_reach", 4.0)]).mono(&x);
        // The first analysis frames start from silence. Ease in so the measurement
        // doesn't count the artificial edge of a much louder 190 Hz note as bass.
        for (i, v) in y[24_000..].iter_mut().take(4096).enumerate() {
            *v *= i as f32 / 4096.0;
        }
        let spectrum = bins(&y[24_000..]).0;
        band(&spectrum, 20.0, 100.0)
    };
    let change = level(1.0) - level(0.0);
    assert!(change.abs() < 2.0, "low bass moved by {change} dB");
}

/// A tone moved by Scramble is still a steady tone, and the order repeats with the song.
#[test]
fn scrambled_tones_stay_tones() {
    let mut found = 0;
    let mut wobble = 0.0f32;
    for f in [500.0f32, 900.0, 1700.0, 3000.0] {
        let x = sine(f, 0.25, SR, 2.5);
        let v = [("scramble", 1.0), ("scramble_every", 20.0), ("threshold", -60.0)];
        let y = rig(&v).mono(&x);
        assert!(y == rig(&v).mono(&x));
        let z = &y[48_000..];
        let level: Vec<f32> = z.chunks_exact(4800).map(rms).collect();
        if rms(z) > 0.05 {
            found += 1;
            let (a, b) = level.iter().fold((9.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
            wobble = wobble.max(db(b / a));
        }
    }
    println!(" - assert: {found} of 4 tones land somewhere, level steady to {wobble:.2} dB");
    assert!(found >= 1 && wobble < 0.5);
}

/// Processor time of this thread, which other builds on the machine do not inflate.
#[test]
fn processor_time() {
    let cpu = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
    let (l, r) = music(SR, 3.0, 4);
    for v in [&[][..], &[("scramble", 1.0), ("link", 0.0)]] {
        let mut g = rig(v);
        let Some(t) = cpu() else { return };
        g.run(&l, &r, None, &[]);
        let load = (cpu().unwrap() - t) * 1e-9 / 3.0 * 100.0;
        println!(" - assert: {v:?} {load:.1} % of a core");
        assert!(load < 15.0);
    }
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
    let y = |hz: f32| r.bottom() - 17.0 - (hz / 20.0).log10() / 3.0 * (r.height() - 17.0);
    let x = |db: f32| r.right() - 172.0 + (db + 90.0) / 90.0 * 172.0;
    let (gap, top) = (r.right() - 181.0, r.top() + 8.0);
    h.drag(pos2(gap, top), pos2(gap, y(5000.0)), Default::default());
    let mid = 0.5 * (y(5000.0) + r.bottom() - 25.0);
    h.drag(pos2(x(-34.0), mid), pos2(x(-50.0), mid), Default::default());
    println!(" - assert: dropped at 5000 Hz, -50 dB: {:.0} Hz, {:.1} dB", get("high"), get("threshold"));
    assert!((get("high") - 5000.0).abs() < 60.0 && (get("threshold") + 50.0).abs() < 0.3);
}

/// More views, only when asked for: `CT_SCREENSHOTS=dir`.
#[test]
fn extra_pictures() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        screenshot(&PLUGIN, None, true, "sieve_d.png");
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), k % 2 == 0, &format!("sieve_{k}.png"));
        }
    }
}
