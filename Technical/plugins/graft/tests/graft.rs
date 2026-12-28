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

/// Levels in bands `width` octaves wide around the given frequencies, from long averages.
fn bands_db(x: &[f32], at: &[f32], width: f32) -> Vec<f32> {
    at.iter()
        .map(|hz| {
            let (mut p, mut count) = (0.0, 0);
            let points = if width < 0.2 { 2 } else { 7 };
            for part in x.chunks(4096).filter(|c| c.len() == 4096).take(24) {
                for k in 0..points {
                    p += tone(part, (*hz * (width * (k as f32 / (points - 1) as f32 - 0.5)).exp2()) as f64).powi(2);
                    count += 1;
                }
            }
            10.0 * (p / count as f32).max(1e-20).log10()
        })
        .collect()
}
fn noise(secs: f32, seed: u64) -> Vec<f32> {
    let mut rng = Rng(seed);
    (0..(secs * SR) as usize).map(|_| 0.25 * rng.bipolar()).collect()
}
fn pink(secs: f32) -> Vec<f32> {
    let mut n = ct_dsp::util::Noise::new(4);
    (0..(secs * SR) as usize).map(|_| 0.2 * n.pink()).collect()
}
const HZ: [f32; 14] = [90.0, 130.0, 200.0, 300.0, 450.0, 650.0, 950.0, 1400.0, 2000.0, 3000.0, 4300.0, 6200.0, 9000.0, 12_000.0];

/// With Morph at 0 the bank only passes the carrier on, and must not colour it.
#[test]
fn bank_is_flat() {
    for bands in [8.0, 24.0, 40.0] {
        let mut r = rig(&[("bands", bands), ("morph", 0.0), ("noise", 0.0), ("contrast", 0.0)]);
        // A voice as loud as the carrier, so the level match has settled when we measure.
        let n = noise(3.0, 9);
        r.run(&n, &n, Some((&n, &n)), &[]);
        let mut x = vec![0.0; 72_000];
        x[48_000] = 0.5;
        let (y, _) = r.run(&x, &x, Some((&x, &x)), &[]);
        let y = &y[48_000..];
        let d: Vec<f32> = (0..90)
            .map(|k| {
                let w = std::f64::consts::TAU * 75.0 * 160f64.powf(k as f64 / 89.0) / SR as f64;
                let (mut c, mut s) = (0.0f64, 0.0f64);
                for (i, v) in y.iter().enumerate() {
                    c += *v as f64 * (w * i as f64).cos();
                    s += *v as f64 * (w * i as f64).sin();
                }
                db((c * c + s * s).sqrt() as f32 / 0.5)
            })
            .collect();
        let mean = d.iter().sum::<f32>() / 90.0;
        let (lo, hi) = d.iter().fold((99.0f32, -99.0f32), |(a, b), v| (a.min(v - mean), b.max(v - mean)));
        println!("{bands} bands: level {mean:+.1} dB, 75 Hz to 12 kHz within {lo:+.1} and {hi:+.1} dB");
        assert!(lo > -2.0 && hi < 2.0 && mean.abs() < 2.5);
    }
}

/// Pink voice, white carrier: the result must be pink.
#[test]
fn takes_over_the_spectrum() {
    let (v, c) = (pink(3.0), noise(3.0, 77));
    for (bands, morph) in [(24.0, 1.0), (40.0, 1.0), (24.0, 0.5)] {
        let (y, _) = rig(&[("bands", bands), ("morph", morph), ("noise", 0.0), ("contrast", 0.0)]).run(&v, &v, Some((&c, &c)), &[]);
        let (a, b, t) = (bands_db(&y[24_000..], &HZ, 0.3), bands_db(&v[24_000..], &HZ, 0.3), bands_db(&c[24_000..], &HZ, 0.3));
        let off: Vec<f32> = (0..HZ.len()).map(|k| a[k] - (morph * b[k] + (1.0 - morph) * t[k])).collect();
        let mean = off.iter().sum::<f32>() / off.len() as f32;
        let worst = off.iter().fold(0.0f32, |m, o| m.max((o - mean).abs()));
        println!("{bands} bands, morph {morph}: within {worst:.1} dB of the wanted spectrum at 14 frequencies, level {mean:+.1} dB");
        assert!(worst < 2.0);
    }
}

