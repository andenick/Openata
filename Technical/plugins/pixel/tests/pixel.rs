use ct_core::{Note, Timed};
use ct_pixel::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// One plain channel: no echo, vibrato or filter in the way.
const BARE: &[(&str, f32)] = &[("echo", 0.0), ("vibrato", 0.0), ("tone", 20_000.0), ("sustain", 1.0), ("hit_shape", 0.0)];

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
#[test]
#[ignore = "for looking at"]
fn look() {
    for (k, p) in ["One-finger chords", "Glass menu", "Coin and laser", "Static drums"].into_iter().enumerate() {
        screenshot(&PLUGIN, Some(p), k % 2 == 0, &format!("pixel_look{k}.png"));
    }
}
#[test]
#[ignore = "numbers for setting levels"]
fn levels() {
    for p in [None].into_iter().chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let v: Vec<String> = [(48u8, 0.3f32), (48, 0.8), (60, 0.8), (72, 0.8), (84, 0.8)]
            .iter()
            .map(|&(k, v)| {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                if let Some(n) = p {
                    rig.preset(n);
                }
                let y = rig.note(k, v, 0.5, 0.9).0;
                format!("{:.1}/{:.1}", db(peak(&y)), db(rms(&y[..24_000])))
            })
            .collect();
        println!("{:<18} {}", p.unwrap_or("default"), v.join("  "));
    }
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn play(set: &[(&str, f32)], secs: f32, notes: &[Timed]) -> Vec<f32> {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(set);
    let z = vec![0.0; (SR * secs) as usize];
    rig.run(&z, &z, None, notes).0
}
fn hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
fn cents(x: &[f32], want: f32) -> f32 {
    1200.0 * (ct_dsp::measure::partial_hz(x, want, 0.9, SR) as f32 / want).log2()
}

/// Stepped waves are full of edges; none of them may alias. All pitched voices, three octaves.
#[test]
fn no_aliases_in_any_voice() {
    let mut worst = -200.0f32;
    for (voice, name) in [(0.0, "pulse"), (1.0, "stairs"), (2.0, "wave")] {
        for key in [60u8, 84, 101] {
            let y = play(&[BARE, &[("voice", voice), ("shape", 0.6)]].concat(), 2.2, &[on(0, key, 1.0)]);
            let a = ct_dsp::measure::alias_floor_db(&y[24_000..], hz(key), SR, 18_000.0);
            println!("{name} at {:.0} Hz: aliases at {a:.0} dB, off by {:+.2} cents", hz(key), cents(&y[24_000..], hz(key)));
            worst = worst.max(a);
        }
    }
    assert!(worst < -70.0);
}

/// Four bits mean sixteen levels in the wave memory.
#[test]
fn bits_are_levels() {
    let m = ct_pixel::chip::Memory::new();
    let count = |bits: f32| {
        let mut v: Vec<i32> = (0..=20).flat_map(|s| m.table(1, s as f32 / 20.0, bits)).map(|x| (x * 1e4).round() as i32).collect();
        v.sort_unstable();
        v.dedup();
        v.len()
    };
    let n = [count(1.0), count(2.0), count(4.0)];
    println!("1, 2 and 4 bits give {n:?} levels");
    assert_eq!(n, [2, 4, 16]);
}

/// Coarser steps and another stored wave are another colour, not another level.
#[test]
fn shape_and_bits_keep_the_level() {
    let level = |set: &[(&str, f32)]| {
        let y = play(&[&[("echo", 0.0), ("vibrato", 0.0), ("sustain", 0.45), ("decay", 200.0), ("hit_shape", 0.0)], set].concat(), 1.0, &[on(0, 55, 0.8)]);
        db(rms(&y[19_200..]))
    };
    for (voice, name, limit) in [(1.0, "Stairs", 2.5), (2.0, "Wave", 2.5)] {
        let shapes: Vec<f32> = (0..=14).map(|k| level(&[("voice", voice), ("shape", k as f32 / 14.0)])).collect();
        let bits: Vec<f32> = (0..=7).map(|k| level(&[("voice", voice), ("shape", 0.3), ("bits", 1.0 + k as f32)])).collect();
        let span = |v: &[f32]| v.iter().fold(f32::MIN, |a, b| a.max(*b)) - v.iter().fold(f32::MAX, |a, b| a.min(*b));
        println!("{name}: over Shape {:.1} dB {shapes:.1?}, over Bits {:.1} dB {bits:.1?}", span(&shapes), span(&bits));
        assert!(span(&shapes) < limit && span(&bits) < limit, "{name}");
    }
}

/// Short noise loops repeat at the played pitch.
#[test]
fn noise_loops_are_in_tune() {
    // Loops of 31 and 15 steps repeat once and twice per turn of the note.
    for (shape, ratio) in [(0.7, 1.0), (0.95, 2.0)] {
        let y = play(&[BARE, &[("voice", 3.0), ("shape", shape)]].concat(), 1.5, &[on(0, 57, 1.0)]);
        let c = cents(&y[12_000..], hz(57) * ratio);
        println!("loop at shape {shape}: {c:+.2} cents");
        assert!(c.abs() < 2.0);
    }
}

