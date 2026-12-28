//! Looks at the installation and says in plain words what is wrong and what to do about it.
//!
//! The rules are those of `packaging/doctor.py`, which `install.py doctor` runs, and the folders
//! come from the same `parts.json`. A test compares what the two say about the same computers.
//! Looking changes nothing. Some findings carry a [`Repair`], which runs only when asked for.

use crate::catalog::Item;
use crate::computer::{Computer, Part, SCOPES, part, parts};
use crate::library::{Maker, SHELF, TOP};
use crate::probe::{Seen, ask, finish};
use crate::shelf::{checksum, devices, trouble};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

pub const THREE_STEPS: [&str; 3] = ["Open Settings (Options > Settings, or Ctrl/Cmd and comma) and choose Plug-Ins.", "Switch on \"Use VST3 Plug-In System Folders\".", "Click Rescan. Common Tone then appears in the browser under Plug-Ins."];
const IN_LIVE: &str = "In Live: Settings > Plug-Ins, switch on the VST3 system folders, then click Rescan.";
const AGAIN: &str = "Install Common Tone again.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Problem,
    Note,
    Ok,
}
#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub level: Level,
    pub part: &'static str,
    pub what: String,
    pub fix: String,
    #[serde(rename = "repair", serialize_with = "label", skip_serializing_if = "Option::is_none")]
    pub repair: Option<Repair>,
}
fn label<S: serde::Serializer>(r: &Option<Repair>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&r.as_ref().map(Repair::label).unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq)]
pub enum Repair {
    /// Put a file or folder of ours in its place.
    Copy { from: PathBuf, to: PathBuf },
    /// Take away a second copy that hides the right one. Never done without asking.
    Delete(PathBuf),
    Devices { from: PathBuf, library: PathBuf },
    Racks { library: PathBuf },
}
impl Repair {
    pub fn label(&self) -> String {
        match self {
            Self::Copy { to, .. } => format!("Put {} in its place", to.file_name().unwrap_or_default().to_string_lossy()),
            Self::Delete(_) => "Delete that copy".into(),
            Self::Devices { .. } => "Install the devices".into(),
            Self::Racks { .. } => "Update the Racks".into(),
        }
    }
    pub fn run(&self, maker: &Maker) -> Result<String, String> {
        match self {
            Self::Copy { from, to } => {
                swap_in(from, to)?;
                Ok(format!("{} is in its place now.", to.display()))
            }
            Self::Delete(p) => {
                delete(p).map_err(|e| refused(p, e))?;
                Ok(format!("Deleted {}.", p.display()))
            }
            Self::Devices { from, library } => {
                let d = devices::SHELF.install(library, &devices::built(from), true)?;
                Ok([vec![format!("{} Max for Live devices are in {}.", d.new + d.updated + d.same, library.display())], d.kept].concat().join(" "))
            }
            Self::Racks { library } => {
                let d = SHELF.install(library, &maker.files(&listed(library))?, true)?;
                Ok([vec![format!("{} Racks are up to date.", d.new + d.updated + d.same)], d.kept].concat().join(" "))
            }
        }
    }
}

/// What the list in the User Library says we put there, as this version knows it.
pub fn listed(library: &Path) -> Vec<Item> {
    let (files, _) = SHELF.read(library);
    crate::catalog::all().into_iter().filter(|i| crate::library::places_of(i).iter().any(|p| files.contains_key(p))).collect()
}

/// Folders that may hold a fresh copy of what is installed: next to this program (the installers
/// and the Linux archive put things there), or the output of a build.
pub fn sources() -> Vec<PathBuf> {
    let Some(me) = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()) else { return vec![] };
    let mut v: Vec<PathBuf> = me.parent().map(Path::to_path_buf).into_iter().collect();
    // Inside "Common Tone Loader.app" the neighbours are three folders further up.
    v.extend(me.ancestors().find(|a| a.extension().is_some_and(|e| e == "app")).and_then(Path::parent).map(Path::to_path_buf));
    if let Some(root) = me.ancestors().find(|a| a.join("Technical/packaging/parts.json").is_file()) {
        v.extend([root.join("Outputs/bundles"), root.join("Outputs")]);
    }
    v
}

pub struct Doctor<'a> {
    pub pc: &'a Computer,
    pub sources: Vec<PathBuf>,
    pub maker: &'a Maker,
    found: Vec<Finding>,
}

