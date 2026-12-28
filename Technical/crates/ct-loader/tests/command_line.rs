//! The finished program, started like a person or an agent would, with a home and a User Library
//! of its own.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Home(PathBuf);
impl Home {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("ct-loader-cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("User Library")).unwrap();
        Self(p)
    }
    fn library(&self) -> PathBuf {
        self.0.join("User Library")
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_common-tone-loader"))
            .args(args)
            .env("COMMON_TONE_HOME", self.0.join("Common Tone"))
            .env("HOME", &self.0)
            .env("APPDATA", self.0.join("AppData"))
            .output()
            .unwrap()
    }
    fn json(&self, args: &[&str]) -> Value {
        let o = self.run(&[args, &["--json"]].concat());
        serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{args:?}: {e}\n{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn count(folder: &Path, ext: &str) -> usize {
    let inside = |e: std::fs::DirEntry| if e.path().is_dir() { count(&e.path(), ext) } else { e.path().extension().is_some_and(|x| x == ext) as usize };
    std::fs::read_dir(folder).into_iter().flatten().flatten().map(inside).sum()
}

#[test]
fn finds_things() {
    let h = Home::new("find");
    assert_eq!(h.json(&["list"])["total"], ct_registry::all().len());
    assert_eq!(h.json(&["list", "kits"])["total"], ct_kits::all().len());
    assert!(h.json(&["list", "groups"]).as_object().unwrap().len() > 10);
    let v = h.json(&["search", "club", "kick", "--limit", "3"]);
    assert!(v["items"].as_array().unwrap().iter().any(|i| i["key"] == "thud: Club kick"), "{v:#}");
    let v = h.json(&["list", "sounds", "--plugin", "thud"]);
    assert!(v["items"].as_array().unwrap().iter().all(|i| i["plugin"] == "thud"));
    assert_eq!(h.json(&["show", "kit: Low end in order"])["type"], "kit");
    let o = h.run(&["show", "thud: Clubkick"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("\"thud: Club kick\""));
}

#[test]
fn exports_and_checks() {
    let h = Home::new("export");
    let to = h.0.join("out");
    let to = to.to_str().unwrap();
    let v = h.json(&["export", "thud: Club kick", "kit: Low end in order", "--to", to]);
    let files: Vec<&str> = v["files"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let racks: Vec<&str> = files.iter().copied().filter(|f| f.ends_with(".adg")).collect();
    assert!(racks.len() >= 3 && files.len() == racks.len() + 1, "{files:?}");
    let v = h.json(&[&["check"], racks.as_slice()].concat());
    assert!(v.as_array().unwrap().iter().all(|c| c["ok"] == true), "{v:#}");
    assert_eq!(h.json(&["check", to]).as_array().unwrap().len(), racks.len(), "a folder stands for the files in it");
    let d = h.json(&["compare", racks[0]]);
    assert_eq!(d["from"], "Instrument Rack saved by Ableton Live 12.0.2");
    assert!(d["differences"].as_array().unwrap().is_empty(), "{d:#}");
    let v = h.json(&["export", "thud: *", "--to", to, "--format", "vstpreset", "--tree"]);
    assert_eq!(v["files"].as_array().unwrap().len(), ct_registry::find("thud").unwrap().def.library().len() + 1);
    std::fs::write(h.0.join("bad.adg"), "no").unwrap();
    let o = h.run(&["check", h.0.join("bad.adg").to_str().unwrap()]);
    assert!(o.status.code() == Some(1) && String::from_utf8_lossy(&o.stdout).contains("BROKEN"));
}

#[test]
fn installs_updates_and_removes() {
    let h = Home::new("install");
    let l = h.library();
    let l = l.to_str().unwrap();
    let v = h.json(&["install", "thud: Club kick", "kit: Low end in order", "--library", l]);
    assert!(v["new"].as_u64().unwrap() >= 4, "{v:#}");
    let racks = count(&h.library(), "adg");
    // Without macros every Rack is another file, so an update has something to do.
    let v = h.json(&["install", "--update", "--no-macros", "--library", l]);
    assert_eq!(v["updated"], racks);
    assert_eq!(h.json(&["install", "--update", "--no-macros", "--library", l])["updated"], 0);
    std::fs::write(h.library().join("Mine.adg"), "mine").unwrap();
    let v = h.json(&["remove", "--library", l]);
    assert_eq!(v["removed"], racks + 1, "{v:#}");
    assert_eq!(std::fs::read_dir(h.library()).unwrap().count(), 1, "only the person's own file stays");
    assert!(!h.run(&["install", "all", "--library", h.0.join("nowhere").to_str().unwrap()]).status.success());
    assert!(!h.0.join("nowhere").exists());
}

/// Files of other people with our names, and a list that somebody changed.
#[test]
fn leaves_what_is_not_ours() {
    let h = Home::new("decoys");
    let l = h.0.join("Bücher & Žluť 100%/User Library");
    let v = h.json(&["export", "thud: Club kick", "--tree", "--to", h.0.join("x").to_str().unwrap()]);
    let ours = Path::new(v["files"][0].as_str().unwrap()).strip_prefix(h.0.join("x")).unwrap().to_path_buf();
    std::fs::create_dir_all(l.join(&ours).parent().unwrap()).unwrap();
    let theirs = [l.join(ours.with_file_name("My own.adg")), l.join("Common Tone/note.txt"), l.join("precious.adg"), l.parent().unwrap().join("precious.adg")];
    theirs.iter().for_each(|f| std::fs::write(f, "precious").unwrap());
    std::fs::write(l.join(&ours), "there before").unwrap();
    let v = h.json(&["install", "thud: Club kick", "--library", l.to_str().unwrap()]);
    assert!(v["kept"][0].as_str().unwrap().contains("(my version)"), "{v:#}");
    let list = l.join("Common Tone/Files of Common Tone.txt");
    let sum = ct_loader::shelf::checksum(b"precious");
    let more: String = ["precious.adg", "../precious.adg", "Common Tone/note.txt", "Common Tone/Sounds/../../precious.adg", theirs[3].to_str().unwrap()].iter().map(|p| format!("{sum}  {p}\n")).collect();
    std::fs::write(&list, std::fs::read_to_string(&list).unwrap() + &more).unwrap();
    h.json(&["remove", "--library", l.to_str().unwrap()]);
    assert!(theirs.iter().all(|f| std::fs::read(f).unwrap() == b"precious"));
    let kept = l.join(ours.with_file_name(format!("{} (my version).adg", ours.file_stem().unwrap().to_str().unwrap())));
    assert_eq!(std::fs::read(kept).unwrap(), b"there before");
    assert!(!l.join(&ours).exists() && !list.exists());
}

/// `--repair` mends. It does not add what the person left out.
#[test]
#[cfg(target_os = "linux")]
fn repair_adds_no_parts() {
    let h = Home::new("repair");
    let fresh = h.0.join("fresh");
    let inner = format!("CommonTone.vst3/Contents/{}-linux", std::env::consts::ARCH);
    std::fs::create_dir_all(fresh.join(&inner)).unwrap();
    std::fs::write(fresh.join(&inner).join("CommonTone.so"), "code").unwrap();
    std::fs::write(fresh.join("CommonTone.clap"), "code").unwrap();
    std::fs::create_dir_all(h.0.join(".vst3/CommonTone.vst3/Contents")).unwrap();
    h.json(&["doctor", "--repair", "--source", fresh.to_str().unwrap()]);
    assert!(h.0.join(".vst3").join(&inner).join("CommonTone.so").exists());
    assert!(!h.0.join(".clap").exists());
}

#[test]
fn remembers_favourites() {
    let h = Home::new("favourites");
    h.json(&["favourite", "THUD: club kick"]);
    h.json(&["favourite", "kit: Low end in order"]);
    assert_eq!(h.json(&["list", "favourites"])["total"], 2);
    let v = h.json(&["favourite", "thud: Club kick", "--remove"]);
    assert_eq!(v, serde_json::json!(["kit: Low end in order"]));
    assert!(!h.run(&["favourite", "thud: nothing like it"]).status.success());
}

/// The real thing, if there is a build: `CT_BUILT_VST3=<CommonTone.vst3 folder>`.
#[test]
#[cfg(target_os = "linux")]
fn doctor_looks_into_a_built_plugin() {
    let h = Home::new("doctor");
    let v = h.json(&["doctor"]);
    assert!(v.as_array().unwrap().iter().any(|f| f["part"] == "vst3" && f["level"] == "problem"), "{v:#}");
    assert_eq!(h.run(&["doctor"]).status.code(), Some(1));
    let place = h.0.join(".vst3/CommonTone.vst3/Contents").join(format!("{}-linux", std::env::consts::ARCH));
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("CommonTone.so"), "this is not a library").unwrap();
    let v = h.json(&["doctor"]);
    assert!(v.as_array().unwrap().iter().any(|f| f["what"].as_str().unwrap().contains("cannot be loaded")), "{v:#}");
    let Some(built) = std::env::var_os("CT_BUILT_VST3") else { return println!("SKIPPED: CT_BUILT_VST3 is not set, so no real plugin was loaded") };
    std::fs::remove_dir_all(h.0.join(".vst3")).unwrap();
    let source = Path::new(&built).parent().unwrap();
    let v = h.json(&["doctor", "--repair", "--source", source.to_str().unwrap()]);
    println!("{v:#}");
    assert!(v["found"].as_array().unwrap().iter().any(|f| f["what"].as_str().unwrap().contains("plugins are in it")), "{v:#}");
}
