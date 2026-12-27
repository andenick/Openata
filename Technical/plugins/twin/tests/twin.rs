use ct_dsp::measure;
use ct_test::*;
use ct_twin::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in PLUGIN.def.presets {
            screenshot(&PLUGIN, Some(p.name), true, &format!("twin_{}.png", p.name.replace(' ', "_")));
        }
    }
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("keep_below", 20.0), ("drift", 0.0), ("tone", 18_000.0)]).set(v);
    r
}
fn mono(o: &(Vec<f32>, Vec<f32>)) -> Vec<f32> {
    o.0.iter().zip(&o.1).map(|(a, b)| 0.5 * (a + b)).collect()
}

#[test]
fn nulls_at_mix_zero() {
    let (l, r) = music(SR, 1.0, 4);
    let out = rig(&[("mix", 0.0), ("voices", 8.0), ("keep_below", 200.0)]).run(&l, &r, None, &[]);
    let e = out.0.iter().zip(&l).chain(out.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("null error {e:.1e}");
    assert!(e < 1e-6);
}

/// Pitch of the two copies, measured on their own.
#[test]
fn copies_are_in_the_promised_tune() {
    let x = sine(1000.0, 0.3, SR, 4.0);
    for want in [5.0f32, 12.0, 40.0] {
        let out = rig(&[("mix", 1.0), ("detune", want)]).run(&x, &x, None, &[]);
        let heard = |y: &[f32]| {
            let z: Vec<f64> = (48_001..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f64 - (y[i] / (y[i] - y[i - 1])) as f64).collect();
            1200.0 * (48.0 * (z.len() - 1) as f64 / (z[z.len() - 1] - z[0])).log2()
        };
        let (a, b) = (heard(&out.0), heard(&out.1));
        println!("Detune {want}: left {a:+.2}, right {b:+.2} cents");
        assert!((a as f32 - want).abs() < 0.3 && (b as f32 + 0.93 * want).abs() < 0.3);
    }
}

#[test]
fn copies_are_as_late_as_promised() {
    let mut x = vec![0.0; 9600];
    x[100] = 0.5;
    for ms in [10.0f32, 16.0, 37.0, 60.0] {
        let out = rig(&[("mix", 1.0), ("detune", 0.0), ("delay", ms)]).run(&x, &x, None, &[]);
        let at = |y: &[f32]| ((0..y.len()).max_by(|a, b| y[*a].abs().total_cmp(&y[*b].abs())).unwrap() - 100) as f32 / 48.0;
        println!("Delay {ms}: left {:.2}, right {:.2} ms", at(&out.0), at(&out.1));
        assert!((at(&out.0) - ms).abs() < 0.2 && (at(&out.1) - 1.11 * ms).abs() < 0.2);
    }
}

/// The warble a splicing shifter adds: level steadiness and stray partials on a chord.
#[test]
fn chords_stay_clean() {
    let mut x = vec![0.0; 192_000];
    for f in [220.0, 277.2, 329.6] {
        x.iter_mut().zip(sine(f, 0.12, SR, 4.0)).for_each(|(a, b)| *a += b);
    }
    for detune in [9.0, 20.0, 40.0] {
        let out = rig(&[("mix", 1.0), ("detune", detune)]).run(&x, &x, None, &[]);
        let level = |y: &[f32]| y[24_000..].chunks_exact(9600).map(|c| db(rms(c))).collect::<Vec<f32>>();
        let (a, b) = (level(&out.0), level(&x));
        let worst = a.iter().zip(&b).fold(0.0f32, |m, (p, q)| m.max((p - q - (a[0] - b[0])).abs()));
        println!("chord at {detune} cents: level moves {worst:.1} dB");
        assert!(worst < 3.0);
    }
}

#[test]
fn mono_loss_is_published() {
    let (l, r) = music(SR, 4.0, 4);
    for (name, set) in [("two copies", [("voices", 2.0), ("mono_proof", 0.0)]), ("eight copies", [("voices", 8.0), ("mono_proof", 0.0)]), ("mono proof", [("voices", 4.0), ("mono_proof", 1.0)])] {
        let mut rig = rig(&set);
        let (mut shown, mut power) = (0.0, [0.0f64; 4]);
        for b in 0..40 {
            let s = b * 4800..(b + 1) * 4800;
            let out = rig.run(&l[s.clone()], &r[s.clone()], None, &[]);
            if b >= 10 {
                shown += rig.shared.viz.get(16) / 30.0;
                for i in 0..4800 {
                    let (a, b, c, d) = (l[s.start + i] as f64, r[s.start + i] as f64, out.0[i] as f64, out.1[i] as f64);
                    for (p, v) in power.iter_mut().zip([(a + b).powi(2) / 4.0, (a * a + b * b) / 2.0, (c + d).powi(2) / 4.0, (c * c + d * d) / 2.0]) {
                        *p += v;
                    }
                }
            }
        }
        let loss = -10.0 * (power[2] / power[3] / (power[0] / power[1])).log10() as f32;
        println!("{name}: loses {loss:.1} dB in mono, meter says {:.1}", -shown);
        assert!((loss + shown).abs() < 0.8 && loss < 3.5);
    }
}

/// With Mono proof on, the mono sum is the original at one steady gain and nothing else.
#[test]
fn mono_proof_is_exact() {
    let (l, r) = music(SR, 2.0, 4);
    let x = mono(&(l.clone(), r.clone()));
    let y = mono(&rig(&[("mono_proof", 1.0), ("voices", 5.0), ("detune", 20.0), ("drift", 1.0), ("mix", 0.5)]).run(&l, &r, None, &[]));
    let gain = x[24_000..].iter().zip(&y[24_000..]).map(|(a, b)| a * b).sum::<f32>() / x[24_000..].iter().map(|a| a * a).sum::<f32>();
    let rest: Vec<f32> = x[24_000..].iter().zip(&y[24_000..]).map(|(a, b)| b - gain * a).collect();
    let d = db(rms(&rest)) - db(rms(&y[24_000..]));
    println!("mono sum is the original at {:.2} dB, everything else {d:.0} dB below", db(gain));
    assert!(d < -90.0);
}

/// Deepest hollow in the mono sum with ordinary placement, over four seconds.
#[test]
fn mono_has_no_deep_hollow() {
    let mut worst = (0.0f32, 0.0f32);
    for k in 0..30 {
        let hz = 200.0 * 2f32.powf(k as f32 / 6.0);
        let x = sine(hz, 0.2, SR, 4.0);
        let y = mono(&Rig::new(&PLUGIN.def, SR).run(&x, &x, None, &[]));
        let g = db(rms(&y[9600..])) - db(rms(&x[9600..]));
        if g < worst.0 {
            worst = (g, hz);
        }
    }
    println!("weakest tone in mono at the defaults {:.1} dB at {:.0} Hz", worst.0, worst.1);
    assert!(worst.0 > -12.0);
}

#[test]
fn level_stays_put() {
    let (l, r) = music(SR, 4.0, 4);
    let level = |set: &[(&str, f32)]| {
        let o = rig(set).run(&l, &r, None, &[]);
        db(rms(&o.0)).max(db(rms(&o.1))) - db(rms(&l)).max(db(rms(&r)))
    };
    let mixes = [0.25, 0.5, 0.75, 1.0].map(|m| level(&[("mix", m)]));
    let voices = [1.0, 2.0, 4.0, 8.0].map(|v| level(&[("voices", v)]));
    println!("level at Mix 25 to 100 % {mixes:.1?} dB, at 1, 2, 4, 8 voices {voices:.1?} dB");
    assert!(mixes.iter().chain(&voices).all(|v| v.abs() < 3.0));
}

#[test]
fn turning_things_does_not_click() {
    let x = sine(220.0, 0.3, SR, 0.5);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut r = rig(&[]);
    let mut all = r.mono(&x);
    for k in 1..16 {
        for (id, v) in [("voices", 1.0 + (k * 5 % 8) as f32), ("delay", 10.0 + (k * 17 % 50) as f32), ("detune", (k * 7 % 40) as f32), ("mono_proof", (k % 2) as f32)] {
            let i = r.shared.index_of(id).unwrap();
            r.shared.store_plain(i, v);
        }
        all.extend(r.mono(&x[..12_000]));
    }
    let ratio = step(&all) / step(&x);
    println!("largest step {ratio:.1} times the tone's own");
    assert!(ratio < 3.0);
}

#[test]
fn copies_add_no_harmonics() {
    let x = sine(3000.0, 0.3, SR, 2.0);
    let y = rig(&[("mix", 1.0), ("detune", 9.0)]).mono(&x);
    let own = measure::goertzel(&y[48_000..], 3000.0 * 2f32.powf(9.0 / 1200.0), SR);
    let second = measure::goertzel(&y[48_000..], 6000.0 * 2f32.powf(9.0 / 1200.0), SR);
    println!("second harmonic {:.0} dB", db(second) - db(own));
    assert!(db(second) - db(own) < -50.0);
}
