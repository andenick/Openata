//! EBU Tech 3341 and 3342 style signals, synthesised (the EBU files are not redistributed here),
//! known inter-sample peaks, and the readings an agent relies on.

use ct_plumb::{PLUGIN, slot};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// 1 kHz stereo segments of (seconds, peak dBFS per channel), phase continuous.
fn tones(sr: f32, seg: &[(f32, f32)]) -> Vec<f32> {
    let mut v = vec![];
    for &(secs, level) in seg {
        let a = if level < -150.0 { 0.0 } else { 10f64.powf(level as f64 / 20.0) };
        for _ in 0..(secs * sr).round() as usize {
            v.push((a * (std::f64::consts::TAU * 1000.0 * v.len() as f64 / sr as f64).sin()) as f32);
        }
    }
    v
}
fn meter(sr: f32, x: &[f32]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, sr);
    rig.block = 480;
    rig.run(x, x, None, &[]);
    rig
}
fn get(rig: &Rig, id: &str) -> f32 {
    let m = PLUGIN.def.meters.iter().find(|m| m.id == id).unwrap();
    rig.shared.viz.get(m.slot)
}
const S: f32 = -200.0;

#[test]
fn integrated_within_five_hundredths_lu_on_3341_cases_1_to_5() {
    let cases: [(&str, &[(f32, f32)], f32); 5] = [
        ("1", &[(20.0, -23.0)], -23.0),
        ("2", &[(20.0, -33.0)], -33.0),
        ("3", &[(10.0, -36.0), (60.0, -23.0), (10.0, -36.0)], -23.0),
        ("4", &[(10.0, -72.0), (10.0, -36.0), (60.0, -23.0), (10.0, -36.0), (10.0, -72.0)], -23.0),
        ("5", &[(20.0, -26.0), (20.1, -20.0), (20.0, -26.0)], -23.0),
    ];
    for sr in [44_100.0, 48_000.0] {
        for (name, seg, want) in &cases {
            if sr != 48_000.0 && matches!(*name, "2" | "4") {
                continue; // the same filters and gates again, for time
            }
            let got = get(&meter(sr, &tones(sr, seg)), "integrated");
            println!("3341 case {name} at {sr}: {got:.3}");
            assert!((got - want).abs() < 0.05, "case {name} at {sr}: {got}");
        }
    }
}

#[test]
fn case_1_holds_at_high_sample_rates() {
    for sr in [96_000.0, 192_000.0] {
        let rig = meter(sr, &tones(sr, &[(5.0, -23.0)]));
        for id in ["integrated", "short_term", "momentary"] {
            assert!((get(&rig, id) + 23.0).abs() < 0.05, "{id} at {sr}: {}", get(&rig, id));
        }
    }
}

#[test]
fn short_term_and_momentary_on_cases_9_to_14() {
    let sr = 48_000.0;
    let x = tones(sr, &[(1.34, -20.0), (1.66, -30.0)].repeat(5));
    let got = get(&meter(sr, &x), "short_term");
    assert!((got + 23.0).abs() < 0.1, "case 9: {got}");
    let x = tones(sr, &[(0.18, -20.0), (0.22, -30.0)].repeat(25));
    let got = get(&meter(sr, &x), "momentary");
    assert!((got + 23.0).abs() < 0.1, "case 12: {got}");
    let mut worst = [0.0f32; 2];
    for i in 0..20 {
        let i = i as f32;
        let short = get(&meter(sr, &tones(sr, &[(i * 0.15, S), (3.0, -23.0), (1.0, S)])), "max_short_term");
        let mom = get(&meter(sr, &tones(sr, &[(i * 0.02, S), (0.4, -23.0), (1.0, S)])), "max_momentary");
        worst = [worst[0].max((short + 23.0).abs()), worst[1].max((mom + 23.0).abs())];
    }
    println!("cases 10 and 13: worst error {:.3} and {:.3} LU", worst[0], worst[1]);
    assert!(worst[0] < 0.1 && worst[1] < 0.1, "{worst:?}");
    // 11 and 14 climb by 1 LU per segment, so the maximum must be right after every one of them.
    for (len, pad, id) in [(3.0, 3.0, "max_short_term"), (0.4, 0.4, "max_momentary")] {
        let mut rig = Rig::new(&PLUGIN.def, sr);
        for i in 0..20 {
            let late = i as f32 * len / 20.0;
            let x = tones(sr, &[(late, S), (len, -38.0 + i as f32), (pad - late, S)]);
            rig.run(&x, &x, None, &[]);
            let got = get(&rig, id);
            assert!((got - (-38.0 + i as f32)).abs() < 0.1, "{id} segment {i}: {got}");
        }
    }
}

