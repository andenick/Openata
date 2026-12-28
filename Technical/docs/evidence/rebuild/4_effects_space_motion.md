# Part 4: effects for space, time, pitch and movement

28 December 2026. Eighteen old plugins become eight tools. Nothing was built or listened to for this report; every number was read or counted in the source, and section 13 says what was not checked.

Paths are relative to `Technical`. "Counted" means counted by `(temporary folder)/p4/check.py` and `reach.py` from `plugins/<slug>/src/lib.rs` (parameters, essentials) and `plugins/<slug>/presets.json`. The control lists below are printed from the same data file (`p4/design.py`), so lists and counts cannot disagree. If another team changes a preset, run `python3 check.py` again.

## 1. Result

| New tool | Old plugins | Modes | Controls before | Controls now | Presets | Kit devices | Effort |
|---|---|---|---|---|---|---|---|
| Reverb | clearing, places, lantern, stillness | Smooth, Rooms, Shimmer, Freeze | 60 | **30** | 118 | 24 | large |
| Delay | orchard (and Overspill later) | none | 25 | **25** | 38 | 13 | small |
| Modulation | sway, spiral, tide, whirl, tracer | Chorus, Ensemble, Widen, Flanger, Phaser, Tremolo, Rotary, Drawn | 129 | **58** | 162 | 10 | large |
| Stutter | scatter, slowtime | none, two stages in a row | 61 | **58** | 64 | 5 | medium |
| Pitch | chorale, twin, skew | Harmony, Double, Frequency | 42 | **30** | 84 | 5 | medium |
| Granular FX | cloudbank | none | 17 | **18** | 35 | 2 | small |
| Vocoder | graft | none | 15 | **16** | 29 | 2 | small |
| Resonator | sympathy | none | 14 | **14** | 26 | 1 | small |
| **Sum** | 18 | | **363** | **249** | **556** | **62** | |

What the check found:

- **Every old control has a place or is cut on purpose.** 284 of the 363 keep the same knob positions, so presets and movement carry over without any conversion. 57 are converted. 22 go; no preset loses a value through them.
- **All 4,906 values that the 556 presets store for kept controls fit the new ranges.** 3,831 keep their position, 1,075 are converted in real units.
- **Of 226 movement routes, 222 stay exact.** Four (all on Decay) keep start and end, and differ by at most 5 % on the way (section 4).
- **No tool passes 63 controls.** Modulation and Stutter have 58, which leaves 5 each.

The main cost is not sound, it is reach on Push. See section 3.

## 2. How the merge works

1. **Knobs are merged, not engines.** Each old engine keeps its own filters, its own ducking and its own law for Mix. That is what makes old presets identical.
2. **One position, one reading per mode.** The host stores 0 to 1 for a control. The mode decides label, unit and range. In the tables, *reading* marks a control that does this. It is allowed only if
   - the one name the host shows is true in every mode,
   - right means "more" or "brighter" in every mode, or the centre is neutral in every mode,
   - every position is a usable sound in every mode.
   The value text carries the label: "Early 45 %", "Centre 900 Hz", "Voice 1: 3rd up". The host asks for that text live, so it is right even if Live never refreshes a name.
3. **What this means for recorded automation.** A line recorded in one mode keeps its sound as long as the mode stays. If the mode changes, a *same* control keeps its real value (2 s stays 2 s), and a *reading* control keeps its position and takes the new meaning. This is stated in the help text of Mode.
4. **Changing the mode.** In our window, the *reading* controls go to the last values used in that mode, or its defaults, as one undo step. From Push or an automation lane they keep their position, because the plugin cannot tell the two apart and must not write over automation.
5. **A control the mode does not use** disappears from our window. In the host it stays, does nothing and reads "not used in this mode".
6. **Mode is control 1, Mix is control 8.** Mode cannot be a target of built-in movement: the engine asks for its latency without movement (`crates/ct-core/src/engine.rs`), so a moving mode would break timing.
7. **Spare places.** VST3 divides a list by its length, so adding an entry later shifts old automation. These lists get spare steps now: every Mode, Type and Place B, Second, Character, the step effects, Shape, Carrier, Chord and both Scale lists. Spare steps read as the last entry. All other lists are final.
8. **Only the chosen engine runs.** A change between modes of equal latency crossfades over about 100 ms. A change between modes of different latency makes the host restart the plugin: a short gap, and the tail is lost.

### Needed from the frame, once for all teams

| Need | Why | Size |
|---|---|---|
| A control table per mode in `ParamSpec` and `PluginDef` | rule 2 | large: up to 130 uses of `.params` in 28 source files of 9 crates (counted with grep) |
| Fixed parameter numbers that do not depend on the order | today `ClapId` = position in the list (`crates/ct-plugin/src/main_thread.rs`), and the wrapper uses it as the VST3 id. A control added after the release could only go to the last Push bank | small now, impossible later |
| Agent interface: read and write in the reading of the current mode; in one change, Mode is applied before the rest | otherwise "Tone 900 Hz" is refused | small |
| Window: strip of modes above the picture, only groups of the active mode | rule 5 | medium |
| Start presets and Racks per mode, eight macros of that mode by name | section 3 | small, `ct-loader` writes Racks already |
| Remote-control pages per mode (CLAP) | other hosts | small |
| Converter for presets and kits, and a comparison old against new | section 4 | medium |

**If the per-mode table is refused,** one slot per distinct meaning needs 37 controls for Reverb and 36 for Pitch. Modulation would need 75 with Drawn and 58 without, so Drawn would have to leave (counted).

## 3. Reach on Push: the honest answer about "four effects under one Mode"

Live gives a plugin its controls in order, eight per bank, and the plugin cannot name the banks (`../Inputs/research/01_platform.md`, section 6; inferred for Push 3). The table counts how many of the settings that presets change lie on the first bank, before and now. Step patterns, points and taps are left out.

