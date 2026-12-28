# 1. The shared machinery: how one tool holds several engines

28 December 2026. Read only; nothing in the repository was changed, built or run. Paths without a start are under `Technical/crates/`. Line numbers are from 03:40 UTC. Other teams are editing, so lines may move by a few.

How sure a statement is: **[code]** read in our code or in the source of the CLAP to VST3 wrapper (0.18.0, MIT, unpatched copy). **[counted]** my scripts over the sources, in `(temporary folder)/work/`. **[snippet]** seen only in a web search digest; the pages themselves were blocked here. **[design]** my proposal.

## The answer in short

1. **Do not merge the old plugins. Put them side by side behind one list of host controls.** Each mode of a tool is a complete old plugin: its own controls, presets, movement, picture and code, unchanged. A new thin layer holds the mode, maps at most 63 host controls to the chosen mode and swaps engines.
2. All 70 processors stay as they are. The 1,690 bank presets and 587 essentials keep their files and need no conversion. A test can demand that an engine in a tool sounds **bit for bit** like the old plugin.
3. Changing knob names at run time is allowed in CLAP and VST3. **Whether Live and Push follow is not known.** Our research says nothing about it, and one report says Live ignores it while a set is loading [snippet]. So the design does not depend on it: a control keeps one name for life wherever the sum fits.
4. The sum fits in 13 of the 17 tools with modes. It does not fit in Digital Synth, Texture Synth, EQ, and Filter with Tracer.
5. Every plugin can become a tool with one mode on the first day. Merging then happens one tool at a time and the build never breaks.

---

## 1. How a plugin is defined today

| Part | Where | What it says |
|---|---|---|
| `PluginDef` | `ct-core/src/def.rs:73-93` | short name, name, kind, family, guide, controls (85), presets, bank (89), meters (90), sidechain (91), and **one** `new: fn() -> Box<dyn Processor>` (92) |
| `ParamSpec` | `ct-core/src/param.rs:39-50` | id, name (≤ 16 characters), range, unit, default, text, group, smoothing. A control's number is its position: `params!` makes constants 0, 1, 2 (`param.rs:423-431`) |
| Order | `def.rs:83-85` | the first eight are the macros |
| `Processor` | `ct-core/src/engine.rs:145-168` | `prepare`, `reset`, `process`, `latency`, `latency_for`, `tail` |
| What a processor sees | `engine.rs:85-98` | `Ctx` with smoothed values by position; its list is private (97) |
| `Engine` | `engine.rs:232-254` | runs one processor in pieces of ≤ 32 samples, with smoothing (306-336) and movement (385-440) |
| State | `ct-core/src/shared.rs:87-120` | values, edits for the host, undo, meters, movement, recorder, agent status |
| Presets | `def.rs:56-62`, `ct-core/src/library.rs:22-32` and `76-117` | by control id; read once per process per short name |
| Meters | `def.rs:65-71`, `ct-core/src/viz.rs:11-12` | 64 numbers and 4 curves per instance, by position |
| Picture | `ct-ui/src/lib.rs:17-23`, `ct-ui/src/hero.rs:14` | `Plugin { def, hero, hero_params }`; the picture reads values by position (`hero.rs:69`) |

**What assumes one engine per plugin** [code]

| Assumption | Where |
|---|---|
| One `new` | `def.rs:92`, called at `engine.rs:267`, `ct-bridge/src/offline.rs:75`, `ct-bridge/src/instance.rs:858` |
| One engine per instance, built again at every activation | `ct-plugin/src/audio.rs:60` |
| One fixed list of values | `shared.rs:88`, `143`; `ct-plugin/src/main_thread.rs:83` |
| Host number = position | `main_thread.rs:143-146`, `197`, `223`, `361-363`; repeated in `ct-loader/src/rack.rs:16` |
| Smoothing goes through **all** controls in every piece | `engine.rs:306-309` |
| Undo is a list of all values without a mode | `ct-core/src/history.rs:7-10`, `112-116` |
| Movement targets are positions, saved by id | `ct-core/src/movement.rs:110-116`, `303` |
| Pressure and slide targets are choice lists of each instrument | `ct-core/src/touch.rs:7-82`; the lists of all 13 instruments I compared differ |
| Saved state belongs to one short name, others are refused | `def.rs:109-131` |
| Colour and rest depend on one family | `ct-ui/src/editor.rs:187`, `engine.rs:498` |
| Window laid out once | `editor.rs:41-91`, `155`; fixed size `ct-plugin/src/window.rs:87` |
| Latency change means a restart of the whole engine | `audio.rs:213-224` then `audio.rs:54-60` |
| Kits, loader, agents, tests find a plugin by short name | `ct-kits/src/lib.rs:31`, `ct-loader/src/catalog.rs:30-39`, `ct-agent/src/find.rs:14-25`, `ct-test/src/lib.rs:626` |

Two things already help. Large tables are kept once per process, not per instance (`LazyLock` or `OnceLock` in 17 plugins), and no plugin starts a thread of its own [counted].

---

## 2. What a host allows when a mode changes

**CLAP** [code, `clap/ext/params.h` lines 305-342]

| What changes | Allowed while playing |
|---|---|
| Value (`RESCAN_VALUES`), text of a value (`RESCAN_TEXT`) | yes, at once |
| Name, page name, hidden (`RESCAN_INFO`) | yes, at once |
| Lowest and highest value, stepped or not, adding or removing a control (`RESCAN_ALL`) | **only while switched off** |

**VST3** [code, `ivsteditcontroller.h:116-147`]: `kParamTitlesChanged` covers names, units, defaults, step counts and flags. `kParamValuesChanged` covers values.

**Our wrapper** [code, `wrapasvst3.cpp`]

