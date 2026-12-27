use ct_dsp::measure::{goertzel, tone};
use ct_stillness::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
const WAIT: usize = 4096;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(set: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("mix", 1.0), ("tilt", 0.0), ("low", 20.0), ("high", 20_000.0), ("drift", 0.0), ("fade_in", 0.0)]);
    r.set(set);
    r
}
fn slot(rig: &Rig, id: &str) -> f32 {
    rig.shared.viz.get(PLUGIN.def.meters.iter().find(|m| m.id == id).unwrap().slot)
}
/// Rest of `x` after taking out a steady tone.
fn residue(x: &[f32], hz: f32) -> f32 {
    let z = tone(x, hz, SR);
    let rest: Vec<f32> = x
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let a = std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64;
            v - (z.re * a.cos() - z.im * a.sin()) as f32
        })
        .collect();
    db(rms(&rest)) - db(rms(x))
}

#[test]
fn nulls_when_nothing_is_held() {
    let (l, r) = music(SR, 2.0, 5);
    let mut worst = [0.0f32; 2];
    for (k, set) in [&[("mix", 0.0), ("blur", 8.0), ("smear", 0.5)][..], &[("mix", 1.0), ("blur", 0.0)][..]].iter().enumerate() {
        let out = rig(set).run(&l, &r, None, &[]);
        for i in WAIT..l.len() {
            worst[k] = worst[k].max((out.0[i] - l[i - WAIT]).abs()).max((out.1[i] - r[i - WAIT]).abs());
        }
    }
    println!("null at Mix 0: {:.0} dB; at Mix 100 % with Blur 0: {:.0} dB", db(worst[0]), db(worst[1]));
    assert!(worst[0] == 0.0 && db(worst[1]) < -110.0);
}

/// Brief S2: ten seconds of a frozen 440 Hz sine.
#[test]
fn frozen_sine_stands_still() {
    let mut a = rig(&[]);
    a.mono(&sine(440.0, 0.25, SR, 1.0));
    // The switch arrives while the sine still fills the window.
    a.set(&[("freeze", 1.0)]);
    let on: Vec<f32> = sine(440.0, 0.25, SR, 1.1)[48_000..].to_vec();
    a.mono(&on);
    a.mono(&vec![0.0; 9600]);
    let y = a.mono(&vec![0.0; 480_000]);
    let level = |k: usize| db(rms(&y[k * 48_000..][..48_000])) - db(0.25 / 2f32.sqrt());
    let (first, last) = (level(0), level(9));
    // Pitch from the turn between two distant seconds.
    let hz = {
        let (a, b) = (tone(&y[..24_000], 440.0, SR), tone(&y[24_000..48_000], 440.0, SR));
        440.0 + (b / a).arg() / std::f64::consts::TAU / 0.5
    };
    let cents = 1200.0 * (hz / 440.0).log2();
    let side = [-1.0f32, 1.0].map(|s| db(goertzel(&y[..96_000], hz as f32 + s * SR / 512.0, SR)) - db(0.25));
    println!("frozen 440 Hz: level {first:+.3} dB, after 10 s {last:+.3} dB, pitch {cents:+.3} cents, hop sidebands {:.0} dB", side[0].max(side[1]));
    assert!(first.abs() < 0.2 && last.abs() < 0.2 && cents.abs() < 1.0 && side[0].max(side[1]) < -60.0);
    assert!(slot(&a, "frozen") == 1.0 && slot(&a, "frozen_for") > 9.0);
}

#[test]
fn blur_time_is_the_time_shown() {
    for want in [1.0f32, 4.0] {
        let mut a = rig(&[("blur", want)]);
        let mut x = vec![];
        for (k, hz) in [220.0f32, 277.2, 329.6, 1318.5].iter().enumerate() {
            let s = sine(*hz, 0.1, SR, 1.0);
            if k == 0 { x = s } else { x.iter_mut().zip(&s).for_each(|(a, b)| *a += b) }
        }
        a.mono(&x);
        let y = a.mono(&vec![0.0; (want * SR) as usize + 9600]);
        let at = |t: f32| db(rms(&y[9600 + (t * SR) as usize..][..9600]));
        let got = 60.0 / ((at(0.0) - at(want * 0.6)) / (want * 0.6));
        println!("blur {want} s: measured {got:.2} s");
        assert!((got / want - 1.0).abs() < 0.05);
    }
}

