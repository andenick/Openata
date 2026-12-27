//! Records a stretch of what an instance hears and plays, without holding up anything else.

use crate::{Error, instance::Entry, offline::Audio};
use ct_core::{Capture, access};
use std::sync::{Arc, atomic::Ordering::Relaxed};
use std::time::{Duration, Instant};

pub struct Recorder {
    seconds: f32,
    not_before: Instant,
    running: Option<Running>,
}
struct Running {
    cap: Arc<Capture>,
    since: Instant,
    blocks: u64,
    moved: Instant,
    stopped_playing: bool,
}
pub struct Recorded {
    pub input: Audio,
    pub output: Audio,
    /// Whether the transport ran the whole time.
    pub playing: bool,
    /// The host stopped before the requested length was reached.
    pub cut_short: bool,
}

const SHORTEST: f32 = 0.4;

impl Recorder {
    pub fn new(seconds: f32, not_before: Instant) -> Self {
        Self { seconds, not_before, running: None }
    }
    /// `None` while still recording.
    pub fn poll(&mut self, e: &Entry) -> Option<Result<Recorded, Error>> {
        let now = Instant::now();
        let sh = &e.shared;
        if sh.agent.access.load(Relaxed) == access::OFF {
            return Some(Err(Error::new("access_removed", "The user turned agent access off for this instance.")));
        }
        let Some(run) = &mut self.running else {
            if now >= self.not_before {
                match self.start(e, now) {
                    Ok(r) => self.running = Some(r),
                    Err(e) => return Some(Err(e)),
                }
            }
            return None;
        };
        let blocks = sh.blocks.load(Relaxed);
        if blocks != run.blocks {
            (run.blocks, run.moved) = (blocks, now);
        }
        run.stopped_playing |= sh.viz.playing.load(Relaxed) == 0;
        let sr = run.cap.sample_rate.get();
        let stalled = now - run.moved > Duration::from_millis(1000);
        let late = now - run.since > Duration::from_secs_f32(self.seconds * 1.5 + 2.0);
        if !run.cap.is_full() && !stalled && !late {
            return None;
        }
        e.collect(&run.cap);
        let ch: [Vec<f32>; 4] = std::array::from_fn(|c| run.cap.read(c));
        let n = ch.iter().map(Vec::len).min().unwrap_or(0);
        if (n as f32) < SHORTEST * sr {
            return Some(Err(Error::new(
                "not_processing",
                "The host is not running audio through this instance. Ask the user to press play, and check that the track and device are on.",
            )));
        }
        let [il, ir, ol, or] = ch.map(|mut v| {
            v.truncate(n);
            v
        });
        Some(Ok(Recorded {
            input: Audio { l: il, r: ir, sr },
            output: Audio { l: ol, r: or, sr },
            playing: !run.stopped_playing,
            cut_short: !run.cap.is_full(),
        }))
    }

    fn start(&self, e: &Entry, now: Instant) -> Result<Running, Error> {
        let sh = &e.shared;
        if let Some(ms) = e.recording_left() {
            return Err(Error::new("busy", "Another measurement of this instance is still running.").retry(ms));
        }
        let cap = Capture::new((self.seconds * sh.viz.sample_rate.get()) as usize);
        // A leftover request from before the host stopped is of no use to anyone.
        while let Err(_full) = sh.capture.push(cap.clone()) {
            sh.capture.pop();
        }
        e.recording(&cap);
        Ok(Running { cap, since: now, blocks: sh.blocks.load(Relaxed), moved: now, stopped_playing: false })
    }
}
