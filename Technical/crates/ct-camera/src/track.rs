//! Following up to two hands from picture to picture.
//!
//! The palm detector looks at the whole picture and only runs while a hand is missing. Once a hand
//! is known, its own landmarks say where to look next, so each picture costs one landmark run per
//! hand.

use crate::frame::Frame;
use crate::geometry::{Crop, Letterbox};
use crate::hand::{self, Hand};
use crate::nets::Nets;
use crate::palm::{self, Palm};
use std::time::Instant;

/// Below this the landmark network says that there is no hand in the crop.
const PRESENT: f32 = 0.5;
/// Pictures between two searches: with no hand, and while one is already followed.
const SEARCH_EMPTY: u32 = 2;
const SEARCH_ONE: u32 = 10;

struct Track {
    hand: Hand,
    /// Running average of the network's opinion, 1 for a right hand.
    right: f32,
    is_right: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    /// Milliseconds for the last palm search and for following the hands. Zero if not done.
    pub palm: f32,
    pub hand: f32,
}

#[derive(Default)]
pub struct Tracker {
    tracks: Vec<Track>,
    wait: u32,
    pub cost: Cost,
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Two results describe the same hand if they sit within 0.4 of a hand's width.
fn same(a: &Hand, b: &Hand) -> bool {
    let n = hand::POINTS as f32;
    let d = (0..hand::POINTS).map(|i| far(a.xy(i), b.xy(i))).sum::<f32>() / n;
    d < 0.2 * a.crop().size.min(b.crop().size)
}

impl Tracker {
    fn look(nets: &dyn Nets, f: &Frame, crop: Crop) -> Result<Option<Hand>, String> {
        if !crop.is_usable() {
            return Ok(None);
        }
        let raw = nets.hand(crop.cut(f, hand::INPUT))?;
        if !raw.is_finite() || raw.confidence < PRESENT {
            return Ok(None);
        }
        let h = raw.place(&crop);
        // A hand whose palm has left the picture is guesswork.
        let c = h.centre();
        let inside = c[0] > 0.0 && c[1] > 0.0 && c[0] < f.w as f32 && c[1] < f.h as f32;
        Ok(inside.then_some(h))
    }
    /// Follows the known hands and, if asked, searches the whole picture meanwhile. Each job gets
    /// a thread of its own, so a picture takes as long as its slowest job, not as long as all.
    fn look_around(&self, nets: &dyn Nets, f: &Frame, search: bool) -> Result<(Vec<Option<Hand>>, Vec<Palm>, Cost), String> {
        let ms = |t: Instant| t.elapsed().as_secs_f32() * 1000.0;
        std::thread::scope(|s| {
            let find = || {
                let t = Instant::now();
                let l = Letterbox::new(f.w, f.h, palm::INPUT);
                let (fields, scores) = nets.palms(l.fit(f, palm::INPUT))?;
                Ok::<_, String>((palm::read(&fields, &scores, &l), ms(t)))
            };
            let t = Instant::now();
            // The last job runs here, the others in threads of their own.
            let mut crops: Vec<Crop> = self.tracks.iter().map(|t| t.hand.crop()).collect();
            let here = crops.pop();
            let others: Vec<_> = crops.into_iter().map(|c| s.spawn(move || Self::look(nets, f, c))).collect();
            let aside = (search && here.is_some()).then(|| s.spawn(find));
            let last = here.map(|c| Self::look(nets, f, c));
            let died = |_| "hand tracking stopped unexpectedly".to_string();
            let mut hands = vec![];
            for o in others {
                hands.push(o.join().map_err(died)??);
            }
            if let Some(h) = last {
                hands.push(h?);
            }
            let hand = if hands.is_empty() { 0.0 } else { ms(t) };
            let (palms, palm) = match aside {
                Some(p) => p.join().map_err(died)??,
                None if search => find()?,
                None => (vec![], 0.0),
            };
            Ok((hands, palms, Cost { palm, hand }))
        })
    }

