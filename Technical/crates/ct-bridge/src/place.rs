//! Where a bridge announces itself, and the checks that keep other users out.

use crate::PROTOCOL;
use serde_json::{Value, json};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAX_FILE: u64 = 16 * 1024;

/// Everything a client needs to connect. The token never appears in logs, errors or tool results.
pub struct Endpoint {
    /// Socket file name inside `dir`, or the pipe name on Windows.
    pub name: String,
    pub(crate) token: String,
    pub pid: u32,
    pub protocol: [u64; 2],
    pub dir: PathBuf,
    pub file: PathBuf,
}

/// Runtime directories, best first. A bridge uses the first that works; a client looks in all,
/// because a DAW and a terminal do not always see the same environment.
pub fn run_dirs() -> Vec<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(h) = var("COMMON_TONE_HOME") {
        return vec![h.join("run")];
    }
    if cfg!(windows) {
        return var("LOCALAPPDATA").map(|d| d.join("Common Tone").join("run")).into_iter().collect();
    }
    // Unix socket paths are limited to about 104 bytes, which rules out the usual macOS folder.
    let short = var("HOME").map(|h| h.join(".common-tone").join("run"));
    let xdg = if cfg!(target_os = "linux") { var("XDG_RUNTIME_DIR").map(|d| d.join("common-tone")) } else { None };
    xdg.into_iter().chain(short).collect()
}

pub(crate) fn random_hex(bytes: usize) -> io::Result<String> {
    let mut b = vec![0u8; bytes];
    getrandom::fill(&mut b).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

fn refuse(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, why)
}

#[cfg(unix)]
fn owned_and_private(m: &fs::Metadata) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    if m.uid() != rustix::process::geteuid().as_raw() {
        return Err(refuse("belongs to another user"));
    }
    if m.mode() & 0o077 != 0 {
        return Err(refuse("is open to other users"));
    }
    Ok(())
}

/// Creates the runtime directory for this user alone, or checks the one that exists.
pub(crate) fn prepare_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
        let m = fs::symlink_metadata(dir)?;
        if !m.is_dir() {
            return Err(refuse("the runtime path is not a directory"));
        }
        // Fails if the directory is not ours, which is the point.
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        owned_and_private(&fs::symlink_metadata(dir)?)
    }
    // %LOCALAPPDATA% already admits only its owner, administrators and the system.
    #[cfg(windows)]
    fs::create_dir_all(dir)
}

/// Writes the discovery file under a temporary name first, so nobody reads half of it.
pub(crate) fn announce(dir: &Path, stem: &str, name: &str, token: &str) -> io::Result<PathBuf> {
    let tmp = dir.join(format!("{stem}.new"));
    let file = dir.join(format!("{stem}.json"));
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let body = json!({
        "schema": 1, "endpoint": name, "token": token, "pid": std::process::id(),
        "protocol": PROTOCOL, "started_ms": ct_core::now_ms(),
    });
    o.open(&tmp)?.write_all(body.to_string().as_bytes())?;
    fs::rename(&tmp, &file)?;
    Ok(file)
}

/// Reads one discovery file, refusing anything that another user could have planted.
pub fn read(file: &Path) -> io::Result<Endpoint> {
    let mut o = fs::OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        std::os::unix::fs::OpenOptionsExt::custom_flags(&mut o, (OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
    }
    #[cfg(windows)]
    if !fs::symlink_metadata(file)?.is_file() {
        return Err(refuse("is not a regular file"));
    }
    // Checks go through the open handle, so the file cannot be swapped in between.
    let f = o.open(file)?;
    let m = f.metadata()?;
    if !m.is_file() {
        return Err(refuse("is not a regular file"));
    }
    if m.len() > MAX_FILE {
        return Err(refuse("is too large"));
    }
    #[cfg(unix)]
    owned_and_private(&m)?;
    let mut text = String::new();
    f.take(MAX_FILE).read_to_string(&mut text)?;
    let v: Value = serde_json::from_str(&text)?;
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "is not a bridge file");
    let name = v["endpoint"].as_str().ok_or_else(bad)?;
    let stem = file.file_stem().and_then(|s| s.to_str()).ok_or_else(bad)?;
    if v["schema"] != 1 || name != endpoint_name(stem) || !stem.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let ver = |i: usize| v["protocol"][i].as_u64().ok_or_else(bad);
    Ok(Endpoint {
        name: name.into(),
        token: v["token"].as_str().ok_or_else(bad)?.into(),
        pid: v["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).ok_or_else(bad)?,
        protocol: [ver(0)?, ver(1)?],
        dir: file.parent().ok_or_else(bad)?.into(),
        file: file.into(),
    })
}

/// The endpoint always follows from the file name, so a discovery file cannot point elsewhere.
pub(crate) fn endpoint_name(stem: &str) -> String {
    if cfg!(windows) { format!("common-tone-{stem}") } else { format!("{stem}.sock") }
}

pub fn discover() -> Vec<Endpoint> {
    let mut files: Vec<PathBuf> = run_dirs()
        .iter()
        .flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.iter().filter_map(|f| read(f).ok()).collect()
}

/// Forget a bridge whose process has ended. Call only after connecting has failed.
pub(crate) fn clean_up_if_dead(e: &Endpoint) {
    if !alive(e.pid) {
        let _ = fs::remove_file(&e.file);
        if cfg!(unix) {
            let _ = fs::remove_file(e.dir.join(&e.name));
        }
    }
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    let Some(p) = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw) else { return false };
    // "Not permitted" still means somebody is there.
    !matches!(rustix::process::test_kill_process(p), Err(e) if e == rustix::io::Errno::SRCH)
}
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, GetLastError, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: plain calls with a handle that is checked before use and closed once.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return GetLastError() != ERROR_INVALID_PARAMETER;
        }
        let mut code = 0;
        let ok = GetExitCodeProcess(h, &mut code);
        CloseHandle(h);
        ok == 0 || code == STILL_ACTIVE as u32
    }
}
