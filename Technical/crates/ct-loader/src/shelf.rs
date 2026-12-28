//! Files of ours in the person's User Library.
//!
//! The library belongs to the person, so everything we put there is written down with a checksum in
//! a small text file. Updating and removing go by that list only, in the way of
//! `packaging/devices.py`:
//!
//! * A file that is as we left it may be replaced or deleted.
//! * A file that the person changed, or that was there before, is theirs. An update renames it to
//!   "Name (my version)" and puts the new one in its place. Removing leaves it alone.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// One kind of files, with its own list.
pub struct Shelf {
    /// The list, seen from the User Library.
    pub record: &'static str,
    /// Its first line, for people who find it.
    pub head: &'static str,
    /// Whether a line names a file that we could have written. Anyone can edit the list, so it must
    /// not be able to point anywhere else.
    pub ours: fn(&str) -> bool,
}
const MADE: &str = "# made: ";

/// What to put where: place in the library, with `/`, and contents.
pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Default, Debug, PartialEq)]
pub struct Done {
    pub new: usize,
    pub updated: usize,
    pub same: usize,
    /// Sentences about files that the person had changed.
    pub kept: Vec<String>,
}
#[derive(Default, Debug, PartialEq)]
pub struct State {
    pub same: Vec<String>,
    /// From another version of Common Tone, and unchanged since.
    pub older: Vec<String>,
    pub changed: Vec<String>,
    pub missing: Vec<String>,
}

