use ct_contour::{PLUGIN, shape::*};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

fn rig(v: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.set(v);
    r
}
/// Gain in dB for a steady tone, after it has settled.
fn gain(v: &[(&str, f32)], hz: f32, amp: f32) -> f32 {
    let x = sine(hz, amp, SR, 1.5);
    let y = rig(v).mono(&x);
    db(rms(&y[48_000..])) - db(rms(&x[48_000..]))
}
fn noise(secs: f32, amp: f32) -> Vec<f32> {
    let mut n = ct_dsp::util::Noise::new(5);
    n.prepare(SR);
    (0..(secs * SR) as usize).map(|_| n.pink() * amp).collect()
}

#[test]
fn defaults_return_the_input_bit_for_bit() {
    let (l, r) = music(SR, 1.0, 4);
    let out = rig(&[]).run(&l, &r, None, &[]);
    assert!(out.0 == l && out.1 == r);
}

/// The curve follows the analogue prototype up to 20 kHz, even at 44.1 kHz where ordinary digital
/// filters cramp by several dB: bells and shelves within 0.8 dB for bands up to 5 kHz and 1.5 dB
/// above, at the least favourable width.
#[test]
fn shapes_follow_the_analogue_curve() {
    use Kind::*;
    for kind in [Bell, LowShelf, HighShelf, Tilt, LowCut12, LowCut24, HighCut12, HighCut24, Notch] {
        let mut worst = [(0.0f64, String::new()), (0.0, String::new())];
        for sr in [44_100.0f32, 48_000.0, 192_000.0] {
            for f0 in [20.0f32, 100.0, 1000.0, 5000.0, 10_000.0, 16_000.0] {
                for q in [0.5f32, 0.71, 2.0, 10.0] {
                    if q > 2.0 && matches!(kind, LowShelf | HighShelf) {
                        continue;
                    }
                    for g in if kind.is_cut() { [0.0f32; 2] } else { [-12.0, 12.0] } {
                        let s = design(kind, f0, q, g, sr);
                        for i in 0..200 {
                            let hz = 20.0 * 1000f64.powf(i as f64 / 199.0);
                            let want = 10.0 * analogue(kind, f0 as f64, q as f64, g as f64, hz).log10();
                            let got = db_at(&s, hz as f32, sr) as f64;
                            // Below -40 dB nobody hears the difference.
                            if want < -40.0 {
                                continue;
                            }
                            let w = &mut worst[(f0 > 5000.0) as usize];
                            if (want - got).abs() > w.0 {
                                *w = ((want - got).abs(), format!("{kind:?} {f0} Hz Q {q} {g:+} dB at {hz:.0} Hz, sr {sr}: {got:.2}, analogue {want:.2}"));
                            }
                        }
                    }
                }
            }
        }
        println!(" - assert: up to 5 kHz {:?}; above {:?}", worst[0], worst[1]);
        let (low, high) = match kind {
            Bell | LowShelf | HighShelf | Tilt => (0.8, 1.5),
            Notch => (1.2, 9.0),
            _ => (1.5, 2.1),
        };
        assert!(worst[0].0 < low && worst[1].0 < high);
    }
}

/// What is heard is what is drawn.
#[test]
fn audio_matches_the_drawn_curve() {
    let v = [("lowmid_gain", 6.0), ("lowmid_freq", 400.0), ("high_gain", -8.0), ("low_type", 5.0), ("low_freq", 120.0), ("b5_type", 8.0), ("b5_freq", 1500.0)];
    let curve = |hz: f32| {
        [design(Kind::Bell, 400.0, 1.0, 6.0, SR), design(Kind::HighShelf, 8000.0, 0.71, -8.0, SR), design(Kind::LowCut24, 120.0, 0.71, 0.0, SR), design(Kind::Notch, 1500.0, 1.0, 0.0, SR)]
            .iter()
            .map(|s| db_at(s, hz, SR))
            .sum::<f32>()
    };
    let worst = [60.0, 120.0, 400.0, 1200.0, 3000.0, 8000.0, 15_000.0].iter().map(|&hz| (gain(&v, hz, 0.1) - curve(hz)).abs()).fold(0.0, f32::max);
    println!(" - assert: worst difference {worst:.4} dB");
    assert!(worst < 0.02);
}

