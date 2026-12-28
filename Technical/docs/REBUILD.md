# Rebuild: 70 plugins become 54 plain-named tools

Written on 28 December 2026, revised after two critics (section 13), revised again after the owner's answers and a design round with three designers, and a third time after two more critics, a composer and an engineer ([DESIGN_ROUND.md](DESIGN_ROUND.md)). The machine-readable half is [tools.json](tools.json): every old plugin, every Max device, its new place, and the host controls of every tool in their final order. Where the two disagree, `tools.json` counts.

Marks: **[counted]** by script or grep, **[read]** in the code but not run, **[measured]** rendered or timed by a team here, **[estimate]** worked out, **[unknown]** nobody has tried it. The 54 native tools are in [preview](NATIVE_PREVIEW.md). The [Max roster](ROSTER_M4L.md) includes the ten Lite instruments from section 6.2. Listening and hardware checks are still pending.

"Report 1" to "report 5" are the studies behind the first plan: machinery, instruments, tone and dynamics, space and motion, Max devices and names. They are in [evidence/rebuild](evidence/rebuild/README.md), with the two critics' reports and the script that checks `tools.json`. "Report 30" to "report 36" are the studies behind the design round, in `Inputs/research`.

| Read next | For |
|---|---|
| [PUSH_GESTURES.md](PUSH_GESTURES.md) | What a finger does in every tool, and the code it needs |
| [FINDING_SOUNDS.md](FINDING_SOUNDS.md) | Folders, tags, search words, the first screen |
| [briefs/film_instrument.md](briefs/film_instrument.md) | **Layer Synth**, the large film instrument |
| [briefs/fm_synth.md](briefs/fm_synth.md), [briefs/fm_bass_drums.md](briefs/fm_bass_drums.md) | The two FM tools |
| [briefs/synth_chords.md](briefs/synth_chords.md) | Voices, chords, load |
| [briefs/multi_effect.md](briefs/multi_effect.md) | **Multi FX** and the chain Racks |

## Development checkpoint

The recovered work from `unfinished-work` at `0396214` includes Synth Lite and shared expression changes. All 48 Max devices now build. The [implementation sequence](STUDIO_PLAN.md) connects the [native backlog](MIGRATION_BACKLOG.md), [first session in Live](LIVE_DAY.md) and [playback faults](KNOWN_FAULTS.md). The [native preview](NATIVE_PREVIEW.md) now implements the library and records pending acceptance checks. The sections below describe the original release plan.

## 1. The plan in short

- **54 tools**: 26 instruments, 28 effects. 13 have modes made of old plugins, 3 are fixed chains, 34 hold one old plugin, and 4 are new: Layer Synth, FM Bass & Drums, Sampler, Multi FX.
- **More names, less work.** The first plan had 35 tools. Its two big synths, with seven and six modes, showed a wrong name on 54 and 38 % of their first knobs [report 33]. A tool that holds one old plugin needs no mode table and no value texts that explain what a knob means now. Of the 54 tools, 31 are small work, 19 medium, 4 large. **The first release holds 51**; FM Bass & Drums, Multi FX and Sampler follow, and their names are frozen only when they ship.
- **One design:** a mode is a complete old plugin, unchanged. The tool is a table that says which host control leads to which control of the chosen mode.
- **2,108 of 2,277 presets keep their values untouched.** The other 169 belong to the three chains and are converted by a script [counted].
- **Every instrument has the same page for the fingers and the same four chord controls**, except where a chord makes no sense.
- **The Max devices go from 48 to 45.** No light device is merged any more.
- **Order:** the day with Live first, with today's build. Then fingers, voices and chords, because they change the sound slightly and must come before the reference recordings. Then the machinery with three pilots, beside it the engine of Layer Synth. Then the move by script, then tool by tool with two teams, beside them the sixty film sounds and the window. FM Bass & Drums, Multi FX, the grown Guitar FX and Sampler come after the first release.
- **If the pilots fail**, the same move gives plain-named plugins without modes, and nothing is lost.

## 2. What the owner decided

| Decision | What follows |
|---|---|
| No brand names. A tool is called what it is; hosts show "Openata Synth" | Every name, identifier and folder changes, once, before the first release |
| Fewer, bigger tools with modes inside, at first "about 35" | The first plan |
| "I think the FM synth can be its own tool. If it's going to have all the same knobs as the other synths, then we don't need to. We could also have 2 FM synths if they're going to have a different set of controls and primary functions and presets. I'm not limiting you there: think a little bit more openly" | The rule of 4.1a. 54 tools instead of 35. FM becomes two tools |
| A large orchestral instrument with layered effects | Layer Synth, Multi FX, 16 chain Racks |
| "A synth should definitely have chords", with every sensor of the Push, "of any number and any magnitude" | One page Touch, one row of chord controls, 16 notes and more in most tools, 32 as the ceiling, tests with as many moving notes. "Any number" is not promised: the number of each tool stands in its window ([briefs/synth_chords.md](briefs/synth_chords.md)) |
| The light Max versions have the same name plus "Lite" | "Openata Drive Lite" |
| Preset and kit names stay; words from products or artists go | 9 presets get a new name (section 5.5) |
| Windows 11 first; Push 3 with and without a computer | Windows is the first system for each check. Without a computer only Max devices run |
| Pads: chords, finger drumming, steps, playing effects | Page 1 on Push works in every mode: of the 224 knob places in tools with modes 16 are idle [counted], before it was 24 of 376. Drum tools come in a Drum Rack |
| Analogue synths, drums, keys and mixing matter equally | No wave serves only one of them |
| Gate A (somebody has listened) is lifted for building, not for the release | New tools may be built before. No release without it |
| The owner's own collected sources are on the computer that has Live | They wait until he gives access. Nothing here needs them |

**Homes for the eight plugins the owner's list did not mention** (owner question 1, answered with yes; four homes changed in the design round):

| Old | New home | Why |
|---|---|---|
| Mosaic | Layer Synth, a source of the Body layer; its twelve small engines are kept whole | It repeats its neighbours. Nobody looks for "Multi" |
| Tether | Layer Synth, a source of the Body and Pulse layers | Nobody searches for "Moving string"; under other sounds it is at its best |
| Zither | **Plucked Strings** | Harp, sitar, koto, guitar are words people type, and 4 of 8 knobs meant something else in Strings |
| Bowl | Bells & Mallets, mode Bowls | Struck and rubbed things |
| Ride | Compressor, mode Leveler | Same question; 11 controls are too few to stand alone |
| Berth | Ducker, mode Spectral | Same job, only finer |
| Sieve | Gate, mode Spectral | Same job, only finer |
| Tracer | **Volume Shaper**, mode Draw | It moves volume, filter and pan along a line, in time with the song. "Modulation" misleads in Live |

**Wand is Lead Synth now.** The owner had named analogue, bass and lead as one family. Three of the first eight knobs meant something else in the bass and five in the lead [report 33], so each stands alone. He should confirm it (section 12).

## 3. The tools

**Controls** is the number the host sees, Mode and planned controls included. **Effort:** S = names, pages, texts, pictures and the shared pages; M = a table and tests for two or three engines, a chain of finished parts, or new controls in the engine; L = new sound code.

### Instruments

