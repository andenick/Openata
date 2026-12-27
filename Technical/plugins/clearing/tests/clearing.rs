use ct_clearing::{PLUGIN, space::*};
use ct_dsp::measure::{self, rt60_band};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
/// One test at a time: the standard battery measures load by the clock, and these tests are heavy.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
const SR: f32 = 48_000.0;
/// Reverb alone, without the parts that colour or move it.
const PLAIN: &[(&str, f32)] = &[("mix", 1.0), ("duck", 0.0), ("low_cut", 20.0), ("high_cut", 20_000.0), ("pre_delay", 0.0), ("damping", 0.0), ("bass_decay", 1.0), ("early", 0.0), ("motion", 0.3)];

fn rig(sr: f32, extra: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, sr);
    r.set(PLAIN).set(extra);
    r
}
fn impulse(sr: f32, secs: f32) -> Vec<f32> {
    let mut x = vec![0.0; (sr * secs) as usize];
    x[0] = 1.0;
    x
}
fn noise(secs: f32) -> Vec<f32> {
    measure::white_noise((SR * secs) as usize, 0.25, 5)
}
/// Abel and Huang's normalised echo density: 1 when the reverb is as dense as Gaussian noise.
fn density(ir: &[f32], at_ms: usize) -> f32 {
    let (at, w) = (at_ms * 48, 480);
    let s = &ir[at.saturating_sub(w)..at + w];
    let sd = rms(s);
    s.iter().filter(|v| v.abs() > sd).count() as f32 / s.len() as f32 / 0.3173
}
fn largest_step(x: &[f32]) -> f32 {
    x.windows(2).fold(0.0, |a, w| a.max((w[1] - w[0]).abs()))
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
    let mut rig = Rig::new(&PLUGIN.def, SR);
    rig.set(&[("mix", 0.0)]);
    let y = rig.run(&l, &r, None, &[]);
    let err = y.0.iter().zip(&l).chain(y.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("mix 0 error {err:.1e}");
    assert!(err < 1e-6);
}

/// A room must be dense within 100 ms (research test R3); a good one much sooner.
#[test]
fn echoes_are_dense_at_once() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    for (name, size, decay, by) in [("small", 0.15, 0.6, 20), ("default", 0.45, 1.8, 50), ("hall", 0.85, 3.2, 100)] {
        let ir = rig(SR, &[("size", size), ("decay", decay)]).mono(&impulse(SR, 1.0));
        let first = (10..300).find(|&ms| density(&ir, ms) >= 0.9).unwrap_or(999);
        let later: Vec<f32> = (by..300).step_by(20).map(|ms| density(&ir, ms)).collect();
        let low = later.iter().fold(9.0f32, |a, b| a.min(*b));
        println!("{name}: density 0.9 at {first} ms, never below {low:.2} after {by} ms");
        assert!(first <= by && low > 0.8);
    }
}

/// Coarse: third-octave energy of the impulse response against its mean. Fine: spread of the spectrum
/// inside each third octave late in the tail, which is 5.6 dB for noise and rises when modes ring alone.
#[test]
fn tail_has_no_colour_of_its_own() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    for (name, size, decay) in [("small", 0.15, 0.6), ("default", 0.45, 1.8), ("hall", 0.85, 3.2)] {
        let ir = rig(SR, &[("size", size), ("decay", decay)]).mono(&impulse(SR, decay * 1.5));
        let from = (0.1 * SR) as usize;
        let flat: Vec<f32> = ir[from..].iter().enumerate().map(|(i, v)| v * 10f32.powf(3.0 * i as f32 / SR / decay)).collect();
        let late = measure::spectrum(&flat);
        let bands: Vec<f64> = (0..19).map(|k| 100.0 * 2f64.powf(k as f64 / 3.0)).collect();
        let cut = |s: &[f64], n: usize, f: f64| {
            let hz = SR as f64 / n as f64;
            s[(f * 0.891 / hz) as usize..(f * 1.122 / hz) as usize].to_vec()
        };
        // Energy by band straight from the response, unwindowed.
        let energy: Vec<f64> = bands
            .iter()
            .map(|&f| {
                let n = 24;
                let e: f64 = (0..n).map(|k| measure::response(&ir, (f * (0.89 + 0.23 * k as f64 / n as f64)) as f32, SR).norm_sqr()).sum::<f64>() / n as f64;
                10.0 * e.log10()
            })
            .collect();
        let mean = energy.iter().sum::<f64>() / energy.len() as f64;
        let coarse = (energy.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / energy.len() as f64).sqrt();
        let fine: Vec<f64> = bands
            .iter()
            .map(|&f| {
                let d: Vec<f64> = cut(&late, flat.len(), f).iter().map(|v| 20.0 * v.max(1e-12).log10()).collect();
                let m = d.iter().sum::<f64>() / d.len() as f64;
                (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / d.len() as f64).sqrt()
            })
            .collect();
        let avg = fine.iter().sum::<f64>() / fine.len() as f64;
        println!("{name}: third octaves spread {coarse:.2} dB rms, bins {avg:.2} dB (noise 5.6)");
        assert!(coarse < 2.0 && avg < 7.5);
    }
}