/// The arp at 15 Hz visits root, fourth and seventh semitone in turn, starting on the root.
#[test]
fn arp_plays_the_chord() {
    let y = play(&[BARE, &[("arp", 2.0), ("arp_speed", 3.0), ("shape", 0.0)]].concat(), 1.0, &[on(0, 60, 1.0)]);
    for (k, st) in [0, 4, 7, 0, 4].into_iter().enumerate() {
        let a = k * 3_200 + 300;
        let c = cents(&y[a..a + 2_800], hz(60 + st));
        println!("step {k}: {c:+.1} cents from +{st}");
        assert!(c.abs() < 12.0);
    }
    let y = play(&[BARE, &[("arp", 5.0), ("arp_speed", 0.0), ("shape", 0.0)]].concat(), 1.0, &[on(0, 60, 1.0), on(0, 67, 1.0)]);
    // Sixteenths at 120 bpm, sorted by pitch.
    let c = [cents(&y[300..5_900], hz(60)), cents(&y[6_300..11_900], hz(67)), cents(&y[12_300..17_900], hz(60))];
    println!("held keys in turn: {c:.1?} cents");
    assert!(c.iter().all(|c| c.abs() < 8.0));
}

#[test]
fn sweep_lands_on_time() {
    let y = play(&[BARE, &[("sweep", 24.0), ("sweep_time", 200.0)]].concat(), 1.0, &[on(0, 60, 1.0)]);
    let late = cents(&y[12_000..], hz(60));
    let half = 12.0 * (ct_dsp::measure::partial_hz(&y[4_300..5_300], hz(66), 4.0, SR) as f32 / hz(60)).log2();
    println!("24 semitones: {half:.1} left after 100 of 200 ms (want 6), {late:+.2} cents after it");
    assert!(late.abs() < 1.0 && (half - 6.0).abs() < 1.0);
}

#[test]
fn hard_hits_change_shape_and_level() {
    let at = |v: f32| {
        let y = play(&[("echo", 0.0)], 0.4, &[on(0, 60, v)]);
        let d: Vec<f32> = y.windows(2).map(|w| w[1] - w[0]).collect();
        (db(rms(&y)), db(rms(&d) / rms(&y)))
    };
    let (soft, hard) = (at(0.3), at(1.0));
    println!("hard against soft: {:+.1} dB louder, {:+.1} dB brighter", hard.0 - soft.0, hard.1 - soft.1);
    assert!(hard.0 - soft.0 > 5.0 && hard.1 - soft.1 > 2.0);
}

/// Two notes held, one pressed: vibrato on that one only. Bends are in tune.
#[test]
fn touch_is_per_note() {
    let sweep = |key: u8| (0..50).map(move |k| press(12_000 + k * 100, key, k as f32 / 49.0));
    let both = [on(0, 60, 0.8), on(0, 67, 0.8)];
    let run = |key: Option<u8>| {
        let mut ev = both.to_vec();
        ev.extend(key.into_iter().flat_map(sweep));
        play(&[BARE, &[("press", 1.0)]].concat(), 1.4, &ev)
    };
    let (still, moved) = (run(None), run(Some(67)));
    let line = |x: &[f32], k: u8| db(ct_dsp::measure::goertzel(&x[24_000..], hz(k), SR) as f32);
    let (low, high) = (line(&moved, 60) - line(&still, 60), line(&moved, 67) - line(&still, 67));
    println!("pressing the upper note spreads its line by {high:.1} dB, the lower note changes by {low:+.2} dB");
    assert!(low.abs() < 0.3 && high < -4.0);
    let step = |x: &[f32]| x[12_000..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&moved) / step(&still);
    let bent = play(BARE, 1.0, &[on(0, 60, 0.8), Timed { at: 4_800, note: Note::Bend { semis: 7.0, ch: 0, key: Some(60) } }]);
    let c = cents(&bent[12_000..], hz(67));
    println!("largest step while pressing {ratio:.2} times that of the held notes; bend off by {c:+.2} cents");
    assert!(ratio < 1.1 && c.abs() < 1.0);
}

#[test]
fn echo_comes_back_in_time() {
    let set = [BARE, &[("echo", 1.0), ("sustain", 0.0), ("decay", 30.0), ("echo_time", 3.0)]].concat();
    let y = play(&set, 1.2, &[on(0, 72, 1.0), off(2_000, 72)]);
    // A dotted eighth at 120 bpm is 18,000 samples; the first repeat is on the left.
    let start = y[9_000..].iter().position(|v| v.abs() > 0.01).unwrap_or(0) + 9_000;
    let first = y.iter().position(|v| v.abs() > 0.01).unwrap_or(0);
    println!("echo after {} samples, want 18000", start - first);
    assert!((start as i32 - first as i32 - 18_000).abs() < 60);
}
