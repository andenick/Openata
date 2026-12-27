use ct_dsp::measure::{alias_floor_db, goertzel, partial_hz};
use ct_sympathy::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig_at(sr: f32, set: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, sr);
    r.set(&[("mix", 1.0), ("low_cut", 20.0), ("exciter", 0.0), ("detune", 0.0), ("spread", 0.0)]);
    r.set(set);
    r
}
fn rig(set: &[(&str, f32)]) -> Rig {
    rig_at(SR, set)
}
fn slot(rig: &Rig, id: &str) -> f32 {
    rig.shared.viz.get(PLUGIN.def.meters.iter().find(|m| m.id == id).unwrap().slot)
}
fn click(secs: f32, sr: f32) -> Vec<f32> {
    let mut x = vec![0.0; (secs * sr) as usize];
    x[4800..4808].fill(0.5);
    x
}
fn hz(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}
const OCTAVES: f32 = 13.0;

#[test]
fn strings_are_in_tune() {
    let mut worst = 0.0f32;
    for sr in [44_100.0, 48_000.0, 96_000.0] {
        for (octave, root) in [(1.0, 4.0), (3.0, 9.0), (5.0, 7.0)] {
            let mut a = rig_at(sr, &[("scale", OCTAVES), ("voices", 3.0), ("octave", octave), ("root", root), ("decay", 6.0)]);
            let y = a.mono(&click(2.0, sr));
            for k in 0..3 {
                let note = 12 * (octave as i32 + 1 + k) + root as i32;
                if hz(note) > 5000.0 {
                    continue;
                }
                let got = partial_hz(&y[(0.3 * sr) as usize..], hz(note), 0.5, sr);
                let cents = 1200.0 * (got as f64 / hz(note) as f64).log2();
                worst = worst.max(cents.abs() as f32);
            }
        }
    }
    println!("tuning, E1 to G7 at three rates: worst {worst:.2} cents");
    assert!(worst < 1.0);
}

#[test]
fn decay_is_the_time_shown() {
    for want in [0.5f32, 3.0] {
        // One string alone at middle C is what the knob promises. The others are octaves above.
        let mut a = rig(&[("scale", OCTAVES), ("voices", 3.0), ("octave", 4.0), ("decay", want)]);
        let y = a.mono(&click(want + 1.0, SR));
        let at = |t: f32| db(goertzel(&y[(t * SR) as usize..][..9174], hz(60), SR));
        let (t0, t1) = (0.2, 0.2 + want * 0.6);
        let got = 60.0 * (t1 - t0) / (at(t0) - at(t1));
        println!("decay {want} s: {got:.3} s");
        assert!((got / want - 1.0).abs() < 0.05);
    }
}

/// The bars in the picture come from a formula; the strings must agree with it.
#[test]
fn overtones_last_as_drawn() {
    let bright = 0.4;
    let drawn: [f32; 6] = ct_sympathy::partial_decays(hz(60), 3.0, bright, SR);
    let y = rig(&[("scale", OCTAVES), ("voices", 3.0), ("octave", 4.0), ("decay", 3.0), ("brightness", bright)]).mono(&click(1.5, SR));
    // Odd partials only: the even ones are shared with the strings above.
    for n in [3usize, 5] {
        let at = |t: f32| db(goertzel(&y[(t * SR) as usize..][..9174], hz(60) * n as f32, SR));
        let got = 60.0 * 0.6 / (at(0.2) - at(0.8));
        println!("partial {n}: drawn {:.2} s, measured {got:.2} s", drawn[n - 1]);
        assert!((got / drawn[n - 1] - 1.0).abs() < 0.08);
    }
}

/// Exactly the note of a string, held: the case in which a resonator runs away.
#[test]
fn a_perfect_match_does_not_run_away() {
    let mut worst = -100.0f32;
    for note in [48, 60, 64, 79] {
        for amp in [0.02f32, 0.5] {
            let x = sine(hz(note), amp, SR, 4.0);
            let mut a = rig(&[("scale", 9.0), ("decay", 20.0), ("voices", 12.0)]);
            let y = a.mono(&x);
            let up = db(peak(&y) / amp);
            worst = worst.max(up);
        }
    }
    let mut a = rig(&[("scale", 9.0), ("decay", 2.0)]);
    let miss = db(rms(&a.mono(&sine(hz(66), 0.5, SR, 4.0))[96_000..]) / 0.354);
    println!("held note on a string: at most {worst:+.1} dB over the input; F# against C major {miss:+.1} dB");
    assert!(worst < 4.5 && miss < worst - 12.0);
}

