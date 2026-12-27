//! Where pictures come from: a camera, picture files, or the built-in demonstration.

use crate::frame::{Frame, Pixels, stills};
use crate::hand::Hand;
use crate::synth;
use nokhwa::utils::{ApiBackend, CameraFormat, CameraIndex, FrameFormat, RequestedFormat, RequestedFormatType, Resolution};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const FORMATS: [FrameFormat; 6] = [FrameFormat::YUYV, FrameFormat::NV12, FrameFormat::MJPEG, FrameFormat::RAWRGB, FrameFormat::RAWBGR, FrameFormat::GRAY];

/// What the user asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// By name; empty takes the first.
    Camera(String),
    /// One picture, or a folder played in name order, over and over.
    Files(PathBuf),
    /// Drawn hands that move by themselves.
    Demo,
}

pub struct Shot {
    pub frame: Frame,
    /// Set by the demonstration, which knows its hands and needs no network.
    pub hands: Option<Vec<Hand>>,
}

pub struct Camera {
    pub name: String,
    index: CameraIndex,
}

/// Cameras in the order the system lists them. Does not switch any of them on.
pub fn cameras() -> Result<Vec<Camera>, String> {
    let list = nokhwa::query(ApiBackend::Auto).map_err(|e| format!("cannot list the cameras: {e}"))?;
    let mut out: Vec<Camera> = vec![];
    for c in list {
        // Windows pads names with zeros. Twins get a number, because the name is what we save.
        let base = c.human_name().trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string();
        let base = if base.is_empty() { "Camera".into() } else { base };
        let twins = out.iter().filter(|o| o.name == base || o.name.starts_with(&format!("{base} ("))).count();
        let name = if twins == 0 { base } else { format!("{base} ({})", twins + 1) };
        out.push(Camera { name, index: c.index().clone() });
    }
    Ok(out)
}

/// The mode closest to 640 by 480 at 30 pictures a second, preferring cheap formats.
pub fn choose(modes: &[CameraFormat]) -> Option<CameraFormat> {
    let cost = |m: &CameraFormat| {
        let size = ((m.width() * m.height()).max(1) as f32 / (640.0 * 480.0)).log2();
        // Too small loses fingers; too large only costs time.
        let size = if size < 0.0 { -3.0 * size } else { size };
        let shape = (m.width() as f32 / m.height().max(1) as f32 - 4.0 / 3.0).abs() * 0.2;
        let rate = match m.frame_rate() {
            0..24 => 4.0,
            24..=31 => 0.0,
            _ => 0.3,
        };
        let format = match m.format() {
            FrameFormat::YUYV | FrameFormat::NV12 => 0.0,
            FrameFormat::RAWRGB | FrameFormat::RAWBGR => 0.05,
            FrameFormat::MJPEG => 0.2,
            FrameFormat::GRAY => 6.0,
        };
        size + shape + rate + format
    };
    modes.iter().min_by(|a, b| cost(a).total_cmp(&cost(b))).copied()
}

fn explain(name: &str, e: &str) -> String {
    let how = if cfg!(windows) {
        "Close other programs that use the camera, and check Settings, Privacy & security, Camera: \"Let desktop apps access your camera\" must be on"
    } else if cfg!(target_os = "macos") {
        "Close other programs that use the camera, and check System Settings, Privacy & Security, Camera"
    } else {
        "Close other programs that use the camera, and check that you may read /dev/video* (often the group \"video\")"
    };
    format!("The camera \"{name}\" does not open. {how}. (The system says: {})", e.trim())
}

