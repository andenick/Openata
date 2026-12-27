use ct_dsp::measure::{goertzel, thd};
use ct_footing::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn get(rig: &Rig, id: &str) -> f32 {
    let m = PLUGIN.def.meters.iter().find(|m| m.id == id).unwrap();
    rig.shared.viz.get(m.slot)
}
fn rig(set: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(set);
    r
}
/// Decaying 50 Hz hits twice a second, `late` samples after each beat.
fn hits(secs: f32, hz: f32, decay: f32, late: usize, amp: f32) -> Vec<f32> {
    let n = (secs * SR) as usize;
    (0..n)
        .map(|i| {
            let k = i as i64 - late as i64;
            if k < 0 {
                return 0.0;
            }
            let t = (k % 24_000) as f32 / SR;
            amp * (std::f32::consts::TAU * hz * t).sin() * (-t / decay).exp() * (t * 400.0).min(1.0)
        })
        .collect()
}

#[test]
fn transparent_at_defaults() {
    let (l, r) = music(SR, 1.0, 4);
    let out = rig(&[]).run(&l, &r, Some((&r, &l)), &[]);
    assert!(out.0 == l && out.1 == r);
}

#[test]
fn delay_and_flip_are_exact() {
    let (l, r) = music(SR, 1.0, 4);
    let out = rig(&[("delay", 7.5), ("flip", 1.0)]).run(&l, &r, None, &[]);
    let err = (2000..48_000).map(|i| (out.0[i] + l[i - 360]).abs().max((out.1[i] + r[i - 360]).abs())).fold(0.0, f32::max);
    assert!(err < 1e-6, "7.5 ms is not 360 samples: {err}");
}

#[test]
fn phase_turns_by_the_angle_shown() {
    for want in [30.0f32, 90.0, 150.0] {
        let x = sine(55.0, 0.3, SR, 2.0);
        let y = rig(&[("phase", want)]).mono(&x);
        let tone = |v: &[f32]| ct_dsp::measure::tone(&v[48_000..], 55.0, SR);
        let d = tone(&y) / tone(&x);
        let got = (-d.arg().to_degrees()).rem_euclid(360.0);
        println!("phase {want}: {got:.2} degrees, level {:+.3} dB", db(d.norm() as f32));
        assert!((got as f32 - want).abs() < 0.5 && db(d.norm() as f32).abs() < 0.01);
    }
}

/// Bass that starts early and upside down: the meters must name the cure, and it must work.
#[test]
fn finds_the_delay_that_adds_up() {
    let kick = hits(10.0, 50.0, 0.15, 240, 0.4);
    let bass: Vec<f32> = hits(10.0, 50.0, 0.12, 0, 0.3).iter().map(|x| -x).collect();
    let mut a = rig(&[]);
    a.run(&bass, &bass, Some((&kick, &kick)), &[]);
    let (before, ms, flip, promised, sure) = (get(&a, "fit"), get(&a, "best_delay"), get(&a, "best_flip"), get(&a, "best_fit"), get(&a, "confidence"));
    let mut b = rig(&[("delay", ms), ("flip", flip)]);
    b.run(&bass, &bass, Some((&kick, &kick)), &[]);
    let after = get(&b, "fit");
    println!("true offset 5.00 ms inverted; found {ms:.2} ms, flip {flip}, confidence {sure:.2}; fit {before:+.2} to {after:+.2} dB, promised {promised:+.2}");
    assert!((ms - 5.0).abs() < 0.2 && flip == 1.0);
    assert!(before < 0.5 && after > 2.6 && (after - promised).abs() < 0.2);
}

#[test]
fn one_click_applies_the_best_alignment() {
    let kick = hits(4.0, 50.0, 0.15, 240, 0.4);
    let bass: Vec<f32> = hits(4.0, 50.0, 0.12, 0, 0.3).iter().map(|x| -x).collect();
    let mut a = rig(&[]);
    a.run(&bass, &bass, Some((&kick, &kick)), &[]);
    let mut h = ct_ui::Headless::new(&PLUGIN, a.shared.clone(), true, 1.0);
    h.frame(vec![]);
    h.click(ct_ui::pos2(666.0, 202.0));
    let value = |id: &str| a.shared.plain(a.shared.index_of(id).unwrap());
    assert!((value("delay") - 5.0).abs() < 0.2 && value("flip") == 1.0, "{} ms", value("delay"));
}

#[test]
fn unrelated_notes_give_no_false_advice() {
    let kick = hits(10.0, 50.0, 0.15, 0, 0.4);
    let bass = sine(83.0, 0.3, SR, 10.0);
    let mut a = rig(&[]);
    a.run(&bass, &bass, Some((&kick, &kick)), &[]);
    println!("83 Hz bass under a 50 Hz kick: fit {:+.2} dB, confidence {:.2}", get(&a, "fit"), get(&a, "confidence"));
    assert!(get(&a, "confidence") < 0.3 && get(&a, "fit").abs() < 0.7);
}

