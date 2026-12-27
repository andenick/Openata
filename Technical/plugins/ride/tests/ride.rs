use ct_dsp::measure::thd;
use ct_ride::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("breaths", 0.0)]).set(v);
    rig
}
fn amp(d: f32) -> f32 {
    10f32.powf(d / 20.0)
}
fn lufs(x: &[f32]) -> f32 {
    let mut m = ct_dsp::meter::LoudnessMeter::new();
    m.prepare(SR);
    x.iter().for_each(|v| m.tick(*v, *v));
    m.integrated().unwrap_or(-99.0)
}
/// A sung-like tone: harmonics of `hz` with syllables of `len` seconds, 80 ms apart.
fn voice(hz: f32, secs: f32, level: f32, len: f32) -> Vec<f32> {
    let (on, gap) = (len * SR, 0.08 * SR);
    (0..(secs * SR) as usize)
        .map(|i| {
            let t = i as f32 / SR;
            let p = i as f32 % (on + gap);
            let env = (p / (0.015 * SR)).min(1.0) * ((on - p) / (0.03 * SR)).clamp(0.0, 1.0);
            let v: f32 = (1..9).map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / (k * k) as f32).sum();
            amp(level) * env * v
        })
        .collect()
}
fn breath(secs: f32, level: f32) -> Vec<f32> {
    let (mut rng, mut last) = (Rng(3), 0.0);
    let n = (secs * SR) as usize;
    (0..n)
        .map(|i| {
            let w = rng.bipolar();
            let y = w - last;
            last = w;
            amp(level) * y * (std::f32::consts::PI * i as f32 / n as f32).sin()
        })
        .collect()
}

#[test]
fn steady_sound_lands_on_the_target() {
    for level in [-34.0, -8.0] {
        let x = sine(1000.0, amp(level), SR, 6.0);
        let y = rig(&[("target", -20.0), ("range", 24.0), ("amount", 1.0), ("speed", 40.0)]).mono(&x);
        let got = lufs(&y[144_000..]);
        println!("in {:.1}, out {got:.2} LUFS, want -20", lufs(&x[144_000..]));
        assert!((got + 20.0).abs() < 0.1);
    }
}

/// Phrases at very different levels: how far apart are they before and after?
#[test]
fn phrases_end_up_level() {
    let levels = [-14.0, -26.0, -18.0, -30.0, -16.0, -24.0];
    let x: Vec<f32> = levels.iter().flat_map(|l| {
        let mut v = voice(180.0, 2.0, *l, 0.3);
        v.extend(vec![0.0; 19_200]);
        v
    }).collect();
    let spread = |y: &[f32]| {
        let l: Vec<f32> = y.chunks(115_200).map(|p| lufs(&p[..96_000])).collect();
        l.iter().fold(-99.0f32, |a, b| a.max(*b)) - l.iter().fold(99.0f32, |a, b| a.min(*b))
    };
    let before = spread(&x);
    let mut last = 99.0;
    for (speed, look) in [(5.0, 0.0), (18.0, 0.0), (70.0, 60.0)] {
        let mut g = rig(&[("target", -20.0), ("range", 14.0), ("amount", 1.0), ("speed", speed), ("lookahead", look)]);
        let after = spread(&g.mono(&x));
        println!("phrases {before:.1} LU apart before, {after:.1} LU after at {speed} dB/s and {look} ms look ahead");
        assert!(after < last);
        last = after;
    }
    assert!(before > 15.0 && last < 2.5);
}

#[test]
fn fader_moves_at_the_stated_speed() {
    let mut x = sine(1000.0, amp(-20.0), SR, 2.0);
    x.extend(sine(1000.0, amp(-32.0), SR, 3.0));
    let y = rig(&[("target", -20.0), ("range", 24.0), ("amount", 1.0), ("speed", 6.0), ("window", 80.0)]).mono(&x);
    let g = |s: f32| {
        let i = (s * SR) as usize;
        db(rms(&y[i..i + 960])) - db(rms(&x[i..i + 960]))
    };
    let speed = g(3.3) - g(2.3);
    println!("moves {speed:.2} dB in a second, want 6");
    assert!((speed - 6.0).abs() < 0.1);
}

/// In a pause with room noise, the fader must rest, not lift the noise.
#[test]
fn rests_in_pauses() {
    let mut rng = Rng(9);
    let mut x = voice(180.0, 3.0, -30.0, 0.3);
    x.extend((0..96_000).map(|_| amp(-62.0) * rng.bipolar()));
    let mut g = rig(&[("target", -20.0), ("range", 12.0), ("speed", 40.0), ("gate", -50.0)]);
    // Just after the last word has died away.
    let cut = 144_000 + 9_600;
    g.mono(&x[..cut]);
    let word = g.shared.viz.get(0);
    g.mono(&x[cut..]);
    let after = g.shared.viz.get(0);
    println!("fader {word:+.2} dB at the end of the phrase, {after:+.2} dB after 2 s of noise");
    assert!(word > 5.0 && (after - word).abs() < 0.5);
    assert_eq!(g.shared.viz.get(4), 0.0);
}

