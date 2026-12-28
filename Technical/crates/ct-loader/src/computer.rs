//! Where things are on this computer: the plugins, Live's settings, and the person's User Library.
//! The folders themselves come from `packaging/parts.json`, the same file the installers read; the
//! rules are those of `packaging/parts.py`, and a test compares the two.

use crate::xml::Node;
use serde_json::Value;
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub fn parts() -> &'static Value {
    static P: OnceLock<Value> = OnceLock::new();
    P.get_or_init(|| serde_json::from_str(include_str!("../../../packaging/parts.json")).expect("parts.json is checked by a test"))
}
pub const SYSTEM: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "macos"
} else {
    "linux"
};

/// This computer or, in tests, a pretended one.
#[derive(Clone)]
pub struct Computer {
    pub system: &'static str,
    named: Vec<(&'static str, PathBuf)>,
    /// Fixed folders such as /Library are looked for below this one.
    root: Option<PathBuf>,
    /// The User Library that the person chose in this program.
    pub chosen: Option<PathBuf>,
}

/// One of the things that can be installed.
#[derive(Clone, Copy)]
pub struct Part(pub &'static Value);
impl Part {
    pub fn text(&self, key: &str) -> &'static str {
        self.0[key].as_str().unwrap_or_default()
    }
    pub fn id(&self) -> &'static str {
        self.text("id")
    }
}
pub fn part(id: &str) -> Part {
    Part(parts()["parts"].as_array().into_iter().flatten().find(|p| p["id"] == id).unwrap_or(&Value::Null))
}

pub const SCOPES: [&str; 2] = ["me", "everyone"];