    /// `f` is mirrored, as the player sees it.
    pub fn step(&mut self, nets: &dyn Nets, f: &Frame) -> Result<(), String> {
        self.wait = self.wait.saturating_sub(1);
        let search = self.tracks.len() < 2 && self.wait == 0;
        let (found, palms, cost) = self.look_around(nets, f, search)?;
        self.cost = cost;
        let mut found = found.into_iter();
        self.tracks.retain_mut(|t| match found.next().flatten() {
            Some(h) => {
                t.right += (h.right - t.right) * 0.2;
                t.hand = h;
                true
            }
            None => false,
        });
        if self.tracks.len() == 2 && same(&self.tracks[0].hand, &self.tracks[1].hand) {
            // Two tracks slid onto one hand.
            let weaker = usize::from(self.tracks[0].hand.confidence >= self.tracks[1].hand.confidence);
            self.tracks.remove(weaker);
        }
        if search {
            self.meet(nets, f, &palms)?;
            self.wait = if self.tracks.is_empty() { SEARCH_EMPTY } else { SEARCH_ONE };
        } else if self.tracks.is_empty() {
            // The last hand was just lost: look for it again in the next picture.
            self.wait = 0;
        }
        self.name_sides();
        Ok(())
    }

    /// Starts to follow palms that are not known yet.
    fn meet(&mut self, nets: &dyn Nets, f: &Frame, palms: &[Palm]) -> Result<(), String> {
        for p in palms.iter().take(4) {
            if self.tracks.len() == 2 {
                break;
            }
            let known = |t: &Track| far(t.hand.centre(), p.centre()) < 0.25 * t.hand.crop().size;
            if self.tracks.iter().any(known) {
                continue;
            }
            // Look twice: the second crop comes from the landmarks and fits better.
            let Some(first) = Self::look(nets, f, p.crop())? else { continue };
            let Some(h) = Self::look(nets, f, first.crop())? else { continue };
            if !self.tracks.iter().any(|t| same(&t.hand, &h)) {
                self.tracks.push(Track { right: h.right, is_right: h.right >= 0.5, hand: h });
            }
        }
        Ok(())
    }