#[test]
fn decay_times_are_right_in_every_band() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    for (sr, size, decay) in [(SR, 0.45, 1.0), (SR, 0.45, 3.0), (96_000.0, 0.45, 1.0), (44_100.0, 0.8, 1.0)] {
        let x = impulse(sr, decay * 1.3);
        let (l, r) = rig(sr, &[("size", size), ("decay", decay), ("motion", 0.0)]).run(&x, &x, None, &[]);
        let got: Vec<f32> = [125.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0].iter().map(|f| 0.5 * (rt60_band(&l, sr, *f) + rt60_band(&r, sr, *f)) / decay).collect();
        println!("{sr} Hz, decay {decay} s: measured / asked at 125 to 8k {got:.3?}");
        // One octave at 125 Hz holds few modes, so a single measurement scatters more there.
        assert!((got[0] - 1.0).abs() < 0.15 && got[1..].iter().all(|x| (x - 1.0).abs() < 0.06));
    }
    // The curve in the picture must be the curve you hear.
    let shape = Shape { size: 0.45, decay_s: 2.0, bass: 1.6, damping: 0.6, damp_hz: 3000.0 };
    let ir = rig(SR, &[("decay", 2.0), ("bass_decay", 1.6), ("damping", 0.6), ("damp_from", 3000.0), ("motion", 0.0)]).mono(&impulse(SR, 3.6));
    for f in [80.0, 250.0, 1000.0, 3000.0, 8000.0] {
        let (got, want) = (rt60_band(&ir, SR, f), shape.rt60(f));
        println!("{f} Hz: {got:.2} s, drawn {want:.2} s");
        assert!((got / want - 1.0).abs() < 0.3);
    }
}

#[test]
fn loudness_holds_while_decay_and_size_move() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let x = noise(4.0);
    let level = |v: &[(&str, f32)]| db(rms(&rig(SR, v).mono(&x)[(2.5 * SR) as usize..]));
    let all: Vec<f32> = [(0.4, 0.45), (1.0, 0.45), (3.0, 0.45), (6.0, 0.45), (1.8, 0.0), (1.8, 1.0)].iter().map(|(d, s)| level(&[("decay", *d), ("size", *s)]) - db(rms(&x))).collect();
    let (lo, hi) = all.iter().fold((99.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    println!("steady noise through the reverb, dB against dry: {all:.1?}");
    assert!(hi - lo < 4.0 && hi < 3.0);
}

#[test]
fn freeze_holds_and_does_not_click() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let (l, r) = music(SR, 2.0, 3);
    let mut g = rig(SR, &[("decay", 0.8), ("size", 0.4)]);
    let free = largest_step(&g.run(&l, &r, None, &[]).0[(1.0 * SR) as usize..]);
    g.set(&[("freeze", 1.0)]);
    let z = vec![0.0; (15.0 * SR) as usize];
    let held = g.run(&z, &z, None, &[]).0;
    let at = |s: f32| db(rms(&held[(s * SR) as usize..((s + 2.0) * SR) as usize]));
    let (early, late) = (at(1.0), at(13.0));
    println!("frozen tail {early:.1} dBFS, 12 s later {late:.1}");
    assert!(early > -45.0 && (late - early).abs() < 0.3);
    g.set(&[("freeze", 0.0)]);
    let after = g.run(&z[..96_000], &z[..96_000], None, &[]).0;
    let edges = largest_step(&held[..9600]).max(largest_step(&after[..9600]));
    println!("largest step around freeze {edges:.4}, in normal playing {free:.4}");
    assert!(edges < free * 1.3);
    assert!(db(rms(&after[72_000..])) < early - 50.0);
}