| Tool | Modes (fed by) | Controls | Page 1 on Push | Effort |
|---|---|---:|---|---|
| Synth | Analogue (vesper), Phase (bend) | 48 | Wave, Cutoff, Resonance, Filter env, Attack, Release, Detune, Width | M, pilot |
| Bass Synth | nettle | 24 | Wave, Cutoff, Resonance, Filter env, Decay, Accent, Slide time, Drive | M |
| Lead Synth | wand | 31 | Tone, Glide, Voice, Vowel, Air, Vibrato, Double, Room | S |
| Wavetable Synth | loom | 37 | Table, Position, Warp, Cutoff, Filter env, Unison, Motion, Space | S |
| FM Synth | sextet | 42 | Voice, Brightness, Harmonics, Dynamics, Fade, Length, Release, Chorus | M |
| FM Bass & Drums | new | 32 | Ratio, Bite, Feedback, Body, Fade, Sweep, Length, Drive | L |
| Vector Synth | Corners (compass), Terrain (orbit) | 44 | Map, West to east, South to north, Brightness, Path size, Path time, Release, Space | M |
| Additive Synth | partials | 32 | Tilt, Blur, Formant, Formant depth, Fade, Attack, Release, Width | S |
| Chip Synth | pixel | 36 | Voice, Shape, Hit to shape, Bits, Decay, Release, Vibrato, Echo | S |
| Granular Synth | mist | 33 | Source, Position, Grain size, Tone, Density, Sparkle, Release, Space | S |
| Drone Synth | Drone (hollow), Chaos (thicket) | 45 | Interval, Wildness, Feedback, Tone, Drift, Attack, Release, Space | M |
| Wind & Rain | weather | 31 | Wind, Rain, Focus, Colour, Drops, Splash, Gusts, Space | S |
| Layer Synth | new; takes in Multi (mosaic) and Moving string (tether) | 62 | Dynamics, Tone, Dirt, Motion, Space, Length, Weight, Attack | L |
| Sampler | Keys (new), Slices (new) | 63 | Start, Length, Pitch, Stretch, Cutoff, Character, Release, Space | L |
| Electric Piano | tine; Clavichord planned | 33 | Type, Hardness, Pickup, Bell, Decay, Drive, Tremolo, Room | S |
| Organ | drawbar | 40 | 16 foot, 8 foot, 4 foot, 2 2/3 foot, 2 foot, 1 foot, Rotor, Drive | S |
| String Machine | hearth | 31 | Cello 16', Strings 8', Violin 4', Tone, Attack, Release, Ensemble, Space | S |
| Strings | rosin | 34 | Players, Bow force, Bow place, Bite, Vibrato, Attack, Release, Room | S |
| Plucked Strings | zither | 31 | Pick, Pluck place, Tone, Box, Decay, Sympathy, Course detune, Room | S |
| Winds & Brass | reed | 34 | Instrument, Breath, Lip, Bell, Air, Vibrato, Players, Room | S |
| Voice Synth | vowel | 34 | Tongue, Mouth, Throat, Tension, Breath, Vibrato, Singers, Room | S |
| Bells & Mallets | Struck (anvil), Bowls (bowl) | 40 | Material, Hardness, Brightness, Hit, Rub, Ring, Release, Space | M |
| Drum Kit | rudiment | 53 | Pad, Tune, Length, Material, Snap, Tone, Drive, Room | M |
| Kick | thud | 26 | Tune, Punch, Click, Tone, Sweep, Decay, Hold, Drive | S |
| Hand Drums | palm | 32 | Tune, Overtones, Slap, Hand, Ring, Body, Human, Room | S |
| Step Synth | satchel | 64 | Engine, Tone, Shape, Motion, Tail, Swing, Scale, Space | S |

### Effects

| Tool | Modes (fed by) | Controls | Page 1 on Push | Effort |
|---|---|---:|---|---|
| Drive | ember | 11 | Drive, Character, Tone, Bias, Dynamics, Focus, Output, Mix | S |
| Clipper | shear | 11 | Drive, Ceiling, Knee, Low guard, Quality, Listen, Output, Mix | S |
| Tape & Lo-fi | Tape (reel), Lo-fi (keepsake) | 26 | Drive, Quality, Tone, Age, Wobble, Noise, Output, Mix | M |
| Guitar FX | one chain: backline and new pedals | 56 | Amp, Gain, Pedal drive, Bass, Middle, Treble, Delay, Reverb | L |
| EQ | one chain: Bands (contour), then Resonances (balm) | 61 | Low cut, Low gain, Low mid freq, Low mid gain, High mid freq, High mid gain, High freq, High gain | M |
| Filter | sluice | 22 | Cutoff, Resonance, Morph, Drive, Envelope, LFO rate, LFO depth, Mix | S |
| Compressor | Single band (squeeze), Leveler (ride) | 24 | Threshold, Amount, Attack, Release, Character, Range, Output, Mix | M |
| Multiband Compressor | press | 21 | Depth, Push up, Push down, Time, High tame, Noise guard, Output, Mix | S |
| Ducker | Volume (pump), Spectral (berth) | 23 | Amount, Attack, Hold, Release, Shape, Threshold, Output, Mix | M, pilot |
| Gate | Volume (latch), Spectral (sieve) | 23 | Threshold, Range, Ratio, Attack, Hold, Release, Output, Mix | M |
| De-Esser | hush | 12 | Amount, Threshold, Frequency, Width, Release, Turns down, Listen, Mix | S |
| Limiter | ceiling | 10 | Drive, Ceiling, Release, Smooth, Clipping, Link, Target, Match level | S |
| Transient Shaper | snap | 14 | Attack, Sustain, Hit length, Hit tone, Band split, Clip, Output, Mix | S |
| Reverb | Smooth (clearing), Rooms (places), Shimmer (lantern) | 32 | Decay, Size, Type, Pre-delay, Tone, Low cut, Duck, Mix | M, pilot |
| Freeze | stillness | 11 | Freeze, Blur, Smear, Drift, Low, High, Tilt, Mix | S |
| Delay | orchard; Tape heads planned | 27 | Time, Feedback, Character, Tone, Diffuse, Wobble, Duck, Mix | S |
| Chorus & Phaser | Chorus (sway), Phaser (spiral), Doubler (twin) | 20 | Type, Rate, Depth, Delay, Feedback, Tone, Width, Mix | M |
| Rotary Speaker | whirl | 17 | Speed, Drive, Horn top, Balance, Distance, Spread, Reflections, Mix | S |
| Volume Shaper | Draw (tracer), Tremolo (tide) | 46 | Shape, Length, Rate, Depth, Filter, Pan, Smooth, Mix | M |
| Stutter | Repeats (scatter), Half-time (slowtime) | 58 | Division, Pitch, Chance, Length, Fade, Low bypass, Tone, Mix | M |
| Harmony | chorale | 18 | Voice 1, Voice 2, Voice 3, Key, Formant, Humanise, Spread, Mix | S |
| Frequency Shifter | skew | 15 | Shift, Direction, Feedback, Delay, Motion, Tone, Width, Mix | S |
| Vocoder | graft | 16 | Carrier, Chord, Bands, Formant, Contrast, Release, Noise, Mix | S |
| Resonator | sympathy | 14 | Root, Scale, Octave, Brightness, Decay, Voices, Exciter, Mix | S |
| Granular FX | cloudbank | 18 | Position, Spray, Size, Density, Pitch, Texture, Freeze, Mix | S |
| Utility | one chain: Low end (footing), Width (breadth), Level (keel) | 23 | Gain, Width, Balance, Mono below, Tighten, Sub, Harmonics, Listen | M |
| Meter | Loudness (plumb), Reference (yardstick) | 16 | Listen, Compare with, Averaging, Spectrum, Time span, Band, Capture, Trim | M |
| Multi FX | new, twelve chains | 24 | Push, Tone, Dirt, Motion, Space, Length, Weight, Mix | M |

Together 1,681 host controls, 176 of them planned; the 70 plugins had 1,573 [counted]. 156 of the planned ones are the same eight controls in shared code: Side to, Side, Curve, Fingers in 22 instruments, Chord, Voicing, Chord spread, Strum in 17. (The three new instruments have them from the start.) Sampler, Guitar FX, EQ, Utility, Layer Synth, FM Bass & Drums and Multi FX are designs; their full lists stand in `tools.json`. Step Synth keeps its 64 controls of today, 48 of them steps; that is the ceiling, so it can never get modes, and its new finger controls live in the window only. Few free places: Sampler 0, Layer Synth 1, EQ 2, Stutter 5, Guitar FX 7, Drum Kit 10. All others have 15 or more.

**Five first pages changed in the second round:**

| Tool | Why |
|---|---|
| Organ | Six bars, Rotor and Drive in front. Percussion, Key click and Vibrato were inaudible from the start sound [measured by designer 1]; they stand on page 2 with the other three bars |
| EQ | **Low cut** is new and knob 1: Off, 20 Hz to 1 kHz, 24 dB per octave. 18 of the 39 presets of the old band EQ used the low band as a low cut [counted]; 10 of them move over exactly, 8 keep their band. Low freq went to page 2 |
| Drum Kit | **Pad** is a pointer, like a second Mode: it chooses the drum that Tune, Length, Material, Snap and Tone (and Level on page 2) work on; "All" moves all. Drive and Room always belong to the whole kit. For automation there are "Snare tune" and the like, behind page 1. Material, Snap and Tone per drum are new values in the window, 0 at first, so old presets do not change |
| Lead Synth | Tone and Glide first. A classic hard lead is a sound of Synth: new Rack "Synth Lead" |
| Layer Synth | Attack instead of Blend: Blend does nothing in a sound without a second balance |