- `RESCAN_INFO` sends both VST3 messages (1757-1762, 1795) and copies **only the long name** (1770-1790). The short name, the default, the step count and "hidden" stay as they were when the plugin was opened (`detail/vst3/parameter.cpp:95-132`). A double-click in the host would still return to the old mode's default.
- The unit is always empty (`parameter.cpp:100`). The unit lives in the value text, which is asked for fresh. **Unit and range can therefore follow the mode without any host message**, as long as the host sees 0 to 1. Ours already do (`main_thread.rs:163-173`).
- Only the last value per control and block arrives (`detail/vst3/process.cpp:369-396`).
- A choice list is sent as position / (entries − 1) (`detail/vst3/parameter.h:60-81`), so a later entry shifts old automation.
- An Audio Unit host gets new names too (`wrapasauv2.cpp:679-732`).

**Live and Push**

| Question | What we know |
|---|---|
| Does Live show a changed name after `kParamTitlesChanged`? | **Unknown.** `Inputs/research` has no line on it [counted: no match for the flag or for renaming]. |
| While a set is loading? | A developer reports that Live ignores the message when it is sent from inside state loading; sending it again on activation helped [snippet, Steinberg forum topic 1001494] |
| Together with a latency change? | A crash in Live 10 is reported when both were sent in one call; it stopped when they were split [snippet, JUCE forum topic 40216] |
| Many single edits after a preset | Ableton says each one goes through Live's mapping and that this causes lag; they advise one `kParamValuesChanged` [snippet, ableton.github.io, "VST3 preset recall lag"] |
| Push | Shows the panel's controls in eights, in our order [`Inputs/research/14_live_native_integration.md`, itself a snippet]. Changed names: unknown |
| More than 64 controls | Panel opens empty (`Inputs/research/01_platform.md:78`) |
| Precedent | Live's own Meld has two macros per engine whose meaning follows the engine type [snippet, report 14] |

**The test that decides it** takes about 15 minutes with Live and a Push: a one-mode plugin that renames a control on a button, on load, and by automation; look at the panel, the automation lane, a mapped Rack macro and Push. It needs the owner's computer.

---

## 3. Three designs

### A. One long flat list, one big processor
All controls of all engines in one `params!` table of ≤ 63, one processor that passes them on.

### B. 63 numbered slots that hold the values
Slot 12 is "Ratio" in one mode and "Warp" in the next. The value sits in the slot.

### C. Whole engines behind a fixed host list (recommended)
Each mode keeps a complete old plugin with its own values. The tool has a table: host control → control of the chosen mode. A row can have one name for ever, or take the name of what stands behind it.

| | A. Flat list | B. Slots hold values | C. Whole engines behind a list |
|---|---|---|---|
| Edits to old engines | positions change in every `c.get(X)`, picture and meter; 70 processors, 430 `h.p(..)` calls in pictures [counted] | all of them, and new texts | **none** |
| Fits 63 | 13 of 17 tools | always; EQ must leave one control out (64) | always; EQ must leave one control out (64) |
| Host values after a change | unchanged | slot keeps 0.7, which now means something else: random sound | new mode's own values, host is told to read again |
| Coming back to a mode | as left | lost | as left |
| Presets | 1,690 to convert | 1,690 to convert | **as they are** |
| Proof of same sound | needs a tolerance | needs a tolerance | bit for bit |
| Weak point | impossible for the large synths | loses settings | names may have to change in four tools |

### Host controls needed per tool [counted from the `params!` tables, mode control included]

"Permanent": every different control id has its own number and name for life. "Following": the list is reused and names follow the mode. Tools with a star contain a plugin that has no agreed home yet.

| Tool | Modes | Permanent | Following | Latency of the modes, samples at 48 kHz |
|---|---|---|---|---|
| Synth | 3 | 59 | 37 | not measured |
| **Digital Synth** (6 engines) | 6 | **130** | 43 | not measured |
| Digital Synth with Mosaic* | 7 | **138** | 43 | not measured |
| **Texture Synth** (5 engines) | 5 | **74** | 29 | not measured |
| Texture Synth with Tether* | 6 | **88** | 29 | not measured |
| Strings (bowed, plucked*) | 2 | 43 | 27 | not measured |
| Bells & Mallets (struck, bowls*) | 2 | 40 | 26 | not measured |
| Drive | 4 | 45 | 21 | 82, 158, 127, 83 |
| **EQ** (EQ, resonance) | 2 | **74** | **64** | 0, 2048 |
| **Filter** with Tracer* | 2 | **73** | 55 | 71, 82 |
| Compressor with Leveler* | 3 | 44 | 22 | 5, 0, 0 |
| Ducker (beat, spectral*) | 2 | 27 | 14 | 0, 2048 |
| Gate (gate, spectral*) | 2 | 27 | 19 | 48, 2048 |
| Reverb | 4 | 44 | 18 | 0, 0, 0, 4096 |
| Modulation | 4 | 62 | 31 | 0, 0, 0, 108 |
| Stutter | 2 | 60 | 49 | 16, 16 |
| Pitch | 3 | 38 | 18 | 1280, 0, 4 |
| Utility | 3 | 27 | 13 | 0, 0, 0 |
| Meter | 2 | 20 | 11 | 0, 0 |

Latencies are from `Outputs/performance/load.csv` (41 effects and the kick). Limit of this count: two engines can use one id for different things. Among ids that several modes share, 15 carry different names and 43 a different kind of knob (all plugins without a home counted in). A person must look at each; Modulation (62) and Stutter (60) have little air.

**Rule [design]:** use permanent names wherever they fit. Then an automation lane never changes its meaning, and nothing depends on Live. The first eight are the exception that is worth it: they get **one name per tool** ("Drive, Character, Tone, Motion, Noise, Dynamics, Output, Mix") and each mode decides what stands behind it, with the detail in the value text ("Character: 15 ips"). The name never changes, so this too is safe in every host.

