use ct_sluice::{PLUGIN, filters::{polarity, response}, lfo, nearest_division};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;
/// Every source of movement off.
const STILL: &[(&str, f32)] = &[("envelope", 0.0), ("lfo_depth", 0.0), ("drive", 0.0), ("morph", 0.0)];

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(STILL).set(v);
    r
}
fn gain(v: &[(&str, f32)], hz: f32, amp: f32) -> f32 {
    let x = sine(hz, amp, SR, 0.6);
    let y = rig(v).mono(&x);
    db(rms(&y[14_400..])) - db(rms(&x[14_400..]))
}

#[test]
fn mix_zero_is_the_delayed_input() {
    let (l, r) = music(SR, 1.0, 4);
    let mut g = Rig::new(&PLUGIN.def, SR);
    g.set(&[("mix", 0.0), ("drive", 30.0)]);
    let d = g.engine.latency();
    let out = g.run(&l, &r, None, &[]);
    let err = (d..l.len()).fold(0.0f32, |e, i| e.max((out.0[i] - l[i - d]).abs()).max((out.1[i] - r[i - d]).abs()));
    println!(" - assert: latency {d}, residue {err}");
    assert!(err == 0.0);
}

/// The picture shows the filter you hear, for every type and halfway between two of them.
#[test]
fn drawn_response_is_the_heard_one() {
    let mut worst = (0.0f32, String::new());
    for (a, b, m) in [(0, 2, 0.0), (1, 2, 0.0), (2, 0, 0.0), (3, 0, 0.0), (4, 0, 0.0), (5, 0, 0.0), (6, 0, 0.0), (7, 0, 0.0), (0, 4, 0.5), (0, 2, 0.4)] {
        for hz in [150.0f32, 400.0, 800.0, 1100.0, 2500.0, 6000.0] {
            let v = [("type_a", a as f32), ("type_b", b as f32), ("morph", m), ("cutoff", 900.0), ("resonance", 0.5)];
            let f = |k: usize| response(k, 900.0, 0.5, 0.5, hz, SR * 2.0);
            let want = f(a).mix(f(b), m, polarity(a, b)).db();
            let got = gain(&v, hz, 0.01);
            if want > -50.0 && (want - got).abs() > worst.0 {
                worst = ((want - got).abs(), format!("{a}/{b} at {hz} Hz: heard {got:.2}, drawn {want:.2}"));
            }
        }
    }
    println!(" - assert: {worst:?}");
    assert!(worst.0 < 0.3);
}

/// Low-pass into band-pass must keep its peak all the way: no hole where both filters ring.
#[test]
fn morph_keeps_the_resonance() {
    let v = |m: f32| gain(&[("morph", m), ("cutoff", 800.0), ("resonance", 0.6)], 800.0, 0.01);
    let all: Vec<f32> = (0..=5).map(|k| v(k as f32 / 5.0)).collect();
    println!(" - assert: level at the cutoff over the morph: {all:.1?} dB");
    assert!(all.windows(2).all(|w| w[1] >= w[0] - 0.1));
}

/// With resonance at the top the ladder whistles at the cutoff.
#[test]
fn self_oscillation_is_in_tune() {
    let mut worst = 0.0f32;
    for hz in [110.0f32, 440.0, 1760.0] {
        let mut x = vec![0.0; 96_000];
        x[0] = 0.5;
        let y = rig(&[("cutoff", hz), ("resonance", 1.0)]).mono(&x);
        let z = &y[48_000..];
        let f = ct_dsp::measure::partial_hz(z, hz, 1.0, SR);
        worst = worst.max((1200.0 * (f / hz).log2()).abs());
        assert!(rms(z) > 0.05 && peak(z) < 2.0, "{hz} Hz: rms {} peak {}", rms(z), peak(z));
    }
    println!(" - assert: within {worst:.1} cents");
    assert!(worst < 5.0);
}

/// Pink noise at -18 dBFS through an open filter: only the tone changes.
#[test]
fn drive_keeps_the_level() {
    let mut n = ct_dsp::util::Noise::new(3);
    n.prepare(SR);
    let x: Vec<f32> = (0..96_000).map(|_| n.pink()).collect();
    let k = 0.126 / rms(&x);
    let x: Vec<f32> = x.iter().map(|v| v * k).collect();
    let level = |d: f32| db(rms(&rig(&[("cutoff", 18_000.0), ("resonance", 0.0), ("type_a", 1.0), ("drive", d)]).mono(&x)[9600..]));
    let base = level(0.0);
    let all: Vec<f32> = [6.0, 12.0, 24.0, 36.0].iter().map(|d| level(*d) - base).collect();
    println!(" - assert: change at 6, 12, 24, 36 dB: {all:.2?} dB");
    assert!(all.iter().all(|v| v.abs() < 1.5));
}

#[test]
fn alias_floor() {
    let x = sine(4999.0, 0.5, SR, 1.0);
    let floor = |d: f32| {
        let y = rig(&[("cutoff", 18_000.0), ("resonance", 0.0), ("drive", d)]).mono(&x);
        ct_dsp::measure::alias_floor_db(&y[16_000..], 4999.0, SR, 20_000.0)
    };
    let (a, b) = (floor(6.0), floor(24.0));
    println!(" - assert: 5 kHz at -6 dBFS: {a:.0} dB at the default drive, {b:.0} dB at 24 dB");
    assert!(a < -80.0 && b < -55.0);
}