| Mode | Old plugin | Bank 1 before | Bank 1 now | Bank 2 now | Later | Bank 1 controls without function |
|---|---|---|---|---|---|---|
| Smooth | clearing | 73 % | 48 % | 40 % | 12 % | Type |
| Rooms | places | 72 % | 63 % | 22 % | 14 % | Freeze |
| Shimmer | lantern | 70 % | 50 % | 30 % | 20 % | none |
| Freeze | stillness | 86 % | 52 % | 48 % | 0 % | Type, Size |
| Chorus to Flanger | sway | 82 % | 70 % | 29 % | 2 % | none |
| Phaser | spiral | 84 % | 67 % | 29 % | 4 % | none |
| Tremolo | tide | 84 % | 81 % | 7 % | 12 % | none |
| **Rotary** | whirl | 60 % | **40 %** | 29 % | 32 % | Beat |
| **Drawn** | tracer | 60 % | **43 %** | 12 % | 45 % | none |
| **Stutter, pattern** | scatter | 60 % | **31 %** | 52 % | 17 % | none, but they share the bank |
| **Stutter, tape** | slowtime | 86 % | **43 %** | 44 % | 14 % | same |
| Harmony | chorale | 75 % | 55 % | 24 % | 22 % | Delay, Feedback |
| Double | twin | 86 % | 74 % | 24 % | 3 % | Feedback |
| Frequency | skew | 85 % | 78 % | 11 % | 10 % | none |
| Delay, Granular FX, Vocoder, Resonator | | 65, 59, 69, 72 % | the same | | | none |

**So: Chorus, Phaser and Tremolo stay almost as quick, Rotary and Drawn do not.** With the mouse nothing is lost, because our window shows only what the mode uses. On Push the bare plugin is slower by one bank for most settings.

**The remedy is the Rack.** The loader ships one Rack per mode, "Openata Modulation, Phaser", with that mode's eight macros by name. Then the browser finds "phaser", and Push shows the old first bank. This must exist before the merge ships, not after.

**First test in Live, half an hour:** a small plugin renames two controls when the mode changes. The wrapper passes new names on (`wrapasvst3.cpp`, `CLAP_PARAM_RESCAN_INFO`); whether Live's panel and Push show them is unknown. If they do, the first bank can carry fitting names too. The design does not depend on it.

### First eight, by mode

| Tool, mode | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Reverb, Smooth | Mode | (Type) | Decay | Size | Early | Tone | Freeze | Mix |
| Rooms | Mode | Place | Decay | Size | Morph | Tone | (Freeze) | Mix |
| Shimmer | Mode | Interval | Decay | Size | Shimmer | Tone | Freeze | Mix |
| Freeze | Mode | (Type) | Decay | (Size) | Smear | Tone | Freeze | Mix |
| Delay | Time | Feedback | Character | Tone | Diffuse | Wobble | Duck | Mix |
| Granular FX | Position | Size | Density | Pitch | Texture | Spread | Freeze | Mix |
| Modulation, Chorus, Ensemble, Widen, Flanger | Mode | Rate | Beat | Depth | Width | Feedback | Tone | Mix |
| Phaser | Mode | Rate | Beat | Depth | Width | Feedback | Centre | Mix |
| Tremolo | Mode | Rate | Beat | Depth | Pan | Shape | Split | Mix |
| Rotary | Mode | Speed | (Beat) | Loudness swing | Mics | Balance | Horn top | Mix |
| Drawn | Mode | Rate | Length | Volume | Spread | Filter | Closed at | Mix |
| Stutter | Chance | Repeat | Length | Speed | Window | Reverse | Stop | Mix |
| Pitch, Harmony | Mode | Voice 1 | (Delay) | Drift | Formant | Width | (Feedback) | Mix |
| Double | Mode | Detune | Delay | Drift | Tone | Width | (Feedback) | Mix |
| Frequency | Mode | Shift | Delay | Motion | Tone | Width | Feedback | Mix |
| Vocoder | Bands | Formant | Attack | Release | Carrier | Morph | Noise | Mix |
| Resonator | Root | Scale | Decay | Brightness | Spread | Exciter | Voices | Mix |

Brackets: not used in this mode.

Macros of the start Rack where they should differ from bank 1. **Smooth:** Decay, Size, Pre-delay, Tone, Low cut, Duck, Freeze, Mix. **Rooms:** Place, Place B, Morph, Size, Decay, Tone, Low cut, Mix. **Shimmer:** Interval, Shimmer, Decay, Swell, Climb, Tone, Duck, Mix. **Freeze:** Freeze, Decay, Smear, Tone, Low cut, Swell, Motion, Mix. **Rotary:** Speed, Drive, Balance, Distance, Mics, Ramp, Horn top, Mix. **Phaser:** Rate, Beat, Motion, Stages, Centre, Depth, Feedback, Mix. **Tremolo:** Rate, Beat, Depth, Pan, Shape, Harmonic, Split, Mix. **Drawn:** Shape, Length, Volume, Filter, Closed at, Resonance, Smooth, Mix. **Harmony:** Voice 1, Voice 2, Voice 3, Key, Scale, Formant, Drift, Mix. **Double:** Voices, Detune, Delay, Drift, Width, Tone, Keep below, Mix. **Stutter, pattern:** Chance, Repeat, Length, Pitch, Fade, Mutate, Seed, Mix. **Stutter, tape:** Speed, Window, Reverse, Stop, Crossfade, Tone, Keep below, Mix.

## 4. How presets are carried over

A converter reads the old `presets.json` and the essentials, writes the new `presets.json` and rewrites the 62 kit lines of these plugins (`crates/ct-kits/kits.json`). Kits name presets by text, so names must be unique inside a tool. **One name occurs twice: "Glacier"** (lantern and stillness, both now in Reverb). No kit uses it. Rename one, for example "Glacier, held".