**Page order of every instrument:**

| Page | Contents |
|---:|---|
| 1 | The eight that matter most. Left four: colour. Right four: time, movement, room |
| 2 | Mode first, where there are modes. Then what presets set most. Level last |
| 3 | **Touch:** Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers |
| 4 | **Play:** Play, Glide where there is one, Chord, Voicing, Chord spread, Strum, then the tool's own |
| 5 and on | The tool's own |

Two exceptions: Layer Synth has its four layers on pages 4 to 7 and Play on page 8. Step Synth has no room.

**If 54 are too many for you:** hold tools back, do not merge them again. In this order: Additive Synth, Chip Synth, Vector Synth, Lead Synth, Frequency Shifter, Rotary Speaker, Freeze, FM Bass & Drums. A tool can be added after a release; it can never be taken out.

## 4. How a tool with modes works

### 4.1a When something is a mode, and when a tool

A thing becomes a **mode** only if all four are true. Otherwise it is a tool of its own, or it is not made.

1. At least 6 of the 8 knobs of page 1 work in it, planned ones counted.
2. At most 2 of them mean something else than their name says. (In the first plan 16 modes had 3 or more [report 33]. Now none has.)
3. The control that makes it what it is stands on page 1. Clipper's Ceiling, a bass line's Accent and Slide time, a wavetable's Position failed this as modes.
4. Its delay does not interrupt the others. Freeze needs 4,096 samples, so it is a tool.

**Point 4 has four written exceptions:** Ducker, Gate, Compressor, Chorus & Phaser. The owner agreed to the homes of Spectral Ducker and Spectral Gate, and nobody changes the mode of a ducker in the middle of a song. The price is a short gap at the change. **If that gap in Live is longer than 50 ms or stops other tracks, Spectral Ducker and Spectral Gate become tools before the names are frozen** (gate of wave 3). Volume Shaper was the fifth: Tremolo is now held back by 82 samples (1.7 ms), like Draw, and the gap is gone.

And a second rule: a thing gets its own tool when people look for it by name. The 202 words of report 33 were tried on both lists: tool names alone find 46 instead of 25, with Racks and Max devices 107 instead of 67, with search words 168 instead of 128 [counted]. The design was made knowing the list, so these numbers are too kind.

### 4.1 The design

1. **A mode is a whole old plugin.** Its sound code, control ids, units, start values, presets and movement stay as they are. The touch menus are the exception: they get one common order in wave 2, before the reference is taken, and in five tools another start value ([PUSH_GESTURES.md](PUSH_GESTURES.md), section 3). Old presets keep what they had: the old choice is written into them.
2. **Every mode keeps its own values.** Nothing is carried over: equal ids do not mean equal units, ranges or loudness. The one exception is Mix in Reverb, one value for all three modes, because a reverb on a return track at 100 % must not fall back to 28 %. Unit and range are equal there.
3. **The host sees at most 63 controls** (Step Synth 64) with permanent numbers and permanent names. The table leads each one to a control of the chosen mode, or to nothing.
4. **The value text says what the knob means now, number first**, because Push cuts off the end: "15 ips Speed" in Tape, "20 % Bits" in Lo-fi, "not in Leveler". An idle control returns the last position the host wrote. That position does nothing and is not saved.
5. **Page 1 is the same eight names in all modes of a tool.** Behind page 1 a control has one meaning for life. The numbered "Detail" knobs of the first plan are gone.
6. **Knob 9 is Mode**, the first knob of page 2. It has number 990 and 8 places (16 with six or more modes); unused places do nothing, so a later mode shifts no automation. Electric Piano and Delay have it from the first day, because modes are planned for them. In Multi FX it is called Chain. Movement cannot turn it.
7. **Controls that do not fit are "window only"**: 63 of them, and the 52 of the two engines inside Layer Synth [counted]. They are saved, in presets, and reachable by agents and movement.

Rules for the table; all but the third are checked by script:

- No switch, ceiling or threshold behind a page-1 knob of another kind. Ceiling, Stop and Noise guard have places of their own.
- An idle knob never carries the name of something the mode has elsewhere.
- An idle place on page 1 gets the mode's most used missing control, if the name does not lie about it.
- No empty page before the last live page of a mode. Page 2 is Mode plus what presets set most.
- A slot is a list for the host only if all its targets have equally many entries. Of the 160 slots that serve several modes, 132 are smooth and 8 are lists; 20 mix the two or have lists of different length and are offered as 0 to 1 [counted]. Whole numbers, such as Players, count as lists; 47 entries were wrong there and are repaired.
- A knob of page 1 that means something else in one mode is written down in `other_meaning`. There are five: Stages on Delay in Phaser, Voices on Type and Drift on Rate in Doubler, one on Feedback in Chaos, Speed on Pitch in Half-time.

Example, Reverb:

| Knob | Smooth | Rooms | Shimmer |
|---|---|---|---|
| Decay | decay | decay | decay |
| Size | size | size | size |
| Type | - | place_a | interval |
| Pre-delay | pre_delay | pre_delay | - |
| Tone | damping, reversed | tone | damping, reversed |
| Low cut | low_cut | low_cut | low_cut |
| Duck | duck | duck | duck |
| Mix | mix | mix | mix |

Six targets run backwards, so that right is brighter, wider or longer: Damping in Smooth, Shimmer and Bowls, Erosion in Terrain, Bias in Tape, Herd in Chaos. The field `reversed` names them.

**What page 1 is worth:** of all settings that presets change, a mode now has 63 % on page 1 and 88 % on pages 1 and 2 on average; in the first plan it was 62 and 81 % [counted, step patterns left out]. The lowest are Wavetable Synth (37 %), Vector Synth in Terrain (40 %) and Organ (41 %, before 28). Drum Kit has 29 % directly and 27 % more through Pad, because Tune and Length then move the chosen drum.

### 4.2 What happens when the mode changes

| Step | Where | What |
|---|---|---|
| 1 | any thread | The wanted mode is stored. In a block of changes, Mode is applied first |
| 2 | main thread | One undo step. The host is asked to read all values and names again, even where a position stays the same. A new latency is announced separately, later |
| 3 | builder thread | The new engine is made and runs one silent block with the mode's values and **a private copy of the state**. Rooms computes its whole response in its first block; the shared state would lose movement and changes meant for the playing engine |
| 4 | audio thread | Held keys, pedal, bend and pressure are replayed, as many as the mode can play, then a 30 ms fade. Struck and plucked modes and slices are not hit again. No memory is taken or freed here |
| 5 | builder thread | The old engine is taken apart |

In an export the new engine is built at once, in place. For that the shell needs the CLAP extension `render`, which it does not offer today. Notes that still ring are cut by the fade.

**Sidechain:** the input exists in a tool if any mode uses it (7 of the 28 modes made of old plugins do [counted]). The player hands it on only to those modes.

**Automation of Mode:** allowed where all modes wait equally long: Synth, Vector Synth, Drone Synth, Bells & Mallets, **Reverb** (new, because Freeze has left it), Volume Shaper, Tape & Lo-fi, Stutter, Meter, Sampler, Multi FX, Electric Piano, Delay. In Compressor, Ducker, Gate and Chorus & Phaser a change can restart the plugin, so Mode is marked "not for automation" there, if Live then still shows it (section 8.4).

### 4.3 Latency: nobody waits for another mode

| Tool | Samples at 48 kHz, smallest to largest |
|---|---|
| Tape & Lo-fi | Tape 158, Lo-fi 127 |
| Compressor | Single band 5 to 485, Leveler 0 to 4,800 |
| Ducker; Gate | Volume 0, Spectral 1,024 to 4,096; Volume 0 to 480, Spectral 1,024 to 8,192 |
| Reverb | 0 in all three modes |
| Chorus & Phaser | Chorus 0 (Flanger 240), Phaser 0, Doubler 0 |
| Volume Shaper | 82 in both modes: Draw needs it, Tremolo is held back |
| Stutter; Meter | 16 each; 0 each |
| EQ | 0; with Tame on 1,024 to 4,096 |
| Multi FX | 266 for every chain. Held Chord: the dry sound at 266, the bed 82 ms behind it |

