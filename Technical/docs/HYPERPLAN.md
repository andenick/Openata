# Hyperplan: the next stage of Openata

First written on 28 December 2026 from research reports 08 to 22 for the famous instruments and effects ("legends"). **On the same day the work on two large catalogues, Komplete and iZotope, was merged into it** (reports 18 to 22 with their fact checks and a critic; every product stands in [COVERAGE.md](COVERAGE.md)). This is a plan. It changes nothing by itself.

**Which paper wins.** [REBUILD.md](REBUILD.md) and `tools.json` hold what the owner has decided since: the name Openata, 54 tools with plain names, and the waves 0 to 8. This plan follows them. Where they differ from this page, they are right. This page holds the legends, the catalogues, the framework work, the gates and **everything after the first release: waves 9 to 12**.

**How to read the status words**

| Word | Meaning |
|---|---|
| **done** | The code or file exists and its tests were reported as passing. It does **not** mean that anybody has heard it or opened it in Live |
| **running** | A team is working on it now. Do not start it a second time |
| **planned W9** | Does not exist. Wave 9 of section 4 |
| **undecided W12** | Does not exist, and the owner has not said that it shall |
| **reserve** | Planned only if a cheaper trial shows that somebody wants it |
| **refused** | We do not build it. The reason is in section 12 |

Marks on facts from outside: [read] the source itself was opened, [snippet] only a search result was seen, [memory] not checked. "08 §4.2" means report 08 in `Inputs/research`, section 4.2; those sections hold the links. Real product names appear here for study only (rule in section 9.4). **In brackets behind a tool stands the plugin of today**: Synth (vesper).

## Current work

Use [the development plan](STUDIO_PLAN.md) for the recovered Max build, Live 13 constraints, cross-host MIDI editor and next tests. The team assignments and dates below describe the earlier plans.

## 1. The aim, in six sentences

1. A musician who misses a famous instrument should find ours under a plain name, playable from Push pads, and know honestly how near it comes.
2. Most of those sounds belong into tools we already have, so we extend first; a new tool comes only after a test that could stop it.
3. Before any of that, the ground must hold: bend and slide per note in Live, knob numbers that never move, silent tools that cost nothing, and presets that people can find.
4. One catalogue generated from the code feeds every list, page, Rack and installer, so that 54 tools or more stay one collection and not 54 projects.
5. Every wave ends with the same measurement, and the numbers of section 4.13 decide whether it is finished.
6. Nothing counts as good until a person has heard it in Live, because so far nobody has heard any of it.

## 2. What exists

### 2.1 Counted

| What | Number | Status |
|---|---|---|
| Plugins, under their old names | 70: 41 effects and 29 instruments, three of which are drum instruments | done, never heard, never opened in Live. They become 50 of the 54 tools (REBUILD 3) |
| Presets | 2,277 in banks and essentials (REBUILD 5) | done, judged by numbers only |
| Kits | 28, with 111 tracks | done, balanced by measurement |
| Max for Live devices | 48 folders | done in our simulator, never opened in Max; repairs running |
| Formats | CLAP and VST3 built and checked on Linux, Windows builds for the day with Live; macOS and Audio Units only by the build service | running |
| First full evaluation, 28 December, 08:12 UTC | 70 plugins, 2,732 results with a target, **664 missed** ([SUMMARY](../../Outputs/evaluation/SUMMARY.md)) | done |

### 2.2 Being worked on by other teams

| Work | Status | What this plan expects from it |
|---|---|---|
| Fault repairs and preset corrections | running | The table "Wrong results: fix first" of [KNOWN_FAULTS.md](KNOWN_FAULTS.md) empty before wave 1 |
| Performance fixes | done, first round | Load table for all 70 ([PERFORMANCE.md](PERFORMANCE.md)) |
| Evaluation standard (`ct-evaluate`) | done, first full run | The gate of every wave, section 4.13 |
| Agent connection, camera program, Max repairs, installers, loader with Rack writer | running | Committed and green before wave 1 (REBUILD 9). Nothing of it has met a real Live |
| Day with Live, 29 December ([LIVE_DAY.md](LIVE_DAY.md)) | planned, tools ready | The answers that decide section 4.5 |
| World rhythms (reports 23 to 29) | running | Own plan. It adds **new** folders in `m4l/devices`; the shared Max files belong to the team Max of each wave |

### 2.3 What we do not know

- Whether per-note bend and slide work in Live. In a VST3 test host they do since `num_midi_channels` returns 16: bend, slide and pressure reach only their own note on all 29 instruments (`Technical/tools/vst3_mpe_host`). Live itself has not been tried.
- Whether a written Rack loads, whether Live counts the wrapper's helper parameters, whether notes reach an effect, and what Push shows.
- How anything sounds. Report 13 found that 90 of 102 famous sounds "play today". That was judged from descriptions. Read it as "a related preset exists". The same holds for every "present" in COVERAGE.md.

## 3. The catalogue of legends

The catalogues of today's makers have a page of their own, [COVERAGE.md](COVERAGE.md), with 225 products and the parts of five suites. This section holds the machines of the past. "Ours" is the tool where the sound lives, with the plugin of today in brackets. The evidence column says where the facts, numbers and links are.

### 3.1 Analogue

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Prophet-5, Pro-One | Synth (vesper) | extend: voices that move voices | planned W10 | 08 §5.1, §6 |
| OB-X, OB-Xa, OB-8, SEM | Synth (vesper) | extend: 12 dB sweep through a notch | planned W10 | 08 §5.1 |
| Jupiter-8, Jupiter-4, Juno-60, Juno-106, Polysix, Synthex | Synth (vesper) | extend: chorus, low cut | planned W10 | 08 §5.1, §7 |
| Alpha Juno and its rave sound | Synth (vesper) | extend: chopped saw, two-octave sub | planned W10 | 08 §5.1; 13 §4 no. 19 |
| JP-8000 seven saws, Virus nine saws | Synth (vesper); Wavetable Synth (loom) plays a version now | extend | Wavetable Synth done, Synth planned W10 | 09 §2.1, §5.1 |
| CS-80, GX-1, Chroma | **Burnish**, working name | new; its idea, leaning in with one finger, already goes into Layer Synth and the page Touch | undecided W12 | 08 §4.2 |
| Minimoog, Taurus, Odyssey, SH-101 | **Stoke**, working name; Bass Synth (nettle) is near | new, on trial | undecided W12 | 08 §4.1, §4.3 |
| Memorymoog | Synth (vesper) is near | none | refused as part of Stoke | 08 §4.3 |
| Buchla 259, 292, Easel | **Pleat**, working name | new plugin | undecided W12 | 08 §4.4 |
| TB-303 | Bass Synth (nettle), Bass Synth Lite | none needed; accent rule in reserve | done | 08 §5.2 |
| MS-20 | Filter (sluice) | extend: howling pair | reserve | 08 §5.3 |
| String machines, Novachord | String Machine (hearth), String Machine Lite | none needed; Fall time in reserve | done | 11 §3.5; 12 §2.9 |
| Polymoog, PS-3100 | String Machine (hearth), three resonators | extend | reserve | 08 §5.4 |
| VCS3, ARP 2600, patch cords | none | none | refused | 08 §4.5 |

### 3.2 Digital

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| DX7, TX81Z, console FM | FM Synth (sextet) | extend: a length and a wave per operator | done; the additions planned W5a | 09 §2.2, §5.5; [brief](briefs/fm_synth.md) |
| PPG Wave, Microwave | Wavetable Synth (loom) | none needed; stepped position and grain in reserve | done | 09 §2.4, §5.6 |
| D-50 | a Rack first, then **Husk** | presets, then perhaps new | reserve | 09 §5.2 |
| Wavestation | **Handover**, working name | a tool, or the motion of Wavetable Synth | undecided W12 | 09 §5.3 |
| Prophet VS | Vector Synth (compass) | none needed | done | 09 §5.8 |
| CZ-101 | Synth, Phase (bend) | none needed | done | 09 §2.5, §5.9 |
| SID, AY, NES, Game Boy | Chip Synth (pixel) | none needed; filter, ring and sync in reserve | done | 09 §2.6, §5.7 |
| M1 piano and organ, Fairlight hit and breath choir | **Sampler**; organ in Organ (drawbar) | new tool | planned W7 | 09 §5.4; 13 §5.6 |
| K5000, Synclavier | Additive Synth (partials) | none needed | done | 09 §5.10 |
| VL1 | Winds & Brass (reed) | none needed | done | 09 §5.11 |
| JD-800, Nord Lead, Waldorf Q | Synth (vesper), Wavetable Synth (loom), Filter (sluice) | presets | planned W9 | 09 §5.12 |
| FS1R, Nord Modular, Kyma | none | none | refused | 09 §5.13 to §5.15 |