Routes that are not exact, all because two curved ranges became one:

| Preset | Route | Way | Largest difference on the way |
|---|---|---|---|
| clearing, Open hand, open sky | open hand to Decay | 1.3 to 9 s | 1.1 % |
| clearing, Lift the roof | hand height to Decay | 0.8 to 12 s | 2.2 % |
| lantern, Hands around a flame | hands apart to Decay | 3.5 to 14 s | 1.1 % |
| stillness, Lift into the haze | hand height to Decay | 1 to 14.8 s | 5.0 % |

"Octave trapdoor" (orchard) steps between two note lengths, 1/8 and 1/4; with the new depth of 3/21 it hits both exactly.

**Gate before old code is deleted:** render all 556 presets through the old and the new plugin with the same input, song position and random seed, line up the latency, and subtract. Target: the difference stays below -100 dBFS for every preset without a converted control, and below -80 dBFS for the rest. Keep the old crates until this passes.

Browser: Reverb would open with 118 presets, 35 of them "Essentials". The list needs a row of modes as its first filter. Mode is a stored value of every preset, so no new data is needed.

## 5. Reverb

**Modes.** Smooth = clearing, Rooms = places, Shimmer = lantern, Freeze = stillness; four spare steps (a live spring from the Overspill plan is the first candidate). "Smooth" and not "Hall", because Rooms has a place called "Concert hall" and Smooth covers small to endless.

`=` same knob positions as before, `~` value converted, `-` not used. "New" means the mode did not have this control; the value given sounds as before.

| No. | Name in the host | Smooth | Rooms | Shimmer | Freeze | Kind |
|---|---|---|---|---|---|---|
| | **Bank 1** | | | | | |
| 1 | **Mode** | chosen here | chosen here | chosen here | chosen here | 8 positions |
| 2 | Type | - | Place, 10 entries of 16 ~ | Interval, 7 entries of 16 ~ | - | **reading** |
| 3 | Decay | 0.2 to 30 s ~ | 20 to 500 % of natural = | 0.2 to 30 s ~ | 0.2 to 30 s ~ | **reading** |
| 4 | Size | 0 to 100 % = | 25 to 400 % = | 0 to 100 % = | - | **reading** |
| 5 | Amount | Early, 0 to 100 % = | Morph, 0 to 100 % = | Shimmer, 0 to 100 % = | Smear, 0 to 100 % = | **reading** |
| 6 | Tone | -100 to 100 % ~ | -100 to 100 % = | -100 to 100 % ~ | -100 to 100 % ~ | same |
| 7 | Freeze | off, on = | - | off, on = | off, on = | same |
| 8 | Mix | 0 to 100 % = | 0 to 100 % = | 0 to 100 % = | 0 to 100 % = | same |
| | **Bank 2** | | | | | |
| 9 | Duck | 0 to 24 dB = | 0 to 24 dB = | 0 to 24 dB = | - | same |
| 10 | Pre-delay | 0 to 250 ms = | 0 to 250 ms = | 0 to 250 ms (new, 0) | - | same |
| 11 | Low cut | 20 Hz to 2 kHz ~ | 20 Hz to 2 kHz ~ | 20 Hz to 2 kHz ~ | 20 Hz to 2 kHz = | same |
| 12 | Swell | - | 0 to 4000 ms ~ | 0 to 4000 ms = | 0 to 4000 ms ~ | same |
| 13 | High cut | 500 Hz to 20 kHz ~ | - | - | 500 Hz to 20 kHz = | same |
| 14 | Width | 0 to 150 % = | 0 to 150 % ~ | - | 0 to 100 % = | **reading** |
| 15 | Motion | 0 to 100 % = | - | 0 to 100 % = | 0 to 100 % = | same |
| 16 | Level | -24 to 12 dB (new, 0) | -24 to 12 dB (new, 0) | -24 to 12 dB (new, 0) | -24 to 12 dB = | same |
| | **Bank 3** | | | | | |
| 17 | Duck return | 40 to 3000 ms ~ | 40 to 3000 ms (new, 345 ms) | 40 to 3000 ms = | - | same |
| 18 | Bass length | 25 to 250 % ~ | 25 to 250 % = | 25 to 250 % (new, 85 %) | - | same |
| 19 | Damp from | 1 to 14 kHz = | - | 1 to 14 kHz (new, 5000 Hz) | - | same |
| 20 | Climb | - | - | 0 to 100 % = | - | one mode |
| 21 | Second | - | - | 8 entries of 16 ~ | - | one mode |
| 22 | Blend | - | - | 0 to 100 % = | - | one mode |
| 23 | Place B | - | 10 entries of 16 ~ | - | - | one mode |
| 24 | Cut-off | - | 50 to 8000 ms = | - | - | one mode |
| | **Bank 4** | | | | | |
| 25 | Detune | - | - | 0 to 30 ct = | - | one mode |
| 26 | Decay lock | 6 entries = | - | - | - | one mode |
| 27 | Duck focus | 0 to 100 % = | - | - | - | one mode |
| 28 | Treble length | - | 25 to 250 % = | - | - | one mode |
| 29 | Reverse | - | off, on = | - | - | one mode |
| 30 | Timing | - | - | - | 2 entries (new) | one mode |

**Controls whose meaning changes, and why it is fair**

| Control | What changes | Why the name stays true |
|---|---|---|
| Type | Place in Rooms, Interval in Shimmer | both choose the kind of reverb. Without it the main choice of both modes would sit on bank 3 |
| Decay | seconds; in Rooms percent of the place's natural length | right is longer everywhere. The text in Rooms adds the seconds: "150 %, 3.2 s" |
| Size | percent; in Rooms a factor | right is larger everywhere |
| Amount | Early, Morph, Shimmer, Smear | the share of what the mode is about; the text says which |
| Width | 0 to 150 %; in Freeze 0 to 100 % | right is wider everywhere |

