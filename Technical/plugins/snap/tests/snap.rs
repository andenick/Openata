use ct_snap::PLUGIN;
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
#[test]
fn bright_snare_stays_close_to_clip_before_output_trim() {
    let mut rng = Rng(91);
    let x: Vec<_> = (0..24_000).map(|i| 0.7 * rng.bipolar() * (-(i % 6000) as f32 / 950.0).exp()).collect();
    for (clip, output) in [(-18.0, 0.0), (-12.0, 3.0), (-6.0, -3.0)] {
        let mut r = rig(&[("clip", clip), ("output", output), ("attack", 12.0)]);
        let y = r.mono(&x);
        let over = db(peak(&y)) - clip - output;
        assert!((-1.0..0.6).contains(&over), "{clip} dB clip, peak {over:+.2} dB over");
    }
}

/// A drum: `hz` tone falling 60 dB in `ms`, every half second.
fn drum(hz: f32, ms: f32, amp: f32, secs: f32) -> Vec<f32> {
    (0..(secs * SR) as usize)
        .map(|i| {
            let t = (i % 24_000) as f32 / SR;
            amp * (std::f32::consts::TAU * hz * t).sin() * (-6.9 * t * 1000.0 / ms).exp()
        })
        .collect()
}
/// Out against in, in dB, between two times after the second hit.
fn change(x: &[f32], y: &[f32], from_ms: f32, to_ms: f32, latency: usize) -> f32 {
    let at = |ms: f32| 24_000 + (ms * SR / 1000.0) as usize;
    let (a, b) = (at(from_ms), at(to_ms));
    db(peak(&y[a + latency..b + latency])) - db(peak(&x[a..b]))
}

#[test]
fn neutral_is_bit_exact() {
    let (l, r) = music(SR, 1.0, 4);
    let mut rig = rig(&[("attack", 0.0), ("sustain", 0.0)]);
    let lat = rig.engine.latency();
    let out = rig.run(&l, &r, None, &[]);
    assert!(out.0[lat..].iter().zip(&l).chain(out.1[lat..].iter().zip(&r)).all(|(a, b)| a == b), "neutral settings changed the signal");
    // Mix 0 must also null while the shaper works hard, with look-ahead on.
    let mut rig = self::rig(&[("attack", 18.0), ("sustain", -18.0), ("clip", -12.0), ("mix", 0.0), ("look_ahead", 0.0)]);
    let lat = rig.engine.latency();
    let out = rig.run(&l, &r, None, &[]);
    assert!(out.0[lat..].iter().zip(&l).all(|(a, b)| a == b), "mix 0 does not null");
}

#[test]
fn attack_and_tail_reach_the_printed_level() {
    let x = drum(200.0, 300.0, 0.1, 1.0);
    for (a, want) in [(12.0, 12.0), (6.0, 6.0), (-12.0, -12.0)] {
        let mut r = rig(&[("attack", a), ("sustain", 0.0), ("length", 30.0)]);
        let y = r.mono(&x);
        let got = change(&x, &y, 0.0, 6.0, r.engine.latency());
        println!("Attack {want:+} dB: hit moves {got:+.2} dB, 250 ms later {:+.2} dB", change(&x, &y, 250.0, 300.0, r.engine.latency()));
        assert!((got - want).abs() < 1.5, "attack {want} gave {got}");
        assert!(change(&x, &y, 250.0, 300.0, r.engine.latency()).abs() < 0.5);
    }
    for s in [12.0, -12.0] {
        let mut r = rig(&[("attack", 0.0), ("sustain", s)]);
        let y = r.mono(&x);
        let (hit, late) = (change(&x, &y, 0.0, 6.0, r.engine.latency()), change(&x, &y, 200.0, 260.0, r.engine.latency()));
        println!("Sustain {s:+} dB: hit moves {hit:+.2} dB, tail {late:+.2} dB");
        assert!(hit.abs() < 0.3 && (late - s).abs() < 2.0, "sustain {s}: hit {hit}, tail {late}");
    }
}

