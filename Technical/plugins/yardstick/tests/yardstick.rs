use ct_dsp::measure::white_noise;
use ct_dsp::util::Noise;
use ct_test::*;
use ct_yardstick::PLUGIN;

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
fn pink(secs: f32, amp: f32, seed: u64) -> Vec<f32> {
    let mut n = Noise::new(seed);
    n.prepare(SR);
    (0..(secs * SR) as usize).map(|_| amp * n.pink()).collect()
}
fn eq(x: &[f32], hz: f32, q: f32, gain: f32) -> Vec<f32> {
    let mut f = ct_dsp::filter::Biquad::new();
    f.prepare(SR);
    f.set(ct_dsp::filter::BiquadCoeffs::matched_peak(SR, hz, q, gain));
    x.iter().map(|v| f.tick(*v)).collect()
}
/// Captures `l`/`r` through the main input and returns the rig, ready for a mix.
fn captured(l: &[f32], r: &[f32]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("capture", 1.0)]);
    rig.run(l, r, None, &[]);
    rig.set(&[("capture", 0.0)]);
    rig
}

#[test]
fn transparent_at_defaults_even_after_a_capture() {
    let (l, r) = music(SR, 1.0, 4);
    let mut rig = captured(&l, &r);
    let out = rig.run(&l, &r, None, &[]);
    assert!(out.0 == l && out.1 == r);
}

/// A known EQ on the same kind of material, 9 dB louder, must be read back as that EQ.
#[test]
fn finds_a_known_eq_whatever_the_level() {
    let reference = pink(20.0, 0.05, 1);
    let mix: Vec<f32> = eq(&pink(20.0, 0.14, 2), 250.0, 1.41, 6.0);
    let mut rig = captured(&reference, &reference);
    rig.run(&mix, &mix, None, &[]);
    let ids = ["diff_63", "diff_125", "diff_250", "diff_500", "diff_1k", "diff_2k", "diff_4k", "diff_8k"];
    let d: Vec<f32> = ids.iter().map(|i| get(&rig, i)).collect();
    println!("6 dB bell at 250 Hz reads {d:.1?}, worst {:+.1} dB at {:.0} Hz, loudness {:+.2} LU", get(&rig, "worst_db"), get(&rig, "worst_hz"), get(&rig, "loudness_difference"));
    // The bell raises loudness a little, so everything else sits slightly lower: compare to 4 kHz.
    let true_bell = {
        let f = ct_dsp::filter::BiquadCoeffs::matched_peak(SR, 250.0, 1.41, 6.0);
        let mean = (0..60).map(|k| f.magnitude_at(177.0 * 2f32.powf(k as f32 / 59.0), SR).powi(2)).sum::<f32>() / 60.0;
        10.0 * mean.log10()
    };
    assert!((d[2] - d[6] - true_bell).abs() < 0.5, "250 Hz: {} instead of {true_bell}", d[2] - d[6]);
    assert!((d[5] - d[6]).abs() < 0.4 && (d[7] - d[6]).abs() < 0.4);
    assert!((200.0..320.0).contains(&get(&rig, "worst_hz")));
}

#[test]
fn a_mix_like_its_reference_reads_as_inside() {
    let mut rig = captured(&pink(20.0, 0.1, 1), &pink(20.0, 0.1, 7));
    rig.run(&pink(15.0, 0.03, 3), &pink(15.0, 0.03, 9), None, &[]);
    println!("outside {:.0} %, worst {:+.2} dB, width {:+.2} dB, punch {:+.2} dB", get(&rig, "outside"), get(&rig, "worst_db"), get(&rig, "width_difference"), get(&rig, "punch_difference"));
    assert!(get(&rig, "outside") < 1.0 && get(&rig, "worst_db").abs() < 1.0);
    assert!(get(&rig, "width_difference").abs() < 0.3 && get(&rig, "punch_difference").abs() < 0.3);
}

/// Loudness of what comes out, over the second half of the signal.
fn loudness(l: &[f32], r: &[f32]) -> f32 {
    let mut m = ct_dsp::meter::LoudnessMeter::new();
    m.prepare(SR);
    for (a, b) in l.iter().zip(r).skip(l.len() / 2) {
        m.tick(*a, *b);
    }
    m.integrated().unwrap()
}

