use ct_berth::PLUGIN;
use ct_dsp::spectral::Stft;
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
fn noise(seed: u64, secs: f32, rms_db: f32) -> Vec<f32> {
    let mut n = ct_dsp::util::Noise::new(seed as _);
    n.prepare(SR);
    let x: Vec<f32> = (0..(secs * SR) as usize).map(|_| n.pink()).collect();
    let k = 10f32.powf(rms_db / 20.0) / rms(&x);
    x.iter().map(|v| v * k).collect()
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
/// Change in dB between two frequencies, from input to output, both without the first second.
fn change(v: &[(&str, f32)], x: &[f32], key: &[f32], places: &[(f32, f32)]) -> Vec<f32> {
    let y = rig(v).run(x, x, Some((key, key)), &[]).0;
    let (a, b) = (bins(&x[48_000..]).0, bins(&y[48_000..]).0);
    places.iter().map(|(lo, hi)| band(&b, *lo, *hi) - band(&a, *lo, *hi)).collect()
}

#[test]
fn silence_in_the_sidechain_is_a_null() {
    let (l, r) = music(SR, 1.5, 4);
    let zero = vec![0.0; l.len()];
    let mut worst = -200.0f32;
    for res in 0..3 {
        for key in [None, Some((&zero[..], &zero[..]))] {
            let mut g = rig(&[("resolution", res as f32), ("depth", 24.0)]);
            let d = g.engine.latency();
            assert!(d == 1024 << res);
            let out = g.run(&l, &r, key, &[]);
            let e = (d..l.len()).fold(0.0f32, |e, i| e.max((out.0[i] - l[i - d]).abs()).max((out.1[i] - r[i - d]).abs()));
            worst = worst.max(db(e));
        }
    }
    println!(" - assert: against the delayed input {worst:.0} dBFS");
    assert!(worst < -110.0);
}

/// A tone in the sidechain opens a slot at its own frequency and leaves the rest.
#[test]
fn only_the_frequencies_in_the_way() {
    let (x, key) = (noise(3, 4.0, -24.0), sine(1000.0, 0.25, SR, 4.0));
    let c = change(&[("depth", 12.0)], &x, &key, &[(970.0, 1030.0), (300.0, 600.0), (1700.0, 4000.0)]);
    println!(" - assert: Depth 12 dB: {:.2} dB at the tone, {:.2} below, {:.2} above", c[0], c[1], c[2]);
    assert!((c[0] + 12.0).abs() < 0.5 && c[1].abs() < 0.2 && c[2].abs() < 0.2);
    // A kick must not touch the top of a bass.
    let kick: Vec<f32> = (0..192_000).map(|i| { let t = (i % 24_000) as f32 / SR; 0.7 * (std::f32::consts::TAU * 55.0 * t).sin() * (-t * 9.0).exp() }).collect();
    let c = change(&[("depth", 12.0)], &x, &kick, &[(40.0, 75.0), (600.0, 6000.0)]);
    println!(" - assert: kick: {:.1} dB at 40 to 75 Hz, {:.2} dB above 600 Hz", c[0], c[1]);
    assert!(c[0] < -4.0 && c[1].abs() < 0.2);
}

#[test]
fn the_kick_still_ducks_the_bass_when_the_key_contains_cymbals() {
    let x = sine(55.0, 0.25, SR, 2.0);
    let kick: Vec<_> = sine(55.0, 0.5, SR, 2.0).iter().enumerate().map(|(i, s)| s * (-((i % 24_000) as f32) / 6000.0).exp()).collect();
    let mut rng = Rng(47);
    let mut last = 0.0;
    let bus: Vec<_> = kick.iter().enumerate().map(|(i, k)| {
        let next = rng.bipolar();
        let hat = 0.25 * (next - last) * (-((i % 6000) as f32) / 1400.0).exp();
        last = next;
        k + hat
    }).collect();
    let cut = |side: &[f32]| {
        let mut r = rig(&[]);
        r.preset("Kick over bass");
        let y = r.run(&x, &x, Some((side, side)), &[]).0;
        let i = 72_000 + 1200;
        let j = i + r.engine.latency();
        db(rms(&x[i..i + 1800]) / rms(&y[j..j + 1800]))
    };
    let (alone, together) = (cut(&kick), cut(&bus));
    assert!(alone > 10.5 && (together - alone).abs() < 0.6, "kick {alone} dB, bus {together} dB");
}

/// Width of the slot at half its depth, in octaves.
#[test]
fn precision_sets_the_width() {
    let (x, key) = (noise(3, 5.0, -24.0), sine(2000.0, 0.25, SR, 5.0));
    let width = |p: f32| {
        let y = rig(&[("precision", p), ("depth", 12.0)]).run(&x, &x, Some((&key, &key)), &[]).0;
        let (a, b) = (bins(&x[48_000..]).0, bins(&y[48_000..]).0);
        let steps = (0..200).map(|k| 500.0 * (k as f32 / 50.0).exp2()).filter(|hz| band(&b, hz * 0.985, hz * 1.015 + 12.0) - band(&a, hz * 0.985, hz * 1.015 + 12.0) < -6.0).count();
        steps as f32 / 50.0
    };
    let (broad, half, fine) = (width(0.0), width(0.5), width(1.0));
    println!(" - assert: {broad:.2}, {half:.2}, {fine:.2} octaves at 0, 50, 100 %");
    assert!((0.8..1.3).contains(&broad) && (0.2..0.4).contains(&half) && fine < 0.12);
}

/// Depth is a promise: reached 12 dB over the threshold, three quarters of it 6 dB over.
#[test]
fn threshold_and_depth() {
    let x = noise(3, 3.0, -24.0);
    let v = [("depth", 10.0), ("threshold_mode", 1.0), ("threshold", -30.0)];
    let all: Vec<f32> = [-31.0, -24.0, -18.0, -6.0].iter().map(|d| change(&v, &x, &sine(1000.0, 10f32.powf(d / 20.0), SR, 3.0), &[(970.0, 1030.0)])[0]).collect();
    println!(" - assert: sidechain -1, +6, +12, +24 dB over the threshold: {all:.2?} dB");
    assert!(all[0].abs() < 0.3 && (all[1] + 7.5).abs() < 0.6 && (all[2] + 10.0).abs() < 0.4 && (all[3] + 10.0).abs() < 0.4);
}

#[test]
fn attack_and_release() {
    let n = (3.0 * SR) as usize;
    let mut key = sine(1000.0, 0.25, SR, 3.0);
    key[..48_000].fill(0.0);
    key[96_000..].fill(0.0);
    let x = noise(3, 3.0, -30.0);
    let mut g = rig(&[("attack", 150.0), ("release", 400.0), ("depth", 10.0), ("resolution", 0.0)]);
    g.block = 128;
    let cut: Vec<f32> = (0..n / 128).map(|k| { let a = k * 128..(k + 1) * 128; g.run(&x[a.clone()], &x[a.clone()], Some((&key[a.clone()], &key[a])), &[]); g.shared.viz.curve(2, 135) }).collect();
    let ms = 128.0 / SR * 1000.0;
    let up = cut[375..].iter().position(|c| *c > 9.0).unwrap() as f32 * ms;
    let down = cut[750..].iter().position(|c| *c < 1.0).unwrap() as f32 * ms;
    println!(" - assert: attack {up:.0} ms for 150, release {down:.0} ms for 400");
    assert!((up - 150.0).abs() < 25.0 && (down - 400.0).abs() < 45.0);
}

/// All the way left the sides are untouched, all the way right the middle is.
#[test]
fn middle_and_sides() {
    let (a, b) = (noise(3, 3.0, -30.0), noise(5, 3.0, -30.0));
    let (l, r): (Vec<f32>, Vec<f32>) = a.iter().zip(&b).map(|(m, s)| (m + s, m - s)).unzip();
    let key = noise(9, 3.0, -20.0);
    let mut all = vec![];
    for place in [-1.0, 0.0, 1.0] {
        let y = rig(&[("mid_side", place), ("depth", 12.0), ("threshold", -50.0)]).run(&l, &r, Some((&key, &key)), &[]);
        let part = |sign: f32| -> Vec<f32> { y.0.iter().zip(&y.1).map(|(l, r)| 0.5 * (l + sign * r)).collect() };
        let level = |y: &[f32], x: &[f32]| db(rms(&y[48_000..])) - db(rms(&x[48_000..]));
        all.push((level(&part(1.0), &a), level(&part(-1.0), &b)));
    }
    println!(" - assert: middle and sides change by {all:.1?} dB at -100, 0, 100 %");
    assert!(all[0].1.abs() < 0.1 && all[2].0.abs() < 0.1 && all[0].0 < -8.0 && all[2].1 < -8.0 && (all[1].0 - all[1].1).abs() < 0.6);
}

/// Hiss in the sidechain must not make the sound twitter: bins that move by chance raise the
/// kurtosis of its short-time power. 1 is none.
#[test]
fn no_musical_noise() {
    let (x, key) = (noise(3, 8.0, -24.0), noise(8, 8.0, -24.0));
    let before = bins(&x[48_000..]).1;
    let mean = |k: &[f64]| k[60..1400].iter().sum::<f64>();
    let ratio = |v: &[(&str, f32)]| mean(&bins(&rig(v).run(&x, &x, Some((&key, &key)), &[]).0[48_000..]).1) / mean(&before);
    let (plain, middle, wild) = (ratio(&[]), ratio(&[("depth", 24.0), ("threshold", -8.0)]), ratio(&[("depth", 24.0), ("threshold", -8.0), ("precision", 1.0), ("release", 10.0), ("attack", 1.0)]));
    println!(" - assert: kurtosis ratio {plain:.2} at the defaults, {middle:.2} deep with the threshold inside the hiss, {wild:.2} with everything fast and fine");
    assert!(plain < 1.1 && middle < 1.5);
}

#[test]
fn taken_plus_result_is_the_input() {
    let (l, r) = music(SR, 1.5, 5);
    let (a, b) = music(SR, 1.5, 9);
    let go = |listen: f32| rig(&[("listen", listen), ("depth", 18.0)]).run(&l, &r, Some((&a, &b)), &[]).0;
    let (result, taken) = (go(0.0), go(1.0));
    let e = (2048..l.len()).fold(0.0f32, |e, i| e.max((result[i] + taken[i] - l[i - 2048]).abs()));
    println!(" - assert: residue {:.0} dBFS, taken {:.0} dBFS RMS", db(e), db(rms(&taken)));
    assert!(db(e) < -110.0 && db(rms(&taken)) > -40.0);
}

/// Processor time of this thread with a sidechain, which the standard battery does not feed.
#[test]
fn processor_time() {
    let cpu = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
    let (l, r) = music(SR, 3.0, 4);
    let mut g = rig(&[]);
    let Some(t) = cpu() else { return };
    g.run(&l, &r, Some((&r, &l)), &[]);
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
    let (left, top, w, tall) = (r.left() + 30.0, r.top() + 26.0, r.width() - 30.0, r.height() - 43.0);
    let at = |hz: f32, db: f32| pos2(left + (hz / 20.0).log10() / 3.0 * w, top + (-14.0 - db) / 66.0 * tall);
    let end = pos2(left + w - 7.0, at(20.0, -32.0).y);
    h.drag(end, at(4000.0, -32.0), Default::default());
    let mid = (4000.0f32 * 20.0).sqrt();
    h.drag(at(mid, -32.0), at(mid, -45.0), Default::default());
    println!(" - assert: dropped at 4000 Hz, -45 dB: {:.0} Hz, {:.1} dB", get("high"), get("threshold"));
    assert!((get("high") - 4000.0).abs() < 50.0 && (get("threshold") + 45.0).abs() < 0.3);
}

/// More views, only when asked for: `CT_SCREENSHOTS=dir`.
#[test]
fn extra_pictures() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        screenshot(&PLUGIN, None, true, "berth_d.png");
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), k % 2 == 0, &format!("berth_{k}.png"));
        }
    }
}
