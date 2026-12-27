use ct_spiral::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for p in PLUGIN.def.presets {
            screenshot(&PLUGIN, Some(p.name), true, &format!("spiral_{}.png", p.name.replace(' ', "_")));
        }
    }
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&[("keep_below", 20.0), ("spread", 0.0), ("feedback", 0.0)]).set(v);
    r
}
/// Gain in dB for a steady tone.
fn tone(set: &[(&str, f32)], hz: f32) -> f32 {
    let x = sine(hz, 0.25, SR, 0.5);
    let y = rig(set).mono(&x);
    db(rms(&y[12_000..])) - db(rms(&x[12_000..]))
}

/// PH1: four stages at 1 kHz put notches at 414.7 and 2397.8 Hz.
#[test]
fn notches_sit_where_they_should() {
    for fb in [0.0, 0.7, -0.7] {
        let set = [("motion", 2.0), ("depth", 0.0), ("stages", 1.0), ("centre", 1000.0), ("feedback", fb)];
        for want in [414.7f32, 2397.8] {
            let (mut best, mut low) = (0.0, 0.0f32);
            for k in -20..=20 {
                let hz = want * (1.0 + 0.001 * k as f32);
                let g = tone(&set, hz);
                if g < low {
                    (best, low) = (hz, g);
                }
            }
            println!("feedback {fb}: notch at {best:.1} Hz (theory {want}), {low:.0} dB");
            assert!((best / want - 1.0).abs() < 0.01 && low < -40.0);
        }
    }
}

/// PH2: hard feedback under a violent sweep.
#[test]
fn stays_finite() {
    let (l, r) = music(SR, 2.0, 4);
    let mut worst = 0.0f32;
    for motion in 0..3 {
        for fb in [-0.95, 0.95] {
            for stages in [0.0, 8.0] {
                let set = [("motion", motion as f32), ("feedback", fb), ("rate", 8.0), ("depth", 1.0), ("stages", stages), ("env", 1.0), ("centre", 1400.0)];
                let out = rig(&set).run(&l, &r, None, &[]);
                assert!(out.0.iter().all(|v| v.is_finite()));
                worst = worst.max(peak(&out.0));
            }
        }
    }
    println!("loudest peak {worst:.2} from {:.2}", peak(&l));
    assert!(worst < 4.0);
}

/// The climb must have no seam: the sound after one turn is the sound at the start.
#[test]
fn climb_is_endless() {
    // White noise that repeats every turn, so any difference is the phaser's.
    let turn = 48_000;
    let mut n = ct_dsp::util::Noise::new(5);
    n.prepare(SR);
    let one: Vec<f32> = (0..turn).map(|_| 0.2 * n.white()).collect();
    let x: Vec<f32> = one.iter().cycle().take(turn * 6).copied().collect();
    for motion in [0.0, 1.0] {
        let mut r = rig(&[("motion", motion), ("beat", 18.0), ("feedback", 0.6), ("stages", 5.0), ("depth", 0.7)]);
        r.transport.playing = true;
        r.transport.bpm = 240.0;
        r.transport.beat = 0.0;
        let y = r.mono(&x);
        let e: Vec<f32> = (0..turn).map(|i| y[4 * turn + i] - y[5 * turn + i]).collect();
        let d = db(rms(&e)) - db(rms(&y[5 * turn..]));
        let step = |v: &[f32]| v.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
        // Largest step in each 10 ms. A seam would stand out from the usual one.
        let mut steps: Vec<f32> = y[turn..].chunks(480).map(step).collect();
        steps.sort_by(f32::total_cmp);
        let click = steps[steps.len() - 1] / steps[steps.len() / 2];
        println!("one turn against the next {d:.0} dB, largest step {click:.2} times the usual one");
        assert!(d < -60.0 && click < 1.4);
    }
}

#[test]
fn nulls_and_locks() {
    let (l, r) = music(SR, 4.0, 4);
    for motion in 0..3 {
        let m = ("motion", motion as f32);
        let out = rig(&[m, ("mix", 0.0), ("keep_below", 200.0), ("feedback", 0.9)]).run(&l, &r, None, &[]);
        let e = out.0.iter().zip(&l).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
        let at = |beat: f64| {
            let mut rig = rig(&[m, ("beat", 18.0), ("feedback", 0.6)]);
            rig.transport.playing = true;
            rig.transport.beat = beat;
            rig.run(&l, &r, None, &[]).0
        };
        let (a, b) = (at(0.0), at(800.0));
        let d: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
        let d = db(rms(&d)) - db(rms(&a));
        println!("motion {motion}: null {e:.1e}, bar 1 against bar 201 {d:.0} dB");
        assert!(e < 1e-6 && d < -60.0);
    }
}

#[test]
fn feedback_keeps_loudness() {
    let (l, r) = music(SR, 6.0, 4);
    for (name, motion) in [("climbing", 0.0), ("swinging", 2.0)] {
        let level = |fb: f32| {
            let o = rig(&[("motion", motion), ("feedback", fb), ("rate", 0.5)]).run(&l, &r, None, &[]);
            db(rms(&o.0)) - db(rms(&l))
        };
        let all: Vec<f32> = [-0.95, -0.5, 0.0, 0.5, 0.8, 0.95].map(level).to_vec();
        println!("{name}: level at feedback -95, -50, 0, 50, 80, 95 % {all:.1?} dB");
        assert!(all.iter().all(|v| v.abs() < 6.0));
    }
}

#[test]
fn switching_does_not_click() {
    let x = sine(220.0, 0.3, SR, 0.5);
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |a, w| a.max((w[1] - w[0]).abs()));
    let mut r = rig(&[]);
    let mut all = r.mono(&x);
    for k in 1..14 {
        let i = r.shared.index_of("motion").unwrap();
        r.shared.store_plain(i, (k % 3) as f32);
        let i = r.shared.index_of("stages").unwrap();
        r.shared.store_plain(i, (k * 5 % 9) as f32);
        all.extend(r.mono(&x[..12_000]));
    }
    let ratio = step(&all) / step(&x);
    println!("largest step {ratio:.1} times the tone's own");
    assert!(ratio < 2.2);
}

#[test]
fn playing_harder_lifts_the_notches() {
    let lift = |amp: f32, env: f32| {
        let mut r = rig(&[("env", env)]);
        r.mono(&sine(200.0, amp, SR, 0.5));
        r.shared.viz.get(1)
    };
    println!("lift at -40, -20, -6 dBFS: {:.1}, {:.1}, {:.1} octaves; reversed {:.1}", lift(0.01, 1.0), lift(0.1, 1.0), lift(0.5, 1.0), lift(0.5, -1.0));
    assert!(lift(0.5, 1.0) > 2.5 && lift(0.5, -1.0) < -2.5 && lift(0.01, 1.0) < 1.0);
}
