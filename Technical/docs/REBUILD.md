# Rebuild: 70 plugins become 35 plain-named tools

Written on 28 December 2026, revised the same day after a musician and an engineer had criticised it (section 13). The machine-readable half is [tools.json](tools.json): every old plugin, every Max device, its new place, and the host controls of every tool in their final order. Where the two disagree, `tools.json` counts.

Marks: **[counted]** by script or grep, **[read]** in the code but not run, **[estimate]** worked out, **[unknown]** nobody has tried it. Nothing in this plan has been built, and nobody has listened to anything.

"Report 1" to "report 5" are the studies behind this plan: machinery, instruments, tone and dynamics, space and motion, Max devices and names. They are in [evidence/rebuild](evidence/rebuild/README.md), with the two critics' reports and the script that checks `tools.json`. The coordinator counted again with a script of its own: 70 plugins, 47 Max devices and 1,573 controls each have exactly one place.

## 1. The plan in short

- **35 tools**: 15 instruments, 20 effects. 14 have modes, 3 are fixed chains, 17 hold one old plugin, and Sampler is new.
- **One design:** a mode is a complete old plugin, unchanged. The tool is a table that says which host control leads to which control of the chosen mode.
- **2,108 of 2,277 presets keep their values untouched.** The other 169 belong to the three chains and are converted by a script [counted].
- **The Max devices go from 47 to 40.**
- **Order:** finish what runs, build the machinery, one hour with a real Live and a Push, prove it with Reverb and Digital Synth, move everything at once by script, then tool by tool. Guitar FX and Sampler come after somebody has listened.
- **If the pilot fails**, the same move gives 70 plain-named plugins, and nothing is lost.

## 2. What the owner decided

| Decision | What follows |
|---|---|
| No brand names. A tool is called what it is; hosts show "Openata Synth" | Every name, identifier and folder changes, once, before the first release |
| Fewer, bigger tools: about 35, with modes inside | This plan |
| The light Max versions have the same name plus "Lite" | "Openata Drive Lite" |
| Preset and kit names stay; words from products or artists go | 9 presets get a new name (section 5.5) |
| Windows 11 first; Push 3 with and without a computer | Windows is the first system for each check. Without a computer only Max devices run |
| Pads: chords, finger drumming, steps, playing effects | Page 1 on Push works in every mode: of its 376 knob places 24 are idle [counted]. Drum tools come in a Drum Rack |
| Analogue synths, drums, keys and mixing matter equally | No wave serves only one of them |
| Nothing brand new before somebody has listened | Guitar FX and Sampler are planned, but wait for Gate A of HYPERPLAN |

**Homes for the eight plugins the list did not mention** (owner question 1):

| Old | New home | Why |
|---|---|---|
| Mosaic | Digital Synth, mode Multi | Several small digital engines behind the same eight knobs |
| Tether | Texture Synth, mode Moving string | A slow string in motion; same use |
| Zither | Strings, mode Plucked | All eight first knobs find a partner in Bowed |
| Bowl | Bells & Mallets, mode Bowls | Struck and rubbed things |
| Ride | Compressor, mode Leveler | Same question; 11 controls are too few to stand alone |
| Berth | Ducker, mode Spectral | Same job, only finer |
| Sieve | Gate, mode Spectral | Same job, only finer |
| Tracer | Modulation, mode Shaper | It moves volume, filter and pan along a line, in time with the song |

**Wand goes to Synth as Lead**, not to Voice Synth: the owner's list says "analogue, bass, lead", and Voice Synth stays a choir.

## 3. The tools

**Controls** is the number the host sees, Mode and planned output knobs included. **Effort:** S = names, pages, texts, pictures; M = a table and tests for two or three engines, or a chain of finished parts; L = four or more engines, or new sound code.

### Instruments

| Tool | Modes (fed by) | Controls | Page 1 on Push | Effort |
|---|---|---:|---|---|
| Synth | Analogue (vesper), Bass (nettle), Lead (wand) | 49 | Cutoff, Resonance, Filter env, Attack, Release, Detune, Drive, Width | M |
| Digital Synth | Wavetable (loom), FM (sextet), Phase (bend), Vector (compass), Additive (partials), Chip (pixel), Multi (mosaic) | 38 | Source, Shape, Brightness, Edge, Pluck, Warp, Motion, Space | L, pilot |
| Texture Synth | Granular (mist), Drone (hollow), Chaos (thicket), Terrain (orbit), Weather (weather), Moving string (tether) | 32 | Source, Shape, Texture, Amount, Tone, Motion, Extra, Space | L |
| Sampler | Keys (new), Slices (new) | 59 | Start, Length, Pitch, Stretch, Cutoff, Character, Release, Space | L |
| Electric Piano | tine; Clavichord planned | 25 | Type, Hardness, Pickup, Tone, Decay, Bell, Drive, Tremolo | S |
| Organ | drawbar | 31 | Rotor, Percussion, Key click, Vibrato, Drive, Mic distance, Level, 16 foot (page 2: the other eight drawbars) | S |
| String Machine | hearth | 23 | Cello 16', Strings 8', Violin 4', Tone, Attack, Release, Ensemble, Age | S |
| Strings | Bowed (rosin), Plucked (zither) | 34 | Bite, Position, String, Force, Vibrato, Ensemble, Release, Space | M |
| Winds & Brass | reed | 26 | Instrument, Breath, Lip, Bell, Growl, Vibrato, Air, Room | S |
| Voice Synth | vowel | 26 | Tongue, Mouth, Tension, Breath, Throat, Vibrato, Singers, Room | S |
| Bells & Mallets | Struck (anvil), Bowls (bowl) | 33 | Material, Hardness, Brightness, Ring, Hit, Rub, Character, Space | M |
| Drum Kit | rudiment | 48 | Tune, Length, Material, Snap, Tone, Drive, Room, Level | S |
| Kick | thud | 22 | Tune, Punch, Sweep, Decay, Click, Drive, Tone, Level | S |
| Hand Drums | palm | 28 | Tune, Ring, Overtones, Hand, Body, Slap, Room, Level | S |
| Groovebox | satchel | 64 | Engine, Tone, Shape, Motion, Tail, Space, Swing, Level (page 2: Sequencer, Step, Length, Scale, touch) | S |