For the four that do not fit: see part 9.

---

## 4. The recommended design in detail

### 4.1 The mode control
- A choice list with **room**: 16 host positions (8 for tools with up to 5 modes), of which only the first few are in use. Unused positions read "(none)" and do nothing. A mode added later does not shift old automation.
- Host number 990 in every tool. Other numbers: 1000, 1010, 1020 and so on (`docs/HYPERPLAN.md:284`).
- Ninth in the list, so it opens Push's page 2, before Touch. In the window it is a row of large tabs. It does not take one of the eight macros.
- It can be automated. Within one block the shell applies it **before** all other changes, because only the last value per block arrives and the order of equal times is not promised.

### 4.2 The other host controls
- All 0 to 1 when a row leads to controls of different kinds; stepped only when every target has the same number of steps. This never changes after the release, so CLAP's "only while switched off" case never occurs.
- A row may lead nowhere in a mode. It then reads "-" and does nothing.
- `carry: true` marks rows whose value goes along: Mix, Output, Level, Attack, Release, Glide, amount of pressure and slide. The value goes along in real units and is held inside the new range. **Not** the targets of pressure and slide, because the lists differ.
- Controls that are in no row are still in the window, in presets, in sessions, for agents and for movement. They only cannot be automated by the host. These are called deep controls.

### 4.3 What happens when the mode changes

| | |
|---|---|
| **Automation** | Permanent rows of other modes keep running and touch nothing. Following rows now drive the new control. The host is asked once to read all values again; no single edits are sent |
| **Movement** | Belongs to the mode, with its own 16 routes. When a mode is opened for the first time since the last preset or session was loaded, LFOs, steps, recording and every route on a carried row go along |
| **Pressure and slide** | Each instrument mode keeps its own targets; the amounts go along |
| **Undo, redo, A/B** | One list per tool. Each entry also holds the mode, so undo after a mode change returns mode and sound. A/B can compare two modes |
| **Sessions** | Format 2 holds the mode, its values, and the values of other modes that were changed (4.6) |
| **Presets** | Stay in their engine's file. The tool shows all of them together with a mode tag. Loading one sets the mode. Five names occur twice inside a tool today: Square root, Glass whistle, Sub waits for the kick, Glacier, Three against four. One of each pair needs a new name |
| **Agents** | A description lists the modes and the controls of one of them. A change may contain `"mode": "tape"`, applied first. An id of another mode is refused with a hint which mode has it |
| **Meters and picture** | Meter positions mean something else per mode, so they are cleared. The window shows the picture and layout of the new mode at the size of the largest one |

### 4.4 The change itself, step by step
1. **Any thread:** store the wanted mode, copy the carried values (at most 63 numbers, no lock, no memory).
2. **Main thread,** at the next call (20 ms timer in the wrapper on Windows, `detail/os/windows.cpp:139`): undo entry, movement that goes along, tell the host to read names, texts and values, order the engine.
3. **Builder thread,** one per loaded library: `Engine::new`, `prepare`, the silent run-in of `audio.rs:41-52`. We already have a thread that ends cleanly before the library is unloaded (`ct-bridge/src/server.rs:49-79`, called at `ct-plugin/src/entry.rs:22-27`); the builder follows the same pattern.
4. **Audio thread:** takes the finished engine from a queue. It first replays pedal, held notes in the order played, bends, pressure and slide. It runs the new engine silently for its own latency, then fades over 30 ms: equal power for instruments, straight for effects. The old engine gets no new notes.
5. The old engine goes back through a queue and is taken apart by the builder.

Until step 4 the old mode keeps sounding with its own values, so nothing jumps while the engine is being built. How long `prepare` takes is **not measured**; it must be before a limit is set.

- **Drums and other struck sounds:** replaying held pads would hit them again. `strike: false` turns the replay off for Drum Kit, Kick and Hand Drums.
- **Released notes that still ring** are cut by the 30 ms fade. Letting them ring would cost two engines for seconds. Not in the first version.
- **Export:** a host renders faster than real time, so a builder thread would be late in song time. The plugin must learn that it is an export (`clap.render`; the wrapper passes it on at `wrapasvst3.cpp:456-470`; we do not offer it yet, `main_thread.rs:40-54`) and then build at once in place.

### 4.5 Cost of modes that are not in use
- **Processor: nothing.** Only one engine exists, two for 30 ms.
- **Memory:** values, movement and recorder of an unused mode are a few kB. The large parts are shared by the tool: the edit queue (4,096 entries, 64 kB) and the scopes (5 × 8,192 values, 160 kB) (`shared.rs:147`, `viz.rs:59-63`). Today they exist once per `Shared`, so they must move to a common part, or seven modes would take 1.6 MB.
- This matters: at 48 kHz Scatter and Slowtime keep a recording of 16.8 MB each (`plugins/slowtime/src/tape.rs:35-38`, 33 s), Cloudbank 16.8 MB (`plugins/cloudbank/src/cloud.rs:97-101`), Satchel 8.4 MB (`plugins/satchel/src/punch.rs:75-78`). Worked out from the code, not measured.
- Instruments never rest today (`engine.rs:498`: effects only). That is row 5 of the plan (`HYPERPLAN.md:287`), and it is needed before a set holds many synths.

### 4.6 Saved state, format 2

```json
{ "format": 2, "tool": "drive", "mode": "tape",
  "params": { "drive": 6.0, "wow": 0.2 }, "movement": {},
  "others": { "clipper": { "params": { "ceiling": -1.0 } } } }
```
Values stay in real units by control id, as now. Unknown modes and controls are kept and written back. Nothing was released, so format 1 needs no reader.

### 4.7 Latency

