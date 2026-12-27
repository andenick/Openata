use ct_dsp::measure;
use ct_lantern::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
/// One test at a time: the standard battery measures load by the clock, and these tests are heavy.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
const SR: f32 = 48_000.0;

fn rig(sr: f32, extra: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, sr);
    r.set(&[("mix", 1.0), ("swell", 0.0), ("duck", 0.0), ("low_cut", 20.0)]).set(extra);
    r
}
/// A chord with a kick-free, steady level.
fn chord(secs: f32) -> Vec<f32> {
    let v: Vec<Vec<f32>> = [220.0, 277.2, 329.6, 440.0].iter().map(|f| sine(*f, 0.1, SR, secs)).collect();
    (0..v[0].len()).map(|i| v.iter().map(|x| x[i]).sum()).collect()
}
fn tail_db(y: &[f32], secs: f32) -> f32 {
    db(rms(&y[y.len() - (secs * SR) as usize..]))
}

#[test]
fn standard() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    ct_test::standard(&PLUGIN);
}

#[test]
fn dry_is_untouched_at_mix_zero() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let (l, r) = music(SR, 1.0, 4);
    let mut g = Rig::new(&PLUGIN.def, SR);
    g.set(&[("mix", 0.0)]);
    let y = g.run(&l, &r, None, &[]);
    let err = y.0.iter().zip(&l).chain(y.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("mix 0 error {err:.1e}");
    assert!(err < 1e-6);
}

#[test]
fn every_interval_is_in_tune() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let base = [("detune", 0.0), ("motion", 0.0), ("amount", 1.0), ("climb", 0.0), ("damping", 0.0), ("decay", 2.0)];
    let mut worst = 0.0f32;
    for (k, semis) in [-12.0, -5.0, 5.0, 7.0, 12.0, 19.0, 24.0f32].into_iter().enumerate() {
        let mut g = rig(SR, &base);
        g.set(&[("interval", k as f32)]);
        let y = g.mono(&sine(440.0, 0.3, SR, 3.5));
        let y = &y[y.len() - 96_000..];
        let want = 440.0 * 2f32.powf(semis / 12.0);
        let got = measure::partial_hz(y, want, 0.03 * want, SR);
        let left = db(measure::goertzel(y, 440.0, SR)) - db(measure::goertzel(y, want, SR));
        println!("{semis:+} semitones: {:+.2} cents, the original pitch is at {left:.0} dB", measure::cents(got, want));
        worst = worst.max(measure::cents(got, want).abs());
        assert!(left < -40.0);
    }
    assert!(worst < 2.0);
}

#[test]
fn climb_sets_how_high_it_goes() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    // One sine meets a random gain in a reverb; the mean over several does not.
    let steps = |climb: f32| {
        let roots = [196.0, 207.7, 220.0, 233.1, 246.9, 261.6];
        let x: Vec<Vec<f32>> = roots.iter().map(|f| sine(*f, 0.05, SR, 4.0)).collect();
        let x: Vec<f32> = (0..x[0].len()).map(|i| x.iter().map(|v| v[i]).sum()).collect();
        let y = rig(SR, &[("detune", 0.0), ("motion", 0.0), ("amount", 1.0), ("climb", climb), ("damping", 0.0)]).mono(&x);
        let y = &y[y.len() - 48_000..];
        [2.0, 4.0, 8.0, 16.0].map(|k: f32| db(roots.iter().map(|f| measure::goertzel(y, f * k, SR).powi(2)).sum::<f32>().sqrt()))
    };
    let (once, some, all) = (steps(0.0), steps(0.6), steps(1.0));
    println!("octaves above 220 Hz at Climb 0, 60, 100 %: {once:.1?} {some:.1?} {all:.1?} dBFS");
    assert!(once[1] < once[0] - 40.0 && some[1] < some[0] && some[2] < some[1] && all[2] > some[2] + 4.0);
}

#[test]
fn level_holds_over_the_settings() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let x = chord(3.5);
    let input = db(rms(&x));
    let mut all = vec![];
    for (name, set) in [
        ("default", vec![]),
        ("Decay 0.5 s", vec![("decay", 0.5)]),
        ("Decay 30 s", vec![("decay", 30.0)]),
        ("Amount 0", vec![("amount", 0.0)]),
        ("Amount 100 %", vec![("amount", 1.0)]),
        ("Climb 100 %", vec![("climb", 1.0)]),
        ("Fifth", vec![("interval", 3.0)]),
        ("Octave down", vec![("interval", 0.0)]),
        ("Two octaves", vec![("interval", 6.0)]),
        ("Two intervals", vec![("second", 4.0), ("blend", 0.5)]),
        ("Size 0", vec![("size", 0.0)]),
    ] {
        let v = tail_db(&rig(SR, &set).mono(&x), 2.0) - input;
        println!("{name}: reverb {v:+.1} dB against the source");
        all.push(v);
    }
    let (lo, hi) = all.iter().fold((99.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(lo > -9.0 && hi < 4.0, "{lo} {hi}");
}

#[test]
fn plain_tail_is_smooth_and_decays_on_time() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    for sr in [44_100.0, SR, 96_000.0] {
        let mut x = vec![0.0; (6.0 * sr) as usize];
        x[0] = 0.9;
        let y = rig(sr, &[("amount", 0.0), ("decay", 3.0), ("motion", 0.0), ("damping", 0.0)]).mono(&x);
        let got: Vec<f32> = [500.0, 1000.0, 2000.0].iter().map(|&f| measure::rt60_band(&y, sr, f) / 3.0).collect();
        println!("{sr} Hz: RT60 at 0.5, 1, 2 kHz over Decay {got:.3?}");
        assert!(got.iter().all(|v| (v - 1.0).abs() < 0.08));
        if sr == SR {
            for ms in [20, 30, 45, 60, 90, 120] {
                let s = &y[(ms - 10) * 48..(ms + 10) * 48];
                let sd = rms(s);
                let d = s.iter().filter(|v| v.abs() > sd).count() as f32 / s.len() as f32 / 0.3173;
                println!("echo density at {ms} ms {d:.2}");
                assert!(ms < 60 || d > 0.8);
            }
            // Bins of a tail as smooth as noise spread 5.6 dB rms.
            let s = measure::spectrum(&y[9_600..9_600 + 65_536]);
            let hz = SR / 65_536.0;
            let v: Vec<f64> = (0..400).map(|k| 300.0 * (4000.0f64 / 300.0).powf(k as f64 / 400.0)).map(|f| 20.0 * s[(f as f32 / hz) as usize].max(1e-12).log10()).collect();
            let m = v.iter().sum::<f64>() / v.len() as f64;
            let spread = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
            println!("bins spread {spread:.2} dB (noise 5.6)");
            assert!(spread < 8.0);
        }
    }
}