    /// Gives each hand a side. One player has one of each, so two hands never share a side; and a
    /// hand changes sides only when the network insists.
    fn name_sides(&mut self) {
        match &mut self.tracks[..] {
            [t] => {
                if (t.right - 0.5).abs() > 0.2 {
                    t.is_right = t.right > 0.5;
                }
            }
            [a, b] => {
                let d = a.right - b.right;
                if a.is_right == b.is_right || d.abs() > 0.3 {
                    a.is_right = if d.abs() > 0.05 { d > 0.0 } else { a.hand.centre()[0] > b.hand.centre()[0] };
                    b.is_right = !a.is_right;
                }
            }
            _ => {}
        }
    }
    pub fn right(&self) -> Option<&Hand> {
        self.tracks.iter().find(|t| t.is_right).map(|t| &t.hand)
    }
    pub fn left(&self) -> Option<&Hand> {
        self.tracks.iter().find(|t| !t.is_right).map(|t| &t.hand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::Raw;
    use crate::synth::Pose;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    /// Answers for hands at known places, as perfect networks would, and counts the calls. The
    /// crop is not passed to a network, so a corner of the picture carries its coordinates.
    #[derive(Default)]
    struct Oracle {
        poses: Mutex<Vec<Pose>>,
        crops: Mutex<Vec<Crop>>,
        palm_runs: AtomicU32,
        hand_runs: AtomicU32,
    }
    impl Oracle {
        fn palm_of(p: &Pose) -> Palm {
            let h = p.hand();
            let k = [0, 5, 9, 13, 17, 1, 2].map(|i| h.xy(i));
            let r = 0.65 * p.size * p.h;
            let c = [k.iter().map(|q| q[0]).sum::<f32>() / 7.0, k.iter().map(|q| q[1]).sum::<f32>() / 7.0];
            Palm { score: 0.9, area: [c[0] - r, c[1] - r, c[0] + r, c[1] + r], points: k }
        }
    }
    impl Nets for Oracle {
        fn palms(&self, _: Vec<f32>) -> Result<(Vec<f32>, Vec<f32>), String> {
            self.palm_runs.fetch_add(1, Relaxed);
            let l = Letterbox::new(640, 480, palm::INPUT);
            let p: Vec<_> = self.poses.lock().unwrap().iter().enumerate().map(|(i, p)| (700 + 500 * i, Self::palm_of(p))).collect();
            Ok(crate::palm::tests::encode(&p, &l))
        }
        fn hand(&self, input: Vec<f32>) -> Result<Raw, String> {
            self.hand_runs.fetch_add(1, Relaxed);
            // The picture is a colour ramp: red is x, green is y. Three pixels give the crop back.
            let n = hand::INPUT;
            let at = |i: usize, j: usize| [input[(j * n + i) * 3] * 255.0 * 4.0 + 2.0, input[(j * n + i) * 3 + 1] * 255.0 * 4.0 + 2.0];
            let m = n / 2;
            let (l, r) = (at(m - 80, m), at(m + 80, m));
            // Pixel m has its middle half a pixel past the middle of the crop.
            let step = [(r[0] - l[0]) / 160.0, (r[1] - l[1]) / 160.0];
            let c = [(l[0] + r[0] - step[0] + step[1]) / 2.0, (l[1] + r[1] - step[1] - step[0]) / 2.0];
            let crop = Crop { x: c[0], y: c[1], size: step[0].hypot(step[1]) * n as f32, angle: step[1].atan2(step[0]) };
            self.crops.lock().unwrap().push(crop);
            let poses = self.poses.lock().unwrap();
            let near = poses.iter().min_by(|a, b| far(a.hand().centre(), c).total_cmp(&far(b.hand().centre(), c)));
            Ok(match near {
                Some(p) if far(p.hand().centre(), c) < crop.size * 0.4 => p.raw(&crop),
                _ => Raw { points: [[0.0; 3]; 21], metric: [[0.0; 3]; 21], confidence: 0.01, looks_right: 0.5 },
            })
        }
    }
    fn ramp() -> Frame {
        let mut f = Frame::new(640, 480);
        for y in 0..480 {
            for x in 0..640 {
                f.set(x, y, [(x / 4) as u8, (y / 4) as u8, 0]);
            }
        }
        f
    }

    #[test]
    fn follows_two_hands_and_rarely_searches() {
        let (o, f, mut t) = (Oracle::default(), ramp(), Tracker::default());
        let pose = |k: usize| {
            let k = k as f32;
            [
                Pose { x: 0.65 + 0.12 * (k * 0.15).sin(), y: 0.5 + 0.1 * (k * 0.1).cos(), lean: 30.0 * (k * 0.08).sin(), size: 0.15, ..Pose::default() },
                Pose { right: false, x: 0.28, y: 0.55 - 0.1 * (k * 0.12).sin(), curl: 0.5, size: 0.15, ..Pose::default() },
            ]
        };
        let mut worst: f32 = 0.0;
        for k in 0..90 {
            let p = pose(k);
            *o.poses.lock().unwrap() = p.to_vec();
            t.step(&o, &f).unwrap();
            for (got, p) in [(t.right(), p[0]), (t.left(), p[1])] {
                let (got, want) = (got.unwrap_or_else(|| panic!("lost at {k}")), p.hand());
                worst = (0..21).map(|i| far(got.xy(i), want.xy(i))).fold(worst, f32::max);
            }
        }
        // The colour ramp has steps of four pixels, which limits what this test can resolve.
        println!("tracking with perfect networks: worst error {worst:.1} pixels, {} searches in 90 pictures", o.palm_runs.load(Relaxed));
        assert!(worst < 6.0);
        assert_eq!(o.palm_runs.load(Relaxed), 1);
        // The right hand leaves: gone at once, the left one goes on, and searches are spaced out.
        o.poses.lock().unwrap().remove(0);
        for _ in 0..30 {
            t.step(&o, &f).unwrap();
        }
        assert!(t.right().is_none() && t.left().is_some());
        assert!((3..=5).contains(&o.palm_runs.load(Relaxed)));
        o.poses.lock().unwrap().clear();
        t.step(&o, &f).unwrap();
        assert!(t.left().is_none());
    }

    #[test]
    fn sides_are_steady_and_never_shared() {
        let hand = |right: f32, x: f32| {
            let mut h = Pose { x, ..Pose::default() }.hand();
            h.right = right;
            h
        };
        let track = |right: f32, x| Track { hand: hand(right, x), right, is_right: right >= 0.5 };
        let mut t = Tracker { tracks: vec![track(0.9, 0.7)], ..Tracker::default() };
        // One doubtful opinion does not swap a hand.
        t.tracks[0].right = 0.45;
        t.name_sides();
        assert!(t.right().is_some());
        t.tracks[0].right = 0.2;
        t.name_sides();
        assert!(t.left().is_some() && t.right().is_none());
        // Both look like right hands: the more convincing one wins.
        let mut t = Tracker { tracks: vec![track(0.95, 0.3), track(0.7, 0.8)], ..Tracker::default() };
        t.name_sides();
        assert!(t.right().unwrap().centre()[0] < t.left().unwrap().centre()[0]);
        // No difference at all: the one on the player's right.
        let mut t = Tracker { tracks: vec![track(0.9, 0.3), track(0.9, 0.8)], ..Tracker::default() };
        t.name_sides();
        assert!(t.right().unwrap().centre()[0] > t.left().unwrap().centre()[0]);
    }
}