/// 440 Hz bursts: the tail steps back by the amount on the knob and returns in the gap.
#[test]
fn duck_steps_back_and_returns() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut x = sine(440.0, 0.4, SR, 2.0);
    x.resize((3.0 * SR) as usize, 0.0);
    let run = |v: &[(&str, f32)]| rig(SR, &[&[("decay", 3.0)], v].concat()).mono(&x);
    let (open, ducked) = (run(&[]), run(&[("duck", 12.0), ("duck_focus", 0.0), ("duck_return", 200.0)]));
    let diff = |a: f32, b: f32| {
        let k = (a * SR) as usize..(b * SR) as usize;
        db(rms(&ducked[k.clone()])) - db(rms(&open[k]))
    };
    let (during, gap) = (diff(0.3, 1.0), diff(2.6, 3.0));
    println!("12 dB duck: {during:.1} dB while playing, {gap:.1} dB in the gap");
    assert!((-12.6..-8.0).contains(&during) && gap > -1.5);
    // A bass note must leave the highs alone when Focus is up.
    let gain = |focus: f32| {
        let mut g = rig(SR, &[("duck", 12.0), ("duck_focus", focus)]);
        g.mono(&sine(90.0, 0.5, SR, 1.0));
        (g.shared.viz.get(3), g.shared.viz.get(6))
    };
    let (all, own) = (gain(0.0), gain(1.0));
    println!("bass note, low and high band gain: focus 0 {all:.1?}, focus 100 {own:.1?}");
    assert!(all.1 < -8.0 && own.0 < -8.0 && own.1 > -0.5);
}

#[test]
fn moving_knobs_do_not_click() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let x = sine(300.0, 0.3, SR, 0.5);
    let mut g = rig(SR, &[("decay", 2.0)]);
    g.mono(&sine(300.0, 0.3, SR, 2.0));
    let calm = largest_step(&g.mono(&x));
    for (id, v) in [("size", 0.6), ("pre_delay", 70.0), ("decay", 0.5), ("damping", 0.8), ("motion", 1.0)] {
        let i = g.shared.index_of(id).expect("parameter");
        g.shared.store_plain(i, v);
        let step = largest_step(&g.mono(&x)) / calm;
        println!("{id} to {v}: largest step {step:.2} times the steady one");
        assert!(step < 3.0);
    }
}

#[test]
fn decay_lock_follows_the_song() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = rig(SR, &[("decay_lock", 3.0), ("motion", 0.0)]);
    g.transport.bpm = 150.0;
    let got = rt60_band(&g.mono(&impulse(SR, 2.5)), SR, 1000.0);
    println!("one bar at 150 bpm is 1.60 s, tail measures {got:.2} s");
    assert!((got / 1.6 - 1.0).abs() < 0.06);
}

#[test]
fn sides_are_independent() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let (l, r) = {
        let x = impulse(SR, 1.5);
        rig(SR, &[]).run(&x, &x, None, &[])
    };
    let k = 4800..48_000;
    let c = l[k.clone()].iter().zip(&r[k.clone()]).map(|(a, b)| a * b).sum::<f32>() / (rms(&l[k.clone()]) * rms(&r[k.clone()]) * k.len() as f32);
    let loss = db(rms(&l[k.clone()].iter().zip(&r[k.clone()]).map(|(a, b)| 0.5 * (a + b)).collect::<Vec<_>>())) - db(rms(&l[k]));
    println!("left and right tails correlate {c:+.3}; mono sum is {loss:.1} dB");
    assert!(c.abs() < 0.2);
}
