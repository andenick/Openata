use ct_core::{Note, Timed};
use ct_rudiment::PLUGIN;
use ct_rudiment::recipe::{CLAP, CLOSED, CYMBAL, KICK, OPEN, RIM, SNARE, TOM, pad};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// The kit without room, luck or clipping, one drum at a time.
const BARE: &[(&str, f32)] = &[("room", 0.0), ("human", 0.0), ("drive", 0.0), ("width", 0.0)];

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}
#[test]
#[ignore = "for looking at"]
fn look() {
    for (k, p) in ["Struck metal", "Round machine", "Tight and dry"].into_iter().enumerate() {
        screenshot(&PLUGIN, Some(p), k % 2 == 0, &format!("rudiment_look{k}.png"));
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
fn centroid(x: &[f32]) -> f32 {
    let s = ct_dsp::measure::spectrum(x);
    let bin = SR as f64 / x.len() as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for (i, m) in s.iter().enumerate() {
        a += i as f64 * bin * m * m;
        b += m * m;
    }
    (a / b.max(1e-30)) as f32
}
fn t60(x: &[f32]) -> f32 {
    // Time to fall 40 dB from the peak of 5 ms windows, scaled to 60.
    let w: Vec<f32> = x.chunks(240).map(|c| db(peak(c))).collect();
    let (at, top) = w.iter().enumerate().fold((0, -200.0f32), |a, (i, v)| if *v > a.1 { (i, *v) } else { a });
    let end = w.iter().rposition(|v| *v > top - 40.0).unwrap_or(at);
    (end - at) as f32 * 5.0 * 1.5
}
fn pitch(x: &[f32]) -> f32 {
    let z: Vec<f32> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    (z.len() - 1) as f32 * SR / (z[z.len() - 1] - z[0])
}

#[test]
#[ignore = "numbers for setting levels"]
fn levels() {
    for p in [None].into_iter().chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let v: Vec<String> = [36, 37, 38, 39, 40, 43, 48, 42, 44, 46, 49, 51, 53, 56]
            .iter()
            .map(|&k| {
                let mut rig = Rig::new(&PLUGIN.def, SR);
                if let Some(n) = p {
                    rig.preset(n);
                }
                let y = rig.note(k, 0.8, 0.1, 2.5).0;
                if p.is_none() {
                    let soft = Rig::new(&PLUGIN.def, SR).note(k, 0.3, 0.1, 2.5).0;
                    println!("key {k}: peak {:.1}, soft {:.1}, t60 {:.0} ms, centre {:.0} Hz, soft {:.0} Hz", db(peak(&y)), db(peak(&soft)), t60(&y), centroid(&y), centroid(&soft));
                }
                format!("{:.0}", db(peak(&y)))
            })
            .collect();
        println!("{:<16} {}", p.unwrap_or("default"), v.join(" "));
    }
}

#[test]
fn pads_follow_the_drum_map() {
    let drums: Vec<usize> = (36..52).map(|k| pad(k).drum).collect();
    assert_eq!(drums, [KICK, RIM, SNARE, CLAP, SNARE, TOM, CLOSED, TOM, CLOSED, TOM, OPEN, TOM, TOM, CYMBAL, TOM, CYMBAL]);
    assert_eq!((pad(60).drum, pad(20).drum), (pad(44).drum, pad(36).drum), "other octaves repeat the pads");
    let mut last = 0.0;
    for key in [41, 43, 45, 47, 48, 50] {
        let y = play(&[BARE, &[("snap", 0.0), ("material", 0.0), ("drop", 0.0)]].concat(), 0.4, &[on(0, key, 0.8)]);
        let hz = pitch(&y[2_400..12_000]);
        println!("tom on {key}: {hz:.0} Hz");
        assert!(hz > last * 1.08);
        last = hz;
    }
}

/// Closed and pedal hat stop the open one; with Choke off they do not.
#[test]
fn hats_choke() {
    let after = |choke: f32, key: u8| {
        let set = [BARE, &[("choke", choke), ("closed_level", -36.0)]].concat();
        let y = play(&set, 0.6, &[on(0, 46, 0.9), on(9_600, key, 0.1)]);
        db(rms(&y[9_600 + 1_920..9_600 + 6_000]))
    };
    let (open, closed, pedal, off) = (after(1.0, 36), after(1.0, 42), after(1.0, 44), after(0.0, 42));
    println!("40 ms after a closed hat the open one is {:.0} dB down, pedal {:.0} dB, without choke {:.0} dB", closed - off, pedal - off, off - open);
    assert!(closed < off - 25.0 && pedal < off - 25.0);
}

/// Every drum changes colour, not only level, with how hard it is hit.
#[test]
fn hard_hits_are_brighter() {
    for key in [36u8, 38, 39, 41, 42, 46, 49, 51] {
        let at = |v: f32| {
            let y = play(BARE, 0.25, &[on(0, key, v)]);
            // Slope against level: the share of high frequencies, in the first 60 ms.
            let slope: Vec<f32> = y[..2_880].windows(2).map(|w| w[1] - w[0]).collect();
            (db(peak(&y)), db(rms(&slope) / rms(&y[..2_880])))
        };
        let (soft, hard) = (at(0.25), at(1.0));
        let (level, colour) = (hard.0 - soft.0, hard.1 - soft.1);
        println!("key {key}: {level:+.1} dB, highs {colour:+.1} dB more than that");
        assert!(level > 8.0 && colour > 1.0, "key {key}");
    }
}

#[test]
fn kick_settles_in_tune_and_length_is_monotonic() {
    let set = [BARE, &[("snap", 0.0), ("material", 0.0), ("kick_length", 4.0), ("level", -12.0)]].concat();
    let y = play(&set, 1.0, &[on(0, 36, 0.8)]);
    let cents = 1200.0 * (pitch(&y[14_400..40_000]) / 47.0).log2();
    let times: Vec<f32> = [0.4, 1.0, 2.0].map(|l| t60(&play(&[BARE, &[("kick_length", l)]].concat(), 3.0, &[on(0, 36, 0.8)]))).to_vec();
    println!("kick rests {cents:+.1} cents from 47 Hz; rings {times:.0?} ms at length 40, 100, 200 %");
    assert!(cents.abs() < 5.0 && times[0] < times[1] && times[1] < times[2]);
}

#[test]
fn hitting_again_does_not_click() {
    let set = [BARE, &[("snap", 0.0), ("material", 0.0), ("tom_length", 3.0), ("drop", 0.0)]].concat();
    let once = play(&set, 0.6, &[on(0, 45, 0.9)]);
    let twice = play(&set, 0.6, &[on(0, 45, 0.9), on(9_330, 45, 0.9)]);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&twice) / step(&once);
    println!("largest step at a second hit {ratio:.2} times that of the first");
    assert!(ratio < 3.0);
}

