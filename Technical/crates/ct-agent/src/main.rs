//! `common-tone`: an MCP server for agents, and the same functions as commands for people and
//! scripts.

mod find;
mod mcp;
mod render;
mod shot;
mod show;
mod tools;
mod wav;

use clap::{Args, Parser, Subcommand};
use ct_bridge::{Error, client, settings, view};
use ct_core::{access, paths};
use render::Ask;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;
use tools::Session;

/// Read, measure, change and render Common Tone plugins.
///
/// Commands that name an INSTANCE talk to a plugin that is running in a DAW and open to agents.
/// All others work on their own.
#[derive(Parser)]
#[command(name = "common-tone", version, max_term_width = 100)]
struct Cli {
    /// Print JSON instead of text
    #[arg(long, global = true)]
    json: bool,
    /// Every field instead of the most useful ones
    #[arg(long, global = true)]
    detailed: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve agents over the Model Context Protocol on stdin and stdout
    Mcp {
        /// The only folder renders are written to [default: Renders in the Common Tone folder]
        #[arg(long, value_name = "FOLDER")]
        out_dir: Option<PathBuf>,
    },
    /// Allow or forbid agents by default, for plugins opened from now on
    Agent {
        #[command(subcommand)]
        action: AgentAction,
    },
    /// Running instances, or with --all every plugin in the suite
    List {
        /// Only what matches a name, purpose or track
        query: Option<String>,
        #[arg(long)]
        all: bool,
    },
    /// Factory presets of all plugins that fit a use, mood or genre
    Presets { query: String },
    /// Kits, presets of several plugins that belong together
    Kits { query: Option<String> },
    /// One kit: its tracks with plugins, presets and fader positions
    Kit { name: String },
    /// Guide, parameters and presets of a plugin
    Describe { plugin: String },
    /// Current settings of an instance
    Get { instance: String, params: Vec<String> },
    /// Change settings: common-tone set keel-3fa2c1 "gain=-3 dB" width=80%
    Set {
        instance: String,
        #[arg(required_unless_present = "movement", value_name = "ID=VALUE")]
        changes: Vec<String>,
        /// As in presets.json, e.g. '{"routes": [{"from": "lfo1", "to": "width", "depth": 0.2}]}'
        #[arg(long, value_name = "JSON")]
        movement: Option<String>,
        /// Shown in the plugin window
        #[arg(long, default_value = "")]
        reason: String,
    },
    /// Measure what is playing through an instance
    Measure {
        instance: String,
        #[arg(long, default_value_t = 8.0)]
        seconds: f32,
        /// Wait until this transaction has settled
        #[arg(long, value_name = "TX")]
        since: Option<String>,
        /// Compare with an earlier measurement
        #[arg(long, value_name = "MEASUREMENT")]
        compare_to: Option<String>,
    },
    /// Compare settings on recorded input without changing anything
    Try {
        instance: String,
        /// One alternative, as "gain=-3 dB, width=80%". Repeat for more, up to four
        #[arg(long = "with", required = true, value_name = "ID=VALUE, ..")]
        with: Vec<String>,
        #[arg(long, default_value_t = 6.0)]
        seconds: f32,
    },
    /// Take back one agent transaction, or all
    Undo {
        instance: String,
        #[arg(default_value = "all")]
        transaction: String,
        /// Also overwrite what was changed by hand since
        #[arg(long)]
        force: bool,
    },
    /// List, load or save presets
    Preset {
        #[command(subcommand)]
        action: PresetAction,
    },
    /// Run a plugin on a file, notes or a test sound, without a DAW
    Render {
        #[command(flatten)]
        with: Settings,
        /// WAV file to process
        #[arg(long = "in", value_name = "WAV", conflicts_with = "source")]
        input: Option<PathBuf>,
        /// WAV file to write; only measures if left out
        #[arg(long)]
        out: Option<PathBuf>,
        /// Seconds of silence to add after --in, for echoes and reverbs
        #[arg(long, default_value_t = 0.0, requires = "input")]
        tail: f32,
        #[arg(long, default_value_t = 48_000)]
        sample_rate: u32,
        /// Replace the output file if it exists
        #[arg(long)]
        overwrite: bool,
    },
    /// Measure a WAV file
    Analyse { file: PathBuf },
    /// Measure two WAV files and what differs
    Compare { before: PathBuf, after: PathBuf },
    /// Save a picture of a plugin window
    Screenshot {
        #[command(flatten)]
        with: Settings,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        light: bool,
        /// Pixels per point
        #[arg(long, default_value_t = 2.0)]
        scale: f32,
    },
}