impl Computer {
    pub fn this() -> Self {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(std::env::temp_dir);
        let named = if cfg!(windows) {
            vec![
                ("Documents", documents().unwrap_or_else(|| home.join("Documents"))),
                ("AppData", var("APPDATA").unwrap_or_else(|| home.join("AppData/Roaming"))),
                ("LocalAppData", var("LOCALAPPDATA").unwrap_or_else(|| home.join("AppData/Local"))),
                ("ProgramFiles", var("ProgramW6432").or(var("ProgramFiles")).unwrap_or("C:/Program Files".into())),
                ("CommonProgramFiles", var("CommonProgramW6432").or(var("CommonProgramFiles")).unwrap_or("C:/Program Files/Common Files".into())),
                ("Home", home),
            ]
        } else {
            vec![("Home", home)]
        };
        Self { system: SYSTEM, named, root: None, chosen: None }
    }
    pub fn pretend(system: &'static str, named: Vec<(&'static str, PathBuf)>, root: PathBuf) -> Self {
        Self { system, named, root: Some(root), chosen: None }
    }
    #[cfg(test)]
    pub fn names_json(&self) -> String {
        Value::from(self.named.iter().map(|(k, v)| (k.to_string(), v.to_string_lossy().into())).collect::<serde_json::Map<String, Value>>()).to_string()
    }
    pub fn is_this(&self) -> bool {
        self.root.is_none() && self.system == SYSTEM
    }

    /// Fills in {Home} and the like.
    pub fn path(&self, text: &str) -> PathBuf {
        let mut full = text.to_string();
        for (k, v) in &self.named {
            full = full.replace(&format!("{{{k}}}"), &v.to_string_lossy());
        }
        let p = match &self.root {
            Some(r) if text.starts_with('/') => r.join(full.trim_start_matches('/')),
            _ => PathBuf::from(full),
        };
        // On Windows this also turns every / into \.
        p.components().collect()
    }
    /// The parts that exist on this system.
    pub fn parts(&self) -> impl Iterator<Item = Part> {
        parts()["parts"].as_array().into_iter().flatten().filter(|p| p["files"].get(self.system).is_some()).map(Part)
    }
    /// Whom an installer puts this part in for.
    pub fn scope(&self, p: Part) -> &'static str {
        p.0["always"][self.system].as_str().or(parts()["used"]["installer"][self.system].as_str()).unwrap_or("me")
    }
    pub fn folder(&self, p: Part, scope: &str) -> Option<PathBuf> {
        p.0["folders"][self.system][scope].as_str().map(|t| self.path(t))
    }
    /// Where the part belongs.
    pub fn home_of(&self, p: Part) -> Option<PathBuf> {
        self.folder(p, self.scope(p))
    }
    /// What is there of a part in one of its folders.
    pub fn copies(&self, p: Part, scope: &str) -> Vec<PathBuf> {
        self.folder(p, scope).map_or(vec![], |f| self.copies_in(p, &f))
    }
    pub fn copies_in(&self, p: Part, folder: &Path) -> Vec<PathBuf> {
        let patterns: Vec<&str> = p.0["files"][self.system].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let place = |name: &str| {
            patterns.iter().position(|p| match p.split_once('*') {
                Some((a, b)) => name.len() >= a.len() + b.len() && name.starts_with(a) && name.ends_with(b),
                None => *p == name || self.system == "windows" && p.eq_ignore_ascii_case(name),
            })
        };
        let mut v: Vec<(usize, PathBuf)> = std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| Some((place(e.file_name().to_str()?)?, e.path()))).filter(|(_, p)| ours(p)).collect();
        // In the order of parts.json: the first file of a program is the one that can be started.
        v.sort();
        v.into_iter().map(|(_, p)| p).collect()
    }

    // ------------------------------------------------------------------------ Ableton Live

    /// Live's settings folders, newest version first.
    pub fn live_settings(&self) -> Vec<PathBuf> {
        let Some(top) = parts()["live"]["settings"][self.system].as_str().map(|t| self.path(t)) else { return vec![] };
        let mut v: Vec<(Vec<u32>, PathBuf)> =
            std::fs::read_dir(top).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).filter_map(|e| Some((live_version(e.file_name().to_str()?)?, e.path()))).collect();
        v.sort_by_key(|x| Reverse(x.0.clone()));
        v.into_iter().map(|x| x.1).collect()
    }
    /// Every place that could be the User Library, best first, and how it was found. One may be
    /// missing, for instance on a drive that is not connected. Never make it anew.
    pub fn libraries(&self) -> Vec<(PathBuf, String)> {
        let mut found: Vec<(PathBuf, String)> = vec![];
        let mut add = |p: PathBuf, how: String| {
            if !found.iter().any(|f| f.0 == p) {
                found.push((p, how));
            }
        };
        if let Some(p) = &self.chosen {
            add(p.clone(), "you chose it here".into());
        }
        for s in self.live_settings() {
            let name = s.file_name().unwrap_or_default().to_string_lossy().into_owned();
            for cfg in ["Preferences/Library.cfg", "Library.cfg"] {
                if let Some(p) = library_in(&s.join(cfg)) {
                    add(p, format!("{name} uses it"));
                }
            }
        }
        if let Some(p) = parts()["live"]["library"][self.system].as_str().map(|t| self.path(t)).filter(|p| p.is_dir()) {
            add(p, "the usual place".into());
        }
        found
    }
    /// The User Library to write to.
    pub fn library(&self) -> Result<PathBuf, String> {
        let all = self.libraries();
        if let Some((p, _)) = all.iter().find(|l| l.0.is_dir()) {
            // The person's choice counts. Writing somewhere else in silence would be worse than stopping.
            if self.chosen.as_ref().is_none_or(|c| c == p) {
                return Ok(p.clone());
            }
        }
        Err(match all.first() {
            Some((p, how)) => format!("Your User Library is not reachable now: {} ({how}). If it is on another drive, connect it.", p.display()),
            None => "No Ableton User Library was found. In Live, Settings > Library shows where it is; choose that folder under Set up.".into(),
        })
    }
}

/// A macOS bundle with a name like ours can still be someone else's. Its identifier tells.
fn ours(p: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(p.join("Contents/Info.plist")) else { return true };
    let Some(id) = text.split("<key>CFBundleIdentifier</key>").nth(1).and_then(|t| t.split("<string>").nth(1)).and_then(|t| t.split("</string>").next()) else { return true };
    parts()["identifiers"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|k| id.trim().starts_with(k))
}