[read and, for the start values, measured.] The spectral sizes double above 75 kHz. The instruments wait at most 0.3 ms (`PERFORMANCE.md`), Layer Synth 0. Differences up to 96 samples (2 ms) are padded, so Tape & Lo-fi stands at 158 in both modes and Volume Shaper at 82; everything else keeps its own delay. A mode change may then give a short gap, while the running engine is kept across the restart.

The host is told **one tail length per tool**, the longest of its modes, and never a change, because the wrapper turns every change into a restart. Our own sleep uses the tail of the chosen mode.

### 4.4 Chains instead of modes

People use Utility's level, width and low end **together**, tame resonances **while** they equalise, and a guitar rig is a chain by nature. So Utility, EQ and Guitar FX are one engine each, in which a helper runs the old processors one after the other. A stage at its neutral setting is skipped. Utility's 31 old controls become 23. Its "Side" plays equal on both sides, which changes one preset, "Only the edges". EQ's Resonances have one switch, off at first; only while it is on does the EQ have latency.

**Multi FX is twelve chains, one at a time**, built from the same helper. Its knobs mean the same in every chain, so it has modes without the faults of modes.

### 4.5 What was rejected

| Design | Why not |
|---|---|
| One long list and one big processor | All engines would be edited, all presets converted, and the proof of equal sound would need a tolerance |
| Two big synths with seven and six modes (the first plan) | 54 and 38 % of their first knobs carried a wrong name [report 33]; 264 presets in one list |
| 63 slots that hold the values | After a mode change slot 12 keeps 0.7, which now means something else: a random sound |
| Merged ranges per tool (reports 2 to 4) | Better on paper, but 2,277 presets and their movement would need conversion |
| Knob names that follow the mode | Nobody knows whether Live and Push show them [unknown], and an automation lane would change its meaning. If the test in 8.4 says yes, it can still be added |
| Mode as knob 1 | It costs one of eight useful knobs and is easily turned by accident |
| An effects container with free wiring | Live has Racks. Twelve chains that were tuned beat a maze |

## 5. How nothing is lost

### 5.1 What stays and how it is proved

| Thing | Count | How it survives | Proof |
|---|---:|---|---|
| Presets | 2,277 (1,690 in banks, 587 built in) | 2,108 unchanged; 169 converted: EQ 65, Utility 75, Guitar FX 29. The 76 of Mosaic and Tether open in Layer Synth, one layer, their engine live | Null test, 5.2 |
| Kits | 28, with 111 tracks and 217 entries | Entries point to preset ids such as `tape-lofi.tape.master-polish`. Two tracks use a sidechain; it is named by its position in the chain, not by the plugin | All 217 found; 5.2 |
| Movement | 16 routes per sound | Belongs to the mode, by control id. Chains translate ids and depths | Same null test, with movement on |
| Pressure and slide | 29 instruments | Lists and start values per mode. Menus get a new common order **before** the first release; presets are converted by the name of the entry, not by its place | The touch tests, once per mode |
| Agent interface | all controls | `describe` lists the modes and the controls of one; `change` takes `"mode"`; an id from another mode gets a hint. Presets are asked for by id; a name that fits twice returns both | A session that sets every control of every mode |
| Undo, A/B | one list per tool | Each entry also holds the mode | There and back: every value equal |
| Old sets | from the first release on | State format 2 holds tool, mode, the values of all modes used, and **a sound revision per mode**. One set per release stays in the tests | It sounds as it did |
| Tests | 70 crates | Move with their engine. New: one battery per tool | No test deleted without a line in the log |

A preset is identified by `<tool>.<mode>.<name>`. All 2,277 ids are unique [counted]; two names occur twice within a tool ("Sub waits for the kick" in Ducker, "Mono check" in Utility), and the window shows the mode beside them.

### 5.2 The null test, with limits

Before anything moves, a program renders every preset of every plugin once and writes one line each: a checksum of the samples, peak and level. **The checksums are taken after wave 2**, when fingers, voices and guards are repaired, because those repairs change the sound by a hair.

| Case | Limit |
|---|---|
| Old plugin against the same engine in its tool, same computer | **every sample identical**, after taking off added whole-sample delay. Both sides get the same silent run-in |
| The same across computers or compilers; the 169 converted presets | difference at most **-100 dB** below the preset's own level |
| A stage that stands at neutral, against no stage | at most **-120 dB** |
| Kits, per track | identical where all tools are modes; at most -100 dB where a chain is in it |
| Change of mode while music plays | click below **-45 dB**; no memory taken on the audio thread |

**Move first, mend later, never in one commit.** A repair that changes the sound comes after the tool has passed, with its own new checksum and a reason.

### 5.3 Faults to mend before the move

- **Repaired in the working copy on 28 December** [read; no validator was run for this plan]: movement goes on after the host restarts a plugin (`ct-core/src/engine.rs:280`); a preset sends one "read all again" instead of three messages per knob (`reread` in `ct-core/src/shared.rs`); positions are saved exactly (`ct-core/src/def.rs`, 34 plugins and 55 validator failures hung on it).
- **Still open: the gaps between finger and sound**, listed with file and line in [PUSH_GESTURES.md](PUSH_GESTURES.md).

### 5.4 What gets worse

| Loss | How bad |
|---|---|
| 63 controls leave the host's list: Vector's waves, tunes and path points (16), Additive's drawn partials (16), two rare ones of Wavetable, the points 17 to 32 of Volume Shaper, dynamics and place of EQ bands 5 to 8 (12), Balm's Mix. And the 52 of Mosaic and Tether | They stay in the window, presets, movement and for agents |
| Mosaic and Tether lose their own window | Their picture opens inside Layer Synth when they are the Body |
| 54 names in a list instead of 35 | The folder "1 Start here" shows 16. Search and folders by use carry the rest |
| Idle knobs behind page 1 | Worst: Half-time, 43 of 58; Tremolo 14 of 46; Smooth, Rooms and Shimmer 13 to 14 of 32 [counted]. In the first plan Chorus had 47 of 62 |
| No menu in Live for 20 slots | Live shows a plain knob; the value text names the entry |
| One start value for all modes | "Reset" in the host is right in one mode only. Reset in our window uses the mode's own |
| A recorded lane drives another control after a mode change | The window says so before the change. The host cannot be told |
| A short gap where the latency differs | Four tools, and EQ when Tame is switched |
| Tremolo waits 1.7 ms | Not to be heard; the host corrects it |

### 5.5 Names that must go

Presets: "808 stays clean", "808 without buzz", "808 heard on phones", "808 bass", "Reese with teeth", "Reese with a firm middle", "Reese under ice", "Apple Music", "Bark clavinet" [counted]. The group "808 & bass", the same words in tags and descriptions, "Rhodes" (2), "Spotify" and "YouTube" (1 each) in descriptions go too. "Theremin" (2 names) stays: it is what the instrument is called. The same rule holds for search words: no product, no maker.

## 6. Names, Racks, light devices

| Thing | Rule | Example |
|---|---|---|
| Name in hosts | "Openata " + name | Openata FM Synth |
| Short name | small letters and hyphens, fixed for ever; `_` where Rust needs it | `fm-synth` |
| Identifier (CLAP; the VST3 id follows from it) | `org.openata.<short name>` | `org.openata.fm-synth` |
| Host control numbers | Mode 990, the others 1000, 1010, … in the order of `tools.json`, frozen in `ids.lock` | |
| Tool; engine | `Technical/tools/<short name>`, `oa-tool-…`; `Technical/engines/<engine>`, `oa-engine-…` | `Technical/engines/tape` |
| Shared crates; light device | `Technical/crates/oa-<part>`; `Technical/m4l/devices/<short name>-lite` | `oa-core`, `drive-lite` |
| Files | `Openata.vst3`, `Openata.clap`, `Openata_<short name>.component` | |

Each tool gets its own VST3 category (`vst3` in `tools.json`). The tool that adds voices is called **Harmony**, because "Harmonizer" is, from memory, a registered mark. Names that go away again: Digital Synth, Texture Synth, Modulation, Pitch, Groovebox (now Step Synth). "Groovebox" stays as a Rack, because people type it.

### 6.1 Racks: the way in on a Push