/// Envelope at +60 % means three octaves, whatever the filter; closed 30 dB below Full at.
#[test]
fn envelope_moves_the_cutoff_as_labelled() {
    let mut r = rig(&[("envelope", 0.6), ("cutoff", 300.0), ("env_full", -12.0)]);
    let at = |r: &mut Rig, d: f32| {
        r.mono(&sine(200.0, 10f32.powf(d / 20.0), SR, 1.0));
        (r.shared.viz.get(0) / 300.0).log2()
    };
    let (low, mid, high) = (at(&mut r, -50.0), at(&mut r, -27.0), at(&mut r, -6.0));
    println!(" - assert: {low:.2}, {mid:.2}, {high:.2} octaves at -50, -27, -6 dBFS");
    assert!(low.abs() < 0.01 && (mid - 1.5).abs() < 0.15 && (high - 3.0).abs() < 0.01);
}

/// A synced LFO reads the same at the same place in the song, random shapes included.
#[test]
fn synced_lfo_repeats_with_the_song() {
    let (l, r) = music(SR, 2.0, 3);
    let pass = || {
        let mut g = rig(&[("lfo_depth", 0.5), ("lfo_shape", 5.0), ("lfo_rate", 4.0)]);
        g.transport.beat = 64.0;
        g.run(&l, &r, None, &[]).0
    };
    assert!(pass() == pass());
    assert!(nearest_division(2.0, 120.0) == ct_core::sync::D_1_4 && nearest_division(4.2, 120.0) == ct_core::sync::D_1_8);
    let steps: Vec<f32> = (0..64).map(|k| lfo(5, k as f64 + 0.5)).collect();
    let mean = steps.iter().sum::<f32>() / 64.0;
    assert!(mean.abs() < 0.3 && steps.iter().all(|v| v.abs() <= 1.0) && steps[3] != steps[4], "{mean}");
}

/// A 100 Hz tone must not gain splash above 6 kHz while things move. Ladder harmonics are in the
/// still reference too.
#[test]
fn moves_do_not_click() {
    let x = sine(100.0, 0.35, SR, 1.0);
    let splash = |act: &dyn Fn(&Rig, usize)| {
        let mut r = rig(&[("cutoff", 400.0), ("resonance", 0.3)]);
        r.block = 64;
        let mut y = vec![];
        for (k, b) in x.chunks(64).enumerate() {
            act(&r, k);
            y.extend(r.mono(b));
        }
        use ct_dsp::filter::*;
        let mut hp = [Biquad::new(), Biquad::new()];
        hp.iter_mut().for_each(|h| h.set(BiquadCoeffs::highpass(SR, 6000.0, 0.7)));
        let z: Vec<f32> = y.iter().map(|v| { let a = hp[0].tick(*v); hp[1].tick(a) }).collect();
        db(peak(&z[9600..]))
    };
    let put = |r: &Rig, id: &str, v: f32| r.shared.store_plain(r.shared.index_of(id).unwrap(), v);
    let still = splash(&|_, _| ());
    let cut = splash(&|r, k| put(r, "cutoff", if (k / 40) % 2 == 0 { 400.0 } else { 4000.0 }));
    let morph = splash(&|r, k| put(r, "morph", ((k / 40) % 2) as f32));
    let kind = splash(&|r, k| put(r, "type_a", ((k / 40) % 6) as f32));
    println!(" - assert: above 6 kHz: still {still:.0}, cutoff {cut:.0}, morph {morph:.0}, type {kind:.0} dBFS");
    assert!([cut, morph, kind].iter().all(|v| *v < -48.0));
}

/// A drag in the picture lands where the pointer lands.
#[test]
fn picture_can_be_dragged() {
    use ct_ui::{Headless, pos2, vec2};
    let shared = std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params));
    let get = |id: &str| shared.plain(shared.index_of(id).unwrap());
    let mut h = Headless::new(&PLUGIN, shared.clone(), true, 1.0);
    h.frame(vec![]);
    let r = ct_ui::editor::layout(&PLUGIN).hero.shrink2(vec2(18.0, 14.0));
    let at = |hz: f32, m: f32| pos2(r.left() + (hz / 20.0).log10() / 3.0 * r.width(), r.bottom() - 41.0 - m * (r.height() - 65.0));
    h.drag(at(700.0, 0.3), at(2000.0, 0.8), Default::default());
    println!(" - assert: dropped at 2000 Hz, 80 %: {:.0} Hz, {:.0} %", get("cutoff"), get("morph") * 100.0);
    assert!((get("cutoff") - 2000.0).abs() < 25.0 && (get("morph") - 0.8).abs() < 0.01);
}

/// More views, only when asked for: `CT_SCREENSHOTS=dir`.
#[test]
fn extra_pictures() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        screenshot(&PLUGIN, None, true, "sluice_d.png");
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), k % 2 == 0, &format!("sluice_{k}.png"));
        }
    }
}

/// Processor time of this thread, which other builds on the machine do not inflate.
#[test]
fn processor_time() {
    let cpu = || std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split(' ').next()?.parse::<f64>().ok());
    let (l, r) = music(SR, 3.0, 4);
    for m in [0.0, 0.5] {
        let mut g = Rig::new(&PLUGIN.def, SR);
        g.set(&[("morph", m)]);
        let Some(t) = cpu() else { return };
        g.run(&l, &r, None, &[]);
        let load = (cpu().unwrap() - t) * 1e-9 / 3.0 * 100.0;
        println!(" - assert: Morph {m}: {load:.1} % of a core");
        assert!(load < 15.0);
    }
}