/// "Live 12.4.16" as numbers, so that it sorts after 12.4.9. A beta comes before its release.
pub fn live_version(name: &str) -> Option<Vec<u32>> {
    let rest = name.strip_prefix("Live ")?;
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    let mut v: Vec<u32> = rest[..end].trim_end_matches('.').split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    v.resize(4, 0);
    let beta = rest[end..].trim_start().strip_prefix('b').map(|b| b.chars().take_while(char::is_ascii_digit).collect::<String>());
    v.push(beta.and_then(|b| b.parse().ok()).unwrap_or(u32::MAX));
    Some(v)
}
/// The User Library named in one Library.cfg: ProjectPath joined with ProjectName.
fn library_in(cfg: &Path) -> Option<PathBuf> {
    fn deep<'a>(n: &'a Node, name: &str) -> Option<&'a Node> {
        n.kids.iter().find_map(|k| if k.name == name { Some(k) } else { deep(k, name) })
    }
    if std::fs::metadata(cfg).ok()?.len() > 32 << 20 {
        return None;
    }
    let root = Node::read(std::fs::read_to_string(cfg).ok()?.trim_start_matches('\u{feff}')).ok()?;
    let project = deep(&root, "UserLibrary")?.at("LibraryProject")?;
    let (place, name) = (project.value("ProjectPath")?, project.value("ProjectName")?);
    (!place.is_empty() && !name.is_empty()).then(|| Path::new(place).join(name).components().collect())
}