/// Two pads held, one pressed: only that one rolls, in sixteenths, as loud as the finger presses.
#[test]
fn a_pressed_pad_rolls_alone_and_in_time() {
    let set = [BARE, &[("closed_length", 0.4), ("kick_length", 0.2)]].concat();
    let hits = |v: f32| {
        let y = play(&set, 2.0, &[on(0, 36, 0.8), on(0, 42, 0.8), press(3_000, 42, v), press(51_000, 42, 0.0)]);
        let loud = |k: usize| peak(&y[k * 6_000..k * 6_000 + 1_500]);
        let early = peak(&y[4 * 6_000 - 1_500..4 * 6_000 - 60]);
        ((0..16).filter(|k| loud(*k) > 3e-3).collect::<Vec<_>>(), db(loud(5)), early, centroid(&y[5 * 6_000..5 * 6_000 + 1_500]))
    };
    let (soft, hard) = (hits(0.2), hits(1.0));
    println!("hits on sixteenths {:?}, {:.0} dB softly, {:.0} dB pressed; {:.0} Hz is the hat, not the kick", hard.0, soft.1, hard.1, hard.3);
    assert_eq!(hard.0, (0..9).collect::<Vec<_>>());
    assert!(hard.1 - soft.1 > 6.0 && hard.2 < 3e-3 && hard.3 > 3_000.0);
}

