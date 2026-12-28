#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use clap::{Args, Parser, Subcommand, ValueEnum};
use ct_loader::catalog::{self, Item};
use ct_loader::doctor::{Doctor, Level, Repair, sources};
use ct_loader::library::{Format, Maker, NOT_ABLETON, SHELF, UNTESTED, WAIT, describe};
use ct_loader::pictures::{Cut, draw};
use ct_loader::store::{Favourites, Settings, frames};
use ct_loader::{drag, probe, rack, ui};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const AFTER: &str = "\
Names: \"thud\" is a plugin, \"thud: Club kick\" a sound, \"kit: Low end in order\" a kit and
\"kit: Low end in order / Bass\" one of its tracks. Several at once: \"thud: *\" is a plugin with
all its sounds, \"kit: *\" all kits, \"favourites\" your favourites, \"all\" everything.

Without a command, the window opens. Nothing goes online.
The Racks are untested in Live: nobody has loaded one in a real Live yet.";

/// Find Common Tone plugins, sounds and kits, put them into Ableton Live as Racks, and check the
/// installation
#[derive(Parser)]
#[command(name = "common-tone-loader", version, after_help = AFTER)]
struct Cli {
    /// Print JSON, for other programs
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// List what there is
    List {
        #[arg(value_enum, default_value = "plugins")]
        what: What,
        #[command(flatten)]
        only: Only,
    },
    /// Search plugins, sounds and kits together, best first
    Search {
        #[arg(required = true)]
        words: Vec<String>,
        #[command(flatten)]
        only: Only,
        /// How many to show
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Show one plugin, sound or kit in full
    Show { name: String },
    /// Write Racks or VST3 presets into a folder
    Export {
        #[arg(required = true)]
        names: Vec<String>,
        /// The folder. It is made if it is not there
        #[arg(long)]
        to: PathBuf,
        #[arg(long, value_enum, default_value = "adg")]
        format: Kind,
        /// Sort them into the folders that the User Library gets
        #[arg(long)]
        tree: bool,
        /// Replace files that are there already and different
        #[arg(long)]
        replace: bool,
        /// Leave the Rack's macros free
        #[arg(long)]
        no_macros: bool,
    },
    /// Put Racks into Live's User Library
    Install {
        names: Vec<String>,
        /// Bring the Racks that are there up to date
        #[arg(long)]
        update: bool,
        /// The User Library, if it is not the one that Live names
        #[arg(long)]
        library: Option<PathBuf>,
        #[arg(long)]
        no_macros: bool,
    },
    /// Take our Racks out of the User Library. Racks that you changed stay
    Remove {
        #[arg(long)]
        library: Option<PathBuf>,
    },
    /// Check the installation. Ends with 1 if there is a problem
    Doctor {
        /// Repair what can be repaired here. Parts that were left out stay out
        #[arg(long)]
        repair: bool,
        /// With --repair: also delete second copies that hide the right one
        #[arg(long, requires = "repair")]
        delete_copies: bool,
        /// A folder with fresh copies of the plugins, such as an unpacked download
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        library: Option<PathBuf>,
    },
    /// Add a favourite, or remove it. `list favourites` shows them
    Favourite {
        name: String,
        #[arg(long)]
        remove: bool,
    },
    /// Say what is in a Rack or VST3 preset, or what is wrong with it
    Check {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Compare a Rack that your Live saved with what this program would write
    Compare { rack: PathBuf },
    /// Take the layout of new Racks from one that your Live saved
    Learn {
        #[arg(required_unless_present = "forget")]
        rack: Option<PathBuf>,
        /// Go back to the built-in layout
        #[arg(long)]
        forget: bool,
    },
    /// Save a picture of a plugin's window with a sound
    Picture {
        name: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        light: bool,
    },
    /// Open the window at a plugin, a sound, a kit, a page or a search
    Open {
        name: Option<String>,
        #[arg(long)]
        page: Option<Page>,
        #[arg(long, value_name = "WORDS", default_value = "")]
        search: String,
    },
    #[command(name = probe::WORD, hide = true)]
    Probe { library: PathBuf },
}
#[derive(Clone, Copy, ValueEnum)]
enum Page {
    Plugins,
    Sounds,
    Kits,
    Favourites,
    SetUp,
}
impl From<Page> for ui::View {
    fn from(p: Page) -> Self {
        match p {
            Page::Plugins => Self::Plugins,
            Page::Sounds => Self::Sounds,
            Page::Kits => Self::Kits,
            Page::Favourites => Self::Favourites,
            Page::SetUp => Self::SetUp,
        }
    }
}
#[derive(Clone, Copy, ValueEnum)]
enum What {
    Plugins,
    Sounds,
    Kits,
    Favourites,
    /// The collections that sounds and kits are sorted into
    Groups,
    Tags,
}
#[derive(Clone, Copy, ValueEnum)]
enum Kind {
    Adg,
    Vstpreset,
}
#[derive(Args)]
struct Only {
    /// Only this plugin, by its short name
    #[arg(long)]
    plugin: Option<String>,
    /// Only this collection
    #[arg(long)]
    group: Option<String>,
    #[arg(long)]
    tag: Option<String>,
}
impl Only {
    fn fits(&self, i: &Item) -> bool {
        let same = |want: &Option<String>, has: &str| want.as_ref().is_none_or(|w| w.eq_ignore_ascii_case(has));
        let kit = matches!(i, Item::Kit(_) | Item::Track(..));
        let slug = i.plugin().map_or("", |p| p.def.slug);
        (self.plugin.is_none() || !kit && same(&self.plugin, slug)) && same(&self.group, i.group()) && self.tag.as_ref().is_none_or(|t| i.tags().iter().any(|x| x.eq_ignore_ascii_case(t)))
    }
}

/// What a command prints: text for people, and the same as JSON.
struct Out {
    text: String,
    json: Value,
    good: bool,
}
fn out(text: impl Into<String>, json: Value) -> Out {
    Out { text: text.into(), json, good: true }
}

/// The items that a person named.
fn pick(names: &[String]) -> Result<Vec<Item>, String> {
    let factory = || catalog::factory().iter().cloned();
    let mut v = vec![];
    for n in names {
        let low = n.trim().to_lowercase();
        match low.strip_suffix('*').map(|n| n.trim_end_matches([' ', ':'])) {
            Some("kit") => v.extend(factory().filter(|i| matches!(i, Item::Kit(_)))),
            Some(slug) if ct_registry::find(slug).is_some() => v.extend(catalog::all().into_iter().filter(|i| !matches!(i, Item::Kit(_) | Item::Track(..)) && i.plugin().is_some_and(|p| p.def.slug == slug))),
            Some("") => v.extend(catalog::all().into_iter().filter(|i| !matches!(i, Item::Track(..)))),
            Some(other) => return Err(format!("There is no plugin \"{other}\"")),
            None if low == "all" => v.extend(catalog::all().into_iter().filter(|i| !matches!(i, Item::Track(..)))),
            None if low == "favourites" => v.extend(Favourites::load().0.iter().filter_map(|k| catalog::find(k).ok())),
            None => v.push(catalog::find(n)?),
        }
    }
    if v.is_empty() { Err("Nothing to do. Name a sound or a kit, for example \"thud: Club kick\"".into()) } else { Ok(v) }
}
fn rows(v: &[Item]) -> String {
    v.iter().map(|i| format!("{:<44} {}", i.key(), i.desc())).collect::<Vec<_>>().join("\n")
}
/// The file itself, or every Rack and VST3 preset in a folder.
fn ours_in(p: &Path) -> Vec<PathBuf> {
    let Ok(d) = std::fs::read_dir(p) else { return vec![p.into()] };
    let mut v: Vec<PathBuf> = d.flatten().map(|e| e.path()).collect();
    v.sort();
    v.retain(|p| p.is_dir() || p.extension().is_some_and(|e| e == "adg" || e == "vstpreset"));
    v.iter().flat_map(|p| ours_in(p)).collect()
}
fn listing(v: Vec<Item>) -> Out {
    out(rows(&v), json!({ "total": v.len(), "items": v.iter().map(Item::json).collect::<Value>() }))
}
fn counted(v: impl Iterator<Item = String>) -> Out {
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    v.for_each(|x| *n.entry(x).or_default() += 1);
    out(n.iter().map(|(k, n)| format!("{n:>5}  {k}")).collect::<Vec<_>>().join("\n"), json!(n))
}
fn read(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("cannot read {}: {e}", p.display()))
}

fn run(c: Command) -> Result<Out, String> {
    let settings = Settings::load();
    let library = |given: Option<PathBuf>| {
        let mut s = settings.clone();
        s.library = given.or(s.library);
        s.computer()
    };
    let maker = |plain: bool| Maker { macros: settings.macros && !plain, ..settings.maker() };
    Ok(match c {
        Command::List { what, only } => {
            let all = || catalog::all().into_iter().filter(|i| only.fits(i));
            match what {
                What::Plugins => listing(all().filter(|i| matches!(i, Item::Plugin(_))).collect()),
                What::Sounds => listing(all().filter(|i| matches!(i, Item::Preset(..) | Item::Own(..))).collect()),
                What::Kits => listing(all().filter(|i| matches!(i, Item::Kit(_))).collect()),
                What::Favourites => listing(Favourites::load().0.iter().filter_map(|k| catalog::find(k).ok()).filter(|i| only.fits(i)).collect()),
                What::Groups => counted(all().filter(|i| !matches!(i, Item::Plugin(_) | Item::Track(..))).map(|i| i.group().to_string())),
                What::Tags => counted(all().filter(|i| !matches!(i, Item::Track(..))).flat_map(|i| i.tags().to_vec())),
            }
        }
        Command::Search { words, only, limit } => {
            let hits: Vec<Item> = catalog::search(catalog::all().into_iter().filter(|i| only.fits(i)).collect(), &words.join(" "));
            let total = hits.len();
            let mut o = listing(hits.into_iter().take(limit).collect());
            o.json["total"] = total.into();
            if total == 0 {
                o.text = "Nothing fits. Try fewer words, or a mood, a use or an instrument, such as: warm pad".into();
            } else if total > limit {
                o.text += &format!("\n... and {} more; --limit shows them", total - limit);
            }
            o
        }
        Command::Show { name } => {
            let i = catalog::find(&name)?;
            let mut t = format!("{}\n{}\n", i.key(), i.desc());
            if !i.tags().is_empty() {
                t += &format!("Tags: {}\n", i.tags().join(", "));
            }
            match &i {
                Item::Plugin(p) => t += &format!("Family: {}\nSounds: {}\n", p.def.family.name(), p.def.library().len()),
                Item::Kit(k) => {
                    t += &format!("{}, {} BPM\n", k.group, k.bpm);
                    k.tracks.iter().for_each(|t2| t += &format!("  {:<12} {}{}\n", t2.track, t2.chain.join(" > "), catalog::by_hand(t2).map(|h| format!("  ({h})")).unwrap_or_default()));
                }
                _ => t += &format!("Collection: {}\n", i.group()),
            }
            out(t.trim_end(), i.json())
        }
        Command::Export { names, to, format, tree, replace, no_macros } => {
            let format = match format {
                Kind::Adg => Format::Adg,
                Kind::Vstpreset => Format::VstPreset,
            };
            let files = maker(no_macros).export(&to, &pick(&names)?, format, tree, replace)?;
            let some = files.iter().take(20).map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n");
            let more = if files.len() > 20 { format!("\n... {} files in all", files.len()) } else { String::new() };
            out(format!("{some}{more}\n{UNTESTED}. {NOT_ABLETON}"), json!({ "files": files, "note": UNTESTED }))
        }
        Command::Install { names, update, library: given, no_macros } => {
            let (m, lib) = (maker(no_macros), library(given).library()?);
            let done = if update { SHELF.install(&lib, &m.files(&ct_loader::doctor::listed(&lib))?, true)? } else { m.install(&lib, &pick(&names)?, false)? };
            let kept = done.kept.iter().map(|k| format!("\n{k}")).collect::<String>();
            out(
                format!("{} new, {} updated, {} already there, in {}{kept}\n{WAIT}\n{UNTESTED}. {NOT_ABLETON}", done.new, done.updated, done.same, lib.display()),
                json!({ "library": lib, "new": done.new, "updated": done.updated, "same": done.same, "kept": done.kept, "note": UNTESTED }),
            )
        }
        Command::Remove { library: given } => {
            let lib = library(given).library()?;
            let (gone, kept) = SHELF.remove(&lib)?;
            out(format!("{gone} files removed from {}{}", lib.display(), kept.iter().map(|k| format!("\n{k}")).collect::<String>()), json!({ "library": lib, "removed": gone, "kept": kept }))
        }
        Command::Doctor { repair, delete_copies, source, library: given } => {
            let pc = library(given);
            let m = maker(false);
            let from: Vec<PathBuf> = source.into_iter().chain(sources()).collect();
            let look = || Doctor::new(&pc, from.clone(), &m).examine();
            let mut f = look();
            let mut did = vec![];
            if repair {
                // What is not there may have been left out on purpose.
                let left_out = |r: &Repair| match r {
                    Repair::Copy { to, .. } => !to.exists(),
                    r => matches!(r, Repair::Devices { .. }),
                };
                let mut todo: Vec<Repair> = f.iter().filter_map(|f| f.repair.clone().filter(|r| f.level == Level::Problem || !left_out(r))).collect();
                todo.dedup();
                for r in todo {
                    if matches!(r, Repair::Delete(_)) && !delete_copies {
                        did.push("A second copy was left alone. --delete-copies deletes it.".into());
                    } else {
                        did.push(r.run(&m).unwrap_or_else(|e| format!("Not done: {e}")));
                    }
                }
                f = look();
            }
            let mark = |l| match l {
                Level::Problem => "PROBLEM",
                Level::Note => "note   ",
                Level::Ok => "ok     ",
            };
            let show = |f: &ct_loader::doctor::Finding| format!("{} {}{}", mark(f.level), f.what, if f.fix.is_empty() { String::new() } else { format!("\n        {}", f.fix) });
            let text = did.iter().cloned().chain(f.iter().map(show)).collect::<Vec<_>>().join("\n");
            Out { text, good: f.iter().all(|f| f.level != Level::Problem), json: if repair { json!({ "done": did, "found": f }) } else { json!(f) } }
        }
        Command::Favourite { name, remove } => {
            // One that no longer exists can still be removed.
            let key = if remove { catalog::find(&name).map_or(name, |i| i.key()) } else { catalog::find(&name)?.key() };
            let mut f = Favourites::load();
            f.set(&key, !remove)?;
            out(format!("{key} {}", if remove { "is no longer a favourite" } else { "is a favourite now" }), json!(f.0))
        }
        Command::Check { files } => {
            let mut o = out("", json!([]));
            let mut lines = vec![];
            let mut found = vec![];
            for f in files.iter().flat_map(|f| ours_in(f)) {
                let r = describe(&f);
                o.good &= r.is_ok();
                lines.push(match &r {
                    Ok(t) => format!("ok      {}: {t}", f.display()),
                    Err(e) => format!("BROKEN  {}: {e}", f.display()),
                });
                found.push(json!({ "file": f, "ok": r.is_ok(), "text": r.unwrap_or_else(|e| e) }));
            }
            Out { text: lines.join("\n"), json: found.into(), ..o }
        }
        Command::Compare { rack: f } => {
            let d = rack::compare(&read(&f)?)?;
            let text = if d.len() == 1 { format!("{}\nNo differences.", d[0]) } else { format!("{}\n{} differences:\n{}", d[0], d.len() - 1, d[1..].join("\n")) };
            out(text, json!({ "from": d[0], "differences": d[1..] }))
        }
        Command::Learn { rack: f, forget } => {
            if forget {
                rack::Frames::forget(&frames());
                return Ok(out("New Racks have the built-in layout again.", json!({ "learned": [] })));
            }
            let kind = rack::Frames::learn(&frames(), &read(&f.unwrap_or_default())?)?;
            out(format!("New {} now follow the layout of this one.", if kind == ct_loader::frame::Kind::Instrument { "Instrument Racks" } else { "Audio Effect Racks" }), json!({ "learned": format!("{kind:?}").to_lowercase() }))
        }
        Command::Picture { name, out: to, light } => {
            let i = catalog::find(&name)?;
            let r = i.racks()?.remove(0);
            let s = &r.chain[0];
            let p = draw(s.plugin, &s.sound, Some(i.name()), !light, Cut::Whole, 1.0);
            save(&to, &p)?;
            out(to.display().to_string(), json!({ "file": to, "width": p.size[0], "height": p.size[1] }))
        }
        Command::Open { name, page, search } => {
            window(page, name.map(|n| catalog::find(&n)).transpose()?, search)?;
            out("", Value::Null)
        }
        Command::Probe { library } => {
            probe::run(&library);
            std::process::exit(0);
        }
    })
}
fn save(to: &Path, p: &egui::ColorImage) -> Result<(), String> {
    let bytes: Vec<u8> = p.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
    let write = || -> Result<(), Box<dyn std::error::Error>> {
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(to)?), p.size[0] as u32, p.size[1] as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()?.write_image_data(&bytes)?;
        Ok(())
    };
    write().map_err(|e| format!("cannot write {}: {e}", to.display()))
}

