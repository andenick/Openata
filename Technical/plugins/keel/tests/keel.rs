use ct_keel::PLUGIN;
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

#[test]
fn transparent_at_defaults() {
    let (l, r) = music(48_000.0, 1.0, 4);
    let out = Rig::new(&PLUGIN.def, 48_000.0).run(&l, &r, None, &[]);
    let err = out.0.iter().zip(&l).chain(out.1.iter().zip(&r)).fold(0.0f32, |a, (x, y)| a.max((x - y).abs()));
    assert!(err < 1e-6, "error {err}");
}

#[test]
fn gain_is_exact() {
    let x = sine(1000.0, 0.1, 48_000.0, 0.5);
    let y = Rig::new(&PLUGIN.def, 48_000.0).set(&[("gain", 12.0)]).mono(&x);
    assert!((db(rms(&y)) - db(rms(&x)) - 12.0).abs() < 0.01);
}

/// Out-of-phase material: low notes must collapse, high notes must survive.
#[test]
fn mono_below_centres_only_the_bass() {
    let side = |hz: f32| {
        let x = sine(hz, 0.5, 48_000.0, 1.0);
        let inv: Vec<f32> = x.iter().map(|v| -v).collect();
        let mut rig = Rig::new(&PLUGIN.def, 48_000.0);
        rig.set(&[("mono_below", 200.0)]);
        let (l, r) = rig.run(&x, &inv, None, &[]);
        let s: Vec<f32> = l.iter().zip(&r).skip(24_000).map(|(a, b)| 0.5 * (a - b)).collect();
        db(rms(&s)) - db(rms(&x))
    };
    let (low, high) = (side(40.0), side(2000.0));
    assert!(low < -24.0, "40 Hz side only down {low:.1} dB");
    assert!(high > -0.5, "2 kHz side lost {high:.1} dB");
}

#[test]
fn width_zero_is_mono() {
    let (l, r) = music(48_000.0, 0.5, 4);
    let mut rig = Rig::new(&PLUGIN.def, 48_000.0);
    rig.set(&[("width", 0.0)]);
    let (a, b) = rig.run(&l, &r, None, &[]);
    assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-6));
}