Tone is a true shared control: right is brighter. Old damping of 45 % is Tone +10 %. In Freeze, 100 % is 6 dB per octave.

**What goes.** Only Blur 0 = off in Freeze (no preset uses it; Mix 0 does the same). Two ranges grow: Swell in Rooms from 2 to 4 s, Width in Rooms from 100 to 150 %.

**One word to explain in the help text:** in Freeze, Low cut and High cut limit what is *held*, and the rest passes untouched. In the other modes they remove it from the reverb. With Mix at 100 % this can be heard.

**Presets.** 118, all carried. Movement: 45 routes, 41 exact, 4 above.

**Differences between the modes**

| | Smooth | Rooms | Shimmer | Freeze |
|---|---|---|---|---|
| Latency at 48 kHz | 0 | **0** | 0 | 4,096 samples (85 ms), or 0 with Timing on Live |
| Tail | 20 s | 8 s | 30 s | 30 s, or for ever while held |
| Processor (NOTES.md of each) | 11 % | 1.9 to 2.5 %, 5.7 % while Morph moves | 12.5 to 18 % | 8 % |
| Mix | equal power | equal power | equal power | original whole up to 50 %, then it gives way |

The tool reports a tail of 30 s. No sidechain. Stereo in and out.

**Special check: Rooms.** The task expected latency from the convolution. There is none: `places/src/conv.rs` works out the first 64 samples directly, and `places` reports no latency. The real price is different:
- A new place is computed in 0.1 to 0.5 s, spread over the audio blocks. After loading, the first block computes everything at once and takes tens of milliseconds. **On a mode change the spread-out way must be used while the old mode still sounds,** then crossfade.
- Memory: about 70 MB at 192 kHz (places NOTES.md), so roughly 17 MB per Reverb at 48 kHz (worked out, not measured). Every Reverb would hold it, in any mode. Measure first; if it hurts, prepare Rooms on the main thread only when it is chosen.
- Place, Size, Decay, Bass length, Treble length, Swell and Reverse compute a new response, so they cannot be played like a filter. Tone, Width, Mix and Duck can.

**Special check: Freeze.**
- It holds in three modes: the switch keeps the tail in Smooth and Shimmer, and holds the spectrum in Freeze. In Rooms it cannot work, because a convolution has no loop that could be kept going.
- 85 ms of latency would delay the whole track and make live playing feel late (the old guide says so itself). New control **Timing**: *In time* is today's behaviour, and all 27 old presets get it. *Live* reports 0: the original passes at once and the held sound starts 85 ms later. That is right up to Mix 50 % (11 of 27 presets) and on a return track at 100 % (7). Between them (9) the late copy of the present sound would be heard as an echo, so *Live* must leave that share out above 50 %; this has to be written and heard. Until somebody has heard it, the start value is *In time*.
- Latency then depends on Mode and Timing only, never on a knob that is played.

**Picture.** Smooth: the tail as a surface over frequency and time, as now. Rooms: the two places and the blend as ridges. Shimmer: the ladder the note climbs and the tail beside it. Freeze: the spectrogram in which what lingers is dark. All four exist; they share the frame and the bottom line with input, reverb and duck level.

**Effort: large** (3,164 source lines in, about 700 lines of shared frame and control code around them, my estimate). **Riskiest point:** changing the mode while sound is running, with Rooms computing and Freeze changing the latency.

## 6. Delay

**No mode.** Orchard is one engine, and Character already chooses its sound. A Mode with one entry would waste the first knob.

| Bank | Controls in order (old parameter, range; `=` same knob positions as before, `~` value converted) |
|---|---|
| 1 | **Time** (time, 22 entries ~); **Feedback** (feedback, 0 to 110 % =); **Character** (character, 5 entries of 8 ~); **Tone** (tone, -100 to 100 % =); **Diffuse** (diffuse, 0 to 100 % =); **Wobble** (wobble, 0 to 100 % =); **Duck** (duck, 0 to 24 dB =); **Mix** (mix, 0 to 100 % =) |
| 2 | **Free time** (free_time, 30 to 1500 ms =); **Steps** (steps, 1 to 8 =); **Ping-pong** (ping_pong, 0 to 100 % =); **Drive** (drive, 0 to 24 dB =); **Low cut** (low_cut, 20 Hz to 1 kHz =); **Tape slide** (slide, off, on =); **Reverse** (reverse, off, on =); **Level** (new, -24 to 12 dB) |
| 3 | **Tap 1 to 8** (tap_1, 0 to 100 % =) |
| 4 | **Duck return** (duck_return, 40 to 2000 ms =) |

- **Time** joins the old Time and the switch Free time: entry 1 is Free, then the 21 note lengths all tools use. Presets: 5 with Free, all carried. New lengths of 1/1 and more are possible because the line holds 10 s.
- **Goes:** the switch Free time. **New:** Level.
- Latency 0, tail 20 s, no sidechain, stereo, 1 to 3.6 % of a core. Picture: the echoes as trees along the time line, as now.

**Overspill belongs in here, not in its own plugin.** Its brief says so itself: "Everything without the throw is an extension of Orchard". In the new order, a second echo tool would break the owner's grouping. Reserve numbers for: Throw (and Throw by, Only above), Heads, three head levels, Motor, Stop, Nudge, Low cut place, spring feed, tone and length, and four pad controls. That is 18, so Delay would end near 43. None of it is built before the pad test in the brief has worked. **`docs/HYPERPLAN.md` (lines 147, 262, 439, 536) and `docs/briefs/overspill.md` need this change.**

**Effort: small.** Riskiest point: the fault that the reverse swell peaks a step late (`docs/KNOWN_FAULTS.md`) should be fixed before the comparison is frozen.

## 7. Modulation