### Effects

| Tool | Modes (fed by) | Controls | Page 1 on Push | Effort |
|---|---|---:|---|---|
| Drive | Saturation (ember), Tape (reel), Lo-fi (keepsake), Clipper (shear) | 35 | Drive, Character, Tone, Movement, Texture, Noise, Output, Mix (page 2: Ceiling) | L |
| Guitar FX | one chain: backline and new pedals | 56 | Amp, Gain, Pedal drive, Bass, Middle, Treble, Delay, Reverb | L |
| EQ | one chain: Bands (contour), then Resonances (balm) | 60 | Frequency and gain of four bands (page 2: type and Q of the same four) | M |
| Filter | sluice | 22 | Cutoff, Resonance, Morph, Drive, Envelope, LFO rate, LFO depth, Mix | S |
| Compressor | Single band (squeeze), Multiband (press), Leveler (ride) | 35 | Threshold, Amount, Attack, Release, Character, Range, Output, Mix | M |
| Ducker | Volume (pump), Spectral (berth) | 22 | Amount, Attack, Hold, Release, Shape, Threshold, Trigger, Output | M |
| Gate | Volume (latch), Spectral (sieve) | 23 | Threshold, Range, Ratio, Attack, Hold, Release, Smooth, Low limit | M |
| De-Esser | hush | 12 | Amount, Threshold, Frequency, Width, Release, Turns down, Listen, Mix | S |
| Limiter | ceiling | 10 | Drive, Ceiling, Release, Smooth, Clipping, Link, Target, Match level | S |
| Transient Shaper | snap | 14 | Attack, Sustain, Hit length, Hit tone, Band split, Clip, Output, Mix | S |
| Reverb | Smooth (clearing), Rooms (places), Shimmer (lantern), Freeze (stillness) | 31 | Decay, Size, Type, Character, Tone, Low cut, Duck, Mix (page 2: Freeze) | L, pilot |
| Delay | orchard; tape heads planned | 27 | Time, Feedback, Character, Tone, Diffuse, Wobble, Duck, Mix (page 2: Ping-pong, Low cut) | S |
| Modulation | Chorus (sway), Phaser (spiral), Tremolo (tide), Rotary (whirl), Shaper (tracer) | 62 | Type, Rate, Beat, Depth, Width, Colour, Tone, Mix (page 2: Stages, Delay, Harmonic, Balance) | L |
| Stutter | Repeats (scatter), Half-time (slowtime) | 58 | Division, Pitch, Chance, Length, Fade, Low bypass, Tone, Mix (page 2: Stop, Reverse) | M |
| Pitch | Harmony (chorale), Doubler (twin), Frequency shift (skew) | 29 | Shift, Voices, Key, Delay, Motion, Tone, Width, Mix | M |
| Vocoder | graft | 16 | Bands, Formant, Attack, Release, Carrier, Chord, Noise, Mix | S |
| Resonator | sympathy | 14 | Root, Scale, Decay, Brightness, Spread, Exciter, Voices, Mix | S |
| Granular FX | cloudbank | 18 | Position, Size, Density, Pitch, Texture, Spread, Freeze, Mix | S |
| Utility | one chain: Low end (footing), Width (breadth), Level (keel) | 23 | Gain, Width, Balance, Mono below, Tighten, Sub, Harmonics, Listen | M |
| Meter | Loudness (plumb), Reference (yardstick) | 16 | Listen, Compare with, Averaging, Spectrum, Time span, Band, Capture, Trim | M |

Together 1,121 host controls; the 70 plugins had 1,573 [counted]. Sampler, Guitar FX, EQ and Utility are designs from reports 2 and 3; their full lists now stand in `tools.json`. Groovebox keeps its 64 controls of today, 48 of them steps; that is the ceiling, so it can never get modes. Synth has 14 free places, Modulation 1, Stutter 5, EQ 3, Guitar FX 7, Sampler 4.

## 4. How a tool with modes works

### 4.1 The design

1. **A mode is a whole old plugin.** Its sound code, control ids, units, start values, presets, movement and touch lists stay as they are.
2. **Every mode keeps its own values.** Nothing is carried over: equal ids do not mean equal units, ranges or loudness. The one exception is Mix in Reverb, one value for all four modes, because a reverb on a return track at 100 % must not fall back to 28 %. Unit and range are equal there.
3. **The host sees at most 63 controls** (Groovebox 64) with permanent numbers and permanent names. The table leads each one to a control of the chosen mode, or to nothing.
4. **The value text says what the knob means now, number first**, because Push cuts off the end: "15 ips Speed" in Tape, "20 % Bits" in Lo-fi, "not in Clipper". An idle control returns the last position the host wrote. That position does nothing and is not saved.
5. **Page 1 is the same eight names in all modes of a tool.** Behind page 1 a control has one meaning for life, except "Detail 1" to "Detail 8" in Digital Synth and Texture Synth.
6. **Knob 9 is Mode**, the first knob of page 2. It has number 990 and 8 places (16 with six or more modes); unused places do nothing, so a later mode shifts no automation. Electric Piano and Delay have it from the first day, because modes are planned for them. Movement cannot turn it.
7. **Controls that do not fit are "window only"**: 63 of them [counted]. They are saved, in presets, and reachable by agents and movement.

Rules for the table; all but the third are checked by script:

- No switch, ceiling or threshold behind a page-1 knob of another kind. Ceiling, Stop, Freeze and Noise guard have places of their own.
- An idle knob never carries the name of something the mode has elsewhere.
- An idle place on page 1 gets the mode's most used missing control, if the name does not lie about it.
- No empty page before the last live page of a mode. Page 2 is Mode plus what presets set most.
- A slot is a list for the host only if all its targets have equally many entries. Of the 203 slots that serve several modes, 164 are smooth and 9 are lists; 30 mix the two or have lists of different length and are offered as 0 to 1 [counted].

Example, Reverb:

