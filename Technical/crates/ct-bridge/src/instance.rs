//! One running plugin and what an agent may do with it.

use crate::change::{self, Change};
use crate::journal::{Journal, same};
use crate::offline::{self, Audio};
use crate::record::{Recorded, Recorder};
use crate::movement::{self, Part};
use crate::{Error, clean, server, settings, view};
use ct_analysis::{Level, Report, compare};
use ct_core::{Capture, Kind, Movement, PluginDef, Shared, Sound, Timed, access, now_ms, recording};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// A registered plugin instance. The wrapper keeps it as long as the plugin exists; dropping it
/// makes the instance disappear for agents.
pub struct Instance {
    entry: Arc<Entry>,
    seen: AtomicU32,
}

impl Instance {
    /// Applies the user's default access. Starts a thread only if that is not "off".
    pub fn register(def: &'static PluginDef, shared: Arc<Shared>, host_name: String) -> Self {
        shared.agent.access.store(settings::default_access(), Relaxed);
        shared.agent.available.store(true, Relaxed);
        let entry = server::add(|id| Entry {
            id,
            def,
            shared,
            host: clean(&host_name, 64),
            track: Mutex::new(None),
            blocks: AtomicU64::new(0),
            moved_ms: AtomicU64::new(0),
            state: Mutex::new(None),
        });
        let me = Self { entry, seen: AtomicU32::new(access::OFF) };
        me.poll();
        me
    }
    /// Notices when the user moves the access switch. One atomic load when nothing changed; call it
    /// from the main or GUI thread a few times a second.
    pub fn poll(&self) {
        let agent = &self.entry.shared.agent;
        let now = agent.access.load(Relaxed);
        if now == self.seen.swap(now, Relaxed) {
            return;
        }
        if now != access::OFF && settings::forced_off() {
            agent.access.store(access::OFF, Relaxed);
            self.seen.store(access::OFF, Relaxed);
            agent.note("COMMON_TONE_AGENT=off blocks agents on this computer".into());
            return;
        }
        if now == access::OFF {
            agent.listening.store(false, Relaxed);
        }
        server::access_changed(now != access::OFF);
    }
    pub fn set_track_name(&self, name: Option<String>) {
        *lock(&self.entry.track) = name.map(|n| clean(&n, 128)).filter(|n| !n.is_empty());
    }
    /// The handle agents use, such as `keel-7f3a2c`.
    pub fn id(&self) -> &str {
        &self.entry.id
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        server::remove(&self.entry);
    }
}

/// A panic in one request must not lock everybody else out.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) struct Entry {
    pub id: String,
    pub def: &'static PluginDef,
    pub shared: Arc<Shared>,
    host: String,
    track: Mutex<Option<String>>,
    /// Block counter when last looked at, and when it last moved.
    blocks: AtomicU64,
    moved_ms: AtomicU64,
    /// Only the bridge thread uses this. `None` until an agent first calls after access was given.
    state: Mutex<Option<State>>,
}

struct State {
    journal: Journal,
    /// Settings when agent access began.
    baseline: Vec<f32>,
    /// Recently reported revisions with the sound they stood for.
    views: VecDeque<(u64, Sound)>,
    ops: VecDeque<Op>,
    writes: Bucket,
    measured: VecDeque<Measured>,
    count: u64,
    /// The last input that contained sound.
    heard: Option<(Instant, Audio)>,
    recording: Option<Arc<Capture>>,
    watch: Option<Watch>,
    probe: Option<Probe>,
}
/// What level predictions are made on, and the latest of them. The last prediction is usually the
/// current sound of the next one.
struct Probe {
    of: Heard,
    time: offline::Timing,
    input: Audio,
    input_lufs: Option<f64>,
    notes: Vec<Timed>,
    known: VecDeque<(Sound, Level)>,
}
/// Where a probe came from.
#[derive(Clone, Copy, PartialEq)]
enum Heard {
    Recording(Instant),
    /// A test sound, at a level in steps of 3 dB.
    Test { step: i32, bpm: f32, sr: f32 },
}
struct Op {
    id: String,
    request: String,
    at: Instant,
    result: Value,
}
struct Measured {
    id: String,
    at: Instant,
    input: Option<Report>,
    output: Report,
}
/// Looks after the ears for a few seconds after an agent's change.
struct Watch {
    tx: String,
    until: Instant,
    limit: f32,
}
struct Bucket {
    left: f32,
    at: Instant,
}

const WRITES_PER_SECOND: f32 = 20.0;
const WRITE_BURST: f32 = 40.0;
const OPS_FOR: Duration = Duration::from_secs(600);
const MEASURED_FOR: Duration = Duration::from_secs(1800);
/// How old a recording may be and still stand for "what is playing".
const HEARD_FOR: Duration = Duration::from_secs(120);
const LANDING: Duration = Duration::from_millis(250);
/// Long enough to catch a delay or reverb whose feedback builds up. Longer if something moves more
/// slowly than that.
const WATCH_FOR: Duration = Duration::from_secs(8);
const WATCH_AT_MOST: f32 = 120.0;
/// Length of the renders that predict the level.
const PROBE_SECONDS: f32 = 1.5;
const MAX_LU: f64 = 6.0;
const MAX_PEAK_RISE: f64 = 3.0;
/// Going from near silence to an ordinary level is not a jump.
const ORDINARY_LUFS: f64 = -24.0;

/// Continues later on the bridge thread. The argument says whether to go on with long work.
pub(crate) type Later = Box<dyn FnMut(&dyn Fn() -> bool) -> Option<Result<Value, Error>> + Send>;
pub(crate) enum Outcome {
    Done(Result<Value, Error>),
    /// The flag makes the same client's next request wait, so that reads follow writes.
    Later(Later, bool),
}
impl From<Result<Outcome, Error>> for Outcome {
    fn from(r: Result<Outcome, Error>) -> Self {
        r.unwrap_or_else(|e| Outcome::Done(Err(e)))
    }
}