#[test]
fn formant_moves_the_peaks() {
    // A voice with a single broad peak at 1 kHz.
    let mut f = ct_dsp::filter::Svf::new();
    f.prepare(SR);
    f.set(ct_dsp::filter::SvfMode::Bandpass, 1000.0, 4.0, 0.0);
    let v: Vec<f32> = noise(2.0, 5).iter().map(|x| f.tick(*x)).collect();
    let c = noise(2.0, 6);
    let grid: Vec<f32> = (0..49).map(|k| 250.0 * (k as f32 / 12.0).exp2()).collect();
    for st in [-12.0f32, -5.0, 0.0, 4.0, 12.0] {
        let (y, _) = rig(&[("formant", st), ("bands", 32.0), ("noise", 0.0), ("contrast", 0.0)]).run(&v, &v, Some((&c, &c)), &[]);
        let l = bands_db(&y[24_000..], &grid, 0.1);
        let (mut a, mut b) = (0.0, 0.0);
        for (hz, l) in grid.iter().zip(&l) {
            let p = 10f32.powf(l / 10.0);
            a += p * hz.log2();
            b += p;
        }
        let got = 12.0 * (a / b - 1000f32.log2());
        println!("formant {st:+}: peak moved by {got:+.1} st");
        assert!((got - st).abs() < 1.0);
    }
}

#[test]
fn silence_stays_silent_and_mix_zero_is_the_input() {
    let (s, t) = music(SR, 2.0, 9);
    let zero = vec![0.0; s.len()];
    let (y, _) = rig(&[]).run(&zero, &zero, Some((&s, &t)), &[]);
    println!("silent voice, loud carrier: {:.0} dBFS", db(peak(&y)));
    assert!(db(peak(&y)) < -90.0);
    let mut late = speech(2.0);
    late[48_000..].fill(0.0);
    let (y, _) = rig(&[]).run(&late, &late, Some((&s, &t)), &[]);
    println!("half a second after the voice stops: {:.0} dBFS", db(peak(&y[72_000..])));
    assert!(db(peak(&y[72_000..])) < -90.0);
    let (x, z) = music(SR, 2.0, 3);
    let (a, b) = rig(&[("mix", 0.0)]).run(&x, &z, Some((&s, &t)), &[]);
    println!("mix 0: residual {:.0} dBFS", db(worst(&a, &x).max(worst(&b, &z))));
    assert!(db(worst(&a, &x).max(worst(&b, &z))) < -120.0);
}

#[test]
fn works_without_a_sidechain_and_keeps_its_level() {
    let x = speech(4.0);
    let quiet: Vec<f32> = x.iter().map(|x| 0.1 * x).collect();
    let (s, t) = music(SR, 4.0, 9);
    for (name, v) in [("sidechain", 0.0), ("follow", 1.0), ("chord", 2.0), ("noise", 3.0), ("itself", 4.0)] {
        let side = (v == 0.0).then_some((&s[..], &t[..]));
        let (y, _) = rig(&[("carrier", v)]).run(&x, &x, side, &[]);
        let (z, _) = rig(&[("carrier", v)]).run(&quiet, &quiet, side, &[]);
        let (a, b) = (db(rms(&y) / rms(&x)), db(rms(&z) / rms(&quiet)));
        println!("{name}: level {a:+.1} dB against the input, {b:+.1} dB when 20 dB quieter");
        assert!(a.abs() < 3.0 && b.abs() < 3.0);
    }
    let (a, _) = rig(&[]).run(&x, &x, None, &[]);
    let (b, _) = rig(&[("carrier", 1.0)]).run(&x, &x, None, &[]);
    assert!(worst(&a, &b) == 0.0, "an empty sidechain must fall back to Follow");
}

#[test]
fn freeze_on_open_waits_for_sound_then_holds_it() {
    let mut voice = sine(440.0, 0.25, SR, 1.0);
    voice[..9600].fill(0.0);
    voice[24_000..].fill(0.0);
    let carrier = sine(440.0, 0.25, SR, 1.0);
    let mut r = rig(&[("freeze", 1.0), ("morph", 1.0), ("noise", 0.0)]);
    for block in [37, 256] {
        r.engine.reset();
        r.block = block;
        let y = r.run(&voice, &voice, Some((&carrier, &carrier)), &[]).0;
        assert!(peak(&y[..9600]) < 1e-5);
        assert!(rms(&y[16_000..24_000]) > 0.02);
        assert!(rms(&y[40_000..]) > 0.02, "empty freeze after reset, block {block}");
        r.shared.store_plain(r.shared.index_of("freeze").unwrap(), 0.0);
        let z = vec![0.0; voice.len()];
        let y = r.run(&z, &z, Some((&carrier, &carrier)), &[]).0;
        assert!(peak(&y[40_000..]) < 1e-5);
        r.set(&[("freeze", 1.0)]);
    }
}