**Modes, 16 positions, eight used.** Chorus, Ensemble, Widen and Flanger are the four voices of sway, lifted to the top list. Phaser = spiral, Tremolo = tide (with Pan it is the auto-pan), Rotary = whirl, Drawn = tracer. "Space" becomes "Widen", because the word table keeps Space for the reverb inside an instrument.

| No. | Name in the host | Chorus, Ensemble, Widen, Flanger | Phaser | Tremolo | Rotary | Drawn | Kind |
|---|---|---|---|---|---|---|---|
| | **Bank 1** | | | | | | |
| 1 | **Mode** | chosen here | chosen here | chosen here | chosen here | chosen here | 16 positions |
| 2 | Rate | 0.01 to 24 Hz ~ | 0.01 to 24 Hz ~ | 0.01 to 24 Hz ~ | Speed, 3 entries = | 0.01 to 24 Hz ~ | **reading** |
| 3 | Beat | 22 entries = | 22 entries = | 22 entries = | - | Length, 22 entries ~ | **reading** |
| 4 | Depth | 0 to 100 % = | 0 to 100 % = | 0 to 100 % = | Loudness swing, 0 to 100 % = | Volume, 0 to 100 % ~ | **reading** |
| 5 | Width | 0 to 100 % = | 0 to 100 % = | Pan, 0 to 100 % = | Mics, 0 to 180 deg = | Spread, 0 to 50 % = | **reading** |
| 6 | Colour | Feedback, -92 to 92 % = | Feedback, -95 to 95 % = | Shape, -100 to 100 % = | Balance, -100 to 100 % = | Filter, -100 to 100 % = | **reading** |
| 7 | Tone | 1.5 to 12 kHz = | Centre, 80 Hz to 8 kHz = | Split, 100 Hz to 4 kHz = | Horn top, 2.5 to 16 kHz = | Closed at, 40 Hz to 8 kHz = | **reading** |
| 8 | Mix | 0 to 100 % = | 0 to 100 % = | 0 to 100 % (new, 100 %) | 0 to 100 % = | 0 to 100 % = | same |
| | **Bank 2** | | | | | | |
| 9 | Delay | 0.6 to 20 ms = | - | - | - | - | one mode |
| 10 | Motion | - | 3 entries = | - | - | - | one mode |
| 11 | Stages | - | 9 entries = | - | - | - | one mode |
| 12 | Harmonic | - | - | 0 to 100 % = | - | - | one mode |
| 13 | Drive | Grit, 0 to 100 % = | - | - | 0 to 30 dB = | 0 to 100 % ~ | **reading** |
| 14 | Distance | - | - | - | 0.35 to 3 m = | - | one mode |
| 15 | Keep below | 20 to 500 Hz = | 20 to 500 Hz = | - | - | 20 to 500 Hz = | same |
| 16 | Level | -24 to 24 dB ~ | -24 to 24 dB ~ | -24 to 24 dB ~ | -24 to 24 dB = | -24 to 24 dB ~ | same |
| | **Bank 3** | | | | | | |
| 17 | Follow | - | -100 to 100 % = | -100 to 100 % = | - | - | same |
| 18 | Follow speed | - | 20 to 1000 ms = | - | - | - | one mode |
| 19 | Lean | - | 4 to 96 % ~ | 4 to 96 % = | - | - | same |
| 20 | Offset | - | - | -50 to 50 % = | - | -50 to 50 % = | same |
| 21 | Wander | - | - | 0 to 100 % = | - | - | one mode |
| 22 | Hiss | 0 to 100 % = | - | - | - | - | one mode |
| 23 | Flip copies | off, on = | - | - | - | - | one mode |
| 24 | Wave | - | - | 2 entries = | - | - | one mode |
| | **Bank 4** | | | | | | |
| 25 | Smooth | - | - | - | - | 0 to 100 % = | one mode |
| 26 | Ramp | - | - | - | 0.1 to 5 x = | - | one mode |
| 27 | Reflections | - | - | - | 0 to 100 % = | - | one mode |
| 28 | Crossover | - | - | - | 300 Hz to 2 kHz = | - | one mode |
| 29 | Horn slow | - | - | - | 10 to 120 rpm = | - | one mode |
| 30 | Horn fast | - | - | - | 120 to 600 rpm = | - | one mode |
| 31 | Drum slow | - | - | - | 10 to 120 rpm = | - | one mode |
| 32 | Drum fast | - | - | - | 120 to 600 rpm = | - | one mode |
| | **Bank 5 and 6** | | | | | | |
| 33 to 48 | Point 1 to 16 | - | - | used when Wave is Drawn = | - | used when Shape is Drawn = | same |
| | **Bank 7** | | | | | | |
| 49 | Shape | - | - | - | - | 15 entries of 24 ~ | one mode |
| 50 | Run | - | - | - | - | 4 entries = | one mode |
| 51 | Pan | - | - | - | - | -100 to 100 % = | one mode |
| 52 | Points | - | - | - | - | 5 entries = | one mode |
| 53 | Join | - | - | - | - | 3 entries = | one mode |
| 54 | Swing | - | - | - | - | 50 to 75 % = | one mode |
| 55 | Filter type | - | - | - | - | 3 entries = | one mode |
| 56 | Resonance | - | - | - | - | 0 to 100 % = | one mode |
| | **Bank 8** | | | | | | |
| 57 | Sensitivity | - | - | - | - | 0 to 100 % = | one mode |
| 58 | Once per hit | - | - | - | - | off, on = | one mode |

In Flanger, Grit and Hiss have no effect and Delay ends at 5 ms, as today. In Tremolo, Split acts only when Harmonic is above 0, as today (9 of 32 presets).

**Controls whose meaning changes, and why it is fair**

