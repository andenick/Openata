//! A tracked hand: 21 landmarks, numbered as in MediaPipe (0 wrist, 1 to 4 thumb, 5 to 8 index
//! finger, and so on to 20, the tip of the little finger).

use crate::geometry::Crop;

pub const INPUT: usize = 224;
pub const POINTS: usize = 21;
pub type Points = [[f32; 3]; POINTS];
/// Pairs of landmarks that are joined by a line in the drawing.
pub const BONES: [(usize, usize); 21] = [
    (0, 1), (1, 2), (2, 3), (3, 4), (0, 5), (5, 6), (6, 7), (7, 8), (5, 9), (9, 10), (10, 11), (11, 12), (9, 13), (13, 14),
    (14, 15), (15, 16), (13, 17), (0, 17), (17, 18), (18, 19), (19, 20),
];

#[derive(Clone, Debug)]
pub struct Hand {
    /// Picture pixels; depth in the same unit, relative to the wrist, negative towards the camera.
    pub points: Points,
    /// The same hand in metres, which does not shrink with distance.
    pub metric: Points,
    pub confidence: f32,
    /// 1 for certainly the player's right hand, 0 for the left one.
    pub right: f32,
}

/// The landmark network's answer. Points are in crop pixels, 0 to [`INPUT`].
#[derive(Clone, Debug)]
pub struct Raw {
    pub points: Points,
    pub metric: Points,
    pub confidence: f32,
    /// 1 for what looks like a right hand. In a mirror that is the left one.
    pub looks_right: f32,
}

impl Raw {
    /// `c` is a crop of a mirrored picture.
    ///
    /// Google's documentation can be read as if the network expected mirrored pictures. It does
    /// not: on Google's photographs of right hands, not mirrored, it answers "right" with 0.95,
    /// and mirrored with 0.04. `tests/pictures.rs` checks this.
    pub fn place(&self, c: &Crop) -> Hand {
        let n = INPUT as f32;
        let k = c.size / n;
        Hand {
            points: self.points.map(|p| {
                let q = c.to_picture(p[0] / n, p[1] / n);
                [q[0], q[1], p[2] * k]
            }),
            metric: self.metric,
            confidence: self.confidence,
            right: 1.0 - self.looks_right,
        }
    }
    pub fn is_finite(&self) -> bool {
        self.points.iter().chain(&self.metric).flatten().all(|v| v.is_finite()) && self.confidence.is_finite() && self.looks_right.is_finite()
    }
}

impl Hand {
    pub fn xy(&self, i: usize) -> [f32; 2] {
        [self.points[i][0], self.points[i][1]]
    }
    /// Middle of the palm, steadier than any single landmark.
    pub fn centre(&self) -> [f32; 2] {
        let s = [0, 5, 9, 13, 17].iter().fold([0.0; 2], |s, &i| [s[0] + self.points[i][0], s[1] + self.points[i][1]]);
        [s[0] / 5.0, s[1] / 5.0]
    }
    /// Where to look in the next picture. The points without the outer finger joints, the lift
    /// of 0.1 and the factor of 2 follow MediaPipe's tracking graph (Apache-2.0).
    pub fn crop(&self) -> Crop {
        let k = [0, 1, 2, 3, 5, 6, 9, 10, 13, 14, 17, 18];
        let (i, m, r) = (self.xy(5), self.xy(9), self.xy(13));
        let tip = [(i[0] + r[0]) / 4.0 + m[0] / 2.0, (i[1] + r[1]) / 4.0 + m[1] / 2.0];
        Crop::around(k.iter().map(|&i| self.xy(i)), self.xy(0), tip, 0.1, 2.0)
    }
}
