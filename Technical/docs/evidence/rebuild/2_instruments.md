# Part 2: The instruments. 29 plugins become 14 tools, the new Sampler is the 15th

Written 28 December 2026. Nothing in the repository was changed, nothing was built, nothing was heard.

**Marks.** [counted] = by script from `Technical/plugins/*/src/lib.rs` and `presets.json` today. [read] = I read the file. [search] = I saw only a digest of a search. [memory] = not checked. [ours] = our own judgement.

**Files with this report**
- `(temporary folder)/2_instruments_map.csv`: all 850 old controls, one line each: where it goes, new range, conversion, how many presets move it. Builders work from this file.
- `(temporary folder)/instr/`: the scripts. `design.py` holds the lists below as data, `check.py` tests them.

---

## 0. The short version

1. **The agreed list holds.** All 29 instruments and all seven planned ones have a home. Eight tools are one old plugin each with a new name. The real merging is 21 plugins into six tools.
2. **No sound is lost.** 850 controls become 481 that Live sees, 34 per tool on average, never more than 63. 40 rare ones stay in the window but Live and Push do not see them. One goes: Env to warp (Loom), which no preset and no movement uses. All preset values lie inside the new ranges [counted].
3. **Two tools are hard: Digital Synth (seven engines) and Texture Synth (six).** With one fixed knob per control they need 114 and 91 controls, and not even four engines fit into 63 [counted]. The answer is 16 knobs with a fixed role name ("Brightness", "Edge", "Detail 3") whose exact meaning depends on the mode. The knob's value text says what it is: "Detune 13 ct".
4. **Do not rename parameters while running.** Our wrapper could do it, but Live's behaviour is uncertain (section 2.2). The role names need no renaming.
5. **Strings and Bells & Mallets merge well.** Voice Synth, Digital Synth and Texture Synth are worse on a Push than the separate instruments were. Section 6 says how much.
6. **The three planned analogue synths do not fit into Synth as full citizens.** They need 27, 36 and 25 new controls; 23 places are free.
7. **"Groovebox" promises more than the instrument does.** It plays one part at a time.
8. **The Sampler is the largest single job.** Plugins cannot open files today; section 5.5 lists the seven parts that are missing.

## 1. Where everything goes

| Tool | Modes at first release | Old plugins | Later modes, spare places | Controls Live sees | Window only | Presets | Effort |
|---|---|---|---|---|---|---|---|
| Synth | Poly, Bass | Vesper, Nettle | Lead (Stoke), Layers (Burnish), Folded (Pleat), 3 spare | 40 | 0 | 76 | medium |
| Digital Synth | Wavetable, FM, Phase, Vector, Additive, Chip, Multi | Loom, Sextet, Bend, Compass, Partials, Pixel, **Mosaic** | Wave row (Handover), 4 spare | 32 | 39 | 264 | large |
| Texture Synth | Grains, Drone, Chaos, Terrain, Weather, Moving string | Mist, Hollow, Thicket, Orbit, Weather, **Tether** | 6 spare | 32 | 0 | 227 | medium |
| Sampler | Keys, Slices | new; Snippet inside | 6 spare | 59 | about 5 | 0 | large |
| Electric Piano | Tine, Reed | Tine | Clavichord (Jackdaw), 5 spare | 24 | 0 | 37 | small |
| Organ | one | Drawbar | mode can be added later | 31 | 0 | 37 | small |
| String Machine | one | Hearth | mode can be added later | 23 | 0 | 35 | small |
| Strings | Bowed, Plucked | Rosin, **Zither** | 2 spare | 37 | 0 | 76 | medium |
| Winds & Brass | Clarinet, Saxophone, Flute, Brass | Reed | 4 spare | 26 | 0 | 37 | small |
| Voice Synth | Singers, Gliding voice | Vowel, Wand | 2 spare | 40 | 0 | 76 | medium |
| Bells & Mallets | Struck, Bowls | Anvil, **Bowl** | 2 spare | 34 | 0 | 76 | medium |
| Drum Kit | one | Rudiment | 8 machine choices planned | 48 | 0 | 38 | small |
| Kick | Drawn | Thud | Struck, 2 spare | 23 | 0 | 38 | small |
| Hand Drums | one | Palm | mode can be added later | 28 | 0 | 38 | small |
| Groovebox | one | Satchel | none free | 63 | 1 | 38 | small |

Bold = not in the agreed list, so I chose. Presets are the bank files (861) plus eight built in per plugin (232), together 1,093 [counted].

**Why those four homes**
- **Mosaic: Digital Synth, mode "Multi".** Twelve small engines behind three knobs. Its three knobs are exactly the roles Shape, Brightness and Edge.
- **Tether: Texture Synth, mode "Moving string".** The string swings in slow wind, and pressure can raise a storm. In Strings it would mislead, because nobody hears a string in it.
- **Bowl: Bells & Mallets.** Struck or rubbed objects, 17 of 34 controls serve both.
- **Zither: Strings, mode "Plucked".** 15 of 37 controls serve both the bow and the pick.

**The seven planned ones:** Stoke, Burnish and Pleat go to Synth (section 4.1 shows the lack of room). Jackdaw's struck string goes to Electric Piano as "Clavichord". Its second phase, a harpsichord, is not an electric piano; it belongs in Strings, whose Plucked engine already has pluck place, two strings per note and a box. Handover goes to Digital Synth. Snippet goes to Sampler. Overspill is an effect and belongs to Delay, which is not my part.

## 2. Rules that hold for every tool

### 2.1 Three kinds of control

| Kind | Rule | Number [counted] |
|---|---|---|
| **Shared** | Same id, same meaning, same range in all modes of the tool | 627 of the 850 old controls keep id and value as they are, 4 are converted (next table) |
| **Role knob** | Fixed name in Live. Label, unit and range depend on the mode. Only in Digital Synth (16) and Texture Synth (15) | 178 old controls |
| **Window only** | Has an id, is saved, undone, moved by the movement system and reached by agents. Live and Push do not see it | 40 old controls |

A control that only one mode uses keeps its place and name. In the other modes it is greyed in the window and its value text is "not used".

**The four conversions**

| Old | New | Rule |
|---|---|---|
| Vesper Filter env, ±100 % | Synth Filter env, ±84 semitones | × 84. The code already means seven octaves (`vesper/src/synth.rs` line 279) |
| Zither Pluck place, 0 to 50 % | Strings Position, 0 to 100 % | × 2. Both start at the bridge |
| Anvil Decay, ms | Bells & Mallets Ring, s | ÷ 1000 |
| Anvil Strike, -40 to 6 dB | Strike, 0 to 100 % | share of full loudness; 0 dB becomes 50 % |

### 2.2 Why role knobs are honest, and why nothing is renamed while running

**For the musician.** The mode is the choice of an instrument, not a performance move. "Brightness" is the main brightness control in all seven modes of Digital Synth, whether it is a cutoff in Hz, a tilt in dB or a modulation depth. The window shows the exact name and unit. In Live the value text carries both: `Cutoff 1,500 Hz`, `Tilt -7.5 dB`.

**For recorded automation.** A lane stores the knob position from 0 to 1. The mode is saved in the same Set, so the lane plays back exactly as recorded. After a change of mode the lane moves the same role of another engine. The window says so before the change: "Lanes on the 16 role knobs will do something else in this mode."

**Where the role is only roughly true.** I count 7 of 56 cells in the first eight knobs of Digital Synth: Shape B, South to north, Arp and Scatter under *Warp*, Length and Sweep time under *Motion*, Blur under *Space*. In Texture Synth, Erosion under *Tone* works backwards: more erosion is darker. The value text covers this, the name does not.