#[test]
fn sub_is_a_clean_octave_below() {
    for hz in [55.0f32, 70.0, 90.0] {
        let x = sine(hz, 0.3, SR, 3.0);
        let y = rig(&[("sub", 1.0), ("sub_below", 50.0)]).mono(&x);
        let added: Vec<f32> = y.iter().zip(&x).skip(48_000).map(|(a, b)| a - b).collect();
        let level = db(goertzel(&added, hz * 0.5, SR)) - db(0.3);
        let dirt = db(thd(&added, hz * 0.5, SR, 8));
        println!("{hz} Hz: sub at {} Hz {level:+.1} dB relative to the note, harmonics {dirt:.0} dB", hz * 0.5);
        assert!(level > -5.0 && level < 1.0 && dirt < -30.0);
    }
}

/// The same recipe at any level: that is what separates this from an overdrive.
#[test]
fn harmonics_keep_their_balance() {
    let ratio = |amp: f32| {
        let y = rig(&[("harmonics", 1.0)]).mono(&sine(50.0, amp, SR, 3.0));
        [100.0, 150.0, 200.0].map(|f| db(goertzel(&y[48_000..], f, SR)) - db(amp))
    };
    let (loud, soft) = (ratio(0.5), ratio(0.005));
    println!("harmonics of 50 Hz at 100 %: {loud:.1?} dB, 40 dB quieter {soft:.1?}");
    for (a, b) in loud.iter().zip(soft) {
        assert!(*a > -14.0 && (a - b).abs() < 0.3);
    }
}

#[test]
fn tighten_shortens_tails_and_leaves_held_notes() {
    let x = hits(4.0, 50.0, 0.10, 0, 0.5);
    let y = rig(&[("tighten", 1.0)]).mono(&x);
    let at = |v: &[f32], ms: f32| db(rms(&v[72_000 + (ms * 48.0) as usize..][..960 * 2]));
    let fall = |v: &[f32]| at(v, 40.0) - at(v, 140.0);
    let (a, b) = (fall(&x), fall(&y));
    let hit = peak(&y[72_000..73_000]) / peak(&x[72_000..73_000]);
    let held = sine(60.0, 0.3, SR, 2.0);
    let kept = db(rms(&rig(&[("tighten", 1.0)]).mono(&held)[48_000..])) - db(rms(&held[48_000..]));
    println!("tail falls {b:.1} dB instead of {a:.1} dB in 100 ms, hit {:+.2} dB, held note {kept:+.2} dB", db(hit));
    assert!(b > 2.2 * a && db(hit).abs() < 1.0 && kept.abs() < 0.2);
}

#[test]
fn mono_below_centres_only_the_bass() {
    let side = |hz: f32| {
        let x = sine(hz, 0.5, SR, 1.0);
        let inv: Vec<f32> = x.iter().map(|v| -v).collect();
        let (l, r) = rig(&[("mono_below", 150.0)]).run(&x, &inv, None, &[]);
        let s: Vec<f32> = l.iter().zip(&r).skip(24_000).map(|(a, b)| 0.5 * (a - b)).collect();
        db(rms(&s)) - db(rms(&x[24_000..]))
    };
    let (low, high) = (side(40.0), side(2000.0));
    println!("side at 40 Hz {low:.1} dB, at 2 kHz {high:.2} dB");
    assert!(low < -20.0 && high > -0.25);
}

#[test]
fn moving_controls_does_not_click() {
    let x = sine(80.0, 0.3, SR, 0.5);
    let bend = |v: &[f32]| v.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    // Everything that may legitimately sound is on, held still, as the yardstick.
    let base: &[(&str, f32)] = &[("harmonics", 0.5), ("sub", 0.5)];
    let still = bend(&rig(base).mono(&x)[4800..]);
    for (id, v) in [("delay", 20.0), ("flip", 1.0), ("phase", 120.0), ("mono_below", 200.0), ("tighten", 1.0), ("listen", 1.0), ("harmonics", 1.0), ("sub", 1.0), ("low_band", 200.0), ("output", -12.0)] {
        let mut a = rig(base);
        a.mono(&x);
        let i = a.shared.index_of(id).unwrap();
        a.shared.store_plain(i, v);
        let got = bend(&a.mono(&x)) / still;
        println!("{id}: {got:.2}");
        assert!(got < 4.0, "{id} clicks: {got}");
    }
}

#[test]
#[ignore = "writes a picture for looking at"]
fn preview() {
    let kick: Vec<f32> = hits(6.0, 52.0, 0.16, 260, 0.45);
    let bass: Vec<f32> = hits(6.0, 52.0, 0.3, 60, 0.35).iter().map(|x| -x).collect();
    let dir = screenshot_dir();
    for (name, side, dark, set) in [
        ("before", true, true, &[][..]),
        ("after", true, false, &[("delay", 4.2), ("flip", 1.0)][..]),
        ("alone", false, true, &[("tighten", 0.8), ("sub", 0.3)][..]),
    ] {
        let mut a = rig(set);
        a.run(&bass, &bass, side.then_some((&kick, &kick)), &[]);
        let mut h = ct_ui::Headless::new(&PLUGIN, a.shared.clone(), dark, 2.0);
        for _ in 0..6 {
            h.frame(vec![]);
        }
        h.save(&dir.join(format!("footing_preview_{name}.png"))).unwrap();
    }
}
