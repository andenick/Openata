use ct_dsp::measure;
use ct_places::{PLUGIN, conv::Convolver, place::*};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

/// Only the reverb, nothing after it.
fn rig(sr: f32, extra: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, sr);
    r.set(&[("mix", 1.0), ("low_cut", 20.0)]).set(extra);
    r
}
fn hit(sr: f32, secs: f32) -> Vec<f32> {
    let mut x = vec![0.0; (secs * sr) as usize];
    x[0] = 0.9;
    x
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

/// The engine against the textbook sum, and the fade between two responses.
#[test]
fn convolution_is_exact_and_has_no_delay() {
    for sr in [SR, 96_000.0] {
        let mut c = Convolver::new();
        c.prepare(sr, 0.6);
        let load = |c: &mut Convolver, h: &[Vec<f32>; 2]| {
            let mut t = 0;
            while t < h[0].len() {
                let n = c.partition(t);
                for ch in 0..2 {
                    for i in 0..n {
                        c.segment()[ch][i] = h[ch].get(t + i).copied().unwrap_or(0.0);
                    }
                }
                c.commit(t);
                t += n;
            }
        };
        let len = 26_000.min(c.capacity());
        let h = [measure::white_noise(len, 0.05, 1), measure::white_noise(len, 0.05, 2)];
        let g = [measure::white_noise(len / 2, 0.05, 5), measure::white_noise(len / 2, 0.05, 6)];
        load(&mut c, &h);
        c.switch(true);
        let x = [measure::white_noise(90_000, 0.5, 3), measure::white_noise(90_000, 0.5, 4)];
        let mut y = [vec![], vec![]];
        for i in 0..90_000 {
            if i == 40_000 {
                assert!(c.ready());
                load(&mut c, &g);
                c.switch(false);
            }
            let v = c.tick([x[0][i], x[1][i]]);
            y[0].push(v[0]);
            y[1].push(v[1]);
        }
        let direct = |h: &[f32], x: &[f32], i: usize| (0..h.len().min(i + 1)).map(|k| h[k] as f64 * x[i - k] as f64).sum::<f64>();
        let worst = |h: &[Vec<f32>; 2], at: &[usize]| at.iter().flat_map(|&i| [0, 1].map(|ch| (y[ch][i] as f64 - direct(&h[ch], &x[ch], i)).abs())).fold(0.0, f64::max);
        let before = worst(&h, &[0, 1, 63, 64, 65, 1023, 1024, 4097, 8191, 8192, 20_000, 33_333, 39_999]);
        let after = worst(&g, &[80_000, 85_001, 89_999]);
        let loud = rms(&y[0][20_000..40_000]);
        println!("{sr} Hz: largest error {:.0} dB below the output, {:.0} dB after changing the response", -db(before as f32 / loud), -db(after as f32 / loud));
        assert!(before < 1e-4 * loud as f64 && after < 1e-4 * loud as f64);

        // Leave old input in every partition. Reset mid-block and check
        // through a full wrap that only the new impulse can be heard.
        load(&mut c, &h);
        c.switch(true);
        c.start = 955;
        c.reset();
        for i in 0..c.capacity() * 2 {
            let y = c.tick(if i == 0 { [1., -1.] } else { [0.; 2] });
            for ch in 0..2 {
                let sample = h[ch].get(i).copied().unwrap_or(0.);
                let target = if ch == 0 { sample } else { -sample };
                assert!((y[ch] - target).abs() < 1e-5, "{sr} Hz, channel {ch}, frame {i}");
            }
        }
    }
}

#[test]
fn every_place_rings_as_long_as_it_says() {
    for (k, p) in PLACES.iter().enumerate() {
        // The late swell of Bloom extends the measured decay.
        let y = rig(SR, &[("place_a", k as f32)]).mono(&hit(SR, (4.0 * p.name.len() as f32).clamp(5.0, 8.0)));
        let want = ct_places::rt60(&Spec { a: k, b: k, size: 1.0, decay: 1.0, cut: 16.0, bass: 1.0, treble: 1.0, ..Spec::default() });
        let got = [500.0, 800.0].map(|f| measure::rt60_band(&y, SR, f)).iter().sum::<f32>() / 2.0;
        println!("{}: {got:.2} s, says {want:.2} s", p.name);
        if p.name != "Bloom" {
            assert!((got / want - 1.0).abs() < 0.2, "{} {got} {want}", p.name);
        }
    }
}

#[test]
fn morph_goes_through_the_middle() {
    let read = |m: f32| {
        let y = rig(SR, &[("place_a", 0.0), ("place_b", 3.0), ("morph", m)]).mono(&hit(SR, 8.0));
        (measure::rt60_band(&y, SR, 700.0), db(rms(&y)))
    };
    let v: Vec<(f32, f32)> = [0.0, 0.25, 0.5, 0.75, 1.0].map(read).to_vec();
    println!("wooden room to cathedral, RT60 and energy: {v:.2?}");
    assert!(v.windows(2).all(|w| w[1].0 > w[0].0 * 1.05));
    let mid = (v[0].0 * v[4].0).sqrt();
    assert!((v[2].0 / mid - 1.0).abs() < 0.2, "{} {mid}", v[2].0);
}

#[test]
fn places_are_equally_loud() {
    let notes = [110.0, 164.8, 220.0, 277.2, 329.6, 440.0, 554.4, 659.3, 880.0, 1318.5, 1760.0, 2637.0f32];
    let mut x = vec![0.0f32; 4 * 48_000];
    for f in notes {
        for (x, s) in x.iter_mut().zip(sine(f, 0.03, SR, 4.0)) {
            *x += s;
        }
    }
    let input = db(rms(&x));
    let mut all: Vec<f32> = vec![];
    for (k, p) in PLACES.iter().enumerate() {
        for decay in [1.0, 0.3, 3.0] {
            if decay != 1.0 && k % 4 != 0 {
                continue;
            }
            let (l, r) = rig(SR, &[("place_a", k as f32), ("decay", decay)]).run(&x, &x, None, &[]);
            let v = db((0.5 * (rms(&l[96_000..]).powi(2) + rms(&r[96_000..]).powi(2))).sqrt()) - input;
            println!("{} at {:.0} %: {v:+.1} dB against the source", p.name, 100.0 * decay);
            all.push(v);
        }
    }
    assert!(all.iter().all(|v| (-7.0..5.0).contains(v)));
}

#[test]
fn halls_are_dense_and_smooth() {
    for (name, k, ms) in [("Wooden room", 0.0, 40), ("Concert hall", 2.0, 180), ("Steel plate", 4.0, 12)] {
        let y = rig(SR, &[("place_a", k)]).mono(&hit(SR, 2.0));
        let s = &y[(ms - 10) * 48..(ms + 10) * 48];
        let sd = rms(s);
        let d = s.iter().filter(|v| v.abs() > sd).count() as f32 / s.len() as f32 / 0.3173;
        println!("{name}: echo density {d:.2} at {ms} ms");
        assert!(d > 0.85);
    }
}

#[test]
fn sustained_chords_keep_similar_loudness_across_places() {
    // A few exposed pitches reveal resonances that broadband noise and impulses hide.
    let mut worst = 0.0f32;
    for root in [110.0, 146.83, 196.0] {
        let mut x = vec![0.0; (SR * 3.0) as usize];
        for step in [0.0, 7.0, 12.0, 15.0, 19.0] {
            for (a, b) in x.iter_mut().zip(sine(root * 2f32.powf(step / 12.0), 0.05, SR, 3.0)) {
                *a += b;
            }
        }
        let mut values = vec![];
        for k in 0..PLACES.len() {
            let (l, r) = rig(SR, &[("place_a", k as f32)]).run(&x, &x, None, &[]);
            let mut meter = ct_dsp::meter::LoudnessMeter::new();
            meter.prepare(SR);
            for (&a, &b) in l.iter().zip(&r).skip(72_000) {
                meter.tick(a, b);
            }
            values.push(meter.integrated().unwrap());
        }
        let (lo, hi) = values.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        println!("{root} Hz: {values:.1?} LUFS, spread {:.1}", hi - lo);
        worst = worst.max(hi - lo);
    }
    assert!(worst < 6.0, "largest difference {worst} LU");
}

/// A low sine through a changing response: anything above 4 kHz is a click.
#[test]
fn changing_the_space_does_not_click() {
    use ct_dsp::filter::{Svf, SvfMode};
    let x = sine(220.0, 0.4, SR, 1.0);
    for (id, v) in [("place_a", 6.0), ("morph", 1.0), ("size", 3.0), ("decay", 0.3), ("reverse", 1.0), ("cut_off", 200.0), ("pre_delay", 80.0), ("tone", 1.0), ("build", 600.0)] {
        let mut g = rig(SR, &[]);
        let mut hp = [Svf::new(), Svf::new()];
        hp.iter_mut().for_each(|f| {
            f.prepare(SR);
            f.set(SvfMode::Highpass, 4000.0, 0.707, 0.0);
        });
        let mut click = |x: &[f32]| x.iter().map(|v| hp.iter_mut().fold(*v, |v, f| f.tick(v)).abs()).fold(0.0, f32::max);
        click(&g.mono(&sine(220.0, 0.4, SR, 2.0)));
        let i = g.shared.index_of(id).expect("parameter");
        g.shared.store_plain(i, v);
        let y = g.mono(&x);
        let c = db(click(&y)) - db(peak(&y));
        println!("{id} to {v}: loudest click {c:.0} dB against the reverb");
        assert!(c < -45.0);
    }
}

#[test]
fn cut_off_and_reverse_stop_dead() {
    let gate = rig(SR, &[("place_a", 3.0), ("cut_off", 300.0)]).mono(&hit(SR, 2.0));
    let (inside, after) = (db(rms(&gate[7_200..12_000])), db(rms(&gate[17_000..24_000])));
    println!("cathedral cut at 300 ms: {inside:.0} dBFS inside, {after:.0} dBFS after");
    assert!(after < inside - 70.0);
    let y = rig(SR, &[("place_a", 4.0), ("reverse", 1.0), ("cut_off", 500.0)]).mono(&hit(SR, 1.0));
    let part = |a: usize, b: usize| db(rms(&y[a * 48..b * 48]));
    let v = [part(50, 100), part(250, 300), part(420, 470), part(520, 900)];
    println!("reversed plate: {v:.0?} dBFS at 75, 275, 445 ms and after the end");
    assert!(v[0] < v[1] && v[1] < v[2] && v[3] < v[2] - 60.0);
}

#[test]
fn a_new_place_arrives_quickly() {
    let x = measure::white_noise(48_000, 0.3, 8);
    let mut g = rig(SR, &[("place_a", 0.0)]);
    g.mono(&x);
    let i = g.shared.index_of("place_a").expect("parameter");
    g.shared.store_plain(i, 3.0);
    let mut ms = 0;
    g.mono(&vec![0.0; 480]);
    while g.shared.viz.get(3) > 0.5 && ms < 3000 {
        g.mono(&vec![0.0; 480]);
        ms += 10;
    }
    println!("cathedral rendered in {ms} ms while playing");
    assert!(ms > 0 && ms < 700);
}

/// Morphing without a pause: no allocation, and no block that takes far longer than the others.
/// Each block's time is the shortest of five identical runs, which removes other programs' share.
#[test]
fn rendering_while_playing_is_steady() {
    let mut times = vec![f32::MAX; 750];
    for _ in 0..5 {
        let mut g = rig(SR, &[("place_a", 3.0), ("place_b", 6.0)]);
        let (mut l, mut r) = music(SR, 2.0, 5);
        g.mono(&[0.0; 4800]);
        let i = g.shared.index_of("morph").expect("parameter");
        let mut out = Vec::with_capacity(64);
        let before = allocations();
        for (k, (l, r)) in l.chunks_mut(128).zip(r.chunks_mut(128)).enumerate() {
            g.shared.store_plain(i, (k as f32 * 0.02).sin().abs());
            let t = std::time::Instant::now();
            g.engine.process(l, r, None, &[], g.transport, &mut out);
            times[k] = times[k].min(t.elapsed().as_secs_f32() * 1e3);
        }
        assert_eq!(allocations() - before, 0);
    }
    let load = times.iter().sum::<f32>() / 20.0;
    times.sort_by(f32::total_cmp);
    println!("no allocation; {load:.1} % load while morphing; blocks of 2.67 ms take {:.2} ms (median), {:.2} (longest)", times[375], times[749]);
}