| Knob | Smooth | Rooms | Shimmer | Freeze |
|---|---|---|---|---|
| Decay | decay | decay | decay | blur |
| Size | size | size | size | smear |
| Type | - | place_a | interval | - |
| Character | early | morph | amount | drift |
| Tone | damping, reversed | tone | damping, reversed | tilt |
| Low cut | low_cut | low_cut | low_cut | low |
| Duck | duck | duck | duck | - |
| Mix | mix | mix | mix | mix |

Five targets run backwards, so that right is brighter or deeper: Damping twice here, Erosion in Terrain, Bias in Tape, Distance in Rotary.

**What page 1 is worth:** of all settings that presets change, a mode now has 62 % on page 1 and 80 % on pages 1 and 2 on average; the old plugins had 63 % on page 1 [counted, step patterns left out]. The lowest are Additive (31 %) and Wavetable (36 %), which were as low before.

### 4.2 What happens when the mode changes

| Step | Where | What |
|---|---|---|
| 1 | any thread | The wanted mode is stored. In a block of changes, Mode is applied first |
| 2 | main thread | One undo step. The host is asked to read all values and names again, even where a position stays the same. A new latency is announced separately, later |
| 3 | builder thread | The new engine is made and runs one silent block with the mode's values and **a private copy of the state**. Rooms computes its whole response in its first block; the shared state would lose movement and changes meant for the playing engine |
| 4 | audio thread | Held keys, pedal, bend and pressure are replayed, as many as the mode can play, then a 30 ms fade. Struck and plucked modes and slices are not hit again. No memory is taken or freed here |
| 5 | builder thread | The old engine is taken apart |

In an export the new engine is built at once, in place. For that the shell needs the CLAP extension `render`, which it does not offer today. Notes that still ring are cut by the fade.

**Sidechain:** the input exists in a tool if any mode uses it (7 of the 47 modes do [counted]). The player hands it on only to those modes, so a Chorus does not suddenly move with a connected kick.

**Automation of Mode:** allowed where all modes wait equally long. In Drive, Compressor, Ducker, Gate, Reverb, Modulation and Pitch each change would restart the plugin, so Mode is marked "not for automation" there, if Live then still shows it (section 8.4). Otherwise it stays open and the guide warns.

### 4.3 Latency: nobody waits for another mode

| Tool | Samples at 48 kHz, smallest to largest |
|---|---|
| Drive | Saturation 82, Tape 158, Lo-fi 127, Clipper 5 to 83 |
| Compressor | Single band 5 to 485, Multiband 0, Leveler 0 to 4,800 |
| Ducker; Gate | Volume 0, Spectral 1,024 to 4,096; Volume 0 to 480, Spectral 1,024 to 8,192 |
| Reverb | 0, 0, 0, Freeze 4,096 |
| Modulation | Chorus 0 (Flanger 240), Phaser 0, Tremolo 0, Rotary 108, Shaper 82 |
| Pitch | Harmony 739 to 2,134, Doubler 0, Frequency shift 4 |
| Stutter; Meter | 16 each; 0 each |
| EQ | 0; with Tame on 1,024 to 4,096 |

[read and, for the start values, measured.] The spectral sizes double above 75 kHz. The instruments are measured in wave 0. Differences up to 32 samples (0.7 ms) are padded; everything else keeps its own delay. A mode change may then give a short gap, while the running engine is kept across the restart. If the gap is long in Live, Drive goes back to padding.

The host is told **one tail length per tool**, the longest of its modes, and never a change, because the wrapper turns every change into a restart. Our own sleep uses the tail of the chosen mode.

### 4.4 Chains instead of modes

People use Utility's level, width and low end **together**, tame resonances **while** they equalise, and a guitar rig is a chain by nature. So Utility, EQ and Guitar FX are one engine each, in which a helper runs the old processors one after the other. A stage at its neutral setting is skipped. Utility's 31 old controls become 23. Its "Side" plays equal on both sides, which changes one preset, "Only the edges". EQ's Resonances have one switch, off at first; only while it is on does the EQ have latency.

### 4.5 What was rejected

| Design | Why not |
|---|---|
| One long list and one big processor | Digital Synth alone would need over 100 host controls. All engines would be edited, all presets converted, and the proof of equal sound would need a tolerance |
| 63 slots that hold the values | After a mode change slot 12 keeps 0.7, which now means something else: a random sound |
| Merged ranges per tool (reports 2 to 4) | Better on paper, but 2,277 presets and their movement would need conversion |
| Knob names that follow the mode | Nobody knows whether Live and Push show them [unknown], and an automation lane would change its meaning. If the test in 8.4 says yes, it can still be added |
| Mode as knob 1 | It costs one of eight useful knobs and is easily turned by accident |

## 5. How nothing is lost

### 5.1 What stays and how it is proved

| Thing | Count | How it survives | Proof |
|---|---:|---|---|
| Presets | 2,277 (1,690 in banks, 587 built in) | 2,108 unchanged; 169 converted: EQ 65, Utility 75, Guitar FX 29 | Null test, 5.2 |
| Kits | 28, with 111 tracks and 217 entries | Entries point to preset ids such as `drive.tape.master-polish`. Two tracks use a sidechain; it is named by its position in the chain, not by the plugin | All 217 found; 5.2 |
| Movement | 16 routes per sound | Belongs to the mode, by control id. Chains translate ids and depths | Same null test, with movement on |
| Pressure and slide | 29 instruments | Lists and start values per mode, unchanged | The touch tests, once per mode |
| Agent interface | all controls | `describe` lists the modes and the controls of one; `change` takes `"mode"`; an id from another mode gets a hint. Presets are asked for by id; a name that fits twice returns both | A session that sets every control of every mode |
| Undo, A/B | one list per tool | Each entry also holds the mode | There and back: every value equal |
| Old sets | from the first release on | State format 2 holds tool, mode, the values of all modes used, and **a sound revision per mode**. One set per release stays in the tests | It sounds as it did |
| Tests | 70 crates | Move with their engine. New: one battery per tool | No test deleted without a line in the log |

A preset is identified by `<tool>.<mode>.<name>`. All 2,277 ids are unique [counted]; six names occur twice within a tool, and the window shows the mode beside them.