| Way | For | What happens |
|---|---|---|
| **Same for all modes:** shorter modes are delayed to the longest | Drive (158 = 3.3 ms), Modulation (108 = 2.3 ms), Stutter (16), Compressor (5), Filter (82) | changing the mode has no gap |
| **Each mode its own** | Reverb (0 or 4096), Pitch (1280, 0, 4), Ducker, Gate and EQ (up to 2048) | the host restarts the plugin 0.33 s after the change (`audio.rs:213-224`), a short gap in the sound |

Padding every mode by 27 to 85 ms would make these tools unusable for playing, so they keep their own. To lose nothing in the restart, the running engine is parked in `deactivate` and taken up again in `activate` when the sample rate is the same and less than two seconds have passed. Names and latency are announced at different times because of the reported crash in part 2.

---

## 5. New types and changed functions

Names are proposals; `ct-` becomes `oa-` in the move (part 8).

### 5.1 `ct-core/src/tool.rs` (new): what a tool is

```rust
/// One way a tool can work: a complete engine with its own controls and presets.
pub struct Mode {
    /// Saved in sessions. Fixed for ever after the first release.
    pub id: &'static str,              // "tape"
    pub name: &'static str,            // "Tape", at most 16 characters
    pub engine: &'static PluginDef,    // the old definition, unchanged
}

/// One number the host knows.
pub struct Slot {
    pub host: u32,                     // 1000, 1010, .. fixed for ever
    /// `Some`: the same name in every mode. `None`: the name of the control behind it.
    pub name: Option<&'static str>,
    pub page: &'static str,
    /// The value goes along when the mode changes.
    pub carry: bool,
    /// Control id per mode, in the order of `ToolDef::modes`.
    pub to: &'static [Option<&'static str>],
}

pub enum Delay {
    /// Every mode is delayed to this many samples at the given rate.
    Same(fn(f32) -> usize),
    /// Each mode has its own; the host restarts the plugin after a change.
    Each,
}

pub struct ToolDef {
    pub slug: &'static str,            // "digital-synth"
    pub name: &'static str,            // "Digital Synth"
    pub kind: Kind,
    pub family: Family,
    pub tagline: &'static str,
    pub guide: &'static str,
    pub modes: &'static [Mode],
    /// Host positions of the mode control: 16, 8, or 0 for a tool with one mode.
    pub room: u8,
    /// Empty: one mode, all its controls in their order.
    pub slots: &'static [Slot],
    pub delay: Delay,
    /// Held notes start again in the new mode.
    pub strike: bool,
}
impl ToolDef {
    pub const MODE: u32 = 990;
    /// A tool made of one engine, with nothing else to write.
    pub const fn single(slug: &'static str, name: &'static str, engine: &'static PluginDef) -> Self;
    pub fn clap_id(&self) -> String;                          // "org.openata.digital-synth"
    pub fn host_name(&self) -> String;                        // "Openata Digital Synth"
    pub fn sidechain(&self) -> bool;                          // any mode uses one
    pub fn wiring(&self) -> &'static Wiring;                  // ids turned into positions, once per process
    pub fn library(&self) -> Vec<(usize, &'static Entry)>;    // mode and preset
    pub fn preset(&self, name: &str) -> Option<(usize, &'static Entry)>;
    pub fn problems(&self) -> Vec<String>;                    // for the test battery
}
/// `to[mode][slot]` and `back[mode][control]`.
pub struct Wiring { pub to: Vec<Vec<Option<u16>>>, pub back: Vec<Vec<Option<u8>>>, pub steps: Vec<Option<u32>> }
```

`slots` uses ids, not positions, like the presets do. So a control can move inside its engine without breaking a tool.

### 5.2 `ct-core/src/state.rs` (new): one running tool

```rust
pub struct ToolState {
    pub def: &'static ToolDef,
    parts: Box<[Arc<Shared>]>,         // one per mode
    wanted: AtomicU32,
    pub sounding: AtomicU32,
    pub common: Arc<Common>,
}
impl ToolState {
    pub fn new(def: &'static ToolDef) -> Arc<Self>;
    pub fn mode(&self) -> usize;
    /// The controls of the chosen mode. Window, agents and pictures use this.
    pub fn now(&self) -> &Arc<Shared>;
    pub fn part(&self, mode: usize) -> &Arc<Shared>;
    /// Any thread, no lock, no memory. False if already there or not a mode.
    pub fn turn_to(&self, mode: usize) -> bool;
    /// Main thread, after `turn_to`: undo entry, movement that goes along. True if the host must read again.
    pub fn settle(&self) -> bool;
    // The host's view.
    pub fn store_host(&self, host: u32, v: f64) -> bool;
    pub fn host_value(&self, slot: usize) -> f64;
    pub fn host_name(&self, slot: usize) -> &'static str;
    pub fn host_text(&self, slot: usize, v: f64) -> String;
    pub fn host_parse(&self, slot: usize, text: &str) -> Option<f64>;
    // Sounds.
    pub fn sound(&self) -> Sound;
    pub fn apply(&self, label: &str, sound: &Sound, preset: Option<&str>);
    pub fn undo(&self) -> Option<String>;
    pub fn redo(&self) -> Option<String>;
    pub fn toggle_ab(&self);
    pub fn save(&self) -> serde_json::Value;                  // format 2
    pub fn load(&self, v: &serde_json::Value) -> Result<(), String>;
}
```

### 5.3 `ct-core/src/player.rs` and `bench.rs` (new): sound and building

