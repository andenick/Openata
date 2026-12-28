//! The real networks on real photographs, compared with Google's own published results.
//!
//! The photographs are Google's MediaPipe test pictures. Their licence is not stated one by one,
//! so they are not in this repository. `assets/README.md` says where to get them; then run
//! `CT_HAND_PICTURES=<folder> cargo test --release -p ct-camera --test pictures -- --nocapture`.
//! Without the folder these tests say so and pass.

use ct_camera::channels::{self, Hands};
use ct_camera::frame::Frame;
use ct_camera::nets::{MediaPipe, Nets};
use ct_camera::settings::Settings;
use ct_camera::shape::Shaper;
use ct_camera::track::Tracker;
use std::path::PathBuf;
use std::time::Instant;

fn folder() -> Option<PathBuf> {
    let f = std::env::var_os("CT_HAND_PICTURES").map(PathBuf::from);
    if f.is_none() {
        println!("SKIPPED: CT_HAND_PICTURES is not set, so nothing was checked on photographs");
    }
    f
}

/// The 21 landmarks (0 to 1) and the "Left" or "Right" of a result file.
fn reference(text: &str) -> (Vec<[f32; 2]>, String) {
    let first = text.split("world_landmarks").next().unwrap();
    let get = |k: &str| first.lines().filter_map(|l| l.trim().strip_prefix(k)?.trim().parse::<f32>().ok()).collect::<Vec<_>>();
    let label = first.lines().find_map(|l| l.trim().strip_prefix("label:")).unwrap().trim().trim_matches('"').to_string();
    (get("x:").into_iter().zip(get("y:")).map(|(x, y)| [x, y]).collect(), label)
}

#[test]
fn networks_load_and_find_nothing_in_an_empty_picture() {
    let n = MediaPipe::load().unwrap();
    let mut t = Tracker::default();
    for level in [0, 128, 255] {
        let mut f = Frame::new(640, 480);
        f.rgb.fill(level);
        t.step(&n, &f).unwrap();
        assert!(t.right().is_none() && t.left().is_none());
    }
}

#[test]
fn landmarks_agree_with_google() {
    let Some(dir) = folder() else { return };
    let n = MediaPipe::load().unwrap();
    // Our crop differs slightly from Google's, so equality is not expected.
    for name in ["fist", "pointing_up", "pointing_up_rotated", "thumb_up", "victory"] {
        // As in the program: the picture is a mirror, the side is the player's own.
        let mut f = Frame::open(&dir.join(format!("{name}.jpg"))).unwrap();
        f.mirror();
        let (mut want, label) = reference(&std::fs::read_to_string(dir.join(format!("{name}_landmarks.pbtxt"))).unwrap());
        assert_eq!(want.len(), 21);
        want.iter_mut().for_each(|p| p[0] = 1.0 - p[0]);
        let mut t = Tracker::default();
        t.step(&n, &f).unwrap();
        let (side, h) = match (t.right(), t.left()) {
            (Some(h), None) => ("Right", h),
            (None, Some(h)) => ("Left", h),
            (r, l) => panic!("{name}: right {} left {}", r.is_some(), l.is_some()),
        };
        let palm = channels::size(h, 1.0);
        let errors: Vec<f32> = (0..21).map(|i| (h.points[i][0] - want[i][0] * f.w as f32).hypot(h.points[i][1] - want[i][1] * f.h as f32) / palm).collect();
        let mean = errors.iter().sum::<f32>() / 21.0;
        let v = Hands::default().read(Some(h), None, f.w, f.h);
        println!(
            "{name:<20} {side} (Google: {label}, sure {:.2})  mean error {:.1} % of the palm, worst {:.1} %  open {:.2} pinch {:.2} tilt {:.2} near {:.2}",
            h.right, 100.0 * mean, 100.0 * errors.iter().cloned().fold(0.0, f32::max), v[2].unwrap(), v[3].unwrap(), v[4].unwrap(), v[5].unwrap()
        );
        // Following the same picture must stay on the hand and settle.
        let first = h.centre();
        let mut at = vec![];
        for _ in 0..12 {
            t.step(&n, &f).unwrap();
            at.push(t.right().or(t.left()).expect("lost while following").centre());
        }
        let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) / palm;
        println!("{:20} followed 12 times: {:.1} % of the palm away, last step {:.2} %", "", 100.0 * far(first, at[11]), 100.0 * far(at[10], at[11]));
        assert!(far(first, at[11]) < 0.15 && far(at[10], at[11]) < 0.02);
        assert_eq!(side, label, "{name}");
        assert!(mean < 0.12, "{name}: {mean}");
    }
}

/// Which hand is it really? Judged by looking at the photographs, not by a result file: they show
/// the backs of two right hands and of two left hands.
#[test]
fn right_is_the_players_right() {
    let Some(dir) = folder() else { return };
    let n = MediaPipe::load().unwrap();
    for (name, right) in [("right_hands", true), ("left_hands", false)] {
        let mut f = Frame::open(&dir.join(format!("{name}.jpg"))).unwrap();
        f.mirror();
        let mut t = Tracker::default();
        t.step(&n, &f).unwrap();
        // Two hands never share a name, but the opinion about each is kept.
        let sure = [t.right().expect("two hands").right, t.left().expect("two hands").right];
        println!("{name}: how much each looks like the player's right hand: {sure:.2?}");
        assert!(sure.iter().all(|&s| if right { s > 0.8 } else { s < 0.2 }));
    }
    let mut f = Frame::open(&dir.join("male_full_height_hands.jpg")).unwrap();
    f.mirror();
    let mut t = Tracker::default();
    t.step(&n, &f).unwrap();
    // A whole person who faces the camera: in the mirror, the right hand is on the right.
    let (r, l) = (t.right().expect("right").centre(), t.left().expect("left").centre());
    println!("whole person: right hand at {r:.0?}, left hand at {l:.0?} in a picture {} wide", f.w);
    assert!(r[0] > l[0]);
}