impl Entry {
    pub fn access(&self) -> u32 {
        self.shared.agent.access.load(Relaxed)
    }
    fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        let mut guard = lock(&self.state);
        f(guard.get_or_insert_with(|| State {
            journal: Journal::default(),
            baseline: self.shared.snapshot(),
            views: VecDeque::new(),
            ops: VecDeque::new(),
            writes: Bucket { left: WRITE_BURST, at: Instant::now() },
            measured: VecDeque::new(),
            count: 0,
            heard: None,
            recording: None,
            watch: None,
            probe: None,
        }))
    }
    /// The current revision, remembered so that a later `if_revision` can be judged by the
    /// parameters it concerns instead of by any automation that happened to move.
    fn revision(&self) -> u64 {
        let (rev, snap) = (self.shared.revision.load(Relaxed), self.shared.sound());
        self.with(|s| {
            if s.views.back().is_none_or(|v| v.0 != rev) {
                s.views.push_back((rev, snap));
                if s.views.len() > 64 {
                    s.views.pop_front();
                }
            }
        });
        rev
    }

    // ---- housekeeping, called by the bridge thread ----

    /// Runs on every turn of the bridge loop.
    pub fn tick(&self) {
        let b = self.shared.blocks.load(Relaxed);
        if self.blocks.swap(b, Relaxed) != b {
            self.moved_ms.store(now_ms(), Relaxed);
        }
        let mut guard = lock(&self.state);
        if self.access() == access::OFF {
            *guard = None;
            return;
        }
        let Some(s) = guard.as_mut() else { return };
        s.ops.retain(|o| o.at.elapsed() < OPS_FOR);
        s.measured.retain(|m| m.at.elapsed() < MEASURED_FOR);
        if s.heard.as_ref().is_some_and(|(t, _)| t.elapsed() > HEARD_FOR) {
            s.heard = None;
        }
        let Some(w) = s.watch.take_if(|w| self.too_loud(w) || Instant::now() > w.until) else { return };
        if !self.too_loud(&w) {
            return;
        }
        let plan = s.journal.plan(Some(&w.tx), &self.shared.sound(), false);
        if self.write(s, "Common Tone", "too loud, put back", &plan.restore, plan.movement, None).is_ok()
            && let Some(t) = s.journal.list.iter_mut().find(|t| t.id == w.tx)
        {
            t.reverted_for_level = true;
        }
    }
    fn too_loud(&self, w: &Watch) -> bool {
        let p = &self.shared.viz.peak;
        let (input, output) = (p[0].get().max(p[1].get()), p[2].get().max(p[3].get()));
        output > w.limit && output > 2.0 * input
    }
    pub fn recording(&self, cap: &Arc<Capture>) {
        self.with(|s| s.recording = Some(cap.clone()));
    }
    /// Time until a recording in progress is over.
    pub fn recording_left(&self) -> Option<u64> {
        let c = self.with(|s| s.recording.clone())?;
        let left = c.capacity().saturating_sub(c.filled.load(Relaxed));
        (left > 0).then(|| (left as f32 / c.sample_rate.get() * 1000.0) as u64 + 50)
    }
    /// Takes a finished or abandoned recording back from the engine.
    pub fn collect(&self, cap: &Arc<Capture>) {
        for _ in 0..self.shared.captured.len() {
            if let Some(c) = self.shared.captured.pop().filter(|c| !Arc::ptr_eq(c, cap)) {
                let _ = self.shared.captured.push(c);
            }
        }
        let unclaimed = self.shared.capture.pop().is_some();
        self.with(|s| {
            if cap.is_full() || unclaimed {
                s.recording = None;
            }
        });
    }

    // ---- requests ----

    pub fn summary(&self) -> Value {
        json!({
            "instance": self.id, "plugin": self.def.slug, "name": self.def.name, "version": crate::VERSION,
            "host": self.host, "track": *lock(&self.track), "access": settings::access_name(self.access()),
            "processing": now_ms().saturating_sub(self.moved_ms.load(Relaxed)) < 500,
            "playing": self.shared.viz.playing.load(Relaxed) != 0, "revision": self.revision(),
        })
    }

    pub fn handle(self: &Arc<Self>, client: &str, method: &str, p: &Value, go: &dyn Fn() -> bool) -> Outcome {
        let writes = matches!(method, "set" | "undo") || method == "preset" && !matches!(p["action"].as_str(), Some("list" | "read"));
        if writes && let Err(e) = self.may_write() {
            return Outcome::Done(Err(e));
        }
        match method {
            "describe" => Outcome::Done(self.indices(p).map(|only| view::describe(self.def, only.as_deref(), detailed(p)))),
            "get" => Outcome::Done(self.get(p)),
            "set" => self.set(client, p, go).into(),
            "undo" => self.undo(client, p).into(),
            "preset" => self.preset(client, p).into(),
            "measure" => self.measure(client, p).into(),
            "try" => self.attempt(client, p).into(),
            _ => Outcome::Done(Err(Error::new("unknown_method", format!("No method \"{}\".", clean(method, 40))))),
        }
    }

    fn may_write(&self) -> Result<(), Error> {
        if self.access() != access::CONTROL {
            return Err(Error::new(
                "read_only",
                "The user allows reading only. Ask them to choose Control under Agent in the plugin window.",
            ));
        }
        self.with(|s| {
            let b = &mut s.writes;
            b.left = (b.left + b.at.elapsed().as_secs_f32() * WRITES_PER_SECOND).min(WRITE_BURST);
            b.at = Instant::now();
            if b.left < 1.0 {
                let ms = ((1.0 - b.left) / WRITES_PER_SECOND * 1000.0).ceil() as u64;
                return Err(Error::new("rate_limited", "Too many changes per second. Put several changes in one call.").retry(ms));
            }
            b.left -= 1.0;
            Ok(())
        })
    }

    fn indices(&self, p: &Value) -> Result<Option<Vec<usize>>, Error> {
        let Some(ids) = p["params"].as_array().filter(|a| !a.is_empty()) else { return Ok(None) };
        ids.iter().map(|id| change::find_param(self.def, id.as_str().unwrap_or(""))).collect::<Result<_, _>>().map(Some)
    }

    fn get(&self, p: &Value) -> Result<Value, Error> {
        let only = self.indices(p)?;
        let revision = self.revision();
        let snap = self.shared.snapshot();
        let mut v = json!({ "instance": self.id, "plugin": self.def.slug, "revision": revision });
        self.with(|s| {
            let author = |i: usize| match s.journal.author(i, snap[i]) {
                Some(t) => json!(t.id),
                None if s.journal.touched(i) || !same(snap[i], s.baseline[i]) => json!("user or host"),
                None => Value::Null,
            };
            let all: Vec<usize> = (0..snap.len()).collect();
            let shown = only.as_deref().unwrap_or(&all);
            if detailed(p) {
                v["values"] = shown
                    .iter()
                    .map(|&i| {
                        let spec = &self.def.params[i];
                        let plain = spec.to_plain(snap[i]);
                        json!({ "id": spec.id, "value": view::value(spec, plain), "unit": view::unit(spec),
                                "text": spec.format(plain), "changed_by": author(i) })
                    })
                    .collect();
            } else {
                v["values"] = view::settings(self.def, &snap, Some(shown));
            }
            let recent = if detailed(p) { 20 } else { 3 };
            v["transactions"] = s
                .journal
                .list
                .iter()
                .rev()
                .take(recent)
                .map(|t| {
                    let mut j = json!({ "id": t.id, "client": t.client, "reason": t.reason,
                        "seconds_ago": now_ms().saturating_sub(t.at_ms) / 1000,
                        "params": t.moves.iter().map(|m| self.def.params[m.0].id).collect::<Vec<_>>() });
                    let parts = t.parts();
                    if !parts.is_empty() {
                        j["movement"] = parts.iter().map(|p| p.name(self.def)).collect();
                    }
                    if t.reverted_for_level {
                        j["reverted_for_level"] = true.into();
                    }
                    j
                })
                .collect();
        });
        if only.is_none() {
            let m = self.shared.movement();
            v["movement"] = movement::show(self.def, &m, detailed(p));
            if !m.is_idle() {
                v["moved_to"] = movement::positions(self.def, &self.shared);
            }
        }
        v["meters"] = view::meters(self.def, &self.shared);
        v["preset"] = self.shared.with_history(|h| h.preset.clone()).map(|n| clean(&n, 128)).into();
        if detailed(p) {
            let sr = self.shared.viz.sample_rate.get();
            v["latency_samples"] = offline::latency(self.def, &snap, sr).into();
            v["sample_rate"] = view::tidy(sr);
            let time = offline::Timing::capture(&self.shared);
            v["clock"] = json!({
                "follow": self.shared.clock.local().is_none(), "bpm": time.bpm, "beats_per_bar": time.bar,
                "last_block_frames": self.shared.clock.frames.load(Relaxed),
                "max_block_frames": self.shared.clock.maximum.load(Relaxed)
            });
        }
        Ok(v)
    }

    // ---- writing ----

    /// The only place where an agent changes anything. Returns the transaction, or `None` if every
    /// value was already as asked.
    fn write(&self, s: &mut State, client: &str, reason: &str, to: &[(usize, f32)], moving: Option<Movement>, preset: Option<&str>) -> Result<Option<String>, Error> {
        let sh = &self.shared;
        let moves: Vec<_> = to.iter().map(|&(i, v)| (i, sh.norm(i), v)).filter(|m| !same(m.1, m.2)).collect();
        let was = sh.movement();
        let moving = moving.map(|m| (m, movement::changed(&was, &m))).filter(|m| !m.1.is_empty());
        if moves.is_empty() && moving.is_none() {
            return Ok(None);
        }
        if moving.is_some() && sh.recorder.state.load(Relaxed) != recording::IDLE {
            return Err(Error::new("user_holding", "The user is recording a knob movement right now. Nothing was changed.").retry(5000));
        }
        if let Some(m) = moves.iter().find(|m| sh.is_held(m.0)) {
            let id = self.def.params[m.0].id;
            return Err(Error::new("user_holding", format!("The user is moving {id} right now. Wait, then read it again. Nothing was changed.")).retry(2000));
        }
        // A lost message would leave the host with an open gesture, so the whole batch must fit.
        if sh.edits.capacity() - sh.edits.len() < 3 * moves.len() + 64 {
            return Err(Error::new("busy", "The host has not picked up earlier changes yet. Nothing was changed.").retry(500));
        }
        let label = if reason.is_empty() { "agent change".to_string() } else { format!("agent: {reason}") };
        sh.checkpoint(&label);
        for &(i, _, v) in &moves {
            sh.begin(i);
            sh.set_norm(i, v);
            sh.end(i);
            sh.agent.touched[i].store(now_ms(), Relaxed);
        }
        let mut parts = vec![];
        if let Some((m, p)) = &moving {
            sh.set_movement(*m);
            for p in p {
                if let Part::Route(_, i) = p {
                    sh.agent.touched[*i as usize].store(now_ms(), Relaxed);
                }
                parts.push(p.name(self.def));
            }
        }
        sh.with_history(|h| h.preset = preset.map(str::to_string));
        sh.wake();
        let mut what: Vec<String> = moves
            .iter()
            .take(3)
            .map(|m| format!("{} {}", self.def.params[m.0].name, self.def.params[m.0].format(self.def.params[m.0].to_plain(m.2))))
            .collect();
        if moves.len() > 3 {
            what.push(format!("{} more", moves.len() - 3));
        }
        if !parts.is_empty() {
            what.push(format!("movement {}", parts[..parts.len().min(3)].join(", ")));
        }
        let reason_shown = if reason.is_empty() { String::new() } else { format!("{reason}: ") };
        sh.agent.note(format!("{client}, {reason_shown}{}", what.join(", ")));
        Ok(Some(s.journal.add(client, reason, moves, moving.map(|m| Box::new((was, m.0)))).id.clone()))
    }

    /// Like [`Self::write`], and [`Self::tick`] takes it back if the output gets far too loud.
    fn write_watched(&self, s: &mut State, client: &str, reason: &str, to: &[(usize, f32)], moving: Option<Movement>, preset: Option<&str>) -> Result<Option<String>, Error> {
        let peak = &self.shared.viz.peak;
        let limit = (peak[2].get().max(peak[3].get()) * 1.41).max(1.0);
        let tx = self.write(s, client, reason, to, moving, preset)?;
        if let (Some(tx), true) = (&tx, self.def.kind != Kind::Midi) {
            let once = movement::cycle(&self.shared.movement(), self.shared.viz.bpm.get(), self.shared.clock.beats_per_bar.get() as f64).min(WATCH_AT_MOST);
            s.watch = Some(Watch { tx: tx.clone(), until: Instant::now() + WATCH_FOR.max(Duration::from_secs_f32(once)), limit });
        }
        Ok(tx)
    }

    /// Answers once the audio thread has run two more blocks, which is when the change is heard.
    fn landing(self: &Arc<Self>, tx: Option<String>, mut answer: Value, op: Option<String>) -> Outcome {
        let e = self.clone();
        let (from, deadline) = (self.shared.blocks.load(Relaxed), Instant::now() + LANDING);
        let poll = move |_: &dyn Fn() -> bool| {
            let landed = tx.is_none() || e.shared.blocks.load(Relaxed) >= from + 2;
            if !landed && Instant::now() < deadline {
                return None;
            }
            let done = tx.as_ref().and_then(|t| e.with(|s| s.journal.find(t).map(|t| (t.moves.clone(), t.parts()))));
            let (moves, parts) = done.unwrap_or_default();
            answer["status"] = match (&tx, landed) {
                (None, _) => "unchanged",
                (_, true) => "landed",
                _ => "pending",
            }
            .into();
            if !landed {
                answer["why"] = "The host is not processing audio. The values are set and will be heard once it does.".into();
            }
            answer["transaction"] = json!(tx);
            answer["changes"] = moves
                .iter()
                .map(|&(i, before, _)| {
                    let s = &e.def.params[i];
                    // Read back rather than repeated, so the answer is what the plugin really holds.
                    let now = e.shared.plain(i);
                    json!({ "id": s.id, "from": view::value(s, s.to_plain(before)), "to": view::value(s, now), "unit": view::unit(s), "text": s.format(now) })
                })
                .collect();
            if !parts.is_empty() {
                answer["movement_changed"] = parts.iter().map(|p| p.name(e.def)).collect();
                answer["movement"] = movement::show(e.def, &e.shared.movement(), false);
            }
            answer["revision"] = e.revision().into();
            if let Some(op) = &op {
                e.with(|s| s.ops.iter_mut().filter(|o| o.id == *op).for_each(|o| o.result = answer.clone()));
            }
            Some(Ok(std::mem::take(&mut answer)))
        };
        Outcome::Later(Box::new(poll), true)
    }

    fn set(self: &Arc<Self>, client: &str, p: &Value, go: &dyn Fn() -> bool) -> Result<Outcome, Error> {
        let op = p["op_id"].as_str().map(|s| clean(s, 64)).filter(|s| !s.is_empty());
        let request = format!("{} {}", p["changes"], p["movement"]);
        if let Some(id) = &op
            && let Some((same_request, result)) = self.with(|s| s.ops.iter().find(|o| o.id == *id).map(|o| (o.request == request, o.result.clone())))
        {
            if !same_request {
                return Err(Error::new("op_id_reused", "This op_id was already used for different changes. Use a new one. Nothing was changed."));
            }
            return Ok(Outcome::Done(Ok(result)));
        }
        let now = self.shared.sound();
        let (changes, target) = change::apply(self.def, &now, &p["changes"], &p["movement"])?;
        if let Some(rev) = p["if_revision"].as_u64() {
            self.unchanged_since(rev, &changes, &movement::changed(&now.movement, &target.movement))?;
        }
        self.check_level(&now, &target, go)?;
        let reason = clean(p["reason"].as_str().unwrap_or(""), 120);
        let to: Vec<_> = changes.iter().map(|c| (c.index, c.norm)).collect();
        let tx = self.with(|s| {
            // The prediction took a moment, in which the user may have changed another part.
            let moving = if p["movement"].is_null() { None } else { Some(movement::patch(self.def, &self.shared.movement(), &p["movement"])?) };
            let tx = self.write_watched(s, client, &reason, &to, moving, None)?;
            if let Some(id) = &op {
                let result = json!({ "status": "pending", "transaction": tx });
                s.ops.push_back(Op { id: id.clone(), request, at: Instant::now(), result });
                if s.ops.len() > 256 {
                    s.ops.pop_front();
                }
            }
            Ok(tx)
        })?;
        Ok(self.landing(tx, json!({}), op))
    }

    fn unchanged_since(&self, rev: u64, changes: &[Change], parts: &[Part]) -> Result<(), Error> {
        let now = self.shared.revision.load(Relaxed);
        if rev == now {
            return Ok(());
        }
        let Some(then) = self.with(|s| s.views.iter().find(|v| v.0 == rev).map(|v| v.1.clone())) else {
            return Err(Error::new("conflict", format!("Revision {rev} is unknown or too old. Read the instance again. Nothing was changed.")));
        };
        let mut moved: Vec<String> = changes
            .iter()
            .filter(|c| !same(then.knobs[c.index], self.shared.norm(c.index)))
            .map(|c| {
                let s = &self.def.params[c.index];
                format!("{} was {} and is now {}", s.id, s.format(s.to_plain(then.knobs[c.index])), s.format(self.shared.plain(c.index)))
            })
            .collect();
        let now = self.shared.movement();
        moved.extend(parts.iter().filter(|p| !p.same(&then.movement, &now)).map(|p| format!("the movement of {}", p.name(self.def))));
        if moved.is_empty() {
            return Ok(());
        }
        let revision = self.revision();
        Err(Error::new("conflict", format!("Changed since revision {rev}: {}. Now at revision {revision}. Nothing was changed.", moved.join("; "))))
    }

    fn undo(self: &Arc<Self>, client: &str, p: &Value) -> Result<Outcome, Error> {
        let which = p["transaction"].as_str().unwrap_or("");
        let force = p["force"].as_bool().unwrap_or(false);
        let id = (which != "all").then_some(which);
        let now = self.shared.sound();
        let (tx, kept) = self.with(|s| {
            if let Some(id) = id
                && s.journal.find(id).is_none()
            {
                let recent: Vec<&str> = s.journal.list.iter().rev().take(5).map(|t| t.id.as_str()).collect();
                let known = if recent.is_empty() { "No agent has changed this instance.".into() } else { format!("Latest: {}.", recent.join(", ")) };
                return Err(Error::new("unknown_transaction", format!("No transaction \"{}\". {known} Use \"all\" for everything.", clean(which, 40))));
            }
            let plan = s.journal.plan(id, &now, force);
            let reason = if which == "all" { "undo all".to_string() } else { format!("undo {which}") };
            let tx = self.write(s, client, &reason, &plan.restore, plan.movement, None)?;
            let mut kept: Vec<Value> = plan
                .keep
                .iter()
                .map(|&i| {
                    let by = s.journal.author(i, now.knobs[i]).map_or("user or host", |t| t.id.as_str());
                    json!({ "id": self.def.params[i].id, "text": self.def.params[i].format(self.shared.plain(i)), "changed_by": by })
                })
                .collect();
            kept.extend(plan.keep_parts.iter().map(|p| json!({ "movement": p.name(self.def), "changed_by": "user or host" })));
            Ok((tx, kept))
        })?;
        Ok(self.landing(tx, json!({ "kept": kept }), None))
    }

    fn preset(self: &Arc<Self>, client: &str, p: &Value) -> Result<Outcome, Error> {
        let name = p["name"].as_str().unwrap_or("");
        match p["action"].as_str() {
            Some("list") => Ok(Outcome::Done(Ok(view::presets(self.def, p["query"].as_str().unwrap_or(""))))),
            Some("read") => Ok(Outcome::Done(read_preset(self.def, name))),
            Some("load") => {
                let (name, sound) = change::load_preset(self.def, name)?;
                let to: Vec<_> = sound.knobs.into_iter().enumerate().collect();
                let shown = clean(&name, 128);
                let tx = self.with(|s| self.write_watched(s, client, &format!("load preset {shown}"), &to, Some(sound.movement), Some(&name)))?;
                Ok(self.landing(tx, json!({ "preset": shown }), None))
            }
            Some("save") => {
                let name = change::preset_name(name)?;
                let exists = |n: &str| n.eq_ignore_ascii_case(&name);
                if self.def.library().iter().any(|p| exists(&p.name)) || ct_core::paths::user_presets(self.def.slug).iter().any(|(n, _)| exists(n)) {
                    return Err(Error::new("exists", format!("A preset named \"{name}\" exists already and agents cannot overwrite. Choose another name.")));
                }
                ct_core::paths::save_user_preset(self.def.slug, &name, &self.def.save(&self.shared)).map_err(|e| Error::new("not_saved", e))?;
                self.shared.agent.note(format!("{client}, saved preset {name}"));
                Ok(Outcome::Done(Ok(json!({ "status": "saved", "preset": name }))))
            }
            _ => Err(Error::new("bad_request", "action must be list, read, load or save.")),
        }
    }

    // ---- listening ----

    /// Refuses a sound that would be much louder, judged offline on what is playing or, failing
    /// that, on a test sound.
    fn check_level(&self, now: &Sound, target: &Sound, go: &dyn Fn() -> bool) -> Result<(), Error> {
        if self.def.kind == Kind::Midi || now == target {
            return Ok(());
        }
        let probe = self.with(|s| s.probe.take());
        let mut probe = self.probe(probe)?;
        let mut level = |sound: &Sound| self.predict(&mut probe, sound, go).ok_or_else(|| Error::new("stopped", "The plugin is closing."));
        let (is, will) = (level(now)?, level(target)?);
        let input = probe.input_lufs;
        self.with(|s| s.probe = Some(probe));
        match level_problem(input, is, will) {
            Some(why) => {
                let at = if target.movement.is_idle() { "" } else { " That is where its movement is loudest." };
                Err(Error::new("level_jump", format!("{why}{at} Turn the output down in the same call, or ask the user to make this change. Nothing was changed.")))
            }
            None => Ok(()),
        }
    }

    /// The input for a prediction, kept for the next one if it still fits.
    fn probe(&self, old: Option<Probe>) -> Result<Probe, Error> {
        let time = offline::Timing::capture(&self.shared);
        let (sr, bpm) = (self.shared.viz.sample_rate.get(), time.bpm);
        let recorded = self.with(|s| s.heard.as_ref().filter(|(_, a)| a.peak() >= 1e-3 && self.def.kind == Kind::Effect).map(|h| h.0));
        let of = match recorded {
            Some(at) => Heard::Recording(at),
            None => {
                let live = self.shared.viz.peak[0].get().max(self.shared.viz.peak[1].get());
                Heard::Test { step: if live > 1e-3 { (2.0 * live.log2()).round() as i32 } else { -2 }, bpm, sr }
            }
        };
        if let Some(p) = old.filter(|p| p.of == of && p.time == time) {
            return Ok(p);
        }
        let mut notes = vec![];
        let input = if self.def.kind == Kind::Instrument {
            notes = offline::parse_notes(offline::default_notes(self.def), bpm, sr)?;
            Audio::silence(PROBE_SECONDS, sr)
        } else if let (Heard::Recording(_), Some(mut a)) = (of, self.with(|s| s.heard.as_ref().map(|h| h.1.clone()))) {
            a.truncate((PROBE_SECONDS * a.sr) as usize);
            a
        } else {
            let mut a = offline::source("drum_loop", PROBE_SECONDS, sr, bpm).unwrap_or_default();
            if let Heard::Test { step, .. } = of {
                let g = 2f32.powf(step as f32 / 2.0) / a.peak().max(1e-9);
                a.l.iter_mut().chain(&mut a.r).for_each(|x| *x *= g);
            }
            a
        };
        let input_lufs = ct_analysis::level_while(&input.l, &input.r, input.sr, &|| true).and_then(|l| l.integrated_lufs);
        Ok(Probe { of, time, input, input_lufs, notes, known: VecDeque::new() })
    }

    /// The level of a sound. If something moves in it, the loudest of it running, held at the top
    /// and held at the bottom, because a slow movement may take a minute to get there.
    fn predict(&self, p: &mut Probe, sound: &Sound, go: &dyn Fn() -> bool) -> Option<Level> {
        if let Some((_, l)) = p.known.iter().find(|k| k.0 == *sound) {
            return Some(*l);
        }
        let mut all = vec![sound.clone()];
        if !sound.movement.is_idle() {
            let still = |knobs| Sound { knobs, movement: Movement::default() };
            all.extend(movement::extremes(&sound.knobs, &sound.movement).map(still));
        }
        let mut level = Level::default();
        for s in &all {
            let a = offline::render_at(self.def, s, &p.input, &p.notes, p.time, go)?.audio;
            level = level.louder(ct_analysis::level_while(&a.l, &a.r, a.sr, go)?);
        }
        if p.known.len() == 8 {
            p.known.pop_front();
        }
        p.known.push_back((sound.clone(), level));
        Some(level)
    }

    fn measure(self: &Arc<Self>, client: &str, p: &Value) -> Result<Outcome, Error> {
        if self.def.kind == Kind::Midi {
            return Err(Error::new("no_audio", "This plugin sends notes, not audio. Use try to see the notes it would send."));
        }
        let seconds = seconds(p, 8.0, 0.4, 30.0)?;
        let settled = match p["since_transaction"].as_str() {
            None => 0,
            Some(id) => {
                let at = self.with(|s| s.journal.find(id).map(|t| t.at_ms));
                let at = at.ok_or_else(|| Error::new("unknown_transaction", format!("No transaction \"{}\".", clean(id, 40))))?;
                (at + 400).saturating_sub(now_ms())
            }
        };
        let before = match p["compare_to"].as_str() {
            None => None,
            Some(id) => Some(self.with(|s| s.measured.iter().find(|m| m.id == id).map(|m| (m.id.clone(), m.input.clone(), m.output.clone()))).ok_or_else(|| {
                Error::new("unknown_measurement", format!("No measurement \"{}\". They are kept for 30 minutes.", clean(id, 40)))
            })?),
        };
        self.shared.agent.note(format!("{client}, measuring for {seconds:.0} s"));
        let mut rec = Recorder::new(seconds, Instant::now() + Duration::from_millis(settled));
        let (e, full) = (self.clone(), detailed(p));
        Ok(Outcome::Later(
            Box::new(move |go| {
                Some(match rec.poll(&e)? {
                    Ok(r) => e.measured(r, before.as_ref(), full, go),
                    Err(e) => Err(e),
                })
            }),
            false,
        ))
    }

    fn measured(&self, r: Recorded, before: Option<&(String, Option<Report>, Report)>, full: bool, go: &dyn Fn() -> bool) -> Result<Value, Error> {
        let stopped = || Error::new("stopped", "The plugin is closing.");
        let mut warnings = vec![];
        let effect = self.def.kind == Kind::Effect;
        // The output is late by the plugin's latency: compare the same moment of the music.
        let lat = offline::latency(self.def, &self.shared.snapshot(), r.output.sr).min(r.output.len() / 2);
        let (mut input, mut output) = (r.input, r.output.skip(lat));
        input.truncate(output.len());
        // Both began and ended in the middle of the music.
        input.fade(true, true);
        output.fade(true, true);
        let out = ct_analysis::analyse_while(&output.l, &output.r, output.sr, go).ok_or_else(stopped)?;
        let inp = if effect { Some(ct_analysis::analyse_while(&input.l, &input.r, input.sr, go).ok_or_else(stopped)?) } else { None };
        if r.cut_short {
            warnings.push("The host stopped early, so this covers less than was asked for.".to_string());
        }
        if !r.playing {
            warnings.push("The transport was stopped for some or all of this.".into());
        }
        if inp.as_ref().is_some_and(|i| i.is_silent()) {
            warnings.push("Nothing came in. Ask the user to play the part you want measured.".into());
        } else if !effect && out.is_silent() {
            warnings.push("The instrument made no sound. It needs notes while it is measured.".into());
        }
        let id = self.with(|s| {
            s.count += 1;
            let id = format!("m-{}", s.count);
            if s.measured.len() == 32 {
                s.measured.pop_front();
            }
            s.measured.push_back(Measured { id: id.clone(), at: Instant::now(), input: inp.clone(), output: out.clone() });
            if input.peak() > 1e-3 && effect {
                s.heard = Some((Instant::now(), input));
            }
            id
        });
        let mut v = json!({ "measurement": id, "instance": self.id, "seconds": out.seconds, "playing": r.playing,
            "output": view::report(&out, full), "revision": self.revision() });
        if let Some(i) = &inp {
            v["input"] = view::report(i, full);
            v["effect"] = view::difference(&compare(i, &out), full);
        }
        if let Some((id, i, o)) = before {
            v["compared_to"] = json!({ "measurement": id, "output_change": view::difference(&compare(o, &out), full) });
            let why = match (i, &inp) {
                (Some(a), Some(b)) => different_input(a, b),
                _ => Some("an instrument may have played other notes".into()),
            };
            v["compared_to"]["comparable"] = why.is_none().into();
            if let Some(w) = why {
                v["compared_to"]["why_not"] = format!("Part of the change may come from the music: {w}. Use try for an exact comparison.").into();
            }
        }
        if !warnings.is_empty() {
            v["warnings"] = json!(warnings);
        }
        Ok(v)
    }

    /// Renders the current settings and each candidate over the same input. Nothing audible changes.
    fn attempt(self: &Arc<Self>, client: &str, p: &Value) -> Result<Outcome, Error> {
        let list = p["candidates"].as_array().filter(|c| (1..=4).contains(&c.len())).ok_or_else(|| {
            Error::new("bad_request", "candidates must be a list of 1 to 4 items like {\"changes\": [{\"id\": \"gain\", \"value\": \"-3 dB\"}], \"movement\": {..}}.")
        })?;
        let now = self.shared.sound();
        let mut todo = vec![(vec![], now.clone())];
        for (k, c) in list.iter().enumerate() {
            todo.push(change::apply(self.def, &now, &c["changes"], &c["movement"]).map_err(|e| Error::new(&e.code, format!("Candidate {}: {}", k + 1, e.message)))?);
        }
        let seconds = seconds(p, 6.0, 1.0, 20.0)?;
        let full = detailed(p);
        self.shared.agent.note(format!("{client}, trying {} settings silently", list.len()));
        let mut rec = (self.def.kind == Kind::Effect && self.recent_input(seconds).is_none()).then(|| Recorder::new(seconds, Instant::now()));
        let mut material: Option<Material> = None;
        let mut done: Vec<Tried> = vec![];
        let e = self.clone();
        let poll = move |go: &dyn Fn() -> bool| {
            let stopped = || Some(Err(Error::new("stopped", "The plugin is closing.")));
            if e.access() == access::OFF {
                return Some(Err(Error::new("access_removed", "The user turned agent access off for this instance.")));
            }
            let Some(m) = &material else {
                if let Some(r) = &mut rec
                    && let Ok(r) = r.poll(&e)?
                    && r.input.peak() > 1e-3
                {
                    e.with(|s| s.heard = Some((Instant::now(), r.input)));
                }
                material = Some(e.material(seconds));
                return None;
            };
            // One render per turn, so other clients are not kept waiting for all of them.
            if let Some((_, sound)) = todo.get(done.len()) {
                let Some(r) = offline::render_at(e.def, sound, &m.audio, &m.notes, m.time, go) else { return stopped() };
                let mut a = r.audio.skip(m.settle);
                a.fade(m.settle > 0, true);
                let Some(report) = ct_analysis::analyse_while(&a.l, &a.r, a.sr, go) else { return stopped() };
                done.push(Tried { report, notes: r.notes, meters: r.meters });
                return None;
            }
            Some(Ok(e.tried(&todo, &done, m, full)))
        };
        Ok(Outcome::Later(Box::new(poll), false))
    }

    fn recent_input(&self, seconds: f32) -> Option<(f32, Audio)> {
        self.with(|s| {
            let (at, a) = s.heard.as_ref()?;
            let long_enough = a.len() as f32 >= 0.9 * seconds * a.sr;
            (at.elapsed() < HEARD_FOR && long_enough).then(|| (at.elapsed().as_secs_f32(), a.clone()))
        })
    }

    fn material(&self, seconds: f32) -> Material {
        let time = offline::Timing::capture(&self.shared);
        let (sr, bpm) = (self.shared.viz.sample_rate.get(), time.bpm);
        if self.def.kind != Kind::Effect {
            let text = offline::default_notes(self.def);
            let notes = offline::parse_notes(text, bpm, sr).expect("the built-in phrase is valid");
            return Material { audio: Audio::silence(seconds, sr), notes, time, settle: 0, from: "a built-in test phrase; the notes in the project are not recorded".into() };
        }
        if let Some((age, mut audio)) = self.recent_input(0.0) {
            audio.truncate((seconds * audio.sr) as usize);
            // Effects with memory start cold offline, so their first moments do not count.
            let mut p = (self.def.new)();
            p.prepare(audio.sr);
            let settle = ((p.tail() * audio.sr) as usize).min(audio.len() / 4);
            let from = format!("{:.1} s of real input, recorded {age:.0} s ago", audio.len() as f32 / audio.sr);
            return Material { audio, notes: vec![], time, settle, from };
        }
        let name = offline::default_source(self.def);
        let audio = offline::source(name, seconds, sr, bpm).unwrap_or_else(|| Audio::silence(seconds, sr));
        Material { audio, notes: vec![], time, settle: 0, from: format!("the built-in test sound {name}, because no input was heard; play the track for a real answer") }
    }

    fn tried(&self, todo: &[(Vec<Change>, Sound)], done: &[Tried], m: &Material, full: bool) -> Value {
        let midi = self.def.kind == Kind::Midi;
        let show = |d: &Tried| if midi { view::notes(&d.notes, m.audio.sr, m.time.bpm) } else { view::report(&d.report, full) };
        let key = if midi { "notes" } else { "output" };
        let input = m.audio.report();
        let (current, rest) = (&done[0], &done[1..]);
        let candidates: Vec<Value> = rest
            .iter()
            .zip(&todo[1..])
            .enumerate()
            .map(|(k, (d, (changes, sound)))| {
                let idx: Vec<usize> = changes.iter().map(|c| c.index).collect();
                let mut v = json!({ "candidate": k + 1, "changes": view::settings(self.def, &sound.knobs, Some(&idx)), key: show(d) });
                if sound.movement != todo[0].1.movement {
                    v["movement"] = movement::show(self.def, &sound.movement, false);
                }
                if let Some(x) = view::rendered_meters(self.def, &d.meters) {
                    v["meters"] = x;
                }
                if !midi {
                    v["against_current"] = view::difference(&compare(&current.report, &d.report), full);
                    if let Some(w) = level_problem(input.integrated_lufs, current.report.level(), d.report.level()) {
                        v["would_be_refused"] = w.into();
                    }
                }
                v
            })
            .collect();
        let mut v = json!({ "instance": self.id, "heard_on": m.from, "current": { key: show(current) }, "candidates": candidates,
            "note": "Nothing audible changed. Apply one with set.", "revision": self.revision() });
        if let Some(x) = view::rendered_meters(self.def, &current.meters) {
            v["current"]["meters"] = x;
        }
        let mut warnings = vec![];
        if self.def.sidechain {
            warnings.push("The sidechain input is not recorded, so these renders ran without it.");
        }
        if todo.iter().any(|t| movement::uses_camera(&t.1.movement)) {
            warnings.push(CAMERA_RESTS);
        }
        if !warnings.is_empty() {
            v["warnings"] = json!(warnings);
        }
        v
    }
}