```rust
/// Runs a tool. Takes the place of `Engine` for hosts, tests, agents and the loader.
pub struct Player { /* tool, engine, mode, leaving engine, fade, hands, delay lines */ }
impl Player {
    pub fn new(tool: Arc<ToolState>, sr: f32) -> Self;        // builds; never on the audio thread
    /// Same arguments as `Engine::process`.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], sidechain: Option<(&[f32], &[f32])>,
                   events: &[Timed], transport: Transport, out: &mut Vec<Timed>);
    pub fn rest(&mut self, l: &mut [f32], r: &mut [f32], sidechain: Option<(&[f32], &[f32])>, transport: Transport) -> bool;
    pub fn latency(&self) -> usize;
    pub fn tail(&self) -> f32;
    pub fn is_quiet(&self) -> bool;
    pub fn reset(&mut self);
    /// Exports and tests: build a new engine at once, in place.
    pub fn at_once(&mut self, yes: bool);
}
/// What the fingers are doing, so that a new engine can join in. Fixed size.
struct Hands { /* velocity and order per key and channel, bend, pressure, slide, pedal */ }
impl Hands {
    fn note(&mut self, n: &Note);
    fn replay(&self, out: &mut Vec<Note>);
}
// bench.rs
pub fn order(tool: &Arc<ToolState>, sr: f32);                 // main thread; the newest wish wins
pub fn shutdown();                                            // before the library is unloaded
```

### 5.4 Changed in what exists

| Now | Then |
|---|---|
| `Shared { viz, edits, history, agent, revision, blocks, capture, captured, waker, unsaved, .. }` (`shared.rs:87-120`) | these move to `pub struct Common`; `Shared` holds `common: Arc<Common>` and `mode: u8` and has `impl Deref for Shared { type Target = Common; }`. So `sh.viz`, `sh.edits`, `sh.agent` still compile in all 70 plugins |
| `Shared::new(specs) -> Self` | stays, with a `Common` of its own; new `Shared::part(specs, mode: u8, common: Arc<Common>) -> Self` |
| `AgentStatus::touched` (`shared.rs:47`) | moves to `Shared` (one time per control): 5 lines in `ct-bridge` and `ct-ui` |
| `enum Edit { Begin(u16), Set(u16, f32), End(u16) }` (`shared.rs:26-30`) | `Edit { mode: u8, what: What }`, with `What::Mode(u8)` added |
| `Sound { knobs, movement }` (`history.rs:7-10`) | plus `mode: u8`; undo, redo and A/B move to `ToolState` |
| `Engine::new(def, shared)` (`engine.rs:262`) | same signature, but it starts with `shared.movement()`. This also mends a fault, see part 11 |
| `Engine` | new `fn draw_to(&mut self, viz: Arc<Viz>)`, so that a leaving engine does not draw over the new one |
| `Ctx` (`engine.rs:85`) | new `pub fn part(&mut self, from: usize, len: usize, f: impl FnOnce(&mut Ctx))`: runs an inner engine on a stretch of the list, for tools made of stages (Utility, Guitar FX) |
| `Viz` | new `pub fn clear(&self)` |
| `ParamSpec` | new `room: u8` and `const fn room(self, n: u8) -> Self`: spare positions for lists that will grow (`HYPERPLAN.md:285`) |
| `ct_ui::Plugin` | stays as the face of one engine. New `pub struct Tool { pub def: ToolDef, pub faces: &'static [&'static Plugin] }` |
| `Editor::new(plugin, shared, prefs)` (`editor.rs:153`) | `Editor::new(tool: &'static Tool, state: Arc<ToolState>, prefs: Prefs)`; `fn layout(p: &Plugin, first: &[usize]) -> Layout`, so that the window's big knobs are the tool's first eight |
| `apply_param(&Shared, e)` (`main_thread.rs:182`), `send_edits(&Shared, out)` (195) | take `&ToolState` |
| `Audio::deactivate` (`audio.rs:88`) | parks the `Player` in `Main`; `activate` (54) takes it up again |
| `ct_registry::all() -> &[&Plugin]` | `&[&Tool]`, plus `engines()` for tests and measuring |
| `ct_test::standard(&Plugin)` | stays for engines; new `ct_test::tool(&'static Tool)` and `Rig::tool(..)` |

---

## 6. From old plugin to engine, and how to prove the sound

**Yes: keep each crate and its tests.** An old plugin crate becomes an engine crate. What changes inside is its folder, its name in `Cargo.toml` and in the test, `slug`, `name`, and the texts that say its brand: 163 strings in 76 files [counted]. All 70 crates have exactly one processor, a test with the common battery, and none depends on another plugin [counted].

**A new crate per tool** holds little more than a table:

```rust
pub static TOOL: Tool = Tool {
    def: ToolDef {
        slug: "drive", name: "Drive", kind: Kind::Effect, family: Family::Colour, tagline: "..", guide: "..",
        modes: &[
            Mode { id: "drive",   name: "Drive",   engine: &oa_engine_drive::PLUGIN.def },
            Mode { id: "tape",    name: "Tape",    engine: &oa_engine_tape::PLUGIN.def },
            Mode { id: "lofi",    name: "Lo-fi",   engine: &oa_engine_lofi::PLUGIN.def },
            Mode { id: "clipper", name: "Clipper", engine: &oa_engine_clipper::PLUGIN.def },
        ],
        room: 8,
        slots: &[
            Slot { host: 1000, name: Some("Drive"),     page: "Macros", carry: true,  to: &[Some("drive"), Some("drive"), Some("drive"), Some("drive")] },
            Slot { host: 1010, name: Some("Character"), page: "Macros", carry: false, to: &[Some("character"), Some("speed"), Some("bits"), Some("knee")] },
            // ..
        ],
        delay: Delay::Same(|_| 158), strike: false,
    },
    faces: &[&oa_engine_drive::PLUGIN, &oa_engine_tape::PLUGIN, &oa_engine_lofi::PLUGIN, &oa_engine_clipper::PLUGIN],
};
```
17 tools have one engine and need only `ToolDef::single(..)`. 17 have several and need a table. Sampler is new.

