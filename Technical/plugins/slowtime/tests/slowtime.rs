use ct_slowtime::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// One bar at 120 bpm.
const BAR: usize = 96_000;
const LAT: usize = 16;

fn rig(values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(values);
    r
}
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}
/// Hann-windowed amplitude at `hz`.
fn tone(x: &[f32], hz: f32) -> f32 {
    let n = x.len() as f64;
    let (mut c, mut s) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let p = std::f64::consts::TAU * hz as f64 * i as f64 / SR as f64;
        c += w * *v as f64 * p.cos();
        s += w * *v as f64 * p.sin();
    }
    (2.0 * (c * c + s * s).sqrt() / n) as f32
}

/// Processor time spent by this thread, in seconds; other programs do not count.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 1e-9
}
#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// The states a user will see besides the two standard ones, written when CT_SHOTS is set.
#[test]
fn extra_views() {
    if std::env::var_os("CT_SHOTS").is_some() {
        let (x, _) = music(SR, 10.0, 1);
        let mut r = Rig::new(&PLUGIN.def, SR);
        let t = cpu();
        r.mono(&x);
        println!("processor time {:.1} %", (cpu() - t) * 10.0);
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), true, &format!("slowtime_x{k}.png"));
        }
    }
}

#[test]
fn untouched_at_full_speed_and_at_mix_zero() {
    let (l, r) = music(SR, 5.0, 4);
    for v in [&[("speed", 1.0)][..], &[("speed", 1.0), ("mix", 0.5)], &[("mix", 0.0)], &[("mix", 0.0), ("low_bypass", 200.0), ("tone", 1.0)]] {
        let mut rig = rig(v);
        assert_eq!(rig.engine.latency(), LAT);
        let out = rig.run(&l, &r, None, &[]);
        let e = worst(&out.0[LAT..], &l).max(worst(&out.1[LAT..], &r));
        println!("{v:?}: residual {:.0} dBFS", db(e));
        assert!(db(e) < -120.0);
    }
}

#[test]
fn speed_automation_returns_to_the_present() {
    let (l, r) = music(SR, 12.0, 11);
    for block in [37, 256] {
        let mut tape = rig(&[]);
        tape.preset("Every other bar in half").block = block;
        let (a, b) = tape.run(&l, &r, None, &[]);
        for bar in 0..6 {
            let from = bar * BAR + 2400;
            let to = (bar + 1) * BAR - 2400;
            let err = |x: &[f32], y: &[f32]| worst(&x[from..to], &y[from + LAT..to + LAT]);
            let e = db(err(&l, &a).max(err(&r, &b)));
            assert!(if bar % 2 == 0 { e < -120.0 } else { e > -30.0 }, "block {block}, bar {bar}: {e} dBFS");
        }
    }
}

#[test]
fn missing_history_plays_live_until_a_whole_window_is_available() {
    let (x, _) = music(SR, 2.0, 15);
    for (speed, reverse) in [(2.0, 0.0), (1.0, 1.0), (1.5, 1.0)] {
        let mut tape = rig(&[("speed", speed), ("reverse", reverse), ("window", 1.0)]);
        for beat in [0.0, 0.5] {
            tape.engine.reset();
            tape.transport.beat = beat;
            let y = tape.mono(&x);
            let first = if beat == 0.0 { 24_000 } else { 36_000 };
            assert!(db(worst(&x[..first - 1600], &y[LAT..])) < -120.0, "{speed}, {reverse}, beat {beat}");
            assert!(peak(&y[first + 1600..first + 8000]) > 0.01);
            assert!(worst(&x[first + 1600..first + 8000], &y[first + 1600 + LAT..]) > 0.01);
        }
    }
}

/// Half speed must be an exact octave, with nothing audible where interpolation leaves images.
#[test]
fn half_speed_is_a_clean_octave() {
    let mut rig = rig(&[("window", 5.0)]);
    let y = rig.mono(&sine(9000.0, 0.5, SR, 3.0));
    let y = &y[24_000..24_000 + 96_000];
    let (want, image) = (tone(y, 4500.0), tone(y, 24_000.0 - 4500.0));
    let near = [4499.0, 4501.0].map(|f| tone(y, f));
    println!("level {:+.3} dB, image {:.1} dB, 1 Hz off {:.0} dB", db(want / 0.5), db(image / want), db(near[0].max(near[1]) / want));
    assert!(db(want / 0.5).abs() < 0.05 && db(image / want) < -80.0);
    // A Hann window over 2 s is 36 dB down or more 1 Hz away if the pitch is exact.
    assert!(near.iter().all(|v| db(v / want) < -40.0));
}

