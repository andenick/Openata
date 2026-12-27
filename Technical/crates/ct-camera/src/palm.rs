//! Reading the palm detector's output: 2016 anchors, each with a box, seven points and a score.
//! The layout and the settings for the next step (2.6 times the box, moved up by half its height)
//! are those of MediaPipe's hand tracking graph (Apache-2.0, see `assets/README.md`).

use crate::geometry::{Crop, Letterbox, lean};

pub const INPUT: usize = 192;
pub const ANCHORS: usize = 2016;
/// Box (centre and size) and seven points.
pub const FIELDS: usize = 18;
const THRESHOLD: f32 = 0.5;
const OVERLAP: f32 = 0.3;

#[derive(Clone, Debug)]
pub struct Palm {
    pub score: f32,
    /// Left, top, right, bottom in picture pixels.
    pub area: [f32; 4],
    /// Wrist, the four finger bases from index to little finger, two thumb joints.
    pub points: [[f32; 2]; 7],
}

/// Centre of anchor `i`, 0 to 1: a 24 by 24 grid with two per cell, then 12 by 12 with six.
pub fn anchor(i: usize) -> [f32; 2] {
    let (cell, n) = if i < 1152 { (i / 2, 24) } else { ((i - 1152) / 6, 12) };
    [((cell % n) as f32 + 0.5) / n as f32, ((cell / n) as f32 + 0.5) / n as f32]
}

fn overlap(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let i = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let s = |r: &[f32; 4]| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
    i / (s(a) + s(b) - i).max(1e-9)
}

/// Best palms first, duplicates removed.
pub fn read(fields: &[f32], scores: &[f32], l: &Letterbox) -> Vec<Palm> {
    let n = INPUT as f32;
    let mut all: Vec<Palm> = fields
        .chunks_exact(FIELDS)
        .zip(scores)
        .enumerate()
        .filter_map(|(i, (f, &s))| {
            let score = 1.0 / (1.0 + (-s).exp());
            // Also drops anything that is not a number.
            if !(score > THRESHOLD && f.iter().all(|v| v.is_finite())) {
                return None;
            }
            let a = anchor(i).map(|v| v * n);
            let at = |k: usize| l.to_picture(f[k] + a[0], f[k + 1] + a[1]);
            let (c, w, h) = (at(0), f[2].abs() * l.scale / 2.0, f[3].abs() * l.scale / 2.0);
            Some(Palm { score, area: [c[0] - w, c[1] - h, c[0] + w, c[1] + h], points: std::array::from_fn(|k| at(4 + 2 * k)) })
        })
        .collect();
    all.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Palm> = vec![];
    for p in all {
        if kept.iter().all(|k| overlap(&k.area, &p.area) <= OVERLAP) {
            kept.push(p);
        }
    }
    kept
}

impl Palm {
    /// Where the whole hand must be, for the landmark network.
    pub fn crop(&self) -> Crop {
        let angle = lean(self.points[0], self.points[2]);
        let (w, h) = (self.area[2] - self.area[0], self.area[3] - self.area[1]);
        let c = self.centre();
        Crop { x: c[0] + 0.5 * h * angle.sin(), y: c[1] - 0.5 * h * angle.cos(), size: 2.6 * w.max(h), angle }
    }
    pub fn centre(&self) -> [f32; 2] {
        [(self.area[0] + self.area[2]) / 2.0, (self.area[1] + self.area[3]) / 2.0]
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// What the network would say for these palms: the inverse of `read`.
    pub fn encode(palms: &[(usize, Palm)], l: &Letterbox) -> (Vec<f32>, Vec<f32>) {
        let (mut f, mut s) = (vec![0.0; ANCHORS * FIELDS], vec![-20.0; ANCHORS]);
        for (i, p) in palms {
            let a = anchor(*i).map(|v| v * INPUT as f32);
            let o = &mut f[i * FIELDS..][..FIELDS];
            let c = p.centre();
            let c = l.from_picture(c[0], c[1]);
            o[..4].copy_from_slice(&[c[0] - a[0], c[1] - a[1], (p.area[2] - p.area[0]) / l.scale, (p.area[3] - p.area[1]) / l.scale]);
            for (k, q) in p.points.iter().enumerate() {
                let q = l.from_picture(q[0], q[1]);
                o[4 + 2 * k] = q[0] - a[0];
                o[5 + 2 * k] = q[1] - a[1];
            }
            s[*i] = (p.score / (1.0 - p.score)).ln();
        }
        (f, s)
    }

    #[test]
    fn anchors_match_a_published_table() {
        // Rows of the 2016 anchors that OpenCV Zoo prints for this detector (Apache-2.0).
        // All 2016 were compared once by script; the largest difference was 3e-8.
        for (i, x, y) in [
            (0, 0.02083333, 0.02083333),
            (1, 0.02083333, 0.02083333),
            (2, 0.0625, 0.02083333),
            (50, 0.0625, 0.0625),
            (1151, 0.9791667, 0.9791667),
            (1152, 0.04166667, 0.04166667),
            (1158, 0.125, 0.04166667),
            (2015, 0.9583333, 0.9583333),
        ] {
            let a = anchor(i);
            assert!((a[0] - x).abs() < 1e-6 && (a[1] - y).abs() < 1e-6, "{i}: {a:?}");
        }
    }

    pub fn palm(x: f32, y: f32, r: f32, score: f32) -> Palm {
        Palm {
            score,
            area: [x - r, y - r, x + r, y + r],
            points: [[0.0, 1.0], [-0.6, -0.7], [-0.1, -0.9], [0.4, -0.8], [0.8, -0.5], [-0.6, 0.6], [-1.0, 0.0]].map(|p: [f32; 2]| [x + p[0] * r, y + p[1] * r]),
        }
    }

    #[test]
    fn palms_come_back_where_they_were() {
        let l = Letterbox::new(640, 480, INPUT);
        let want = [palm(150.0, 200.0, 40.0, 0.95), palm(152.0, 204.0, 41.0, 0.8), palm(500.0, 300.0, 60.0, 0.7), palm(320.0, 100.0, 30.0, 0.3)];
        let (f, s) = encode(&[(300, want[0].clone()), (301, want[1].clone()), (1700, want[2].clone()), (900, want[3].clone())], &l);
        let got = read(&f, &s, &l);
        assert_eq!(got.len(), 2, "one duplicate and one below the threshold must go");
        let mut worst: f32 = 0.0;
        for (g, w) in got.iter().zip([&want[0], &want[2]]) {
            assert!((g.score - w.score).abs() < 1e-3);
            for (p, q) in g.points.iter().zip(&w.points) {
                worst = worst.max((p[0] - q[0]).abs()).max((p[1] - q[1]).abs());
            }
        }
        println!("palm round trip: worst error {worst:.1e} pixels");
        assert!(worst < 1e-3);
        assert!(read(&vec![f32::NAN; ANCHORS * FIELDS], &vec![f32::NAN; ANCHORS], &l).is_empty());
    }
}