#[test]
fn itself_keeps_stereo_including_opposite_polarity() {
    let x = sine(330.0, 0.2, SR, 0.6);
    let inv: Vec<_> = x.iter().map(|v| -v).collect();
    let z = vec![0.0; x.len()];
    for (other, swap) in [(&inv, false), (&z, false), (&z, true)] {
        let mut r = rig(&[("carrier", 4.0), ("morph", 1.0), ("noise", 0.0), ("input_is", swap as u8 as f32)]);
        let (a, b) = if swap { r.run(&z, &z, Some((&x, other)), &[]) } else { r.run(&x, other, None, &[]) };
        assert!(rms(&a[12_000..]) > 0.04);
        let err = if other == &inv { a.iter().zip(b).fold(0.0f32, |m, (l, r)| m.max((l + r).abs())) } else { peak(&b) };
        assert!(err < 1e-5, "carrier leaked across channels: {err}");
    }
}

#[test]
fn peaks_are_bounded_even_with_parallel_carriers() {
    let x = sine(440.0, 0.98, SR, 0.6);
    let y: Vec<_> = x.iter().map(|v| 0.5 * v).collect();
    let mut r = rig(&[("carrier", 4.0), ("mix", 0.5), ("noise", 0.0), ("contrast", 1.0)]);
    let (a, b) = r.run(&x, &y, None, &[]);
    let top = peak(&a);
    assert!((0.7..=0.99).contains(&top), "peak {top}");
    assert!(a.iter().zip(b).all(|(l, r)| (l * 0.5 - r).abs() < 1e-5));
}

/// Follow must play the notes sung, on the semitone.
#[test]
fn follow_plays_the_melody() {
    let tune = [48.0, 52.0, 55.0, 60.0];
    let x = sing(|t| tune[((t / 0.6) as usize).min(3)] + 0.3, [600.0, 1100.0, 2500.0], 2.4);
    let (y, _) = rig(&[("carrier", 1.0), ("chord", 0.0), ("detune", 0.0)]).run(&x, &x, None, &[]);
    for (k, n) in tune.iter().enumerate() {
        let part = &y[k * 28_800 + 9600..(k + 1) * 28_800 - 2400];
        let level = |cents: f32| (1..=5).map(|h| tone(part, hz(n + cents / 100.0) * h as f64).powi(2)).sum::<f32>();
        let best: i32 = (-60..=60).max_by(|a, b| level(*a as f32).total_cmp(&level(*b as f32))).unwrap();
        println!("sung {:.1}, played {n} {best:+} cents", n + 0.3);
        assert!(best.abs() <= 3);
    }
}

/// A steady vowel on a sine: whatever is not the sine is envelope ripple.
#[test]
fn little_buzz_and_no_clicks() {
    let v = sing(|_| 45.0, [600.0, 1100.0, 2500.0], 2.0);
    let c = sine(1000.0, 0.3, SR, 2.0);
    for (attack, release) in [(3.0, 45.0), (0.5, 5.0)] {
        let (y, _) = rig(&[("attack", attack), ("release", release), ("noise", 0.0)]).run(&v, &v, Some((&c, &c)), &[]);
        let y = &y[48_000..];
        let a = tone(y, 1000.0);
        let side = (1..=3).map(|k| tone(y, 1000.0 + 110.0 * k as f64).max(tone(y, 1000.0 - 110.0 * k as f64))).fold(0.0, f32::max);
        println!("attack {attack} ms, release {release} ms: buzz {:.0} dB below the tone", db(a / side));
    }
    // Turning everything while a tone runs.
    let mut rng = Rng(3);
    let mut r = rig(&[("noise", 0.0)]);
    let x = sine(220.0, 0.3, SR, 4.0);
    let mut y = vec![];
    let moves: [(&str, &[f32]); 6] = [("formant", &[-5.0, 0.0, 3.0]), ("morph", &[0.5, 0.9, 1.0]), ("contrast", &[0.0, 0.4]), ("freeze", &[0.0, 1.0]), ("release", &[20.0, 200.0]), ("mix", &[0.4, 1.0])];
    for part in x.chunks(4800) {
        let (id, v) = moves[(rng.next_f32() * 5.99) as usize];
        let to = v[(rng.next_f32() * (v.len() as f32 - 0.01)) as usize];
        r.set(&[(id, to)]);
        y.extend(r.run(part, part, Some((part, part)), &[]).0);
    }
    let mut f = [ct_dsp::filter::Svf::new(), ct_dsp::filter::Svf::new()];
    f.iter_mut().for_each(|f| {
        f.prepare(SR);
        f.set(ct_dsp::filter::SvfMode::Highpass, 6000.0, 0.707, 0.0);
    });
    let high: Vec<f32> = y.iter().map(|x| f.iter_mut().fold(*x, |x, f| f.tick(x)).abs()).collect();
    let hiss = peak(&high[4800..]) / 0.3;
    println!("random changes: {:.0} dB above 6 kHz", db(hiss));
    assert!(db(hiss) < -38.0);
}