#[test]
fn the_loudest_settings_stay_bounded_and_die() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let (l, r) = music(SR, 3.0, 9);
    for (interval, second) in [(4.0, 0.0), (2.0, 3.0), (0.0, 5.0)] {
        let mut g = rig(SR, &[("interval", interval), ("second", second), ("blend", 0.5), ("climb", 1.0), ("amount", 1.0), ("decay", 6.0), ("damping", 0.0)]);
        let loud = l.iter().map(|x| x * 2.0).collect::<Vec<_>>();
        let y = g.run(&loud, &r, None, &[]);
        let pk = db(peak(&y.0));
        let z = g.mono(&vec![0.0; (12.0 * SR) as usize]);
        let after = tail_db(&z, 1.0);
        println!("interval {interval} with {second}, all at full: peak {pk:.1} dBFS, 12 s later {after:.0} dBFS");
        assert!(pk < 3.0 && after < -45.0);
    }
}

#[test]
fn swell_hides_the_attack_but_lets_fast_notes_in() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let hits = |gap: f32| -> Vec<f32> {
        let n = (gap * SR) as usize;
        sine(330.0, 0.4, SR, 6.0).iter().enumerate().map(|(i, v)| v * (-((i % n) as f32) / SR * 3.0).exp() * ((i % n) as f32 / 48.0).min(1.0)).collect()
    };
    let start = |ms: f32| {
        let y = rig(SR, &[("swell", ms), ("decay", 1.0), ("amount", 0.0)]).mono(&hits(3.0));
        // Second note: the first 60 ms against the loudest moment.
        let env: Vec<f32> = y[144_000..240_000].chunks(960).map(|c| db(rms(c))).collect();
        let top = env.iter().fold(-99.0f32, |a, b| a.max(*b));
        (env[..3].iter().fold(-99.0f32, |a, b| a.max(*b)) - top, env.iter().position(|v| *v > top - 3.0).unwrap_or(0) * 20)
    };
    let (a, b) = (start(0.0), start(800.0));
    println!("first 60 ms against the peak: {:.1} dB without swell, {:.1} dB with 800 ms; full after {} and {} ms", a.0, b.0, a.1, b.1);
    assert!(b.0 < -18.0 && b.1 > 200);
    let level = |ms: f32| tail_db(&rig(SR, &[("swell", ms)]).mono(&hits(0.25)), 3.0);
    let lost = level(2000.0) - level(0.0);
    println!("notes every 250 ms through a 2 s swell: {lost:.1} dB");
    assert!(lost > -9.0);
}

#[test]
fn hold_keeps_the_tail() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = rig(SR, &[("motion", 0.0), ("climb", 0.0)]);
    g.mono(&chord(3.0));
    g.set(&[("hold", 1.0)]);
    let y = g.mono(&vec![0.0; (9.0 * SR) as usize]);
    let (a, b) = (db(rms(&y[48_000..144_000])), tail_db(&y, 2.0));
    println!("held tail: {a:.1} dBFS after 2 s, {b:.1} dBFS after 8 s");
    assert!((a - b).abs() < 1.0);
}

#[test]
fn duck_steps_back_and_returns() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let run = |v: f32| {
        let mut x = chord(3.0);
        x.resize(5 * 48_000, 0.0);
        rig(SR, &[("duck", v), ("duck_return", 200.0), ("decay", 8.0)]).mono(&x)
    };
    let (a, b) = (run(0.0), run(12.0));
    let at = |k: std::ops::Range<usize>| db(rms(&b[k.clone()])) - db(rms(&a[k]));
    let (during, gap) = (at(96_000..144_000), at(192_000..240_000));
    println!("12 dB duck: {during:.1} dB while playing, {gap:.1} dB in the gap");
    assert!((during + 12.0).abs() < 1.5 && gap > -1.0);
}

#[test]
fn changes_do_not_click() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let x = sine(220.0, 0.3, SR, 0.5);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    for (id, v) in [("interval", 3.0), ("second", 4.0), ("amount", 1.0), ("climb", 1.0), ("size", 0.2), ("decay", 0.7), ("damping", 1.0), ("hold", 1.0), ("motion", 1.0), ("detune", 30.0)] {
        let mut g = rig(SR, &[]);
        g.mono(&sine(220.0, 0.3, SR, 3.0));
        let calm = step(&g.mono(&x));
        let i = g.shared.index_of(id).expect("parameter");
        g.shared.store_plain(i, v);
        let ratio = step(&g.mono(&x)) / calm;
        println!("{id} to {v}: largest step {ratio:.2} times the steady one");
        assert!(ratio < 2.5);
    }
}
