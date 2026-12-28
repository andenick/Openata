//! Loads the installed plugin library in a second process, because one that cannot be loaded may
//! take the program down with it. Asks it which plugins it holds, as a music program would.

use crate::rack::{hex, vst3_id};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// The hidden command that runs the second half.
pub const WORD: &str = "probe-plugin";

pub enum Seen {
    /// The names of our plugins that are missing in it. `None`: loaded, but not asked.
    Loads(Option<Vec<&'static str>>),
    /// Windows' number for the reason, or 0, and the text.
    Fails(i64, String),
}

/// Runs a program to its end, but not for ever: one that hangs is stopped.
pub fn finish(c: &mut Command, patience: Duration) -> std::io::Result<Output> {
    let mut child = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    // Read while it runs, because a full pipe would hold it up.
    fn drain(from: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let mut v = vec![];
            from.map(|mut f| f.read_to_end(&mut v));
            v
        })
    }
    let (out, err, end) = (drain(child.stdout.take()), drain(child.stderr.take()), Instant::now() + patience);
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if Instant::now() > end {
            child.kill()?;
            child.wait()?;
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("no answer after {} seconds", patience.as_secs())));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    Ok(Output { status, stdout: out.join().unwrap_or_default(), stderr: err.join().unwrap_or_default() })
}
pub fn ask(library: &Path) -> Seen {
    let run = std::env::current_exe().and_then(|me| finish(Command::new(me).arg(WORD).arg(library), Duration::from_secs(60)));
    match run {
        Err(e) => Seen::Fails(0, e.to_string()),
        Ok(o) => read(&o.stdout, &o.status.to_string()),
    }
}
fn read(out: &[u8], status: &str) -> Seen {
    let text = String::from_utf8_lossy(out);
    // The library may print something of its own.
    let Some(v) = text.lines().rev().find_map(|l| serde_json::from_str::<Value>(l).ok().filter(Value::is_object)) else {
        return Seen::Fails(0, format!("loading stopped: {status}"));
    };
    if let Some(e) = v["error"].as_str() {
        return Seen::Fails(v["number"].as_i64().unwrap_or(0), e.to_string());
    }
    let ids: Option<Vec<&str>> = v["ids"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect());
    Seen::Loads(ids.map(|ids| ct_registry::all().iter().filter(|p| !ids.contains(&hex(&vst3_id(&p.def)).as_str())).map(|p| p.def.name).collect()))
}

/// The second process. Prints one line of JSON.
pub fn run(library: &Path) {
    // SAFETY: runs the library's own start code, which is what every music program does with it.
    let v = match unsafe { libloading::Library::new(library) } {
        Ok(l) => {
            let ids = classes(&l);
            // Its threads and exit code are not worth another risk.
            std::mem::forget(l);
            json!({ "ids": ids })
        }
        Err(e) => {
            let number = std::error::Error::source(&e).and_then(|s| s.downcast_ref::<std::io::Error>()).and_then(std::io::Error::raw_os_error);
            json!({ "error": e.to_string(), "number": number })
        }
    };
    println!("{v}");
}

/// The class IDs that a VST3 library reports. `None` if it is not a VST3 library, or on macOS,
/// where the library wants to know its bundle first.
fn classes(l: &libloading::Library) -> Option<Vec<String>> {
    use std::ffi::c_void;
    if cfg!(target_os = "macos") {
        return None;
    }
    type Factory = *mut *const [*const c_void; 7];
    /// Steinberg's PClassInfo.
    #[repr(C)]
    struct Info {
        id: [u8; 16],
        cardinality: i32,
        category: [u8; 32],
        name: [u8; 64],
    }
    // SAFETY: names, signatures and the order of the table are those of Steinberg's VST3 interface:
    // queryInterface, addRef, release, getFactoryInfo, countClasses, getClassInfo, createInstance.
    unsafe {
        let get = l.get::<unsafe extern "system" fn() -> Factory>(b"GetPluginFactory").ok()?;
        #[cfg(windows)]
        if let Ok(f) = l.get::<unsafe extern "system" fn() -> bool>(b"InitDll") {
            f();
        }
        #[cfg(target_os = "linux")]
        if let Ok(f) = l.get::<unsafe extern "C" fn(*mut c_void) -> bool>(b"ModuleEntry") {
            f(std::ptr::null_mut());
        }
        let factory = get();
        if factory.is_null() {
            return Some(vec![]);
        }
        let table = **factory;
        let count: unsafe extern "system" fn(Factory) -> i32 = std::mem::transmute(table[4]);
        let info: unsafe extern "system" fn(Factory, i32, *mut Info) -> i32 = std::mem::transmute(table[5]);
        let one = |k| {
            let mut i = Info { id: [0; 16], cardinality: 0, category: [0; 32], name: [0; 64] };
            (info(factory, k, &mut i) == 0).then(|| {
                // On Windows the first eight bytes are kept in the machine's order.
                if cfg!(windows) {
                    i.id[..4].reverse();
                    i.id[4..6].reverse();
                    i.id[6..8].reverse();
                }
                hex(&i.id)
            })
        };
        Some((0..count(factory).clamp(0, 10_000)).filter_map(one).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn does_not_wait_for_ever() {
        let sh = |s: &str| finish(Command::new("sh").args(["-c", s]), Duration::from_secs(1));
        assert_eq!(sh("exec sleep 30").unwrap_err().to_string(), "no answer after 1 seconds");
        let o = sh("head -c 300000 /dev/zero; echo no >&2; exit 3").unwrap();
        assert_eq!((o.stdout.len(), o.stderr.as_slice(), o.status.code()), (300_000, &b"no\n"[..], Some(3)));
    }

    #[test]
    fn reads_the_answer_of_the_second_process() {
        let all: Vec<String> = ct_registry::all().iter().map(|p| hex(&vst3_id(&p.def))).collect();
        let line = |v: Value| format!("hello from a library\n{v}\n").into_bytes();
        assert!(matches!(read(&line(json!({ "ids": all })), ""), Seen::Loads(Some(m)) if m.is_empty()));
        assert!(matches!(read(&line(json!({ "ids": all[1..] })), ""), Seen::Loads(Some(m)) if m.len() == 1));
        assert!(matches!(read(&line(json!({ "ids": null })), ""), Seen::Loads(None)));
        assert!(matches!(read(&line(json!({ "error": "no", "number": 4551 })), ""), Seen::Fails(4551, _)));
        assert!(matches!(read(b"", "signal: 11"), Seen::Fails(0, t) if t.contains("signal: 11")));
    }
}