#[derive(Args)]
struct Settings {
    #[arg(long)]
    plugin: String,
    #[arg(long)]
    preset: Option<String>,
    /// Repeat for each parameter
    #[arg(long = "set", value_name = "ID=VALUE")]
    set: Vec<String>,
    /// As in presets.json, on top of the preset
    #[arg(long, value_name = "JSON")]
    movement: Option<String>,
    /// Built-in test sound: drum_loop, bass_loop, chord, pink, sweep, sine_1k or impulse
    #[arg(long)]
    source: Option<String>,
    /// KEY@START:LENGTH[:VELOCITY] in beats, e.g. "C3@0:1 E3@0.5:1:90"; C3 is middle C
    #[arg(long)]
    notes: Option<String>,
    #[arg(long, default_value_t = 120.0)]
    bpm: f32,
    #[arg(long)]
    seconds: Option<f32>,
}

#[derive(Subcommand)]
enum AgentAction {
    /// Plugins opened from now on let agents in
    Enable {
        /// Agents may look and measure, not change
        #[arg(long)]
        read_only: bool,
    },
    /// Plugins opened from now on stay closed to agents
    Disable,
    /// The current default and what is open
    Status,
}

#[derive(Subcommand)]
enum PresetAction {
    /// Presets of a plugin, by name or running instance
    List { plugin: String, query: Option<String> },
    /// What a preset sets
    Read { plugin: String, name: String },
    Load { instance: String, name: String },
    Save { instance: String, name: String },
}

fn change(text: &str) -> Result<Value, Error> {
    let (id, value) = text.split_once('=').ok_or_else(|| Error::new("bad_request", format!("Write a change as id=value, not \"{text}\".")))?;
    Ok(json!({ "id": id.trim(), "value": value.trim() }))
}
fn changes<'a>(all: impl IntoIterator<Item = &'a str>) -> Result<Value, Error> {
    all.into_iter().map(change).collect()
}

fn movement(text: Option<&str>) -> Result<Value, Error> {
    text.map_or(Ok(Value::Null), |t| serde_json::from_str(t).map_err(|e| Error::new("bad_movement", format!("The movement is not valid JSON: {e}."))))
}

impl Settings {
    fn job(&self, audio: Option<(String, ct_bridge::offline::Audio)>, sample_rate: u32) -> Result<render::Job, Error> {
        if self.seconds.is_some_and(|s| !(0.01..=3600.0).contains(&s)) {
            return Err(Error::new("out_of_range", "seconds must be 0.01 to 3600."));
        }
        if !(8000..=384_000).contains(&sample_rate) {
            return Err(Error::new("out_of_range", "The sample rate must be 8000 to 384000."));
        }
        render::prepare(Ask {
            plugin: &self.plugin,
            preset: self.preset.as_deref(),
            changes: &changes(self.set.iter().map(String::as_str))?,
            movement: &movement(self.movement.as_deref())?,
            audio,
            source: self.source.as_deref(),
            notes: self.notes.as_deref(),
            bpm: self.bpm,
            seconds: self.seconds,
            sample_rate: sample_rate as f32,
        })
    }
}

fn agent(action: AgentAction) -> Result<Value, Error> {
    let level = match action {
        AgentAction::Enable { read_only: true } => Some(access::READ),
        AgentAction::Enable { read_only: false } => Some(access::CONTROL),
        AgentAction::Disable => Some(access::OFF),
        AgentAction::Status => None,
    };
    if let Some(l) = level {
        settings::set_default_access(l).map_err(|e| Error::new("not_written", format!("Cannot write {}: {e}.", settings::file().display())))?;
    }
    let open = client::list("common-tone");
    let mut v = json!({
        "default_access": settings::access_name(settings::default_access()),
        "settings_file": settings::file().display().to_string(),
        "open_instances": open.len(),
    });
    if settings::forced_off() {
        v["note"] = "COMMON_TONE_AGENT=off is set here. A DAW started with it keeps agents out whatever the default is.".into();
    } else if level == Some(access::OFF) && !open.is_empty() {
        v["note"] = "Instances that are already open keep their setting. Choose Off under Agent in their windows to close them now.".into();
    } else if level.is_some_and(|l| l != access::OFF) {
        v["note"] = "Applies to plugins opened from now on. Reopen the project, or choose the access under Agent in a plugin window.".into();
    }
    Ok(v)
}