/// Asks Windows, because OneDrive and people can move the Documents folder.
#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath}};
    let mut p: *mut u16 = std::ptr::null_mut();
    // SAFETY: Windows fills `p` with a text that ends in zero, or leaves it null; either is ours to free.
    unsafe {
        let ok = SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &mut p) >= 0 && !p.is_null();
        let text = ok.then(|| {
            let n = (0..32_768).take_while(|i| *p.add(*i) != 0).count();
            std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n)).into()
        });
        CoTaskMemFree(p.cast());
        text
    }
}
#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    None
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::fs;

    pub struct Temp(pub PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    pub fn temp(name: &str) -> Temp {
        let p = std::env::temp_dir().join(format!("ct-loader-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Temp(p)
    }
    /// An empty pretended computer.
    pub fn computer(system: &'static str, t: &Path) -> Computer {
        let names: &[(&str, &str)] = if system == "windows" {
            &[("Home", "u"), ("Documents", "u/OneDrive/Documents"), ("AppData", "u/AppData/Roaming"), ("LocalAppData", "u/AppData/Local"), ("ProgramFiles", "Program Files"), ("CommonProgramFiles", "Program Files/Common Files")]
        } else {
            &[("Home", "u")]
        };
        Computer::pretend(system, names.iter().map(|(k, v)| (*k, t.join(v))).collect(), t.join("root"))
    }
    /// Live's settings with a User Library, which is made as well.
    pub fn live(c: &Computer, version: &str, folder: &Path, name: &str) {
        let s = c.path(parts()["live"]["settings"][c.system].as_str().unwrap()).join(version).join(if c.system == "windows" { "Preferences" } else { "" });
        fs::create_dir_all(&s).unwrap();
        fs::create_dir_all(folder.join(name)).unwrap();
        let text = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Ableton MajorVersion=\"5\"><ContentLibrary><UserLibrary><LibraryProject Id=\"0\"><ProjectName Value=\"{name}\" /><ProjectPath Value=\"{}\" /></LibraryProject></UserLibrary></ContentLibrary></Ableton>",
            folder.display()
        );
        fs::write(s.join("Library.cfg"), text).unwrap();
    }

    #[test]
    fn versions_sort_like_people_expect() {
        let mut v = ["Live 12.4.9", "Live 12.4.16", "Live 12.4.16b5", "Live 11.3", "Live 13.0b2"].map(|n| (live_version(n).unwrap(), n));
        v.sort();
        assert_eq!(v.map(|x| x.1), ["Live 11.3", "Live 12.4.9", "Live 12.4.16b5", "Live 12.4.16", "Live 13.0b2"]);
        assert!(["Live Reports", "Live", "Push"].iter().all(|n| live_version(n).is_none()));
    }

    #[test]
    fn the_newest_live_says_where_the_library_is() {
        for system in ["windows", "macos"] {
            let t = temp(&format!("libs-{system}"));
            let mut c = computer(system, &t.0);
            assert!(c.library().unwrap_err().contains("No Ableton User Library"));
            live(&c, "Live 12.4.9", &t.0.join("old"), "User Library");
            live(&c, "Live 12.4.16", &t.0.join("new"), "Meine Bibliothek");
            assert_eq!(c.library().unwrap(), t.0.join("new/Meine Bibliothek"));
            // A drive that is not connected: the next best is used, and nothing is made.
            fs::remove_dir_all(t.0.join("new")).unwrap();
            assert_eq!(c.library().unwrap(), t.0.join("old/User Library"));
            assert_eq!(c.libraries().len(), 2);
            c.chosen = Some(t.0.join("gone"));
            assert!(c.library().unwrap_err().contains("not reachable"));
            assert!(!t.0.join("gone").exists());
        }
    }

    /// The same questions to `packaging/parts.py`. Without Python 3 only our half is checked.
    #[test]
    fn agrees_with_the_installers() {
        let t = temp("agree");
        let script = "import sys,json,pathlib\nsys.path.insert(0,sys.argv[1])\nfrom parts import Computer\nout={}\nfor s in ('windows','macos','linux'):\n c=Computer(s,json.loads(sys.argv[2])[s],sys.argv[3])\n out[s]=[[p['id'],c.scope(p,'installer'),*(str(c.folder(p,x)) for x in ('me','everyone'))] for p in c.parts()]+[[str(l) for l,_ in c.libraries()]]\nprint(json.dumps(out))";
        let mut named = serde_json::Map::new();
        let mut ours = serde_json::Map::new();
        for system in ["windows", "macos", "linux"] {
            let c = computer(system, &t.0.join(system));
            if system != "linux" {
                live(&c, "Live 12.4.9", &t.0.join(system).join("a"), "User Library");
                live(&c, "Live 12.4.16b3", &t.0.join(system).join("b"), "User Library");
            }
            named.insert(system.into(), serde_json::from_str(&c.names_json()).unwrap());
            // One root for all three, as handed to Python.
            let c = Computer { root: Some(t.0.join("root")), ..c };
            let show = |p: Option<PathBuf>| p.map_or("None".into(), |p| p.to_string_lossy().into_owned());
            let mut rows: Vec<Value> = c.parts().map(|p| serde_json::json!([p.id(), c.scope(p), show(c.folder(p, "me")), show(c.folder(p, "everyone"))])).collect();
            rows.push(c.libraries().iter().map(|l| l.0.to_string_lossy().into_owned()).collect());
            ours.insert(system.into(), rows.into());
        }
        let packaging = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging");
        let run = std::process::Command::new("python3").args(["-c", script]).arg(&packaging).arg(Value::from(named).to_string()).arg(t.0.join("root")).output();
        let Ok(o) = run.map_err(|e| println!("SKIPPED: no python3 ({e})")) else { return };
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        assert_eq!(serde_json::from_slice::<Value>(&o.stdout).unwrap(), Value::from(ours));
    }

    #[test]
    fn someone_elses_bundle_is_not_ours() {
        let t = temp("ours");
        let c = computer("macos", &t.0);
        let f = c.folder(part("vst3"), "me").unwrap().join("CommonTone.vst3/Contents");
        fs::create_dir_all(&f).unwrap();
        let plist = |id: &str| fs::write(f.join("Info.plist"), format!("<plist><dict><key>CFBundleIdentifier</key>\n<string>{id}</string></dict></plist>")).unwrap();
        plist("com.other.commontone");
        assert!(c.copies(part("vst3"), "me").is_empty());
        plist("org.common-tone.vst3");
        assert_eq!(c.copies(part("vst3"), "me").len(), 1);
    }
}