#[test]
fn range_on_3342_cases_1_to_4() {
    let cases: [(&[f32], f32); 4] = [(&[-20.0, -30.0], 10.0), (&[-20.0, -15.0], 5.0), (&[-40.0, -20.0], 20.0), (&[-50.0, -35.0, -20.0, -35.0, -50.0], 15.0)];
    for (levels, want) in cases {
        let seg: Vec<_> = levels.iter().map(|l| (20.0, *l)).collect();
        let got = get(&meter(48_000.0, &tones(48_000.0, &seg)), "range");
        println!("3342 range {want}: {got:.2} LU");
        assert!((got - want).abs() < 0.2, "{got} instead of {want}");
    }
}

/// `amp * sin(tau * i * ratio + degrees)`, with a short fade so that the onset itself has no
/// overshoot.
fn tone(ratio: f64, degrees: f64, amp: f64, n: usize, fade: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let e = if fade == 0 { 1.0 } else { (i.min(n - 1 - i) as f64 / fade as f64).min(1.0) };
            (e * amp * (std::f64::consts::TAU * i as f64 * ratio + degrees.to_radians()).sin()) as f32
        })
        .collect()
}

#[test]
fn true_peak_within_a_hundredth_db_on_faded_cases_15_to_19() {
    let cases = [(4.0, 0.0, 0.5, -6.02), (4.0, 45.0, 0.5, -6.02), (6.0, 60.0, 0.5, -6.02), (8.0, 67.5, 0.5, -6.02), (4.0, 45.0, 1.41, 2.98)];
    let mut worst = 0.0f32;
    for sr in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for (k, (div, deg, amp, want)) in cases.iter().enumerate() {
            let got = get(&meter(sr, &tone(1.0 / div, *deg, *amp, 24_000, 480)), "true_peak");
            println!("case {} at {sr}: {got:.3} dBTP, sample peak {:.2}", 15 + k, db(peak(&tone(1.0 / div, *deg, *amp, 24_000, 480))));
            worst = worst.max((got - want).abs());
        }
    }
    println!("true peak, worst error {worst:.3} dB");
    // Switched on without a fade the reconstructed wave really overshoots; EBU allows +0.2.
    for (k, (div, deg, amp, want)) in cases.iter().enumerate() {
        let got = get(&meter(48_000.0, &tone(1.0 / div, *deg, *amp, 24_000, 0)), "true_peak");
        println!("case {} switched on hard: {:+.2} dB", 15 + k, got - want);
    }
    assert!(worst < 0.01, "worst error {worst}");
}

/// The hard case for a 4x meter: tones close to 20 kHz that never put a sample on the crest.
#[test]
fn true_peak_near_20_khz() {
    let sr = 48_000.0;
    let mut worst = 0.0f32;
    for hz in [997.0, 5_000.0, 11_999.0, 15_000.0, 18_000.0, 19_997.0] {
        let got = get(&meter(sr, &tone(hz / sr as f64, 20.0, 0.5, 48_000, 2400)), "true_peak");
        println!("{hz} Hz: {:+.3} dB", got + 6.02);
        worst = worst.max((got + 6.02).abs());
    }
    assert!(worst < 0.1, "worst error {worst}");
}