#[test]
fn reference_plays_as_loud_as_the_mix() {
    let (l, r) = music(SR, 8.0, 3);
    let hot: Vec<f32> = pink(8.0, 0.25, 5);
    for (listen, from) in [(1.0, 0.0), (2.0, 1.0)] {
        let mut rig = captured(&hot, &hot);
        rig.set(&[("capture_from", from)]);
        rig.run(&l, &r, None, &[]);
        rig.set(&[("listen", listen)]);
        let out = rig.run(&l, &r, Some((&hot, &hot)), &[]);
        let (a, b) = (loudness(&out.0, &out.1), loudness(&l, &r));
        println!("listen {listen}: reference {:.2} LUFS came out at {a:.2}, mix is {b:.2}", loudness(&hot, &hot));
        assert!((a - b).abs() < 0.5, "{a} against {b}");
    }
}

/// The loop is the captured audio itself, and its seam does not click.
#[test]
fn loop_repeats_without_a_click() {
    let x = sine(441.3, 0.25, SR, 1.7);
    let mut rig = captured(&x, &x);
    rig.set(&[("listen", 1.0), ("match", 0.0)]);
    let z = vec![0.0; (6.0 * SR) as usize];
    let out = rig.run(&z, &z, None, &[]).0;
    let step = |v: &[f32]| v.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    let ratio = step(&out[2000..]) / step(&x);
    println!("largest bend at the seam: {ratio:.2} times that of the tone");
    assert!(ratio < 1.5, "{ratio}");
    // Recording starts at the first sample that is not silent, which is the second one here.
    let err = (2000..40_000).map(|i| (out[i] - x[i + 1]).abs()).fold(0.0, f32::max);
    assert!(err < 1e-5, "loop differs from the capture by {err}");
}

#[test]
fn switching_does_not_click() {
    let low = sine(110.0, 0.3, SR, 3.0);
    let mut rig = captured(&low, &low);
    let step = |v: &[f32]| v.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    let still = step(&low);
    let mut worst = 0.0f32;
    for (id, v) in [("listen", 1.0), ("listen", 0.0), ("listen", 1.0), ("slot", 1.0), ("slot", 0.0), ("band", 1.0), ("band", 0.0), ("channel", 1.0), ("channel", 0.0)] {
        rig.set(&[(id, v)]);
        let out = rig.run(&low[..9600], &low[..9600], None, &[]).0;
        worst = worst.max(step(&out));
    }
    println!("largest step while switching: {:.2} times the tone's own", worst / still);
    assert!(worst < 2.0 * still);
}

#[test]
fn band_solo_removes_the_rest() {
    let run = |hz: f32| {
        let x = sine(hz, 0.25, SR, 1.0);
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[("band", 1.0)]);
        db(rms(&rig.mono(&x)[24_000..])) - db(rms(&x[24_000..]))
    };
    let (inside, above) = (run(50.0), run(500.0));
    println!("Low solo: 50 Hz {inside:+.2} dB, 500 Hz {above:.0} dB");
    assert!(inside > -0.5 && above < -40.0);
}

#[test]
fn survives_an_engine_restart_but_an_empty_slot_stays_empty() {
    let n = white_noise((3.0 * SR) as usize, 0.1, 4);
    let mut rig = captured(&n, &n);
    rig.run(&n, &n, None, &[]);
    let before = get(&rig, "reference_loudness");
    assert!(before > -40.0);
    let mut again = ct_core::Engine::new(&PLUGIN.def, rig.shared.clone());
    again.prepare(SR);
    rig.engine = again;
    rig.run(&n, &n, None, &[]);
    assert_eq!(get(&rig, "reference_loudness"), before);
    rig.set(&[("slot", 1.0)]);
    rig.run(&n[..4800], &n[..4800], None, &[]);
    assert_eq!(get(&rig, "reference_seconds"), 0.0);
}

#[test]
#[ignore = "writes a picture for looking at"]
fn preview() {
    let (l, r) = music(SR, 12.0, 5);
    let shape = |x: &[f32]| eq(&eq(x, 700.0, 0.4, 12.0), 3000.0, 0.5, 10.0);
    let bent = |x: &[f32]| eq(&eq(&shape(x), 200.0, 1.0, 7.0), 9000.0, 0.8, -7.0);
    for (dark, slot) in [(true, 0.0), (false, 1.0)] {
        let mut rig = captured(&shape(&l), &shape(&r));
        rig.set(&[("slot", slot)]);
        rig.run(&bent(&l), &bent(&r), None, &[]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        for _ in 0..6 {
            h.frame(vec![]);
        }
        h.save(&screenshot_dir().join(format!("yardstick_preview_{dark}.png"))).unwrap();
    }
}
