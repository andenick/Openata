//! The other end: finds bridges, proves who it is and asks one thing at a time.
//!
//! Connections are short. Nothing is remembered between calls, so a DAW may close and reopen at
//! any point.

use crate::place::{self, Endpoint};
use crate::wire::{Line, MAX_LINE};
use crate::{Error, PROTOCOL, VERSION, clean};
use serde_json::{Value, json};
use std::io;
use std::time::{Duration, Instant};

/// Bridges look for new clients up to 50 ms apart; a second allows for a busy machine.
const CONNECT: Duration = Duration::from_millis(1500);

pub struct Connection {
    line: Line,
    next_id: u64,
    pub pid: u32,
    /// As reported when the connection was made.
    pub instances: Vec<Value>,
}

fn io_error(e: io::Error) -> Error {
    Error::new("connection", format!("The connection to the plugin failed: {e}."))
}

impl Connection {
    pub fn open(e: &Endpoint, client: &str) -> Result<Self, Error> {
        let start = Instant::now();
        let line = loop {
            match Line::connect(e) {
                Ok(l) => break l,
                // Windows: all pipe instances are taken until the bridge accepts again.
                Err(err) if cfg!(windows) && err.raw_os_error() == Some(231) && start.elapsed() < CONNECT => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(err) => {
                    place::clean_up_if_dead(e);
                    return Err(io_error(err));
                }
            }
        };
        let mut c = Self { line, next_id: 1, pid: e.pid, instances: vec![] };
        let hello = json!({ "token": e.token, "protocol": PROTOCOL, "client": client, "server_version": VERSION });
        let r = c.call("hello", hello, CONNECT)?;
        c.instances = r["instances"].as_array().cloned().unwrap_or_default();
        Ok(c)
    }

    pub fn call(&mut self, method: &str, params: Value, patience: Duration) -> Result<Value, Error> {
        let id = self.next_id;
        self.next_id += 1;
        self.line.send(&json!({ "id": id, "method": method, "params": params }));
        let start = Instant::now();
        loop {
            self.line.pump(MAX_LINE * 8).map_err(io_error)?;
            while let Some(l) = self.line.next(MAX_LINE * 8).map_err(io_error)? {
                let v: Value = serde_json::from_slice(&l).map_err(|e| Error::new("connection", format!("The plugin sent something unreadable: {e}.")))?;
                if v["id"] == id {
                    return match v.get("error") {
                        Some(e) => Err(Error::from_json(e)),
                        None => Ok(v["result"].clone()),
                    };
                }
            }
            let waited = start.elapsed();
            if waited > patience {
                return Err(Error::new("timeout", format!("No answer within {:.0} s.", patience.as_secs_f32())));
            }
            std::thread::sleep(Duration::from_millis(if waited < Duration::from_millis(300) { 1 } else { 10 }));
        }
    }
}

/// Connects to every live bridge at once and forgets the dead ones.
pub fn connect_all(client: &str) -> Vec<Connection> {
    let ends = place::discover();
    std::thread::scope(|s| {
        let all: Vec<_> = ends.iter().map(|e| s.spawn(|| Connection::open(e, client).ok())).collect();
        all.into_iter().filter_map(|t| t.join().ok().flatten()).collect()
    })
}

/// Every instance that allows agents, on this computer.
pub fn list(client: &str) -> Vec<Value> {
    let mut v: Vec<Value> = connect_all(client).into_iter().flat_map(|c| c.instances).collect();
    v.sort_by_key(|i| (i["track"].as_str().map(str::to_string), i["instance"].as_str().map(str::to_string)));
    v
}

pub const NONE_RUNNING: &str = "No running plugin allows agents. Ask the user to open a Common Tone plugin in their DAW and choose Read or Control under Agent in its window. `common-tone agent enable` makes that the default for plugins opened afterwards.";

/// One request to one instance. `params` gains the instance handle.
pub fn call(client: &str, instance: &str, method: &str, mut params: Value) -> Result<Value, Error> {
    let mut all = connect_all(client);
    let holds = |c: &Connection| c.instances.iter().any(|i| i["instance"] == instance);
    let Some(at) = all.iter().position(holds) else {
        let known: Vec<String> = all.iter().flat_map(|c| &c.instances).filter_map(|i| i["instance"].as_str().map(str::to_string)).collect();
        return Err(if known.is_empty() {
            Error::new("no_instances", NONE_RUNNING)
        } else {
            Error::new("unknown_instance", format!("No instance \"{}\". Running: {}. Handles last until the plugin is removed.", clean(instance, 64), known.join(", ")))
        });
    };
    let mut c = all.swap_remove(at);
    drop(all);
    params["instance"] = instance.into();
    let secs = params["seconds"].as_f64().unwrap_or(8.0).clamp(0.0, 60.0);
    let patience = match method {
        "measure" => Duration::from_secs_f64(secs * 1.5 + 20.0),
        "try" => Duration::from_secs_f64(secs * 1.5 + 120.0),
        _ => Duration::from_secs(20),
    };
    c.call(method, params, patience)
}