- **16 tools in "1 Start here"** (field `start_here`) and one plain Rack for every instrument, 32 files. Each has the name of the tool, its first eight knobs as macros, **in instruments the page Touch on macros 9 to 16**, and **MPE switched on** for instruments, because Live drops left-right and up-down for our plugins otherwise [read, report 34]. The loader makes them by rule.
- **77 Racks named after what people type** (`racks`), none of which only repeats a tool name [counted]. 24 open a mode that is not the first of its tool (Phase Synth, Singing Bowls, Shimmer Reverb, Tape Stop, Auto Pan); every such mode has at least one. The rest are sounds and known words: Sub Bass, Growl Bass, Supersaw, Harp, Sitar, Kalimba, Choir, Vinyl Crackle, Gated Reverb, Dub Delay, Ring Modulator, Exciter. Each opens with a preset we have.
- **16 chain Racks** (`chain_racks`): the twelve film chains of report 31 and four for every day: Vocal Chain, Drum Bus, Bass Bus, Track Finish. All with the same eight macros. **Our Rack writer cannot make them yet**: it gives macros only to the first device (`ct-loader/src/rack.rs:161`) and allows one chain only (`:268`). It also shows 8 macros, although a Rack file has 16 places (`:169`, `frame.rs:37`). **Mode is on no macro** until we know that macros do not pull the knobs back after a change of mode (8.4). A dry branch beside a drive waits until we know that Live lines the two up.
- **5 Drum Racks** for Drum Kit, Hand Drums, Sampler slices, FM drums and Drum Kit Lite. Push shows its drum layout only on a track with a Drum Rack (`m4l/devices/rudiment_m/NOTES.md`). One is saved by hand in Live, the others are made after it.
- No Rack of ours has ever been opened in a real Live. They must exist before the first release, not after.

### 6.2 The light devices: 21, one for each we have

The tools are no longer merged so far, so the light devices need not be merged either. Each has the name of its tool or mode plus "Lite".

| New name (each "Openata …") | From |
|---|---|
| Synth Lite | `synth_lite`, new: 24 voices, chords, every finger bends its own note |
| Bass Synth Lite; Phase Synth Lite | Nettle M; Bend M |
| Drone Synth Lite; Wind & Rain Lite | Hollow M; Weather M |
| Electric Piano Lite; String Machine Lite; Bells & Mallets Lite | Tine M; Hearth M; Anvil M |
| Drum Kit Lite; Kick Lite | Rudiment M; Thud M |
| Drive Lite; Lo-fi Lite | Ember M; Keepsake M |
| Delay Lite; Frequency Shifter Lite; Phaser Lite; Volume Shaper Lite | Ebb; Skew M; Spiral M; Steps M |
| Reverb Lite; Ducker Lite; Transient Shaper Lite; Resonator Lite; Granular FX Lite | Clearing M; Pump M; Snap M; Sympathy M; Cloud M |

- Where a Lite device has a control of the full tool, it stands on the same knob of page 1. The ten instrument banks now follow this rule. Synth Lite starts with Wave 1. The builder tests check their first eight knobs against `tools.json` and verify that each parameter appears exactly once across the banks.
- Nine Lite instruments already use the shared finger module of the Max team (`m4l/builder/play.py`). Its names and chord list are the pattern for the plugins.
- A set moved from the computer to the Push loses its plugins. One help page says so: "Before you unplug: freeze these tracks".

### 6.3 Note devices, clip tools and Bridge: 27 become 24

| Real time, 11 become 10 | Clip tools, 15 become 13 |
|---|---|
| Step Sequencer (Gridwork), Arpeggiator (Rungs), Random Melody (Deja), Chance (Condition), Chords (One Key + Roots), Strummer (Rake), Note Echo (Ripple), Note Splitter (Hocket), Pad Pressure (Dig), Camera Control (Lens) | Chord Progression (Progress), Melody (Hook), Bassline (Acidline + Walker), Drum Pattern (Beatmap), Euclidean Rhythm (Spokes), Evolving Pattern (Automaton), Groove (Pocket), Ghost Notes (Ghost), Note Repair (Doctor), Voice Leading (Voicelead), Variation (Mutation + Learner), Motif (Motif), Key & Scale (Remap) |

Bridge becomes Agent Access. The planned "Shared Key" becomes Song Key. Pad Pressure gets a second mode, **"Effect pads"**: 16 pads, each tied to a knob of an effect, so that fingers can play effects before those can hear notes. It is one device with two modes, not two devices; wave 5a.

## 7. Guitar FX and Sampler

Unchanged by the design round, except that a finger can now be led to them (PUSH_GESTURES.md), that Gate A no longer holds back the building, and that Guitar FX ships early in a first form.

**Guitar FX.** In the first release it is the amp of today alone; everything else below comes in wave 7. Fixed order: Tuner, Gate, Compressor, Pedal, Amp, Cabinet and microphone, Modulation, Delay, Reverb, Output. Modulation can stand before the amp.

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

4 cores, 15 GB memory, 10 GB free disk, `target` 9.8 GB [measured on 28 December, 07:15 UTC], load 15 to 18 while other teams build.

- **No wave starts before all builds of the one before have stopped.** Then at most **two teams build**, with two jobs each. Team Window builds only the window crate and one plugin, with one job; while it builds, one of the others goes down to one.
- One shared build folder. A second one, `target-b`, only above 15 GB free disk, without incremental builds, deleted at the end of the wave. **Today there is no room for it.**
- `target` is emptied **before** the first build of wave 4, because every crate name changes. Below 5 GB free all builds stop.
- The full bundle, the validators and the load table are run by the coordinator alone, between waves.
- The coordinator alone edits the root `Cargo.toml`, the registry, `kits.json`, ROSTER and KNOWN_FAULTS. Until wave 4 also `tools.json`; after it each tool has its own table file, and a script joins them. Teams hand in shared changes at one fixed point, the end of their slot.
- Two teams of one wave never own the same crate, and in `ct-core` never the same file:

| File in `ct-core/src` | Owner in waves 1 and 2 | From wave 3 |
|---|---|---|
| `touch.rs`, `engine.rs`, `movement.rs`, new `chord.rs` | **Fingers** | Core |
| `shared.rs`, `def.rs`, `param.rs`, `viz.rs`, `library.rs`, `history.rs`, new `state.rs` | **Host** | Core |
| `camera.rs`, `paths.rs`, `sync.rs`, `lib.rs`, `tests.rs` | coordinator | Core |
| new `tool.rs`, `player.rs`, `bench.rs`, `stage.rs` | nobody | Core |

### 8.2 The waves

| Wave | Building teams | Beside them, no or little Rust | What the owner can play when it ends |
|---:|---|---|---|
| 0 | none needed | the day with Live | Everything of today: 70 plugins, 48 Max devices, Synth Lite with chords, a hand-made layer Rack |
| 1 | **Fingers**; **Host** | tags, words, the picture for the test with five people | A first pack: Electric Piano, Synth, String Machine, Organ and FM with 24 to 61 voices, chords from one pad, left-right with a choice, Racks with MPE on |
| 2 | **Voices A**; **Voices B** | chain Racks | The same in all 29 instruments; strings, choir and brass that start and stop like people |
| 3 | **Core**; **Layers**; **Window** (light) | **the test with five people** | Three finished tools (Synth, Reverb, Ducker) and Layer Synth with its first 12 sounds and 16 notes |
| 4 | coordinator alone | | The same sounds, new names |
| 5 | **Instruments**; **Effects**; **Window** (light) | **60 sounds for Layer Synth**; Max; agents; Racks | The new tools, group after group |
| 8 | coordinator | people listen | **The first release: 51 tools** |
| 6 | **FM**; **Chains** | 48 sounds for FM Bass & Drums | FM Bass & Drums (or not), Multi FX |
| 7 | **Guitar FX**; **Sampler** | | Both |

**The release needs waves 1 to 5 and 8**, the 60 sounds of Layer Synth among them. Waves 6 and 7 come after it, because adding a tool never breaks a song. So that the release can pass its own gate:

- **Guitar FX ships in a first form**: the amp of today (Backline) as the only stage of the chain. The places of the coming stages keep their numbers and say "planned". The kit "Guitar rig", 29 presets and the Rack Old Speaker need it.
- **Frozen are the names, control numbers and list lengths of the 51 tools that ship.** FM Bass & Drums, Multi FX and Sampler are frozen when they ship.
- Granular FX holds the last place in "1 Start here" until Multi FX exists. If Layer Synth misses its gate in wave 3 twice, String Machine takes the first place and the release does not wait.

