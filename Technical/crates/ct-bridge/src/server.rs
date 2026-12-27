//! The one background thread of a loaded plugin binary.
//!
//! It exists while at least one instance has access on, and holds the socket, the discovery file
//! and all agent memory. The host's threads only ever take the `HUB` lock, for as long as it takes
//! to edit a short list.

use crate::instance::{Entry, Later, Outcome, lock};
use crate::wire::{Line, MAX_LINE, MAX_LINE_BEFORE_HELLO, Port};
use crate::{Error, PROTOCOL, clean, place};
use ct_core::access;
use serde_json::{Value, json};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

struct Hub {
    entries: Vec<Arc<Entry>>,
    running: bool,
    /// Usually one; a second while an old thread is still tidying up.
    threads: Vec<JoinHandle<()>>,
}
static HUB: Mutex<Hub> = Mutex::new(Hub { entries: vec![], running: false, threads: vec![] });
static STOP: AtomicBool = AtomicBool::new(false);

const MAX_CLIENTS: usize = 16;
const HELLO_WITHIN: Duration = Duration::from_secs(3);
const LINES_PER_TURN: usize = 8;
/// Sleep between turns: while something is going on, for a while after, and otherwise.
const NAP_BUSY: Duration = Duration::from_millis(2);
const NAP_RECENT: Duration = Duration::from_millis(5);
const NAP_IDLE: Duration = Duration::from_millis(50);

pub fn add(make: impl FnOnce(String) -> Entry) -> Arc<Entry> {
    let mut hub = lock(&HUB);
    // Falls back to a counter if the system has no randomness left: a handle is not a secret.
    let tag = place::random_hex(3).unwrap_or_else(|_| format!("{:06x}", hub.entries.len()));
    let mut e = make(tag);
    e.id = format!("{}-{}", e.def.slug, e.id);
    let e = Arc::new(e);
    hub.entries.push(e.clone());
    e
}
pub fn remove(e: &Arc<Entry>) {
    lock(&HUB).entries.retain(|x| !Arc::ptr_eq(x, e));
    wake();
}
pub fn access_changed(on: bool) {
    if on {
        let mut hub = lock(&HUB);
        if !hub.running {
            hub.threads.retain(|t| !t.is_finished());
            STOP.store(false, Relaxed);
            match thread::Builder::new().name("common-tone-agent".into()).spawn(run) {
                Ok(t) => {
                    hub.running = true;
                    hub.threads.push(t);
                }
                Err(e) => hub.entries.iter().for_each(|x| x.shared.agent.note(format!("agents unavailable: {e}"))),
            }
        }
    }
    wake();
}
fn wake() {
    lock(&HUB).threads.iter().for_each(|t| t.thread().unpark());
}

/// Ends the thread and waits for it. Call before the host unloads the library: code that is still
/// running when its library goes away takes the host with it.
pub fn shutdown() {
    STOP.store(true, Relaxed);
    let threads = std::mem::take(&mut lock(&HUB).threads);
    for t in threads {
        t.thread().unpark();
        let _ = t.join();
    }
}

/// If the thread panics, switching access off and on again starts a new one.
struct OnPanic;
impl Drop for OnPanic {
    fn drop(&mut self) {
        if thread::panicking() {
            let mut hub = lock(&HUB);
            hub.running = false;
            hub.entries.iter().for_each(|e| e.shared.agent.listening.store(false, Relaxed));
        }
    }
}

/// The instances to serve, or `None` when it is time to end. Decided under the lock, so access that
/// comes back a moment later finds `running` false and starts a new thread.
fn roster() -> Option<Vec<Arc<Entry>>> {
    let mut hub = lock(&HUB);
    if STOP.load(Relaxed) || hub.entries.iter().all(|e| e.access() == access::OFF) {
        hub.running = false;
        return None;
    }
    Some(hub.entries.clone())
}

fn run() {
    let _guard = OnPanic;
    let port = match Port::open() {
        Ok(p) => p,
        Err(e) => {
            let mut hub = lock(&HUB);
            hub.running = false;
            for x in hub.entries.iter().filter(|x| x.access() != access::OFF) {
                x.shared.agent.note(format!("this host blocks agent access ({e})"));
            }
            return;
        }
    };
    let mut clients: Vec<Client> = vec![];
    let mut last_traffic: Option<Instant> = None;
    while let Some(entries) = roster() {
        for e in &entries {
            e.tick();
            e.shared.agent.listening.store(e.access() != access::OFF, Relaxed);
        }
        while let Some(line) = port.accept() {
            // Over the limit, the newcomer is dropped and sees a closed connection.
            if clients.len() < MAX_CLIENTS {
                clients.push(Client { line, name: None, since: Instant::now(), jobs: vec![] });
                last_traffic = Some(Instant::now());
            }
        }
        let mut busy = false;
        clients.retain_mut(|c| {
            let (alive, active) = c.turn(&entries, &port.token);
            busy |= active;
            alive
        });
        if busy {
            last_traffic = Some(Instant::now());
        }
        drop(entries);
        thread::park_timeout(match last_traffic.map(|t| t.elapsed()) {
            _ if busy => NAP_BUSY,
            Some(t) if t < Duration::from_secs(2) => NAP_RECENT,
            _ => NAP_IDLE,
        });
    }
    // Forget everything that was gathered for agents.
    let entries = lock(&HUB).entries.clone();
    entries.iter().for_each(|e| {
        e.tick();
        e.shared.agent.listening.store(false, Relaxed);
    });
}

fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

struct Client {
    line: Line,
    /// Set once the token has been accepted. Self-reported, so a label and not an identity.
    name: Option<String>,
    since: Instant,
    /// Requests that are answered later: id, work, and whether later requests must wait for it.
    jobs: Vec<(Value, Later, bool)>,
}

/// Why a connection ends, after telling the client if that helps.
struct Close;

impl Client {
    /// Returns whether to keep the connection and whether it had anything to do.
    fn turn(&mut self, entries: &[Arc<Entry>], token: &str) -> (bool, bool) {
        let max = if self.name.is_some() { MAX_LINE } else { MAX_LINE_BEFORE_HELLO };
        if self.line.pump(max).is_err() || self.name.is_none() && self.since.elapsed() > HELLO_WITHIN {
            return (false, false);
        }
        let mut active = !self.jobs.is_empty();
        for (id, mut job, wait) in std::mem::take(&mut self.jobs) {
            match guarded(|| job(&|| !STOP.load(Relaxed))) {
                Ok(None) => self.jobs.push((id, job, wait)),
                Ok(Some(r)) => self.answer(id, r),
                Err(e) => self.answer(id, Err(e)),
            }
        }
        for _ in 0..LINES_PER_TURN {
            if self.jobs.iter().any(|j| j.2) {
                break;
            }
            match self.line.next(max) {
                Ok(None) => break,
                Ok(Some(line)) => {
                    active = true;
                    if self.request(&line, entries, token).is_err() {
                        let _ = self.line.pump(0);
                        return (false, true);
                    }
                }
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::InvalidData && self.name.is_some() {
                        self.answer(Value::Null, Err(Error::new("too_long", format!("A line may hold at most {MAX_LINE} bytes."))));
                        let _ = self.line.pump(0);
                    }
                    return (false, true);
                }
            }
        }
        (self.line.pump(max).is_ok(), active || !self.line.is_flushed())
    }

    fn answer(&mut self, id: Value, r: Result<Value, Error>) {
        self.line.send(&match r {
            Ok(v) => json!({ "id": id, "result": v }),
            Err(e) => json!({ "id": id, "error": e.to_json() }),
        });
    }

    fn request(&mut self, line: &[u8], entries: &[Arc<Entry>], token: &str) -> Result<(), Close> {
        let Ok(req) = serde_json::from_slice::<Value>(line) else {
            self.answer(Value::Null, Err(Error::new("bad_json", "Every line must be one JSON object.")));
            // Before hello there is no reason to be patient.
            return if self.name.is_some() { Ok(()) } else { Err(Close) };
        };
        let (id, method, p) = (req["id"].clone(), req["method"].as_str().unwrap_or(""), &req["params"]);
        let visible = || entries.iter().filter(|e| e.access() != access::OFF);
        let Some(client) = self.name.clone() else {
            // One wrong token ends the connection: an honest client has read the right one.
            if method != "hello" || !same_secret(p["token"].as_str().unwrap_or(""), token) {
                self.answer(id, Err(Error::new("denied", "Not allowed.")));
                return Err(Close);
            }
            let wants = |i: usize| p["protocol"][i].as_u64().unwrap_or(0);
            if wants(0) > PROTOCOL[1] || wants(1) < PROTOCOL[0] {
                let text = "This plugin and the common-tone program are from different versions. Update both.";
                self.answer(id, Err(Error::new("protocol", text)));
                return Err(Close);
            }
            self.name = Some(Some(clean(p["client"].as_str().unwrap_or(""), 40)).filter(|n| !n.is_empty()).unwrap_or("Agent".into()));
            let list: Vec<Value> = visible().map(|e| e.summary()).collect();
            self.answer(id, Ok(json!({ "protocol": PROTOCOL[1], "version": crate::VERSION, "instances": list })));
            return Ok(());
        };
        match method {
            "bye" => return Err(Close),
            "list" => self.answer(id, Ok(json!({ "instances": visible().map(|e| e.summary()).collect::<Vec<_>>() }))),
            _ => {
                let wanted = p["instance"].as_str().unwrap_or("");
                let Some(e) = visible().find(|e| e.id == wanted) else {
                    let text = format!("No instance \"{}\" allows agents. It may have been removed, or the user turned access off.", clean(wanted, 64));
                    self.answer(id, Err(Error::new("unknown_instance", text)));
                    return Ok(());
                };
                match guarded(|| e.handle(&client, method, p, &|| !STOP.load(Relaxed))) {
                    Ok(Outcome::Done(r)) => self.answer(id, r),
                    Ok(Outcome::Later(job, wait)) => self.jobs.push((id, job, wait)),
                    Err(e) => self.answer(id, Err(e)),
                }
            }
        }
        Ok(())
    }
}

/// Agents can trigger offline renders inside the host's process, so a bug there must stay there.
fn guarded<R>(f: impl FnOnce() -> R) -> Result<R, Error> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|_| Error::new("internal", "The plugin failed while working on this. Its sound is not affected."))
}
