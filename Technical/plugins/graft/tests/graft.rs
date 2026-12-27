use ct_graft::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

fn rig(values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(values);
    r
}
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}
/// Hann-windowed amplitude at `hz`.
fn tone(x: &[f32], hz: f64) -> f32 {
    let n = x.len() as f64;
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz * i as f64 / SR as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}
fn hz(note: f32) -> f64 {
    440.0 * ((note as f64 - 69.0) / 12.0).exp2()
}
/// A sung vowel: pulses through three resonances. `pitch` gives a MIDI note for every second.
fn sing(pitch: impl Fn(f32) -> f32, formants: [f32; 3], secs: f32) -> Vec<f32> {
    let mut f = formants.map(|_| [0.0f64; 2]);
    let mut phase = 0.0f64;
    let n = (secs * SR) as usize;
    let mut y = vec![];
    for i in 0..n {
        let inc = hz(pitch(i as f32 / SR)) / SR as f64;
        phase += inc;
        // Band-limited pulse train: a polynomial-corrected saw, leaking.
        phase -= phase.floor();
        let mut saw = 1.0 - 2.0 * phase;
        if phase < inc {
            let t = phase / inc;
            saw += t + t - t * t - 1.0;
        } else if phase > 1.0 - inc {
            let t = (phase - 1.0) / inc;
            saw += t * t + t + t + 1.0;
        }
        let mut out = 0.0;
        for (k, s) in f.iter_mut().enumerate() {
            let (w, bw) = (std::f64::consts::TAU * formants[k] as f64 / SR as f64, [70.0, 90.0, 130.0][k]);
            let r = (-std::f64::consts::PI * bw / SR as f64).exp();
            let v = saw * (1.0 - r) + 2.0 * r * w.cos() * s[0] - r * r * s[1];
            *s = [v, s[0]];
            out += v * [1.0, 0.7, 0.35][k];
        }
        y.push(out as f32);
    }
    let p = peak(&y);
    y.iter().map(|v| v * 0.5 / p).collect()
}
#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

const VOWEL: [f32; 3] = [600.0, 1100.0, 2500.0];

/// Processor time spent by this thread, in seconds; other programs do not count.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 1e-9
}

/// Speech-like: a gliding vowel, hisses between the words.
fn speech(secs: f32) -> Vec<f32> {
    let mut rng = Rng(5);
    let mut f = ct_dsp::filter::Svf::new();
    f.prepare(SR);
    f.set(ct_dsp::filter::SvfMode::Highpass, 5000.0, 0.7, 0.0);
    let a = sing(|t| 48.0 + 3.0 * (t * 2.0).sin(), [650.0, 1150.0, 2500.0], secs);
    let b = sing(|t| 48.0 + 3.0 * (t * 2.0).sin(), [320.0, 2200.0, 2900.0], secs);
    (0..a.len())
        .map(|i| {
            let t = i as f32 / SR * 2.5;
            let word = ((0.7 - t.fract()) * 12.0).clamp(0.0, 1.0) * (t.fract() * 20.0).min(1.0);
            let hiss = f.tick(rng.bipolar()) * 0.15 * ((t.fract() - 0.72) * 30.0).clamp(0.0, 1.0) * ((0.98 - t.fract()) * 30.0).clamp(0.0, 1.0);
            word * if t as usize % 2 == 0 { a[i] } else { b[i] } + hiss
        })
        .collect()
}

/// The states a user will see besides the two standard ones, written when CT_SHOTS is set.
#[test]
fn extra_views() {
    if std::env::var_os("CT_SHOTS").is_none() {
        return;
    }
    let x = speech(2.05);
    let (sl, sr) = music(SR, 2.05, 9);
    let t = cpu();
    rig(&[]).run(&x, &x, Some((&sl, &sr)), &[]);
    println!("processor time {:.1} % with 24 bands", (cpu() - t) * 100.0 / 2.05);
    let t = cpu();
    rig(&[("bands", 40.0), ("carrier", 2.0), ("chord", 4.0)]).run(&x, &x, None, &[]);
    println!("processor time {:.1} % with 40 bands and four notes", (cpu() - t) * 100.0 / 2.05);
    for (k, p) in [None].into_iter().chain(PLUGIN.def.presets.iter().map(Some)).enumerate() {
        let mut r = rig(&[]);
        if let Some(p) = p {
            r.preset(p.name);
            r.shared.with_history(|h| h.preset = Some(p.name.to_string()));
        }
        let end = if k % 2 == 0 { x.len() } else { 90_000 };
        r.run(&x[..end], &x[..end], if [6, 7].contains(&k) { Some((&sl[..end], &sr[..end])) } else { None }, &[]);
        let mut h = ct_ui::Headless::new(&PLUGIN, r.shared.clone(), true, 2.0);
        (0..6).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("graft_x{k}.png"))).unwrap();
    }
}

/// The bank with all gains at one must not colour the carrier much.
#[test]
fn bank_is_flat() {
    for bands in [8.0, 16.0, 24.0, 40.0] {
        let (mut lo, mut hi, mut sum) = (99.0f32, -99.0f32, vec![]);
        let mut r = rig(&[("bands", bands), ("morph", 0.0), ("noise", 0.0), ("carrier", 0.0)]);
        r.run(&vec![0.0; 9600], &vec![0.0; 9600], Some((&vec![0.1; 9600], &vec![0.1; 9600])), &[]);
        r.run(&vec![0.0; 48000], &vec![0.0; 48000], Some((&vec![0.0; 48000], &vec![0.0; 48000])), &[]);
        let quiet: Vec<f32> = sine(1000.0, 0.0, SR, 0.5).iter().enumerate().map(|(i, _)| if i == 100 { 0.5 } else { 0.0 }).collect();
        let (y, _) = r.run(&vec![0.0; quiet.len()], &vec![0.0; quiet.len()], Some((&quiet, &quiet)), &[]);
        for k in 0..120 {
            let hz = 60.0 * 250f64.powf(k as f64 / 119.0);
            let (mut c, mut s) = (0.0f64, 0.0f64);
            for (i, v) in y.iter().enumerate() {
                let p = std::f64::consts::TAU * hz * i as f64 / SR as f64;
                c += *v as f64 * p.cos();
                s += *v as f64 * p.sin();
            }
            let d = db((c * c + s * s).sqrt() as f32 / 0.5);
            (lo, hi) = (lo.min(d), hi.max(d));
            sum.push(d);
        }
        println!("{bands} bands: sum between {lo:+.1} and {hi:+.1} dB, mean {:+.1}", sum.iter().sum::<f32>() / 120.0);
    }
}

#[test]
fn standard_numbers() {
    // V2: no voice, no sound.
    let (s, t) = music(SR, 2.0, 9);
    let zero = vec![0.0; s.len()];
    let (y, _) = rig(&[("morph", 1.0)]).run(&zero, &zero, Some((&s, &t)), &[]);
    println!("silent voice, loud carrier: {:.0} dBFS", db(peak(&y[4800..])));
    let (x, z) = music(SR, 2.0, 3);
    let (a, b) = rig(&[("mix", 0.0)]).run(&x, &z, Some((&s, &t)), &[]);
    println!("mix 0: residual {:.0} dBFS", db(worst(&a, &x).max(worst(&b, &z))));
    let x = speech(4.0);
    for (name, v) in [("follow", 1.0), ("chord", 2.0), ("noise", 3.0), ("itself", 4.0)] {
        let (y, _) = rig(&[("carrier", v)]).run(&x, &x, None, &[]);
        println!("{name}: level {:+.1} dB against the input", db(rms(&y) / rms(&x)));
    }
}