**Wave 0: the day with Live, 29 December.** Coordinator, owner. Plan: [LIVE_DAY.md](LIVE_DAY.md), with today's build and old names. The design depends on five trials that LIVE_DAY does not hold yet. **They belong after its step 15 and before step 17, in this order:**

| # | Try | With | Minutes | Decides |
|---:|---|---|---:|---|
| 1 | The questions of 8.4 with the probe. This takes the place of step 18: today's plugins have no tool mode to turn | `Technical/checks/live-probe`, its README, items 1 to 15. Built for Windows on 28 December | 40 | How Mode is offered, dry branches, Racks, Sampler |
| 2 | Listen to `swell_one_finger.wav`, then four of our plugins in one Instrument Rack, pressure on Macro 1 | [briefs/film_instrument.md](briefs/film_instrument.md), "Test first" | 15 | What the twelve sounds should be. **It does not cancel or shrink the tool**: stacked plugins without the shared curves are weaker than the plan |
| 3 | A drive and an empty chain side by side, a click through both | the probe's item 11, or by hand | 5 | Dry branches in chain Racks |
| 4 | Hold a chord on Synth Lite; press one finger, slide one, move one sideways; then "Chord: Minor 7" and one pad | Max device, runs today; it tells Live by itself that it wants MPE [read] | 5 | Whether the gestures feel right |
| 5 | The ten questions about fingers in [PUSH_GESTURES.md](PUSH_GESTURES.md), section 7 | Vesper, Tine, Synth Lite | 20 | Dead ways, curves, channels, Side on drums |

What the owner's hands answer that day goes into the briefs before wave 3 starts. Waves 1 and 2 need no answer.

**Wave 1: fingers and host.**

| Team | Files it owns | Work |
|---|---|---|
| **Fingers** | `ct-core`: see the table above. `ct-dsp`: `synth.rs`, new `pool.rs`, `guard.rs`. `ct-test`. `ct-suite/examples/perf.rs`. The plugins `tine, vesper, hearth, drawbar, sextet` | One list of fingers, expression on the 32-sample grid, rest when silent, voice pool **with a strip per voice**, headroom, curves, Side, Fingers, movement per note, chords inside the instrument, test with chords. Then the five light instruments |
| **Host** | `ct-core`: see the table above. `ct-plugin`, `ct-ui`, `ct-loader`, `patches`, `ct-bridge/src/offline.rs, instance.rs` | **First, in the first days: values that are saved but not shown to the host ("window only"), state format 2** (`state.rs`). Side, Curve, Fingers, the chord controls and all of Layer Synth need a place to be saved. Then bend ranges, more pedals, release speed, `render`, restart without loss, category per tool, Racks with 16 macros and with macros for several devices, the finger picture and the help line, a window that lists the last 20 messages, the chord panel, the reader for uses and tags in `library.rs`. Extra outputs and a note input for effects only if the probe has said yes |

Gate: the tests of [briefs/synth_chords.md](briefs/synth_chords.md) for the five, "must" limits; a neutral strip gives identical samples; a silent instrument below 0.1 % of a core; movement survives a restart; `clap-validator` 0 failures; per-note test 169 of 169.

**Wave 2: voices everywhere, then freeze.** Before it starts, the coordinator runs the touch script once over all presets (it writes into the same files as both teams). Then:

| Team | Plugins | Work |
|---|---|---|
| **Voices A** | 17: `nettle, wand, loom, compass, orbit, partials, pixel, mist, hollow, thicket, weather, bend, anvil, rudiment, thud, palm, satchel` | Voice pool, wheel, new words of the Touch menus, a full press never quieter |
| **Voices B** | 7: `rosin, reed, vowel, zither, mosaic, tether, bowl`, and new `ct-dsp/src/section.rs` | The same, **and players who are people** ([briefs/synth_chords.md](briefs/synth_chords.md), section 2): late starts, stops apart, four chairs with own bodies and seats, a fourth brass player, a wider choir, a plucked section. Order: rosin, vowel, reed. If time runs out, starts and stops alone stay. The strip in rosin, reed, vowel, mosaic, tether |

Eight of 27 engines get quieter under a full press today [measured by designer 1]. At the end the coordinator takes the reference: 2,277 checksums, equal in two runs, load and latency for all 70, tag `before-rebuild`. The four numbers per sound are measured then too.
Beside them: the twelve film chains and the four daily ones as Racks, each film chain with one rendered example for the judgement of Multi FX; uses and tags for 2,277 presets in files of their own ([FINDING_SOUNDS.md](FINDING_SOUNDS.md), 2.4).

Gate: tests a to g of report 32, section C2, for the three; one finger of ten moves its own note only; the "must" limits of the load table.

**Wave 3: machinery, pilots, and the engine of Layer Synth.**

| Team | Files it owns | Work |
|---|---|---|
| **Core** | `ct-core`; `ct-suite/build.rs`; `tools/synth`, `tools/reverb`, `tools/ducker` | Types first, then frozen. Table, change of mode, builder, chains, sidechain per mode, one tail, `ids.lock`, spare list places. Then the pilots of 8.3 |
| **Layers** | new `plugins/layers`, new `ct-dsp/src/loops.rs` | Loop maker, reader, store on disk, four layers, dirt per note, the hand from quiet to loud, guard. It is a plugin of the present kind, so it does not wait for Core. It needs the strip of wave 1 and 2 and the window-only values of wave 1 |
| **Window** | `ct-ui`, new `docs/words.json` | Mode tabs, search, star, trail, keys, "eight knobs or everything", the finger dots. Nobody else edits the window code from here on |

Gate: all 70 plugins run through the new player as tools without modes, 2,277 of 2,277 identical; the three pilots pass 8.3; Layer Synth passes the table in its brief with 12 sounds and 16 notes; **the gap at a change of latency in Live is known** (if longer than 50 ms, Spectral Ducker and Spectral Gate become tools); **the test with five people is done** ([FINDING_SOUNDS.md](FINDING_SOUNDS.md), section 7). It needs a picture, no plugin.

**Wave 4: the move.** Coordinator alone with one script, after the pilots' verdict and with the names from the test.

| Files | Gate |
|---|---|
| About 794 files by rule (report 1): `plugins/` to `engines/`, `ct-` to `oa-`, identifiers, suite name, `m4l/devices`, 217 kit entries. The tables of all tools and `ids.lock` come from `tools.json`. In the same step everything that holds the old file names: `.github/workflows`, `scripts/*.py`, `packaging`, `NOTICE.md` with its licence paths, `Outputs/live_library`, and `ct-loader/tests/fixtures/vst3_ids.txt`, made again from the finished bundle | 2,277 checksums as before; every build and validator passes on Linux, and the workflow on Windows and macOS; 48 Max devices pass their tests. No `ct_<old name>`, `ct-`, `commontone` or "Common Tone" outside `Inputs/`, evidence, handoffs and DECISIONS. Old names that are ordinary words (press, bend, snap) go to a person as a printed list |

A tool enters the bundle when it has a `NOTES.md`, so unfinished tools do not ship by accident.

**Wave 5: tool by tool.** A team owns `tools/<its tools>` and the engines inside. After its null test it does the eleven points of HYPERPLAN's sweep there, spare list places and the planned controls included (`planned` in `tools.json`).

| Slot | **Instruments** | **Effects** | Beside them, little or no Rust |
|---|---|---|---|
| 5a | bass-synth, lead-synth, wavetable-synth, fm-synth, electric-piano, organ, string-machine | drive, clipper, tape-lofi, compressor, multiband-compressor, gate, limiter, transient-shaper | **Max:** all of `Technical/m4l`: order of the first eight, the mode "Effect pads" in Pad Pressure. **Window:** the first screen in every tool |
| 5b | drum-kit, kick, hand-drums, step-synth, strings, plucked-strings, winds-brass, voice-synth, bells-mallets | delay, freeze, chorus-phaser, rotary-speaker, volume-shaper, stutter, harmony, frequency-shifter, vocoder, resonator, granular-fx | **Agents:** `oa-bridge`, `oa-agent`. **Layers:** 60 sounds for Layer Synth, written as presets, two people or agents |
| 5c | vector-synth, additive-synth, chip-synth, granular-synth, drone-synth, wind-rain, and the sweep of synth | filter, eq, utility, meter, de-esser, **guitar-fx in its first form**, and the sweep of reverb and ducker | **Racks:** `oa-loader`: 32 plain ones, 77, 16 and 5. **Window:** map, surprise |