struct Tried {
    report: Report,
    notes: Vec<Timed>,
    meters: Vec<[f32; 3]>,
}

/// What candidates are rendered over.
struct Material {
    audio: Audio,
    notes: Vec<Timed>,
    time: offline::Timing,
    /// Samples to ignore at the start.
    settle: usize,
    from: String,
}

fn detailed(p: &Value) -> bool {
    p["format"] == "detailed"
}
fn seconds(p: &Value, default: f32, min: f32, max: f32) -> Result<f32, Error> {
    match &p["seconds"] {
        Value::Null => Ok(default),
        v => v.as_f64().map(|s| s as f32).filter(|s| (min..=max).contains(s)).ok_or_else(|| Error::new("out_of_range", format!("seconds must be {min} to {max}."))),
    }
}

pub const CAMERA_RESTS: &str = "The camera counts as switched off in renders.";

/// A preset in full, factory or the user's own.
pub fn read_preset(def: &PluginDef, name: &str) -> Result<Value, Error> {
    let (name, sound) = change::load_preset(def, name)?;
    let mut v = def.library().iter().find(|e| e.name == name).map_or_else(|| json!({ "name": clean(&name, 128) }), view::preset);
    v.as_object_mut().expect("a preset is an object").extend(view::sound(def, &sound).as_object().cloned().unwrap_or_default());
    Ok(v)
}

