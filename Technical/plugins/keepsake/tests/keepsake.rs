use ct_dsp::measure::{goertzel, partial_hz, tone};
use ct_dsp::meter::LoudnessMeter;
use ct_keepsake::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
/// Everything off. Tests turn on one thing at a time.
const CLEAN: [(&str, f32); 6] = [("noise", 0.0), ("wobble", 0.0), ("drive", 0.0), ("bits", 0.0), ("space", 0.0), ("age", 0.0)];

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(&CLEAN).set(v);
    r
}
fn lufs(x: &(Vec<f32>, Vec<f32>)) -> f32 {
    let mut m = LoudnessMeter::new();
    m.prepare(SR);
    x.0.iter().zip(&x.1).for_each(|(a, b)| m.tick(*a, *b));
    m.integrated().unwrap()
}

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// All six knobs at zero must equal the input, and so must Mix 0 with everything up.
#[test]
fn off_means_off() {
    let (l, r) = music(SR, 1.0, 4);
    let full = [("noise", 1.0), ("wobble", 1.0), ("drive", 1.0), ("bits", 1.0), ("space", 1.0), ("age", 1.0), ("mix", 0.0)];
    for (name, v) in [("all knobs at zero", &[][..]), ("mix at zero", &full[..])] {
        let mut g = rig(v);
        let lat = g.engine.latency();
        let out = g.run(&l, &r, None, &[]);
        let err = out.0[lat..].iter().zip(&l).chain(out.1[lat..].iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
        println!(" - {name}: error {err:.1e}, latency {lat}");
        assert!(err < 2e-6);
    }
}

/// Texture, not volume: each knob from off to full.
#[test]
fn knobs_hold_loudness() {
    let x = music(SR, 3.0, 4);
    let dry = lufs(&x);
    for id in ["wobble", "drive", "bits", "space", "age"] {
        let d = [0.25, 0.5, 1.0].map(|v| lufs(&rig(&[(id, v)]).run(&x.0, &x.1, None, &[])) - dry);
        println!(" - {id} at 25/50/100 %: {d:+.1?} LU");
        assert!(d.iter().all(|v| v.abs() < 3.0));
    }
    for (id, kind, k) in [("drive", "drive_kind", 1.0), ("drive", "drive_kind", 2.0), ("space", "space_kind", 1.0), ("space", "space_kind", 2.0)] {
        let d = [0.25, 0.5, 1.0].map(|v| lufs(&rig(&[(id, v), (kind, k)]).run(&x.0, &x.1, None, &[])) - dry);
        println!(" - {kind} {k}: {d:+.1?} LU");
        assert!(d.iter().all(|v| v.abs() < 3.0));
    }
}

/// The five noises are equally loud at the same knob position and stop with the music by default.
#[test]
fn noises_are_level_and_can_wait_for_you() {
    let z = vec![0.0; (SR * 6.0) as usize];
    let mut all = vec![];
    for k in 0..5 {
        let out = rig(&[("noise", 0.5), ("follow", 0.0), ("noise_kind", k as f32)]).run(&z, &z, None, &[]);
        let v = lufs(&out);
        println!(" - {}: {:.1} dBFS RMS, {v:.1} LUFS, peak {:.1}", ["Vinyl", "Tape", "Hum", "Rain", "Radio"][k], db(rms(&out.0)), db(peak(&out.0)));
        all.push(v);
    }
    let (lo, hi) = all.iter().fold((0.0f32, -99.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    let mut g = rig(&[("noise", 1.0)]);
    let (l, r) = music(SR, 1.0, 1);
    g.run(&l, &r, None, &[]);
    let after = g.run(&z[..192_000], &z[..192_000], None, &[]).0;
    println!(" - spread {:.1} LU; 3 s after the music stops {:.0} dBFS", hi - lo, db(peak(&after[144_000..])));
    assert!(hi - lo < 6.0 && peak(&after[144_000..]) < 1e-4);
}

#[test]
fn wobble_reaches_the_shown_cents() {
    let x = sine(1000.0, 0.2, SR, 8.0);
    for (k, name) in ["Warp", "Drift", "Flutter", "Slip"].iter().enumerate() {
        let y = rig(&[("wobble", 0.5), ("wobble_kind", k as f32), ("spread", 0.0), ("wobble_rate", 1.0)]).mono(&x);
        let ph: Vec<f64> = y[48_000..].chunks_exact(480).map(|c| tone(c, 1000.0, SR).arg()).collect();
        let mut c: Vec<f32> = ph
            .windows(2)
            .map(|w| {
                let d = (w[1] - w[0] + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                (1200.0 * (1.0 + d / (std::f64::consts::TAU * 10.0)).log2()) as f32
            })
            .collect();
        let mean = c.iter().sum::<f32>() / c.len() as f32;
        c.iter_mut().for_each(|v| *v = v.abs());
        c.sort_by(f32::total_cmp);
        let max = c[c.len() * 98 / 100];
        println!(" - {name}: shown 17.5 ct, measured {max:.1}, mean {mean:+.2}");
        assert!((10.0..23.0).contains(&max) && mean.abs() < 2.0);
    }
}

/// Lower sample rate mirrors a tone around the new Nyquist, at the frequency it should.
#[test]
fn bits_make_the_right_mirror_tones() {
    let rate = 44_100.0 * 0.055f32.powf(0.7);
    let y = rig(&[("bits", 0.7), ("bits_style", 1.0), ("smooth", 0.0)]).mono(&sine(1000.0, 0.4, SR, 2.0));
    let image = partial_hz(&y[24_000..], rate - 1000.0, 0.5, SR);
    let soft = rig(&[("bits", 0.7), ("bits_style", 1.0)]).mono(&sine(1000.0, 0.4, SR, 2.0));
    let level = |y: &[f32]| db(goertzel(&y[24_000..], rate - 1000.0, SR) / goertzel(&y[24_000..], 1000.0, SR));
    println!(" - rate {rate:.0} Hz: mirror at {image:.0} Hz, {:.1} dB raw, {:.1} dB smoothed", level(&y), level(&soft));
    assert!((image - (rate - 1000.0)).abs() < 3.0 && level(&y) - level(&soft) > 9.0);
}

#[test]
fn age_leaves_the_band_it_shows() {
    let g = |hz: f32| {
        let y = rig(&[("age", 1.0), ("dropouts", 0.0)]).mono(&sine(hz, 0.1, SR, 4.0));
        db(rms(&y[48_000..]) / 0.0707)
    };
    let (mid, lo, hi) = (g(1100.0), g(70.0), g(12_000.0));
    println!(" - at full age: 70 Hz {:.1} dB, 12 kHz {:.1} dB against 1.1 kHz", lo - mid, hi - mid);
    assert!(lo - mid < -22.0 && hi - mid < -22.0);
}

/// Drive is oversampled: no aliases of a high note. Bits is off, since there aliasing is the point.
#[test]
fn drive_does_not_alias() {
    for k in 0..3 {
        let y = rig(&[("drive", 0.7), ("drive_kind", k as f32)]).mono(&sine(5003.3, 0.5, SR, 1.5));
        let a = ct_dsp::measure::alias_floor_db(&y[24_000..24_000 + 32_768], 5003.3, SR, 20_000.0);
        println!(" - kind {k} at 70 %: loudest alias {a:.1} dB");
        assert!(a < -50.0);
    }
}

#[test]
fn switching_kinds_does_not_click() {
    let x = sine(150.0, 0.3, SR, 1.0);
    // Energy above 8 kHz in the worst 5 ms, against the same sound left alone.
    let edge = |y: &[f32]| {
        y.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect::<Vec<_>>().chunks(240).map(rms).fold(0.0f32, f32::max)
    };
    for (id, idx) in [("space_kind", 16), ("drive_kind", 13), ("wobble_kind", 10)] {
        let set = [("drive", 0.5), ("space", 0.5), ("wobble", 0.3)];
        let mut g = rig(&set);
        g.mono(&x);
        let still = edge(&g.mono(&x));
        g.shared.store_plain(idx, 1.0);
        let e = edge(&g.mono(&x));
        println!(" - {id}: edge {e:.2e}, steady {still:.2e}");
        assert!(e < 6.0 * still);
    }
}
#[test]
#[ignore]
fn shots() {
    for p in ["Just a memory", "Melting postcard", "Radio under the pillow", "Toy sampler"] {
        ct_test::screenshot(&PLUGIN, Some(p), true, &format!("{p}.png"));
    }
}
/// Processor time for three seconds of music, unaffected by what else the machine is doing.
#[test]
#[ignore]
fn cost() {
    let ns = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.0);
    let (l, r) = music(48_000.0, 3.0, 1);
    for p in std::iter::once(None).chain(PLUGIN.def.presets.iter().map(|p| Some(p.name))) {
        let mut g = Rig::new(&PLUGIN.def, 48_000.0);
        if let Some(n) = p {
            g.preset(n);
        }
        let t = ns();
        g.run(&l, &r, None, &[]);
        println!(" - {} {:.1} % of a core", p.unwrap_or("Defaults"), (ns() - t) / 3e7);
    }
}
