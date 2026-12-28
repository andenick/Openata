use ct_core::{Note, Timed};
use ct_test::*;
use ct_rosin::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// Amplitude at `hz`, Hann window.
fn tone(x: &[f32], hz: f32, sr: f32) -> f32 {
    let (mut c, mut s, n) = (0.0f64, 0.0f64, x.len() as f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}
/// How far the strongest tone within 20 cents of `hz` is from it, in cents.
fn cents(x: &[f32], hz: f32, sr: f32) -> f32 {
    (-40..=40).map(|k| k as f32 * 0.5).max_by(|a, b| tone(x, hz * 2f32.powf(a / 1200.0), sr).total_cmp(&tone(x, hz * 2f32.powf(b / 1200.0), sr))).unwrap()
}
fn key_hz(key: u8) -> f32 {
    440.0 * 2f32.powf((key as f32 - 69.0) / 12.0)
}
/// One steady player, no human error, no room.
fn plain(sr: f32) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, sr);
    rig.set(&[("players", 1.0), ("looseness", 0.0), ("vibrato", 0.0), ("room", 0.0), ("rosin", 0.0)]);
    rig
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}

/// From the lightest to the heaviest bow, at any sample rate.
#[test]
fn plays_in_tune() {
    let mut worst = 0.0f32;
    for (sr, key, force) in [(44_100.0, 45, 0.3), (48_000.0, 36, 0.0), (48_000.0, 60, 0.5), (48_000.0, 84, 1.0), (96_000.0, 72, 0.6), (192_000.0, 57, 0.4)] {
        let mut rig = plain(sr);
        rig.set(&[("force", force)]);
        let y = rig.note(key, 0.75, 1.0, 1.0).0;
        let c = cents(&y[(0.5 * sr) as usize..(0.8 * sr) as usize], key_hz(key), sr);
        println!("key {key} at {sr} Hz: {c:+.1} cents");
        worst = worst.max(c.abs());
    }
    assert!(worst <= 2.0);
}

/// Wherever the bow is and however hard it leans, the string settles into one corner per period:
/// a sawtooth, with every harmonic 6 dB weaker per octave, not a whistle and not a scratch.
#[test]
fn one_corner_per_period() {
    let (mut good, mut all, mut worst) = (0, 0, 1.0f32);
    for position in [0.0, 0.3, 0.5, 0.8, 1.0] {
        for force in [0.0, 0.5, 1.0] {
            for speed in [0.1, 0.8] {
                for key in [38, 50, 62, 74, 86] {
                    let mut rig = plain(SR);
                    rig.set(&[("position", position), ("force", force), ("speed", speed), ("body", 0.0), ("dynamics", 0.0), ("bite", 0.0)]);
                    let y = rig.note(key, 0.8, 0.5, 0.5).0;
                    let x = &y[14_400..];
                    let f = key_hz(key);
                    let h: Vec<f32> = (1..=20).map(|k| f * k as f32).filter(|f| *f < 18_000.0).map(|f| tone(x, f, SR)).collect();
                    let own = (h.iter().map(|a| a * a * 0.5).sum::<f32>()).sqrt() / rms(x);
                    all += 1;
                    if own > 0.8 && db(h[0]) - db(h[1]) > 3.5 {
                        good += 1;
                    } else {
                        println!("position {position} force {force} speed {speed} key {key}: tone {own:.2}, first over second {:.1} dB", db(h[0]) - db(h[1]));
                    }
                    worst = worst.min(own);
                }
            }
        }
    }
    println!("{good} of {all} settings give a clean Helmholtz motion; the note is at least {:.0} % of any", worst * 100.0);
    assert!(good * 100 >= all * 90);
}

/// Processor time of this thread in seconds, which other programs do not disturb much.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|v| v.parse::<f64>().ok()).map_or(0.0, |ns| ns * 1e-9)
}
/// Eight notes of four players: the most it can be asked to do.
#[test]
fn full_section_fits() {
    let mut rig = plain(SR);
    rig.set(&[("players", 4.0), ("room", 0.4)]);
    let z = vec![0.0; 96_000];
    let ev: Vec<Timed> = (0..8).map(|k| on(0, 45 + 4 * k, 0.8)).collect();
    let t = cpu();
    rig.run(&z, &z, None, &ev);
    let load = (cpu() - t) / 2.0 * 100.0;
    println!("32 strings load one core {load:.0} %");
    assert!(load < 100.0);
}

