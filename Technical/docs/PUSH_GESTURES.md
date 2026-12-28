# What a finger does

One vocabulary for all 54 tools, on Push and on every other pad or key that feels more than on and off. Written on 28 December 2026. It rests on [report 34](../../Inputs/research/34_push_gestures.md) and on three designers and two critics ([DESIGN_ROUND.md](DESIGN_ROUND.md)).
**Nobody here has a Push. Every number in sections 2 to 5 without a mark is an [estimate] until the first hour of section 7.** Other marks: [measured], [read] in our code or in a report, [memory].

## 1. Eight words

Same names, same order, same place in every window, in the manual and on the Push.

| Word | The hand | Start in every instrument | Can become |
|---|---|---|---|
| **Velocity** | hits hard or soft | louder and brighter | depth 0 to 100 % |
| **Press** | leans on a held pad | more of what this tool does best. Never quieter than without | up to 8 words, -100 to 100 % |
| **Slide** | moves up or down | the colour of this note | up to 8 words, -100 to 100 % |
| **Side** | moves left or right | pitch of this note | Pitch, Vibrato, Tone, Pan, one of the tool's own, Off |
| **Strip** | glides along the touch strip | pitch of all notes, 2 semitones | 0 to 24 semitones, or any knob through Movement |
| **Wheel** | turns a wheel; on Push the strip in wheel mode | vibrato, 50 cents at the top. Organ: rotor. Layer Synth: once moved, it sets how much plays, 0 to 100 % | any knob through Movement |
| **Pedal** | steps on it | holds notes | Hold; Hold what is down now; Off |
| **Release** | lifts fast or slowly | nothing at the usual value. Fast: half the release time. Slow: double | Off |

**One page Touch**, in the host uncut, on Push eight knobs in a row: **Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers.** Strip, Wheel, Pedal, Release and "Slide from" stand in a small panel of the window, the same everywhere. They are not host controls. In every instrument Rack the macros 9 to 16 are this page, so a hand finds it without opening the device.

**Controllers, the same in every instrument:** 1 (wheel) and 2 (breath) do the job of the Wheel; **11 (expression) is level only, down to silence**; 64 is the pedal, half ways included; 66 and 67 hold and soften.

**One order in every menu.** First the tool's own, which is the start value. Then the common words, as far as the engine has them: **Brightness, Swell, Vibrato, Pitch** for Press; **Brightness, Vibrato, Level** for Slide. Then more of the tool's own. **Off** comes last in the window. The list has 8 places; a word added later takes a free place, so nothing in a song moves.

## 2. Curves, dead ways, speed

| | Press | Slide | Side as pitch | Side as something else |
|---|---|---|---|---|
| Dead at the start | below 5 % | 8 % of the pad's height around where the finger landed, about 1 mm. **12 %, about 1.5 mm, with three or more notes held.** Never more than 40 % of the way that is left | none of ours. Push has its own setting, In Tune Width | 0.15 semitones; 0.3 when three or more notes are held |
| Full | at 90 % | half a pad away, or at the edge if that is nearer, **but at least 20 % of the pad away**. Up and down each have their own way | what the host sends | 2 semitones |
| Rise, half of the way | 8 ms | 8 ms | 3 ms | 8 ms |
| Fall | 35 ms | 8 ms | 3 ms | 20 ms |
| After lifting | frozen | frozen | frozen as soon as another note takes the channel | frozen |

| **Curve** (for Press) | Shape | For |
|---|---|---|
| Soft | power 1.0 | small hands, large chords |
| **Normal** | 1.5 | start |
| Firm | 2.2 | drums, loud players |
| Slow | 1.5, up in 120 ms, down in 400 ms | pads, films |
| Stay | 1.5, holds the highest value and **sinks towards the finger, half of the way in 6 s** | a chord that shall stand loud without effort, and can still get softer |

