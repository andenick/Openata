use ct_sway::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in PLUGIN.def.presets {
            screenshot(&PLUGIN, Some(p.name), true, &format!("sway_{}.png", p.name.replace(' ', "_")));
        }
    }
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("keep_below", 20.0), ("grit", 0.0)]).set(v);
    r
}
const VOICES: [&str; 4] = ["Chorus", "Ensemble", "Space", "Flanger"];

#[test]
fn nulls_at_mix_zero() {
    let (l, r) = music(SR, 1.0, 4);
    for (k, name) in VOICES.iter().enumerate() {
        let mut rig = rig(&[("voice", k as f32), ("mix", 0.0), ("keep_below", 120.0), ("feedback", 0.7), ("width", 1.0)]);
        let late = rig.engine.latency();
        let out = rig.run(&l, &r, None, &[]);
        let e = out.0[late..].iter().zip(&l).chain(out.1[late..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
        println!("{name}: latency {late}, null error {e:.1e}");
        assert!(e < 1e-6 && late == if k == 3 { 240 } else { 0 });
    }
}

/// The chain must be as late as the knob says and as dark as Tone says.
#[test]
fn chips_keep_time_and_tone() {
    for (ms, tone) in [(2.0f32, 5400.0f32), (6.3, 3000.0), (15.0, 9000.0)] {
        let set = [("delay", ms), ("tone", tone), ("depth", 0.0), ("mix", 1.0)];
        // Phase of a low tone gives the delay; the filters add their own fraction of a millisecond.
        let gain = |hz: f32| {
            let n = 48_000;
            let y = rig(&set).mono(&sine(hz, 0.1, SR, 1.0));
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, v) in y.iter().enumerate().skip(n / 2) {
                let p = std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64;
                re += *v as f64 * p.sin();
                im += *v as f64 * p.cos();
            }
            let k = 2.0 / (n as f64 / 2.0) / 0.1;
            ((re * re + im * im).sqrt() * k, im.atan2(re))
        };
        let (low, phase) = gain(20.0);
        let late = -phase / (std::f64::consts::TAU * 20.0) * 1000.0;
        let own = 0.1147 * 5400.0 / tone as f64; // group delay of the two filters at 20 Hz, from their poles
        let corner = 20.0 * (gain(tone).0 / low).log10();
        println!("set {ms} ms: {late:.3} ms ({:+.3} beyond the filters); {corner:.2} dB at {tone} Hz", late - ms as f64 - own);
        assert!((late - ms as f64 - own).abs() < 0.05);
        assert!((corner + 3.0).abs() < 0.8);
    }
}

/// The published wobble against the pitch actually heard.
#[test]
fn wobble_meter_is_true() {
    let x = sine(1000.0, 0.3, SR, 3.0);
    let mut r = rig(&[("mix", 1.0), ("width", 0.0), ("rate", 1.0), ("depth", 0.8), ("tone", 9000.0)]);
    let y = r.mono(&x);
    // Pitch from the time between rising zero crossings, averaged over ten periods.
    let z: Vec<f64> = (24_001..y.len()).filter(|&i| y[i - 1] < 0.0 && y[i] >= 0.0).map(|i| i as f64 - (y[i] / (y[i] - y[i - 1])) as f64).collect();
    let heard = z.windows(11).map(|w| (1200.0 * (480.0 / (w[10] - w[0])).log2()).abs()).fold(0.0, f64::max);
    let shown = r.shared.viz.get(1);
    println!("heard {heard:.1} cents, shown {shown:.1}");
    assert!((heard as f32 - shown).abs() < 0.12 * shown);
}

/// Inverted copy, both sides alike: at the crossing the sound must vanish.
#[test]
fn flanger_passes_through_zero() {
    let (l, _) = music(SR, 4.0, 4);
    let y = rig(&[("voice", 3.0), ("flip", 1.0), ("width", 0.0), ("rate", 0.5), ("depth", 0.75), ("delay", 3.0)]).mono(&l);
    let level = |k: usize| db(rms(&y[k * 48..(k + 5) * 48])) - db(rms(&l[k * 48 - 240..(k + 5) * 48 - 240]));
    let deepest = (100..3900).map(level).fold(0.0, f32::min);
    println!("deepest point of the sweep {deepest:.0} dB");
    assert!(deepest < -35.0);
}

/// Published mono loss against the same sum done here, for every voice at its widest.
#[test]
fn mono_loss_is_published() {
    let (l, r) = music(SR, 4.0, 4);
    for (k, name) in VOICES.iter().enumerate() {
        let mut rig = rig(&[("voice", k as f32), ("depth", 0.7), ("mix", 0.5)]);
        let (mut shown, mut power) = (0.0, [0.0f64; 4]);
        for b in 0..40 {
            let s = b * 4800..(b + 1) * 4800;
            let out = rig.run(&l[s.clone()], &r[s.clone()], None, &[]);
            if b >= 10 {
                shown += rig.shared.viz.get(2) / 30.0;
                for i in 0..4800 {
                    let (a, b, c, d) = (l[s.start + i] as f64, r[s.start + i] as f64, out.0[i] as f64, out.1[i] as f64);
                    for (p, v) in power.iter_mut().zip([(a + b).powi(2) / 4.0, (a * a + b * b) / 2.0, (c + d).powi(2) / 4.0, (c * c + d * d) / 2.0]) {
                        *p += v;
                    }
                }
            }
        }
        let true_loss = 10.0 * (power[2] / power[3] / (power[0] / power[1])).log10();
        println!("{name}: loses {:.1} dB in mono, meter says {:.1}", -true_loss, -shown);
        assert!((true_loss as f32 - shown).abs() < 0.8 && true_loss > -3.5);
    }
}

/// Space is built so that its copies cancel in mono: what is left must be close to the original.
#[test]
fn space_folds_down() {
    let (x, _) = music(SR, 3.0, 4);
    let (l, r) = rig(&[("voice", 2.0), ("mix", 0.5), ("keep_below", 200.0)]).run(&x, &x, None, &[]);
    let mono: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    let side: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a - b)).collect();
    let change = db(rms(&mono)) - db(rms(&x));
    println!("mono sum {change:+.1} dB against the input, sides {:.1} dB below it", db(rms(&x)) - db(rms(&side)));
    assert!(change.abs() < 3.0);
}