| Control | What changes | Judgement |
|---|---|---|
| Rate | hertz, one range for five modes; in Rotary Brake, Slow, Fast in thirds of the way | good: it is how fast it turns, in the words of the instrument |
| Beat | in Drawn the length of the line | good: one round in all modes |
| Depth | loudness swing in Rotary, share of volume movement in Drawn | good |
| Width | Pan, microphone angle, distance between left and right | good: 0 is one side for all, right is wider |
| Tone | a frequency in hertz, with the range the mode needs | good: right is brighter or higher |
| Drive | percent or decibels | good |
| **Colour** | Feedback, Shape, Balance, Filter | **the weakest.** The centre is neutral in all, and right is "more", but a musician must read the text. The alternative is four controls, 61 in all |

Loudness of an old preset is not touched by the wider Level range.

**What goes, and what is lost**

| Control | Presets that move it | Lost |
|---|---|---|
| Tide, Keep loudness | 0 of 32 | always on |
| Whirl, Doppler | 0 of 28 | always 100 %; a cabinet without pitch movement is no longer possible |
| Tracer, points 17 to 32 | 0 of 41 | own lines have at most 16 points. The eight drawn presets use 8, 12 or 16. Ready-made shapes keep their 24 or 32 |
| Tracer, Volume and Drive below 0 | 0 of 41 | turning the line over: choose Rise for Fall, Dip for Hump |

**Presets.** 162, all carried, 72 routes, all exact.

**Differences between the modes**

| | Chorus, Ensemble, Widen | Flanger | Phaser | Tremolo | Rotary | Drawn |
|---|---|---|---|---|---|---|
| Latency, samples at 48 kHz | 0 | 240 | 0 | 0 | 108 | 82 |
| Input | stereo | stereo | stereo | stereo | **mono sum** | stereo and side input |
| Tail | 0.5 s | 0.5 s | 0.2 s | 0.05 s | 0.05 s | 0.1 s |
| Processor | 4 to 14 % | same | 3 to 7 % | 2 % | 6 % | 5 to 10 % |

Report the latency per mode, not the largest: 5 ms on a tremolo would be a bad trade for live playing. A change to or from Flanger, Rotary or Drawn therefore restarts the plugin.

**Special check: Rotary here and in the Organ.** Keep both. In the organ the rotor answers to pressure, slide and mod wheel per `drawbar`'s controls, and belongs to the instrument. Here it serves guitar, electric piano, pads and voices, which is what whirl's preset groups are for. With the organ's Cabinet at 0 % its dry sound can go into this one. But the code exists twice: `drawbar/src/rotor.rs` is an adapted, faster copy of `whirl/src/rotor.rs`. **Make one `rotor` in `ct-dsp` from the faster one.** The same goes for `bucket.rs` in sway and hearth, which differ by 13 lines.

**Special check: Drawn.** Tracer is not in the agreed list. Two homes are possible:

| | Mode in Modulation (recommended) | Own tool "Shaper" |
|---|---|---|
| For | fewer tools; Tide's Drawn wave is the same idea and shares its 16 points; all 41 presets exact | the largest bank of all eighteen (41 presets, 12 essentials); people look for pumping and trance gates under another word |
| Against | brings the total from 47 to 58, so only 5 numbers stay free; every Modulation shows a side input, which one preset uses ("Ducks when the kick lands"); bank 1 covers 43 % | one tool more; volume and pan patterns exist twice |

**Picture.** One frame, "one round of the movement": Chorus family: the copies swaying under the original. Phaser: the pole with its notches. Tremolo: one swing to shape by hand and the last three of the sound. Rotary: the two rotors and microphones. Drawn: the loop with the line on top, drawn with the pointer. All exist.

**Effort: large** (3,059 source lines). **Riskiest point:** the *reading* controls. If the per-mode table is not clean in host, window, movement and agent interface at once, this tool is confusing. Build it after Pitch, which needs the same thing with fewer controls.

## 8. Stutter

**No mode.** The two old plugins become two stages in a row: pattern first, tape after it. Chance 0 % makes the pattern transparent, Speed 100 % makes the tape transparent. So a repeated step can now also be slowed, which neither plugin could do. A Mode would forbid that and cost a knob.

| Bank | Controls in order (old parameter, range; `=` same knob positions as before, `~` value converted) |
|---|---|
| 1 | **Chance** (scatter.chance, 0 to 100 % =); **Repeat** (scatter.repeat, 8 entries =); **Length** (scatter.length, 5 to 100 % =); **Speed** (slowtime.speed, 25 to 200 % =); **Window** (slowtime.window, 6 entries =); **Reverse** (slowtime.reverse, off, on =); **Stop** (slowtime.stop, off, on =); **Mix** (scatter.mix + slowtime.mix, 0 to 100 % =) |
| 2 | **Pitch** (scatter.pitch, -12 to 12 =); **Fade** (scatter.fade, -100 to 100 % =); **Smooth** (scatter.smooth, 0.3 to 40 ms =); **Crossfade** (slowtime.crossfade, 1 to 250 ms =); **Tone** (slowtime.tone, -100 to 100 % =); **Keep below** (scatter.low_bypass + slowtime.low_bypass, 20 to 500 Hz =); **Variation** (scatter.variation, 4 entries =); **Level** (new, -24 to 12 dB) |
| 3 | **Step 1 to 8** (fx_1, 10 entries of 16 ~) |
| 4 | **Step 9 to 16** (fx_9, 10 entries of 16 ~) |
| 5 | **Amount 1 to 8** (amount_1, 0 to 100 % =) |
| 6 | **Amount 9 to 16** (amount_9, 0 to 100 % =) |
| 7 | **Mutate** (scatter.mutate, 0 to 100 % =); **Seed** (scatter.seed, 1 to 99 =); **Steps** (scatter.steps, 1 to 16 =); **Step size** (scatter.step_size, 6 entries =); **Swing** (scatter.swing, 0 to 100 % =); **Join steps** (scatter.join, off, on =); **Stop time** (slowtime.stop_time, 6 entries =); **Auto stop** (slowtime.auto_stop, 5 entries =) |
| 8 | **Snap speed** (slowtime.snap, 3 entries =); **Glide** (slowtime.glide, 0 to 2000 ms =) |

