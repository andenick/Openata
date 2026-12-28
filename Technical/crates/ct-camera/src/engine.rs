//! The background work: one thread takes pictures, one turns them into numbers and sends them.
//! If the second is busy, pictures are dropped, never queued, so the numbers are always recent.

use crate::capture::{Reader, Shot, Source};
use crate::channels::Hands;
use crate::frame::Frame;
use crate::hand::Hand;
use crate::nets::{MediaPipe, Nets};
use crate::output::{Outputs, Troubles};
use crate::scene::Scene;
use crate::settings::Settings;
use crate::shape::Shaper;
use crate::track::Tracker;
use crate::{COUNT, SCENE};
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether hands can be followed.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum HandState {
    #[default]
    Loading,
    Ready,
    /// The reason. Movement, light and warmth go on.
    Unavailable(String),
}

/// What the window shows. Replaced for every picture.
#[derive(Clone, Default)]
pub struct View {
    pub frame: Option<Arc<Frame>>,
    pub right: Option<Hand>,
    pub left: Option<Hand>,
    pub values: [f32; COUNT],
    /// Before range scaling; `None` while the hand is away.
    pub seen: [Option<f32>; COUNT],
    pub source: String,
    pub error: Option<String>,
    pub troubles: Troubles,
    pub osc_sending: bool,
    pub hands: HandState,
    pub count: u64,
    pub per_second: f32,
    /// Milliseconds per picture, averaged: everything, palm search, landmarks.
    pub total_ms: f32,
    pub palm_ms: f32,
    pub hand_ms: f32,
}

type Wake = Box<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    settings: Mutex<Settings>,
    view: Mutex<View>,
    only: Mutex<Option<usize>>,
    /// True from before the camera is opened until after it is closed.
    lit: AtomicBool,
    wake: OnceLock<Wake>,
}

pub struct Engine {
    shared: Arc<Shared>,
    run: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}

/// Holds the newest picture only.
#[derive(Default)]
struct Slot {
    shot: Mutex<(Option<Shot>, Option<String>, bool)>,
    news: Condvar,
}