- **Slide counts from the finger or from the pad.** Colour, level, vibrato: from where the finger landed, so that a chord struck at uneven heights starts even. Places (bow, pluck, strike, start of a recording): from the edge of the pad, because the place *is* the message. The tool knows which is which; the window has one switch, "Slide from: Finger, Pad".
- **A finger that lands high** has little way left. Landing at 0.9 of the pad and going to the edge gives 37 % of the upward range with this rule; with half a pad as the only measure it was 5 % [calculated].
- **Side and tunings.** The bend that is there when a note starts is its tuning and stays pitch. Only what comes after it is the gesture.
- **Release:** 0 and 64 both mean "not known" and change nothing. A choke is not a fast lift.
- A finger that trembles 2 % moves nothing by more than 0.2 dB.

## 3. Every tool

**Bold** = start value. *Italics* = a word the engine does not have today and that must be written; all others exist. Where a word only gets a new name, the old one stands beside it. Off is in every list and not repeated. The script `check2.py` compares this table with the lists in the source.

**Five tools get another start value than today:** Drum Kit and Kick (Longer instead of Roll: every firm hit started a roll), Plucked Strings (Shimmer instead of Bend: leaning on a chord put it out of tune), Step Synth (Brightness instead of Stutter: a full press made it 9.8 LU quieter [measured by designer 1]), Vector Synth (Side and Slide are the map). Old presets keep the old choice; it is written into them.

### Instruments