impl<'a> Doctor<'a> {
    pub fn new(pc: &'a Computer, sources: Vec<PathBuf>, maker: &'a Maker) -> Self {
        Self { pc, sources, maker, found: vec![] }
    }
    fn say(&mut self, level: Level, part: &'static str, what: impl Into<String>, fix: impl Into<String>) -> &mut Finding {
        self.found.push(Finding { level, part, what: what.into(), fix: fix.into(), repair: None });
        self.found.last_mut().expect("was just added")
    }
    /// Everything, in the order in which it matters.
    pub fn examine(mut self) -> Vec<Finding> {
        let kind = |k: &'static str| self.pc.parts().filter(|p| p.text("kind") == k).collect::<Vec<_>>();
        let (plugins, programs, max) = (kind("plugin"), kind("program"), kind("devices"));
        plugins.into_iter().for_each(|p| self.plugin(p));
        self.same_build();
        programs.into_iter().for_each(|p| self.program(p));
        if !max.is_empty() {
            self.max_devices();
            self.live();
        }
        self.racks();
        self.myself();
        self.found
    }

    // ------------------------------------------------------------------------ plugins

    fn fresh(&self, p: Part) -> Option<PathBuf> {
        self.sources.iter().flat_map(|s| self.pc.copies_in(p, s)).find(|f| self.library(f).is_some())
    }
    /// A repair that puts a fresh copy of `p` where it belongs, if there is one on this computer.
    fn copy(&self, p: Part) -> Option<Repair> {
        if p.0["files"][self.pc.system].as_array().is_some_and(|f| f.iter().any(|f| f.as_str().is_some_and(|f| f.contains('*')))) {
            return None; // Many files, and nothing here says which one is meant.
        }
        let (from, folder) = (self.fresh(p)?, self.pc.home_of(p)?);
        let to = folder.join(from.file_name()?);
        (from != to).then_some(Repair::Copy { from, to })
    }
    fn plugin(&mut self, p: Part) {
        let (id, title) = (p.id(), p.text("title"));
        let (mine, all) = (self.pc.copies(p, "me"), self.pc.copies(p, "everyone"));
        let every: Vec<PathBuf> = mine.iter().chain(&all).cloned().collect();
        let copy = self.copy(p);
        if id == "vst3" && self.pc.system == "windows" {
            self.wrong_vst3_folders(p, &mine, &all);
        }
        if every.is_empty() {
            let place = self.pc.home_of(p).unwrap_or_default();
            if id == "vst3" {
                self.say(Level::Problem, id, format!("The VST3 plugins are not installed. They belong in {}.", place.display()), AGAIN).repair = copy;
            } else {
                self.say(Level::Note, id, format!("{title}: not installed. {}.", p.text("note")), "").repair = copy;
            }
            return;
        }
        let broken: Vec<PathBuf> = every.iter().filter(|f| self.library(f).is_none()).cloned().collect();
        for f in &broken {
            self.say(Level::Problem, id, format!("{} is incomplete: the plugin library for this computer is missing in it.", f.display()), AGAIN).repair = copy.clone();
        }
        // An incomplete copy is no reason to delete the other.
        if let (Some(m), Some(a)) = (mine.first(), all.first().filter(|a| self.library(a).is_some())) {
            self.two_copies(p, m, a);
        } else if broken.is_empty() {
            let many = if every.len() > 1 { format!("{} files", every.len()) } else { name(&every[0]) };
            self.say(Level::Ok, id, format!("{title}: {many} in {}.", every[0].parent().unwrap_or(Path::new("")).display()), "");
        }
        if self.pc.is_this() {
            for f in every.iter().filter(|f| !broken.contains(f)).take(3) {
                self.loads(id, f, copy.clone());
                self.held_back(id, f);
            }
        }
    }
    fn wrong_vst3_folders(&mut self, p: Part, mine: &[PathBuf], all: &[PathBuf]) {
        if let (Some(m), [], Some(to)) = (mine.first(), all, self.pc.folder(p, "everyone")) {
            let repair = self.library(m).map(|_| Repair::Copy { from: m.clone(), to: to.join("CommonTone.vst3") });
            let what = format!("The VST3 plugins are in {}. Live does not look there.", m.parent().unwrap_or(m).display());
            self.say(Level::Problem, "vst3", what, format!("Move CommonTone.vst3 to {}.", to.display())).repair = repair;
        }
        let common = self.pc.path("{CommonProgramFiles}").to_string_lossy().into_owned();
        let old = Path::new(&common.replacen("Program Files", "Program Files (x86)", 1)).join("VST3/CommonTone.vst3");
        if common.contains("Program Files") && old.exists() {
            let what = format!("There is a copy in the folder for old 32-bit plugins: {}.", old.display());
            self.say(Level::Problem, "vst3", what, "Delete that copy.").repair = Some(Repair::Delete(old));
        }
    }
    /// Programs take the person's own copy first and never look at the other.
    fn two_copies(&mut self, p: Part, mine: &Path, all: &Path) {
        let title = p.text("title");
        let (used, hidden, why) = if self.pc.system == "windows" && p.id() == "vst3" {
            (all, mine, "Live uses the first and other programs may use the second")
        } else {
            (mine, all, "Music programs use the first and ignore the second")
        };
        let (used, hidden, m) = (used.display(), hidden.display(), mine.display());
        // Where the installer uses the person's own folder, the other copy is the one too many.
        let own = self.pc.home_of(p) == self.pc.folder(p, "me");
        let other = format!("Remove {} in the way it was installed, for example with your system's program for software.", all.display());
        let f = if self.sum(mine) == self.sum(all) {
            let fix = if own { other } else { format!("Delete {m}, so that the next update is not hidden by it.") };
            self.say(Level::Note, p.id(), format!("{title} are there twice, both the same: {used} and {hidden}."), fix)
        } else {
            let fix = if own { other } else { format!("Delete {m}, then install the version you want again.") };
            self.say(Level::Problem, p.id(), format!("There are two different versions: {used} and {hidden}. {why}."), fix)
        };
        f.repair = (!own).then(|| Repair::Delete(mine.into()));
    }
    /// The file with the program code inside a plugin.
    fn library(&self, f: &Path) -> Option<PathBuf> {
        if f.is_file() {
            return Some(f.into());
        }
        let (folder, ext) = match self.pc.system {
            "windows" => ("x86_64-win".into(), "vst3"),
            "macos" => ("MacOS".into(), ""),
            _ => (format!("{}-linux", std::env::consts::ARCH), "so"),
        };
        let mut v: Vec<PathBuf> = fs::read_dir(f.join("Contents").join(folder)).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file() && (ext.is_empty() || p.extension().is_some_and(|e| e == ext))).collect();
        v.sort();
        v.into_iter().next()
    }
    fn sum(&self, f: &Path) -> Option<String> {
        Some(checksum(&fs::read(self.library(f)?).ok()?))
    }
    fn first(&self, id: &str) -> Option<PathBuf> {
        SCOPES.iter().find_map(|s| self.pc.copies(part(id), s).into_iter().next())
    }
    fn same_build(&mut self) {
        if self.pc.system != "macos"
            && let (Some(a), Some(b)) = (self.first("vst3").and_then(|f| self.sum(&f)), self.first("clap").and_then(|f| self.sum(&f)))
            && a != b
        {
            self.say(Level::Note, "clap", "The CLAP and the VST3 plugins are from different versions.", AGAIN).repair = self.copy(part("clap"));
        }
    }
    fn loads(&mut self, id: &'static str, f: &Path, copy: Option<Repair>) {
        let Some(lib) = self.library(f) else { return };
        let (number, text) = match ask(&lib) {
            Seen::Loads(None) => {
                self.say(Level::Ok, id, format!("This computer can load {}.", name(f)), "");
                return;
            }
            Seen::Loads(Some(missing)) if missing.is_empty() => {
                self.say(Level::Ok, id, format!("This computer can load {}, and all {} plugins are in it.", name(f), ct_registry::all().len()), "");
                return;
            }
            Seen::Loads(Some(missing)) => {
                let some = missing.iter().take(6).copied().collect::<Vec<_>>().join(", ");
                let more = if missing.len() > 6 { " and others" } else { "" };
                self.say(Level::Problem, id, format!("{} is from another version than this program: {some}{more} are not in it. Racks with them would stay silent.", name(f)), AGAIN).repair = copy;
                return;
            }
            Seen::Fails(n, t) => (n, t),
        };
        let (what, fix) = match number {
            4551 => ("Windows' Smart App Control blocks it, because this version is not signed yet".into(), "Leave Smart App Control on. Wait for a signed version, or ask on the project page how far it is.".into()),
            126 => ("something it needs is missing on this computer".into(), format!("{AGAIN} If that does not help, please report it: a plugin must not need anything else.")),
            193 => ("it is for another kind of processor than this program".into(), "If Live shows the plugins, all is well. Otherwise download the version for your computer.".into()),
            5 => ("Windows refuses access to it".into(), "Look in Windows Security > Protection history. Report a false alarm to the project; do not make an exception.".into()),
            _ => (ct_bridge::clean(&text, 300), format!("{AGAIN} If that does not help, please report this message.")),
        };
        self.say(Level::Problem, id, format!("{} cannot be loaded: {what}.", name(f)), fix);
    }
    fn held_back(&mut self, id: &'static str, f: &Path) {
        if self.pc.system != "macos" {
            return;
        }
        let good = |program: &str, args: &[&str]| std::process::Command::new(program).args(args).arg(f).output().is_ok_and(|o| o.status.success());
        if good("xattr", &["-p", "com.apple.quarantine"]) {
            self.say(Level::Problem, id, format!("macOS still treats {} as a download and may keep it from loading.", name(f)), "Install with the .pkg file instead of copying by hand. If macOS stops the package: System Settings > Privacy & Security, near the bottom, Open Anyway.");
        }
        if !good("codesign", &["--verify", "--deep"]) {
            self.say(Level::Problem, id, format!("{} is damaged: its seal does not match its contents.", name(f)), AGAIN);
        }
    }

    // ------------------------------------------------------------------------ programs

    fn program(&mut self, p: Part) {
        let copies: Vec<PathBuf> = SCOPES.iter().flat_map(|s| self.pc.copies(p, s)).collect();
        let (id, title) = (p.id(), p.text("title"));
        let Some(first) = copies.first() else {
            if let ("loader", true, Ok(here)) = (id, self.pc.is_this(), std::env::current_exe()) {
                self.say(Level::Note, id, format!("This loader runs from {}, not from where the installer puts it. That is fine.", here.parent().unwrap_or(&here).display()), "");
                return;
            }
            self.say(Level::Note, id, format!("{title}: not installed. {}.", p.text("note")), "");
            return;
        };
        self.say(Level::Ok, id, format!("{title}: {}.", first.display()), "");
        if id == "agent" && self.pc.is_this() {
            let run = finish(std::process::Command::new(first).arg("--version"), std::time::Duration::from_secs(30));
            let bad = match run {
                Ok(o) if o.status.success() => return,
                Ok(o) => ct_bridge::clean(&String::from_utf8_lossy(&o.stderr), 200),
                Err(e) => e.to_string(),
            };
            self.say(Level::Problem, id, format!("{} does not start: {bad}.", name(first)), AGAIN);
        }
    }

    // ------------------------------------------------------------------------ Max for Live and Live

    fn max_devices(&mut self) {
        const ID: &str = "m4l";
        let (usable, away): (Vec<_>, Vec<_>) = self.pc.libraries().into_iter().partition(|l| l.0.is_dir());
        for (f, how) in away {
            self.say(Level::Note, ID, format!("A User Library is not reachable: {} ({how}).", f.display()), "If it is on another drive, connect the drive and look again.");
        }
        let Some((best, _)) = usable.first().cloned() else {
            self.say(Level::Note, ID, "No Ableton User Library was found, so there is no place for the Max for Live devices.", "In Live: Settings > Library shows where it is. Choose that folder here.");
            return;
        };
        if usable.len() > 1 {
            let all = usable.iter().map(|(f, how)| format!("{} ({how})", f.display())).collect::<Vec<_>>().join("; ");
            self.say(Level::Note, ID, format!("There are several User Libraries: {all}."), "Live's Settings > Library shows which one it uses.");
        }
        let folder = part(ID).0["files"][self.pc.system][0].as_str().unwrap_or_default();
        let installed = self.pc.home_of(part(ID)).map(|f| f.join(folder));
        let from = installed.into_iter().chain(self.sources.iter().flat_map(|s| [s.join(folder), s.join("max_for_live")])).find(|f| !devices::built(f).is_empty());
        let fresh = from.as_deref().map(devices::built).unwrap_or_default();
        let repair = |library: &Path| Some(Repair::Devices { from: from.clone()?, library: library.into() });
        let ours: Vec<&PathBuf> = usable.iter().map(|l| &l.0).filter(|l| !devices::SHELF.read(l).0.is_empty()).collect();
        if ours.is_empty() {
            self.say(Level::Note, ID, format!("The Max for Live devices are not in your User Library, {}.", best.display()), "Install them if you have Live Suite or Max for Live.").repair = repair(&best);
        }
        for l in ours {
            let s = if from.is_some() {
                devices::SHELF.compare(l, &fresh)
            } else {
                let (missing, same) = devices::SHELF.read(l).0.into_keys().partition(|p| !l.join(p).exists());
                crate::shelf::State { missing, same, ..Default::default() }
            };
            if s.missing.is_empty() && s.older.is_empty() {
                self.say(Level::Ok, ID, format!("{} Max for Live devices in {}.", s.same.len() + s.changed.len(), l.display()), "");
            } else {
                let count = [(s.missing.len(), "missing"), (s.older.len(), "from an older version")].iter().filter(|c| c.0 > 0).map(|(n, w)| format!("{n} {w}")).collect::<Vec<_>>().join(" and ");
                self.say(Level::Problem, ID, format!("Max for Live devices in {}: {count}.", l.display()), "Install the Max for Live devices again.").repair = repair(l);
            }
            if !s.changed.is_empty() {
                let names: Vec<&str> = s.changed.iter().filter_map(|p| p.rsplit('/').next()?.strip_suffix(".amxd")).collect();
                self.say(Level::Note, ID, format!("You changed these devices, and updates will keep your versions: {}.", names.join(", ")), "");
            }
        }
    }
    fn live(&mut self) {
        const ID: &str = "live";
        let Some(newest) = self.pc.live_settings().into_iter().next() else {
            self.say(Level::Note, ID, "Ableton Live has not been started on this computer yet, or it is not installed.", "");
            return;
        };
        let live = name(&newest);
        self.say(Level::Ok, ID, format!("{live} has been used on this computer."), "");
        let Some(plugins) = self.first("vst3") else { return };
        let Some(log) = ["Preferences/PluginScanner.txt", "PluginScanner.txt"].iter().map(|f| newest.join(f)).find(|f| f.is_file()) else {
            self.say(Level::Note, ID, format!("{live} has not looked for plugins yet."), IN_LIVE);
            return;
        };
        let time = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
        // A copied file keeps the time of its build, so the time it arrived here counts as well.
        let arrived = self.library(&plugins).and_then(|l| time(&l).max(fs::metadata(&l).and_then(|m| m.created()).ok()));
        if time(&log) < arrived {
            self.say(Level::Note, ID, format!("{live} last looked for plugins before this version was installed."), IN_LIVE);
        } else if fs::read(&log).is_ok_and(|b| String::from_utf8_lossy(&b).to_lowercase().contains("commontone")) {
            self.say(Level::Ok, ID, format!("{live} found Common Tone when it last looked for plugins, as far as its log shows."), "");
        } else {
            self.say(Level::Problem, ID, format!("{live} looked for plugins but its log does not mention Common Tone."), IN_LIVE);
        }
    }

    // ------------------------------------------------------------------------ this program's own things

    fn racks(&mut self) {
        const ID: &str = "racks";
        let Ok(library) = self.pc.library() else { return };
        let (files, _) = SHELF.read(&library);
        if files.is_empty() {
            self.say(Level::Note, ID, "No Racks of Common Tone are in your User Library yet.", "Choose a sound or a kit and click Add to User Library.");
            return;
        }
        let place = library.join(TOP);
        let state = match self.maker.files(&listed(&library)) {
            Ok(f) => SHELF.compare(&library, &f),
            Err(e) => {
                self.say(Level::Problem, ID, format!("The Racks in {} cannot be checked: {e}.", place.display()), "Please report this message.");
                return;
            }
        };
        let racks = files.keys().filter(|f| f.ends_with(".adg")).count();
        if state.missing.is_empty() && state.older.is_empty() {
            self.say(Level::Ok, ID, format!("{racks} Racks in {}.", place.display()), "");
        } else {
            let n = state.missing.len() + state.older.len();
            self.say(Level::Note, ID, format!("Racks in {}: {n} missing or from another version.", place.display()), "Update them. Files that you changed stay.").repair = Some(Repair::Racks { library });
        }
    }
    fn myself(&mut self) {
        let kept = self.pc.path(parts()["kept"][self.pc.system].as_str().unwrap_or_default());
        if kept.is_dir() && !writable(&kept) {
            self.say(Level::Problem, "settings", format!("Common Tone cannot write to its own folder, {}. Presets and settings would be lost.", kept.display()), "Make yourself the owner of that folder.");
        }
        if self.pc.is_this() && administrator() {
            self.say(Level::Problem, "loader", "This program runs as administrator. Windows then does not let you drag anything from it into Live.", "Close it and start it normally.");
        }
    }
}