### 3.3 Drum machines and samplers

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| TR-808 | Drum Kit (rudiment), machine *Struck*; Kick (thud), body *Struck* | extend | planned W10 | 10 §2.1, §3.2, §3.3 |
| TR-909 | Drum Kit (rudiment), machine *Spark* | extend; its recorded cymbals are not copied | planned W10 | 10 §2.3, §3.2 |
| LM-1, LinnDrum, DMX, 707 | Drum Kit (rudiment), machine *Chip* | extend: storage and filter, our own drums | planned W10 | 10 §2.4, §3.2 |
| TR-606, CR-78, Simmons | Drum Kit (rudiment), Kick (thud) | presets on the above | planned W10 | 10 §2.2, §3.7 |
| MPC60 | Pad Pressure (dig), Groove (pocket), Step Sequencer (gridwork) | one swing law | devices done, law planned W9 | 10 §2.5 |
| Machinedrum | Step Sequencer (gridwork) | extend: slide lane | planned W9 | 10 §3.5 |
| SP-1200, S900, S950 | Sampler; converters of Tape & Lo-fi in reserve | part of the new tool | planned W7 | 10 §2.4, §3.4 |
| Volca, Pocket Operators | Step Synth (satchel) | none needed | done | 10 §2.6 |
| Chopping breaks | Live's Simpler; Stutter (scatter) | none | refused as a plugin | 10 §3.6 |

### 3.4 Keyboards

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Rhodes, Wurlitzer, Pianet | Electric Piano (tine) | extend: measured tables, plucked type | planned W10 | 11 §3.1 |
| Hammond and Leslie | Organ (drawbar), Rotary Speaker (whirl) | extend: vibrato line, weight | both done, extension planned W10 after a patent check | 11 §3.2, §3.3 |
| Vox, Farfisa | Organ (drawbar), second generator | extend | reserve | 11 §3.2 |
| Clavinet, clavichord, harpsichord | **Electric Piano**, mode Clavichord (brief Jackdaw) | new mode, if it passes the rule of REBUILD 4.1a, else a tool; the electric type first | planned W10 | 11 §4.2 |
| Mellotron, Chamberlin | Sampler, a switch for one fixed take per key | part of the new tool | planned W7 | 11 §4.4 |
| Celesta, toy piano | Bells & Mallets (anvil) | extend | planned W10 | 11 §3.4 |
| Acoustic pianos, CP-70 | one plain house piano inside the Sampler | part of the new tool | planned W7; a concert piano is refused | 11 §4.1 |
| Pipe organ, accordion, harmonium | Additive Synth (partials) and String Machine (hearth) presets | none | refused for now | 11 §4.3 |

### 3.5 Acoustic, world and early electronic

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Marimba, vibraphone, chimes, mbira, gamelan metal | Bells & Mallets (anvil), object tables | extend | planned W10 | 12 §2.2 |
| Tabla, taiko | Hand Drums (palm) | extend: second head, sticks, resting finger | planned W10, second in its team | 12 §2.3 |
| Sitar, tanpura, shamisen | Plucked Strings (zither), buzzing bridge | extend | reserve, first in line | 12 §2.4 |
| Koto, kora, guzheng | Plucked Strings (zither) | none needed | done | 12 §2.10 |
| Steelpan, handpan, gongs | Bells & Mallets (anvil) and Bells & Mallets, Bowls (bowl) | none | refused for now | 12 §2.5, §3.7 |
| Theremin, ondes Martenot | Lead Synth (wand) | none needed; ondes tone in reserve | done | 12 §2.9 |
| Trautonium | Lead Synth (wand) is near | none | refused for now | 12 §2.6 |
| Guitar, bass guitar, oud | Plucked Strings (zither) is near | none | refused | 12 §2.7 |
| Hurdy-gurdy | Strings (rosin) is near | none | refused for now | 12 §2.8 |
| Glass harmonica, Cristal Baschet, waterphone | Bells & Mallets, Bowls (bowl) | none needed | done | 12 §2.9 |
| Choir, overtone singing | Voice Synth (vowel) | extend: later starts, own seats; overtones in reserve | done; the seats planned W2 | 12 §2.9, §2.10; 32 §C |
| Violin family, winds, brass | Strings (rosin), Winds & Brass (reed) | extend: players who start and stop apart, bodies, seats | done, no claim of realism; the players planned W2 | 12 §2.10; 32 §C |

### 3.6 Effects and studio machines

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Space Echo, Echoplex, Echorec, dub desks | Delay (orchard), mode **Tape heads** (brief Overspill); presets until then | new mode, if the pad gesture works | planned W10 | 13 §3.1, §5.2 |
| Eventide H910, H949 | Delay (orchard) | extend: Climb, repeats that rise step by step | planned W10 | 13 §5.3 |
| Fairchild, 1176, bus compressor, LA-2A | Compressor (squeeze) | extend: three laws | done, the laws planned W10 | 13 §5.4 |
| Plates, springs, Lexicon halls, gated rooms | Reverb, Rooms (places), Reverb, Smooth (clearing) | presets | planned W9 | 13 §3.2 |
| Dimension chorus, Small Stone, Bi-Phase | Chorus (sway), Phaser (spiral) | presets | planned W9 | 13 §3.2 |
| Pultec, console channels, valve boxes, tape | EQ (contour), Drive (ember), Tape (reel) | presets | planned W9 | 13 §3.2 |
| Uni-Vibe | Phaser (spiral) | extend: Lamp | reserve | 13 §5.5 |
| Talk box | Vocoder (graft) | extend: Mouth | planned W10, with the chords from keys | 13 §5.7; 20 §3 no. 30 |
| Sherman filter box | Filter (sluice) | extend: triggers, together with the howling pair | reserve | 13 §5.8 |

### 3.7 Loved, but nobody has researched them

Omnichord, Stylophone, small Casio keyboards (SK-1, VL-1, MT-40), Speak & Spell, Kaoss Pad, Octatrack, Monomachine, Triton, Proteus, JV-1080, OP-1, Emulator, banjo, cimbalom, shakuhachi, duduk, guitar amplifiers beyond our own, wah, classic fuzz. There is **no evidence yet**, so nothing is planned. The Omnichord comes first, because our devices Chords (one key) and Strummer (rake) already do most of it: try them with String Machine Lite as a Rack before anyone writes code (reserve).

## 4. Build waves: one list for legends and catalogues

### 4.1 Rules for every wave

- **At most eight teams in a wave, and at most two of them compile at a time** (this computer has 4 cores, REBUILD 8.1). The others write devices, presets, texts and tests. So a large wave runs in slots: 10a, 10b and so on.
- A team owns whole crates or tool folders. **No folder appears twice in a wave.** A team that needs a change elsewhere asks the owner of that folder.
- These files belong to the coordinator alone: root `Cargo.toml` and `Cargo.lock`, the registry, `kits.json` unless listed, `README.md`, `ROSTER.md`, `KNOWN_FAULTS.md`, `NOTICE.md`, `.github`. Teams hand in the line they want.
- **Shared work comes first.** Waves 1, 3 and 9 change shared crates. In waves 10, 11 and 12 no team owns `oa-core`, `oa-plugin`, `oa-dsp`, `oa-ui` or `oa-test`. The coordinator keeps them and takes small, tested requests one at a time.
- New shared code is added beside the old. The old part is removed only when no tool uses it any more, so that no wave leaves the build broken.
- A wave starts only when no running team still holds one of its folders and all builds have stopped. **It ends when `ct-evaluate` (later `oa-evaluate`) has run over everything it touched and the numbers of 4.13 hold.**
- Teams do not run `git`, `cargo fmt` or full builds. They build their own crate.
- A new tool or mode starts from its brief in `briefs/`. If the brief is wrong, the team corrects the brief first.
- A new thing needs the answer to one question before its first line of code: *why not the free one, or the one in Live?*

### 4.2 The waves

Waves 0 to 8 are those of REBUILD.md, section 8.2, with its order: 0, 1, 2, 3, 4, 5, **8**, 6, 7. Waves 9 to 12 are new here.

| Wave | Goal | Teams | New tools | Status |
|---|---|---:|---|---|
| - | Repair the wrong results first (4.5) | the present ones | - | running |
| 0 | The day with Live and a Push | owner, coordinator | - | planned, 29 December |
| 1 | Ground: every finger, every host | 2 | - | planned |
| 2 | Voices everywhere, players who are people | 2 | - | planned |
| 3 | Tools with modes, three pilots, Layer Synth | 3 | Layer Synth | planned |
| 4 | The move to the new names | coordinator | - | planned |
| 5 | Tool by tool: the eleven points | 6 | - | planned |
| **8** | **First public release: 51 tools, installers for three systems** | coordinator, listeners | - | planned |
| 6 | New sounds | 2 | FM Bass & Drums, Multi FX | planned |
| 7 | Guitar and sampling | 2 | Sampler; Guitar FX in full | planned |
| **9** | **Shared work for everything that follows** | 8 | - | planned |
| **10** | **What we have grows up** | 7 | - | planned |
| **11** | **New work from the catalogues** | 7 | Press FX, Audio Repair, Target EQ | planned |
| **12** | **New instruments, one by one** | 1 at a time | up to five, or none | undecided |

**Where the old waves went.** Reports and briefs written before the rebuild use the first column.