| Tool | Press | Slide | Side, the tool's own |
|---|---|---|---|
| **Synth**, Analogue | **Brightness**, Swell, Vibrato, *Pitch*, Detune | **Resonance**, *Brightness*, Vibrato, *Level*, Pulse width, Cross mod | *Detune* |
| Synth, Phase | **Distortion**, Swell, Vibrato, *Pitch*, Resonance, Ring | **Blend**, Distortion, *Vibrato*, *Level*, Resonance | *Detune* |
| **Bass Synth** | **Open**, Swell, Vibrato, *Pitch*, Growl | **Resonance**, Cutoff, *Level*, Decay, Wave | *Cutoff* |
| **Lead Synth** | **Volume**, *Brightness*, Swell, Vibrato, *Pitch*, Vowel | **Vowel**, Tone, Vibrato, *Level*, Air | *Vowel* |
| **Wavetable Synth** | **Position**, Brightness, Swell, Vibrato, *Pitch*, Warp | **Warp**, *Vibrato*, *Level*, Position, Resonance | *Position* |
| **FM Synth** | **Brightness**, Swell, Vibrato, *Pitch*, Growl, Clang | **Harmonics**, Brightness, Vibrato, *Level*, *Strike* | *Detune* |
| **FM Bass & Drums** (new) | **Growl** (bass), **Longer** (drums), Swell, Pitch, Wobble depth, Roll | **Vowel** (bass), **Ratio** (drums), Filter, Wobble rate, Noise | **Off** at first in drum sounds; Wobble depth |
| **Vector Synth**, Corners | **Brightness**, Swell, Vibrato, *Pitch*, South to north (today "North"), Path speed | ***South to north***, Brightness, *Level*, West to east (today "East"), Path size, Detune | **West to east** |
| Vector Synth, Terrain | **Path size** (today "Size"), Loops, Swell, Vibrato, *Pitch*, South to north (today "North") | ***South to north***, Loops, *Level*, West to east (today "East"), Erosion, Path size (today "Size") | **West to east** |
| **Additive Synth** | **Brightness**, Swell, *Vibrato*, *Pitch*, Formant, Blur, Stretch | **Formant**, Brightness, *Level*, Blur | *Stretch* |
| **Chip Synth** | **Vibrato**, Swell, *Pitch*, Shape, Octave jump | **Shape**, *Vibrato*, *Level*, Crush, Pitch | *Crush* |
| **Granular Synth** | **Bloom**, *Brightness*, Swell, Vibrato, *Pitch*, Position | **Position**, Tone, *Level*, Grain size, Sparkle | *Position* |
| **Drone Synth**, Drone | **Push**, Tone, Swell, Vibrato, *Pitch* | **Tone**, *Level*, Cross, Detune, Feedback | *Cross* |
| Drone Synth, Chaos | **Edge**, Cutoff, Swell, Vibrato, *Pitch*, Bite | **Bite**, Cutoff, *Level*, Branch, Edge | *Branch* |
| **Wind & Rain** | **Storm**, Swell, *Pitch*, Downpour, Focus | **Colour**, *Level*, Focus, Ring, Wind to rain | *Focus* |
| **Layer Synth** (new) | **Dynamics**, Brightness, Swell, Vibrato, Pitch, Motion | **Tone**, Vibrato, Level, Air level, Blend | Air level |
| Its old engines Multi and Moving string | **Dig in**, Brightness, Swell, Vibrato, Texture, Structure; **Push**, Brighten, Swell, Vibrato, Storm | **Structure**, Brightness, Texture; **Place**, Filter, Scan path | none. Only in sounds with "Plain" on |
| **Sampler** (new) | **Swell** from soft to hard recordings, Brightness, Vibrato, Pitch, Repeat in time | **Start**, Brightness, Vibrato, Level | Start |
| **Electric Piano** | **Growl**, Swell, Tremolo, *Pitch*, Hold, Mute | **Pickup** (today "Offset"), Tremolo, *Level*, Bell | *Tremolo* |
| **Organ** | **Open bars**, Swell, *Pitch*, Rotor, Growl | **Rotor**, *Level*, Open bars, Growl | *Rotor* |
| **String Machine** | **Brightness**, Swell, Vibrato, *Pitch*, Octave, Tremolo | **Octave**, Brightness, Vibrato, *Level*, Tremolo | *Tremolo* |
| **Strings** | **Lean**, Swell, Vibrato, *Pitch*, Tremolo | **Bow place** (today "Position"), Vibrato, *Level*, Bow force, Tremolo | *Tremolo* |
| **Plucked Strings** | **Shimmer**, Swell, Pitch (today "Bend"), Tremolo, Mute | **Buzz**, *Level*, Strum, Mute, Pluck place (today "Place") | *Pluck place* |
| **Winds & Brass** | **Blow**, Swell, Vibrato, *Pitch*, Growl | **Lip**, Vibrato, *Level*, Mute, Air | *Growl* |
| **Voice Synth** | **Sing out**, Swell, Vibrato, *Pitch*, Breath | **Tongue**, Vibrato, *Level*, Throat, Nose | *Throat* |
| **Bells & Mallets**, Struck | **Bow**, Brightness (today "Brighten"), Swell, Pitch (today "Bend"), Damp | **Strike place** (today "Position"), Brightness, *Level*, Shape, Decay | *Strike place* |
| Bells & Mallets, Bowls | **Rub**, Swell, *Pitch*, Mallet, Water | **Mallet**, *Level*, Water, Beat, Turn | *Water* |
| **Drum Kit** | ***Longer***, Pitch, Roll, Damp | **Place**, *Level*, Length, Pitch | **Off** at first; *Place* |
| **Kick** | ***Longer***, Pitch, Drive, Roll, Damp | **Decay**, *Level*, Click, Pitch | **Off** at first; *Click* |
| **Hand Drums** | **Palm**, Pitch (today "Bend"), Roll, Rub, Damp | **Place** (today "Stroke"), *Level*, Pitch (today "Bend"), Damp | **Off** at first; *Place* |
| **Step Synth** | ***Brightness***, Swell, Stutter, Dive, Half speed, Crush | **Tone**, *Level*, Shape, Repeats | *Half speed* |

Notes.