### 5.2 The null test, with limits

Before anything moves, a program renders every preset of every plugin once and writes one line each: a checksum of the samples, peak and level.

| Case | Limit |
|---|---|
| Old plugin against the same engine in its tool, same computer | **every sample identical**, after taking off added whole-sample delay. Both sides get the same silent run-in |
| The same across computers or compilers; the 169 converted presets | difference at most **-100 dB** below the preset's own level |
| A stage that stands at neutral, against no stage | at most **-120 dB** |
| Kits, per track | identical where all tools are modes; at most -100 dB where a chain is in it |
| Change of mode while music plays | click below **-45 dB**; no memory taken on the audio thread |

**Move first, mend later, never in one commit.** A repair that changes the sound comes after the tool has passed, with its own new checksum and a reason.

### 5.3 Faults to mend in wave 1

- **Movement stops after the host restarts a plugin** [read]. `activate` builds a new engine without movement (`ct-plugin/src/audio.rs`), and nothing sends it again.
- **A preset sends three messages per knob to the host** (`ct-core/src/shared.rs`). One "read all again" is enough.
- **Saved values change in their last digits** (KNOWN_FAULTS, 34 plugins). This is the cause of the 55 validator failures.

### 5.4 What gets worse

| Loss | How bad |
|---|---|
| 63 controls leave the host's list: Vector's waves, tunes and path points (16), Additive's drawn partials (16), two rare ones of Wavetable, Shaper's points 17 to 32, dynamics and place of EQ bands 5 to 8 (12), Balm's Mix | They stay in the window, presets, movement and for agents |
| Idle knobs behind page 1 | Worst: Chorus and Phaser, 47 of 62 idle; Rotary 44; Half-time 43 of 58; Bass 29 of 49 [counted] |
| "Edge" and "Detail 4" instead of "Feedback" and "Drive" in the two big synths | The price of seven and six engines in one tool. The Racks carry the real names |
| No menu in Live for 30 slots | Live shows a plain knob; the value text names the entry |
| One start value for all modes | "Reset" in the host is right in one mode only. Reset in our window uses the mode's own |
| A recorded lane drives another control after a mode change | The window says so before the change. The host cannot be told |
| A short gap where the latency differs | Seven tools, and EQ when Tame is switched |

### 5.5 Names that must go

Presets: "808 stays clean", "808 without buzz", "808 heard on phones", "808 bass", "Reese with teeth", "Reese with a firm middle", "Reese under ice", "Apple Music", "Bark clavinet" [counted]. The group "808 & bass", the same words in tags and descriptions, "Rhodes" (2), "Spotify" and "YouTube" (1 each) in descriptions go too. "Theremin" (2 names) stays: it is what the instrument is called.

## 6. Names, Racks, light devices

| Thing | Rule | Example |
|---|---|---|
| Name in hosts | "Openata " + name | Openata Digital Synth |
| Short name | small letters and hyphens, fixed for ever; `_` where Rust needs it | `digital-synth` |
| Identifier (CLAP; the VST3 id follows from it) | `org.openata.<short name>` | `org.openata.digital-synth` |
| Host control numbers | Mode 990, the others 1000, 1010, … in the order of `tools.json`, frozen in `ids.lock` | |
| Tool; engine | `Technical/tools/<short name>`, `oa-tool-…`; `Technical/engines/<engine>`, `oa-engine-…` | `Technical/engines/tape` |
| Shared crates; light device | `Technical/crates/oa-<part>`; `Technical/m4l/devices/<short name>-lite` | `oa-core`, `drive-lite` |
| Files | `Openata.vst3`, `Openata.clap`, `Openata_<short name>.component` | |

Each tool gets its own VST3 category (`vst3` in `tools.json`). The harmoniser mode is called Harmony, because "Harmonizer" is, from memory, a registered mark.

### 6.1 Start Racks: the way in on a Push

One fixed list of knobs cannot carry the words of seven engines. So a Rack stands in front: named after what people type, with eight macros that have **the mode's own names**. "FM Synth (Openata)" shows Voice, Brightness, Harmonics, Clang, Fade, Length, Dynamics, Chorus.

- **75 Racks** in `Openata/Start here/` [counted in `racks`]: one for each of the 49 modes, one for each of the 20 other tools, and six more words: Acid Bass, Flanger, Auto Pan, Tape Stop, Dub Delay, Auto Wah.
- Four Openata Modulations on one track look alike; four Racks do not.
- **Drum Racks** for Drum Kit, Hand Drums, Sampler slices and Drum Kit Lite. Push shows its drum layout only on a track with a Drum Rack (`m4l/devices/rudiment_m/NOTES.md`); without one the pads lie like a keyboard. One is saved by hand in Live, the others are made after it.
- No Rack of ours has ever been opened in a real Live. They must exist before the first release, not after.

### 6.2 The light devices: 20 become 16

| New name (each "Openata …") | From |
|---|---|
| Synth Lite (owner question 5) | Nettle M: one note at a time, bass |
| Digital Synth Lite; Texture Synth Lite | Bend M (Phase only); Hollow M + Weather M |
| Electric Piano Lite; Drum Kit Lite | the two just built |
| String Machine Lite; Bells & Mallets Lite; Kick Lite | Hearth M; Anvil M; Thud M |
| Drive Lite; Delay Lite | Ember M + Keepsake M; Ebb + Skew M |
| Modulation Lite | Spiral M + Steps M. Needs a chorus before release; Hearth M's ensemble can supply one |
| Reverb Lite; Ducker Lite; Transient Shaper Lite; Resonator Lite; Granular FX Lite | Clearing M; Pump M; Snap M; Sympathy M; Cloud M |

- If a merged device costs more than its larger half plus 10 %, the two stay separate.
- Where a Lite device has a control of the full tool, it stands on the same knob of page 1.
- A set moved from the computer to the Push loses its plugins. One help page says so: "Before you unplug: freeze these tracks".

### 6.3 Note devices, clip tools and Bridge: 27 become 24