| Old wave of this page | Now |
|---|---|
| 1, ground | 1 and 3; pitch as a target, scale and swing in 9 |
| 2, the sweep | 5 |
| 3, what we have grows up | 10; its presets, Racks and Max work in 9 |
| 4, first new instruments | 12; Jackdaw as the mode Clavichord in 10; recordings (`oa-bank`) in 7; pages in 9 |
| 5, the last three | Snippet in 7 as Sampler; Overspill in 10 as the mode Tape heads; Handover in 12 |

### 4.3 The sweep: eleven points per tool (wave 5)

Two teams take every tool once, REBUILD 8.2 says which in which slot. **The same eleven points in every folder:** numbers and `ids.lock` (provisional until the first release); choice lists final or with spare places; full names that make sense alone; pages of eight; macro order; Output or Level knob; start sound; one use per preset, fixed tags, preset ids; product words out; the shared voice pool instead of an own copy; open faults of that tool. The sweep adds no new sound features beyond the controls marked `planned` in `tools.json`.

### 4.4 Gate A: people

**Lifted for building since 28 December, kept for the release.** No agent can do this. It can be done with today's build.

| Step | Who | What it decides |
|---|---|---|
| 1 | Owner, Live 12 | Save one Rack with Kick (thud) by hand and send the `.adg`. The loader compares its own files with it (17 §9, test 1) |
| 2 | Owner, Live 12 and Push | The day with Live: [LIVE_DAY.md](LIVE_DAY.md) with the probe |
| 3 | Owner, Push | One pad: can it hold a "throw" on an effect while the other pads play? **Tape heads and Press FX depend on it** |
| 4 | Owner, Push | One Drum Rack with Drum Kit (rudiment). Do names, step sequencer and pressure arrive? |
| 5 | Two to five musicians | Fifteen tools, keep, maybe or drop for each sound, one word why |

**The fifteen:** Synth, Bass Synth, Wavetable Synth, FM Synth, Electric Piano, Organ, Plucked Strings, Drum Kit, Kick; Delay, Reverb, Compressor, Drive, Chorus & Phaser, Limiter. They cover a whole track.

**If fewer than half of the sounds in the fifteen are kept, waves 11 and 12 do not start.** We repair those tools first.

### 4.5 What this plan adds to waves 0 to 7

REBUILD.md says what these waves do. The catalogue work adds only this.

| Wave | Addition | For whom |
|---|---|---|
| before 1 | **Seven wrong results come first**, because the catalogue work builds on them: spectral ducking with a whole drum bus (berth, 0 of 12 dB), level match that restarts while a knob moves (squeeze, press), the clip of snap (up to 7.7 dB over), the soft ceiling of shear (up to 6.7 dB over), the joins of scatter, the freeze of graft, the speed of slowtime. And two that the evaluator found: ceiling opens 5.9 LU louder than bypass, shear 5.7 LU | running teams |
| 1, Host | **One saved data block, designed once** (row 7 of section 5): named blocks with a type and a length, small lists, curves of up to 256 values, unknown blocks kept. Five later things need it: a machine per drum, drawn curves, captured curves, references of the Meter, the grid of a pattern | everything from wave 5c on |
| 1, Fingers | The two movement faults of the engine: 19.8 % of notes on a grid line get the wrong step, and the triangle LFO is 2 % off its formula | all tools |
| 3 | The **dice** need no extra code later: REBUILD's "Surprise" with locks (wave 5c) is the catalogue's "smart random". Locks for sound, movement, effects and level; at most half of the knobs; within 3 dB | Drum Kit first |
| 4 | `words.txt` and `src/reference.rs` of the evaluator follow the new names, or its simulation tests fall silent without a message. **The number of simulation rows before and after must be equal** | coordinator |
| 5c | The Meter **keeps its references in the song**. Today they are lost when the set closes, and that is a player's work | team Effects |
| 7 | `files.rs` is the only door for files: Sampler first, then tables, rooms, cabinets, reference records | wave 10 and 11 |

**Decide before the first release, or never.** A program fixes the inputs of a plugin when it loads it, and a list that grows shifts recorded automation. Proposals to the owner of `tools.json`:

| Tool | Declare | Needed by |
|---|---|---|
| Frequency Shifter | a sidechain input | another track as the carrier, wave 10 |
| Harmony | a note input, under the same condition as Filter, Stutter, Vocoder, Resonator and Multi FX (REBUILD 8.4) | harmony from held keys |
| Chorus & Phaser | the same | the flanger that plays a chord. If not: the chord comes from the scale only |
| Drive | "Character" with free places | the character Draw, wave 11 |
| Delay | free places in its lists of patterns and characters | Climb, wave 10 |
| Drone Synth | nothing: Mode has 8 places already | the mode Feedback |
| Multi FX, Sampler, Press FX, Target EQ, Audio Repair | nothing now: they are frozen when they ship | - |

### 4.6 Waves 8, 6 and 7

As in REBUILD 8.2. Three notes from the catalogue work:

- **Release (8).** Repository title, description, topics and file names carry no product name, because searches for these catalogues lead to pages that pose as their installers. Section "Names" of `NOTICE.md` gets the new marks before COVERAGE.md is public. Every release carries installers for Windows, macOS and Linux, one per system for everything, with checksums, tried on a machine that has never seen our software. **From wave 9 on every wave ends with such a release.**
- **Multi FX (6)** also answers the "many effects on one knob" group of the catalogue, and its Push over answers the risers: it must arrive within 1 ms of the beat **also when started at 25, 50 or 90 % of the way** (19 §7.5).
- **Sampler (7)** answers the large recorded libraries on purpose narrowly. It reads open formats and never the format of another maker.

### 4.7 Wave 9: shared work

Starts after waves 8, 6 and 7. Core and Sound compile in 9a, Judge and Window in 9b.

| Team | Folders | Work | Serves |
|---|---|---|---|
| **Core** | `oa-core`, `oa-plugin`; the table lines of ten tools named here | Rows 13 to 15 and 17 to 21 of section 5: pitch as a target, Follow Live, swing law; steps that advance per note; brightness and onset as listeners; Corners; Reach; Work on. Corners in Wavetable Synth, Layer Synth, Granular FX, Multi FX; Follow Live in Harmony, Resonator, Vocoder, Lead Synth, Plucked Strings, Step Synth | waves 10, 11 |
| **Sound** | `oa-dsp` | Beside the old code: antialiasing for drawn curves; effect cores without delay for Press FX; the spectral engine of Resonances; the repair by prediction; one sine bank; converter; struck resonator; metal bank; live spring | waves 10 to 12 |
| **Window** | `oa-ui` | The pad with four corners, the curve editor, "Listen: what was added" in one place, the grid of cells | Drive, Target EQ, Wavetable Synth |
| **Judge** | `oa-evaluate` | Six new measurements (4.13), the listening kit made ready, test sounds from free recordings with a licence per file | every later gate |
| **Max** | `m4l` | [Strummer with a hand and a grid](briefs/strummer_patterns.md); slide lane for Step Sequencer; the swing law; a throw for Delay Lite | Push without a computer |
| **Presets and Racks** | `oa-loader`; preset files only of `reverb, eq, filter, drive, compressor, chorus-phaser, tape-lofi` | The machine room of 13 §3.2, two old digital halls, and the Racks and kits of 20 §5.3 and 21 §6: One big knob, Three depths, Channel, Last stop, Spoken voice, Voice in three steps, Gentle master, Loud master, Bass that translates, Drum bus, Kick and bass, Old record. Preset groups by use for the large "finished sounds" part of the catalogue | 80 products in COVERAGE under "presets" |
| **Packs** | new `oa-pack`; the content repository, if the owner agrees (question 4) | Tool, index with a licence per file, first pack **Orchestral Percussion**, then **Strings** (32 §C3, CC0 only). Nothing is downloaded without a click | Sampler, Layer Synth |
| **Pages** | website folder, manual | From the catalogue of section 9.1, with sound previews, the list "where we would disappoint" (COVERAGE 5) and no product name in a title | everybody |

**The rule for presets.** They come last in value until somebody has heard them. A Rack on the Push counts more than a file in our browser. Presets are written at a strength that works in a mix, and the extreme sits on a knob: stored loudness change under 2 LU, macro 1 at the end unmistakable.

### 4.8 How the two streams were joined

| Shared part | The catalogues need it for | The legends need it for | Built once, in |
|---|---|---|---|
| Saved data block | drawn curves, captured curves, noise prints | a machine per drum, wave rows | wave 1, Host |
| Recordings and files | rooms, cabinets, reference records, packs | the Sampler and its first ten sounds | wave 7, `oa-bank` and `files.rs` |
| Notes into effects | Press FX, vocoder and harmony from keys | Tape heads | wave 1, Host, if the probe says yes |
| Many saws, chorus, voices that move voices | polysynths of today | Prophet, Oberheim, Jupiter | wave 10, team Synth, one parameter list |
| Measured tables for tines and reeds | seven recorded electric pianos | Rhodes, Wurlitzer, Pianet | wave 10, team Keys |
| Tables of real objects | metal, toys, gamelan | marimba, vibraphone, celesta | wave 10, team Struck |
| Three compressor laws | three named compressors | 1176, LA-2A, bus compressor | wave 10, team Echo and grip |
| A melody or chord played on by a hand | twelve guitar and ukulele players, four bassists | Omnichord, strummed keys | wave 9, team Max |
| Machine-room settings | desks, passive and vintage equalisers, old halls | plates, Pultec, tape | wave 9, presets, **one list, not two** |