/// A place in the library as a path of this system, with its own separators. Explorer and dragging
/// do not understand mixed ones.
pub fn inside(library: &Path, place: &str) -> PathBuf {
    place.split('/').fold(library.into(), |p, step| p.join(step))
}
pub fn checksum(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}
fn sum_of(p: &Path) -> Result<Option<String>, String> {
    match fs::read(p) {
        Ok(b) => Ok(Some(checksum(&b))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(trouble("read", p, e)),
    }
}
pub fn trouble(what: &str, p: &Path, e: std::io::Error) -> String {
    let e = match e.kind() {
        std::io::ErrorKind::PermissionDenied => "you may not change that folder, or the file is open in another program".into(),
        std::io::ErrorKind::StorageFull => "the disk is full".into(),
        _ => e.to_string(),
    };
    format!("cannot {what} {}: {e}", p.display())
}
/// Writes next to the place first, so that Live never sees half a file.
pub fn put(p: &Path, b: &[u8]) -> Result<(), String> {
    let mut new = p.as_os_str().to_owned();
    new.push(".new");
    let new = PathBuf::from(new);
    fs::write(&new, b).and_then(|_| fs::rename(&new, p)).map_err(|e| {
        let _ = fs::remove_file(&new);
        trouble("write", p, e)
    })
}
fn spare(p: &Path) -> Option<PathBuf> {
    let (stem, ext) = (p.file_stem()?.to_str()?, p.extension()?.to_str()?);
    (1..1000).map(|n| p.with_file_name(format!("{stem} (my version{}).{ext}", if n == 1 { String::new() } else { format!(" {n}") }))).find(|p| !p.exists())
}

impl Shelf {
    /// The list, as place and checksum, and the folders that did not exist before us.
    pub fn read(&self, library: &Path) -> (BTreeMap<String, String>, Vec<String>) {
        let text = fs::read_to_string(library.join(self.record)).unwrap_or_default();
        let (mut files, mut made) = (BTreeMap::new(), vec![]);
        for l in text.trim_start_matches('\u{feff}').lines() {
            if let Some(f) = l.strip_prefix(MADE) {
                if !f.split('/').any(|s| matches!(s, "" | "." | "..")) && !f.contains([':', '\\']) {
                    made.push(f.to_string());
                }
            } else if let (Some(sum), Some("  "), Some(place)) = (l.get(..64), l.get(64..66), l.get(66..))
                && sum.bytes().all(|b| b.is_ascii_hexdigit())
                && !place.split('/').any(|s| matches!(s, "" | "." | ".."))
                && !place.contains([':', '\\'])
                && (self.ours)(place)
            {
                files.insert(place.to_string(), sum.to_lowercase());
            }
        }
        (files, made)
    }
    fn write(&self, library: &Path, files: &BTreeMap<String, String>, made: &[String]) -> Result<(), String> {
        let mut t = format!("{}\n", self.head);
        made.iter().for_each(|m| t.push_str(&format!("{MADE}{m}\n")));
        files.iter().for_each(|(p, s)| t.push_str(&format!("{s}  {p}\n")));
        put(&library.join(self.record), t.as_bytes())
    }

    /// Puts files into the library. With `all`, these are all there should be, and those of an
    /// older version that are no longer among them go away.
    pub fn install(&self, library: &Path, new: &Files, all: bool) -> Result<Done, String> {
        if !library.is_dir() {
            return Err(format!("there is no folder {}", library.display()));
        }
        let (old, mut made) = self.read(library);
        let mut files = old.clone();
        let mut done = Done::default();
        let mut work = || -> Result<(), String> {
            for (place, bytes) in new {
                debug_assert!((self.ours)(place), "{place}");
                let (at, sum) = (inside(library, place), checksum(bytes));
                let now = sum_of(&at)?;
                match &now {
                    Some(n) if *n == sum => {
                        done.same += 1;
                        files.insert(place.clone(), sum);
                        continue;
                    }
                    Some(n) if old.get(place) != Some(n) => {
                        let other = spare(&at).ok_or("too many versions of one file")?;
                        fs::rename(&at, &other).map_err(|e| trouble("rename", &at, e))?;
                        done.kept.push(format!("You had changed {}. Your version is now called {}, in the same folder.", name(&at), name(&other)));
                        done.new += 1;
                    }
                    Some(_) => done.updated += 1,
                    None => done.new += 1,
                }
                let folders: Vec<&str> = place.split('/').collect();
                for n in 1..folders.len() {
                    let step = folders[..n].join("/");
                    if !inside(library, &step).exists() {
                        fs::create_dir(inside(library, &step)).map_err(|e| trouble("make", &inside(library, &step), e))?;
                        made.push(step);
                    }
                }
                put(&at, bytes)?;
                files.insert(place.clone(), sum);
            }
            if all {
                for (place, was) in old.iter().filter(|(p, _)| !new.contains_key(*p)) {
                    done.kept.extend(self.forget(library, place, was)?);
                    files.remove(place);
                }
            }
            Ok(())
        };
        let result = work();
        // Whatever happened, the list must say what is there now.
        if !files.is_empty() || library.join(self.record).exists() {
            self.write(library, &files, &made)?;
        }
        result.map(|_| done)
    }
    /// Deletes one file of ours unless the person changed it. Says so if they did.
    fn forget(&self, library: &Path, place: &str, was: &str) -> Result<Option<String>, String> {
        let at = inside(library, place);
        match sum_of(&at)? {
            None => Ok(None),
            Some(now) if now != was => Ok(Some(format!("You had changed {}, so it stays: {}", name(&at), at.display()))),
            Some(_) => fs::remove_file(&at).map(|_| None).map_err(|e| trouble("delete", &at, e)),
        }
    }
    /// Takes away what the list names: how many files went, and sentences about what stays.
    pub fn remove(&self, library: &Path) -> Result<(usize, Vec<String>), String> {
        let (files, mut made) = self.read(library);
        let (mut gone, mut kept) = (0, vec![]);
        for (place, was) in &files {
            match self.forget(library, place, was)? {
                Some(k) => kept.push(k),
                None => gone += 1,
            }
        }
        let record = library.join(self.record);
        if record.exists() {
            fs::remove_file(&record).map_err(|e| trouble("delete", &record, e))?;
        }
        // Folders with our name are ours, whoever made them.
        for place in files.keys() {
            let steps: Vec<&str> = place.split('/').collect();
            let first = steps.iter().position(|s| *s == "Common Tone").unwrap_or(steps.len());
            made.extend((first + 1..steps.len()).map(|n| steps[..n].join("/")));
        }
        // The deepest first. A folder that still holds something refuses, which is right.
        made.sort_by_key(|m| std::cmp::Reverse(m.matches('/').count()));
        made.iter().for_each(|m| _ = fs::remove_dir(inside(library, m)));
        Ok((gone, kept))
    }
    /// How the library compares with these files.
    pub fn compare(&self, library: &Path, files: &Files) -> State {
        let (old, _) = self.read(library);
        let mut s = State::default();
        for (place, bytes) in files {
            let now = sum_of(&inside(library, place)).ok().flatten();
            let list = match now {
                None => &mut s.missing,
                Some(n) if n == checksum(bytes) => &mut s.same,
                Some(n) if old.get(place) == Some(&n) => &mut s.older,
                Some(_) => &mut s.changed,
            };
            list.push(place.clone());
        }
        s
    }
}
fn name(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The Max for Live devices, with the installers' list and rules.
pub mod devices {
    use super::*;
    use crate::computer::parts;

    fn kinds() -> impl Iterator<Item = (&'static str, &'static str)> {
        parts()["devices"]["kinds"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.as_str(), v.as_str()?)))
    }
    fn sub() -> &'static str {
        parts()["devices"]["subfolder"].as_str().unwrap_or_default()
    }
    fn ours(place: &str) -> bool {
        place.rsplit_once('/').is_some_and(|(folder, name)| {
            name.ends_with(".amxd") && !name.contains(['*', '?', '"', '<', '>', '|']) && kinds().any(|(_, k)| folder == format!("{k}/{}", sub()))
        })
    }
    pub const SHELF: Shelf = Shelf { record: "Common Tone files.txt", head: "# Common Tone put these Max for Live devices here. It needs this list to update and remove them.", ours };

    /// The devices that an installer or a build left on this computer, one folder per kind.
    pub fn built(folder: &Path) -> Files {
        let mut out = Files::new();
        for (kind, place) in kinds() {
            for e in fs::read_dir(folder.join(kind)).into_iter().flatten().flatten() {
                if let (Some(n), Ok(b)) = (e.file_name().to_str().filter(|n| n.ends_with(".amxd")), fs::read(e.path())) {
                    out.insert(format!("{place}/{}/{n}", sub()), b);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computer::tests::temp;

    const S: Shelf = Shelf { record: "Common Tone/List.txt", head: "# test", ours: |p| p.starts_with("Common Tone/") && p.ends_with(".adg") };
    fn files(v: &[(&str, &str)]) -> Files {
        v.iter().map(|(a, b)| (format!("Common Tone/{a}.adg"), b.as_bytes().to_vec())).collect()
    }

    #[test]
    fn updates_ours_and_keeps_theirs() {
        let t = temp("shelf");
        let at = |n: &str| t.0.join(format!("Common Tone/{n}.adg"));
        let d = S.install(&t.0, &files(&[("a/x", "1"), ("a/y", "1"), ("b/z", "1")]), true).unwrap();
        assert_eq!((d.new, d.updated, d.same), (3, 0, 0));
        fs::write(at("a/y"), "mine").unwrap();
        let next = files(&[("a/x", "2"), ("a/y", "2")]);
        assert_eq!(S.compare(&t.0, &next), State { older: vec!["Common Tone/a/x.adg".into()], changed: vec!["Common Tone/a/y.adg".into()], ..Default::default() });
        // One more, without touching the rest.
        let d = S.install(&t.0, &files(&[("c", "1")]), false).unwrap();
        assert!(d.new == 1 && at("b/z").exists());
        let d = S.install(&t.0, &next, true).unwrap();
        assert_eq!((d.new, d.updated, d.same, d.kept.len()), (1, 1, 0, 1));
        assert_eq!(fs::read_to_string(at("a/y (my version)")).unwrap(), "mine");
        assert_eq!(fs::read_to_string(at("a/y")).unwrap(), "2");
        assert!(!at("b/z").exists() && !at("c").exists());
        assert_eq!(S.install(&t.0, &next, true).unwrap().same, 2);

        fs::write(at("a/x"), "mine too").unwrap();
        let (gone, kept) = S.remove(&t.0).unwrap();
        assert_eq!((gone, kept.len()), (1, 1));
        assert!(at("a/x").exists() && at("a/y (my version)").exists() && !at("a/y").exists());
        assert!(!t.0.join(S.record).exists() && !t.0.join("Common Tone/b").exists());
    }

    #[test]
    fn leaves_nothing_behind() {
        let t = temp("shelf-clean");
        S.install(&t.0, &files(&[("a/b/c", "1")]), true).unwrap();
        S.remove(&t.0).unwrap();
        assert_eq!(fs::read_dir(&t.0).unwrap().count(), 0);
        assert!(S.install(&t.0.join("not there"), &files(&[("a", "1")]), true).is_err());
    }

    #[test]
    fn a_changed_list_cannot_reach_other_files() {
        let t = temp("shelf-list");
        fs::create_dir_all(t.0.join("lib/Common Tone")).unwrap();
        fs::write(t.0.join("secret.adg"), "x").unwrap();
        let sum = checksum(b"x");
        let bad = ["../secret.adg", "Common Tone/../../secret.adg", "/etc/x.adg", "C:\\x.adg", "Common Tone/x.txt", "Common Tone//x.adg"];
        let text: String = bad.iter().map(|b| format!("{sum}  {b}\n")).chain([format!("{MADE}..\n"), "ä".repeat(40)]).collect();
        fs::write(t.0.join("lib").join(S.record), text).unwrap();
        assert_eq!(S.read(&t.0.join("lib")), (BTreeMap::new(), vec![]));
        S.remove(&t.0.join("lib")).unwrap();
        assert!(t.0.join("secret.adg").exists());
    }

    /// Both programs keep the same list, so each must understand what the other wrote.
    #[test]
    fn shares_the_devices_with_the_installers() {
        let t = temp("shelf-devices");
        let src = t.0.join("Max for Live");
        for (k, n) in [("Instruments", "Ebb"), ("MIDI Generators", "Dice"), ("MIDI Effects", "Fold")] {
            fs::create_dir_all(src.join(k)).unwrap();
            fs::write(src.join(k).join(format!("{n}.amxd")), n).unwrap();
        }
        let files = devices::built(&src);
        assert_eq!(files.len(), 3);
        assert_eq!(devices::SHELF.record, crate::computer::parts()["devices"]["record"]);
        let packaging = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging");
        let python = |what: &str, library: &Path| {
            let code = format!("import sys,json,pathlib\nsys.path.insert(0,sys.argv[1])\nimport devices as d\nl,s=map(pathlib.Path,sys.argv[2:])\n{what}");
            let o = std::process::Command::new("python3").args(["-c", &code]).arg(&packaging).arg(library).arg(&src).output().ok()?;
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            Some(String::from_utf8(o.stdout).unwrap().trim().to_string())
        };
        let (a, b) = (t.0.join("a"), t.0.join("b"));
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        assert_eq!(devices::SHELF.install(&a, &files, true).unwrap().new, 3);
        let Some(seen) = python("print({k:len(v) for k,v in d.compare(l,d.built(s)).items()}, d.remove(l), len(list(l.rglob('*'))))", &a) else {
            return println!("SKIPPED: no python3");
        };
        assert_eq!(seen, "{'same': 3, 'older': 0, 'changed': 0, 'missing': 0} 3 0");
        python("d.install(l,d.built(s),say=str)", &b);
        assert_eq!(devices::SHELF.compare(&b, &files).same.len(), 3);
        assert_eq!(devices::SHELF.remove(&b).unwrap().0, 3);
        assert_eq!(fs::read_dir(&b).unwrap().count(), 0, "folders that did not exist before must go");
    }
}
