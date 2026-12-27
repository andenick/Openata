use ct_cloudbank::PLUGIN;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::measure;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

/// Only the grains: one even stream, no randomness, no reverb.
fn rig(extra: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[
        ("mix", 1.0), ("low_cut", 20.0), ("haze", 0.0), ("texture", 0.0), ("spray", 0.0), ("spread", 0.0), ("size", 160.0), ("density", 25.0),
    ])
    .set(extra);
    r
}
fn change(g: &Rig, id: &str, v: f32) {
    let i = g.shared.index_of(id).expect("parameter");
    g.shared.store_plain(i, v);
}
fn chord(secs: f32) -> Vec<f32> {
    let v: Vec<Vec<f32>> = [220.0, 277.2, 329.6, 440.0, 554.4, 659.3].iter().map(|f| sine(*f, 0.08, SR, secs)).collect();
    (0..v[0].len()).map(|i| v.iter().map(|x| x[i]).sum()).collect()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn dry_is_untouched_at_mix_zero() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = Rig::new(&PLUGIN.def, SR);
    g.set(&[("mix", 0.0)]);
    let y = g.run(&l, &r, None, &[]);
    let err = y.0.iter().zip(&l).chain(y.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    println!("mix 0 error {err:.1e}");
    assert!(err < 1e-6);
}

/// Research test G1: four even grains at speed 1 give the input back.
#[test]
fn even_grains_are_transparent() {
    let x = measure::sine(997.0, SR, 192_000, 0.4);
    let y = rig(&[]).mono(&x);
    let y = &y[96_000..];
    let level = db(rms(y)) - db(rms(&x));
    let side = [25.0, 50.0, 75.0, 100.0].iter().flat_map(|d| [997.0 - d, 997.0 + d]).map(|f| db(measure::goertzel(y, f, SR)) - db(measure::goertzel(y, 997.0, SR))).fold(-200.0f32, f32::max);
    println!("level {level:+.3} dB, loudest sideband {side:.0} dB");
    assert!(level.abs() < 0.1 && side < -80.0);
}

/// Research test G2, over overlaps of 1 to 100 grains.
#[test]
fn level_holds_over_density() {
    let x = chord(6.0);
    let input = db(rms(&x));
    let all: Vec<f32> = [2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 200.0]
        .iter()
        .map(|d| db(rms(&rig(&[("size", 500.0), ("density", *d), ("texture", 1.0), ("spray", 2000.0), ("spread", 0.0)]).mono(&x)[144_000..])) - input)
        .collect();
    println!("level at 2 to 200 grains a second of 500 ms: {all:.1?} dB");
    let (lo, hi) = all.iter().fold((99.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    assert!(hi - lo < 4.0);
    let sizes: Vec<f32> = [20.0, 60.0, 180.0, 600.0, 1500.0].iter().map(|s| db(rms(&rig(&[("size", *s), ("texture", 0.35), ("spray", 70.0)]).mono(&x)[192_000..])) - input).collect();
    println!("level at 20 to 1500 ms, 25 a second: {sizes:.1?} dB");
}

#[test]
fn pitch_is_true_and_clean() {
    for semis in [-12.0, -5.0, 7.0, 12.0, 24.0f32] {
        let y = rig(&[("pitch", semis)]).mono(&measure::sine(440.0, SR, 144_000, 0.4));
        let want = 440.0 * 2f32.powf(semis / 12.0);
        let c = measure::cents(measure::partial_hz(&y[48_000..], want, 0.02 * want, SR), want);
        println!("{semis:+} semitones: {c:+.2} cents");
        assert!(c.abs() < 5.0);
    }
    // 15 kHz raised an octave would fold to 18 kHz; 6 kHz lowered a fourth must not grow images.
    let fold = rig(&[("pitch", 12.0)]).mono(&measure::sine(15_000.0, SR, 144_000, 0.4));
    let fold = db(rms(&fold[48_000..])) - db(0.4 / 2f32.sqrt());
    let y = rig(&[("pitch", -5.0)]).mono(&measure::sine(6000.0, SR, 144_000, 0.4));
    let mut hp = [Svf::new(), Svf::new(), Svf::new()];
    hp.iter_mut().for_each(|f| {
        f.prepare(SR);
        f.set(SvfMode::Highpass, 14_000.0, 0.707, 0.0);
    });
    let top: Vec<f32> = y.iter().map(|v| hp.iter_mut().fold(*v, |v, f| f.tick(v))).collect();
    let image = db(rms(&top[48_000..])) - db(rms(&y[48_000..]));
    println!("aliasing of 15 kHz up an octave {fold:.0} dB, images of 6 kHz down a fourth {image:.0} dB");
    assert!(fold < -50.0 && image < -50.0);
}

#[test]
fn freeze_holds_ignores_new_sound_and_does_not_click() {
    let mut g = rig(&[("size", 300.0), ("density", 20.0), ("spray", 1000.0), ("texture", 0.5)]);
    g.mono(&chord(6.0));
    change(&g, "freeze", 1.0);
    g.mono(&vec![0.0; 48_000]);
    let a = db(rms(&g.mono(&vec![0.0; 96_000])));
    // A loud 3 kHz tone must not get in.
    let y = g.mono(&sine(3000.0, 0.5, SR, 16.0));
    let b = db(rms(&y[y.len() - 96_000..]));
    let leak = db(measure::goertzel(&y[y.len() - 96_000..], 3000.0, SR));
    println!("frozen level {a:.1} dBFS, {b:.1} dBFS 16 s later, new sound at {leak:.0} dBFS");
    assert!((a - b).abs() < 2.0 && leak < -70.0);

    let mut g = rig(&[]);
    let mut hp = [Svf::new(), Svf::new()];
    hp.iter_mut().for_each(|f| {
        f.prepare(SR);
        f.set(SvfMode::Highpass, 4000.0, 0.707, 0.0);
    });
    let mut worst = -200.0f32;
    let x = sine(220.0, 0.4, SR, 0.7);
    for k in 0..9 {
        change(&g, "freeze", (k % 2) as f32);
        let y = g.mono(&x);
        let click = y.iter().map(|v| hp.iter_mut().fold(*v, |v, f| f.tick(v)).abs()).fold(0.0, f32::max);
        if k > 0 {
            worst = worst.max(db(click) - db(peak(&y)));
        }
    }
    println!("loudest click from freezing and letting go {worst:.0} dB against the cloud");
    assert!(worst < -45.0);
}

#[test]
fn feedback_is_bounded_and_dies() {
    let (l, r) = music(SR, 3.0, 9);
    let run = |v: f32, pitch: f32| {
        let mut g = rig(&[("feedback", v), ("pitch", pitch), ("haze", 0.5), ("texture", 0.4), ("spray", 60.0)]);
        let loud: Vec<f32> = l.iter().map(|x| 2.0 * x).collect();
        let a = g.run(&loud, &r, None, &[]);
        let z = g.mono(&vec![0.0; 15 * 48_000]);
        (db(peak(&a.0).max(peak(&z))), db(rms(&z[z.len() - 48_000..])))
    };
    for (v, p) in [(1.0, 0.0), (1.0, -12.0), (0.7, 0.0), (0.7, 7.0)] {
        let (pk, end) = run(v, p);
        println!("feedback {:.0} % at {p:+} semitones: peak {pk:.1} dBFS, 15 s later {end:.0} dBFS", v * 100.0);
        assert!(pk < 6.0 && (v > 0.9 || end < -40.0));
    }
}

#[test]
fn sync_starts_grains_on_the_grid() {
    let y = rig(&[("sync", 4.0), ("size", 50.0), ("envelope", -1.0)]).mono(&measure::white_noise(96_000, 0.4, 2));
    // Silence, then sound: the first sample above the floor of each grain.
    let mut starts = vec![];
    let mut quiet = 0;
    for (i, v) in y.iter().enumerate() {
        if v.abs() < 1e-3 {
            quiet += 1;
        } else {
            if quiet > 1500 {
                starts.push(i as i32 % 6000);
            }
            quiet = 0;
        }
    }
    let worst = starts.iter().map(|s| (*s).min(6000 - *s)).max().unwrap_or(9999);
    println!("{} sixteenths, latest start {worst} samples after the grid", starts.len());
    assert!(starts.len() >= 12 && worst < 48);
}

#[test]
fn a_full_pool_costs_no_memory() {
    let mut g = rig(&[("size", 1500.0), ("density", 200.0), ("texture", 1.0), ("spray", 2000.0), ("pitch", 5.0)]);
    g.mono(&chord(3.0));
    let (mut l, mut r, mut out) = (chord(1.0), chord(1.0), vec![]);
    let before = allocations();
    for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        g.engine.process(l, r, None, &[], g.transport, &mut out);
    }
    let n = allocations() - before;
    println!("grains sounding: {}, allocations {n}", g.shared.viz.get(0));
    assert!(g.shared.viz.get(0) > 80.0 && n == 0);
}

#[test]
fn spread_widens_and_keeps_the_middle() {
    let read = |v: f32| {
        let (l, r) = rig(&[("spread", v), ("spray", 200.0), ("texture", 0.5)]).run(&chord(4.0), &chord(4.0), None, &[]);
        let (l, r) = (&l[96_000..], &r[96_000..]);
        let c = l.iter().zip(r).map(|(a, b)| a * b).sum::<f32>() / l.len() as f32 / (rms(l) * rms(r));
        (c, db(rms(l)) - db(rms(r)), db(rms(l)))
    };
    let (a, b) = (read(0.0), read(1.0));
    println!("correlation {:.2} at spread 0, {:.2} at 100 %; balance {:+.1} dB; level {:+.1} dB", a.0, b.0, b.1, b.2 - a.2);
    assert!(a.0 > 0.999 && b.0 < 0.9 && b.1.abs() < 1.5);
}
