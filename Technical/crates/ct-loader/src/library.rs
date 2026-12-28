//! Which file each sound becomes, and where it goes in the User Library.

use crate::catalog::{Item, YOURS, by_hand};
use crate::rack::{Frames, check, unpack};
use crate::shelf::{Done, Files, Shelf, put, trouble};
use crate::vstpreset;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const TOP: &str = "Common Tone";
/// Said wherever Racks are offered, until somebody has loaded them in a real Live.
pub const UNTESTED: &str = "Untested in Live";
pub const UNTESTED_WHY: &str = "These Racks follow the layout of files that Live saved, and each one is checked before you get it. But nobody has loaded one in a real Live yet. Try one in an empty Set first.";
pub const NOT_ABLETON: &str = "These Racks are made by Common Tone, not by Ableton. If one does not load, tell us, not Ableton.";
pub const WAIT: &str = "In Live's browser: Places > User Library > Common Tone. If it is not there after a minute, restart Live.";
pub const ADMIN: &str = "If nothing happens when you drop it: close Live and start it normally, not as administrator.";

pub const SHELF: Shelf = Shelf {
    record: "Common Tone/Files of Common Tone.txt",
    head: "# Common Tone Loader put these Racks here. It needs this list to update and remove them.",
    ours: |p| {
        let mut s = p.split('/');
        s.next() == Some(TOP) && matches!(s.next(), Some("Sounds" | "Effects" | "Kits")) && (p.ends_with(".adg") || p.ends_with("/Read me.txt")) && !p.contains(['*', '?', '"', '<', '>', '|'])
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Adg,
    VstPreset,
}

/// A name that Windows, macOS and Linux all accept.
pub fn file_name(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | '|' => '-',
            ':' => ' ',
            '"' => '\'',
            '?' | '*' | '<' | '>' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(80)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    s.truncate(s.trim_end_matches(['.', ' ']).len());
    let stem = s.split('.').next().unwrap_or_default().to_uppercase();
    let taken = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if s.is_empty() || taken || s.starts_with('.') { format!("_{s}") } else { s }
}

/// Folder and names, without extension: one for a sound, one for each track of a kit.
fn places(i: &Item) -> (String, Vec<String>) {
    let kind = |p: &ct_ui::Plugin| if p.def.kind == ct_core::Kind::Instrument { "Sounds" } else { "Effects" };
    let track = |k: &ct_kits::Kit, n: usize| {
        let t = &k.tracks[n];
        format!("{} {}{}", n + 1, file_name(&t.track), by_hand(t).map(|h| format!(" ({})", file_name(&h))).unwrap_or_default())
    };
    match i {
        // One level less: the plugin itself comes before its groups.
        Item::Plugin(p) => (format!("{TOP}/{}/{}", kind(p), file_name(p.def.name)), vec![file_name(p.def.name)]),
        Item::Preset(p, e) => (format!("{TOP}/{}/{}/{}", kind(p), file_name(p.def.name), file_name(&e.group)), vec![file_name(&e.name)]),
        Item::Own(p, n, _) => (format!("{TOP}/{}/{}/{YOURS}", kind(p), file_name(p.def.name)), vec![file_name(n)]),
        Item::Kit(k) => (format!("{TOP}/Kits/{}", file_name(&k.name)), (0..k.tracks.len()).map(|n| track(k, n)).collect()),
        Item::Track(k, n) => (format!("{TOP}/Kits/{}", file_name(&k.name)), vec![track(k, *n)]),
    }
}
/// The places in the User Library that an item takes.
pub fn places_of(i: &Item) -> Vec<String> {
    let (folder, names) = places(i);
    names.iter().map(|n| format!("{folder}/{n}.adg")).collect()
}
fn kit_notes(k: &ct_kits::Kit) -> String {
    let mut t = format!("{}\r\n{} BPM. {}\r\n\r\n", k.name, k.bpm, k.desc);
    t.push_str("Set the tempo of your Set, then put each Rack on its own track, in this order.\r\n\r\n");
    for (n, track) in k.tracks.iter().enumerate() {
        let hand = by_hand(track).map(|h| format!(" ({h})")).unwrap_or_default();
        t.push_str(&format!("{} {}{hand}: {}\r\n", n + 1, track.track, track.chain.join("  >  ")));
        if !track.play.is_empty() {
            t.push_str(&format!("   {}\r\n", track.play));
        }
    }
    t.push_str(&format!("\r\n{NOT_ABLETON}\r\n"));
    t
}

/// How sounds become files.
#[derive(Clone)]
pub struct Maker {
    pub frames: Frames,
    /// Whether the Rack's macros turn the plugin's first eight knobs.
    pub macros: bool,
}
impl Maker {
    /// The files for these items. Items that this version cannot make stop everything: a kit with
    /// a hole in it helps nobody.
    pub fn files(&self, items: &[Item]) -> Result<Files, String> {
        let mut out = Files::new();
        let mut taken = HashSet::new();
        for i in items {
            let (folder, names) = places(i);
            for (rack, name) in i.racks()?.iter().zip(names) {
                let bytes = rack.file(&self.frames, self.macros)?;
                // A kit and one of its tracks may be asked for together.
                let same = format!("{folder}/{name}.adg");
                if out.get(&same) == Some(&bytes) {
                    continue;
                }
                // Windows and macOS do not tell capital letters from small ones.
                let place = (1..).map(|n| format!("{folder}/{name}{}.adg", if n == 1 { String::new() } else { format!(" {n}") })).find(|p| taken.insert(p.to_lowercase())).expect("numbers do not end");
                out.insert(place, bytes);
            }
            if let Item::Kit(k) = i {
                out.insert(format!("{folder}/Read me.txt"), kit_notes(k).into_bytes());
            }
        }
        Ok(out)
    }
    pub fn install(&self, library: &Path, items: &[Item], all: bool) -> Result<Done, String> {
        SHELF.install(library, &self.files(items)?, all)
    }
    /// Loose files into any folder, for dragging or for giving to somebody. An existing file of the
    /// same name is replaced only if `replace` says so.
    pub fn export(&self, folder: &Path, items: &[Item], format: Format, tree: bool, replace: bool) -> Result<Vec<PathBuf>, String> {
        let files = match format {
            Format::Adg => self.files(items)?,
            Format::VstPreset => presets(items)?,
        };
        let several = items.len() > 1;
        let mut out: Vec<PathBuf> = vec![];
        for (place, bytes) in files {
            let mut parts: Vec<&str> = place.split('/').collect();
            // Flat, a kit still keeps its own folder, as its tracks belong together.
            if !tree {
                let keep = if parts.get(1) == Some(&"Kits") && several { 2 } else { 1 };
                parts.drain(..parts.len() - keep);
            }
            let mut at = parts.iter().fold(folder.to_path_buf(), |f, p| f.join(p));
            if out.contains(&at) {
                // Two plugins with a sound of the same name, without folders to tell them apart.
                at = folder.join(format!("{} - {}", place.split('/').nth(2).unwrap_or_default(), parts.last().unwrap_or(&"")));
            }
            if at.exists() && !replace && std::fs::read(&at).ok().as_ref() != Some(&bytes) {
                return Err(format!("{} exists already and is different. Choose another folder, or add --replace", at.display()));
            }
            let dir = at.parent().unwrap_or(folder);
            std::fs::create_dir_all(dir).map_err(|e| trouble("make", dir, e))?;
            put(&at, &bytes)?;
            out.push(at);
        }
        Ok(out)
    }
}
fn presets(items: &[Item]) -> Result<Files, String> {
    let mut out = Files::new();
    for i in items {
        if matches!(i, Item::Kit(_) | Item::Track(..)) {
            return Err("A .vstpreset holds one sound of one plugin. Kits need Racks, so leave out --format".into());
        }
        let (folder, names) = places(i);
        for (r, n) in i.racks()?.iter().zip(names) {
            let s = &r.chain[0];
            let b = vstpreset::write(&s.plugin.def, &s.sound);
            vstpreset::read(&b)?;
            out.insert(format!("{folder}/{n}.vstpreset"), b);
        }
    }
    Ok(out)
}

/// One line about a file, or what is wrong with it.
pub fn describe(path: &Path) -> Result<String, String> {
    let b = std::fs::read(path).map_err(|e| trouble("read", path, e))?;
    if b.starts_with(b"VST3") {
        let (def, _) = vstpreset::read(&b)?;
        return Ok(format!("a sound for {}", def.name));
    }
    let c = check(&b)?;
    let chain: Vec<&str> = c.chain.iter().map(|d| d.0.name).collect();
    let macros = if c.macros.is_empty() { String::new() } else { format!(", macros: {}", c.macros.iter().map(|m| m.0.as_str()).collect::<Vec<_>>().join(", ")) };
    let level = if c.level.abs() > 0.05 { format!(", {:.1} dB", c.level) } else { String::new() };
    let from = unpack(&b)?.attr("Creator").unwrap_or_default().to_string();
    Ok(format!("\"{}\": {}{level}{macros} (layout of {from})", c.name, chain.join(" > ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{factory, find};
    use crate::computer::tests::temp;

    fn maker() -> Maker {
        Maker { frames: Frames::built_in(), macros: true }
    }

    #[test]
    fn names_work_on_windows() {
        for (a, b) in [("Club kick", "Club kick"), ("1/16: what?", "1-16 what"), ("con", "_con"), ("COM1.x", "_COM1.x"), (" dots... ", "dots"), ("", "_"), (".hidden", "_.hidden"), ("Comb", "Comb"), ("a\"b\"", "a'b'")] {
            assert_eq!(file_name(a), b, "{a}");
        }
    }

    /// The whole library at once: every place is allowed, unique also without capital letters, and
    /// short enough for Windows.
    #[test]
    fn the_whole_library() {
        let items: Vec<Item> = factory().iter().filter(|i| !matches!(i, Item::Track(..))).filter(|i| !matches!(i, Item::Kit(k) if !k.missing().is_empty())).cloned().collect();
        let files = maker().files(&items).unwrap();
        println!("{} files, {} KB", files.len(), files.values().map(Vec::len).sum::<usize>() / 1024);
        let mut seen = HashSet::new();
        for p in files.keys() {
            assert!((SHELF.ours)(p) && seen.insert(p.to_lowercase()), "{p}");
            assert!(p.len() <= 170, "{p}");
            for s in p.split('/') {
                assert_eq!(s, s.trim_end_matches(['.', ' ']), "{p}");
            }
        }
        assert!(files.keys().any(|p| p == "Common Tone/Sounds/Thud/Thud.adg"));
    }

    #[test]
    fn a_kit_comes_with_its_notes() {
        let files = maker().files(&[find("kit: Low end in order").unwrap(), find("kit: Low end in order / Kick").unwrap()]).unwrap();
        let names: Vec<&str> = files.keys().map(|k| k.rsplit('/').next().unwrap()).collect();
        assert!(names.iter().any(|n| n.contains("(choose Kick as sidechain)")), "{names:?}");
        assert!(names.contains(&"Read me.txt"));
        assert_eq!(names.iter().filter(|n| n.contains("Kick.adg")).count(), 1, "{names:?}");
    }

    #[test]
    fn exports_and_describes() {
        let t = temp("export");
        let items = [find("thud: Club kick").unwrap()];
        let m = maker();
        let v = m.export(&t.0, &items, Format::Adg, false, false).unwrap();
        assert_eq!(v, [t.0.join("Club kick.adg")]);
        assert!(describe(&v[0]).unwrap().starts_with("\"Club kick\": Thud, macros: Tune, Punch"));
        // Again is fine; over something else is not.
        m.export(&t.0, &items, Format::Adg, false, false).unwrap();
        std::fs::write(&v[0], "theirs").unwrap();
        assert!(m.export(&t.0, &items, Format::Adg, false, false).unwrap_err().contains("exists already"));
        assert!(describe(&v[0]).is_err());
        let v = m.export(&t.0, &items, Format::VstPreset, true, false).unwrap();
        assert!(v[0].ends_with("Club kick.vstpreset") && v[0].starts_with(t.0.join("Common Tone/Sounds/Thud")));
        assert_eq!(describe(&v[0]).unwrap(), "a sound for Thud");
        assert!(m.export(&t.0, &[find("kit: Low end in order").unwrap()], Format::VstPreset, false, false).is_err());
        let v = m.export(&t.0.join("k"), &[find("kit: Low end in order").unwrap()], Format::Adg, false, false).unwrap();
        assert!(v.iter().all(|p| p.parent() == Some(&t.0.join("k"))), "{v:?}");
    }
}