/// Under a steady note at 50 % the memory must not add to what is there already.
#[test]
fn a_held_note_does_not_build_up() {
    let x = sine(330.0, 0.2, SR, 3.0);
    let y = rig(&[("mix", 0.5), ("blur", 5.0)]).mono(&x);
    let up = db(rms(&y[96_000..])) - db(rms(&x[96_000..]));
    println!("steady note at Mix 50 %: {up:+.2} dB");
    assert!(up.abs() < 0.2);
}

#[test]
fn smear_keeps_the_level_and_dissolves_the_tone() {
    let x: Vec<f32> = [220.0f32, 330.0, 550.0, 880.0].iter().map(|f| sine(*f, 0.1, SR, 4.0)).reduce(|a, b| a.iter().zip(&b).map(|(a, b)| a + b).collect()).unwrap();
    let mut last = 0.0;
    for s in [0.0f32, 0.3, 0.6, 1.0] {
        let y = rig(&[("smear", s), ("blur", 0.0)]).mono(&x);
        let (up, tonal) = (db(rms(&y[48_000..])) - db(rms(&x[48_000..])), residue(&y[48_000..], 220.0));
        println!("smear {:.0} %: level {up:+.2} dB, share that is not the 220 Hz tone {tonal:.2} dB", s * 100.0);
        assert!(up.abs() < 1.0);
        assert!(tonal > last - 2.0);
        last = tonal;
    }
}

#[test]
fn bass_outside_the_band_is_untouched() {
    // Faded at both ends: a hard edge is a click, and clicks do reach into the held band.
    let mut x = sine(60.0, 0.3, SR, 2.0);
    let n = x.len();
    for i in 0..9600 {
        let g = 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / 9600.0).cos();
        x[i] *= g;
        x[n - 1 - i] *= g;
    }
    let mut a = rig(&[("low", 200.0), ("blur", 10.0)]);
    let y = a.mono(&x);
    let null = (WAIT + 4800..x.len()).map(|i| (y[i] - x[i - WAIT]).abs()).fold(0.0, f32::max);
    let tail = a.mono(&vec![0.0; 48_000]);
    println!("60 Hz with Low at 200 Hz: error {:.0} dB, left after it stops {:.0} dB", db(null / 0.3), db(rms(&tail[12_000..]) / 0.21));
    assert!(db(null / 0.3) < -60.0 && db(rms(&tail[12_000..]) / 0.21) < -60.0);
}

#[test]
fn drift_moves_without_going_out_of_tune() {
    let mut a = rig(&[("drift", 1.0), ("spread", 1.0), ("freeze", 1.0)]);
    let x = sine(440.0, 0.25, SR, 1.0);
    a.run(&x, &x, None, &[]);
    let z = vec![0.0; 480_000];
    let (l, r) = a.run(&z, &z, None, &[]);
    let hz: Vec<f64> = (1..38)
        .map(|k| {
            let at = |j: usize| tone(&l[(k * 2 + j) * 6000..][..6000], 440.0, SR);
            440.0 + (at(1) / at(0)).arg() / std::f64::consts::TAU / 0.125
        })
        .collect();
    let mean = hz.iter().sum::<f64>() / hz.len() as f64;
    let wide = hz.iter().map(|f| (1200.0 * (f / mean).log2()).abs()).fold(0.0, f64::max);
    let corr = {
        let d: f32 = l.iter().zip(&r).map(|(a, b)| a * b).sum();
        d / l.len() as f32 / rms(&l) / rms(&r)
    };
    let off = 1200.0 * (mean / 440.0).log2();
    println!("drift 100 %: mean {off:+.1} cents, widest {wide:.0} cents, left to right correlation {corr:.2}");
    assert!(off.abs() < 15.0 && wide > 5.0 && wide < 90.0 && corr < 0.8);
}