| Real time, 11 become 10 | Clip tools, 15 become 13 |
|---|---|
| Step Sequencer (Gridwork), Arpeggiator (Rungs), Random Melody (Deja), Chance (Condition), Chords (One Key + Roots), Strummer (Rake), Note Echo (Ripple), Note Splitter (Hocket), Pad Pressure (Dig), Camera Control (Lens) | Chord Progression (Progress), Melody (Hook), Bassline (Acidline + Walker), Drum Pattern (Beatmap), Euclidean Rhythm (Spokes), Evolving Pattern (Automaton), Groove (Pocket), Ghost Notes (Ghost), Note Repair (Doctor), Voice Leading (Voicelead), Variation (Mutation + Learner), Motif (Motif), Key & Scale (Remap) |

Bridge becomes Agent Access. The planned "Shared Key" becomes Song Key.

## 7. Guitar FX and Sampler

**Guitar FX.** Fixed order: Tuner, Gate, Compressor, Pedal, Amp, Cabinet and microphone, Modulation, Delay, Reverb, Output. Modulation can stand before the amp.

| Point | Plan |
|---|---|
| First repair | The tone knobs move 2 to 3 dB instead of 19 once the amp is driven |
| Parts are shared, not copied | Saturation curves, chorus, phaser, tremolo, echo and spring move into `oa-dsp`; the engines that own them today use them from there, with identical sound |
| Latency and load | 79 samples (1.6 ms): the pedal must run inside the amp's own oversampling. About 11 to 12 % of a core for one guitar [estimate] |
| Not in version one | Own cabinet recordings (places are kept), rotary, wah, captured amps |

**Sampler.** Drop in a sound. It is cut into pieces on the pads. Press repeats a piece in time, slide moves its start, one knob gives it the sound of an old machine. **Touch and character are its reason to exist**; otherwise Live's Simpler is enough. It includes the planned Snippet and `ct-bank`.

| Step | Content | Goes on when |
|---|---|---|
| 1 | One WAV by dropping, slices by hits and by parts, choke, Repeat, Start, filter, saving | Dropping a file and a clip works in Live on Windows; 100 saved and reopened sets lose nothing; somebody has listened |
| 2 | Converters, fit to song. Capture from another track, **only if** Live sends a sidechain to an instrument, which sources dispute (8.4) | Alias and hiss figures as in the converter brief |
| 3 | Our own recordings, chords | Ready in 0.5 s, at most 30 MB |

Missing before a file can be loaded: dropped files reach our window, a file dialog, readers for formats, a background worker (the builder of 4.2), recordings saved in the set, a missing-file message, and a rule that agents may only open places the user opened. Saving is the riskiest. We ship only recordings our own instruments made, recordings released without conditions with proof per file, and sounds the owner records himself.

## 8. Order of work

### 8.1 Rules for this computer

4 cores, 15 GB memory, 19 GB free disk, `target` 9.2 GB, load 15 to 18 while other teams build [measured at 04:21].

- **No wave starts before all builds of the one before have stopped.** Then at most two teams build, with two jobs each.
- One shared build folder. A second one, `target-b`, only above 15 GB free disk, without incremental builds, deleted at the end of the wave.
- `target` is emptied **before** the first build of wave 3, because every crate name changes. Below 5 GB free all builds stop.
- The full bundle, the validators and the load table are run by the coordinator alone, between waves.
- The coordinator alone edits the root `Cargo.toml`, the registry, `kits.json`, ROSTER and KNOWN_FAULTS. Until wave 3 also `tools.json`; after it each tool has its own table file, and a script joins them. Teams hand in shared changes at one fixed point, the end of their slot.

### 8.2 The waves

**Wave 0: finish and freeze.** Coordinator, owner. Section 9 lists what must be done.
Files: new `crates/ct-suite/examples/fingerprint.rs`, `Outputs/fingerprints/`, the five reports.
Gate: no uncommitted file, no build running, all tests pass; tag `before-rebuild`; 2,277 checksums, equal in two runs; load **and latency** for all 70 plugins (today 42).

**Wave 1: machinery.** Also wave 1 of HYPERPLAN, as far as it cannot be changed after a release.

| Team | Files it owns | Work |
|---|---|---|
| **Core** | `ct-core`: new `tool.rs`, `state.rs`, `player.rs`, `bench.rs`, `stage.rs`; changed `lib, def, engine, shared, history, library, param, viz, tests`. `ct-test/src/lib.rs`. `ct-suite/build.rs`, `examples/perf.rs` | Types first, then frozen. Table, change of mode, builder, chains, sidechain per mode, one tail, `ids.lock`, state format 2 with sound revision, exact saving, data block, spare list places, sleeping instruments, the movement fault. Hyphens: `build.rs` turns them into `_` |
| **Shell**, waits for the frozen types | `ct-plugin/src`: `main_thread, audio, entry, window, lib`. `ct-ui/src`: `lib, editor, controls, movement`. `ct-bridge/src/offline.rs, instance.rs`. `ct-agent/src/shot.rs`. `ct-loader/src/pictures.rs, rack.rs`. `Technical/patches`. New `Technical/checks/live-probe` | Host side, `render`, restart without loss, category per tool, wrapper patch, mode tabs, warning before a mode change, and the tiny test plugin for 8.4 |

About half of the files in `crates/` that use the registry or the shared state belong to neither team (36 of 63 [counted]): most of `ct-agent`, `ct-bridge`, `ct-camera`, `ct-evaluate`, `ct-kits`, `ct-loader`. They stay untouched, because `ct_registry::all()` and `find()` keep working as today and `tools()` is added beside them.

Gate: all 70 plugins run through the new player as tools without modes, **2,277 of 2,277 identical**; a test tool with two dummy modes passes 200 changes in ten seconds; movement survives a restart; `clap-validator` 0 failures; per-note test 99 of 99; a silent instrument below 0.1 % of a core. Then the hour of 8.4.

**Wave 2: the pilot**, section 8.3. Nobody else edits Rust.

| Who | Files |
|---|---|
| Coordinator, first | `tools/vst3_mpe_host` to `checks/`; workspace entry `Technical/tools/*`; `tools()` in the registry |
| Team Reverb | `tools/reverb`; the four engines stay in `plugins/`, read only |
| Team Digital Synth | `tools/digital-synth`; then modes in `ct-bridge/src/change.rs, view.rs` and `ct-agent/src/tools.rs, find.rs` |

