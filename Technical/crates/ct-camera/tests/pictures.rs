//! The real networks on real photographs, compared with Google's own published results.
//!
//! The photographs are Google's MediaPipe test pictures. Their licence is not stated one by one,
//! so they are not in this repository. `assets/README.md` says where to get them; then run
//! `CT_HAND_PICTURES=<folder> cargo test --release -p ct-camera --test pictures -- --nocapture`.
//! Without the folder these tests say so and pass.

use ct_camera::channels::{self, Hands};
use ct_camera::frame::Frame;
use ct_camera::nets::{MediaPipe, Nets};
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
        let f = Frame::open(&dir.join(format!("{name}.jpg"))).unwrap();
        let (want, label) = reference(&std::fs::read_to_string(dir.join(format!("{name}_landmarks.pbtxt"))).unwrap());
        assert_eq!(want.len(), 21);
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

#[test]
fn photographs_with_several_hands() {
    let Some(dir) = folder() else { return };
    let n = MediaPipe::load().unwrap();
    for name in ["left_hands", "right_hands", "male_full_height_hands"] {
        let mut f = Frame::open(&dir.join(format!("{name}.jpg"))).unwrap();
        for mirrored in [false, true] {
            let mut t = Tracker::default();
            t.step(&n, &f).unwrap();
            let show = |h: Option<&ct_camera::hand::Hand>| h.map_or("none".into(), |h| format!("at {:.0},{:.0} sure {:.2}", h.centre()[0], h.centre()[1], h.right));
            println!("{name} mirrored {mirrored}: right {}, left {}", show(t.right()), show(t.left()));
            f.mirror();
        }
    }
}

#[test]
fn speed() {
    let n = MediaPipe::load().unwrap();
    let middle = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v[v.len() / 2]
    };
    let time = |f: &dyn Fn()| middle((0..15).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f32() * 1000.0 }).collect());
    let p = time(&|| _ = n.palms(vec![0.4; 192 * 192 * 3]).unwrap());
    let h = time(&|| _ = n.hand(vec![0.4; 224 * 224 * 3]).unwrap());
    println!("palm detector {p:.1} ms, landmarks {h:.1} ms (median of 15, one core)");
}