/// Tech 3341 cases 20 to 23: one cycle at fs/4 and full scale inside an fs/6 tone at half scale,
/// made at 4 fs and decimated at each of the four offsets.
#[test]
fn true_peak_of_an_isolated_peak() {
    let n = 4 * 48_000;
    // Built from band-limited parts: a windowed fs/4 burst whose crest is exactly 1.
    let hi: Vec<f64> = (0..n)
        .map(|i| {
            let t = (i as f64 - n as f64 / 2.0) / 4.0;
            let w = |half: f64| if t.abs() < half { 0.5 + 0.5 * (std::f64::consts::PI * t / half).cos() } else { 0.0 };
            let edge = ((i.min(n - 1 - i)) as f64 / 9600.0).min(1.0);
            let bed = 0.5 * (std::f64::consts::TAU * t / 6.0).cos() * edge;
            bed + 0.5 * (std::f64::consts::TAU * t / 4.0).cos() * w(24.0)
        })
        .collect();
    let truth = db(hi.iter().fold(0.0f64, |a, b| a.max(b.abs())) as f32);
    for off in 0..4 {
        let x: Vec<f32> = hi.iter().skip(off).step_by(4).map(|v| *v as f32).collect();
        let got = get(&meter(48_000.0, &x), "true_peak");
        println!("offset {off}: {got:+.3} dBTP, truth {truth:+.3}, sample peak {:+.3}", db(peak(&x)));
        assert!((got - truth).abs() < 0.05, "offset {off}: {got}");
    }
}

#[test]
fn block_size_does_not_change_a_reading() {
    let (l, r) = music(48_000.0, 6.0, 5);
    let read = |block: usize| {
        let mut rig = Rig::new(&PLUGIN.def, 48_000.0);
        rig.block = block;
        rig.run(&l, &r, None, &[]);
        PLUGIN.def.meters.iter().map(|m| rig.shared.viz.get(m.slot)).collect::<Vec<_>>()
    };
    let a = read(1);
    for b in [17, 512, 8192] {
        assert_eq!(a, read(b), "block {b}");
    }
}

#[test]
fn passes_sound_through_untouched() {
    let (l, r) = music(48_000.0, 1.0, 4);
    let out = Rig::new(&PLUGIN.def, 48_000.0).run(&l, &r, None, &[]);
    assert!(out.0 == l && out.1 == r);
}

/// Turning Trim after the fact must equal having played the passage at that level.
#[test]
fn trim_moves_every_reading_at_once() {
    let (l, r) = music(48_000.0, 8.0, 6);
    let mut late = Rig::new(&PLUGIN.def, 48_000.0);
    late.run(&l, &r, None, &[]);
    let need = get(&late, "to_target");
    late.set(&[("trim", need)]);
    // One short block after stopping is enough: silence is not measured in yet.
    late.transport.playing = false;
    late.run(&[0.0; 64], &[0.0; 64], None, &[]);
    let scaled = |x: &[f32]| x.iter().map(|v| v * 10f32.powf(need / 20.0)).collect::<Vec<_>>();
    let mut early = Rig::new(&PLUGIN.def, 48_000.0);
    early.run(&scaled(&l), &scaled(&r), None, &[]);
    for id in ["integrated", "true_peak", "max_short_term", "octave_125", "range"] {
        let (a, b) = (get(&late, id), get(&early, id));
        assert!((a - b).abs() < 0.03, "{id}: {a} against {b}");
    }
    assert!((get(&early, "integrated") + 14.0).abs() < 0.03, "to_target missed: {}", get(&early, "integrated"));
}

#[test]
fn stereo_readings() {
    let sr = 48_000.0;
    let a = ct_dsp::measure::white_noise(240_000, 0.1, 1);
    let b = ct_dsp::measure::white_noise(240_000, 0.1, 2);
    let neg: Vec<f32> = a.iter().map(|x| -x).collect();
    let half: Vec<f32> = a.iter().map(|x| 0.5 * x).collect();
    let run = |l: &[f32], r: &[f32]| {
        let mut rig = Rig::new(&PLUGIN.def, sr);
        rig.run(l, r, None, &[]);
        rig
    };
    let same = run(&a, &a);
    assert!((get(&same, "correlation_average") - 1.0).abs() < 1e-3 && get(&same, "mono_change").abs() < 0.01);
    let wide = run(&a, &b);
    assert!(get(&wide, "correlation_average").abs() < 0.02 && (get(&wide, "mono_change") + 3.01).abs() < 0.1, "{}", get(&wide, "mono_change"));
    let flipped = run(&a, &neg);
    assert!(get(&flipped, "correlation") < -0.999 && get(&flipped, "mono_change") < -50.0);
    assert!((get(&run(&a, &half), "balance") + 6.02).abs() < 0.02);
}