fn name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
fn writable(folder: &Path) -> bool {
    let f = folder.join(format!(".can-write-{}", std::process::id()));
    let good = fs::write(&f, b"").is_ok();
    let _ = fs::remove_file(f);
    good
}
#[cfg(windows)]
pub fn administrator() -> bool {
    // SAFETY: takes nothing and answers yes or no.
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}
#[cfg(not(windows))]
pub fn administrator() -> bool {
    false
}

fn delete(p: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        Ok(m) if m.is_dir() => fs::remove_dir_all(p),
        Ok(_) => fs::remove_file(p),
    }
}
fn refused(p: &Path, e: std::io::Error) -> String {
    let busy = cfg!(windows) && e.raw_os_error() == Some(32);
    if busy {
        return format!("{} is in use. Close Live and every other program that uses Common Tone, then try again.", p.display());
    }
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        return format!("This program may not write to {}. Close Live, then run the Common Tone installer again: it asks for permission. Do not start this program as administrator.", p.parent().unwrap_or(p).display());
    }
    trouble("change", p, e)
}
fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        return fs::copy(from, to).map(|_| ());
    }
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        copy_all(&e.path(), &to.join(e.file_name()))?;
    }
    Ok(())
}
/// Puts a file or folder in its place in one step, so that a program never sees half of it.
fn swap_in(from: &Path, to: &Path) -> Result<(), String> {
    let (Some(folder), n) = (to.parent(), name(to)) else { return Err("no such place".into()) };
    let (new, old) = (folder.join(format!(".{n}.new")), folder.join(format!(".{n}.old")));
    let work = || -> std::io::Result<()> {
        fs::create_dir_all(folder)?;
        delete(&new)?;
        delete(&old)?;
        copy_all(from, &new)?;
        if to.exists() {
            fs::rename(to, &old)?;
        }
        if let Err(e) = fs::rename(&new, to) {
            let _ = fs::rename(&old, to);
            return Err(e);
        }
        Ok(())
    };
    let r = work().map_err(|e| refused(to, e));
    let _ = delete(&new);
    let _ = delete(&old);
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computer::tests::{Temp, computer, live, temp};
    use crate::rack::Frames;

    fn maker() -> Maker {
        Maker { frames: Frames::built_in(), macros: true }
    }
    /// A pretended VST3 plugin with these contents.
    fn vst3(system: &str, folder: &Path, text: &str) {
        let inner = match system {
            "windows" => "x86_64-win/CommonTone.vst3".to_string(),
            "macos" => "MacOS/CommonTone".into(),
            _ => format!("{}-linux/CommonTone.so", std::env::consts::ARCH),
        };
        let f = folder.join("CommonTone.vst3/Contents").join(inner);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, text).unwrap();
    }
    fn look(c: &Computer, sources: &[&Path]) -> Vec<Finding> {
        Doctor::new(c, sources.iter().map(|p| p.to_path_buf()).collect(), &maker()).examine()
    }
    fn bad(f: &[Finding], part: &str) -> Vec<Finding> {
        f.iter().filter(|f| f.level == Level::Problem && f.part == part).cloned().collect()
    }
    fn place(c: &Computer, id: &str, scope: &str) -> PathBuf {
        c.folder(part(id), scope).unwrap()
    }

    #[test]
    fn nothing_installed_and_repaired_from_a_fresh_copy() {
        for system in ["windows", "macos", "linux"] {
            let t = temp(&format!("doctor-{system}"));
            let c = computer(system, &t.0);
            let f = bad(&look(&c, &[]), "vst3");
            assert!(f.len() == 1 && f[0].repair.is_none(), "{f:?}");
            let fresh = t.0.join("fresh");
            vst3(system, &fresh, "code");
            let f = bad(&look(&c, &[&fresh]), "vst3");
            f[0].repair.as_ref().unwrap().run(&maker()).unwrap();
            assert!(bad(&look(&c, &[&fresh]), "vst3").is_empty());
            assert!(c.home_of(part("vst3")).unwrap().join("CommonTone.vst3").is_dir());
            assert_eq!(fs::read_dir(c.home_of(part("vst3")).unwrap()).unwrap().count(), 1, "no leftovers");
        }
    }

    #[test]
    fn windows_wrong_folder_and_two_copies() {
        let t = temp("doctor-copies");
        let c = computer("windows", &t.0);
        vst3("windows", &place(&c, "vst3", "me"), "one");
        let f = bad(&look(&c, &[]), "vst3");
        assert!(f[0].what.contains("Live does not look there"), "{f:?}");
        f[0].repair.as_ref().unwrap().run(&maker()).unwrap();
        let f = look(&c, &[]);
        assert!(f.iter().any(|f| f.level == Level::Note && f.what.contains("twice, both the same")), "{f:?}");
        vst3("windows", &place(&c, "vst3", "everyone"), "two");
        let f = bad(&look(&c, &[]), "vst3");
        assert!(f[0].what.contains("two different versions"));
        assert_eq!(f[0].repair, Some(Repair::Delete(place(&c, "vst3", "me").join("CommonTone.vst3"))));
        f[0].repair.as_ref().unwrap().run(&maker()).unwrap();
        assert!(bad(&look(&c, &[]), "vst3").is_empty() && place(&c, "vst3", "everyone").join("CommonTone.vst3").exists());
    }

    #[test]
    fn a_whole_copy_is_never_offered_for_deletion_because_of_a_broken_one() {
        let deletes = |f: &[Finding]| f.iter().filter_map(|f| f.repair.clone()).filter(|r| matches!(r, Repair::Delete(_))).count();
        for system in ["windows", "macos", "linux"] {
            let t = temp(&format!("doctor-broken-{system}"));
            let c = computer(system, &t.0);
            let (mine, all) = (place(&c, "vst3", "me"), place(&c, "vst3", "everyone"));
            vst3(system, &mine, "whole");
            fs::create_dir_all(all.join("CommonTone.vst3/Contents")).unwrap();
            let f = look(&c, &[]);
            assert!(bad(&f, "vst3")[0].what.contains("incomplete") && deletes(&f) == 0, "{system}: {f:?}");
            fs::remove_dir_all(mine.join("CommonTone.vst3/Contents")).unwrap();
            vst3(system, &all, "whole");
            fs::create_dir_all(mine.join("CommonTone.vst3/Contents")).unwrap();
            // On Linux the installer uses the person's own folder, so that is the copy to mend.
            assert_eq!(deletes(&look(&c, &[])), (system != "linux") as usize, "{system}");
        }
    }

    #[test]
    fn racks_are_kept_up_to_date() {
        let t = temp("doctor-racks");
        let c = computer("windows", &t.0);
        live(&c, "Live 12.4", &t.0.join("x"), "User Library");
        let library = c.library().unwrap();
        let note = |f: &[Finding]| f.iter().find(|f| f.part == "racks").unwrap().clone();
        assert!(note(&look(&c, &[])).what.starts_with("No Racks"));
        let items = [crate::catalog::find("thud: Club kick").unwrap(), crate::catalog::find("kit: Low end in order").unwrap()];
        maker().install(&library, &items, false).unwrap();
        assert_eq!(note(&look(&c, &[])).level, Level::Ok);
        // As if an older version had written one, and the person had thrown another away.
        let at = library.join("Common Tone/Sounds/Thud/Essentials/Club kick.adg");
        let group = crate::library::places_of(&items[0])[0].clone();
        let at = if at.exists() { at } else { library.join(group) };
        let list = library.join(SHELF.record);
        let old = checksum(&fs::read(&at).unwrap());
        fs::write(&at, "old").unwrap();
        fs::write(&list, fs::read_to_string(&list).unwrap().replace(&old, &checksum(b"old"))).unwrap();
        fs::remove_file(library.join("Common Tone/Kits/Low end in order/Read me.txt")).unwrap();
        let f = note(&look(&c, &[]));
        assert!(f.what.contains(": 2 missing or from another version"), "{}", f.what);
        f.repair.unwrap().run(&maker()).unwrap();
        assert_eq!(note(&look(&c, &[])).level, Level::Ok);
        assert_eq!(SHELF.remove(&library).unwrap().1, Vec::<String>::new());
        assert!(!library.join(TOP).exists());
    }

    #[test]
    fn no_rights_gives_a_way_out() {
        let e = refused(Path::new("/a/b"), std::io::ErrorKind::PermissionDenied.into());
        assert!(e.contains("run the Common Tone installer again") && e.contains("Do not start this program as administrator"));
    }

    /// The same pretended computers for `packaging/doctor.py`: the same problems in the same parts.
    #[test]
    fn agrees_with_install_py() {
        let packaging = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging");
        let code = "import sys,json,pathlib\nsys.path.insert(0,sys.argv[1])\nfrom parts import Computer\nfrom doctor import Doctor\nn=json.loads(sys.argv[3])\nf=Doctor(Computer(sys.argv[2],n,sys.argv[4]),pathlib.Path(sys.argv[5])).examine()\nprint(json.dumps([[x['level'],x['part'],x['what']] for x in f]))";
        type Make = fn(&Computer, &Temp);
        let cases: [(&str, Make); 8] = [
            ("nothing", |_, _| ()),
            ("installed", |c, _| vst3(c.system, &c.home_of(part("vst3")).unwrap(), "a")),
            ("twice", |c, _| {
                vst3(c.system, &place(c, "vst3", "me"), "a");
                vst3(c.system, &place(c, "vst3", "everyone"), "b");
            }),
            ("twice, one broken", |c, _| {
                vst3(c.system, &place(c, "vst3", "me"), "a");
                fs::create_dir_all(place(c, "vst3", "everyone").join("CommonTone.vst3/Contents")).unwrap();
            }),
            ("twice, the other broken", |c, _| {
                vst3(c.system, &place(c, "vst3", "everyone"), "a");
                fs::create_dir_all(place(c, "vst3", "me").join("CommonTone.vst3/Contents")).unwrap();
            }),
            ("mine only", |c, _| vst3(c.system, &place(c, "vst3", "me"), "a")),
            ("empty bundle", |c, _| fs::create_dir_all(c.home_of(part("vst3")).unwrap().join("CommonTone.vst3/Contents")).unwrap()),
            ("live and devices", |c, t| {
                vst3(c.system, &c.home_of(part("vst3")).unwrap(), "a");
                if c.system != "linux" {
                    live(c, "Live 12.4", &t.0.join("x"), "User Library");
                    let log = c.live_settings()[0].join("PluginScanner.txt");
                    fs::write(&log, "nothing of ours").unwrap();
                    devices::SHELF.install(&c.library().unwrap(), &devices::built(&t.0.join("fresh/Max for Live")), true).unwrap();
                    fs::write(t.0.join("fresh/Max for Live/Instruments/Ebb.amxd"), "newer").unwrap();
                }
            }),
        ];
        for system in ["windows", "macos", "linux"] {
            for (k, (what, make)) in cases.iter().enumerate() {
                let t = temp(&format!("same-{system}-{k}"));
                let c = computer(system, &t.0);
                fs::create_dir_all(t.0.join("fresh/Max for Live/Instruments")).unwrap();
                fs::write(t.0.join("fresh/Max for Live/Instruments/Ebb.amxd"), "old").unwrap();
                make(&c, &t);
                let run = std::process::Command::new("python3").args(["-c", code]).arg(&packaging).arg(system).arg(c.names_json()).arg(t.0.join("root")).arg(t.0.join("fresh/Max for Live")).output();
                let Ok(o) = run else { return println!("SKIPPED: no python3") };
                assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
                let theirs: Vec<[String; 3]> = serde_json::from_slice(&o.stdout).unwrap();
                let theirs: Vec<(String, String)> = theirs.into_iter().map(|[l, p, _]| (l, p)).collect();
                let ours: Vec<(String, String)> =
                    look(&c, &[&t.0.join("fresh")]).into_iter().filter(|f| f.part != "racks").map(|f| (format!("{:?}", f.level).to_lowercase(), f.part.to_string())).collect();
                assert_eq!(ours, theirs, "{system}, {what}");
            }
        }
    }
}