/// A dynamic band leaves quiet tones alone, holds loud ones, and never goes beyond its range.
#[test]
fn dynamic_band_acts_only_when_loud() {
    let v = [("highmid_dyn", -6.0), ("highmid_thresh", -30.0), ("highmid_freq", 3000.0)];
    let at = |d: f32| gain(&v, 3000.0, 10f32.powf(d / 20.0));
    let (quiet, knee, loud) = (at(-40.0), at(-30.0), at(-6.0));
    println!(" - assert: 10 dB under {quiet:.2}, at threshold {knee:.2}, 24 dB over {loud:.2} dB");
    assert!(quiet.abs() < 0.01 && (-1.0..-0.2).contains(&knee) && (-6.0..-5.5).contains(&loud));
    // A loud bass note must not set off the high mids.
    assert!(gain(&v, 80.0, 0.5).abs() < 0.01);
}

#[test]
fn attack_and_release_take_the_time_they_say() {
    let mut r = rig(&[("highmid_dyn", -12.0), ("highmid_thresh", -40.0), ("highmid_freq", 4000.0), ("attack", 20.0), ("release", 200.0)]);
    r.block = 32;
    let on = sine(4000.0, 0.5, SR, 1.0);
    let mut trace = vec![];
    for k in 0..1500 {
        let x: Vec<f32> = (0..32).map(|i| if k < 750 { on[(k * 32 + i) % 48_000] } else { 0.0 }).collect();
        r.mono(&x);
        trace.push(r.shared.viz.get(2));
    }
    let full = trace[749];
    let ms = |from: usize, target: f32, down: bool| (trace[from..].iter().position(|v| if down { *v <= target } else { *v >= target }).unwrap() * 32) as f32 / 48.0;
    let (a, z) = (ms(0, full * 0.632, true), ms(750, full * 0.368, false));
    println!(" - assert: attack {a:.1} ms for 20, release {z:.1} ms for 200");
    assert!((a - 20.0).abs() < 3.0 && (z - 200.0).abs() < 12.0);
}

/// Sweeping, switching and soloing must not click. The measure is energy above 8 kHz that a 200 Hz
/// tone did not have before.
#[test]
fn moves_do_not_click() {
    let x = sine(200.0, 0.5, SR, 1.0);
    let splash = |act: &dyn Fn(&mut Rig, usize)| {
        let mut r = rig(&[("lowmid_gain", 9.0), ("lowmid_freq", 300.0)]);
        r.block = 64;
        let mut y = vec![];
        for (k, b) in x.chunks(64).enumerate() {
            act(&mut r, k);
            y.extend(r.mono(b));
        }
        let mut hp = [ct_dsp::filter::Biquad::new(), ct_dsp::filter::Biquad::new()];
        hp.iter_mut().for_each(|h| h.set(ct_dsp::filter::BiquadCoeffs::highpass(SR, 8000.0, 0.7)));
        let z: Vec<f32> = y.iter().map(|v| { let a = hp[0].tick(*v); hp[1].tick(a) }).collect();
        db(peak(&z[9600..]))
    };
    let put = |r: &Rig, id: &str, v: f32| r.shared.store_plain(r.shared.index_of(id).unwrap(), v);
    let still = splash(&|_, _| ());
    let sweep = splash(&|r, k| put(r, "lowmid_freq", if (k / 40) % 2 == 0 { 300.0 } else { 3000.0 }));
    let gain = splash(&|r, k| put(r, "lowmid_gain", if (k / 40) % 2 == 0 { 9.0 } else { -9.0 }));
    let kind = splash(&|r, k| put(r, "lowmid_type", ((k / 40) % 10) as f32));
    let solo = splash(&|r, k| put(r, "listen", ((k / 40) % 5) as f32));
    println!(" - assert: above 8 kHz: still {still:.0}, sweep {sweep:.0}, gain {gain:.0}, type {kind:.0}, listen {solo:.0} dBFS");
    assert!([sweep, gain, kind, solo].iter().all(|v| *v < -50.0));
}

/// Loudness of pink noise with and without the correction.
#[test]
fn match_level_cancels_loudness() {
    let lufs = |x: &[f32]| {
        let mut m = ct_dsp::meter::LoudnessMeter::new();
        m.prepare(SR);
        x.iter().for_each(|v| m.tick(*v, *v));
        m.integrated().unwrap()
    };
    let x = noise(4.0, 0.2);
    let dry = lufs(&x);
    let mut worst = 0.0f32;
    let mut most = 0.0f32;
    for v in [
        vec![("high_gain", 9.0)],
        vec![("low_gain", 9.0), ("lowmid_gain", -6.0)],
        vec![("highmid_gain", 12.0), ("highmid_q", 0.5)],
        vec![("low_type", 5.0), ("low_freq", 400.0), ("high_type", 7.0), ("high_freq", 3000.0)],
    ] {
        most = most.max((lufs(&rig(&v).mono(&x)) - dry).abs());
        let mut v = v.clone();
        v.push(("match", 1.0));
        let left = lufs(&rig(&v).mono(&x)) - dry;
        println!(" - assert: {left:+.2} LU");
        worst = worst.max(left.abs());
    }
    println!(" - assert: {worst:.2} LU left of up to {most:.1}");
    assert!(worst < 0.6 && most > 3.0);
}