**Wave 3: the move.** Coordinator alone with one script, after the pilot's verdict.

| Files | Gate |
|---|---|
| About 794 files by rule (report 1): `plugins/` to `engines/`, `ct-` to `oa-`, identifiers, suite name, `m4l/devices`, 217 kit entries. The tables of all tools and `ids.lock` come from `tools.json`. In the same step everything that holds the old file names: `.github/workflows`, `scripts/*.py`, `packaging`, `NOTICE.md` with its licence paths, `Outputs/live_library`, and `ct-loader/tests/fixtures/vst3_ids.txt`, made again from the finished bundle | 2,277 checksums as before; every build and validator passes on Linux, and the workflow on Windows and macOS; 47 Max devices pass their tests. No `ct_<old name>`, `ct-`, `commontone` or "Common Tone" outside `Inputs/`, evidence, handoffs and DECISIONS. Old names that are ordinary words (press, bend, snap) go to a person as a printed list |

A tool enters the bundle when it has a `NOTES.md`, so unfinished tools do not ship by accident.

**Wave 4: tool by tool.** A team owns `tools/<its tools>` and the engines inside. After its null test it does the eleven points of HYPERPLAN's sweep there, spare list places and the planned output knobs included (nine slots, `planned` in `tools.json`).

| Slot | Building teams | Beside them, little or no Rust |
|---|---|---|
| 4a | **Dynamics and drive:** drive, compressor, ducker, gate (11 engines). **Played instruments:** synth, strings, bells-mallets (7) | **Max:** all of `Technical/m4l` |
| 4b | **Motion and pitch:** modulation, stutter, pitch, meter (12). **Texture:** texture-synth (6) | **Agents:** `oa-bridge`, `oa-agent` |
| 4c | **Chains and pilot:** utility, eq, and the sweep of reverb and digital-synth (16). **Singles:** 17 tools (17) | **Racks:** `oa-loader`: 72 start Racks, 3 Drum Racks |

Gate per tool: null test for all presets; every pair of modes changed under a held chord; the table rules of 4.1; at most 2 % more load than the engine alone; an unused mode at most 100 kB; one picture per mode, dark and light; **a grade per mode**, and "Draft" in the mode tab until somebody has listened. For Max: 40 devices build and pass. For Racks: equal in structure to one saved by Live; mode changed inside a Rack without the macros pulling it back.

**Wave 5: the two new tools.** Both wait for Gate A. Moving the shared parts and repairing the amp's tone knobs may start before.

| Team | Files | Gate |
|---|---|---|
| **Parts** | `oa-dsp` and the engines `saturation, chorus, phaser, tremolo, delay, lofi` | Those six identical to before; `NOTICE.md` follows the bucket-brigade code |
| **Guitar FX**, waits for Parts | `tools/guitar-fx`, `engines/amp` | Tone knobs at least 10 dB range with the amp driven; 79 samples; worst block below 15 %; 29 old presets within -100 dB; tuner within 1 cent from 31 Hz; the amp's sweep; one Rack |
| **Sampler** | `tools/sampler`, two engines, new `oa-bank`, new `oa-core/src/files.rs` (with Core) | Step 1 of section 7; a broken file never crashes; no file read on the audio thread; two Racks, one Drum Rack |

**Wave 6: whole.** Kits rendered again, 138 new pictures (49 modes and 20 tools, dark and light) and the 148 old ones removed, ROSTER, guides, installer texts, KNOWN_FAULTS by new names. Gate: 28 kits pass 5.2; every link works; installers tested on Windows first.

### 8.3 The pilot

**Effect: Reverb. Instrument: Digital Synth.** They hold the hardest cases: latency from 0 to 4,096 samples, a mode that computes its response first, endless tails, seven engines under held notes, 34 window-only controls, reversed targets. Drive would prove only the easy half.

| Check | Pass |
|---|---|
| Presets | 118 and 264, every sample identical |
| All changes between modes (12 and 42), music or chord playing | click below -45 dB, nothing stuck, as many held keys sound on as the mode can play, key up ends them |
| Audio thread | no memory taken or freed |
| New mode sounding after the change | within 0.3 s in Digital Synth, 1 s in Reverb; until then the old one plays on |
| Load; memory | at most 2 % more than the engine alone; at most 100 kB per unused mode |
| Value text | read again by the test host for every slot, also where the position is equal in both modes |
| Restart, save, load, undo, A/B, agent session | every value of every mode back; at most 50 ms of our own time |
| Validators, on Linux and Windows; window | no failure; a person finds the mode in five seconds |

| If | Then |
|---|---|
| Samples cannot be made identical | Stop. The wiring is wrong; no tolerance is granted |
| Building takes too long | Prepare the neighbours of the chosen mode ahead; for Rooms keep the computed responses in one shared store |
| Live's gap is long, or it crashes | Freeze and the spectral modes become tools of their own. Drive is padded |
| Live or Push does not refresh the value text | Mode is chosen in the window and by Racks. Digital Synth and Texture Synth are split into tools of at most three modes |
| A musician cannot use "Edge" and "Detail 4" | The same split, FM first |
| Neither tool passes after two rounds | No merging. Wave 3 ships 70 plain-named tools |

### 8.4 One hour with Live and a Push, at the end of wave 1

It uses the tiny test plugin and today's build. **It must be answered before the pictures, guides and Racks of wave 4 are made.** The move of wave 3, the null tests and the sweep are the same with either answer.

| Try | Decides |
|---|---|
| Change the mode. Do the value texts change on the device panel and on the Push, also where the knob does not move? Are they cut, and where? | One tool or three for the big synths |
| Is a control that is "not for automation" still shown? | How Mode is marked |
| How long is the gap when the latency changes? | Drive, Freeze, the spectral modes |
| Do new knob names appear after a mode change? | A later extra, nothing depends on it |
| Does one of our Racks open? Do its macros pull the knobs back after a mode change? | Start Racks, or preset files instead |
| Put four Max devices on a track, rename one. What does the Push show? | Question 6 and Racks for equal tools |
| Does a sidechain reach an instrument? Does a clip dropped on our window arrive? | Capture; Sampler, step 1 |
| Save one Drum Rack with our drum plugin | The pattern for all Drum Racks |

