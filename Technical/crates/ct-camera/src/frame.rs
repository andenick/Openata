//! Pictures in memory, and the pixel formats cameras deliver.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    /// RGB, 8 bits, rows from the top.
    pub rgb: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    Yuyv,
    Nv12,
    Jpeg,
    Rgb,
    Bgr,
    Grey,
}

/// Video-range BT.601, which is what webcams send at this size.
fn yuv(y: u8, u: u8, v: u8) -> [u8; 3] {
    let c = 298 * (y as i32 - 16) + 128;
    let (d, e) = (u as i32 - 128, v as i32 - 128);
    [(c + 409 * e) >> 8, (c - 100 * d - 208 * e) >> 8, (c + 516 * d) >> 8].map(|x| x.clamp(0, 255) as u8)
}

impl Frame {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, rgb: vec![0; w * h * 3] }
    }
    pub fn get(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.w + x) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
    pub fn set(&mut self, x: usize, y: usize, c: [u8; 3]) {
        let i = (y * self.w + x) * 3;
        self.rgb[i..i + 3].copy_from_slice(&c);
    }
    /// Reads what a camera delivered. Rows may be padded; the row length follows from the size
    /// of the buffer. A short buffer is an error, never a panic.
    pub fn decode(kind: Pixels, w: usize, h: usize, data: &[u8]) -> Result<Self, String> {
        if kind == Pixels::Jpeg {
            return Self::from_jpeg(data);
        }
        if w < 2 || h < 2 {
            return Err(format!("the camera reported a picture of {w} by {h}"));
        }
        let (row, rows) = match kind {
            Pixels::Yuyv => (w * 2, h),
            Pixels::Nv12 => (w, h + h / 2),
            Pixels::Grey => (w, h),
            _ => (w * 3, h),
        };
        let stride = data.len() / rows;
        if stride < row {
            return Err(format!("the camera sent {} bytes where {} were expected", data.len(), row * rows));
        }
        let mut f = Self::new(w, h);
        for (y, out) in f.rgb.chunks_exact_mut(w * 3).enumerate() {
            let line = &data[y * stride..][..row];
            match kind {
                Pixels::Yuyv => {
                    for (o, i) in out.chunks_mut(6).zip(line.chunks_exact(4)) {
                        o[..3].copy_from_slice(&yuv(i[0], i[1], i[3]));
                        if o.len() == 6 {
                            o[3..].copy_from_slice(&yuv(i[2], i[1], i[3]));
                        }
                    }
                }
                Pixels::Nv12 => {
                    let chroma = &data[(h + (y / 2).min(h / 2 - 1)) * stride..][..row];
                    for (x, o) in out.chunks_exact_mut(3).enumerate() {
                        let k = (x & !1).min(w - 2);
                        o.copy_from_slice(&yuv(line[x], chroma[k], chroma[k + 1]));
                    }
                }
                Pixels::Rgb => out.copy_from_slice(line),
                Pixels::Bgr => out.chunks_exact_mut(3).zip(line.chunks_exact(3)).for_each(|(o, i)| o.copy_from_slice(&[i[2], i[1], i[0]])),
                Pixels::Grey => out.chunks_exact_mut(3).zip(line).for_each(|(o, &i)| o.fill(i)),
                Pixels::Jpeg => unreachable!(),
            }
        }
        Ok(f)
    }
    fn from_jpeg(data: &[u8]) -> Result<Self, String> {
        use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
        let opt = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB).set_max_width(8192).set_max_height(8192);
        let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(data), opt);
        let rgb = d.decode().map_err(|e| format!("the camera sent a damaged picture: {e:?}"))?;
        let (w, h) = d.dimensions().ok_or("the camera sent a picture without a size")?;
        if w * h * 3 != rgb.len() || w < 2 || h < 2 {
            return Err("the camera sent a picture of an unexpected size".into());
        }
        Ok(Self { w, h, rgb })
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        let i = image::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?.into_rgb8();
        let (w, h) = (i.width() as usize, i.height() as usize);
        if w < 16 || h < 16 {
            return Err(format!("{} is too small", path.display()));
        }
        Ok(Self { w, h, rgb: i.into_raw() })
    }
    /// Left and right swapped, so that the player sees a mirror.
    pub fn mirror(&mut self) {
        for row in self.rgb.chunks_exact_mut(self.w * 3) {
            let (mut a, mut b) = (0, self.w - 1);
            while a < b {
                for c in 0..3 {
                    row.swap(a * 3 + c, b * 3 + c);
                }
                a += 1;
                b -= 1;
            }
        }
    }
    /// Averages whole blocks until the picture is no wider than about 640. Large camera pictures
    /// carry no detail that the networks could use at their 192 and 224 pixels.
    pub fn shrink(self) -> Self {
        let k = self.w.max(self.h) / 640;
        if k < 2 {
            return self;
        }
        let mut o = Self::new(self.w / k, self.h / k);
        let n = (k * k) as u32;
        for y in 0..o.h {
            for x in 0..o.w {
                let mut s = [0u32; 3];
                for j in 0..k {
                    let i = ((y * k + j) * self.w + x * k) * 3;
                    for p in self.rgb[i..i + k * 3].chunks_exact(3) {
                        (0..3).for_each(|c| s[c] += p[c] as u32);
                    }
                }
                o.set(x, y, s.map(|v| (v / n) as u8));
            }
        }
        o
    }
    /// Bilinear, pixel centres at .5, black outside the picture. 0 to 255.
    pub fn sample(&self, x: f32, y: f32) -> [f32; 3] {
        let (x, y) = (x - 0.5, y - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as isize, y0 as isize);
        let mut o = [0.0; 3];
        for (dx, dy, k) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            let (x, y) = (x0 + dx, y0 + dy);
            if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
                let i = (y as usize * self.w + x as usize) * 3;
                (0..3).for_each(|c| o[c] += self.rgb[i + c] as f32 * k);
            }
        }
        o
    }
}