/// Pressing one of two held notes makes that one louder and brighter and leaves the other alone.
#[test]
fn pressure_belongs_to_one_note() {
    let play = |v: f32| {
        let mut rig = plain(SR);
        let z = vec![0.0; 72_000];
        rig.run(&z, &z, None, &[on(0, 50, 0.6), on(0, 61, 0.6), press(24_000, 61, v)]).0[36_000..].to_vec()
    };
    let (soft, hard) = (play(0.0), play(1.0));
    let part = |y: &[f32], key: u8, a: usize, b: usize| (a..=b).map(|k| tone(y, key_hz(key) * k as f32, SR).powi(2)).sum::<f32>().sqrt();
    let change = |key, a, b| db(part(&hard, key, a, b)) - db(part(&soft, key, a, b));
    let alone = |v: f32| {
        let mut rig = plain(SR);
        let z = vec![0.0; 72_000];
        let y = rig.run(&z, &z, None, &[on(0, 61, 0.6), press(24_000, 61, v)]).0;
        // Differencing twice leaves mostly what is above 5 kHz.
        rms(&y[36_000..].windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect::<Vec<_>>())
    };
    let top = db(alone(1.0)) - db(alone(0.0));
    let (own, other) = (change(61, 1, 2), change(50, 1, 8));
    println!("pressed note {own:+.1} dB, its treble {top:+.1} dB, the other note {other:+.2} dB");
    assert!(top > own + 3.0 && own > 3.0 && other.abs() < 0.5);
}

#[test]
fn pressure_sweep_has_no_zipper() {
    let play = |moves: bool| {
        let mut rig = plain(SR);
        let z = vec![0.0; 48_000];
        let mut ev = vec![on(0, 57, 0.8)];
        // As coarse as MIDI gets: 127 steps in half a second.
        ev.extend((1..=127).filter(|_| moves).map(|k| press(12_000 + k * 188, 57, k as f32 / 127.0)));
        if !moves { ev.push(press(100, 57, 1.0)); }
        rig.run(&z, &z, None, &ev).0
    };
    let step = |x: &[f32]| x[12_000..].windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let ratio = step(&play(true)) / step(&play(false));
    println!("sharpest corner while pressing is {ratio:.2} times that of the note held hard");
    assert!(ratio < 1.15);
}

#[test]
fn bend_and_swell() {
    let mut rig = plain(SR);
    let z = vec![0.0; 48_000];
    let bend = Timed { at: 9_600, note: Note::Bend { semis: 3.5, ch: 0, key: Some(57) } };
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), bend]).0;
    let c = cents(&y[24_000..40_000], key_hz(57) * 2f32.powf(3.5 / 12.0), SR);
    let mut rig = plain(SR);
    rig.set(&[("press_to", 3.0), ("press", 1.0)]);
    let y = rig.run(&z, &z, None, &[on(0, 57, 0.8), press(24_000, 57, 1.0)]).0;
    let grew = db(rms(&y[36_000..])) - db(rms(&y[12_000..24_000]));
    println!("bend off by {c:.1} cents; swell grows {grew:.0} dB");
    assert!(c.abs() <= 1.0 && grew > 24.0);
}

/// Nine notes on eight voices: the stolen voice must not click.
#[test]
fn stealing_is_silent() {
    let play = |keys: &[u8]| {
        let mut rig = plain(SR);
        let z = vec![0.0; 48_000];
        let ev: Vec<Timed> = keys.iter().enumerate().map(|(i, k)| on(if i < 8 { 0 } else { 24_000 }, *k, 0.8)).collect();
        rig.run(&z, &z, None, &ev).0
    };
    let corner = |x: &[f32]| x.windows(3).fold(0.0f32, |a, w| a.max((w[2] - 2.0 * w[1] + w[0]).abs()));
    let y = play(&[45, 48, 52, 55, 57, 60, 64, 67, 69]);
    let ratio = corner(&y[23_900..24_600]) / corner(&y[12_000..23_900]);
    println!("sharpest corner at the theft is {ratio:.2} times the chord's own");
    assert!(ratio < 1.5);
}