/// Asks macOS for permission. The other systems answer when the camera is opened.
fn permitted() -> Result<(), String> {
    if !cfg!(target_os = "macos") || nokhwa::nokhwa_check() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    nokhwa::nokhwa_initialize(move |ok| {
        let _ = tx.send(ok);
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(true) => Ok(()),
        _ => Err("macOS does not let this program use the camera. Allow it in System Settings, Privacy & Security, Camera, then press Start again".into()),
    }
}

pub enum Reader {
    Camera(Box<nokhwa::Camera>, String),
    Files { frames: Vec<Frame>, at: usize, next: Instant, gap: Duration },
    Demo { start: Instant, next: Instant },
}

impl Reader {
    /// Opens the source. The camera's light goes on here and nowhere else.
    pub fn open(s: &Source) -> Result<Self, String> {
        let now = Instant::now();
        match s {
            Source::Demo => Ok(Self::Demo { start: now, next: now }),
            Source::Files(p) => {
                let files = stills(p)?;
                if files.len() > 3000 {
                    return Err(format!("{} has {} pictures; at most 3000 can be played", p.display(), files.len()));
                }
                let frames = files.iter().map(|f| Frame::open(f).map(Frame::shrink)).collect::<Result<_, _>>()?;
                Ok(Self::Files { frames, at: 0, next: now, gap: Duration::from_secs(1) / 30 })
            }
            Source::Camera(name) => {
                permitted()?;
                let list = cameras()?;
                let c = match list.iter().find(|c| c.name == *name) {
                    Some(c) => c,
                    None if name.is_empty() => list.first().ok_or("There is no camera. Connect one, then press Start again")?,
                    None => return Err(format!("The camera \"{name}\" is not connected. Connect it or choose another one")),
                };
                Self::open_camera(c).map_err(|e| explain(&c.name, &e))
            }
        }
    }
    fn open_camera(c: &Camera) -> Result<Self, String> {
        let any = RequestedFormat::with_formats(RequestedFormatType::None, &FORMATS);
        let mut cam = nokhwa::Camera::new(c.index.clone(), any).map_err(|e| e.to_string())?;
        // Not every driver lists or accepts modes. Its own choice then has to do.
        if let Some(m) = cam.compatible_camera_formats().ok().and_then(|m| choose(&m))
            && m != cam.camera_format()
        {
            let _ = cam.set_camera_requset(RequestedFormat::with_formats(RequestedFormatType::Exact(m), &FORMATS));
        }
        cam.open_stream().map_err(|e| e.to_string())?;
        Ok(Self::Camera(Box::new(cam), c.name.clone()))
    }
    pub fn describe(&self) -> String {
        match self {
            Self::Camera(c, n) => {
                let Resolution { width_x: w, height_y: h } = c.resolution();
                format!("{n}, {w} x {h}, {}", c.frame_format())
            }
            Self::Files { frames, .. } => format!("{} picture{} from files", frames.len(), if frames.len() == 1 { "" } else { "s" }),
            Self::Demo { .. } => "Demonstration, no camera".into(),
        }
    }
    /// Waits for the next picture.
    pub fn next(&mut self) -> Result<Shot, String> {
        let wait = |next: &mut Instant, gap: Duration| {
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
            *next = (*next + gap).max(Instant::now());
        };
        match self {
            Self::Camera(c, name) => {
                let b = c.frame().map_err(|e| explain(name, &e.to_string()))?;
                let kind = match b.source_frame_format() {
                    FrameFormat::MJPEG => Pixels::Jpeg,
                    FrameFormat::YUYV => Pixels::Yuyv,
                    FrameFormat::NV12 => Pixels::Nv12,
                    FrameFormat::GRAY => Pixels::Grey,
                    FrameFormat::RAWRGB => Pixels::Rgb,
                    FrameFormat::RAWBGR => Pixels::Bgr,
                };
                let r = b.resolution();
                let frame = Frame::decode(kind, r.width() as usize, r.height() as usize, b.buffer())?;
                Ok(Shot { frame: frame.shrink(), hands: None })
            }
            Self::Files { frames, at, next, gap } => {
                wait(next, *gap);
                let frame = frames[*at].clone();
                *at = (*at + 1) % frames.len();
                Ok(Shot { frame, hands: None })
            }
            Self::Demo { start, next } => {
                wait(next, Duration::from_secs(1) / 30);
                let t = start.elapsed().as_secs_f32();
                let poses = synth::demo(t);
                Ok(Shot { frame: synth::draw(&poses, t), hands: Some(poses.iter().map(synth::Pose::hand).collect()) })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_a_sensible_mode() {
        let m = |w, h, f, r| CameraFormat::new_from(w, h, f, r);
        use FrameFormat::*;
        let usb = [m(1920, 1080, MJPEG, 30), m(640, 480, YUYV, 30), m(640, 480, MJPEG, 30), m(160, 120, YUYV, 30), m(1280, 720, YUYV, 10)];
        assert_eq!(choose(&usb), Some(m(640, 480, YUYV, 30)));
        let hd = [m(1920, 1080, YUYV, 5), m(1920, 1080, MJPEG, 30), m(1280, 720, MJPEG, 30), m(320, 240, YUYV, 30)];
        assert_eq!(choose(&hd), Some(m(1280, 720, MJPEG, 30)));
        assert_eq!(choose(&[m(640, 480, YUYV, 15), m(640, 480, MJPEG, 30)]), Some(m(640, 480, MJPEG, 30)));
        assert_eq!(choose(&[]), None);
    }

    #[test]
    fn missing_things_are_explained() {
        assert!(Reader::open(&Source::Files("/nowhere/at/all".into())).err().unwrap().contains("there is no"));
        assert!(Reader::open(&Source::Camera("Not a camera".into())).is_err());
    }
}