**Renaming.** The wrapper we use can ask the host to read all names again (`clap-wrapper-0.18.0/external/clap-wrapper/src/wrapasvst3.cpp`, lines 1743 to 1796) [read]. But:
- a developer reports that Live ignores this request while a Set is loading, so lanes would come back under the wrong name (found by part 5, `5_max_names_outside.md`) [search];
- a [JUCE thread](https://forum.juce.com/t/bug-setlatencysamples-crashes-ableton-live-10-vst3-fixed/40216) reports that Live 10 crashed when a plugin sent this request together with others [search];
- I found no source that says what Live 12 does.

So names stay fixed. **What must be tested in Live before the build:** does the value text change on the device panel and on Push after a change of mode? If not, "Detail 3" stays a riddle in the bare plugin, and the Rack per mode is then the only good way in.

### 2.3 The first eight for each mode

A plugin has one fixed order, so the bare device always opens with the same bank. The **Rack per mode** solves this: its macros carry the right names of that mode. Live allows 16 macros [read, `Inputs/research/14_live_native_integration.md`], which covers the first two banks. These Racks are planned already (`HYPERPLAN.md`); one per mode means 33 for the old instruments and 2 for the Sampler.

| Mode | Eight macros of its Rack |
|---|---|
| Synth, Poly | Cutoff, Resonance, Filter env, Detune, Attack, Release, Drift, Width |
| Synth, Bass | Cutoff, Resonance, Filter env, Filter decay, Accent, Glide, Saw to square, Drive |
| Digital Synth, Texture Synth | Bank 1 of the mode, tables in 4.2 and 4.3 |
| Strings, Bowed | Bow speed, Bow force, Position, Vibrato, Body, Players, Bite, Space |
| Strings, Plucked | Bite, Position, Decay, String, Sympathy, Buzz, Body, Space |
| Voice Synth, Singers | Tongue, Mouth, Tension, Breath, Throat, Vibrato, Singers, Space |
| Voice Synth, Gliding voice | Hand, Lift, Snap, Tone, Voice amount, Vowel, Vibrato, Space |
| Bells & Mallets, Struck | Shape, Hardness, Brightness, Ring, Position, Scrape, Rub, String |
| Bells & Mallets, Bowls | Made of, Strike, Rub, Hardness, Ring, Beat, Overtones, Space |
| All others | Bank 1 of the tool |

### 2.4 How an old preset keeps its sound

1. **The engine code stays as it is**, with its own reverb, chorus and limiter. Between tool and engine sits one table that hands each old control its value. 
2. **Presets store real values** (Hz, ms, %), not knob positions. They pass through unchanged.
3. **Each mode has its own default values.** This is easy to miss. A preset names only what differs from the default, and the defaults differ: in Synth for 10 of 16 shared controls, in Bells & Mallets for 13 of 15 [counted]. Without a default per mode most presets would change.
4. **Movement stores depth as a share of the knob's travel.** Where the range grew, the depth must shrink. Of 661 routes in the banks, 623 stay as they are, 35 are scaled exactly and 3 need a fitted value: *Four-bar opening* and *Pinch it shut* (Nettle, Decay) and *Hall behind the hand* (Anvil, Room time) [counted].
5. **The table also keeps the old limits** for moved values, so a movement that used to stop at 8 kHz still stops there.

**Proof:** a test renders all 1,093 presets through the old and the new path and compares. Goal: difference under -90 dB. Chaos needs the engine's own smoothing left in place, because tiny differences grow in it by design. I did not run such a test.

**Smaller duties**
- 64 of the kit chains name my instruments (Thud 14, Nettle 10, Vesper, Anvil and Sextet 8 each, Compass and Vowel 6 each, Mist 4) and need the new tool name [counted in `crates/ct-kits/kits.json`].
- Two preset names now meet inside Digital Synth: *Square root* (Loom, Pixel) and *Glass whistle* (Loom, Bend). Kits and agents find presets by name, so one of each pair must change, or the search must include the mode. I prefer the second, because the owner wants the names kept.

### 2.5 Choice lists

Every mode list and every list that may grow gets spare places now, because a later entry shifts recorded lanes [read, `HYPERPLAN.md` line 285]. Spare entries are not offered in the window; if one is reached by automation, the last real one sounds. The mode is saved by its name, not by its number. Lists on role knobs are frozen too: 16 places on Source and Shape B, 8 places on every other choice, whatever the mode uses. The price is some empty travel at the end of the knob.

Press to and Slide to become one list per tool. I matched every old entry to a new word by script: no mode ends up with two entries of the same name, none is lost. Words that the present mode lacks are greyed.

### 2.6 When modes differ in ways that clash

| Matter | What differs [read] | Answer |
|---|---|---|
| **Delay** | Digital Synth: Chip 16 samples, Wavetable 4, FM and Phase about 2 by the formula in `down.rs` (their notes say about 5, unreported), others 0. Synth 2 and 2. All Texture engines 0 | One figure per tool: the longest. Digital Synth reports 16 samples, 0.33 ms, and the others are held back by that much. No engine looks ahead, so nothing worse exists |
| **Sidechain** | None of the 29 has one | Nothing to do |
| **Stereo** | All give two channels. Bass and Kick are the same on both sides | Nothing to do. Width is greyed in Bass |
| **Tail** | Bowls 40 s against Struck 10 s; Bass 1.5 s against Poly 10 s. Gliding voice never ends, because a hand sounds without a note | The tail must depend on the mode, as the delay already can (`engine.rs`). Gliding voice may sleep when Lift is 0 and nothing moves Hand or Lift |
| **Voices** | Bass, Kick and Gliding voice play one note. Drone shares six oscillators and one envelope among all keys | Say it in the mode's one-line description: "One note at a time". Do not fake chords |
| **Processor** | Texture: 2.9 to 3.7 % of a core, worst Chaos preset 12.4 %. Digital: Chip 0.3 %, worst FM preset 12.9 % (NOTES files) | Only the chosen engine exists. Limit of 15 % stays per mode |
| **Memory and start** | Wavetable about 11 MB. Grains compute 48 recordings of 131,072 samples at first use, 25 MB, about 0.8 s | Built when the mode is chosen, in the background, shared by all copies |

### 2.7 Changing the mode

1. The new engine is built outside the audio thread. The old one plays on until it is ready, then a short crossfade. Today `prepare` runs only when the host starts the plugin, so this is new. **It is the riskiest shared part.**
2. Each mode remembers its last settings in this copy of the plugin. Going back finds them. One undo step.
3. Level, Mode, Press depth and Slide depth stay when the mode changes; everything else comes from the mode's memory.
4. Mode should be marked "not for automation". Whether Live still shows such a parameter on Push is not known. If it hides it, that is acceptable: Racks and the window choose the mode.

### 2.8 What the framework needs once, for all teams

| Part | Where | Effort |
|---|---|---|
| Table of modes in the plugin definition: engine, map, labels, defaults, tail, delay, picture | `ct-core` `def.rs`, `engine.rs` | medium |
| Mark "window only"; left out of the host's list and of Push pages | `ct-core`, `ct-plugin` `main_thread.rs` | small |
| Digital Synth holds 71 controls in all. The rule "at most 64" must become "at most 63 for the host" | `ct-core/src/def.rs` line 84, `ct-test/src/lib.rs` line 373 | small |
| Building engines in the background, crossfade | `ct-core` `engine.rs`, `ct-plugin` | large |
| Value text with the mode's label, and reading it back | `ct-core` `param.rs` | small |
| Tune and Octave for every mode, added to the bend of each finger. All 29 already follow bend | shell around the engines | small |
| Converter for presets, movement, kits and Racks, with the comparison test | script | medium |

## 3. How the controls divide

"Not used" counts the controls that Live shows and that do nothing in this mode.

| Tool, mode | Controls Live sees | Not used in this mode | Of these in the first eight | Window only |
|---|---|---|---|---|
| Synth, Poly | 40 | 3 | 1 | 0 |
| Synth, Bass | 40 | 20 | 1 | 0 |
| Digital Synth, Wavetable | 32 | 1 | 0 | 1 |
| Digital Synth, FM | 32 | 4 | 0 | 6 |
| Digital Synth, Phase | 32 | 3 | 0 | 0 |
| Digital Synth, Vector | 32 | 4 | 0 | 16 |
| Digital Synth, Additive | 32 | 5 | 0 | 16 |
| Digital Synth, Chip | 32 | 2 | 0 | 0 |
| Digital Synth, Multi | 32 | 4 | 0 | 0 |
| Texture Synth, Grains | 32 | 5 | 0 | 0 |
| Texture Synth, Drone | 32 | 6 | 0 | 0 |
| Texture Synth, Chaos | 32 | 2 | 0 | 0 |
| Texture Synth, Terrain | 32 | 2 | 0 | 0 |
| Texture Synth, Weather | 32 | 7 | 0 | 0 |
| Texture Synth, Moving string | 32 | 4 | 0 | 0 |
| Strings, Bowed | 37 | 9 | 1 | 0 |
| Strings, Plucked | 37 | 13 | 1 | 0 |
| Voice Synth, Singers | 40 | 12 | 2 | 0 |
| Voice Synth, Gliding voice | 40 | 12 | 3 | 0 |
| Bells & Mallets, Struck | 34 | 8 | 2 | 0 |
| Bells & Mallets, Bowls | 34 | 9 | 2 | 0 |

Eight tools with one engine have no unused controls.

## 4. The tools

In the tables, a name in square brackets says which mode uses the control. No bracket: all modes.

### 4.1 Synth: "Openata Synth"

Poly is the twelve-voice analogue synth (Vesper). Bass is the one-voice acid bass with accent and slide (Nettle).

| Bank | Controls |
|---|---|
| 1 Sound | Cutoff (30-18,000 Hz) · Resonance (0-100 %) · Filter env (±84 st) · Filter decay (10-12,000 ms) · Drive (0-36 dB) · Release (5-12,000 ms) · Detune (0-100 ct) [Poly] · Accent (0-100 %) [Bass] |
| 2 Shape | Attack (0.3-8,000 ms) [Poly] · Decay (10-12,000 ms) [Poly] · Sustain (0-100 %) · Glide (0-3,000 ms) · Sub (0-100 %) · Drift (0-100 %) [Poly] · Width (0-100 %) [Poly] · Level (-36 to 12 dB) |
| 3 Oscillators | Wave 1 (4 + 4 spare) [Poly] · Wave 2 (4 + 4 spare) [Poly] · Balance (0-100 %) [Poly] · Pitch 2 (-24 to 36 st) [Poly] · Pulse width (5-95 %) [Poly] · Pulse motion (0-100 %) [Poly] · Cross mod (0-100 %) [Poly] · Saw to square (0-100 %) [Bass] |
| 4 Filter and voices | Filter type (4 + 4 spare) [Poly] · Key follow (0-100 %) · Filter attack (0.3-6,000 ms) [Poly] · Filter sustain (0-100 %) [Poly] · Noise (0-100 %) [Poly] · Sync (off/on) [Poly] · Pitch sweep (±100 %) [Poly] · Voices (6 + 2 spare) [Poly] |
| 5 Touch and play | Press to (5 + 3 spare) · Press depth (±100 %) · Slide to (7 + 1 spare) · Slide depth (±100 %) · Velocity (0-100 %) [Poly] · Accent from (0-100 %) [Bass] · Tune (±24 st) · Mode (5 + 3 spare) |

- **Shared on purpose:** Filter env in semitones; Glide (in Bass only overlapped notes slide); Drive (in Poly into the filter, in Bass after it, both "more dirt at about the same level").
- **Lost:** nothing. Pulse width, Cross mod and Pitch sweep move in 2 of 38 Vesper presets each, Tune in none, but there is room, and Poly would be a poorer analogue synth without them.
- **New travel that no engine has yet:** Drive above 24 dB in Poly, Cutoff above 8 kHz and negative Filter env in Bass. Extend the engine and measure, or let the knob stop there and draw the stop.
- **Pictures:** Poly keeps the twelve voices between the speakers beside the filter curve. Bass keeps the filter for a resting, a hit and an accented note.
- **"Lead" at release.** The owner's list says analogue, bass, lead. Poly already plays leads (its preset group is "Bass & leads"). The mode Lead comes with Stoke.
- **The three planned synths** [counted from the pages in `docs/briefs`, sorted by me]:

| Later mode | Controls in the brief | New ones it needs |
|---|---|---|
| Lead (Stoke) | 56 | 27 |
| Layers (Burnish) | 62 | 36, of which 16 are the second layer |
| Folded (Pleat) | 40 | 25 |

  88 new controls against 23 free places. The way out is the one from Digital Synth: 23 role knobs that the later modes share. Then 4, 13 and 2 controls live in the window only. If that is not wanted, only Lead fits.
- **Effort: medium.** Riskiest point: both are measured, tuned instruments, and Poly is heard first by everybody who opens "Synth". Build this tool first, as the proof of the whole method.

### 4.2 Digital Synth: "Openata Digital Synth"

| Bank | Controls |
|---|---|
| 3 Envelope and play | Attack (0-6,000 ms) · Decay (5-20,000 ms) [not FM] · Sustain (0-100 %) [not FM] · Release (5-15,000 ms) [not FM] · Velocity (0-100 %) [not Chip] · Width (0-100 %) [not Vector, Chip] · Glide (0-2,000 ms) · Play (3 + 1 spare) [not Wavetable] |
| 4 Touch and set-up | Press to (7 + 1 spare) · Press depth (±100 %) · Slide to (7 + 1 spare) · Slide depth (±100 %) · Tune (±24 st) · Octave (±3) · Level (-36 to 12 dB) · Mode (8 + 4 spare) |

**Banks 1 and 2, the 16 role knobs**

| Knob, name in the host | Wavetable | FM | Phase | Vector | Additive | Chip | Multi |
|---|---|---|---|---|---|---|---|
| 1 **Source** | Table (8 choices) | Sound (12 choices) | Shape A (8 choices) | Waves (10 choices) | Morph (0-100 %) | Channel (4 choices) | Model (12 choices) |
| 2 **Shape** | Position (0-100 %) | Harmonics (±100 %) | Blend (0-100 %) | West to east (0-100 %) | Odd and even (±100 %) | Shape (0-100 %) | Structure (0-100 %) |
| 3 **Brightness** | Cutoff (30-18,000 Hz) | Brightness (0-100 %) | Distortion (0-100 %) | Brightness (80-18,000 Hz) | Tilt (-24 to 0 dB) | Tone (500-20,000 Hz) | Brightness (0-100 %) |
| 4 **Edge** | Resonance (0-100 %) | Feedback (0-100 %) | Resonance (0-100 %) | Resonance (0-100 %) | Formant (150-8,000 Hz) | Bits (1-8) | Texture (0-100 %) |
| 5 **Strike** | Filter env (±100 %) | Fade (0.1-10 x) | Sweep (±100 %) | Filter pluck (±48 st) | Fade (0-100 %) | Sweep (±48 st) | Snap (±100 %) |
| 6 **Warp** | Warp (0-100 %) | Clang (0-100 %) | Shape B (8 choices) | South to north (0-100 %) | Stretch (±100 %) | Arp (6 choices) | Scatter (0-100 %) |
| 7 **Motion** | Motion (0-100 %) | Length (0.1-10 x) | Sweep time (20-10,000 ms) | Path size (0-100 %) | Drift (0-100 %) | Vibrato (0-100 %) | Drift (0-100 %) |
| 8 **Space** | Space (0-100 %) | Chorus (0-100 %) | Chorus (0-100 %) | Space (0-100 %) | Blur (0-100 %) | Echo (0-100 %) | Space (0-100 %) |
| 9 **Detail 1** | Warp type (7 choices) | Release (0.1-10 x) | B interval (±24 st) | Path time (100-30,000 ms) | Formant depth (0-30 dB) | Echo time (5 choices) | Snap time (10-4,000 ms) |
| 10 **Detail 2** | Unison (1-7) | Operator 1 (0-200 %) | Detune (0-50 ct) | Path mode (3 choices) | Partials (1-96) | Arp speed (6 choices) | Colour (0-100 %) |
| 11 **Detail 3** | Detune (0-60 ct) | Operator 2 (0-200 %) | Clang (0-100 %) | In time (off/on) | Bloom (0-100 %) | Twin (0-100 %) | Drift rate (0.02-12 Hz) |
| 12 **Detail 4** | Filter (4 choices) | Operator 3 (0-200 %) | Sweep rise (0-3,000 ms) | Wander (0-100 %) | - | Sweep time (5-2,000 ms) | Sub (0-100 %) |
| 13 **Detail 5** | Drive (0-24 dB) | Operator 4 (0-200 %) | B offset (±100 %) | Detune (0-50 ct) | - | Shape move (±100 %) | - |
| 14 **Detail 6** | Key follow (0-100 %) | Operator 5 (0-200 %) | - | - | - | Vibrato rate (1-14 Hz) | - |
| 15 **Detail 7** | Env to position (±100 %) | Operator 6 (0-200 %) | - | - | - | Hit to shape (±100 %) | - |
| 16 **Detail 8** | Sub (0-100 %) | - | - | - | - | Stepped (off/on) | - |

**Window only (39):** four path points (8), corner waves and corner tunings (8) for Vector; 16 drawn partials for Additive; six operator ratios for FM; Motion rate for Wavetable. All of them are drawn or set once. Presets that use them: 13 of 37, 3 of 37, 6 of 38 and 9 of 38 [counted]. These presets sound the same; their knobs are missing on Push.

- **Lost:** Env to warp (no preset, no movement). On Push and in lanes: the 39 above. The hardest loss is FM's ratios, because an FM player turns them while playing.
- **Not used:** Decay, Sustain and Release in FM. A sextet voice has its own envelopes, and its Length and Release are factors ("× 2"), not milliseconds. Making them the same would change all 38 presets.
- **Words changed:** Sextet's Voice is now Sound, Pixel's Voice is Channel, Mosaic's Engine is Model, Bend's Ring is Clang (word rules in `HYPERPLAN.md`).
- **Pictures:** Wavetable: threads through the table. FM: six circles and who bends whom. Phase: the wave and its bent reading. Vector: the map with the path. Additive: the bars, which are also the drawing. Chip: pixels. Multi: twelve tiles and the pad. All seven exist. A strip of seven mode tabs goes above.
- **Presets:** 264 in one list. Browse by mode first, then by use.
- **Wave row (Handover), later:** 56 controls in the brief. Its 36 step values (sound, pitch and length of 12 steps) belong to the drawing; the rest fits the role knobs and the shared page.
- **Effort: large.** Riskiest point: the role knobs. If Live does not refresh the value text, this tool is good only inside its Racks. Second: seven engines share one release; one fault stops all seven.

### 4.3 Texture Synth: "Openata Texture Synth"

| Bank | Controls |
|---|---|
| 1 Eight roles | Space (0-100 %) |
| 3 Envelope and play | Attack (1-8,000 ms) · Decay (10-20,000 ms) [Chaos, Terrain, Moving string] · Sustain (0-100 %) [Chaos, Terrain, Moving string] · Release (5-15,000 ms) · Velocity (0-100 %) · Width (0-100 %) [not Chaos, Moving string] · Glide (0-8,000 ms) [Drone, Chaos, Terrain] · Play (3 + 1 spare) [Chaos, Terrain] |
| 4 Touch and set-up | Press to (9 + 3 spare) · Press depth (±100 %) · Slide to (6 + 2 spare) · Slide depth (±100 %) · Space decay (0.4-20 s) [Grains, Drone, Weather] · Tune (±24 st) · Level (-36 to 12 dB) · Mode (6 + 6 spare) |

**Banks 1 and 2: seven role knobs and Space, then eight details**

| Knob, name in the host | Grains | Drone | Chaos | Terrain | Weather | Moving string |
|---|---|---|---|---|---|---|
| 1 **Source** | Source (6 choices) | Voicing (6 choices) | Interval (6 choices) | Terrain (8 choices) | Falls on (6 choices) | Rest shape (5 choices) |
| 2 **Shape** | Position (0-100 %) | Cross (0-100 %) | Edge (0-100 %) | West to east (0-100 %) | Focus (0-100 %) | Scan path (0-100 %) |
| 3 **Detail** | Grain size (15-900 ms) | Feedback (0-100 %) | Bite (0-100 %) | Orbit size (1-50 %) | Wind (0-100 %) | Hammer (0-100 %) |
| 4 **Amount** | Density (1-80 Hz) | Detune (0-60 ct) | Branch (0-100 %) | Loops (0-100 %) | Drops (0.3-150 Hz) | Tension (0-100 %) |
| 5 **Tone** | Tone (150-18,000 Hz) | Tone (80-16,000 Hz) | Cutoff (80-18,000 Hz) | Erosion (0-100 %) | Colour (0-100 %) | Filter (60-18,000 Hz) |
| 6 **Motion** | Wander (0-100 %) | Drift (0-100 %) | Wind (0-100 %) | Travel (0-100 %) | Gusts (0-100 %) | Motion (0.03-30 Hz) |
| 7 **Extra** | Sparkle (0-100 %) | Grit (0-30 dB) | Flare (±100 %) | South to north (0-100 %) | Rain (0-100 %) | Wind (0-100 %) |
| 9 **Detail 1** | Grain shape (±100 %) | Oscillators (1-6) | Leash (0-100 %) | Petals (2-8) | Ring (20-9,000 ms) | Stiffness (0-100 %) |
| 10 **Detail 2** | Spray (0-100 %) | Wiring (4 choices) | Graft (0-100 %) | Roundness (0-100 %) | Drop notes (7 choices) | Settle (0.1-60 s) |
| 11 **Detail 3** | Detune (0-100 ct) | Shape (0-100 %) | Herd (0-100 %) | Angle (0-180 °) | Drop octave (-1 to 3) | Rest level (0-100 %) |
| 12 **Detail 4** | Sparkle to (5 choices) | Loop length (8-380 ms) | Wind rate (0.03-12 Hz) | Spin (±2 Hz) | Splash (0-100 %) | Place (0-100 %) |
| 13 **Detail 5** | Reverse (0-100 %) | Hold (off/on) | Calm highs (0-100 %) | Travel time (200-40,000 ms) | Gust speed (0.05-4 Hz) | Path (4 choices) |
| 14 **Detail 6** | Timing (7 choices) | - | Flare time (10-6,000 ms) | Fall (±2) | - | Resonance (0-100 %) |
| 15 **Detail 7** | Body (0-100 %) | - | Root (0-100 %) | Body (0-100 %) | - | Key follow (0-100 %) |
| 16 **Detail 8** | - | - | Resonance (0-100 %) | - | - | Spread (0-50 ct) |

- **Lost:** nothing, and nothing goes to the window only.
- **Drone** has one envelope and one velocity for the whole sound. Decay, Sustain and Play stay greyed.
- **Weather** gives its first knob to Falls on; Wind stays in the first eight; Ring moves to the second bank.
- **Pictures:** cloud, network of six, turns of the chaotic system, landscape with orbit, sky, string with scanner. All exist.
- **Effort: medium.** Riskiest point: the first sound. Grains need 0.8 s before they can play. Until then the tool must say "making the recordings" and be silent, not stutter.

### 4.4 Electric Piano: "Openata Electric Piano"

| Bank | Controls |
|---|---|
| 1 Sound | Hardness (0-100 %) · Pickup distance (0.3-6 mm) · Pickup offset (±3 mm) · Decay (300-30,000 ms) · Bell (0-200 %) · Drive (0-30 dB) · Tremolo (0-100 %) · Space (0-100 %) |
| 2 Amp | Tremolo rate (0.3-12 Hz) · Tremolo width (0-100 %) · Speaker (0-100 %) · Tone (±100 %) · Chorus (0-100 %) · Release (30-6,000 ms) · Key noise (0-100 %) · Level (-36 to 12 dB) |
| 3 Touch and set-up | Press to (5 + 3 spare) · Press depth (±100 %) · Slide to (3 + 5 spare) · Slide depth (±100 %) · Velocity (0-100 %) · Wear (0-100 %) · Tune (±24 st) · Mode (3 + 5 spare) |

- One engine, so this is Tine under a new name. Its Type becomes the Mode.
- Wear moves in no preset, but all sound with its default of 35 %, so it does work. It stays.
- **Clavichord (Jackdaw), later:** 20 new controls in phase 1, together 44 of 63. "Clavinet" is a brand name; do not use it.
- **Picture:** the pickup dragged against tine or reed. Clavichord: the string with its two pickups.
- **Effort: small.** Riskiest point: none in the merge.

### 4.5 Organ: "Openata Organ"

| Bank | Controls |
|---|---|
| 1 Sound | Rotor (3 choices) · Brilliance (±100 %) · Percussion (0-100 %) · Key click (0-100 %) · Vibrato (7 + 1 spare) · Drive (0-36 dB) · Mic distance (0.35-3) · Level (-36 to 6 dB) |
| 2 Drawbars | 16 foot (0-8) · 5 1/3 foot (0-8) · 8 foot (0-8) · 4 foot (0-8) · 2 2/3 foot (0-8) · 2 foot (0-8) · 1 3/5 foot (0-8) · 1 1/3 foot (0-8) |
| 3 Keys | 1 foot (0-8) · Percussion pitch (2 choices) · Percussion decay (60-3,000 ms) · Leakage (0-100 %) · Velocity (0-100 %) · Release (3-4,000 ms) · Rotor ramp (0.1-5) · Cabinet (0-100 %) |
| 4 Touch and microphones | Press to (4 + 2 spare) · Press depth (±100 %) · Slide to (3 + 2 spare) · Slide depth (±100 %) · Mic spread (0-180 °) · Horn or drum (±100 %) · Horn top (2,500-14,000 Hz) |

- Drawbar as it is. The nine bars do not fit into one bank of eight; 1 foot opens the next one. That is so today too.
- Its real delay is about 33 samples (0.7 ms) and is not reported, on purpose (`drawbar/NOTES.md`). Keep that.
- **Picture:** the drawbars, which are the controls, and the turning speaker. **Effort: small.** Riskiest point: none.

### 4.6 String Machine: "Openata String Machine"

| Bank | Controls |
|---|---|
| 1 Registers | Cello 16 foot (0-100 %) · Strings 8 foot (0-100 %) · Violin 4 foot (0-100 %) · Tone (0-100 %) · Attack (2-4,000 ms) · Release (20-8,000 ms) · Ensemble (0-100 %) · Space (0-100 %) |
| 2 Ensemble | Age (0-100 %) · Brass (0-100 %) · Body (0-100 %) · Velocity (0-100 %) · Slow swing (0.05-3 Hz) · Fast swing (3-12 Hz) · Flutter (0-100 %) · Width (0-100 %) |
| 3 Touch and phaser | Press to (5 + 2 spare) · Press depth (±100 %) · Slide to (4 + 2 spare) · Slide depth (±100 %) · Phaser (0-100 %) · Phaser rate (0.02-4 Hz) · Level (-24 to 6 dB) |

- Hearth as it is. Dynamics becomes Velocity, Spread becomes Width. Fast swing moves in 2 of 35 presets; there is room, so it stays.
- **Picture:** as today. **Effort: small.** Riskiest point: none.

### 4.7 Strings: "Openata Strings"

| Bank | Controls |
|---|---|
| 1 Sound | Position (0-100 %) · String (0-100 %) · Bite (0-100 %) · Body (0-100 %) · Release (20-30,000 ms) · Vibrato (0-80 ct) [Bowed] · Decay (100-30,000 ms) [Plucked] · Space (0-100 %) |
| 2 Bow | Bow speed (0-100 %) [Bowed] · Bow force (0-100 %) [Bowed] · Players (1-4) [Bowed] · Looseness (0-100 %) [Bowed] · Rosin (0-100 %) [Bowed] · Size (±12 st) [Bowed] · Tremolo (0-100 %) [Bowed] · Attack (2-1,500 ms) [Bowed] |
| 3 Pluck | Sympathy (0-100 %) [Plucked] · Buzz (0-100 %) [Plucked] · Course detune (0-30 ct) [Plucked] · Twang (0-1 st) [Plucked] · Root (12 choices) [Plucked] · Scale (9 + 3 spare) [Plucked] · Sympathy ring (0.3-30 s) [Plucked] · Sympathy from (3 + 1 spare) [Plucked] |
| 4 Play | Play (2 choices) [Bowed] · Glide (0-600 ms) [Bowed] · Vibrato rate (3-8 Hz) [Bowed] · Vibrato after (0-2,000 ms) [Bowed] · Velocity (0-100 %) · Width (0-100 %) · Tune (±24 st) · Level (-36 to 12 dB) |
| 5 Touch | Press to (7 + 1 spare) · Press depth (±100 %) · Slide to (7 + 1 spare) · Slide depth (±100 %) · Mode (2 + 2 spare) |

- **This merge is better than I expected.** The bow and the pick share what players know: Position along the string (0 is at the bridge in both), String from gut to steel (Rosin's String, Zither's Tone), Bite from soft to hard (Rosin's Bite, Zither's Pick), Body, Space, Release. Six of the first eight knobs work in both modes.
- **Lost:** nothing. 22 of 37 controls belong to one mode only, in banks of their own.
- **Pictures:** Bowed: the wave at the bridge laid along the string. Plucked: the played string between the sympathetic ones.
- **Processor:** Bowed is the heaviest instrument of the suite, 7.3 % and 15 % at the start of notes; Plucked 2.9 % (NOTES).
- **Effort: medium.** Riskiest point: Position. 50 % is "ordinary" for the bow and "a quarter of the string" for the pick. The words under the knob must change with the mode.

### 4.8 Winds & Brass: "Openata Winds & Brass"

| Bank | Controls |
|---|---|
| 1 Sound | Breath (0-100 %) · Lip (0-100 %) · Bell (0-100 %) · Growl (0-100 %) · Vibrato (0-80 ct) · Air (0-100 %) · Blare (0-100 %) · Space (0-100 %) |
| 2 Player | Mute (0-100 %) · Tongue (0-100 %) · Players (1-4) · Looseness (0-100 %) · Attack (2-1,200 ms) · Release (15-2,000 ms) · Play (2 choices) · Glide (0-500 ms) |
| 3 Touch and vibrato | Press to (4 + 2 spare) · Press depth (±100 %) · Slide to (4 + 2 spare) · Slide depth (±100 %) · Velocity (0-100 %) · Vibrato rate (3-8 Hz) · Vibrato after (0-2,000 ms) · Width (0-100 %) |
| 4 Set-up | Level (-36 to 12 dB) · Mode (4 + 4 spare) |

- Reed as it is; its Instrument becomes the Mode. Controls mean the same in all four.
- Lip is the player's lip in Clarinet, Saxophone and Brass; in Flute it goes from hollow to edgy. The word is right for all.
- **Picture:** the slices of air in the tube, as today. **Effort: small.** Riskiest point: Brass costs up to 10.2 % (NOTES).

### 4.9 Voice Synth: "Openata Voice Synth"

| Bank | Controls |
|---|---|
| 1 Sound | Tongue (0-100 %) [Singers] · Mouth (0-100 %) [Singers] · Tension (0-100 %) [Singers] · Vowel (0-100 %) [Gliding voice] · Tone (0-100 %) [Gliding voice] · Breath (0-100 %) · Vibrato (0-120 ct) · Space (0-100 %) |
| 2 Singers | Throat (11-21 cm) [Singers] · Singers (1-4) [Singers] · Carry (0-100 %) [Singers] · Nose (0-100 %) [Singers] · Begins with (11 + 1 spare) [Singers] · Consonant time (30-400 ms) [Singers] · Width (0-100 %) [Singers] · Play (2 choices) [Singers] |
| 3 Gliding voice | Voice amount (0-100 %) [Gliding voice] · Snap (0-100 %) [Gliding voice] · Double (0-100 %) [Gliding voice] · Harmony (5 + 3 spare) [Gliding voice] · Root (12 choices) [Gliding voice] · Scale (12 choices + 4 spare) [Gliding voice] · Hand (0-100 %) [Gliding voice] · Lift (0-100 %) [Gliding voice] |
| 4 Play | Attack (1-2,000 ms) · Release (10-4,000 ms) · Glide (0-1,500 ms) · Vibrato rate (3-8 Hz) · Vibrato after (0-2,000 ms) [Singers] · Looseness (0-100 %) · Velocity (0-100 %) · Level (-36 to 12 dB) |
| 5 Touch and set-up | Press to (5 + 1 spare) · Press depth (±100 %) · Slide to (7 + 1 spare) · Slide depth (±100 %) · Tune (±24 st) · Lowest note (24-84) [Gliding voice] · Octaves (1-5) [Gliding voice] · Mode (2 + 2 spare) |

- Singers is the choir (Vowel). Gliding voice is the one-voice instrument that is played by a hand in the air, by the camera or by legato notes (Wand).
- **Not merged although it looks alike:** Tongue and Mouth (two directions of a real mouth) and Vowel (one line from oo to ee); Tension and Tone. A common knob would change the sound of all presets of one mode.
- Ring becomes **Carry**, because in the suite Ring means how long a struck thing sounds.
- **Lost:** nothing. Lift moves in 1 preset and Octaves in 2, but Lift is needed for the camera: 7 routes use it [counted].
- **Pictures:** the throat from the side; the line of the hand over the notes of the scale.
- **Effort: medium.** Riskiest point: the endless tail of Gliding voice (section 2.6).

### 4.10 Bells & Mallets: "Openata Bells & Mallets"

| Bank | Controls |
|---|---|
| 1 Sound | Shape (0-100 %) [Struck] · Hardness (0-100 %) · Ring (0.05-40 s) · Brightness (0-100 %) [Struck] · Rub (0-100 %) · Overtones (0-100 %) [Bowls] · Beat (0-12 Hz) [Bowls] · Space (0-100 %) |
| 2 Strike | Strike (0-100 %) · Scrape (0-100 %) · Build (2-5,000 ms) · Position (0-50 %) [Struck] · String (0-100 %) [Struck] · Stretch (±100 %) [Struck] · Grit (0-100 %) [Struck] · Release (30-30,000 ms) [Struck] |
| 3 Bowls, box | Made of (6 + 2 spare) [Bowls] · Edge (0-100 %) [Bowls] · Turn (0.02-4 Hz) [Bowls] · Swirl (0-100 %) [Bowls] · Water (0-100 %) [Bowls] · Damp (0-100 %) [Bowls] · Box (0-100 %) [Struck] · Box tone (50-500 Hz) [Struck] |
| 4 Touch and room | Press to (7 + 1 spare) · Press depth (±100 %) · Slide to (8 + 2 spare) · Slide depth (±100 %) · Space decay (0.2-20 s) · Width (0-100 %) · Velocity (0-100 %) · Tune (±24 st) |
| 5 Set-up | Level (-36 to 12 dB) · Mode (2 + 2 spare) |

- **Same meaning in both:** Hardness of the mallet, Strike, Rub (a bow in Struck, the mallet round the rim in Bowls), Scrape, Build, Ring, Space.
- **Kept apart:** Release (ms) and Damp (how firmly the hand stops the rim); Brightness (how long the highs last) and Overtones (how loud they are).
- **Lost:** nothing. Anvil's Velocity moves in no preset, but Velocity stands in every tool at the same place.
- **Pictures:** the object that changes from string to bell; the rim seen from above.
- **Effort: medium.** Riskiest point: Strike, the one conversion that is not a straight line. No movement uses it, so the test is simple.

### 4.11 Drum Kit: "Openata Drum Kit"

| Bank | Controls |
|---|---|
| 1 Sound | Tune (±12 st) · Length (25-300 %) · Material (0-100 %) · Snap (0-100 %) · Tone (±100 %) · Drive (0-30 dB) · Space (0-100 %) · Level (-36 to 6 dB) |
| 2 Kick, snare | Kick tune (±24 st) · Kick length (0.2-4 x) · Kick punch (0-100 %) · Kick level (-36 to 12 dB) · Snare tune (±24 st) · Snare length (0.2-4 x) · Snare wires (0-100 %) · Snare level (-36 to 12 dB) |
| 3 Hats | Closed hat tune (±24 st) · Closed length (0.2-4 x) · Closed level (-36 to 12 dB) · Hat metal (0-100 %) · Open hat tune (±24 st) · Open length (0.2-4 x) · Open level (-36 to 12 dB) · Choke (3 choices) |
| 4 Clap, rim | Clap tune (±24 st) · Clap length (0.2-4 x) · Clap hands (0-100 %) · Clap level (-36 to 12 dB) · Rim tune (±24 st) · Rim length (0.2-4 x) · Rim wood (0-100 %) · Rim level (-36 to 12 dB) |
| 5 Toms, cymbals | Tom tune (±24 st) · Tom length (0.2-4 x) · Tom drop (0-100 %) · Tom level (-36 to 12 dB) · Cymbal tune (±24 st) · Cymbal length (0.2-4 x) · Cymbal ping (0-100 %) · Cymbal level (-36 to 12 dB) |
| 6 Touch and kit | Press to (3 + 3 spare) · Press depth (±100 %) · Slide to (3 + 3 spare) · Slide depth (±100 %) · Roll speed (5 choices) · Human (0-100 %) · Velocity (0-100 %) · Width (0-100 %) |

- Rudiment as it is, sorted by drum. Today the tune and length of all drums come first and the rest later; a player wants all of one drum on one page.
- Eight choices "how this drum is made" are planned (`HYPERPLAN.md`): 56 of 63. Then the tool is nearly full.
- Never moved by a preset: Open tune, Clap level, Choke. They stay, because a kit without them has holes.
- **Picture:** pads as handles, pitch against length. **Effort: small**; medium with the eight choices.

### 4.12 Kick: "Openata Kick"

| Bank | Controls |
|---|---|
| 1 Sound | Tune (25-120 Hz) · Punch (0-60 st) · Sweep (4-400 ms) · Decay (40-4,000 ms) · Click (0-100 %) · Drive (0-30 dB) · Tone (200-18,000 Hz) · Level (-36 to 6 dB) |
| 2 Body, click | Curve (0-100 %) · Hold (0-400 ms) · Click tone (500-12,000 Hz) · Click length (0.5-40 ms) · Click noise (0-100 %) · Glide (0-500 ms) · Key follow (0-100 %) · Stop on release (off/on) |
| 3 Touch and set-up | Press to (4 + 2 spare) · Press depth (±100 %) · Slide to (3 + 3 spare) · Slide depth (±100 %) · Roll speed (5 choices) · Velocity (0-100 %) · Mode (2 + 2 spare) |

- Thud as it is. Slide to and Slide depth move in no preset, but stay: Touch is the same in every instrument.
- **Picture:** the fall of the pitch and the wave. **Effort: small.** Riskiest point: Kick has 14 places in the kits, the most of all.

### 4.13 Hand Drums: "Openata Hand Drums"

| Bank | Controls |
|---|---|
| 1 Sound | Tune (±12 st) · Ring (25-400 %) · Overtones (0-100 %) · Hand (0-100 %) · Body (0-100 %) · Slap (0-100 %) · Space (0-100 %) · Level (-36 to 6 dB) |
| 2 Hands, drums | Stroke (5 choices) · Place (0-100 %) · Mute below (0-100 %) · Slap from (0-100 %) · Low drum (±12 st) · High drum (±12 st) · Give (0-100 %) · Buzz (0-100 %) |
| 3 Touch | Press to (5 + 1 spare) · Press depth (±100 %) · Slide to (3 + 1 spare) · Slide depth (±100 %) · Roll speed (5 choices) · Drive (0-24 dB) · Tone (±100 %) · Human (0-100 %) |
| 4 Set-up | Velocity (0-100 %) · Width (0-100 %) · Layout (2 choices) · Split (36-84) |

- Palm as it is. **Picture:** the skin with the hand. **Effort: small.** Riskiest point: none in the merge.

### 4.14 Groovebox: "Openata Groovebox"

| Bank | Controls |
|---|---|
| 1 Sound | Sound (8 choices) · Tone (0-100 %) · Shape (0-100 %) · Motion (0-100 %) · Tail (0-100 %) · Space (0-100 %) · Swing (0-100 %) · Level (-24 to 6 dB) |
| 2 Pitch 1-8 | Pitch 1 (±12 st) · Pitch 2 (±12 st) · Pitch 3 (±12 st) · Pitch 4 (±12 st) · Pitch 5 (±12 st) · Pitch 6 (±12 st) · Pitch 7 (±12 st) · Pitch 8 (±12 st) |
| 3 Pitch 9-16 | Pitch 9 (±12 st) · Pitch 10 (±12 st) · Pitch 11 (±12 st) · Pitch 12 (±12 st) · Pitch 13 (±12 st) · Pitch 14 (±12 st) · Pitch 15 (±12 st) · Pitch 16 (±12 st) |
| 4 Gate 1-8 | Gate 1 (0-100 %) · Gate 2 (0-100 %) · Gate 3 (0-100 %) · Gate 4 (0-100 %) · Gate 5 (0-100 %) · Gate 6 (0-100 %) · Gate 7 (0-100 %) · Gate 8 (0-100 %) |
| 5 Gate 9-16 | Gate 9 (0-100 %) · Gate 10 (0-100 %) · Gate 11 (0-100 %) · Gate 12 (0-100 %) · Gate 13 (0-100 %) · Gate 14 (0-100 %) · Gate 15 (0-100 %) · Gate 16 (0-100 %) |
| 6 Accent 1-8 | Accent 1 (0-100 %) · Accent 2 (0-100 %) · Accent 3 (0-100 %) · Accent 4 (0-100 %) · Accent 5 (0-100 %) · Accent 6 (0-100 %) · Accent 7 (0-100 %) · Accent 8 (0-100 %) |
| 7 Accent 9-16 | Accent 9 (0-100 %) · Accent 10 (0-100 %) · Accent 11 (0-100 %) · Accent 12 (0-100 %) · Accent 13 (0-100 %) · Accent 14 (0-100 %) · Accent 15 (0-100 %) · Accent 16 (0-100 %) |
| 8 Touch and steps | Press to (5 + 3 spare) · Press depth (±100 %) · Slide to (3 + 3 spare) · Slide depth (±100 %) · Sequencer (3 choices) · Step (6 choices) · Scale (6 choices) |

- Satchel has 64 controls today, one too many for Live together with the wrapper's own. **Length** (1 to 16 steps) goes to the window, where it is the end mark of the pattern. 5 of 31 presets that I could read use it, no movement does. They sound the same.
- The page with Touch comes last here, against the house rule, because only so do the 48 steps stay in eights.
- **No place is free.** Anything new needs the planned data block for steps, which would take the 48 steps out of the list and give up their lanes.
- **The name.** Satchel plays one part: one sound, one pattern, moved by the key you hold. A groovebox is a drum part, a bass and a melody together. By the owner's own rule, tools are called what they are. "Step Synth" would be true. See the questions.
- **Picture:** the drawn steps. **Effort: small.** Riskiest point: Push pages. The steps must stay in eights.

## 5. The Sampler: "Openata Sampler"

### 5.1 What it is for

You drop in a sound, or press Capture. It is cut into pieces that lie on the pads. You play them, press to repeat them in time, slide to move where they start, and turn one knob to make them sound like an old machine.

| Step | On the Push |
|---|---|
| **Take in** | Drop a file on the window, or Capture keeps the last bars |
| **Cut** | By hits, by equal parts, by the grid or by hand, up to 64 slices from the first pad on |
| **Play** | Each pad one slice. Or one slice over the keys |
| **Choke** | A slice stops itself, all others, or its group. Open and closed hat in one loop, without a Drum Rack |
| **Stretch** | Follow the song: hits stay sharp and move to the grid. Or stretch the tone. Or the coarse buzz of old machines |
| **Press** | Default Repeat: the held slice repeats at 1/16, louder with the finger. Others: Brightness, Pitch fall, Swell, Vibrato, Damp |
| **Slide** | Default Start: the next repeat begins later in the slice. Others: Cutoff, Pitch, Length |

### 5.2 Against Live's own

| | Live is better | Ours is better |
|---|---|---|
| Getting sounds | Browser, drag from any clip, Push's own slice layout | - |
| Stretching | Warp has years of work behind it. Ours will not beat it | The buzzing stretch as a sound of its own |
| Real instruments | Sampler has zones for key, velocity and round robin. We should not copy that | - |
| Playing | - | Pressure repeats, slide moves the start, per finger. Choke groups in one device |
| Sound | - | Converters from 12 bit to console, filter per voice, chords printed into the recording |
| Included sounds | - | Recordings made by our own models, with a knob for how many of them cover the keys |
| Push without computer | Works | Plugins do not run there |

Simpler slices and warps, Sampler does multisamples and cannot slice or warp ([search](https://www.scribd.com/document/797996705/live12-manual-en), a copy of the manual; the comparison of quality is [ours]). **If we only copy Simpler, nobody needs it.** The reason to exist is touch and character.

### 5.3 Modes and controls

Modes: **Keys** (one recording over the keyboard) and **Slices** (one recording cut over the pads), six spare. "One shot" is not a mode but a setting of On release.

| Bank | Controls |
|---|---|
| 1 Sound | Start (0-100 %) · Length (0-100 %) · Pitch (±24 st) · Stretch (25-400 %) · Cutoff (30-20,000 Hz) · Converter amount (0-100 %) · Release (5-12,000 ms) · Space (0-100 %) |
| 2 Touch and pads | Press to (6 + 2 spare) · Press depth · Slide to (4 + 4 spare) · Slide depth · Repeat (1/4 to 1/64, 9 choices) · Swing (50-75 %) · Choke (Off, Same pad, All, Groups) · Level (-36 to 12 dB) |
| 3 Playing | Stretch by (Speed, Hits, Tone, Cycle + 4 spare) · Cycle (10-90 ms) · Fit to song (Off, 1/2 to 8 bars) · On release (Stop, Play on, Hold) · Reverse (off/on) · Loop (Off, Forward, There and back) · Loop start (0-100 %) · Loop length (0-100 %) |
| 4 Slices [Slices] | Cut by (Hits, Equal parts, Grid, By hand + 4 spare) · Sensitivity (0-100 %) · Parts (2-64) · Slice plays (Itself, To the end) · First pad (0-127) · Shuffle (0-100 %, chance of another slice) · Slice fade (0-50 ms) |
| 5 Filter and envelope | Filter type (4 + 4 spare) · Resonance · Filter env (±84 st) · Filter decay (10-12,000 ms) · Key follow · Attack (0-8,000 ms) · Decay (10-12,000 ms) · Sustain |
| 6 Our recordings [Keys] | Recording (Own sound, 10 of ours + 5 spare) · Spacing (1-48 keys) · Chord (9 + 3 spare) · Inversion (0-3) · Chord spread · Strum (0-200 ms) · One take per key (off/on) · Tape end (off/on) |
| 7 Character | Converter (Clean, 12 bit, 8 bit, Console + 4 spare) · Converter rate · Converter drive · Hiss · Wobble · Drift · Width · Velocity |
| 8 Set-up | Play (3 + 1 spare) · Glide (0-3,000 ms) · Tune (±24 st) · Mode (2 + 6 spare) |

59 controls, four free. Not in Live's list: the positions of the cuts, and level, pitch, direction and choke group of each slice. They belong to the drawing. Start and Pitch keep their meaning in both modes; in Slices they count within each slice. The ranges are proposals, nothing is measured.

**Picture.** The wave over the full width, cut with real gaps like tape on a table. The sounding slice lifts, a line runs through it. Drag a cut to move it. In Keys: one frame per recording, as in the Snippet brief.

### 5.4 What exists already

| Part | State [read] |
|---|---|
| Design of a slicer for pads ("Offcut") | `Inputs/research/10_legends_drums_samplers.md` 3.6: cutting, 16 pads, repeat, targets. It advises a Max device first |
| Design of the recordings part ("Snippet") | `docs/briefs/snippet.md`, 40 controls. All are in the list above, except Image filter (window) |
| Reading a recording cleanly at any pitch | `cloudbank`: long-filter reader with three darker copies. Images -58 to -68 dB. Best base |
| Stretching the tone | `cloudbank`: grains that move by up to 16 ms to fit the last one. Pitch within 1.9 cents |
| Finding hits; finding the pitch | `ct-dsp`: `TransientDetector`, `Yin` |
| Repeat in time with pressure | `satchel` Stutter, `thud` and `rudiment` Roll |
| Recordings made by our models | `ct-bank`: planned, the crate does not exist. Mist already makes 48 in memory at start |
| Converters | planned in `ct-dsp` |

### 5.5 What is missing to load a file

1. **Dropping on the window.** The window library knows dropped files on all three systems (`baseview-0.4.2`), but the layer that ties it to our interface does not pass them on (`egui-baseview-0.9.0`) [read: no mention of it in its source]. A small change there, or our own copy.
2. **A file dialog**, for people who do not drag.
3. **Reading formats.** WAV can use a library that the project already uses in `ct-agent` (`hound`). AIFF, FLAC and MP3 need more; check each licence. Test files that lie about their length.
4. **A background worker** in the plugin: read, convert the rate, find hits, then hand the finished sound to the audio thread without waiting. The same worker builds engines (section 2.7).
5. **Saving.** Today the state holds only named values. A recording needs a data block. Live's "Collect All and Save" cannot see files that a plugin opened [memory], so a link alone breaks when the Set moves. Proposal: up to 20 s mono or 10 s stereo stay inside the Set (about 2 MB at 16 bit); longer ones are copied once into the Openata folder and found again by their content.
6. **Missing file:** a clear line in the window, the pattern of cuts kept, silence, no error box.
7. **For agents:** loading only from places the user opened before. A remote command must not read any file on the computer.

**Not known:** whether Live lets you drag from its browser and from a clip onto a plugin window on Windows. Test first. If not, Live's own Simpler is so much quicker that ours loses.

### 5.6 Recordings we may ship

- **Yes:** everything our own instruments make. The ten in the Snippet brief. For cutting: 8 drum loops and 4 bass or chord loops, played from our 28 kits, with the light dirt of our own effects. Sounds the owner records himself, if he puts them under the project's licence.
- **With proof for each file:** recordings given to the public without conditions (CC0), with link, author and date noted.
- **No:** anything with "no commercial use" or "same licence" conditions, sample packs even if free, factory sounds of any product, Live's own packs, pieces of released music, the famous orchestra hit.

### 5.7 Order and effort: large

1. One file by dropping, Keys, Slices by hits and by parts, choke, Repeat, Start, filter. Listen. 
2. Converters, Fit to song, Capture.
3. Recordings from `ct-bank`, chords, tape end.

Riskiest point: saving recordings in Sets safely. A lost sample is worse than any missing function. Second: hits that are found wrongly; so cuts must be easy to move by hand.

For Push without a computer only a Max version works. "Openata Sampler Lite" is a separate job.

## 6. Where merging makes things worse

| Tool | What gets worse | How bad |
|---|---|---|
| **Digital Synth** | On Push you read "Edge" and "Detail 4" instead of "Feedback" and "Drive". 264 presets in one place. FM loses its ratios on Push. Seven engines share one release | The largest loss. **FM would be better alone:** the owner named "FM Synth" himself, its envelopes fit none of the others, and alone all 32 controls would have their own names |
| **Texture Synth** | The same role names. 9 of 32 controls are idle in at least one mode. Drone and Weather are not played like synths at all | Clear, but few people will automate more than the first eight |
| **Voice Synth** | A choir for chords and a one-voice line for a hand in the air. 24 of 40 controls work in one mode only | Two separate instruments would be easier to explain. The shared name helps finding |
| **Synth** | In Bass 20 of 40 controls do nothing. Nettle had 19 and all worked | Mild: seven of the first eight work |
| **Strings, Bells & Mallets** | 9 to 13, and 8 to 9 controls do nothing | Mild. The shared controls make sense |
| The other eight | Nothing | - |

**What gets better:** one place to learn, one envelope page, one touch page, a mode change keeps the melody and the automation of Attack, Release, Glide and Level. And 21 windows become six.

**My advice on FM:** keep it as a mode now, and add a Rack called "FM Synth (Openata)" so that the words are found. A separate FM Synth can be added after the release at any time. The other direction, taking a mode away, is not possible.

## 7. Order of work

1. **Test in Live** with one small test plugin: does the value text refresh after a change of mode (device panel, Push, after loading the Set); is a parameter that is "not for automation" shown; does a Rack with 16 named macros load.
2. **Framework** (section 2.8), first the table of modes and the comparison test.
3. **Synth** as the proof: two engines, 18 kit places, important to the owner.
4. The eight tools with one engine: names and pages only.
5. Strings, Bells & Mallets, Voice Synth.
6. Texture Synth, then Digital Synth.
7. Sampler beside this, by its own team, because it touches other parts.

None of the later modes (Lead, Layers, Folded, Clavichord, Wave row, Struck kick) before somebody has listened to what exists.

## 8. What I did not check

- Nothing was heard, built or run. "Sounds the same" follows from unchanged engine code and unchanged values, not from a test.
- How Live and Push treat value text, parameters that are not for automation, and dropped files.
- Seven built-in presets of Satchel use a shorthand my script cannot read. Its counts cover 31 of 38.
- Whether other places than `def.rs` and `ct-test` assume at most 64 controls. A search in `ct-core`, `ct-plugin` and `ct-ui` showed none.
- Whether Tune by bend sounds right in every mode; drums may scale bend in their own way.
- Processor figures come from the NOTES files, not from a new measurement. `Outputs/performance/load.csv` holds only one of my instruments (Thud).
- The Light versions for Max are handled in part 5. From my side: Synth Lite is the mode Bass, Digital Synth Lite is Phase, Texture Synth Lite is Drone and Weather in one device.
- The role names were chosen by me at the desk. A musician should try them on a Push.
- The number 64: Ableton's own page on Options.txt gives 64 as the default limit [search]; older pages say 32.