fn run(cli: Cli) -> Result<Value, Error> {
    let session = Session { client: "common-tone".into(), out_dir: paths::home().join("Renders") };
    let full = cli.detailed;
    let tool = |name: &str, mut args: Value| {
        args["format"] = if full { "detailed" } else { "concise" }.into();
        if let Some(a) = args.as_object_mut() {
            a.retain(|_, v| !v.is_null());
        }
        tools::find(name).expect("a known tool").call(&session, &args)
    };
    match cli.command {
        Command::Mcp { .. } => unreachable!("handled in main"),
        Command::Agent { action } => agent(action),
        Command::List { query, all } => tool("ct_find", json!({ "scope": if all { "catalogue" } else { "running" }, "query": query })),
        Command::Presets { query } => tool("ct_find", json!({ "scope": "presets", "query": query })),
        Command::Kits { query } => tool("ct_find", json!({ "scope": "kits", "query": query })),
        Command::Kit { name } => tool("ct_describe", json!({ "kit": name })),
        Command::Describe { plugin } => tool("ct_describe", json!({ "plugin": plugin })),
        Command::Get { instance, params } => tool("ct_get", json!({ "instance": instance, "params": params })),
        Command::Set { instance, changes: c, movement: m, reason } => {
            let c = if c.is_empty() { Value::Null } else { changes(c.iter().map(String::as_str))? };
            tool("ct_set", json!({ "instance": instance, "changes": c, "movement": movement(m.as_deref())?, "reason": reason }))
        }
        Command::Measure { instance, seconds, since, compare_to } => {
            tool("ct_measure", json!({ "instance": instance, "seconds": seconds, "since_transaction": since, "compare_to": compare_to }))
        }
        Command::Try { instance, with, seconds } => {
            let all: Vec<Value> = with.iter().map(|w| Ok(json!({ "changes": changes(w.split(','))? }))).collect::<Result<_, Error>>()?;
            tool("ct_try", json!({ "instance": instance, "candidates": all, "seconds": seconds }))
        }
        Command::Undo { instance, transaction, force } => tool("ct_undo", json!({ "instance": instance, "transaction": transaction, "force": force })),
        Command::Preset { action } => match action {
            PresetAction::List { plugin, query } => tool("ct_preset", json!({ "action": "list", "plugin": plugin, "query": query })),
            PresetAction::Read { plugin, name } => tool("ct_preset", json!({ "action": "read", "plugin": plugin, "name": name })),
            PresetAction::Load { instance, name } => tool("ct_preset", json!({ "action": "load", "instance": instance, "name": name })),
            PresetAction::Save { instance, name } => tool("ct_preset", json!({ "action": "save", "instance": instance, "name": name })),
        },
        Command::Render { with, input, out, tail, sample_rate, overwrite } => {
            let audio = match &input {
                Some(p) => {
                    let mut a = wav::read(p)?;
                    let n = a.len() + (tail.clamp(0.0, 60.0) * a.sr) as usize;
                    a.l.resize(n, 0.0);
                    a.r.resize(n, 0.0);
                    Some((p.display().to_string(), a))
                }
                None => None,
            };
            let job = with.job(audio, sample_rate)?;
            let (sound, mut v) = job.run(full);
            if let (Some(path), Some(a)) = (out, sound) {
                wav::write(&path, &a, overwrite)?;
                v["path"] = path.display().to_string().into();
            }
            Ok(v)
        }
        Command::Analyse { file } => Ok(view::report(&wav::read(&file)?.report(), full)),
        Command::Compare { before, after } => {
            let (a, b) = (wav::read(&before)?.report(), wav::read(&after)?.report());
            Ok(json!({ "before": view::report(&a, full), "after": view::report(&b, full), "difference": view::difference(&ct_analysis::compare(&a, &b), full) }))
        }
        Command::Screenshot { with, out, light, scale } => {
            let mut with = with;
            with.seconds.get_or_insert(2.0);
            let job = with.job(None, 48_000)?;
            shot::save(&job, find::plugin(&with.plugin)?, with.preset.as_deref(), !light, scale.clamp(0.5, 4.0), &out)?;
            Ok(json!({ "path": out.display().to_string() }))
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Command::Mcp { out_dir } = cli.command {
        let dir = out_dir.unwrap_or_else(|| paths::home().join("Renders"));
        return match mcp::serve(dir) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("common-tone mcp: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let json = cli.json;
    let (text, code) = match run(cli) {
        Ok(v) if json => (format!("{v:#}\n"), ExitCode::SUCCESS),
        Ok(v) => (show::show(&v), ExitCode::SUCCESS),
        Err(e) if json => (format!("{:#}\n", json!({ "error": e.to_json() })), ExitCode::FAILURE),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    // `print!` would panic when the reader has gone, as in `common-tone list | head`.
    let _ = std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes());
    code
}