Faster engines for Voice Synth, Strings, Wavetable, Struck, Terrain, Additive and Chaos come with their tool here, each after its null test and with a new checksum and a reason.

Every mode also gets a **Start sound**: a preset that a new copy opens with, in which all eight knobs of page 1 can be heard, held sounds at -18 LUFS and struck ones at -21, both ±2 for a chord of four. (Today 18 of 216 knobs do nothing audible in the start sounds of 27 instruments, and their loudness differs by 10.8 LU [measured by designer 1].) The raw start values stay, because old presets rely on them.

Gate per tool: null test for all presets; every pair of modes changed under a held chord; the table rules of 4.1; **the frame of the tool costs at most 0.05 % of a core**, measured with an empty engine (a difference of 2 % between two whole tools cannot be measured: two runs of the same thing differ by up to 20 % [read, `PERFORMANCE.md`]); an unused mode at most 100 kB; one picture per mode, dark and light; **a grade per mode**, and "Draft" in the mode tab until somebody has listened. For Max: 45 devices build and pass. For Racks: equal in structure to one saved by Live. For the 60 sounds: every one passes the script, and a person has heard each.

**Wave 8: whole, and the first release.** Kits rendered again, 132 new pictures (28 modes of old plugins, 38 other tools; dark and light) and the 148 old ones removed, ROSTER, guides, installer texts, KNOWN_FAULTS by new names. Gate: 28 kits pass 5.2; every link works; installers tested on Windows first; **Gate A of HYPERPLAN: people have listened.**

**Wave 6: the new sounds.** (The numbers 6 and 7 stay, because other documents use them.)

| Team | Files | Gate |
|---|---|---|
| **FM** | `tools/fm-bass-drums`, one new engine | Twelve sounds first. **Stop** unless ours is preferred in at least 9 of 12 blind pairs against sounds that somebody else made with FM Synth and Drive ([its brief](briefs/fm_bass_drums.md)) |
| **Chains** | `tools/multi-fx` | [briefs/multi_effect.md](briefs/multi_effect.md): a chain is built when 4 of 5 people would use it |

**Wave 7: Guitar FX and Sampler.** Building may start without Gate A.

| Team | Files | Gate |
|---|---|---|
| **Guitar FX** | `tools/guitar-fx`, `engines/amp`; first the shared parts in `oa-dsp` and the engines `saturation, chorus, phaser, tremolo, delay, lofi` | Those six identical to before; songs with the first form of the tool sound the same; `NOTICE.md` follows the bucket-brigade code. Tone knobs at least 10 dB range with the amp driven; 79 samples; worst block below 15 %; 29 old presets within -100 dB; tuner within 1 cent from 31 Hz |
| **Sampler** | `tools/sampler`, two engines, new `oa-bank`, new `oa-core/src/files.rs` (with the coordinator) | Step 1 of section 7; a broken file never crashes; no file read on the audio thread; one Rack, one Drum Rack |

### 8.3 The pilots

**Synth, Reverb, Ducker.** The first plan took Reverb and Digital Synth. Digital Synth is gone, so the hard cases are spread over three: Synth holds two engines under held chords and all new pages. Reverb has a mode that computes its response first, endless tails and reversed targets. Ducker has a delay that jumps from 0 to 4,096 samples and a sidechain in both modes.

| Check | Pass |
|---|---|
| Presets | 76, 91 and 53, every sample identical |
| All changes between modes (2, 6 and 2), music or chord playing | click below -45 dB, nothing stuck, as many held keys sound on as the mode can play, key up ends them |
| Audio thread | no memory taken or freed |
| New mode sounding after the change | within 0.3 s in Synth, 1 s in Reverb; until then the old one plays on |
| Load; memory | the frame costs at most 0.05 % of a core, measured with an empty engine; at most 100 kB per unused mode |
| Value text | read again by the test host for every slot, also where the position is equal in both modes |
| Restart, save, load, undo, A/B, agent session | every value of every mode back; at most 50 ms of our own time |
| Validators, on Linux and Windows; window | no failure; a person finds the mode in five seconds |

| If | Then |
|---|---|
| Samples cannot be made identical | Stop. The wiring is wrong; no tolerance is granted |
| Building takes too long | Prepare the neighbours of the chosen mode ahead; for Rooms keep the computed responses in one shared store |
| Live's gap is longer than 50 ms, stops other tracks, or it crashes | The spectral modes become tools of their own: Spectral Ducker, Spectral Gate. Before wave 4, because it cannot be done after the release |
| Live or Push does not refresh the value text | Mode is chosen in the window and by Racks. All other modes stay: at most 2 of 8 names are off |
| Two pilots do not pass after two rounds | No merging. Wave 4 ships plain-named tools with one engine each |

### 8.4 Questions for a real Live and a Push

The probe for them exists since 28 December: `Technical/checks/live-probe`, five plugins in one file, with a list of 15 items in its README, built for Windows. It covers all but the last row of the table and the row on the Sound knob, which its item 5 answers in part. The answers must be there before the pictures, guides and Racks of wave 5 are made. The move of wave 4, the null tests and the sweep are the same with either answer.

| Try | Decides |
|---|---|
| Change the mode. Do the value texts change on the device panel and on the Push, also where the knob does not move? Are they cut, and where? | How Mode is offered |
| Is a control that is "not for automation" still shown? | How Mode is marked |
| How long is the gap when the latency changes? | The spectral modes |
| Do new knob names appear after a mode change? | A later extra, nothing depends on it |
| Does one of our Racks open? Do its macros pull the knobs back after a mode change? | Racks, or preset files instead |
| A knob whose value text is the name of a sound: may turning it change the other knobs while a chord is held? | The Sound knob ([FINDING_SOUNDS.md](FINDING_SOUNDS.md), section 5) |
| Put four Max devices on a track, rename one. What does the Push show? | Question 6 and Racks for equal tools |
| Does a sidechain reach an instrument? Does a clip dropped on our window arrive? | Capture; Sampler, step 1 |
| Save one Drum Rack with our drum plugin | The pattern for all Drum Racks |
| Does Live line up two chains of different delay inside a Rack? | Dry branches |
| Does Live group plugins by the maker's name, per tool or per file? | "Openata" and "Openata More" |
| **Notes into an effect.** An audio effect that declares a note input: does Live still show it as an effect, and do notes from another track or from the Push reach it? | Filter, Stutter, Vocoder, Resonator, Multi FX. Programs fix the inputs of a plugin when they load it: declared in the first release or never |
| **More outputs.** An instrument with four extra stereo outputs: does Live offer them, are they silent and free of cost when unused, does the main output stay as it is? | Layer Synth, Drum Kit, Sampler (field `outputs_planned`). Same condition |
| **MPE on a drum pad.** One of our instruments on a pad of a Drum Rack, Enable MPE Mode on: do left-right and slide arrive? | Side on drums |
| Does Live show macros 9 to 16 of our Racks, and does the Push reach them? | The page Touch on the front of a Rack |

## 9. What the running teams must finish first

| Work | Before wave 1 | May be dropped or moved |
|---|---|---|
| Performance | All changes to `ct-core`, `ct-dsp` and plugins merged | Further tuning: wave 2 for instruments, wave 5 for effects |
| Faults and presets | Everything begun in a plugin folder finished or taken back; the table "Wrong results: fix first" | All other faults: wave 5, after the null test |
| Pressure and movement | Same touch lists in all 29 instruments | The new order of the menus: wave 2 |
| Shared sound code (`ct-dsp`) | Finished, or taken back entirely | wave 7, team Guitar FX |
| Wrapper patch; Max devices | The patch is built in since 28 December (`scripts/bundle.py`). Max devices committed | - |
| Loader, installers, agents, camera, evaluation | Committed and green, no new functions | Rack writer: team Host, wave 1 |
| Komplete and iZotope coverage | No new plugin folder from now on | New ideas become modes or later tools, section 10 |

## 10. What becomes of HYPERPLAN.md