#[test]
fn breaths_stay_down_while_words_come_up() {
    let mut x = vec![];
    for _ in 0..4 {
        x.extend(voice(180.0, 1.2, -26.0, 0.3));
        x.extend(vec![0.0; 4_800]);
        x.extend(breath(0.4, -38.0));
        x.extend(vec![0.0; 4_800]);
    }
    let cycle = x.len() / 4;
    let gains = |b: f32| {
        let y = rig(&[("breaths", b), ("range", 12.0), ("amount", 1.0), ("speed", 40.0)]).mono(&x);
        let part = |from: usize, len: usize| {
            let i = 3 * cycle + from;
            db(rms(&y[i..i + len])) - db(rms(&x[i..i + len]))
        };
        // How long the breath sounds before it is turned down at all.
        let late = (0..20).position(|k| part(62_400 + k * 960, 960) < 0.0).map_or(400, |k| k * 20);
        (part(9_600, 40_000), part(62_400 + 9_600, 7_200), part(62_400, 19_200), late)
    };
    let (off, on) = (gains(0.0), gains(1.0));
    let below = db(rms(&x[4_800..9_600])) - db(rms(&x[62_400 + 7_200..62_400 + 12_000]));
    println!("breaths {below:.1} dB below the words");
    println!("words {:+.1} dB and breaths {:+.1} dB at 0 %, words {:+.1} dB and breaths {:+.1} dB at 100 %", off.0, off.1, on.0, on.1);
    println!("over the whole 400 ms breath {:+.1} dB; turned down after {} ms", on.2, on.3);
    assert!((on.0 - off.0).abs() < 0.7);
    assert!((on.1 + 12.0).abs() < 1.0 && off.1 > 3.0 && on.3 <= 120);
}

/// An "s" is made of highs too, but it is louder than a breath and must stay.
#[test]
fn esses_are_not_breaths() {
    let mut x = vec![];
    for _ in 0..4 {
        x.extend(voice(180.0, 0.6, -20.0, 0.6));
        x.extend(breath(0.14, -25.0));
    }
    let run = |b: f32| rig(&[("breaths", b), ("range", 6.0)]).mono(&x);
    let (off, on) = (run(0.0), run(1.0));
    let cycle = x.len() / 4;
    let part = 3 * cycle + 28_800..4 * cycle;
    let loss = db(rms(&on[part.clone()])) - db(rms(&off[part]));
    let below = db(rms(&x[9_600..19_200])) - db(rms(&x[28_800 + 2_400..28_800 + 4_800]));
    println!("an s {below:.1} dB below the vowel changes by {loss:.2} dB with Breaths at 100 %");
    assert!(loss.abs() < 1.0);
}

#[test]
fn range_zero_is_the_input() {
    let (l, r) = music(SR, 1.0, 4);
    for look in [0.0, 80.0] {
        let mut g = rig(&[("range", 0.0), ("lookahead", look)]);
        let lat = g.engine.latency();
        let y = g.run(&l, &r, None, &[]);
        let e = (lat..l.len()).map(|i| (y.0[i] - l[i - lat]).abs()).fold(0.0f32, f32::max);
        println!("look ahead {look} ms, latency {lat}: error {e:.1e}");
        assert!(e < 1e-6);
    }
}

#[test]
fn follows_the_mix_and_copes_without_it() {
    let x = sine(1000.0, amp(-20.0), SR, 6.0);
    let v = [("target", -20.0), ("follow", 0.5), ("range", 12.0), ("amount", 1.0), ("speed", 40.0)];
    let gain = |mix: Option<f32>| {
        let mut g = rig(&v);
        let m = mix.map(|d| sine(1000.0, amp(d), SR, 6.0));
        g.run(&x, &x, m.as_ref().map(|m| (m.as_slice(), m.as_slice())), &[]);
        (g.shared.viz.get(0), g.shared.viz.get(6))
    };
    let (quiet, loud, none) = (gain(Some(-28.0)), gain(Some(-12.0)), gain(None));
    println!("mix at -28: {:+.2} dB, at -12: {:+.2} dB, none: {:+.2} dB", quiet.0, loud.0, none.0);
    assert!((quiet.0 + 4.0).abs() < 0.1 && (loud.0 - 4.0).abs() < 0.1);
    assert!(none.0.abs() < 0.05 && none.1 == 2.0);
}

/// Even at full speed on a low note, moving the level must not bend the wave.
#[test]
fn adds_no_distortion() {
    let x = sine(80.0, 0.3, SR, 4.0);
    let y = rig(&[("speed", 100.0), ("window", 80.0), ("amount", 1.0), ("range", 24.0)]).mono(&x);
    let d = db(thd(&y[96_000..], 80.0, SR, 6));
    println!("distortion of 80 Hz at top speed {d:.0} dB");
    assert!(d < -70.0);
}

#[test]
fn average_level_is_a_usable_target() {
    let mut x = voice(180.0, 4.0, -20.0, 0.4);
    x.extend(vec![0.0; 96_000]);
    x.extend(voice(180.0, 4.0, -20.0, 0.4));
    let mut g = rig(&[]);
    g.mono(&x);
    let (got, want) = (g.shared.viz.get(2), lufs(&x));
    println!("average_level {got:.1}, integrated loudness {want:.1} LUFS");
    assert!((got - want).abs() < 1.5);
}

/// More views for people working on the picture: `CT_SCREENSHOTS=dir cargo test -- --ignored views`.
#[test]
#[ignore]
fn views() {
    for p in PLUGIN.def.presets {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.preset(p.name);
        let x: Vec<f32> = [-16.0, -28.0, -20.0].iter().flat_map(|l| {
            let mut v = voice(180.0, 1.1, *l, 0.25);
            v.extend(vec![0.0; 4_800]);
            v.extend(breath(0.3, -36.0));
            v.extend(vec![0.0; 4_800]);
            v
        }).collect();
        rig.mono(&x);
        let mut h = ct_ui::Headless::new(&PLUGIN, rig.shared.clone(), true, 2.0);
        (0..6).for_each(|_| _ = h.frame(vec![]));
        h.save(&screenshot_dir().join(format!("ride_{}.png", p.name.replace(' ', "_")))).unwrap();
    }
}