fn window(page: Option<Page>, item: Option<Item>, search: String) -> Result<(), String> {
    let viewport = egui::ViewportBuilder::default().with_title("Common Tone Loader").with_app_id("common-tone-loader").with_icon(egui::IconData { rgba: drag::sign(72), width: 72, height: 72 }).with_inner_size(ui::SIZE).with_min_inner_size(ui::SMALLEST);
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, ..Default::default() };
    let make: eframe::AppCreator = Box::new(move |cc| {
        let mut app = ui::App::new(&cc.egui_ctx, Settings::load());
        app.open(page.map(Into::into), item, &search);
        Ok(Box::new(app))
    });
    let open = move || eframe::run_native("common-tone-loader", options, make).map_err(|e| format!("the window does not open: {e}"));
    // The window library panics when a system library is missing, which happens on small Linux
    // installations. Its message goes out first; this says what to do.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(open)).unwrap_or(Err(if cfg!(target_os = "linux") {
        "the window stopped. If a library is named above, install it (often libxkbcommon-x11-0). The commands work without a window; see --help".into()
    } else {
        "the window stopped unexpectedly".into()
    }))
    .inspect_err(|e| tell(e))
}

/// A windowed program has no console on Windows. Borrow the one it was started from, if any.
#[cfg(all(windows, not(debug_assertions)))]
fn console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    // SAFETY: no pointers; failure means that there is no console, which is fine.
    unsafe { AttachConsole(u32::MAX) };
}
#[cfg(not(all(windows, not(debug_assertions))))]
fn console() {}

/// Without a console nobody sees why the window did not open.
#[cfg(windows)]
fn tell(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MessageBoxW};
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Common Tone Loader"));
    // SAFETY: both texts end with a zero and live until the call returns.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONWARNING) };
}
#[cfg(not(windows))]
fn tell(_: &str) {}

/// Prints, and stays calm when the reader (`head`, for one) has had enough.
fn print(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{text}");
}

fn main() {
    console();
    let cli = Cli::parse();
    let done = match cli.command {
        None => window(None, None, String::new()).map(|_| out("", Value::Null)),
        Some(c) => run(c),
    };
    match done {
        Ok(o) if o.json.is_null() => {}
        Ok(o) => {
            print(&if cli.json { format!("{:#}", o.json) } else { o.text });
            std::process::exit(!o.good as i32);
        }
        Err(e) => {
            if cli.json {
                print(&json!({ "error": e }).to_string());
            } else {
                eprintln!("common-tone-loader: {e}");
            }
            std::process::exit(1);
        }
    }
}