| Part | Now |
|---|---|
| Section 5, rows 1 to 5 and 7 | **Kept**, inside waves 1 and 3 here |
| Rows 6 and 16 (voice allocator, sound parts) | **Moved forward.** The allocator is the first job of wave 1, the parts come in wave 7 |
| Rows 8 and 11 (notes into effects, outputs) | **Changed.** A program fixes the inputs and outputs of a plugin when it loads it, so they are declared in the first release or never, and only if the probe says yes (8.4). What they do may come later. Until then we promise nothing. Pad pressure reaches effects through the Max device Pad Pressure, mode "Effect pads" |
| Rows 13 to 15 (pitch as a target, scale, swing) | **Kept**, after the first release |
| Row 9 (`ct-bank`), the brief Snippet | **Moved** into Sampler |
| Row 12 (output knobs); wave 2, the sweep | **Replaced** by wave 5 here |
| Gate A, people | **Lifted for building, kept for the release.** Still the thing that matters most. It can be done with today's build |
| Wave 3, what we have grows up | **Kept**, after wave 8, with new names. Its Drum Rack moves to wave 5 here |
| Waves 4 and 5, new instruments | **Changed:** Jackdaw becomes the mode Clavichord in Electric Piano, if its brief passes the rule of 4.1a, else a tool. Overspill becomes the mode Tape heads in Delay. Handover may become a tool or the motion of Wavetable Synth. Burnish, Stoke and Pleat stay briefs; Burnish's idea, leaning in with one finger, lives in Layer Synth and in the page Touch. They are decided one by one after the first release |
| Sections 9, 10, 12 | **Kept**; grades are given per mode |
| Question 4, names | **Answered** |

## 11. Risks

| Risk | Sign | Answer |
|---|---|---|
| Large chords cost too much | The "must" limits in [briefs/synth_chords.md](briefs/synth_chords.md), section 5, are missed after the ladder. Six tools are expected to miss the goal at first | Fewer players per note first, then fewer voices for that tool or that preset, and the window says how many. Faster engines in wave 5 |
| Programs refuse or misread extra outputs or a note input | The probe | They are left out for good, or a second plugin beside the first |
| The players of wave 2 take longer than thought and hold up the reference | Half of the wave gone, rosin not done | Late starts and stops only; chairs and seats go to wave 5 with a new checksum |
| The machinery takes longer than thought, and everything waits for it | Wave 3 gate missed twice | 34 tools need no modes. They can move and ship without it |
| Live behaves differently from our test hosts | Value text, gap, Racks | 8.4 |
| Loops from our own engines sound dead under a held chord | The twelve sounds of wave 3. By the measure, loops of 8 s with changing places are as lively as the live engine [measured] | One layer is always live; the brief has a stop rule |
| 54 tools are more to draw, write and test than 35 | Slot 5a overruns | Hold tools back in the order of section 3 |
| The big move collides with open work | Conflicts | Nobody else works during it; the script can be run again from the tag |
| A set with many tools runs out of power | Load table | Only one engine exists per tool, except in Layer Synth, Multi FX and the chains |
| 2,277 presets and nobody finds anything | The test with five people | [FINDING_SOUNDS.md](FINDING_SOUNDS.md). Favourites and kits first |
| Berth's method, and rows that loop with different lengths, may touch patents | Open since before; report 30 | Read the claims before a release, or leave the mode out. No such rows in Layer Synth |
| Plain names cannot be protected and are hard to find on the web | - | Accepted by the owner. "Openata" carries the search |

## 12. The questions, answered

**Answered by the owner on 28 December 2026, worked out in the design round of the same day.**

| # | Question | Answer | What became of it |
|---|---|---|---|
| 1 | Are the homes of the eight unmentioned plugins right? | Yes: "Happy with where you place all the stuff" | Four homes changed since, because of answer 2: section 2 |
| 2 | Shall FM Synth be a tool of its own? | Yes, if its knobs differ; two are fine; "think a little bit more openly" | **FM Synth** for chords and **FM Bass & Drums** for one hard sound: five of eight knobs differ. The same rule applied to all gave 54 tools |
| 3 | May Groovebox be called Step Synth? | "Whatever you think is more appropriate" | Step Synth |
| 4 | One hour with Live and the Push? | Yes, on 29 December | Wave 0 |
| 5 | Shall Synth Lite wait until it can play chords? | "A synth should definitely have chords" | Synth Lite now has 24 voices, 17 chord shapes and Last Held |
| 6 | "Openata Drive Lite" or "Drive Lite (Openata)"? | Decided after the test on the Push | Open until then |

**New points to look at. Nothing waits for them; without an answer the plan stands.**

| # | Point | As planned |
|---|---|---|
| 7 | Bass Synth and Lead Synth leave the family "Synth" that you named | Yes, each its own tool. Lead Synth is one gliding line from string to singer; a critic would call it "Glide Lead". The hard classic lead is in Synth |
| 8 | 54 names. Too many? | Keep them; 16 in the first folder. Otherwise hold back in the order of section 3 |
| 9 | "Layer Synth" as the name of the large film instrument | Yes. Reasons in its brief |
| 10 | "Chords of any number": 32 notes as the ceiling, 16 in Layer Synth at first, 8 or 12 in four tools | Yes, and every window says its number |
| 11 | New first pages: Organ, EQ, Drum Kit, Lead Synth, Layer Synth (section 3) | Yes |
| 12 | Pads start on **Hand** (a weak finger is helped by the strongest) in Layer Synth and String Machine, everything else on **Each** | Yes, until your hands say something else |
| 13 | Side starts **Off** on drums | Yes, until the day with Live |
| 14 | The first release waits for the 60 film sounds but not for FM Bass & Drums, Multi FX and Sampler | Yes |
| 15 | Spectral Ducker and Spectral Gate stay modes, as you agreed, although they cost a short gap at the change | Yes, unless the gap is long |

## 13. What the critics said

This is the first pair, about the plan with 35 tools. The second pair, a composer and an engineer with 38 points about the plan with 54, is answered in [DESIGN_ROUND.md](DESIGN_ROUND.md), section 7.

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

**Checked by script today, on the present file and against the source code of today** ([check2.py](evidence/rebuild/scripts/check2.py), exit code 1 if there is a fault): all 70 plugin folders and all 48 Max device folders appear exactly once; each of the 1,573 old controls has a place, in a slot or in `window_only`, and outside the three chains exactly one; no tool has more than 63 host controls except Step Synth (64); all host names within a tool differ and have at most 16 letters; no idle knob carries the name of a control the mode has elsewhere; no empty page inside a mode; every mode has at least 6 live knobs on page 1 and at most 2 with another meaning; every instrument has the same page Touch; every Rack macro leads to a control that exists and has a host slot; every Rack opens with a preset that exists; no Rack only repeats a tool name; all preset ids are unique; all 217 kit entries find their tool and preset; kind and number of entries of every control agree with the source; latency and sidechain agree with `load.csv` and the source; no two tools share a name or an id; no word of a maker in names and search words; the tables here, in the briefs and in PUSH_GESTURES.md say the same as `tools.json`.

**The script was rewritten in the second round.** A critic had shown that it passed 13 of 16 planted faults and gave exit code 0 even when it printed FAIL. Now it ends with exit code 1, reads the controls from the source at every run instead of from a snapshot, counts everything it finds, and compares the documents. `check2.py --test` plants 34 faults in a copy and must find each one. All 16 rules that changed stand at its top. Two were loosened on purpose: a difference of latency counts from 96 samples instead of 32, and Volume Shaper may change its mode by automation.

**It had been changed before on 28 December, because the rules changed.** Seven points: engines inside Layer Synth count as placed; the tool with 64 controls is Step Synth; the rule for page 1 is new; the page Touch and the chord controls are checked; the rules for Racks are new; chain Racks and light devices are checked; `start_here` is checked. `make2.py` made the earlier `tools.json` and no longer fits; the file is edited directly from now on.

**Not checked:** anything in Live, Max or on a Push. No line of the new core has been compiled, nothing was rendered for this plan, nobody has listened. How long engines take to build, their memory. The 169 conversions are designed, not written. The search test counts names, it does not ask people. Whether 54 names feel shorter than 35: only the test with five people can say. Whether Live takes extra outputs or notes into effects. Loads above today's voice counts are straight lines from 1 and 8 notes. Trademark registers and Berth's patent question.