/// Mid and side bands leave the other half bit-exact in level, and a keyed band ignores the input.
#[test]
fn place_and_sidechain() {
    let x = sine(1000.0, 0.25, SR, 1.0);
    let inv: Vec<f32> = x.iter().map(|v| -v).collect();
    let v = [("lowmid_freq", 1000.0), ("lowmid_gain", -12.0), ("lowmid_place", 2.0)];
    let mid = rig(&v).run(&x, &x, None, &[]).0;
    let side = rig(&v).run(&x, &inv, None, &[]).0;
    let d = |y: &[f32]| db(rms(&y[24_000..])) - db(rms(&x[24_000..]));
    assert!(d(&mid).abs() < 1e-3 && (d(&side) + 12.0).abs() < 0.01, "mid {} side {}", d(&mid), d(&side));
    let v = [("lowmid_freq", 1000.0), ("lowmid_dyn", -9.0), ("key", 1.0)];
    let z = vec![0.0; x.len()];
    let quiet = rig(&v).run(&x, &x, Some((&z, &z)), &[]).0;
    let loud = rig(&v).run(&x, &x, Some((&x, &x)), &[]).0;
    let none = rig(&v).run(&x, &x, None, &[]).0;
    println!(" - assert: key silent {:.2}, loud {:.2}, unrouted {:.2} dB", d(&quiet), d(&loud), d(&none));
    assert!(d(&quiet).abs() < 1e-3 && d(&loud) < -7.0 && d(&none).abs() < 1e-3);
}

/// More views, only when asked for: `CT_SCREENSHOTS=dir`.
#[test]
fn extra_pictures() {
    if std::env::var_os("CT_SCREENSHOTS").is_some() {
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), k % 2 == 0, &format!("contour_{k}.png"));
        }
    }
}

/// The picture is the instrument: a drag on a handle must land where the pointer lands, the bracket
/// must set the dynamic range, and a double-click must add a band.
#[test]
fn curve_can_be_dragged() {
    use ct_ui::{Headless, pos2};
    let shared = std::sync::Arc::new(ct_core::Shared::new(PLUGIN.def.params));
    let get = |id: &str| shared.plain(shared.index_of(id).unwrap());
    let mut h = Headless::new(&PLUGIN, shared.clone(), true, 1.0);
    h.frame(vec![]);
    let field = ct_ui::editor::layout(&PLUGIN).hero.shrink2(ct_ui::vec2(18.0, 14.0));
    let (w, tall) = (field.width() - 202.0, field.height() - 17.0);
    let at = |hz: f32, db: f32| pos2(field.left() + (hz / 20.0).ln() / 1000f32.ln() * w, field.top() + tall * (0.5 - db / 40.0));
    h.drag(at(350.0, 0.0), at(700.0, 6.0), Default::default());
    println!(" - assert: dropped at 700 Hz +6 dB, got {:.0} Hz {:+.2} dB", get("lowmid_freq"), get("lowmid_gain"));
    assert!((get("lowmid_freq") - 700.0).abs() < 8.0 && (get("lowmid_gain") - 6.0).abs() < 0.1);
    let grip = |db: f32| at(700.0, db) + ct_ui::vec2(19.0, 0.0);
    h.drag(grip(6.0), grip(-2.0), Default::default());
    assert!((get("lowmid_dyn") + 8.0).abs() < 0.1, "range {}", get("lowmid_dyn"));
    for _ in 0..40 {
        h.frame(vec![]);
    }
    let p = at(5000.0, -9.0);
    let b = |pressed| ct_ui::egui::Event::PointerButton { pos: p, button: ct_ui::egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    for e in [ct_ui::egui::Event::PointerMoved(p), b(true), b(false), b(true), b(false)] {
        h.frame(vec![e]);
    }
    h.frame(vec![]);
    println!(" - assert: added {} at {:.0} Hz {:+.2} dB", get("b5_type"), get("b5_freq"), get("b5_gain"));
    assert!(get("b5_type") == 1.0 && (get("b5_freq") - 5000.0).abs() < 60.0 && (get("b5_gain") + 9.0).abs() < 0.2);
}