#[test]
fn pressure_bends_and_damps_one_pad() {
    let quiet = [BARE, &[("snap", 0.0), ("material", 0.0), ("tom_length", 4.0), ("drop", 0.0), ("press", 1.0)]].concat();
    let set = |to: f32| [&quiet[..], &[("press_to", to)]].concat();
    let sweep = |key: u8| (0..60).map(move |k| press(9_600 + k * 80, key, k as f32 / 59.0));
    let run = |to: f32, pressed: Option<u8>| {
        let mut ev = vec![on(0, 45, 0.9)];
        ev.extend(pressed.into_iter().flat_map(sweep));
        play(&set(to), 0.6, &ev)
    };
    let still = run(1.0, None);
    let bent = run(1.0, Some(45));
    let up = 12.0 * (pitch(&bent[17_000..24_000]) / pitch(&still[17_000..24_000])).log2();
    let step = |x: &[f32]| x[9_600..].windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let ratio = step(&bent) / step(&still);
    let damped = db(rms(&run(2.0, Some(45))[17_000..]) / rms(&still[17_000..]));
    println!("full pressure bends {up:+.2} semitones, largest step {ratio:.2} times (pitch alone gives 2); damp takes {damped:.0} dB");
    assert!((up - 12.0).abs() < 0.15 && ratio < 2.4 && damped < -20.0);
    let other = run(1.0, Some(50));
    let diff = peak(&other.iter().zip(&still).map(|(a, b)| a - b).collect::<Vec<_>>());
    assert!(diff < 1e-6, "pressure on another pad leaked {diff}");
}

/// Moving out to the edge opens the closed hat.
#[test]
fn slide_opens_the_hat() {
    let ring = |v: f32| t60(&play(&[BARE, &[("slide", 1.0)]].concat(), 1.2, &[on(0, 42, 0.8), Timed { at: 1, note: Note::Timbre { v, ch: 0, key: Some(42) } }]));
    let (shut, open) = (ring(0.0), ring(1.0));
    println!("closed hat rings {shut:.0} ms in the middle, {open:.0} ms at the edge");
    assert!(open > 3.0 * shut);
}

#[test]
fn drive_is_level_matched() {
    let level = |d: f32| {
        let ev: Vec<Timed> = (0..8).map(|k| on(k * 12_000, [36, 42, 38, 42][k as usize % 4], 0.8)).collect();
        rms(&play(&[("drive", d)], 2.0, &ev))
    };
    let change = db(level(24.0) / level(0.0));
    println!("24 dB of drive changes the level by {change:+.1} dB");
    assert!(change.abs() < 4.0);
}

/// The room follows the hit instead of drowning it.
#[test]
fn room_stays_behind_the_drums() {
    let run = |room: f32, key: u8| play(&[("human", 0.0), ("drive", 0.0), ("room", room)], 1.5, &[on(0, key, 0.8)]);
    for key in [38, 42] {
        let dry = run(0.0, key);
        let share = |room: f32| db(rms(&run(room, key).iter().zip(&dry).map(|(a, b)| a - b).collect::<Vec<_>>()) / rms(&dry));
        let (small, full) = (share(0.16), share(1.0));
        println!("key {key}: room is {small:.1} dB against the drum at 16 %, {full:.1} dB at 100 %");
        assert!((-24.0..-8.0).contains(&small) && (-6.0..8.0).contains(&full));
    }
}

/// A long, high, pure tom through heavy drive: what is not a harmonic of it is alias.
#[test]
fn alias_floor_of_the_drive() {
    let set = [BARE, &[("snap", 0.0), ("material", 0.0), ("drop", 0.0), ("tom_length", 4.0), ("length", 3.0), ("tom_tune", 24.0), ("tune", 12.0), ("drive", 24.0), ("velocity", 0.0)]].concat();
    let y = play(&set, 1.4, &[on(0, 50, 0.8)]);
    let f0 = 131.0 * 2f32.powf((7.0 + 36.0) / 12.0);
    let a = ct_dsp::measure::alias_floor_db(&y[14_400..], f0, SR, 16_000.0);
    println!("{f0:.0} Hz tom with 24 dB of drive: aliases at {a:.0} dB");
    assert!(a < -50.0);
}