fn level_problem(input: Option<f64>, current: Level, new: Level) -> Option<String> {
    let new_lufs = new.integrated_lufs?;
    let reference = current.integrated_lufs.unwrap_or(ORDINARY_LUFS).max(input.unwrap_or(ORDINARY_LUFS)).max(ORDINARY_LUFS);
    let jump = new_lufs - reference;
    if jump > MAX_LU {
        return Some(format!("Predicted {jump:+.1} LU, limit {MAX_LU:+.0}."));
    }
    let (was, is) = (current.true_peak_dbtp.unwrap_or(-60.0), new.true_peak_dbtp?);
    (is > 0.0 && is > was + MAX_PEAK_RISE).then(|| format!("Predicted true peak {is:+.1} dBTP, now {was:+.1}."))
}

/// Why two stretches of input cannot be compared, if they cannot.
fn different_input(a: &Report, b: &Report) -> Option<String> {
    let d = compare(a, b);
    if a.is_silent() || b.is_silent() {
        return Some("one input was silent".into());
    }
    if let Some(l) = d.loudness_lu.filter(|l| l.abs() > 1.0) {
        return Some(format!("the input was {:.1} LU {}", l.abs(), if l > 0.0 { "louder" } else { "quieter" }));
    }
    let moved = (0..d.bands.len()).any(|k| (a.audible(k) || b.audible(k)) && d.bands[k].db.is_none_or(|x| x.abs() > 3.0));
    moved.then(|| "the input had a different tonal balance".into())
}