#[test]
fn freeze_waits_for_a_sound() {
    let mut a = rig(&[("freeze", 1.0)]);
    a.mono(&vec![0.0; 24_000]);
    let before = slot(&a, "frozen");
    a.mono(&sine(300.0, 0.2, SR, 0.5));
    let y = a.mono(&vec![0.0; 96_000]);
    println!("frozen before the note {before}, after {}; level two seconds later {:+.1} dB", slot(&a, "frozen"), db(rms(&y[72_000..]) / 0.1414));
    assert!(before == 0.0 && slot(&a, "frozen") == 1.0 && db(rms(&y[72_000..]) / 0.1414).abs() < 1.0);
}

/// A frozen drum hit is the hard case: if frames repeated it, it would buzz at the frame rate.
#[test]
fn frozen_drum_does_not_buzz() {
    let mut rng = ct_dsp::util::Rng::new(5);
    let hit: Vec<f32> = (0..24_000).map(|i| rng.bipolar() * 0.5 * (-(i as f32) / 1500.0).exp()).collect();
    for drift in [0.0, 0.3] {
        let mut a = rig(&[("freeze", 1.0), ("drift", drift), ("low", 300.0)]);
        a.mono(&vec![0.0; 9600]);
        a.mono(&hit);
        let y = a.mono(&vec![0.0; 96_000]);
        // Level in steps of 1 ms, and how much of its motion sits at the frame rate of 93.75 Hz.
        let env: Vec<f32> = y.chunks(48).map(rms).collect();
        let mean = env.iter().sum::<f32>() / env.len() as f32;
        let ac: Vec<f32> = env.iter().map(|e| e / mean - 1.0).collect();
        let at = |hz: f32| goertzel(&ac, hz, 1000.0);
        let line = db(at(93.75).max(at(187.5)));
        let y = &y[..48_000];
        let e: f32 = y.iter().map(|v| v * v).sum();
        let same = (y[512..].iter().zip(y).map(|(a, b)| a * b).sum::<f32>() / e).abs();
        println!("frozen drum, drift {drift}: level modulation at the frame rate {line:.0} dB, similarity one frame later {same:.2}, level {:.1} dB", db(rms(y)));
        assert!(line < -30.0 && same < 0.3);
    }
}

fn chords(secs: f32) -> Vec<f32> {
    let sets = [[220.0f32, 277.2, 329.6, 440.0], [196.0, 246.9, 293.7, 587.3], [174.6, 220.0, 261.6, 698.5]];
    (0..(secs * SR) as usize)
        .map(|i| {
            let t = i as f32 / SR;
            let k = (t / 0.7) as usize;
            let u = t - k as f32 * 0.7;
            let env = (-u * 9.0).exp() * (u * 300.0).min(1.0);
            sets[k % 3].iter().map(|f| (1..7).map(|n| (std::f32::consts::TAU * f * n as f32 * t).sin() / (n * n) as f32 * (-u * n as f32 * 2.0).exp()).sum::<f32>()).sum::<f32>() * env * 0.12
        })
        .collect()
}

#[test]
#[ignore = "writes a picture for looking at"]
fn preview() {
    let dir = screenshot_dir();
    for (name, dark, preset, freeze) in [("pads", true, "Notes into pads", false), ("frozen", false, "Vocal halo", true), ("smear", true, "Drums into weather", false)] {
        let mut a = Rig::new(&PLUGIN.def, SR);
        a.preset(preset);
        let x = chords(3.0);
        a.mono(&x[..76_000]);
        if freeze {
            a.set(&[("freeze", 1.0)]);
        }
        a.mono(&x[76_000..]);
        let mut h = ct_ui::Headless::new(&PLUGIN, a.shared.clone(), dark, 2.0);
        for _ in 0..6 {
            h.frame(vec![]);
        }
        h.save(&dir.join(format!("stillness_preview_{name}.png"))).unwrap();
    }
}