#[test]
fn acts_the_same_at_any_level() {
    let gains = [0.9, 0.009].map(|amp| {
        let x = drum(200.0, 300.0, amp, 1.0);
        let mut r = rig(&[("attack", 9.0), ("sustain", -9.0)]);
        // Clip would act on the loud one only.
        let x: Vec<f32> = x.iter().map(|v| v * 0.3).collect();
        let y = r.mono(&x);
        [0.0, 20.0, 60.0, 150.0].map(|t| change(&x, &y, t, t + 6.0, r.engine.latency()))
    });
    let worst = gains[0].iter().zip(&gains[1]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("40 dB quieter: gain differs by at most {worst:.2} dB");
    assert!(worst < 1.5, "{gains:?}");
}

/// A held note is neither hit nor tail: the gain must stand still.
#[test]
fn steady_notes_do_not_ripple() {
    for hz in [41.2, 100.0, 1000.0] {
        let x = sine(hz, 0.2, SR, 2.0);
        let mut r = rig(&[("attack", 18.0), ("sustain", 18.0), ("split", 0.5)]);
        let y = r.mono(&x);
        let w = (3.0 * SR / hz) as usize;
        let p: Vec<f32> = y[48_000..].chunks_exact(w).map(|c| db(peak(c))).collect();
        let (lo, hi) = p.iter().fold((99.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        println!("{hz} Hz at full settings: ripple {:.3} dB, offset {:+.3} dB", hi - lo, hi - db(0.2));
        assert!(hi - lo < 0.3 && (hi - db(0.2)).abs() < 0.3, "{hz} Hz ripples by {} dB", hi - lo);
    }
}

/// The claim: hit and body come apart, and together they are the input.
#[test]
fn hit_and_body_come_apart() {
    let tone = sine(220.0, 0.2, SR, 2.0);
    let mut x = tone.clone();
    // Half-millisecond clicks over a held note.
    for k in 0..4 {
        for i in 0..24 {
            x[24_000 * k + 12_000 + i] += if i % 8 < 4 { 0.5 } else { -0.5 };
        }
    }
    let base = [("attack", 0.0), ("sustain", 0.0), ("split", 1.0), ("length", 5.0)];
    let part = |n: f32| {
        let mut r = rig(&base);
        r.set(&[("listen", n)]);
        let lat = r.engine.latency();
        (r.mono(&x), lat)
    };
    let ((hit, lat), (body, _)) = (part(1.0), part(2.0));
    let err = (0..x.len() - lat).fold(0.0f32, |m, i| m.max((hit[i + lat] + body[i + lat] - x[i]).abs()));
    // Note in the hit path, away from clicks; click in the hit path.
    let leak = db(rms(&hit[60_000 - 9_600..60_000 - 200])) - db(rms(&tone[..9_400]));
    let click = |v: &[f32], o: usize| db(rms(&v[60_000 + o..60_024 + o]));
    let kept = click(&hit, lat) - click(&x, 0);
    println!("hit + body - input: {:.0} dBFS; held note in hit path {leak:.0} dB; click in hit path {kept:+.1} dB", db(err));
    assert!(err < 1e-6 && leak < -40.0 && kept > -3.0, "err {err}, leak {leak}, kept {kept}");
}

/// Kick and hat together: with Band split up, lifting the kick must leave the hat alone.
#[test]
fn band_split_keeps_the_hat_still() {
    let kick = drum(55.0, 250.0, 0.3, 1.0);
    // A steady 9 kHz shimmer stands in for a ride cymbal.
    let ride = sine(9000.0, 0.02, SR, 1.0);
    let x: Vec<f32> = kick.iter().zip(&ride).map(|(a, b)| a + b).collect();
    let moved = |split: f32| {
        let mut r = rig(&[("attack", 12.0), ("sustain", 0.0), ("split", split), ("length", 40.0)]);
        let y = r.mono(&x);
        db(ct_dsp::measure::goertzel(&y[24_000..25_440], 9000.0, SR)) - db(0.02)
    };
    let (joined, apart) = (moved(0.0), moved(1.0));
    println!("ride moves {joined:+.1} dB with Band split 0 %, {apart:+.2} dB at 100 %");
    assert!(joined > 6.0 && apart.abs() < 2.0, "{joined} {apart}");
}

#[test]
fn clip_holds_and_stays_clean() {
    let mut r = rig(&[("attack", 0.0), ("sustain", 0.0), ("clip", -12.0)]);
    let y = r.mono(&sine(5003.3, 0.9, SR, 1.0));
    let over = db(peak(&y[4800..])) + 12.0;
    let alias = ct_dsp::measure::alias_floor_db(&y[8000..], 5003.3, SR, 20_000.0);
    // What it is for: drum hits raised into the clip.
    let mut r = rig(&[("attack", 12.0), ("clip", -9.0)]);
    let (a, b) = music(SR, 2.0, 5);
    let out = r.run(&a, &b, None, &[]);
    let drums = db(peak(&out.0)) + 9.0;
    println!("11 dB into the clip: 5 kHz sine passes it by {over:+.2} dB, alias {alias:.0} dB; drums pass by {drums:+.2} dB");
    assert!(over < 2.6 && drums < 0.6 && alias < -60.0);
}

/// Sweeping every main control on a tone must not add steps.
#[test]
fn moving_controls_do_not_click() {
    let x = sine(150.0, 0.25, SR, 1.0);
    let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let still = step(&x);
    let mut r = rig(&[]);
    r.block = 480;
    let mut worst = 0.0f32;
    for k in 0..40 {
        for (id, a, b) in [("attack", -18.0, 18.0), ("sustain", 18.0, -18.0), ("tone", -1.0, 1.0), ("split", 0.0, 1.0), ("mix", 0.0, 1.0), ("look_ahead", 0.0, 1.0)] {
            let i = r.shared.index_of(id).unwrap();
            r.shared.store_plain(i, if k % 4 < 2 { a } else { b });
        }
        let seg = &x[k * 480..(k + 1) * 480];
        let y = r.mono(seg);
        if k > 4 {
            worst = worst.max(step(&y));
        }
    }
    println!("largest step while controls jump: {:.2} times the steady tone", worst / still);
    assert!(worst < still * 3.0, "{}", worst / still);
}

/// Extra views, only when a folder is given: `CT_SCREENSHOTS=/tmp/x ct.sh ct-snap -- views`.
#[test]
fn views() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in ["Big room", "Loud and square", "Swell"] {
            screenshot(&PLUGIN, Some(p), true, &format!("snap {p}.png"));
        }
        let mut h = ct_ui::Headless::new(&PLUGIN, std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params)), true, 2.0);
        (0..4).for_each(|_| h.frame(vec![]));
        h.save(&screenshot_dir().join("snap silent.png")).unwrap();
    }
}