**Exceptions.** Utility and Guitar FX are not a choice but a chain: level, width and low end are wanted together. There the tool has one mode whose processor runs the old ones after each other through `Ctx::part`. Same for the resonance softening in EQ, if it stays there.

**The proof, in three layers**

1. **Before anything moves:** render every preset of every old plugin once and keep a fingerprint of the samples (2,277 lines of text). After the move the same computer must give the same fingerprints. Limit: **identical**. On another computer or compiler, compare the sound itself: difference at most **-100 dB** of the preset's own level [design; to be tuned on the first run].
2. **In every test run:** old way (`Engine` with the engine's definition) against new way (`Player` with the tool in that mode), all presets, same notes and input. Limit: **every sample identical**, after taking off the added delay, which is a whole number of samples. A tolerance is not needed, because the same code gets the same numbers. If it fails, something is wired wrongly.
3. **Host path:** set each host control to 0, 0.37 and 1 and compare with setting the engine's control directly: same stored number. For chains, neutral stages must leave the sound within **-120 dB**.

**Tests for the change itself** (all pairs of modes; Digital Synth has 30)

| Check | Limit |
|---|---|
| Click while a chord or music plays | below -45 dB (`HYPERPLAN.md`, section 10, "change of engine") |
| Memory taken or freed on the audio thread | none, with the existing counter (`ct-test/src/lib.rs:578-609`) |
| Held chord | same keys sound in the new mode; key up ends them; pedal, bend and pressure still hold |
| There and back | every control and movement as before |
| Unused modes | under 100 kB each; the tool costs no more processor time than its engine alone, within 2 % |
| 200 changes in ten seconds | newest wish wins, no engine left behind |
| Table | at most 63 host controls, numbers and targets as in `ids.lock`, names ≤ 16 characters, carried rows have the same unit |

---

## 7. What changes around it

| Part | Change | Files |
|---|---|---|
| **Registry** | `sync_registry.py` reads `tools/` instead of `plugins/` and also lists engines. The order in the list decides the Audio Unit numbers | `scripts/sync_registry.py`, generated `ct-registry` (2), `ct-suite/build.rs:7` (allows no hyphen in a short name today) |
| **Kits** | 217 chain entries in 28 kits: `"reel: X"` becomes `"drive: X"`; the preset decides the mode. 4 tracks would hold the same tool twice (reel with shear in two, reel with keepsake, ride with squeeze); allowed, but `sidechain` is keyed by short name (`ct-kits/src/lib.rs:37`), so it needs the position too. Only 2 sidechains exist, neither in those tracks | `kits.json`, `ct-kits/src/lib.rs`, `examples/kits.rs`, `docs/KITS.md` (made by the example) |
| **Loader** | `param_id` returns `slot.host` (`rack.rs:16`); macros from the first eight slots (169, 211); `state` writes format 2 (36); the plugin id follows the new name by itself (23); presets carry their mode; pictures per mode | `rack.rs`, `catalog.rs`, `vstpreset.rs`, `pictures.rs`, `library.rs`, `probe.rs`, `ui.rs`, `main.rs`, 14 files of the crate name the suite |
| **Installer** | Names of files, folders, vendor, identifiers (`packaging/parts.json`); the Audio Unit part drops from 70 bundles to 35 | 14 in `packaging` without its tests, 10 tests, 5 scripts, 2 workflows |
| **Agent tools** | Catalogue lists tools with their modes; `describe` takes a mode; `change` takes `"mode"`; handles are `drive-7f3a2c`; searching "FM" must find Digital Synth in mode FM; `render` and `shot` take a mode | `ct-bridge`: `instance, change, view, offline, movement`; `ct-agent`: `find, tools, render, shot, show`; tests of both |
| **Evaluation** | Keeps measuring engines; reports one page per tool | `ct-evaluate/src/reference.rs:18-33` names 13 engines |
| **Max for Live** | 19 light versions end in `_m` (`Technical/m4l/devices`), not 18. Same name + Lite: ember_m and keepsake_m both become Drive Lite; hollow_m and weather_m both become Texture Synth Lite | `m4l/devices/*_m`, `builder`, `ROSTER_M4L.md`, `Outputs/max_for_live` |
| **Screenshots** | 140 files, one dark and one light per old plugin. New names `drive_tape_dark.png` | `Outputs/screenshots`, `ct-test` 626-627, `pictures.rs` |
| **Documents** | `PLUGIN_GUIDE` gets a chapter on tools; `ROSTER`, `KITS`, `AGENTS_GUIDE`, `LOADER`, `EVALUATION`, `KNOWN_FAULTS`, `HYPERPLAN` name many old brands | 15 files in `docs` name shared crates, 11 name the suite; 70 `NOTES.md` |

---

## 8. One naming scheme for everything

| Thing | Scheme | Example |
|---|---|---|
| Short name of a tool (`slug`) | lowercase words with hyphens, never changed after release | `digital-synth` |
| Name in hosts | "Openata " + name | Openata Digital Synth |
| CLAP id; the VST3 id is computed from it | `org.openata.<slug>` | `org.openata.digital-synth` |
| Audio Unit | maker `Opnt`, code computed from the short name as now | |
| Host control numbers | mode 990; others 1000, 1010, .. | |
| Tool folder and crate | `Technical/tools/<slug>`, `oa-tool-<slug>` | `tools/drive` |
| Engine folder and crate | `Technical/engines/<engine>`, `oa-engine-<engine>` | `engines/tape` |
| Shared crates | `Technical/crates/oa-<part>` | `oa-core`, `oa-ui` |
| Preset key everywhere (kits, loader, agents) | `<slug>: <preset>` | `drive: Warm glue` |
| Light version | folder `m4l/devices/<slug>-lite` | Openata Drive Lite |
| Files | `Openata.vst3`, `Openata.clap`, `Openata_<slug>.component` | |
| Programs | `openata`, `openata-agent`, `openata-camera` | |
| User folder, switches | `Openata`, `OPENATA_HOME`, `OPENATA_AGENT` | |
| Screenshots | `<slug>_<mode>_<dark or light>.png` | |

The test that forbids hyphens (`ct-test/src/lib.rs:370`) and the check in `ct-suite/build.rs:7` must allow them. The agent already cuts the handle at the **last** hyphen (`ct-agent/src/find.rs:16`), so hyphens are safe there. `oa-tool-` and `oa-engine-` are needed because engine, tool and shared crate would otherwise collide (drive, filter, meter).

**All 70 engines.** A star marks a plugin without an agreed home; my place for it is only a suggestion, chosen because it fits by size and kind. The team that decides the grouping has the last word. Sampler is new and not listed.

| Tool | In hosts | Old → engine folder (mode) |
|---|---|---|
| `synth` | Openata Synth | vesper → `analog` (Analogue), nettle → `bass` (Bass), wand → `lead` (Lead) |
| `digital-synth` | Openata Digital Synth | loom → `wavetable` (Wavetable), sextet → `fm` (FM), bend → `phase` (Phase), compass → `vector` (Vector), partials → `additive` (Additive), pixel → `chip` (Chip), mosaic* → `multi` (Multi) |
| `texture-synth` | Openata Texture Synth | mist → `grains` (Granular), hollow → `drone` (Drone), thicket → `chaos` (Chaos), orbit → `terrain` (Terrain), weather → `weather` (Weather), tether* → `scanned` (Scanned string) |
| `electric-piano` | Openata Electric Piano | tine → `electric-piano` |
| `organ` | Openata Organ | drawbar → `organ` |
| `string-machine` | Openata String Machine | hearth → `string-machine` |
| `strings` | Openata Strings | rosin → `bowed` (Bowed), zither* → `plucked` (Plucked) |
| `winds-brass` | Openata Winds & Brass | reed → `winds` |
| `voice-synth` | Openata Voice Synth | vowel → `voice` |
| `bells-mallets` | Openata Bells & Mallets | anvil → `struck` (Struck), bowl* → `bowls` (Bowls) |
| `drum-kit` | Openata Drum Kit | rudiment → `drum-kit` |
| `kick` | Openata Kick | thud → `kick` |
| `hand-drums` | Openata Hand Drums | palm → `hand-drums` |
| `groovebox` | Openata Groovebox | satchel → `groovebox` |
| `drive` | Openata Drive | ember → `drive` (Drive), reel → `tape` (Tape), keepsake → `lofi` (Lo-fi), shear → `clipper` (Clipper) |
| `guitar-fx` | Openata Guitar FX | backline → `amp` |
| `eq` | Openata EQ | contour → `eq` (EQ), balm → `resonance` (Resonance) |
| `filter` | Openata Filter | sluice → `filter` (Filter), tracer* → `drawn` (Drawn) |
| `compressor` | Openata Compressor | squeeze → `compressor` (Single), press → `multiband` (Multiband), ride* → `leveler` (Leveler) |
| `ducker` | Openata Ducker | pump → `beat-duck` (Beat), berth* → `spectral-duck` (Spectral) |
| `gate` | Openata Gate | latch → `gate` (Gate), sieve* → `spectral-gate` (Spectral) |
| `de-esser` | Openata De-Esser | hush → `de-esser` |
| `limiter` | Openata Limiter | ceiling → `limiter` |
| `transient-shaper` | Openata Transient Shaper | snap → `transients` |
| `reverb` | Openata Reverb | clearing → `reverb` (Reverb), places → `rooms` (Rooms), lantern → `shimmer` (Shimmer), stillness → `freeze` (Freeze) |
| `delay` | Openata Delay | orchard → `delay` |
| `modulation` | Openata Modulation | sway → `chorus` (Chorus), spiral → `phaser` (Phaser), tide → `tremolo` (Tremolo), whirl → `rotary` (Rotary) |
| `stutter` | Openata Stutter | scatter → `repeats` (Repeats), slowtime → `half-time` (Half-time) |
| `pitch` | Openata Pitch | chorale → `harmoniser` (Harmoniser), twin → `doubler` (Doubler), skew → `shifter` (Shifter) |
| `vocoder` | Openata Vocoder | graft → `vocoder` |
| `resonator` | Openata Resonator | sympathy → `resonator` |
| `granular-fx` | Openata Granular FX | cloudbank → `cloud` |
| `utility` | Openata Utility | keel → `level` (stage), breadth → `width` (stage), footing → `low-end` (stage) |
| `meter` | Openata Meter | plumb → `meter` (Meter), yardstick → `reference` (Reference) |
---

## 9. Where the agreed grouping does not fit the machinery

| Tool | Reason in numbers | Way out |
|---|---|---|
| **Digital Synth** | Six engines have 129 different controls; all six share only 8 (attack, release, glide, level, touch). With permanent names 130 host controls, limit 63 | Names follow the mode (43 host controls), **if** the Live test passes. Otherwise split it: Wavetable Synth, FM Synth and Digital Synth for the rest. The owner himself gave "FM Synth" as an example of a good name |
| **Texture Synth** | 74 with five engines | Leave 11 seldom automated controls out of the host list (they stay in the window) |
| **EQ** | EQ alone has 63 controls (`plugins/contour`), so even a mode switch is one too many. Softening resonances is wanted **together with** an equaliser, not instead of it, and brings 2,048 samples of delay | Own tool "Resonance", or EQ without a mode. If it must be inside: the 8 "place" and 8 "threshold" controls become deep |
| **Utility** | Level, width and low end exclude each other as modes, but one uses them together | One chain, 31 controls, no mode |
| **Guitar FX** | A pedal board is a chain, too | Chain, with on and off per pedal |
| **Filter with Tracer** | 73; 32 of them are points of a drawn line | Points move into the saved data block (`HYPERPLAN.md:289`): 41 |
| **Groovebox** | 64 controls, 48 of them steps | Same: 16 remain. Loses automation of single steps |
| **Reverb, Pitch, Ducker, Gate** | Delay differs by 1,276 to 4,096 samples between modes | Accept a short gap when one changes to or from that mode |

---

## 10. Load on a small team

**Counted today:** 70 plugin folders with 544 files; 14 shared crates with 35,492 source lines; 177 files name the suite; 572 files contain a `ct-` or `ct_` name.

| Step | Who | Files | Can run beside |
|---|---|---|---|
| **0. Wait and freeze.** Running teams hand in. Fingerprints of all presets. The Live test for names | coordinator, owner | 0 changed | nothing |
| **1. Machinery** | one team, alone in the shared crates | new: `tool.rs`, `state.rs`, `player.rs`, `bench.rs`. Changed: `ct-core` 8 (`lib, def, engine, shared, history, library, param, viz`) and its `tests.rs`; `ct-plugin` 5 (`main_thread, audio, entry, window, lib`); `ct-ui` 4 (`lib, editor, controls, movement`); `ct-test` 1; about 23 files | nothing in plugins |
| **2. Everything becomes a tool with one mode** | same team | generated: 70 small tools through `single`. Changed: the other places that build an engine themselves: `ct-bridge/src/offline.rs`, `instance.rs`, `ct-agent/src/shot.rs`, `ct-loader/src/pictures.rs`, `rack.rs`, `ct-suite/examples/perf.rs` | nothing |
| **3. The big move:** folders, crate names, ids, suite name | coordinator with a script, in one go, **nobody else working** | 794 files, all by rule: 544 move with their plugin folder, 250 lie elsewhere (counted without `Inputs`) | nothing |
| **4. Proof with two tools:** Drive (four modes, same delay) and Reverb (four modes, own delay) | one team | 2 tool folders | 5a |
| **5a. Surroundings** | one owner each: loader; agent tools; packaging and workflows; Max for Live | as in part 7 | each other, 4 and 5b |
| **5b. The other 15 tools with modes** | up to 8 teams. A team owns `tools/<slug>` **and** the engines in it, so no folder has two owners | per tool: 1 new crate (4 to 5 files), and 2 to 7 engines whose texts are cleaned | each other |
| **5c. The 17 tools with one engine** | one team in passing | texts and pages only | 5b |
| **6. Kits, pictures, documents** | one team, after 5b, because kits need final preset names | `kits.json`, 140 pictures, about 15 documents | nothing |

Rules that keep teams apart: root `Cargo.toml`, registry, `kits.json`, `ROSTER.md` and `KNOWN_FAULTS.md` stay with the coordinator, as in `HYPERPLAN.md:166`. A tool team that needs a change in the machinery asks for it. The renaming (3) and the merging (5b) must not run at the same time, or every open change collides. If time is short, stop after step 3: the suite then has 70 plain-named tools that work, and merging can go on after the first release only for tools **not yet released**.

`HYPERPLAN` wave 1 (ids, format 2, data block, silent plugins, patched wrapper) touches the same files as steps 1 and 2. It should be **one** job, not two.

**Smallest useful order of merges:** Drive, Reverb, Compressor, Modulation, Ducker, Gate, Pitch, Stutter, Meter, Utility; then Synth, Strings, Bells & Mallets, Texture Synth, Filter; Digital Synth and EQ last.

---

## 11. Found on the way

1. **Movement probably stops after the host restarts a plugin** (other buffer size, other sample rate, changed latency). The audio thread empties the movement queue into the running engine (`engine.rs:389-395`). `activate` builds a new engine (`audio.rs:60`) that starts with none (`engine.rs:277`), and nothing sends it again: the only call in the shell is in state loading (`main_thread.rs:269`). The window would still show the movement. Read, not run. The new `Engine::new` in 5.4 mends it.
2. **Loading a preset in the window sends three messages per changed knob** to the host (`shared.rs:320-328`). Ableton names this pattern as the cause of lag in Live [snippet]. Better: store the values and send one "read again" when more than eight change.
3. The wrapper patch (`Technical/patches`, not built in yet) should get one more correction: copy short name and default along with the long name when names change (`wrapasvst3.cpp:1788`).

## 12. Not checked

- Nothing was built, run or heard. All Rust above is uncompiled.
- Live and Push: names that change, how often they may change, whether a list with 16 positions looks right, whether a plugin's request to read values switches automation off.
- How long each engine takes to build, and its real memory.
- Latency of the instruments: 12 have a function of that name, values not read. Only the kick is in the table, with 0.
- Whether two controls with the same id mean the same thing (up to 58 cases to look at, part 3).
- The web pages behind the snippets: forums.steinberg.net, forum.juce.com, community.native-instruments.com and ableton.github.io are blocked from here.
- The places I chose for the eight plugins without a home were chosen by size and kind, not by ear.

Sources of the snippets: [Steinberg forum 1001494](https://forums.steinberg.net/t/restartcomponent-kparamtitleschanged-during-session-recall/1001494), [JUCE forum 40216](https://forum.juce.com/t/bug-setlatencysamples-crashes-ableton-live-10-vst3-fixed/40216), [Ableton on preset lag](https://ableton.github.io/plugins/vst3-preset-recall-lag), [VST3 developer portal](https://steinbergmedia.github.io/vst3_dev_portal/pages/FAQ/Communication.html).