#[test]
fn exciter_picks_attacks() {
    // A held chord tone with a soft start against repeated clicks.
    let mut held = sine(hz(60), 0.3, SR, 3.0);
    (0..24_000).for_each(|i| held[i] *= i as f32 / 24_000.0);
    let clicks: Vec<f32> = (0..144_000).map(|i| if i % 24_000 < 200 { 0.6 * (0.3 * i as f32).sin() } else { 0.0 }).collect();
    let level = |x: &[f32], e: f32| db(rms(&rig(&[("scale", 9.0), ("exciter", e)]).mono(x)[48_000..]));
    let (h0, h1, c0, c1) = (level(&held, 0.0), level(&held, 1.0), level(&clicks, 0.0), level(&clicks, 1.0));
    println!("exciter 0 to 100 %: held note {h0:.1} to {h1:.1} dB, clicks {c0:.1} to {c1:.1} dB");
    assert!(h1 < h0 - 15.0 && c1 > c0);
}

#[test]
fn shared_notes_survive_a_change_of_root() {
    let mut a = rig(&[("scale", 9.0), ("voices", 3.0), ("octave", 4.0), ("decay", 10.0)]);
    a.mono(&click(1.0, SR));
    // C major to A minor keeps C and E, drops G.
    let z = vec![0.0; 96_000];
    a.set(&[("root", 9.0), ("octave", 3.0), ("scale", 10.0)]);
    let y = a.mono(&z);
    let at = |note: i32, from: usize| db(goertzel(&y[from..][..24_000], hz(note), SR));
    let (c, g0, g1) = (at(60, 72_000) - at(60, 0), at(67, 0), at(67, 72_000));
    let step = y[..200].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max) / y[4800..9600].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    println!("after the change C falls {c:.1} dB in 1.5 s, G falls {:.1} dB; largest step at the change {step:.2} times the usual", g1 - g0);
    assert!(c > -12.0 && g1 - g0 < -50.0 && step < 2.0);
}

#[test]
fn nothing_aliases_and_nothing_is_added_at_rest() {
    let y = rig(&[("scale", 0.0), ("voices", 24.0), ("brightness", 1.0), ("octave", 4.0), ("decay", 0.5)]).mono(&sine(3011.0, 0.5, SR, 3.0));
    let floor = alias_floor_db(&y[96_000..], 3011.0, SR, 20_000.0);
    let quiet = peak(&rig(&[]).mono(&vec![0.0; 48_000]));
    println!("3 kHz through 24 strings: loudest thing that is not a harmonic {floor:.0} dB; silence in, {quiet} out");
    assert!(floor < -60.0 && quiet == 0.0);
}

#[test]
fn moving_controls_does_not_click() {
    let x = sine(hz(60), 0.3, SR, 0.5);
    let bend = |v: &[f32]| v.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    let still = {
        let mut a = rig(&[]);
        a.mono(&x);
        bend(&a.mono(&x))
    };
    for (id, v) in [("root", 7.0), ("scale", 1.0), ("voices", 24.0), ("decay", 0.2), ("brightness", 0.0), ("spread", 1.0), ("octave", 4.0), ("detune", 10.0), ("tuning", 445.0), ("struck_at", 0.4)] {
        let mut a = rig(&[]);
        a.mono(&x);
        let i = a.shared.index_of(id).unwrap();
        a.shared.store_plain(i, v);
        let got = bend(&a.mono(&x)) / still;
        println!("{id}: {got:.2}");
        assert!(got < 8.0, "{id} clicks: {got}");
    }
}

fn playing(secs: f32) -> Vec<f32> {
    let notes = [60, 64, 67, 72, 62, 69];
    (0..(secs * SR) as usize)
        .map(|i| {
            let t = i as f32 / SR;
            let k = (t / 0.4) as usize;
            let u = t - k as f32 * 0.4;
            let f = hz(notes[k % 6]);
            (1..8).map(|n| (std::f32::consts::TAU * f * n as f32 * t).sin() / n as f32).sum::<f32>() * (-u * 7.0).exp() * (u * 400.0).min(1.0) * 0.25
        })
        .collect()
}

#[test]
#[ignore = "writes a picture for looking at"]
fn preview() {
    let dir = screenshot_dir();
    for (name, dark, preset, time) in [("pedal", true, "Pedal down", 6), ("felt", false, "Felt under a voice", 30), ("glass", true, "Glass harp", 50)] {
        let mut a = Rig::new(&PLUGIN.def, SR);
        a.preset(preset);
        a.mono(&playing(2.9));
        println!("{preset}: strings {:.1} dB, input {:.1} dB, ringing {}", slot(&a, "strings_level"), slot(&a, "input_level"), slot(&a, "ringing"));
        let mut h = ct_ui::Headless::new(&PLUGIN, a.shared.clone(), dark, 2.0);
        for _ in 0..time {
            h.frame(vec![]);
        }
        h.save(&dir.join(format!("sympathy_preview_{name}.png"))).unwrap();
    }
}