/// Double speed folds back what would land above Nyquist unless it is filtered first.
#[test]
fn double_speed_does_not_alias() {
    let run = |hz: f32| {
        let mut rig = rig(&[("speed", 2.0), ("window", 5.0)]);
        rig.mono(&sine(hz, 0.5, SR, 12.0))[9 * 48_000 + 24_000..].to_vec()
    };
    let y = run(18_000.0);
    let alias = db(tone(&y[..96_000], 12_000.0) / 0.5);
    let pass = db(tone(&run(4000.0)[..96_000], 8000.0) / 0.5);
    println!("18 kHz at double speed folds to {alias:.1} dB; 4 kHz arrives at {pass:+.2} dB");
    assert!(alias < -60.0 && pass.abs() < 0.2);
}

/// Same bar in, same bar out: a pattern may not drift against the song.
#[test]
fn repeats_exactly_with_the_bar() {
    let (l, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = l.iter().cycle().take(5 * BAR).copied().collect();
    for v in [&[][..], &[("reverse", 1.0), ("window", 1.0)], &[("speed", 2.0), ("window", 2.0)], &[("speed", 0.667)], &[("auto_stop", 1.0)]] {
        let y = rig(v).mono(&x);
        let e = worst(&y[2 * BAR + LAT..3 * BAR + LAT], &y[3 * BAR + LAT..4 * BAR + LAT]);
        println!("{v:?}: bars differ by {:.0} dBFS", db(e));
        assert!(db(e) < -80.0);
    }
}

/// The blend ends on the beat, so the hit that starts a window keeps its attack.
#[test]
fn downbeats_keep_their_attack() {
    let mut x = vec![0.0f32; 4 * BAR];
    for b in 0..4 {
        // A burst starting on every bar at full level.
        for i in 0..480 {
            x[b * BAR + i] = 0.8 * (i as f32 * 0.4).cos();
        }
    }
    for fade in [1.0, 50.0, 250.0] {
        let y = rig(&[("crossfade", fade)]).mono(&x);
        let hit = peak(&y[2 * BAR + LAT - 8..2 * BAR + LAT + 24]);
        println!("crossfade {fade} ms: first 0.5 ms of the bar at {:+.2} dB", db(hit / 0.8));
        assert!(db(hit / 0.8) > -0.5);
    }
}

#[test]
fn reverse_plays_the_beat_backwards() {
    let (l, _) = music(SR, 4.0, 8);
    let y = rig(&[("reverse", 1.0), ("window", 1.0), ("speed", 1.0), ("crossfade", 5.0)]).mono(&l);
    // Beat 3 should be beat 2 from its end to its start.
    let (from, beat) = (3 * 24_000, 24_000);
    let e = (200..beat - 1200).fold(0.0f32, |m, i| m.max((y[from + LAT + i] - l[from - i]).abs()));
    println!("largest difference from a true reversal {:.0} dBFS", db(e));
    assert!(db(e) < -80.0);
}

#[test]
fn brakes_in_time_and_returns_on_the_bar() {
    let x = sine(1000.0, 0.5, SR, 6.0);
    let y = rig(&[("speed", 1.0), ("auto_stop", 1.0), ("stop_time", 3.0)]).mono(&x);
    // The last half note of bar 2: loud before, slowing, silent at the very end, full on the next bar.
    let end = 2 * BAR + LAT;
    let level = |at: usize| db(peak(&y[at..at + 240]) / 0.5);
    let (before, last, after) = (level(end - BAR / 2 - 480), level(end - 480 - 96), level(end + 2));
    // Halfway through a linear brake the pitch is half.
    let mid = end - BAR / 4;
    let ups = y[mid - 1200..mid + 1200].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / 0.05;
    println!("before {before:+.1} dB, 12 to 7 ms before the bar {last:.0} dB, next bar {after:+.1} dB, {ups:.0} Hz halfway");
    assert!(before.abs() < 0.1 && last < -30.0 && after > -0.5 && (ups - 500.0).abs() < 25.0);
}

/// Jumps, wraps, stops and knob moves on a steady tone may not click. What remains is the bend in
/// the wave where its speed changes; a bare cut in the same place measures about -10 dB.
#[test]
fn nothing_clicks() {
    let x = sine(220.0, 0.5, SR, 6.0);
    // What a click would excite: everything far above the tone.
    let hiss = |y: &[f32]| {
        let mut hp = [ct_dsp::filter::Svf::new(), ct_dsp::filter::Svf::new()];
        hp.iter_mut().for_each(|f| {
            f.prepare(SR);
            f.set(ct_dsp::filter::SvfMode::Highpass, 6000.0, 0.707, 0.0);
        });
        let [a, b] = &mut hp;
        db(y.iter().map(|v| b.tick(a.tick(*v))).skip(2000).fold(0.0f32, |m, v| m.max(v.abs())) / 0.5)
    };
    for v in [&[("window", 1.0)][..], &[("window", 1.0), ("speed", 2.0)], &[("reverse", 1.0), ("window", 2.0)], &[("reverse", 1.0), ("window", 1.0), ("speed", 1.5)], &[("auto_stop", 1.0)]] {
        let y = rig(v).mono(&x);
        let y = &y[50_000..]; // measure the established repeats after the first live window
        println!("{v:?}: {:.0} dB above 6 kHz", hiss(y));
        assert!(hiss(y) < -50.0);
    }
    let mut rig = rig(&[("window", 2.0)]);
    let mut y = vec![];
    let moves = [("speed", 1.0), ("reverse", 1.0), ("speed", 2.0), ("stop", 1.0), ("window", 1.0), ("stop", 0.0), ("reverse", 0.0), ("speed", 0.25), ("low_bypass", 300.0), ("window", 4.0), ("mix", 0.4)];
    for (k, part) in x.chunks(24_000).enumerate() {
        if let Some((id, v)) = moves.get(k) {
            let i = rig.shared.index_of(id).unwrap();
            rig.shared.store_plain(i, *v);
        }
        y.extend(rig.mono(part));
    }
    println!("while switching everything: {:.0} dB above 6 kHz", hiss(&y));
    assert!(hiss(&y) < -50.0);
}

#[test]
fn low_bypass_keeps_the_bass_at_pitch() {
    let mut rig = rig(&[("low_bypass", 200.0)]);
    let x: Vec<f32> = sine(50.0, 0.4, SR, 6.0).iter().zip(sine(2000.0, 0.2, SR, 6.0)).map(|(a, b)| a + b).collect();
    let y = &rig.mono(&x)[BAR + 24_000..BAR + 24_000 + 48_000];
    let (low, slowed, high, left) = (db(tone(y, 50.0) / 0.4), db(tone(y, 25.0) / 0.4), db(tone(y, 1000.0) / 0.2), db(tone(y, 2000.0) / 0.2));
    println!("50 Hz {low:+.2} dB, its slowed copy {slowed:.0} dB, 2 kHz an octave down {high:+.2} dB, original 2 kHz {left:.0} dB");
    assert!(low.abs() < 0.3 && slowed < -40.0 && high.abs() < 0.3 && left < -60.0);
}

/// Looping one bar in the host must sound like the same bars played on: this is how most people
/// will hear it.
#[test]
fn survives_a_song_loop() {
    let (l, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = l.iter().cycle().take(4 * BAR).copied().collect();
    for v in [&[][..], &[("reverse", 1.0)], &[("speed", 2.0), ("window", 2.0)], &[("auto_stop", 1.0)]] {
        let on = rig(v).mono(&x);
        let mut r = rig(v);
        r.block = 240;
        let mut looped = vec![];
        for bar in x.chunks(BAR) {
            r.transport.beat = 0.0;
            looped.extend(r.mono(bar));
        }
        let e = worst(&on[BAR..], &looped[BAR..]);
        println!("{v:?}: looping differs from playing on by {:.0} dBFS", db(e));
        assert!(db(e) < -70.0);
    }
}