## 9. What the running teams must finish first

At 04:21 on 28 December: 326 uncommitted entries, several builds running.

| Work | Before the freeze | May be dropped or moved |
|---|---|---|
| Performance | All changes to `ct-core`, `ct-dsp` and plugins merged; load table for all 70 | Further tuning: wave 4, per tool |
| Faults and presets | Everything begun in a plugin folder finished or taken back; the table "Wrong results: fix first" | All other faults: wave 4, after the null test |
| Pressure and movement | Same touch lists in all 29 instruments | - |
| Shared sound code (`ct-dsp`) | Finished, or taken back entirely. It changes sounds, so it may not straddle the freeze | wave 5, team Parts |
| Wrapper patch; Max devices | Ready as it is; Electric Piano and Drum Kit committed | Building the patch in: Shell |
| Loader, installers, agents, camera, evaluation | Committed and green, no new functions | Everything else waits for wave 4 |
| Komplete and iZotope coverage | No new plugin folder from now on | New ideas become modes, section 10 |

## 10. What becomes of HYPERPLAN.md

| Part | Now |
|---|---|
| Section 5, rows 1 to 5 and 7 | **Kept**, inside wave 1 here |
| Rows 8, 11, 13 to 15 (notes into effects, outputs, pitch as a target, scale, swing) | **Kept**, after wave 6. Until row 8 is done, pad pressure cannot reach Filter: use the instrument's own Press to, or the Max device Pad Pressure. Filter's text says so |
| Rows 6 and 16 (voice allocator, sound parts) | **Kept**, wave 5, team Parts |
| Row 9 (`ct-bank`), the brief Snippet | **Moved** into Sampler |
| Row 12 (output knobs); wave 2, the sweep | **Replaced** by wave 4 here |
| Gate A, people | **Kept unchanged.** Still the next thing that matters most. It can be done with today's build |
| Wave 3, what we have grows up | **Kept**, after wave 6, with new names. Its Drum Rack moves to wave 4 here |
| Waves 4 and 5, new instruments | **Changed:** Jackdaw becomes the mode Clavichord in Electric Piano, Overspill a mode in Delay. Handover becomes a mode in Digital Synth only if its 36 step controls may stay in the window; 25 places are free. **Burnish, Stoke and Pleat do not fit into Synth**: they bring 49, 32 and 29 controls it does not have [critic's count], and 14 places are free. They are decided one by one after Gate A |
| Sections 9, 10, 12 | **Kept**; grades are given per mode |
| Question 4, names | **Answered** |

## 11. Risks

| Risk | Sign | Answer |
|---|---|---|
| The machinery takes longer than thought, and everything waits for it | Wave 1 gate missed twice | Drop what can come after a release: sleeping instruments, data block |
| Live behaves differently from our test hosts | Value text, gap, Racks | The hour of 8.4 |
| The big move collides with open work | Conflicts | Nobody else works during it; the script can be run again from the tag |
| A set with many tools runs out of power | Load table | Only one engine exists per tool. Shimmer (28 % in its worst block) and Tape (21 % while moving) need their own repair, as before |
| 264 presets in one list | Nobody finds anything | Tabs by mode, then by use. Favourites and kits first |
| Berth's method may touch a patent | Open since before | Read the claims before a release, or leave the mode out. Its place in the list stays empty |
| Plain names cannot be protected and are hard to find on the web | - | Accepted by the owner. "Openata" carries the search |

## 12. Questions only the owner can answer

**Answered on 28 December 2026.** 1: yes. 2: FM gets its own tool, perhaps two; think more openly about what deserves its own. 3: decided by the coordinator, Step Synth. 4: yes, on 29 December. 5: Synth Lite must play chords, so it is built new. 6: decided after the test on the Push. The design round that follows from this may change sections 3, 6 and 8; until it is merged, `tools.json` shows the plan from before the answers.

| # | Question | Recommendation | Without an answer |
|---|---|---|---|
| 1 | Are the homes of the eight unmentioned plugins right (section 2), above all Tracer as Modulation, mode Shaper? | Yes | As listed |
| 2 | Shall **FM Synth** be a tool of its own? You named it as an example, and nobody looks for FM in "Digital Synth". Its knobs would then be called Voice, Harmonics and Feedback. It would be a 36th tool. After a release it can no longer be taken out | Yes | It stays a mode, with a Rack "FM Synth (Openata)" |
| 3 | Groovebox plays one sound with one pattern. A person who opens a "Groovebox" expects drums and several tracks. May it be called **Step Synth**? | Yes | It stays Groovebox |
| 4 | Can you give one hour with Live and the Push at the end of wave 1 (section 8.4)? | Yes. It is worth more than any test here | Null tests and sweep go on; pictures, guides, Racks and the release wait |
| 5 | Synth Lite plays one note at a time. Shall it wait until it can play chords? | Yes, hold it back | It is built but not released |
| 6 | If Push cuts "Openata Drive Lite" to "Openata D…", may the Max devices be called "Drive Lite (Openata)"? | Only if the Push really cuts it | "Openata Drive Lite" |

## 13. What the critics said

Each point was checked against the code, the presets or the reports. **Yes** = accepted, **partly** = accepted with a change, **no** = kept as it was.

### The musician

| # | Point | Verdict |
|---|---|---|
| 1 | Synth's page 1 has wrong labels; nine idle knobs carry the name of a control the mode has elsewhere | Yes. Named in Analogue's words; a script now finds none |
| 2 | Values carried into the next mode damage sounds | Yes. Nothing is carried; Reverb's Mix is one shared value |
| 3 | A recorded lane can stop or crush the track | Yes. Stop and Ceiling have their own places; the window warns |
| 4 | Everything rests on value text nobody has seen | Partly. Number first, test at the end of wave 1. It gates the pictures, guides and Racks of wave 4, not wave 3: the move is the same with either answer |
| 5 | The Rack has shrunk to a search word | Yes. 75 Racks with own knob names, in `tools.json` |
| 6 | The pads do not lie like drum pads | Yes. Four Drum Racks |
| 7 | Nobody decided what comes after page 1 | Yes. Every slot has its place; no empty pages |
| 8 | Compressor misleads in two modes | Yes. Threshold is Push up in Multiband, Release is Speed in Leveler |
| 9 | Pitch hides the key | Yes. Knob 3 is Key |
| 10 | Several equal tools on one track look alike | Yes. Mode Racks, and a test with a renamed device |
| 11 | Often used controls left page 1 | Partly. Duck, Low cut, Drift, Distance, rotary Drive, Bow force are back. Phaser's Stages stand beside Mode on page 2, because Beat must stay the same knob in all modes |
| 12 | Synth Lite is a one-voice bass; Modulation Lite has no chorus | Yes. Question 5; chorus before release |
| 13 | Lite and full tools share few knobs; a set loses its plugins on the Push | Yes. Same knob where the control exists; a help page |
| 14 | EQ: a low cut is four pages away | Yes. Types on page 2 |
| 15 | Sampler's Capture may not be possible | Yes. Only if the test succeeds |
| 16 | Pressure cannot reach a filter effect | Yes. Said in section 10 and in Filter's text |
| 17 | Drive makes everyone wait for Tape | Yes. Each mode its own delay |
| 18 | An old set may sound different | Yes. Sound revision per mode |
| 19 | Labels freeze before their modes arrive | Yes. Mode knob now in Electric Piano and Delay; the piano's knobs renamed so that Clavichord fits |
| 20 | "Held keys sound on" cannot pass in Bass and Lead | Yes. Reworded |
| 21 | Unheard modes hide behind heard ones | Yes. Grade and "Draft" per mode |
| 22 | The plan breaks its own rule about page 1 | Yes. The exception is stated |
| C | Page 1, tool by tool | Mostly. Organ, Electric Piano, Vocoder, Groovebox, Guitar FX, Utility changed. **No** for Limiter: the only two controls outside page 1 are set in none of 18 presets |
| D | Misleading names | Mostly. Onset, Size, Break, Flip, Strike, Shimmer, Drawn, Whole sound are gone; Extra remains in Texture Synth only. **No** for Multi, Leveler and Detail 1 to 8: no better word was offered |

### The engineer

| # | Point | Verdict |
|---|---|---|
| 1 | Carrying values changes the sound | Yes, except Reverb's Mix: equal unit and range |
| 2 | The latency table used start values | Yes. New table, 4.3; no padding above 32 samples |
| 3 | "Made and prepared" does not prepare Rooms | Yes. A silent block with a private state |
| 4 | A changing tail causes a restart | Yes. One tail per tool |
| 5 | Sidechain is missing | Yes. Per mode; kits name the position |
| 6 | Slots change kind between modes | Yes. Rule and count in 4.1, loss in 5.4 |
| 7 | One host default for all modes | Yes. Listed as a loss |
| 8 | Export and automation of Mode are unfinished | Yes. `render`; Mode not automatable in seven tools, if Live still shows it |
| 9 | Burnish, Stoke, Pleat do not fit into Synth | Yes. Section 10; free places in section 3 |
| 10 | `tools.json` cannot produce what wave 3 needs | Yes. It now holds order, kind, latency, sidechain, planned knobs, Racks and the four missing lists. Guides and tag lines are written per tool in wave 4 |
| 11 | Files without an owner | Yes, by a different count (36 of 63). The old registry functions stay |
| 12 | The pilot has no files and no owner | Yes. Table in wave 2 |
| 13 | The gate of wave 3 cannot pass | Yes. Workflows, scripts and packaging move into wave 3 |
| 14 | Old names cannot be searched for | Yes. Exact patterns, the rest to a person |
| 15 | Twelve engines miss the sweep; output knobs missing | Yes. Slot 4c, wave 5 and nine planned slots |
| 16 | Guitar FX starts unheard | Yes. Waits for Gate A |
| 17 | The disk rule fails on its own numbers | Yes. New rule in 8.1 |
| 18 | "0 validator failures" has no work behind it | Yes. Exact saving, team Core |
| 19 | 49 mode Racks in 4c is impossible | Yes. Sampler's two and Guitar FX's one come in wave 5 |
| 20 | Hyphens break `build.rs` | Yes. Team Core |
| 21 | Mode pushes Detail 8 onto page 3 | Yes, with another cure: page 2 is Mode and the envelope, page 3 the eight Details. No detail had to go |
| 22 | Seven shared slots have no defined name | Yes. Every slot has one |
| 23 | The host may not see a new text; idle slots undefined | Yes. 4.1 and 4.2 |
| 24 | Two untrue sentences about page 1 | Yes. Corrected |
| 25 | Presets by name are ambiguous | Yes. Ids, and both presets if a name fits twice |
| 26 | More maker names are left | Partly. Rhodes, Spotify, YouTube go. Theremin stays (two preset names, not three) |
| 27 | NOTICE, fixture, live library, pictures in no wave | Yes. Waves 3, 5 and 6 |
| 28 | One file, many editors | Yes. One table per tool after wave 3 |

## 14. What was checked and what was not

**Checked by script today, on the present file:** all 70 plugin folders and all 47 Max device folders appear exactly once; each of the 1,573 old controls has a place, in a slot or in `window_only`, and outside the three chains exactly one; no tool has more than 63 host controls except Groovebox (64); all host names within a tool differ and have at most 16 letters; no idle knob and no knob of another meaning carries the name of a control the mode has elsewhere; no empty page inside a mode; every Rack macro leads to a control that exists and has a host slot; all preset ids are unique; all 217 kit entries find their tool and preset.

**Not checked:** anything in Live, Max or on a Push. No line of the new core has been compiled, nothing was rendered, nobody has listened. How long engines take to build, their memory and the latency of the instruments. The 169 conversions are designed, not written. Whether the new page 1 feels right in the hand: it follows counts of presets and the critic's words. Trademark registers and Berth's patent question.