impl Engine {
    pub fn new(settings: Settings) -> Self {
        let s = Shared { settings: Mutex::new(settings), ..Shared::default() };
        lock(&s.view).values = std::array::from_fn(crate::rest);
        Self { shared: Arc::new(s), run: None }
    }
    /// Called after every picture, for example to repaint.
    pub fn on_news(&self, f: impl Fn() + Send + Sync + 'static) {
        let _ = self.shared.wake.set(Box::new(f));
    }
    pub fn view(&self) -> View {
        lock(&self.shared.view).clone()
    }
    pub fn set(&self, s: &Settings) {
        *lock(&self.shared.settings) = s.clone();
    }
    /// Send only this channel by MIDI, for a host's learn function.
    pub fn only(&self, channel: Option<usize>) {
        *lock(&self.shared.only) = channel;
    }
    /// The camera is on, or not yet certain to be off.
    pub fn is_lit(&self) -> bool {
        self.shared.lit.load(Acquire)
    }
    pub fn is_running(&self) -> bool {
        self.run.as_ref().is_some_and(|(stop, t)| !stop.load(Relaxed) && !t.is_finished())
    }
    /// Stops what was running and starts anew. Problems appear in [`View::error`].
    pub fn start(&mut self, source: Source) {
        self.stop();
        let before = self.run.take();
        let stop = Arc::new(AtomicBool::new(false));
        let (shared, flag) = (self.shared.clone(), stop.clone());
        let hands = lock(&shared.view).hands.clone();
        *lock(&shared.view) = View { values: std::array::from_fn(crate::rest), hands, ..View::default() };
        let t = std::thread::spawn(move || {
            // The previous run must have closed the camera first.
            if let Some((_, t)) = before {
                let _ = t.join();
            }
            if let Err(e) = work(&shared, &source, &flag) {
                lock(&shared.view).error = Some(e);
            }
            {
                let mut v = lock(&shared.view);
                (v.frame, v.right, v.left, v.per_second, v.osc_sending) = (None, None, None, 0.0, false);
                (v.seen, v.values) = ([None; COUNT], std::array::from_fn(crate::rest));
            }
            shared.lit.store(false, Release);
            wake(&shared);
        });
        self.run = Some((stop, t));
    }
    /// Asks the threads to finish. [`Self::is_lit`] says when the camera is really off.
    pub fn stop(&mut self) {
        if let Some((stop, _)) = &self.run {
            stop.store(true, Relaxed);
        }
    }
    /// Stops and waits, at most two seconds: a camera driver may hang.
    pub fn finish(&mut self) {
        self.stop();
        if let Some((_, t)) = self.run.take() {
            let end = Instant::now() + Duration::from_secs(2);
            while !t.is_finished() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.finish();
    }
}

fn wake(s: &Shared) {
    if let Some(f) = s.wake.get() {
        f();
    }
}

fn networks() -> Result<Arc<dyn Nets>, String> {
    static NETS: OnceLock<Result<Arc<MediaPipe>, String>> = OnceLock::new();
    // A panic inside the inference library must not take movement and light with it.
    let load = || std::panic::catch_unwind(MediaPipe::load).unwrap_or(Err("the hand networks do not load on this computer".into())).map(Arc::new);
    NETS.get_or_init(load).clone().map(|n| n as Arc<dyn Nets>)
}

fn work(shared: &Arc<Shared>, source: &Source, stop: &Arc<AtomicBool>) -> Result<(), String> {
    let mut out = Outputs::new(ct_core::camera::Bus::open());
    if out.taken() {
        return Err("Another Common Tone Camera is already running. Close it first".into());
    }
    let nets = if *source == Source::Demo { None } else { Some(networks()) };
    lock(&shared.view).hands = match &nets {
        Some(Err(e)) => HandState::Unavailable(e.clone()),
        _ => HandState::Ready,
    };
    let mut nets = nets.and_then(Result::ok);
    if stop.load(Relaxed) {
        return Ok(());
    }

    let slot = Arc::new(Slot::default());
    let taker = {
        let (slot, stop, shared, source) = (slot.clone(), stop.clone(), shared.clone(), source.clone());
        std::thread::spawn(move || {
            shared.lit.store(matches!(source, Source::Camera(_)), Release);
            let result = take(&source, &stop, &slot, &shared);
            let mut s = lock(&slot.shot);
            (s.1, s.2) = (result.err(), true);
            slot.news.notify_all();
        })
    };

    let (mut scene, mut hands, mut shaper, mut tracker) = (Scene::new(), Hands::default(), Shaper::default(), Tracker::default());
    let mut last: Option<Instant> = None;
    let smooth = |a: &mut f32, v: f32| *a = if *a == 0.0 { v } else { *a + (v - *a) * 0.1 };
    // Averaged as time per picture: averaging rates would favour the short gaps.
    let mut gap = 0.0;
    let ended = loop {
        let shot = {
            let mut s = lock(&slot.shot);
            loop {
                if let Some(x) = s.0.take() {
                    break x;
                }
                if s.2 {
                    break Shot { frame: Frame::new(0, 0), hands: None };
                }
                s = slot.news.wait_timeout(s, Duration::from_millis(500)).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        if shot.frame.w == 0 {
            break lock(&slot.shot).1.take();
        }
        let begin = Instant::now();
        let settings = lock(&shared.settings).clone();
        let Shot { mut frame, hands: known } = shot;
        if known.is_none() && !settings.mirrored {
            frame.mirror();
        }
        let mut raw = [None; COUNT];
        let (mut right, mut left) = (None, None);
        if let Some(k) = known {
            right = k.iter().find(|h| h.right >= 0.5).cloned();
            left = k.iter().find(|h| h.right < 0.5).cloned();
        } else if let Some(n) = nets.clone() {
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tracker.step(&*n, &frame)));
            if let Err(e) = ok.unwrap_or(Err("hand tracking stopped unexpectedly".into())) {
                lock(&shared.view).hands = HandState::Unavailable(e);
                (nets, tracker) = (None, Tracker::default());
            }
            (right, left) = (tracker.right().cloned(), tracker.left().cloned());
        }
        if settings.swap_hands {
            std::mem::swap(&mut right, &mut left);
        }
        raw[..SCENE].copy_from_slice(&hands.read(right.as_ref(), left.as_ref(), frame.w, frame.h)[..SCENE]);
        scene.read(&frame).into_iter().enumerate().for_each(|(i, v)| raw[SCENE + i] = Some(v));
        let dt = last.replace(begin).map_or(1.0 / 30.0, |l| (begin - l).as_secs_f32());
        let values = shaper.step(&raw, &settings, dt);
        out.send(&values, &settings, *lock(&shared.only));

        {
            let mut v = lock(&shared.view);
            let v = &mut *v;
            (v.values, v.seen, v.right, v.left) = (values, shaper.seen(), right, left);
            v.frame = Some(Arc::new(frame));
            v.troubles = out.troubles.clone();
            v.osc_sending = out.osc_sending;
            v.count += 1;
            smooth(&mut gap, dt);
            v.per_second = 1.0 / gap.max(1e-3);
            smooth(&mut v.total_ms, begin.elapsed().as_secs_f32() * 1000.0);
            let c = tracker.cost;
            for (a, ms) in [(&mut v.palm_ms, c.palm), (&mut v.hand_ms, c.hand)] {
                if ms > 0.0 {
                    smooth(a, ms);
                }
            }
        }
        wake(shared);
    };
    let _ = taker.join();
    ended.map_or(Ok(()), Err)
}

fn take(source: &Source, stop: &AtomicBool, slot: &Slot, shared: &Shared) -> Result<(), String> {
    let mut r = Reader::open(source)?;
    lock(&shared.view).source = r.describe();
    let mut bad = 0;
    while !stop.load(Relaxed) {
        match r.next() {
            Ok(shot) => {
                bad = 0;
                lock(&slot.shot).0 = Some(shot);
                slot.news.notify_all();
            }
            // Cameras send a broken picture now and then, above all right after starting.
            Err(e) => {
                bad += 1;
                if bad > 30 {
                    return Err(e);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
    Ok(())
}