Banks 3 to 6 hold the steps in full rows of eight, so a step sits under the same encoder in both rows.

- **Shared:** Mix (both plugins use the same law) and Keep below (the old Low bypass of both, around the whole chain).
- **Goes:** Restart (0 of 37 presets): patterns of 5 or 7 steps can no longer be forced back to the bar. Start time (0 of 27): stays at 1/8. **New:** Level, a known gap in both.
- **Presets.** 64, all carried, 22 routes exact. Old pattern presets get Speed 100 %, old tape presets Chance 0 %.
- **Latency** 16 + 16 = 32 samples, always (16 more than today, which the host makes up for). Both use the same 32-tap reader: `scatter/src/tape.rs` and `slowtime/src/tape.rs` are identical files. Tail 8 s, stereo, no sidechain, under 2 % of a core. Memory of the tape: 33 s.
- **Picture.** The step pattern on top, the tape with its heads below. Both exist; the hero must hold both, so each gets half the height. Not tried.
- **Reach:** the largest loss of this part (section 3), because two first banks become one. The two Racks solve it.

**Effort: medium. Riskiest point:** the tape must really be transparent at 100 %. A known fault says it can stay off after movement brings Speed back to 100 %. Now that every pattern runs through it, this is fixed first.

## 9. Pitch

**Modes, eight positions, three used.** Harmony = chorale, Double = twin, Frequency = skew.

| No. | Name in the host | Harmony | Double | Frequency | Kind |
|---|---|---|---|---|---|
| | **Bank 1** | | | | |
| 1 | **Mode** | chosen here | chosen here | chosen here | 8 positions |
| 2 | Shift | Voice 1, 17 entries = | Detune, 0 to 50 ct = | 0 Hz to 5 kHz = | **reading** |
| 3 | Delay | - | 10 to 60 ms = | 0.5 to 2000 ms = | **reading** |
| 4 | Drift | 0 to 100 % = | 0 to 100 % = | Motion, 0 to 100 % = | **reading** |
| 5 | Tone | Formant, -8 to 8 st = | 1.2 to 18 kHz = | -100 to 100 % = | **reading** |
| 6 | Width | 0 to 100 % = | 0 to 100 % = | 0 to 100 % = | same |
| 7 | Feedback | - | - | 0 to 100 % = | one mode |
| 8 | Mix | 0 to 100 % = | 0 to 100 % = | 0 to 100 % = | same |
| | **Bank 2** | | | | |
| 9 | Voice 2 | 17 entries = | - | - | one mode |
| 10 | Voice 3 | 17 entries = | - | - | one mode |
| 11 | Key | 12 entries = | - | - | one mode |
| 12 | Scale | 8 entries of 16 ~ | - | - | one mode |
| 13 | Voices | - | 1 to 8 = | - | one mode |
| 14 | Direction | - | - | 3 entries = | one mode |
| 15 | Keep below | - | 20 to 500 Hz = | 20 to 500 Hz = | same |
| 16 | Level | -24 to 12 dB (new, 0) | -24 to 12 dB ~ | -24 to 12 dB (new, 0) | same |
| | **Bank 3** | | | | |
| 17 | Tune | 0 to 100 % = | - | - | one mode |
| 18 | Glide | 1 to 400 ms = | - | - | one mode |
| 19 | Breath | 0 to 100 % = | - | - | one mode |
| 20 | Lead range | 3 entries = | - | - | one mode |
| 21 | Delay sync | - | - | 22 entries ~ | one mode |
| 22 | Echo only | - | - | off, on = | one mode |
| 23 | Detune to | - | 3 entries = | - | one mode |
| 24 | Mono proof | - | off, on = | - | one mode |
| | **Bank 4** | | | | |
| 25 | Level 2 | -24 to 6 dB = | - | - | one mode |
| 26 | Level 3 | -24 to 6 dB = | - | - | one mode |
| 27 | Size by pitch | 0 to 100 % = | - | - | one mode |
| 28 | LFO rate | - | - | 0.02 to 20 Hz = | one mode |
| 29 | LFO shape | - | - | 5 entries = | one mode |
| 30 | Follow level | - | - | -100 to 100 % = | one mode |

**The agreed word "shifter" needs care.** Skew moves every partial by the same number of *hertz*, so chords go out of tune on purpose. It is not a pitch shifter. Called "Shift", it would disappoint everyone who wants a guitar two semitones lower. Hence the name **Frequency**. None of these eighteen plugins moves a whole mix cleanly by semitones (cloudbank does it in grains, with texture); the other parts were not searched for one. Harmony with one voice at Mix 100 % does it for a single line only. A spare position is kept for it.

**Controls whose meaning changes:** Shift (which interval, how many cents, how many hertz: right is higher or further), Delay (two ranges), Drift (always how alive the pitch is), Tone (formant, treble, balance: right is brighter). All four keep their knob positions, so nothing is converted.

- **Goes:** Level 1 (0 of 26 presets). Voice 1 is the reference, the others are set against it.
- **Presets.** 84, all carried, 37 routes exact.

| | Harmony | Double | Frequency |
|---|---|---|---|
| Latency | 15, 27 or 44 ms by Lead range | 0 | 4 samples |
| Input | **mono sum** | stereo | stereo |
| Tail | 0.3 s | 0.2 s | 20 s |
| Processor | 2.6 % | 5 to 9 % | 2.2 % |

The tool reports a tail of 20 s. No sidechain.

**Picture.** Harmony: the sung line with its voices in the scale. Double: the original in the middle, copies in orbit. Frequency: the partials moved along a ruler. All exist.