Reports 18 to 21 proposed twenty new plugins. **Three become new tools** (Press FX, Audio Repair, Target EQ), three become part of tools we have (Drive's character Draw, Drone Synth's mode Feedback, Strummer's hand and grid), two are contained in tools already planned (the Sampler; rises that land, in Multi FX and Layer Synth), one is undecided (Sync Synth), nine wait on the bench (4.12) and two are refused (12).

### 4.9 Wave 10: what we have grows up

The first of the later waves that musicians will notice. Two teams compile at a time: 10a Synth and Wavetable, 10b Drums and Keys, 10c Struck and Echo, 10d Movers.

| Team | Folders | Work | From |
|---|---|---|---|
| **Synth** | synth | One person writes one parameter list, at most 63 with Mode, then adds the seven additions, seven saws and Gather in that order | 08 §6; 18 |
| **Wavetable** | wavetable-synth | [Growl](briefs/wavetable_growl.md): Pull and vowel first, then the second wave, own tables | 18 §5.1 |
| **Drums** | drum-kit, kick | Machine **per drum group**: Drawn, Struck, Spark, Chip. Kick gets the struck body | 10 §3; 18 §5.3 |
| **Keys** | electric-piano, organ, rotary-speaker | Measured tables and the plucked type, so that our own five reference tests pass; the mode Clavichord; vibrato line after the patent check; rotor weight | 11 §3; [jackdaw](briefs/jackdaw.md) |
| **Struck** | bells-mallets, hand-drums | Object tables, pairs in hertz, an exciter that lasts, a loop. The bar at 111 cents repaired. Hand Drums after that: second head, sticks, a better slap | 12 §2; 18 §5.4 |
| **Echo and grip** | delay, stutter, compressor | Climb; loud notes to one echo and quiet ones to another; the mode Tape heads if the pad gesture works; repeats down to 1 ms, in tune; three laws, slow release, middle and side; the breath finder | 13 §5; 20 §5.2; 21 §6; [overspill](briefs/overspill.md) |
| **Movers** | frequency-shifter, chorus-phaser, vocoder | Another track as carrier, a radio that drifts; peaks instead of notches, speeds up to the audible range, chords from the scale; vocoder: chords from keys, Mouth | 20 §5.2 |

### 4.10 Wave 11: new work from the catalogues

Starts when Gate A has kept half of the fifteen (4.4). Two teams compile at a time: 11a Repair and Press FX, 11b Target and Drive, 11c Level and Clean, 11d Rooms.

| Team | Folders | Work | Brief |
|---|---|---|---|
| **Repair** | new `audio-repair` | Clicks, crackle, clipping, hum. First the detector over 60 clean pieces | [audio_repair](briefs/audio_repair.md) |
| **Press FX** | new `press-fx` | Sixteen effects under sixteen pads. Only if notes reach an effect **and** "Effect pads" (wave 5a) was used and found too small | [press_fx](briefs/press_fx.md) |
| **Target** | new `target-eq`, `eq` | An equaliser that keeps a sound near a line. EQ moves its Resonances to the shared engine, with identical samples, and gets a linear-phase choice | [target_eq](briefs/target_eq.md) |
| **Drive** | drive | The character Draw, and Fill for all characters | [drive_drawn](briefs/drive_drawn.md) |
| **Level** | utility, limiter, transient-shaper | Contrast and punch of the low end, any two tracks aligned; four bands before the last stage by a **fixed rule**, a quick mode of 64 samples; life per band, Lift | 21 §6 |
| **Clean** | gate, de-esser, meter | A noise print learned in two seconds; pops; ten minutes of history, a folder of your own records, a file check through the agent | 21 §6 |
| **Rooms** | reverb, tape-lofi | Your own room as a WAV, and the way from it into ours; a motor that stops on the beat, an unsteady clock | 20 §5.2 |

### 4.11 Wave 12: new instruments, one by one

**Undecided. Nothing here starts by itself.** Rule of the critic, taken over: no further instrument before **three new tools of waves 6, 7 and 11 are in use by people who did not build them**. Then one at a time, never two on trial, and each begins with the trial in its brief. The order is the owner's (question 5); ours would be:

| # | Working name | What | Why at this place | Brief |
|---:|---|---|---|---|
| 1 | Drone Synth, mode **Feedback** | A loop for each finger, in tune until you lean in | A mode, not a tool. Cheapest, and shows what the pads are for | [drone_feedback](briefs/drone_feedback.md) |
| 2 | Burnish | The large analogue sound, leaning in with one finger | Only what Layer Synth and Synth leave open | [burnish](briefs/burnish.md) |
| 3 | Pleat | Folded waves through a light gate | No free rival with touch was seen | [pleat](briefs/pleat.md) |
| 4 | Handover | One waveform hands over to the next | First as the motion of Wavetable Synth | [handover](briefs/handover.md) |
| 5 | Stoke | One-voice bass with its own feedback | Free, circuit-modelled rivals exist | [stoke](briefs/stoke.md) |
| 6 | **Sync Synth** | Hard edges made of sine waves | Only if growl (wave 10) leaves something to wish for | [sync_synth](briefs/sync_synth.md) |

### 4.12 The bench

Not planned. Each stays a section in its report until the named trial shows that somebody misses it.

| Idea | Instead, first | Report |
|---|---|---|
| **Mix Notes**: an assistant that listens and writes a plan with numbers and reasons, where "nothing needed" is an answer | A person reads three patents (section 11). Planned as part of the agent, not as a plugin. It never recognises a source and never sets one track from another | 21 §5.1 |
| Voice without noise and room | Measure what an open model does to **singing**; a lawyer reads US 10,354,634 | 21 §5.4 |
| A synth that sings along | Rack of Vocoder and Harmony, breath in the first 30 ms | 20 §4.3 |
| Kick and bass from one low end | The Rack of wave 9 | 18 §7.1 |
| A crowd of 48 players | A source inside Layer Synth, if its players of wave 2 are not enough | 19 §7.4 |
| Reading a recording back and forth | "Path" in Granular Synth, after the Sampler | 18 §7.5 |
| A long drawn story per note | One sound with a recorded move of 16 bars | 18 §7.4 |
| Drawing on a picture of a sound | Three new tools in use | 20 §4.4 |
| Digital hall as a mode of Reverb | The two presets of wave 9 | 20 §4.5 |
| Rises that land, as a tool of its own | Push over in Multi FX, "Rise, 4 bars" in Layer Synth | 19 §7.5 |
| Free wiring and own patch files in FM Synth; the filter operator | After the release, if people ask | [fm_synth](briefs/fm_synth.md) |
| Captured amplifiers, own cabinet files | The full Guitar FX of wave 7 | 20 §3 |
| Ducking in four bands in Delay | A person reads the masking patents | 20 §6.2 |
| Taking another microphone out of a track; straightening old tape | Audio Repair in use | 21 §2 |
| From the legends: buzzing bridge, second organ generator, howling pair with triggers, Husk, converters, Lamp, ondes tone | as before (section 13) | 08 to 13 |

### 4.13 The evaluator is the gate

Every wave ends with `ct-evaluate` over what it touched, each result compared with the stored run before it. The first full run is the baseline: **664 of 2,732 results miss their target, and 50 of 70 plugins have a knob that does nothing audible.** Limits change only in `src/limits.rs`, for everybody, with a reason, never so that a tool passes. What each code means stands in [EVALUATION.md](EVALUATION.md).

**Two lists. This split is ours, not the evaluator's, and the owner may move a line.**

| | Tests | Rule |
|---|---|---|
| **Decide** | Q2 to Q7, Q9, Q10 (hiss, clicks, offset, level, delay, blocks, crashes and load); M1 to M6n (movement, bend, one finger alone); C1, C3, C4d, C5, C5e, C5m, C6 (words, level between choices, dead knobs, opening level, direction); U2s, U2l, U4p, U4s; S (agreement with physics, where a tool claims it) | All hold, or the tool stays a **Draft** |
| **Improve** | C2, C4l, C4p, C4b, U1, U2c, U5, U5m, U5c, U6, C5s, Q8 | Better than before the wave, and every miss mended or written into KNOWN_FAULTS |

| Wave ends when | These numbers hold |
|---|---|
| before 1 | "Wrong results: fix first" is empty. Spectral Ducker reaches 9 of 12 dB with a whole drum bus. Limiter and Clipper open within 1 LU of bypass (C5e; today 5.9 and 5.7) |
| 1 | M3w 0 % (today 19.8), M1s at most 1 % (2). In the five light instruments: Q4 and Q4s at most -60 dB (vesper -58 and -48.5), M6 at most 2 cents, M6n at most -80 dB (tine -45, drawbar -40), Q9 -120 dB, Q9o at most 1 step, Q10 none broken |
| 2 | The same in all 29 instruments (worst today: weather M6 60 cents, hollow M6n -15.5 dB, reed Q4s -43.8 dB, palm Q9o 9.5 steps), and Q8p 1 cent. **Then a full run is stored as the reference for all later waves** |
| 3 | 2,277 of 2,277 checksums equal. No row that passed fails. Layer Synth passes Q1 to Q10, M6, M6n, U4p, U6 |
| 4 | All results equal to those before the move; the same number of S rows; C1 no wrong word |
| 5, per tool | The list "Decide" holds for every mode. Checksums equal, or a new one with a reason |
| 8 | The list "Decide" holds for all 51 tools. S is met, or the tool stops claiming it (Electric Piano today misses all five). **And Gate A: people have listened** |
| 6, 7 | "Decide", the numbers of the brief, the blind test of the brief |
| 9 | Neutral is identical: Corners in a corner, Reach wide open and Work on "all" change no sample. Swing within 0.1 ms. The six new measurements give the known answer on sounds made for the purpose |
| 10 | At the start values every old preset gives identical samples. "Decide" holds. Electric Piano passes 5 of 5 references, the bar of Bells & Mallets is within 17 cents. Each tool: old against new, blind, at equal loudness |
| 11 | "Decide", the brief's first target, and **clean sound stays clean**: Audio Repair identical in 99 % of blocks, Target EQ within 0.2 dB, Press FX with nothing held identical |
| 12 | "Decide", and the brief's blind test before the second week of work |

**Six measurements the evaluator does not have yet** (team Judge, wave 9): damage to clean sound; musical noise (kurtosis ratio); distance to the undamaged original; distance to a target curve; timing of a pad against the grid; difference at neutral. Formulas: 21 §6, 22 §3 to §7.

**What the numbers cannot do.** They throw a sound out. They never say that it is good.

### 4.14 What was changed in the first plan, and why

| First plan | Now | Why |
|---|---|---|
| Names Vesper, Loom and so on | Tool names, old name in brackets | The owner's decision, REBUILD |
| Waves 1 to 5 | Waves 0 to 8 of REBUILD, then 9 to 12 | Two numberings would have been read wrongly. Table in 4.2 |
| Up to eight teams that build | Eight teams, two compile | 4 cores, about 10 GB free disk |
| Seven new plugins in waves 4 and 5 | One became the Sampler, two became modes, four are undecided in wave 12 | REBUILD, and the critics of both streams: more plugins make every other problem larger |
| Gate A stops wave 4 | Gate A stops the release and waves 11 and 12 | The owner lifted it for building |
| The catalogue stream may come "after the first release" | It does, except for the repairs, the data block, three inputs and the free list places in 4.5 | Those cannot be added later without breaking songs |
| Shared parts in wave 2 | Voice pool in wave 1, guitar parts in 7, the rest in 9 | Built when the first user is near |
| "Handful", "Mend", "Hedge", "Whittle", "Sinew", "Splinter", "Accomplice" in the reports | Press FX, Audio Repair, Target EQ, Drive (Draw), Drone Synth (Feedback), Sync Synth, Strummer (Grid) | Plain names. "Pad FX", "Finger FX", "Edge Synth", "Overtone Synth", "Mix Check", "Voice Cleaner" and "Riser" were dropped: products are called so |
| Quality gates of section 10 only | Plus 4.13 | The evaluator exists now and has a baseline |
| A machine-room list here and a second one in the catalogue | One list, wave 9 | The same settings |

**Lines for the owners of other papers.** This page changed none of them.

| Paper | Line |
|---|---|
| REBUILD.md, section 10 | "Kept, after wave 8, with new names" is now wave 10 here; the new instruments are wave 12 |
| `tools.json` | The table "Decide before the first release" in 4.5; `planned_modes` of Drone Synth: Feedback |
| KNOWN_FAULTS.md | Limiter (ceiling) and Clipper (shear) open 5.9 and 5.7 LU louder than bypass, Resonator (sympathy) 4.0 [measured, test C5e] |
| NOTICE.md, "Names" | The marks listed in COVERAGE.md, section 7 |
| Briefs of the legends | Their wave numbers are the old ones; the table in 4.2 translates |

## 5. Shared framework work that must come first

| # | Work | Status | Where | Why first | Accepted when |
|---|---|---|---|---|---|
| 1 | **Bend and slide per note.** 16 MIDI channels, no parameter number 0, bounds check and hidden helpers in the wrapper | done in the code and in a test host; Live untried | `ct-plugin`, wrapper patch | Everything here is sold on pressure and slide | In Live: two notes, one bent, the other within 1 cent of its pitch; macro 1 does not move |
| 2 | **Permanent numbers** with `ids.lock` per tool | planned W3 to W5 | `ct-core`, `tools.json` | After a release a moved number breaks automation | A test fails when a locked line changes |
| 3 | **Choice lists.** The wrapper sends position divided by entries minus one, so every new entry shifts recorded automation, **even at the end** | planned W3, applied W5 | all tools | Cannot be repaired later | Every list is declared final or carries free places that sound like the default |
| 4 | **Saved state, format 2,** with version, sound revision, preset id and name, "edited" | planned W1, Host | `ct-core/src/state.rs` | Old sets must reopen with their old sound | Old sets still open; one per release stays in the tests |
| 5 | **Silent tools cost nothing.** Skip the engine, wake on note, sound, knob, movement, camera or transport | planned W1, Fingers | `ct-core/src/engine.rs` | Large sets | Under 0.1 % of a core when silent; wakes in the same block |
| 6 | **One voice pool** with a strip per voice, glide, pedal and stealing | planned W1, adopted W2 | `ct-dsp/src/pool.rs` | Several instruments carry their own copy | Copies are gone; note edges below -60 dB |
| 7 | **Data block:** named blocks with type and length; small lists; curves of up to 256 values, in readable text. Recordings up to 30 s come with row 9 | planned W1, Host. **Designed once, for both streams** | `ct-core/src/state.rs` | A machine per drum, drawn and captured curves, references, patterns | Bit for bit after save and load; unknown blocks from newer versions are kept |
| 8 | **Notes into effects,** declared per tool | planned W1, **only if the probe says yes** | `ct-plugin` | Tape heads, Press FX, chords from keys | An effect that does not ask for notes looks the same to the host as today |
| 9 | **Recordings of our own** (`oa-bank`): made by our models, seeded, shared by all copies | planned W7 | new crate | Sampler, Handover, later Husk | Chosen recording ready in 0.5 s; at most 30 MB; silence until ready |
| 10 | **Factory wavetables** as formulas in code, no files | done in Wavetable Synth and Vector Synth | engines | Handover reuses them | Alias below -80 dB |
| 11 | **Separate outputs** | planned W1, only if the probe says yes | `ct-plugin` | Sampler, Drum Kit, Layer Synth | Host passes 0, 1 or all outputs without a fault |
| 12 | **Output knob** where it is missing | planned W5 | tools | Level matching by hand is impossible | Every tool has one, named Level or Output |
| 13 | **Pitch as a target of movement,** 24 semitones at full depth | planned W9 | `oa-core` | Sirens, scoops, alarms everywhere at once | +12 semitones at half depth within 1 cent; without a route bit for bit as before |
| 14 | **Scale awareness.** One function: "Follow Live" reads the key from Shared Key, or tunes to the notes just played | planned W9 | `oa-core`, six tools, `m4l` | A wrong key is the commonest way to make Harmony and Resonator sound bad | Heard within 300 ms; correct for every scale in Live's list and for a loaded tuning |
| 15 | **One swing law,** 50 to 75 % | planned W9 | `oa-core`, `m4l` | Five devices differ today | Same number, same groove, within 0.1 ms |
| 16 | **Shared sound parts:** struck resonator, metal bank, light gate, folder, converter, live spring, one sine bank, antialiasing for drawn curves, spectral engine, repair by prediction, effect cores without delay | planned W7 (guitar parts) and W9 (the rest) | `oa-dsp` | Each is needed twice | Figures in the briefs and in 08 §4.1, 10 §3.2, 20 §4, 21 §5 |
| 17 | **Steps that advance per note or per chord,** not only by time | planned W9 | `oa-core` | Each note another sound, in every tool | The same phrase gives the same steps; a chord counts once |
| 18 | **Two more listeners,** brightness and onset | planned W9 | `oa-core` | A loop plays the synth | Onset on 95 % of clear hits, within 5 ms |
| 19 | **Corners:** four settings of one tool and a point between them | planned W9, four tools | `oa-core`, `oa-ui` | Large moves with one finger | In a corner identical to that setting; only knobs picked by hand take part; times fade and do not slide |
| 20 | **Reach:** Low limit and High limit in one place of every effect | planned W9 | `oa-core` | Replaces several names for the same thing | Wide open: no change of a sample; else flat within 0.1 dB; no added delay |
| 21 | **Work on:** all, hits, tails, middle, sides | planned W9 | `oa-core` | One choice instead of five tools | On "all" no change of a sample; the parts add up below -100 dB |
| 22 | **One door for files** (`files.rs`): tables, rooms, cabinets, reference records, sounds | planned W7 | `oa-core` | Five tools want it | A broken file never crashes; nothing is read on the audio thread; a missing file is named |

**Two corrections from reading the code**

- The converter module cannot be called `grain` as report 09 suggests. `ct_dsp::grain` already exists and holds the grain engine. Use `converter`.
- Report 13 wants to move the spring of Reverb, Rooms into the shared code. That spring is rendered **once** into a stored response (`plugins/places/src/place.rs`). A spring that answers feedback and can be kicked is new work, listed in row 16.

**Merged so that nothing is built twice**

| Proposed several times | Built once as |
|---|---|
| Seven additions, seven saws, Gather, hoover, pitch sweep for Synth | One parameter list, one owner |
| Snapshot, Offcut, Spool, attacks of Flint, Attic, `ct-sample` | `oa-bank` and the Sampler |
| Ringing resonator in Drum Kit and in Kick | Struck resonator in `oa-dsp` |
| 12-bit and 8-bit colour in 09, in 10 and in Lo-fi | `converter` in `oa-dsp` |
| Howling pair (08) and triggers (13) for Filter | One visit to Filter, reserve |
| Spectral engine of Resonances, Target EQ, linear-phase EQ | One engine in `oa-dsp` |
| Sine bank of Additive Synth and Sync Synth | One bank in `oa-dsp` |
| Curve of Drive, curve of Volume Shaper, captured curve of Target EQ | One data block, one editor |
| Mouth in 13 and in 20 | One part, in Vocoder |
| "If you are looking for" page, sounds index, tags, catalogue | One index in the catalogue |
| Numbers and Racks in 14, 15 and 17 | Rows 2 to 4 here, Racks in the loader |

## 6. Native integration

| Item | Status | Route |
|---|---|---|
| Racks (`.adg`) as the main way to load a sound or a kit track | Writer done, untested in Live; waves 1, 5c and 9 fill it (REBUILD 6.1) | Touch switched on inside the Rack, eight named macros, one folder per use |
| `.vstpreset` files | Writer done, untested | Second choice. Do not ship both, or every sound appears twice |
| Whole Live Sets | planned W9, by a person | Saved by a person in Live. **Never written by script:** hand-made Sets have crashed Live (17 §1) |
| Knobs in useful eights on Push | planned W5 | 51 groups in 37 plugins are cut by a page edge today (14 §3.3). Page 1 macros, page 2 opens with Touch |
| Names that make sense alone | planned W5 | "Filter attack", not "Attack". 120 bare names in 36 plugins today |
| Category per tool | planned W1 | So that Live's own tags fit |
| Shared Key, a small Max device for scale, root and tuning | planned W9 | Only Max can read the Set's scale. Six tools get "Follow Live": Harmony, Resonator, Lead Synth, Plucked Strings, Step Synth, Vocoder |
| Step Sequencer: finger position per step | planned W9 | Needs row 1 of section 5, or sends a plain controller |
| Drum Rack kit | planned W5c | After step 4 of Gate A |
| Ask Ableton to list our instruments as touch-ready (MPE) | planned, owner | Until then players switch it on by hand or load a Rack |
| Preset names in the host's own menu | reserve | One report says Live shows only "Default" (14 §3.4) |

**Push 3 without a computer** runs our Max devices only. The owner plays both ways. Drum Kit Lite, Electric Piano Lite and Synth Lite (24 voices, chords) are built and never opened in Max. From the catalogue work come the hand for Strummer (wave 9) and, if the tool is liked, Press FX Lite.

**Wording.** Say "for Live 12; the Live 13 beta is untested". Live 13 is expected in early 2027 [snippet, 15].

## 7. Interface and presets

| Item | Status | What |
|---|---|---|
| One picture per mode that shows the true state | done for the 70 plugins | Keep. New tools name the question their picture answers |
| Layout pass | planned W3 | Even lines, first macro larger, touch strip always in the same place, no window above 620 points, compact size (15 §4.5) |
| Preset browser | planned W1 and W3 ([FINDING_SOUNDS.md](FINDING_SOUNDS.md)) | Filters by use and character, favourites, keyboard, same loudness while trying, own presets with notes (15 §4.4) |
| Uses | planned W1 and W2 | 15 uses, one per preset. 727 of 889 unclear ones can be decided by a tag they already have, 162 by a reader |
| Tags | planned W1 and W2 | 67 fixed words in four lists instead of 747 |
| Marks | planned W3 | *Moves*, *touch*, *camera*, *sidechain* are computed, never typed |
| Start sound and one hint | planned W5 | A sound worth keeping within three minutes for four of five new players |
| Sounds that seem broken without pressure | running, checked in W5 | "Swell" presets at -43 to -56 LUFS until pressed. **Rule: no sound starts below -30 LUFS without a finger** |
| Search by legend | planned W9, team Pages | "House piano" or "dub echo" finds something. Whether model numbers are search words is question 1 |

**One word, one meaning.** The word file of the evaluator exists (`words.txt`); 43 of 70 plugins still use a word with another unit. This plan fixes the clashes it must contain:

| Word | Means only | Not for |
|---|---|---|
| Ring | how long a struck thing sounds | ring modulation (**Clang**), the light gate's tail (**Afterglow**), a machine in Drum Kit (**Struck**) |
| Space | built-in reverb of an instrument | Room, except in a modelled room |
| Brightness | how bright the source is | Brilliance |
| Drift | slow wander of pitch | Wobble is for tape |
| Feedback | sound led back into itself | the Max or agent sense of "answer" |
| Draw | you draw a curve with a finger | a picture we draw |
| Listen | hear only what a tool adds or takes away | Delta, Solo |
| Snapshot | not used | a stored setting in many programs; ours is the Sampler |

**A preset is accepted when** it has a use, a sentence that says what it is for, a level within 3 LU of its mode, a distance of at least 3 audible steps from its nearest neighbour, something for pressure or slide where that makes sense, and one keep vote from a person. Twelve loved sounds beat thirty filled places.

## 8. The improvement loop

Status: the measuring exists (`ct-evaluate`, first full run on 28 December). The loop itself is planned from wave 5 on. At the end of a wave the numbers of 4.13 decide.

```
measure  ->  criticise  ->  fix one thing  ->  measure again  ->  a person listens
   ^                                                                    |
   +-------------------------- not yet -----------------------------------+
```

1. **Measure.** The scans of section 10, on the changed plugin only, under three minutes. Everything at night.
2. **Criticise.** By someone who did not build it: what would a player dislike first? One page, ranked, at most five points. Numbers alone may not be called a critique.
3. **Fix** the first point only. Several changes at once hide which one helped.
4. **Measure again** with the same phrase and both random starts. A difference counts only when it is at least twice the sound's own spread.
5. **Listen.** Old against new, blind, at equal loudness within 0.2 LU.

**Stop when**

- all gates pass and the last round changed nothing by more than one audible step: finished;
- two rounds in a row brought no gain: write down the best number, park it in `KNOWN_FAULTS.md`, go on;
- three rounds have been spent on one plugin in one wave: stop, whatever the state;
- a fix makes another gate fail twice: take it back and change the design instead;
- a listener prefers the old one: the old one stays, even if the numbers of the new one are better.

**Never** change a limit so that a plugin passes. A limit changes in the one file for limits, with a reason, for everybody. When an ear finds a fault, first write the test that would have found it.

## 9. The system that keeps it consistent

### 9.1 One catalogue

Status: planned W3 to W5. Three parts exist: `tools.json`, the plugin list of `ct-suite` and the `index.json` of the Max devices.

```
tables of the tools + presets.json + kits.json + Max index  --generate-->  catalogue.json
quality.json (measured) + quality.yaml (written by people)  -------------^
                                     |
     README numbers, ROSTER, KITS.md, manual, website, search index, tags,
     Racks and their folders, installer lists, issue forms, agent data
```

- Nobody edits `catalogue.json`. The build makes it and fails when a generated text in the repository differs.
- A plugin's folder is its only home. A fact that is needed twice is generated.
- `packaging/parts.json` stays the one description of folders and parts for the installers and reads its counts from the catalogue.
- Three more files are checked by machine: `ids.lock` in each plugin, the word file, and `reserved_words.txt`.

### 9.2 Grades

| Grade | Means | Who can give it |
|---|---|---|
| Draft | Builds and passes the battery. **All 70 plugins of today are here** | machine |
| Bronze | The list "Decide" of 4.13 holds, numbers locked, words, pages and layout checked, presets with uses, manual page | machine and one reviewer |
| Silver | Opened in Live on Windows and macOS: save, reopen, automate, freeze, Push pages | a person with Live |
| Gold | Heard by at least five musicians, weak sounds removed, Racks and a demo set | people |

Grades are given **per mode**. A tool whose modes are all Drafts says so in its window. Whether Drafts ship at all is question 3.

### 9.3 Sounds that stay the same

Every mode has a sound revision. It rises when a reference render changes beyond the limit. An old set opens with the old revision and offers the new one. Status: planned W1.

### 9.4 Names and rights

- Real product names: in `Inputs/`, in this plan and its briefs, in NOTICE and on one documentation page, [COVERAGE.md](COVERAGE.md), worded only as "comparable in what it does", with the sentence that we are independent. Never in the name of a plugin, preset, tag, knob, kit, file or picture. Agent data may carry them if the owner agrees (question 1).
- Presets that break this today: words such as 808, Suitcase, Clavinet and Reese in ten plugins and `kits.json` (15 §9.10). Status: planned W4 and W5, then checked by machine.
- Code is read only under permissive licences and is credited. Nothing from a ROM, a preset or a panel is copied. Protected software is not opened, decompiled or probed, and no trial version is installed to measure it.

**Working names in this plan.** Web search only, 28 December 2026, all results [snippet]. No trademark register was open to us, so a person must look before release. Names of tools are plain words now; what follows is what was searched.

| Name | For | Search result |
|---|---|---|
| Press FX | new tool, W11 | No plugin found in two searches. "Pad FX" was dropped ([plugin](https://support.inmusicstore.com/en/support/solutions/articles/69000825017-2getheraudio-g8tor-s-pad-fx), [drum machine](https://www.akaipro.com/guides/mpc-sample/pad_fx.htm)), "Finger FX" too near to a known one |
| Audio Repair | new tool, W11 | No single product; shops use the words for the whole group |
| Target EQ | new tool, W11 | No plugin; a [mixing plugin](https://www.masteringthemix.com/products/mixroom) calls its curve "Target EQ Curve" |
| Sync Synth | undecided, W12 | No plugin; near: [SyncSawSynth](https://ryukau.github.io/VSTPlugins/manual/SyncSawSynth/SyncSawSynth_en.html). "Edge Synth", "Overtone Synth", "Spectral Synth" dropped |
| Mix Notes, Rises & Falls | bench | No hit for either. "Mix Check" and "Riser" dropped: products |
| Burnish, Pleat | undecided, W12 | No hit in two searches each |
| Stoke | undecided, W12 | No exact hit. [Strokes](https://www.pluginboutique.com/products/11892-Strokes) and [Stoq](https://www.kvraudio.com/product/stoq-by-xoxos/details) are near |
| Handover | undecided, W12 | No hit. Baton was dropped: an [equaliser](https://www.kvraudio.com/product/blonder-tongue-audio-baton-by-antelope-audio) has it |
| Husk | reserve | No hit. Oddment, Remnant and Plectrum were dropped: all three are music products |
| Shared Key | Max device, W9 | No hit |
| Jackdaw, Snippet, Overspill | only titles of briefs | They ship as Electric Piano (Clavichord), Sampler and Delay (Tape heads) |

If one of Burnish, Pleat, Stoke or Handover is built, it gets a plain tool name first, like all others.

### 9.5 One budget for the processor

Status: planned. The performance team has measured all 70 ([PERFORMANCE.md](PERFORMANCE.md)); chords have limits of their own ([synth_chords](briefs/synth_chords.md)).

| Case, 48 kHz, 64 samples | Limit |
|---|---|
| Any silent tool | 0.1 % of a core |
| Simple effect | 5 % |
| Heavy effect, or eight voices | 15 % worst block, 10 % aim for new tools |
| The reference set: the kit "Four on the floor" playing, 6 tracks and 11 plugin instances | 40 % of one core |
| Fifty copies of which forty are silent | 45 % of one core |

## 10. Quality gates, with numbers

Status: the common battery and the scans of `ct-evaluate` are done and cover most rows. Which numbers end which wave stands in 4.13. Most limits are proposals from 22 §3 to §7.

| Gate | Pass |
|---|---|
| Loudness of one note, velocity 0.8 | peak -18 to -9 dBFS |
| Loudest preset, four notes, full pressure | at most +6 dBFS true peak; new tools at most 0 |
| Constant offset | below -60 dBFS |
| Turning any knob | click below -60 dB; change of engine below -45 dB |
| Note start, release, stolen voice | below -60 dB |
| Alias | plain waves -80 dB; drive, folding and FM -60 dB, at the extreme -48 dB; stated exceptions in NOTES |
| Silence after the tail | effects -100 dBFS, instruments -90 dBFS, or a hiss that can be switched off |
| Latency | exact to the sample; Mix at 50 % flat within 0.1 dB |
| 44.1 to 192 kHz | loudness 0.3 LU, pitch 1 cent, decay 5 % |
| Knob travel | at least 5 audible steps from end to end; at most 25 % dead travel; no 5 % move with more than 20 % of the effect |
| Loudness inside a mode | 90 % of sounds within 3 LU of the middle one |
| Effects at their default | within 1 LU of bypass, and clearly heard |
| Pressure and slide | at least 4 audible steps, half of it within 15 ms, the other notes unchanged below -80 dB |
| Without pressure | no preset below -30 LUFS |
| Bend | within 2 cents over ±48 semitones |
| Movement | rate within 0.01 %, steps on the grid within 1 ms, note on the grid gets its own step |
| Parameters | at most 63, first eight are macros, no group cut by a page |
| Load | section 9.5 |
| Formats | `clap-validator` and `pluginval` at strictness 8 without a fault |
| Repair and correction (Audio Repair, Target EQ, EQ, Gate) | a clean or balanced sound stays as it is: identical blocks 99 %, change at most 0.2 dB; musical noise: kurtosis ratio at most 1.1; what is taken away can be heard alone |
| Played effects | nothing held: identical, no delay; a hit on the grid within 1 sample; nothing hangs after 1,000 presses |
| Neutral | Corners in a corner, Reach wide open, Work on "all", every new knob at its start value: identical samples |
| Legend and catalogue sounds | the figures in the brief are met, **and** a listener chooses it in 10 of 12 blind pairs (22 §8.3) or writes a plain verdict. Without it we say "comparable in what it does", never "sounds like" |

## 11. Risks

| Risk | Sign | Answer |
|---|---|---|
| Nobody listens | Wave 5 is merged and Gate A is empty | No release, no waves 11 and 12. More tools make every other problem larger |
| Live does not send bend per note even with 16 channels | The day with Live | Racks with touch on, then ask Ableton, then Max helpers. Do not promise it before |
| 16 channels add 2,096 helper parameters and Live opens an empty panel | The day with Live | Hide them in the wrapper; if that fails, offer the change to the wrapper's authors and stay with one channel |
| **Notes never reach an effect in Live** | The probe | Press FX becomes a Max device or nothing. Tape heads stays a preset group. Vocoder and Harmony take chords from the scale |
| Racks do not load | 17 §9 tests 3 to 5 | `.vstpreset`, then Racks saved by hand |
| The sweep breaks sounds | Checksums differ | References before the sweep starts; one tool at a time; no sound features in wave 5 |
| Two streams edit the same code | Same folder in two lists | One table of waves (4.2); the coordinator holds one table of owners |
| **We chase a catalogue instead of making an instrument** | The list grows, nothing is used | At most three new tools in wave 11, one at a time in wave 12, a stop rule in every brief |
| **Presets are taken for an answer** | COVERAGE says "presets" for 80 products | No row says "covered" before the blind test. Racks on the Push before files in a browser |
| **Repair and correction damage good sound** | Clean pieces change | The first target of both briefs, and a gate in 4.13 |
| Free rivals appear faster than we build | In late 2026 alone: a circuit-modelled mono, [CA-72](https://musictech.com/news/gear/minimoog-model-d-plugin-model-ca-72-free/), a modelled [concert piano](https://www.synthtopia.com/content/2026/12/14/free-physically-modeled-concert-piano-resonant-grand-for-mac-windows/), a modelled [electric piano](https://synthtopia.com/content/2026/12/16/rubigo-electric-piano-is-a-free-physically-modeled-rhodes-style-instrument), a free [equaliser that follows a reference](https://bedroomproducersblog.com/2026/10/03/polarity-meq-dynamic/), a free [clipping repair](https://bedroomproducersblog.com/2026/09/29/leit-audio-unclip/). Live 13 is announced with [more devices of its own](https://www.synthtopia.com/content/2026/11/11/ableton-announces-live-13-adding-step-sequencing-ara-2-support-new-sound-design-tools/), among them a drum synth, a clipper and a transient shaper [snippet] | Every brief says why ours and not that. If the answer is weak, do not build |
| Names | "TR-808" is a registered US mark for plug-in software [snippet, 15]. Owners of the catalogue brands changed in 2026 | Section 9.4; NOTICE is brought up to date before COVERAGE.md is public |
| **Our page looks like a fake installer** | Searches for the catalogues lead to such pages | No product name in title, description, topics or file names. Checksums beside every file |
| Synth becomes a machine nobody understands | Its list grows to about 60 | One owner, eight macros that suffice |
| Unsigned files are blocked on some Windows 11 machines | 16 §1 | Say it on the download page; sign after the first release |

**Patents a person must read.** We saw search extracts only, never a full claim. This is not legal advice. Dates are what the extracts said.

| Patent | Near to | Before | Until then we |
|---|---|---|---|
| US 10,199,024 (tonewheel tones from audio, perhaps to June 2037) | Organ's vibrato line | wave 10 | build no organ out of audio |
| US 8,145,496 (curves over repeated slices, to October 2030) | Stutter's joined steps, Press FX | the release; wave 11 | store no curve over a repeated slice |
| US 10,587,238 (smoothed spectrum, minimum-phase response, to about 2037) | Target EQ | wave 11 | use plain recursive filters or gains on the transform |
| US 12,682,914 (looking for resonances in sub-bands) | EQ Resonances, Target EQ | the release | use one plain transform |
| US 9,225,310 (to June 2034), 9,350,312 | Limiter with several bands | wave 11 | use a fixed rule for the release time, no scored candidates |
| The masking family: US 10,396,744, 10,763,812, 10,972,065, 11,469,731 (to May 2038) | Ducker, Reverb and Delay that duck by band | the release | never compute how loud one sound is under another |
| US 10,635,389, 9,654,869, 9,031,243 (assistants, to 2031 to 2038) | Mix Notes, on the bench | the first line of code | let the person say what a track is |
| US 10,354,634 (voice, noise and room apart, to March 2033) | A voice cleaner, on the bench | the first line of code | build none |
| US 10,430,069 (touching a marked place in a picture of a sound) | Sampler, Granular Synth | wave 7 | play from the place under the finger, not from a stored marker |
| A possible one on separate lanes in wave rows, no number found | Handover, Step Sequencer lanes | wave 12 | use one row without separate lanes |

## 12. What we refuse to build, and why

| Refused | Why |
|---|---|
| A concert grand as an instrument of its own | Value depends on being heard alone, where a model is judged hardest. Free modelled ones exist now. A plain bright piano for stabs comes inside the Sampler |
| The tape-keyboard as a tool | Its two ideas, one fixed take per key and a tape that ends, are two switches in the Sampler |
| Realistic orchestra, solo violin, saxophone, choir with words, workstation sets, **recorded phrases** | They live from recordings of players. We would disappoint and could not ship the content |
| Strummed acoustic guitar, nylon guitar | Same reason. We build the player (Strummer), not the guitar |
| Recorded acoustic drum kits, famous breaks | Rights, and size. The Sampler can open free ones |
| **A pack "instruments of the world"** | We do not sample traditions without their players. Single models where the sources are good |
| The exact recorded cymbals of the 909, the sounds of the LinnDrum | They are recordings in a ROM. We rebuild the storage and play our own drums through it |
| Exact named patches of the D-50, Fairlight, Wavestation, DX7, **and any preset, wavetable or impulse response of a catalogue** | Copying content. We rebuild the technique |
| **Reading the library formats of other makers** | Protected, and their recordings are theirs. Open formats only |
| Patch-cord synthesizer, **a building kit for instruments**, FS1R, Nord Modular, Kyma | Max for Live exists. High effort, few players |
| **A drum sampler on cells, a beat studio, a looper** | Live's Drum Rack, Live and the Push do this |
| A plugin only for breaks | Simpler slices, Stutter plays with slices |
| Pipe organ and accordion, trautonium, hurdy-gurdy, handpan as new tools | Good research, no sign yet that anyone would use them. A preset or Rack that people keep would reopen the question. Handpan shapes are also in court |
| Another 303, string machine, combo organ or "808 plugin" | We have them, or they are one choice in a tool we have |
| Six-note mode in Stoke | Synth does chords |
| Live Sets written by script | They have crashed Live |
| Turning any audio into an organ | The claims of US 10,199,024 |
| Separate loop points per lane in a wave row | Possible patent, not cleared |
| **Stored curves over a repeated slice** | US 8,145,496, perhaps until October 2030 |
| Learned music separation, **undoing a limiter, strong room removal with weights under GPL**, voice cloning, **a learned second singer**, names or tags written by a model that has not heard the sound | No clean rights to what they learned from, or no truth in it |
| **Tuning a voice note by note, painting in a spectrum, film-sound tools, codec preview, dither** | Others are far ahead, Live has it, or it is not music making |
| **Three faders for tones, noise and hits** | A duplicate of what we have. Nobody asked for it |
| **Surround** | Everything here is stereo |
| Skins that imitate hardware | Not ours, and our pictures say more |

Lines and words in bold came with the catalogue. The products behind them stand in [COVERAGE.md](COVERAGE.md).

## 13. The order in one list

| # | Thing | Wave | Kind | Status |
|---:|---|---|---|---|
| 1 | Wrong results repaired | before 1 | repair | running |
| 2 | Fingers, host, saved data block | 1 | framework | planned |
| 3 | Voices everywhere; strings, brass and choir that start and stop like people | 2 | framework, extend | planned |
| 4 | Modes, three pilots, **Layer Synth** | 3 | framework, new | planned |
| 5 | The move, then the sweep of all tools | 4, 5 | framework | planned |
| 6 | **First release** | 8 | release | planned |
| 7 | FM Bass & Drums if its trial says yes, **Multi FX** | 6 | new | planned |
| 8 | Guitar FX in full, **Sampler** | 7 | extend, new | planned |
| 9 | Shared work: Corners, Reach, Work on, listeners, sound parts, six measurements | 9 | framework | planned |
| 10 | Strummer with a hand; the Racks; the first pack | 9 | Max, presets | planned |
| 11 | Synth grown up; growl in Wavetable Synth | 10 | extend | planned |
| 12 | Drum Kit with a machine per drum group, Kick with a struck body | 10 | extend | planned |
| 13 | Electric Piano with measured tables; the mode Clavichord | 10 | extend | planned |
| 14 | Bells & Mallets with object tables; Hand Drums | 10 | extend | planned |
| 15 | Delay, Stutter, Compressor; then the movers | 10 | extend | planned |
| 16 | **Audio Repair**; **Press FX** if the pads work | 11 | new | planned |
| 17 | **Target EQ**; Drive with a curve you draw | 11 | new, extend | planned |
| 18 | Low end, limiter, hits; noise print, meter; own rooms | 11 | extend | planned |
| 19 | One at a time: Feedback mode, Burnish, Pleat, Handover, Stoke, Sync Synth | 12 | new | undecided |

This differs from the critics' order in two points. Extensions come before all new tools, because they are cheaper and players can hear the difference at once. Stoke stands low, because a free, open, circuit-modelled rival with a feedback knob appeared in October 2026 [snippet]. The critic of the catalogue stream wanted Press FX, Audio Repair and the hand for Strummer first; they are the first new things here after the shared work they stand on.

**Reserve from the legends, in order:** buzzing bridge in Plucked Strings, second generator in Organ, chord and strum Rack, Husk after its Rack, Filter (howling pair and triggers), Chip Synth's filter, Lo-fi's converters, Phaser's Lamp, Lead Synth's ondes tone. From the catalogue: table 4.12.

## 14. Questions only the owner can answer

Answered on 28 December 2026 (details in [DECISIONS.md](DECISIONS.md)): Push is used both ways; the suite is **Openata** in the repository `andenick/Openata`; tools have plain names; building does not wait for Gate A; access to Live and the Push on 29 December. The first plan's questions 1 and 4 are thereby closed. The assumption behind each question holds until it is answered.

1. **Product names.** May COVERAGE.md be public, with the names of both catalogues in it, or does it stay in the working folder? And may model numbers such as "808" be search words in the product? *Assumed: the page is public, plain and without pictures, after NOTICE is brought up to date; model numbers only on that page.*
2. **Who reads** the patents of section 11 and looks the names up in the registers, and is there money for a lawyer? *Assumed: nobody yet. So nothing on the bench that needs it is built, and Stutter's joined steps are looked at before the release.*
3. **Who listens?** Two to five musicians for Gate A, ideally one who knows these catalogues well. Do tools that nobody has heard ship as "Drafts", or not at all? *Assumed: they ship and say so.*
4. **Recordings.** May we publish a second repository with free recordings (CC0), about 1.25 GB in eight packs, loaded only on a click? *Assumed: yes, Orchestral Percussion first, the rest only if it is used.*
5. **More than 54 tools?** Wave 11 adds up to three, wave 12 up to five. Are they welcome, and which new instrument would you like to play first? *Assumed: the three of wave 11 yes, wave 12 only on your word, the mode Feedback first.*

## 15. What this plan does not know

- Nothing was heard, built or run for it. Status words rest on the repository, its documents, the evaluator's report of 28 December, 08:12 UTC, and a reading of single files. Teams were changing code while it was written, so a fault named here may be repaired already.
- For the first plan, reports 08 to 15 were read in full except parts of the long table in 13; of 16 to 22 the conclusions and the framework sections. For the merge, the product tables, briefs, extension lists and rights sections of 18 to 21 were read, 22 by its headings and its numbers, and of 29 and 32 the parts on tools and packs.
- The makers' own pages and manuals were hardly ever open to the reports. A function nobody saw may be missing from COVERAGE.md.
- Several sites refused this session (pages of Airwindows, Synthtopia, MusicRadar and one project page were tried for the merge). So every fact about free rivals and names is a search result only.
- Whether 63 controls are enough for the grown Wavetable Synth and Synth is calculated, not tried.
- The split between "Decide" and "Improve" in 4.13 is a judgement. After wave 2 somebody should ask whether it lets bad sounds through.
- Effort was not added up, and no dates are given.