/// The limits in `channels.rs` against real hands, whose pose is known from looking at them.
#[test]
fn poses_of_real_hands() {
    let Some(dir) = folder() else { return };
    let n = MediaPipe::load().unwrap();
    for (name, open) in [
        ("fist", 0.0..0.1),
        ("thumb_up", 0.0..0.15),
        ("pointing_up", 0.05..0.4),
        ("victory", 0.2..0.65),
        ("right_hands", 0.9..1.01),
        ("left_hands", 0.9..1.01),
        ("male_full_height_hands", 0.8..1.01),
    ] {
        let mut f = Frame::open(&dir.join(format!("{name}.jpg"))).unwrap();
        f.mirror();
        let mut t = Tracker::default();
        t.step(&n, &f).unwrap();
        for h in [t.right(), t.left()].into_iter().flatten() {
            let m = &h.metric;
            let (o, p) = (channels::openness(m), channels::pinch(m));
            println!(
                "{name:<23} stretch {:.2} fan {:.2} gap {:.2} index {:.2} -> open {o:.2} pinch {p:.2}",
                channels::stretch(m), channels::fan(m), channels::gap(m), channels::reach(m, 8)
            );
            assert!(open.contains(&o), "{name}: open {o}");
            assert!(p < 0.1, "{name}: nobody pinches here, but {p}");
        }
    }
}

/// A hand that does not move, seen by a noisy camera: how much do the finished values tremble?
#[test]
fn a_still_hand_is_still() {
    let Some(dir) = folder() else { return };
    let n = MediaPipe::load().unwrap();
    let mut clean = Frame::open(&dir.join("victory.jpg")).unwrap();
    clean.mirror();
    let (mut t, mut hands, mut shaper, s) = (Tracker::default(), Hands::default(), Shaper::default(), Settings::default());
    let mut seen: Vec<[[f32; 6]; 2]> = vec![];
    let mut seed = 1u32;
    for _ in 0..60 {
        let mut f = clean.clone();
        for v in &mut f.rgb {
            // Even noise of up to 12 steps of 255 either way, more than a webcam in a lit room.
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            *v = (*v as i32 + (seed >> 24) as i32 * 25 / 256 - 12).clamp(0, 255) as u8;
        }
        t.step(&n, &f).unwrap();
        let raw = hands.read(t.right(), t.left(), f.w, f.h);
        let out = shaper.step(&raw, &s, 1.0 / 30.0);
        seen.push([std::array::from_fn(|i| raw[i].expect("the hand is there")), std::array::from_fn(|i| out[i])]);
    }
    let shake = |k: usize, i: usize| {
        let v: Vec<f32> = seen[15..].iter().map(|x| x[k][i]).collect();
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
    };
    for (i, name) in ["height", "side", "open", "pinch", "tilt", "near"].iter().enumerate() {
        println!("still hand, noisy camera: {name:<7} trembles by {:.4}, after smoothing {:.4}", shake(0, i), shake(1, i));
        assert!(shake(1, i) < 0.008, "{name}");
    }
}

/// Milliseconds that this thread really had a processor, where the system tells (Linux). On a
/// busy machine the clock on the wall says more about the others than about us.
fn worked() -> Option<f32> {
    let t = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(t.split_whitespace().next()?.parse::<f64>().ok()? as f32 / 1e6)
}

#[test]
fn speed() {
    let n = MediaPipe::load().unwrap();
    let middle = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        (v[0], v[v.len() / 2])
    };
    let time = |name: &str, f: &dyn Fn()| {
        let (mut wall, mut cpu) = (vec![], vec![]);
        for _ in 0..25 {
            let (t, w) = (Instant::now(), worked());
            f();
            wall.push(t.elapsed().as_secs_f32() * 1000.0);
            cpu.push(worked().zip(w).map_or(f32::NAN, |(a, b)| a - b));
        }
        let (w, c) = (middle(wall), middle(cpu));
        println!("{name:<10} clock: best {:.1} median {:.1} ms   processor: best {:.1} median {:.1} ms", w.0, w.1, c.0, c.1);
    };
    time("palm", &|| _ = n.palms(vec![0.4; 192 * 192 * 3]).unwrap());
    time("landmarks", &|| _ = n.hand(vec![0.4; 224 * 224 * 3]).unwrap());
    let f = ct_camera::synth::draw(&ct_camera::synth::demo(1.0), 1.0);
    let l = ct_camera::geometry::Letterbox::new(640, 480, 192);
    time("letterbox", &|| _ = l.fit(&f, 192));
    let c = ct_camera::synth::demo(1.0)[0].hand().crop();
    time("crop", &|| _ = c.cut(&f, 224));
    let s = std::cell::RefCell::new(ct_camera::scene::Scene::new());
    time("scene", &|| _ = s.borrow_mut().read(&f));
}