- **Side starts as pitch everywhere except in Vector Synth and in drums.** In Vector Synth the strip still bends, and Side can be set to Pitch. In Drum Kit, Kick, Hand Drums and the drum sounds of FM Bass & Drums it starts **Off**: a drum on a pad wanders when a finger rocks, and it is not sure that left-right reaches a plugin on the pad of a Drum Rack at all. Ableton says for Push that the instrument on the pad must be set to receive MPE [snippet, [release notes](https://www.ableton.com/en/release-notes/push-12/)]; an older thread says bend per note does not get there [snippet, [forum](https://forum.ableton.com/viewtopic.php?t=243903)]. The day with Live tells.
- **Roll** begins at 35 % pressure and after 120 ms. Longer: pressing lets the drum ring on, up to three times as long; it never cuts it.
- Side in Vibrato: the way from the middle is the depth. A finger that rocks by itself makes its own vibrato with Side on Pitch, without any setting.
- Lead Synth and Kick have one voice; Bass Synth starts with one. The newest finger plays, the strongest one presses.
- Drums on Push: one Drum Rack with one copy per pad. Then each pad has its own eight knobs [read; not tried with our plugins]. With one Drum Kit on all pads, its knob 1, **Pad**, chooses the drum the next knobs work on; the window has a switch "Pad follows the pad you strike", off at first.
- **Layer Synth:** each finger moves its own note. The low layer follows the finger on the lowest note, the Pulse layer the strongest finger. The melody finger does not swell the bass.
- **In key 3 and In key 4** (chord control): a finger that moves sideways takes every note along its own step of the scale, not all by the same way ([synth_chords.md](briefs/synth_chords.md), section 3).

### Effects

An effect hears no notes. Two ways lead a finger to it.

1. **"Effect pads", a new mode of the Max device Pad Pressure** (today Dig, which already turns pressure into control [read]), on its own MIDI track. Size S to M, wave 5a: 16 pads, each tied to one macro of a Rack or one knob of a tool. Press = how far. Lifting = back, in a time you choose. A double tap leaves it there. Slide = the second knob.
2. **Notes into effects**, only in Filter, Stutter, Vocoder, Resonator and Multi FX. Programs fix the inputs of a plugin when they load it, so the note input is **declared in the first release or never**, and only if the probe shows that Live takes an effect that hears notes ([REBUILD.md](REBUILD.md), 8.4). What the notes do may come later. Until the probe has spoken we promise nothing.

| Tool | Press | Slide | Double tap |
|---|---|---|---|
| Drive | Drive | Tone | stays |
| Clipper | Drive | Tone | stays |
| Tape & Lo-fi | Wobble | Tone | stays |
| Guitar FX | Gain | Tone | stays |
| Filter | Cutoff | Resonance | stays |
| Reverb | Mix | Tone | freeze, where the mode has it |
| Freeze | Freeze on and off | High cut | stays |
| Delay | Feedback, at most 95 % | Tone | holds the loop |
| Chorus & Phaser | Depth | Rate | stays |
| Rotary Speaker | Speed | Drive | stays |
| Volume Shaper | Depth | Length | stays |
| Stutter | Division: harder = shorter | Pitch | stays |
| Harmony | Mix | Formant | stays |
| Frequency Shifter | Shift | Feedback | stays |
| Vocoder | Mix | Formant | holds the chord |
| Resonator | Mix | Brightness | strings ring on |
| Granular FX | Density | Position | freeze |
| Multi FX | Push | Tone | stays |
| Multiband Compressor | Depth | none | stays |
| EQ, Compressor, Ducker, Gate, De-Esser, Limiter, Transient Shaper, Utility, Meter | knobs only | | |

**Note devices** (Chords, Arpeggiator, Strummer and others): what a finger does goes to every note it makes, unless the player gives the finger another job there.

## 4. Whose finger counts

What belongs to one note always follows its own finger. **Fingers** decides about everything that notes share, and about chords.

| Word | Meaning | For |
|---|---|---|
| **Each** (start) | Each finger moves its own note. What all notes share follows the strongest | nearly everything; a line that leans out of a chord |
| **Hand** (start in Layer Synth and String Machine) | Each note takes the larger of its own finger and 60 % of the strongest | pads. The little finger presses with much less comfort than the thumb: 3.6 against 6.7 of 7 [read, report 34]. Weak fingers do not leave thin notes |
| Strongest | The strongest finger moves shared things only; notes stay still | rotor, room, Movement |
| Average | The mean of the fingers that are down | slow pads |
| Together | The strongest finger moves all notes alike | the whole hand bends |

| Notes held | What happens |
|---|---|
| 1 | Full depth |
| 2 to 15 | Each its own, with full depth, loudness too: up to 6 dB for its note. **The sum** may rise by what one full finger brings, at least by 3 dB; only what goes beyond is taken off, from all notes alike. One finger of ten speaks, ten do not overload. Swell stands outside this rule: it is the way from silence, 13 to 14 dB |
| 16 and more | Two notes share a channel; the older one keeps its last position. The help line says "from the 16th note on, older notes stand still" |
| A chord from one pad | All its notes follow that finger |
| Held by the pedal | Keep the last position of their finger; they never listen to a new one |

- "Strongest" compares pressure after the curve. Another finger must be 5 points stronger to take over, so two equal fingers do not fight.
- The strongest value falls with 35 ms, so a chord that loses its strongest finger does not jump.
- The voices under all this: [synth_chords.md](briefs/synth_chords.md).

## 5. Each note its own movement

Today a chord with Movement wobbles as one block, because movement is one set for all notes [read]. Changing 27 engines would be needed to give each note its own.

**The trick: the movement moves the finger, not the knob.** Each new note gets its own slow wave, row or drift, with its own starting point. The value is added to the press, slide or side of that note before the engine sees it. Nearly all engines follow these three values per note already.

- New targets in Movement: **Press of each note, Slide of each note, Side of each note**. A switch: **Same start, Each its own.** The starting points come from a fixed row of numbers, so an export sounds like the performance.
- It gives a pad in which every voice opens at its own time; slide colours on a Push 1 or 2, which feel no slide [read]; life in clips drawn with the mouse.
- Side is limited to 50 cents here. Dead ways and curves do not apply to it.
- Drone Synth and Step Synth share one sound among all notes. There the movement of the strongest finger's note counts.
- Work: M, in one file, and all 29 engines gain. Depth 0 must give identical samples.

## 6. What it needs in the code

Paths from `Technical/`. All lines read again on 28 December, the last time at 07:30 UTC. **Other teams are changing these files at this moment. When a line has moved, the name in brackets counts.**

### Wrong or missing

| # | What | Where | What the player notices | Team |
|---:|---|---|---|---|
| 1 | Bend goes on after lifting, also when a new note has the channel | `crates/ct-core/src/touch.rs:101` (`Finger::follow`) | Ringing notes slide away with the next finger [measured] | Fingers |
| 2 | Values are stored by key, one channel per key | `touch.rs:8-15`, `:41-45`, `:61` (`both`) | Same note on two pads: the later pad wins [measured] | Fingers |
| 3 | Slide is absolute | `touch.rs:77` (`slide`), `:92` (`start`) | Sounds differ with MPE on and off [measured] | Fingers |
| 4 | No curve, dead way, slower fall, strongest or average | whole of `touch.rs` | A resting hand changes the sound | Fingers |
| 5 | Speed of lifting is thrown away | `touch.rs:58` (`Note::Off`) | Lifting does nothing | Fingers |
| 6 | Only controller 1 is heard; 2, 11, 64 in between, 66, 67 are not | `touch.rs:53` | No breath, no expression pedal, no half pedal | Fingers |
| 7 | Every message of a finger cuts the block | `crates/ct-core/src/engine.rs:521-545` (`while pos < total`, up to `let n =`) | A moving chord costs up to 5 times as much [measured] | Fingers |
| 8 | Instruments never rest | `engine.rs:597` (`rest`, `let may`) | Silent instruments cost load | Fingers |
| 9 | Movement knows no Side, Strip, Release, Pedal, or number of fingers | `crates/ct-core/src/movement.rs:27-41` (`Source`), `:45` (`all`) | Left-right cannot move a knob | Fingers |
| 10 | Movement takes slide from the last message of any finger | `movement.rs:440` (`Note::Timbre`) | In a chord the knob jumps between fingers. Pressure is right already: `:452` (`press`) takes the hardest | Fingers |
| 11 | Voices are found by note number | `crates/ct-dsp/src/synth.rs:488` (`poly_on`), `:519` (`note_off`) | The first of two pads that lifts ends the note [measured] | Fingers |
| 12 | The oldest note goes first | `synth.rs:503` (`victim`) | In a rolled chord that is the bass | Fingers |
| 13 | Bend range fixed at 2 and 48 semitones; the setup messages of the controller (RPN 0 and 6) are not read | `crates/ct-plugin/src/audio.rs:313` (`read_note`, `0xe0`) | Controllers with 24 semitones play wrong notes; the strip cannot dive an octave. The Max module reads them already [read] | Host |
| 14 | A choke counts as the fastest possible lift | `audio.rs:284` (`NoteChoke`) | With release speed on, a choke would sound wrong | Host |
| 15 | Our note plugins turn pressure per note into pressure for the channel | `audio.rs:325` (`write_note`) | A chord behind them loses its fingers | Host |
| 16 | Thirteen instruments do not hear the wheel | no `touch.wheel` in `plugins/{anvil,bowl,hollow,mist,nettle,palm,pixel,rudiment,tether,thud,tine,weather,zither}/src` | The strip in wheel mode is dead | wave 2 |
| 17 | Eight voices in sixteen instruments | `const VOICES` in `plugins/{anvil,bowl,compass,loom,mist,mosaic,orbit,pixel,reed,rosin,satchel,tether,thicket,vowel,weather,zither}/src` | Notes go missing in large chords | wave 2 |
| 18 | The test for pressed chords has four keys, and one pressure for all | `crates/ct-test/src/lib.rs:226` (`pressed`) | Large chords are never tested | Fingers |
| 19 | Racks: macros only for the first device; exactly one chain | `crates/ct-loader/src/rack.rs:161`, `:268` | Needed for chain Racks | Host |
| 20 | Racks show 8 macros, though the file has 16 places | `rack.rs:169` (`mapped`), `:170` (`NumVisibleMacroControls`), `:211`; places: `frame.rs:37` (`MACROS`) | The page Touch is not on the front of a Rack | Host |
| 21 | An instrument hands out one sum of all notes | `engine.rs:153` (`trait Processor`) | Nothing behind the engine can follow one finger. Layer Synth needs it | Fingers |
| 22 | All controls go to the host; more than 64 are refused | `crates/ct-plugin/src/main_thread.rs:217` (`count`), `crates/ct-test/src/lib.rs` | Side, Curve, Fingers and the chord controls have no place to be saved | Host, first job of wave 1 |

**Done since report 34** [read]: Racks of instruments switch MPE on (`crates/ct-loader/src/frame.rs:35`; in Live unproven). Movement goes on after a restart (`engine.rs:280`). The repaired wrapper for VST3 is built in by `scripts/bundle.py`. Nine Max instruments read all gestures through one module (`m4l/builder/play.py`), with the menus Off, Pitch and their own words.

### To build

| # | What | Size |
|---:|---|---|
| 1 | **A list of up to 128 fingers** in `touch.rs`: key, channel, bend at the start, bend, press, slide, landing point, down or not, owner of its channel or not. A voice keeps the number of its finger. Curve, dead ways, falls, freeze, strongest, average, Hand, count: once, here. Also the sum rule of section 4 and the headroom from the fifth note on | M |
| 2 | Expression messages wait for the next step of 32 samples; notes stay exact | S |
| 3 | The page Touch as a shared block: 8 controls, two lists of words per engine. Today's `press_to`, `press`, `slide_to`, `slide` keep their ids | M |
| 4 | A script that writes the old choice into 2,277 presets **by its word**, then puts the new order in. Afterwards every preset plays the same with a finger as before, except for curve and dead way | S |
| 5 | Side, Strip, Release, Pedal and Fingers as sources; "of each note" as targets (section 5) | M |
| 6 | Bend ranges, setup messages, controllers, release speed, pressure per note on the way out | M |
| 7 | A finger picture in every instrument window: one dot per finger, how hard, where, how far. And the last 20 messages behind it | M |
| 8 | The help line. If pressure comes, but never anything on channels 2 to 16: **"Left-right and up-down do not arrive. Right-click this device's title bar and choose Enable MPE Mode."** | S |
| 9 | Wheel in the thirteen, new words (italics above) in every engine | S each |
| 10 | Match the Max gesture names and menu order to this table. The Lite instruments now follow the first eight knobs in `tools.json` where the controls correspond. Check the effects next | S |
| 11 | The strip: one function per voice and 32 samples, before the voices are added ([synth_chords.md](briefs/synth_chords.md), section 2) | M |
| 12 | "In key" chords bent along the scale | S |

**Order:** 2, 1, 11, 3 and 6 in wave 1, then the five instruments of the first pack. The coordinator runs script 4 **once, before the voice teams of wave 2 start**, because it writes into the same `presets.json` files they own. Then the other 24 instruments. **All of it before the reference recordings are taken**, because dead ways and curves change how old presets answer to a finger.

## 7. The first hour with a Push: ten questions

They belong to the day with Live ([LIVE_DAY.md](LIVE_DAY.md)). Use Vesper and Tine, then the Max device Synth Lite.

| # | Try | Write down | Decides |
|---:|---|---|---|
| 1 | Touch the strip with MPE on. Press a pad with MPE off | Channel of the strip; pressure with or without note numbers | 6, 13 |
| 2 | Load one of our plugins fresh, move a finger sideways. Then switch MPE on | Do neighbour pads play before? Not after? | The help line, Racks |
| 3 | One pad to the right, In Key and Chromatic | Semitones | Full way of Side |
| 4 | Lift slowly, lift fast | Release values other than 0 and 64? | Whether Release exists on Push at all |
| 5 | Lower edge, middle, upper edge; the lightest and the firmest press that feels natural | Values | Dead ways, full at 90 % |
| 6 | Notes one after another with long tails | After how many does a channel come back? | How often row 1 above is heard |
| 7 | The Live device Chord in front, 16 and 20 notes | Channels | Section 4 |
| 8 | Same note on two pads | One or two notes in the clip | Row 2 |
| 9 | A chord of five, held 15 seconds | How far pressure sinks | Curve "Stay", start of "Slow" |
| 10 | One of our instruments on a pad of a Drum Rack, Enable MPE Mode on. Rock and slide the finger. Then the same instrument inside an Instrument Rack on that pad | Does Side arrive? Slide? | Whether Side may start on for drums |

Then by feeling, one word each: is Side too nervous in a chord? Is Press too slow? Does the hand find Slide without looking? Do the weak fingers of a chord sound thin?

## 8. Numbers to pass

| Test, for every instrument | Pass |
|---|---|
| One finger of ten presses, slides, moves sideways, Fingers on Each, at velocity 0.7 **and 1** | Its note changes by at least 3 dB in its own band; the other nine by less than -60 dB. The guard takes at most 3 dB, and the report says how much |
| Ten fingers pressed fully, Press on loudness | The sum rises by 3 dB ±0.5 |
| Press from 0 to full in 8 equal steps | At least 6 steps heard (1 dB or 5 % of spectral centre); none more than twice the mean; **never quieter** than without |
| Finger lands at 0.1, 0.5, 0.9 of the pad and stays | Same sound within 0.5 dB, except for places |
| Finger lands at 0.8 and goes to the edge | The full effect of Slide |
| Lift a note, start another on its channel, bend it an octave | The tail moves by less than 1 cent |
| Same key on two channels, lift one | The note goes on |
| Rise of press, slide, side | Half of the way within 15 ms |
| Side 50 cents, one note of five | That note 50 cents ±1, the others 0 ±1 |
| Strip, wheel, pedal | Each changes the sound, or the manual says why not |
| Controller 11 at 0, in every instrument | Below -60 dB, without a click |
| Every word in every list | Changes the sound with the start sound, or it leaves the list |
| Set every menu, save, load, choose the old presets | Same words; no preset changes its choice |
| Together, Average | All notes within 1 cent and 0.5 dB of one another |

Listening, by a person: five chords of five notes. In each, one finger is pressed. "Which note?" At least 4 of 5 right.

## 9. Not planned

- **Taking over the pads by script.** Melodic pads cannot be reached that way [read].
- More than 8 words per list, or a dead way of our own on pitch: two in a row feel like a loose string.
- A gesture that chooses presets while playing. The Sound knob is a question of its own ([FINDING_SOUNDS.md](FINDING_SOUNDS.md), section 5).
- "Press adds notes" and other rules that play notes: later, in the free places.
- Reading Live's scale in a plugin: Push keeps Side in tune by itself.