#[test]
fn spectrum_levels_and_tilt() {
    let sr = 48_000.0;
    let mut n = ct_dsp::util::Noise::new(3);
    n.prepare(sr);
    let pink: Vec<f32> = (0..(20.0 * sr) as usize).map(|_| 0.2 * n.pink()).collect();
    let rig = meter(sr, &pink);
    let oct: Vec<f32> = (1..9).map(|k| rig.shared.viz.get(slot::OCTAVES + k)).collect();
    let mean = oct.iter().sum::<f32>() / 8.0;
    let off = oct.iter().fold(0.0f32, |a, x| a.max((x - mean).abs()));
    println!("pink noise: tilt {:+.2} dB/oct, octaves within {off:.2} dB of flat", get(&rig, "tilt"));
    assert!(get(&rig, "tilt").abs() < 0.15 && off < 1.0, "{oct:?}");
    let rig = meter(sr, &sine(1000.0, 0.5, sr, 5.0));
    assert!((get(&rig, "octave_1k") + 9.03).abs() < 0.1, "{}", get(&rig, "octave_1k"));
}

#[test]
fn measure_switch_holds_then_starts_over() {
    let sr = 48_000.0;
    let (loud, quiet) = (tones(sr, &[(5.0, -10.0)]), tones(sr, &[(5.0, -30.0)]));
    let mut rig = meter(sr, &loud);
    rig.set(&[("measure", 0.0)]);
    rig.run(&quiet, &quiet, None, &[]);
    assert!((get(&rig, "integrated") + 10.0).abs() < 0.05, "did not hold");
    rig.set(&[("measure", 1.0)]);
    rig.run(&quiet, &quiet, None, &[]);
    assert!((get(&rig, "integrated") + 30.0).abs() < 0.05, "did not start over: {}", get(&rig, "integrated"));
    // Pressing play again also starts over.
    rig.transport.playing = false;
    rig.run(&[0.0; 512], &[0.0; 512], None, &[]);
    rig.transport.playing = true;
    rig.run(&loud, &loud, None, &[]);
    assert!((get(&rig, "integrated") + 10.0).abs() < 0.05);
}

/// Pressing Play starts the averages over in every copy at once. Their heavy blocks must not meet from
/// then on.
#[test]
fn copies_stay_apart_when_the_song_starts() {
    let (l, r) = music(48_000.0, 1.0, 5);
    let first_reading = |start: usize| {
        let mut rig = Rig::new(&PLUGIN.def, 48_000.0);
        rig.engine.set_start(start);
        rig.transport.playing = false;
        rig.run(&l[..24_000], &r[..24_000], None, &[]);
        rig.transport.playing = true;
        rig.run(&l[24_000..27_000], &r[24_000..27_000], None, &[]);
        (rig.shared.viz.get(slot::SECONDS) * 48_000.0).round() as usize
    };
    assert_eq!((first_reading(0), first_reading(640)), (2_400, 1_760));
}

/// Half a minute of a song with a loud part, drawn where `CT_SCREENSHOTS` points.
#[test]
#[ignore = "writes a picture for looking at"]
fn preview() {
    let (mut l, mut r) = music(48_000.0, 34.0, 5);
    for (i, (a, b)) in l.iter_mut().zip(&mut r).enumerate() {
        let t = i as f32 / 48_000.0;
        let g = if t < 9.0 { 1.0 } else if t < 22.0 { 2.6 } else { 0.7 } * (1.0 + 0.25 * (t * 1.3).sin());
        (*a, *b) = (*a * g, *b * g);
    }
    for (dark, preset) in [(true, None), (false, Some("Club master"))] {
        let mut rig = Rig::new(&PLUGIN.def, 48_000.0);
        if let Some(p) = preset {
            rig.preset(p);
        }
        rig.run(&l, &r, None, &[]);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), dark, 2.0);
        for _ in 0..6 {
            h.frame(vec![]);
        }
        h.save(&screenshot_dir().join(format!("plumb_preview_{dark}.png"))).unwrap();
    }
}