/// The pictures of a folder in name order, or the one picture named.
pub fn stills(path: &Path) -> Result<Vec<PathBuf>, String> {
    if !path.is_dir() {
        return if path.is_file() { Ok(vec![path.into()]) } else { Err(format!("there is no {}", path.display())) };
    }
    let mut v: Vec<PathBuf> = std::fs::read_dir(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| ["png", "jpg", "jpeg"].contains(&x.to_lowercase().as_str())))
        .collect();
    v.sort();
    if v.is_empty() { Err(format!("{} has no PNG or JPEG pictures", path.display())) } else { Ok(v) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_agree_on_the_same_picture() {
        // Left half bright, right half dark, neutral colour. Rows padded by 8 bytes.
        let (w, h) = (16, 8);
        let y = |x: usize| if x < 8 { 200u8 } else { 50 };
        let pad = |mut r: Vec<u8>| {
            r.extend([99; 8]);
            r
        };
        let yuyv: Vec<u8> = (0..h).flat_map(|_| pad((0..w).flat_map(|x| [y(x), 128]).collect())).collect();
        let mut nv12: Vec<u8> = (0..h).flat_map(|_| pad((0..w).map(y).collect())).collect();
        nv12.extend((0..h / 2).flat_map(|_| pad(vec![128; w])));
        let a = Frame::decode(Pixels::Yuyv, w, h, &yuyv).unwrap();
        let b = Frame::decode(Pixels::Nv12, w, h, &nv12).unwrap();
        assert_eq!(a, b);
        assert_eq!((a.get(0, 0), a.get(15, 7)), ([214; 3], [40; 3]));
        // Red: U below, V above the middle.
        let red = Frame::decode(Pixels::Yuyv, 2, 2, &[81, 90, 81, 240, 81, 90, 81, 240]).unwrap();
        let p = red.get(1, 1);
        assert!(p[0] > 250 && p[1] < 5 && p[2] < 5, "{p:?}");
        assert_eq!(Frame::decode(Pixels::Bgr, 2, 2, &[1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3]).unwrap().get(0, 0), [3, 2, 1]);
    }

    #[test]
    fn damaged_data_is_an_error_not_a_crash() {
        for k in [Pixels::Yuyv, Pixels::Nv12, Pixels::Jpeg, Pixels::Rgb, Pixels::Bgr, Pixels::Grey] {
            for n in [0, 1, 17, 100] {
                assert!(Frame::decode(k, 64, 48, &vec![7; n]).is_err(), "{k:?} {n}");
            }
            assert!(Frame::decode(k, 0, 0, &[]).is_err());
        }
    }

    #[test]
    fn mirror_shrink_sample() {
        let mut f = Frame::new(1280, 960);
        for y in 0..960 {
            for x in 0..1280 {
                f.set(x, y, [(x / 8) as u8, (y / 8) as u8, 30]);
            }
        }
        let s = f.clone().shrink();
        assert_eq!((s.w, s.h), (640, 480));
        let v = s.sample(320.0, 240.0);
        assert!((v[0] - 80.0).abs() < 1.0 && (v[1] - 60.0).abs() < 1.0 && v[2] == 30.0, "{v:?}");
        assert_eq!(s.sample(-5.0, 10.0), [0.0; 3]);
        f.mirror();
        assert_eq!(f.get(0, 5), [159, 0, 30]);
    }
}