#[test]
fn bass_stays_still() {
    let range = |keep: f32| {
        let y = rig(&[("keep_below", keep), ("rate", 1.0), ("depth", 1.0), ("delay", 6.0)]).mono(&sine(45.0, 0.3, SR, 3.0));
        let v: Vec<f32> = y[24_000..].chunks(3200).map(|c| db(rms(c))).collect();
        v.iter().fold(-99.0f32, |a, b| a.max(*b)) - v[..v.len() - 1].iter().fold(99.0f32, |a, b| a.min(*b))
    };
    let (off, on) = (range(20.0), range(200.0));
    println!("a 45 Hz note moves {off:.1} dB without Keep below, {on:.1} dB with it at 200 Hz");
    assert!(on < 1.5 && on < 0.6 * off);
}

#[test]
fn changing_voice_and_delay_does_not_click() {
    let x = sine(220.0, 0.3, SR, 1.0);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut r = rig(&[]);
    let mut all = r.mono(&x);
    for k in 1..12 {
        let i = r.shared.index_of("voice").unwrap();
        r.shared.store_plain(i, (k % 4) as f32);
        let i = r.shared.index_of("delay").unwrap();
        r.shared.store_plain(i, 1.0 + (k * 7 % 12) as f32);
        all.extend(r.mono(&x[..12_000]));
    }
    // Joins between blocks of input are at whole periods of the tone.
    let ratio = step(&all) / step(&x);
    println!("largest step {ratio:.1} times the tone's own");
    assert!(ratio < 3.0);
}

#[test]
fn feedback_stays_bounded() {
    let (l, r) = music(SR, 3.0, 4);
    let mut worst = 0.0f32;
    for v in 0..4 {
        for fb in [-0.92, 0.92] {
            let out = rig(&[("voice", v as f32), ("feedback", fb), ("mix", 1.0), ("depth", 0.3), ("rate", 0.05), ("tone", 12_000.0)]).run(&l, &r, None, &[]);
            worst = worst.max(peak(&out.0)).max(peak(&out.1));
        }
    }
    println!("loudest peak at 92 % feedback {:+.1} dBFS from -6", db(worst));
    assert!(worst < 1.5);
}

/// Summed to mono, no frequency may stay hollow: loudness over whole swings, tone by tone.
#[test]
fn mono_sum_has_no_standing_notch() {
    for voice in [0.0, 1.0, 2.0] {
        let mut worst = (0.0f32, 0.0f32);
        for k in 0..36 {
            let hz = 150.0 * 2f32.powf(k as f32 / 7.0);
            let x = sine(hz, 0.2, SR, 1.1);
            let (l, r) = rig(&[("voice", voice), ("rate", 1.0), ("tone", 12_000.0)]).run(&x, &x, None, &[]);
            let mono: Vec<f32> = l[4800..].iter().zip(&r[4800..]).map(|(a, b)| 0.5 * (a + b)).collect();
            let g = db(rms(&mono)) - db(rms(&x[4800..]));
            if g < worst.0 {
                worst = (g, hz);
            }
        }
        println!("{}: weakest tone in mono {:.1} dB at {:.0} Hz", VOICES[voice as usize], worst.0, worst.1);
        assert!(worst.0 > -12.0);
    }
}

/// Locked to one bar, the same bar must sound the same 200 bars later.
#[test]
fn locked_sweep_repeats() {
    let (l, r) = music(SR, 4.0, 4);
    for voice in 0..4 {
        let at = |beat: f64| {
            let mut rig = rig(&[("voice", voice as f32), ("beat", 18.0)]);
            rig.transport.playing = true;
            rig.transport.beat = beat;
            rig.run(&l, &r, None, &[]).0
        };
        let (a, b) = (at(0.0), at(800.0));
        let e: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
        let d = db(rms(&e)) - db(rms(&a));
        println!("{}: bar 1 against bar 201 {d:.0} dB", VOICES[voice]);
        assert!(d < -60.0);
    }
}

/// Loudest partial that is neither the tone nor one of its harmonics, below 16 kHz.
#[test]
fn grit_alias_floor() {
    for (hz, tone) in [(997.3, 7500.0), (3011.7, 7500.0), (5037.9, 12_000.0)] {
        for grit in [0.0, 0.15, 1.0] {
            let y = rig(&[("mix", 1.0), ("depth", 0.0), ("grit", grit), ("tone", tone)]).mono(&sine(hz, 0.5, SR, 2.0));
            let floor = ct_dsp::measure::alias_floor_db(&y[30_464..], hz, SR, 16_000.0);
            println!("{hz} Hz, Tone {tone}, Grit {grit}: {floor:.0} dB");
            assert!(floor < -58.0);
        }
    }
}
