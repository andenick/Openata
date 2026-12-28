use ct_core::{Note, Timed};
use ct_palm::PLUGIN;
use ct_palm::skin::{SKIN, bessel, ratio};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
const BARE: &[(&str, f32)] = &[("room", 0.0), ("human", 0.0), ("drive", 0.0), ("width", 0.0), ("give", 0.0)];

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
#[test]
#[ignore = "for looking at"]
fn look() {
    for (k, p) in ["Singing skins", "Courtyard circle", "Frame and jingles"].into_iter().enumerate() {
        screenshot(&PLUGIN, Some(p), k % 2 == 0, &format!("palm_look{k}.png"));
    }
}
#[test]
#[ignore = "numbers for setting levels"]
fn levels() {
    for p in [None].into_iter().chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let v: Vec<String> = [(36u8, 0.8f32), (48, 0.15), (48, 0.5), (48, 0.8), (48, 1.0), (60, 0.5), (60, 0.8), (60, 1.0), (72, 0.8), (84, 0.8)]
            .iter()
            .map(|&(k, v)| {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                if let Some(n) = p {
                    rig.preset(n);
                }
                let y = rig.note(k, v, 0.5, 1.5).0;
                format!("{k}@{v}: {:.0}, {:.0} ms, {:.0} Hz |", db(peak(&y)), t60(&y), centroid(&y))
            })
            .collect();
        println!("{:<18} {}", p.unwrap_or("default"), v.join(" "));
    }
}
fn press(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Pressure { v, ch: 0, key: Some(key) } }
}
fn slide(at: u32, key: u8, v: f32) -> Timed {
    Timed { at, note: Note::Timbre { v, ch: 0, key: Some(key) } }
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
/// The spectrum is windowed, which would hide the first milliseconds of a hit. Silence in front
/// puts them in the middle of the window.
fn onset(x: &[f32]) -> Vec<f32> {
    let mut v = vec![0.0; x.len()];
    v.extend_from_slice(x);
    v
}
fn centroid(x: &[f32]) -> f32 {
    let x = &onset(x)[..];
    let s = ct_dsp::measure::spectrum(x);
    let bin = SR as f64 / x.len() as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for (i, m) in s.iter().enumerate() {
        a += i as f64 * bin * m * m;
        b += m * m;
    }
    (a / b.max(1e-30)) as f32
}
/// Time to fall 40 dB from the peak of 5 ms windows, scaled to 60.
fn t60(x: &[f32]) -> f32 {
    let w: Vec<f32> = x.chunks(240).map(|c| db(peak(c))).collect();
    let (at, top) = w.iter().enumerate().fold((0, -200.0f32), |a, (i, v)| if *v > a.1 { (i, *v) } else { a });
    let end = w.iter().rposition(|v| *v > top - 40.0).unwrap_or(at);
    (end - at) as f32 * 5.0 * 1.5
}

/// The shapes must vanish at the rim, or the numbers they are made of are wrong.
#[test]
fn skin_is_held_at_the_rim() {
    let worst = SKIN.iter().fold(0.0f32, |a, &(m, z)| a.max(bessel(m, z).abs()));
    println!("largest rim movement {worst:.6}; J0(1) = {:.6} (0.765198)", bessel(0, 1.0));
    assert!(worst < 1e-3 && (bessel(0, 1.0) - 0.765_198).abs() < 1e-5);
}

#[test]
fn overtones_are_where_the_skin_puts_them() {
    for skin in [0.0, 1.0] {
        let y = play(&[BARE, &[("skin", skin), ("ring", 4.0), ("stroke", 2.0), ("slap", 0.0), ("hand", 1.0), ("body", 0.0)]].concat(), 1.6, &[on(0, 60, 0.6)]);
        let c: Vec<f32> = [0usize, 1, 2, 4]
            .iter()
            .map(|&k| {
                let want = hz(60) * ratio(k, skin);
                1200.0 * (ct_dsp::measure::partial_hz(&y[2_400..], want, 0.4, SR) as f32 / want).log2()
            })
            .collect();
        println!("Overtones at {skin}: first, second, third and fifth mode off by {c:.1?} cents");
        assert!(c.iter().all(|c| c.abs() < 6.0));
    }
}

/// Soft, firm and hard hits and a finger at the top of the pad give four different strokes.
#[test]
fn hand_chooses_the_stroke() {
    let run = |v: f32, s: f32| {
        let y = play(&[BARE, &[("slide", 0.5)]].concat(), 1.2, &[on(0, 48, v), slide(0, 48, s)]);
        // Share of the first 30 ms above 1 kHz.
        let m = ct_dsp::measure::spectrum(&onset(&y[..1_440]));
        let bin = 1_000 * 2_880 / 48_000;
        let sum = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>().max(1e-30);
        (centroid(&y[..9_600]), t60(&y), db(peak(&y)), 10.0 * (sum(&m[bin..]) / sum(&m)).log10())
    };
    let (mute, open, slap, bass) = (run(0.15, 0.0), run(0.6, 0.0), run(1.0, 0.0), run(0.6, 1.0));
    for (n, s) in [("mute", mute), ("open", open), ("slap", slap), ("bass", bass)] {
        println!("{n}: centre {:.0} Hz, rings {:.0} ms, peak {:.1} dBFS, attack above 1 kHz {:.0} dB", s.0, s.1, s.2, s.3);
    }
    assert!(mute.1 < 0.4 * open.1 && slap.0 > 1.8 * open.0 && slap.3 > open.3 + 10.0 && bass.0 < 0.8 * open.0 && slap.1 < open.1);
}

/// On the pad layout both hands play the same skin: a mute stops an open tone.
#[test]
fn pads_share_a_skin() {
    let set = [BARE, &[("layout", 1.0), ("ring", 2.0)]].concat();
    // Pad 36 is the low drum by touch, 44 its mute, 47 the high drum's mute.
    let late = |second: u8| {
        let y = play(&set, 0.8, &[on(0, 36, 0.6), off(4_800, 36), on(9_600, second, 0.2)]);
        db(rms(&y[21_600..31_200]))
    };
    let (same, other) = (late(44), late(47));
    println!("0.25 s after a mute the low drum is at {same:.0} dB; after a mute on the high drum at {other:.0} dB");
    assert!(same < other - 20.0);
}

/// Two drums ring, one is leaned on. The other must not care, and nothing may click.
#[test]
fn palm_bends_only_its_drum() {
    let set = [BARE, &[("ring", 4.0), ("press", 1.0), ("press_to", 1.0), ("stroke", 2.0), ("slap", 0.0)]].concat();
    let run = |key: Option<u8>, notes: &[Timed]| {
        let mut ev = notes.to_vec();
        ev.extend(key.into_iter().flat_map(|k| (0..50).map(move |i| press(9_600 + i * 96, k, i as f32 / 49.0))));
        play(&set, 1.4, &ev)
    };
    let both = [on(0, 48, 0.7), on(0, 55, 0.7)];
    let (still, bent) = (run(None, &both), run(Some(55), &both));
    let line = |x: &[f32], f: f32| db(ct_dsp::measure::goertzel(&x[24_000..], f, SR) as f32);
    let other = line(&bent, hz(48)) - line(&still, hz(48));
    let one = run(Some(55), &both[1..]);
    let got = 12.0 * (ct_dsp::measure::partial_hz(&one[24_000..], hz(67), 0.9, SR) as f32 / hz(55)).log2();
    let step = |x: &[f32]| x[9_600..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&one) / step(&run(None, &both[1..]));
    println!("full pressure bends {got:+.2} semitones; the other drum changes by {other:+.2} dB; largest step {ratio:.2} times (pitch alone gives 2)");
    assert!((got - 12.0).abs() < 0.05 && other.abs() < 0.5 && ratio < 2.2);
}

#[test]
fn rubbing_sustains() {
    let set = [BARE, &[("press_to", 4.0), ("press", 0.9)]].concat();
    let level = |p: f32| {
        let y = play(&set, 2.0, &[on(0, 48, 0.4), press(4_800, 48, p)]);
        db(rms(&y[48_000..]))
    };
    let (none, half, full) = (level(0.0), level(0.5), level(1.0));
    println!("one second in: {none:.0} dB without pressure, {half:.1} dB with half, {full:.1} dB with full");
    assert!(none < -70.0 && (-32.0..-8.0).contains(&full) && full > half + 4.0);
}

/// A hit on a ringing skin adds to it. The step of the sound must stay that of a hit.
#[test]
fn hitting_again_does_not_click() {
    let set = [BARE, &[("slap", 0.0), ("ring", 3.0), ("stroke", 2.0)]].concat();
    let y = play(&set, 0.8, &[on(0, 48, 0.8), off(2_000, 48), on(11_111, 48, 0.8)]);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let r = step(&y[11_000..]) / step(&y[..11_000]);
    println!("largest step at a second hit {r:.2} times that of the first");
    assert!(r < 1.6);
}

/// Every pad of the pad layout sounds, on its own drum.
#[test]
fn all_sixteen_pads_sound() {
    let peaks: Vec<f32> = (36..52).map(|k| db(peak(&play(&[("layout", 1.0)], 0.3, &[on(0, k, 0.7)])))).collect();
    println!("pads from C1: {peaks:.0?} dBFS");
    assert!(peaks.iter().all(|p| *p > -34.0));
}

/// Hands push one way only. The speaker must still come back to the middle, however fast they are.
#[test]
fn rolls_and_mallets_leave_no_offset() {
    let mut worst = -200.0f32;
    for (what, set) in [
        ("a roll in thirty-seconds", vec![("press_to", 3.0), ("press", 0.6), ("roll", 4.0)]),
        ("soft mallets that damp", vec![("skin", 0.0), ("hand", 0.0), ("tune", -7.0), ("press_to", 2.0), ("press", 1.0)]),
    ] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&set);
        let o = db(pressed(&mut rig, false).offset);
        println!("{what}: offset {o:.0} dB under the sound");
        worst = worst.max(o);
    }
    assert!(worst < -24.0);
}

/// A slap cracks: high tones of the rim, not a burst of hiss.
#[test]
fn slaps_crack() {
    let y = play(&[BARE, &[("stroke", 3.0)]].concat(), 0.6, &[on(0, 48, 1.0)]);
    let s = ct_dsp::measure::spectrum(&y[240..240 + 2_048]);
    let at = |f: f32| (f * 2_048.0 / SR) as usize;
    // How far the rim modes stand above what lies between them, 5 to 47 ms after the hit.
    let edge: Vec<f32> = [12, 13, 14]
        .iter()
        .map(|&k| {
            let f = hz(48) * ratio(k, 0.45);
            let near = s[at(f) - 3..=at(f) + 3].iter().copied().fold(0.0, f64::max);
            let mut floor: Vec<f64> = s[at(f * 0.86)..at(f * 0.93)].iter().chain(&s[at(f * 1.08)..at(f * 1.15)]).copied().collect();
            floor.sort_by(f64::total_cmp);
            db((near / floor[floor.len() / 2]) as f32)
        })
        .collect();
    println!("rim modes stand {edge:.0?} dB above the hiss of a slap");
    assert!(edge.iter().all(|e| *e > 6.0));
}