**Effort: medium** (1,859 source lines). **Riskiest point:** Lead range changes the latency inside a mode. Known limit to state in the help: the lowest range stops at 45 Hz.

## 10. Granular FX, Vocoder, Resonator

One engine each, no mode, same first eight as today, nothing cut.

**Granular FX** (cloudbank)

| Bank | Controls in order (old parameter, range; `=` same knob positions as before, `~` value converted) |
|---|---|
| 1 | **Position** (position, 0 to 6000 ms =); **Size** (size, 10 to 1500 ms =); **Density** (density, 1 to 200 /s =); **Pitch** (pitch, -24 to 24 st =); **Texture** (texture, 0 to 100 % =); **Spread** (spread, 0 to 100 % =); **Freeze** (freeze, off, on =); **Mix** (mix, 0 to 100 % =) |
| 2 | **Spray** (spray, 0 to 2000 ms =); **Scatter** (scatter, 0 to 100 % =); **Notes** (notes, 5 entries =); **Backwards** (backwards, 0 to 100 % =); **Envelope** (envelope, -100 to 100 % =); **Sync** (sync, 6 entries =); **Feedback** (feedback, 0 to 100 % =); **Haze** (haze, 0 to 100 % =) |
| 3 | **Low cut** (low_cut, 20 Hz to 1 kHz =); **Level** (new, -24 to 12 dB) |

Latency 0, tail 10 s, 4 to 5.7 %. Picture: the recording as land, each grain a puff above the moment it plays.

**Vocoder** (graft). Sidechain stays. Carrier has three spare steps, for example for a talk box.

| Bank | Controls in order (old parameter, range; `=` same knob positions as before, `~` value converted) |
|---|---|
| 1 | **Bands** (bands, 6 to 40 =); **Formant** (formant, -12 to 12 st =); **Attack** (attack, 0.5 to 200 ms =); **Release** (release, 5 to 4000 ms =); **Carrier** (carrier, 5 entries of 8 ~); **Morph** (morph, 0 to 100 % =); **Noise** (noise, 0 to 100 % =); **Mix** (mix, 0 to 100 % =) |
| 2 | **Root** (root, 12 entries =); **Octave** (octave, 0 to 5 =); **Chord** (chord, 8 entries of 16 ~); **Detune** (detune, 0 to 100 % =); **Contrast** (contrast, 0 to 100 % =); **Freeze** (freeze, off, on =); **Input is** (input_is, 2 entries =); **Level** (new, -24 to 12 dB) |

Latency 0, tail 3 s, 7 to 11 %. Picture: voice and carrier from above and below, woven into the result. Fix with the rebuild (KNOWN_FAULTS): Freeze from the start holds silence; the carrier "Itself" turns stereo to mono; no guard against peaks.

**Resonator** (sympathy)

| Bank | Controls in order (old parameter, range; `=` same knob positions as before, `~` value converted) |
|---|---|
| 1 | **Root** (root, 12 entries =); **Scale** (scale, 14 entries of 24 ~); **Decay** (decay, 0.1 to 30 s =); **Brightness** (brightness, 0 to 100 % =); **Spread** (spread, 0 to 100 % =); **Exciter** (exciter, 0 to 100 % =); **Voices** (voices, 3 to 24 =); **Mix** (mix, 0 to 100 % =) |
| 2 | **Octave** (octave, 1 to 5 =); **Detune** (detune, 0 to 25 ct =); **Struck at** (struck_at, 2 to 50 % =); **Tuning** (tuning, 415 to 466 Hz =); **Low cut** (low_cut, 20 Hz to 1 kHz =); **Level** (output, -24 to 12 dB =) |

Tuning is moved by no preset. It stays: it is the only way to match a recording that is not at 440 Hz, and it sits on bank 2. Latency 0, tail 30 s, 3.6 to 7 %. Picture: the strings with the partials they really have.

**Effort: small** for each: rename, Level, reserved list steps.

## 11. The light versions for Push

Rule: same name and "Lite". From `docs/ROSTER_M4L.md`:

| Device | New name | Contains |
|---|---|---|
| clearing_m | Reverb Lite | only Smooth |
| ebb | Delay Lite | character delay with ducking |
| cloud_m | Granular FX Lite | granular freeze |
| spiral_m **and** steps_m | Modulation Lite | two devices, one name: Phaser, and 16 steps of volume, filter and pan (Drawn) |
| skew_m | Pitch Lite | only Frequency |
| sympathy_m | Resonator Lite | strings in a key and scale |

Two conflicts. The two Modulation devices must be merged, or the second needs another name. And "Pitch Lite" that only moves by hertz, or "Modulation Lite" without a chorus, promise more than they hold; the first line of each description must name the modes. Stutter Lite and Vocoder Lite do not exist.

## 12. Order of work

1. The test of names and latency in Live (section 3), and the decision on fixed numbers.
2. The converter and the comparison, tried on Granular FX, Resonator, Vocoder and Delay, which have no modes.
3. Pitch, as the first tool with modes.
4. Stutter, after the tape fault.
5. Reverb.
6. Modulation, after the owner has decided on Drawn.

## 13. Not checked

- Nothing was compiled, rendered or heard. "Exact" means exact by the arithmetic of `param.rs`, up to rounding. The comparison in section 4 is the proof.
- Processor numbers come from the plugins' NOTES.md, measured by their teams on different days and partly with different builds.
- Whether Live refreshes control names, how long its restart gap is after a latency change, and how Push 3 shows a list with spare steps.
- The signal code of graft, sympathy, twin, cloudbank, orchard, spiral and tide was read only in part; the pictures only by their first lines.
- How the wrapper's extra "Preset" control counts. The limit used here is 63.
- The Racks written by `ct-loader` have not been opened in Live (known, not new).
- The effort words are judgement, not measurement.
