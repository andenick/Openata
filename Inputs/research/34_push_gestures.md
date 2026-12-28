# 34. What hands can do on Push, and one gesture vocabulary for every tool

Written 28 December 2026. Builds on `01_platform.md`, `05_max_for_live.md`, `14_live_native_integration.md` and `Technical/tools/vst3_mpe_host/README.md`.

**Marks.** [measured] = I ran something here. [read] = I read the source or our code. [snippet] = I saw only a search digest of the page. [memory] = not checked. [estimate] = my own conclusion, count or proposal.

**Nobody here has Live, Max or a Push.** ableton.com refused direct access, so most facts about Push 3 are [snippet]. Section 7 lists what to try on the real machine first.

## 1. Ten lines that matter most

1. **Four gestures per finger, three for everything.** Each pad of Push 3 gives velocity, pressure, left-right and up-down. The touch strip, one pedal and the knobs act on all notes. Push 1 and 2 give only velocity and pressure per pad.
2. **Without MPE mode a VST3 plugin loses two of the four.** Live drops left-right and up-down, and a sideways move plays the neighbour pad instead. A VST3 plugin cannot tell Live that it supports MPE, so the player must switch it on or load a Rack.
3. **On a Push 3 without a computer only our Max versions run, and 6 of those 8 instruments ignore pressure, left-right and up-down.** Only Tine M and Rudiment M are built for it.
4. **One vocabulary, eight words:** Velocity, Press, Side, Slide, Strip, Wheel, Pedal, Release. Same meaning in every tool: harder = louder and brighter, Press = more, Side = pitch, Slide = tone, Strip = pitch of all, Wheel = vibrato, Pedal = hold.
5. **Side is the gap.** 29 of 29 instruments have Press to and Slide to. None lets the player choose what left-right does. It is always pitch.
6. **Slide is measured from the pad's edge, and should be measured from where the finger lands.** Today a finger in the middle starts at 0.50, so the same preset sounds different with MPE on and off.
7. **Eight voices in 16 of 29 instruments are too few.** A chord of 10 loses its two lowest notes, a chord of 20 loses twelve. Standard should be 16, and 32 where the engine is light.
8. **Two faults ruin chords today.** A released note follows the next finger that gets its channel, by up to the full bend. The same note on two pads is one voice, so the first finger to lift ends it for both.
9. **15 fingers is the limit of MPE.** From note 16 on, two notes share a channel and move together. Rule: the older note freezes, the newer one is played.
10. **Fingers can hold 6 to 8 steps of pressure, are least steady when light, and wander 0.5 to 1.5 mm.** So: a small dead zone, a curve that is gentle at the start, quick up (8 ms), slow down (35 ms). None of this exists in our code yet.

## 2. What each Push can sense

### 2.1 Overview

| Gesture | Push 3 | Push 2 | Push 1 | Mark |
|---|---|---|---|---|
| Pads | 64, each senses position | 64 | 64 | [snippet] 1, [read] 2 |
| Velocity | 1 to 127 | 1 to 127 | 1 to 127 | [read] 2, [memory] for Push 1 |
| Release velocity | unknown | **always 0** | unknown | [read] 2 |
| Pressure per pad | yes | yes, off by default in the hardware | yes | [snippet] 3, [read] 2 |
| Left-right per pad | yes | no | no | [snippet] 1, 3 |
| Up-down per pad | yes | no | no | [snippet] 1, 3 |
| Touch strip | bend or mod wheel | bend or mod wheel | yes | [snippet] 1, [read] 2 |
| Encoders over the display | 8, touch-sensitive | 8, touch-sensitive | 8, touch-sensitive | [read] 2, [snippet] 1 |
| Other encoders | volume, swing and tempo, jog wheel that turns, presses and nudges | tempo, swing, master | tempo, swing, master | [read] 4, [memory] |
| Pedals | 2 jacks, switch only | 2 jacks | 2 jacks | [snippet] 5, [read] 2 |
| CV out | up to 4, from 0 to 10 V | none | none | [snippet] 6 |
| MIDI in and out | 3.5 mm jacks, type A | USB only | USB only | [snippet] 1 |

### 2.2 Pads of Push 3

Setup, Expression [snippet] 1, 7:

| Setting | Choices | What it does |
|---|---|---|
| Expression Mode | MPE (default), Poly Aftertouch, Mono Aftertouch | Applies to the whole Push. A forum post says it cannot be set per track |
| Note Pitch Bend | Auto, On, Off | **Auto: if the device has no per-note bend, moving sideways plays the neighbour pads one after another** |
| In Tune Location | Finger, Pad | Finger: zero bend is where you touched. Pad: zero bend is the middle of the pad |
| In Tune Width | 0 to 20 mm | Small = fast bend (3 mm), large = gradual (15 mm) |
| Slide Height | 10 to 16 mm | The distance that covers the whole range of Slide |

- With In Key the bend stays in the scale. With Chromatic it moves in half steps. A finger can bend from one pad to the next, as on a guitar neck [snippet] 1. How many semitones one pad width gives is not stated anywhere I could read. The likely value is the interval between the two pads: 1 to 2 semitones in key [estimate].
- Sensitivity: Threshold (force needed to trigger), Drive (moves velocities up), Compand (spreads or squeezes them), Range (force for full velocity) [snippet] 1. The defaults were not found.
- Pressure "ramps up" since Push 1.2.22 with Live 11.3.42, so it does not jump in at the start of a note [snippet] 8.
- Firmware 1.4.10 corrected wrong MPE values on the top and bottom rows [snippet] 8. Players need that version or later before they judge our plugins.
- Players report that a very light touch keeps a note alive, and that with MPE they press harder than they mean to [snippet] 9.
- The XYZ layout, the rhythm generator and touch editing of steps work only in MPE mode [snippet] 1.

### 2.3 Pads of Push 2 and Push 1

- Push 2 has a velocity table of 128 entries and three pad settings: regular, reduced, low sensitivity. Pressure is linear from 0 to 127 for the whole Push (the hardest pad wins), or per pad from 1 to 127 along the velocity curve [read] 2.
- Live's setup for Push 2 has poly pressure under Pressure. Push 1 has Pad Sensitivity, Velocity Curve and Aftertouch Threshold (default 80, so 47 real values are stretched to 0 to 127) [snippet] 3.
- **For our tools this means: every preset must be good with velocity and pressure alone.** Side and Slide are extras.

### 2.4 Touch strip

- Hold Select and tap the strip to change between pitch bend and mod wheel. Shift and a slide moves by octaves. Pitch bend is the default on instrument tracks [snippet] 1.
- Push 2 sends 14-bit bend with only 8 bits of real detail (0 to 16320, middle 8192) or CC 1 with 7 bits. It can return to the middle, return to the bottom, or stay. The touch itself is note 12 [read] 2.
- 8 bits over 4 semitones are 1.6 cents per step [estimate]. Bend must be smoothed, never stepped.
- The strip plays bend and wheel only while you play by hand. It does not work so in the melodic step sequencers [snippet] 1.

### 2.5 Knobs and buttons

- An encoder of Push 2 sends about 210 steps per turn, the tempo encoder 18. Touching sends a note on or off [read] 2.
- Shift makes a knob finer. Delete and a touch resets it to its default [snippet] 1.
- A plugin sees only the parameter value. It does not learn that a knob is being touched. Only a Max device can see the touch [read] 4.
- All 176 named controls can be taken over or watched by a Max device or script. **Pads in the melodic note layout cannot:** they go straight to the track [read] 4. So gestures on pads must be solved in the instrument, not in a script.
- Do not take over the jog wheel (it can stay locked until Push restarts) or the encoders (automation and undo break) [read] 4.
- Holding Shift can be watched without taking it over [read] 4.

### 2.6 Pedals, CV and MIDI

- Push 3: Pedal 2 is sustain. Another switch is record, and a double tap is New. **"Expression pedals do not work with Push 3"** [snippet] 5.
- Push 2 can read expression pedals (10 to 300 kilo-ohm, for example as CC 11), but only after a setup message that is lost at power-off [read] 2. Defaults are CC 64 on the right jack and CC 69 on the left.
- An expression pedal can still arrive over a USB or MIDI pedalboard. One player reports that a USB MIDI adapter works at Push 3's USB port [snippet] 9. So CC 11 is worth reading.
- CV: up to 4 outputs, 0 to 10 V, 12 bits, off by default. They are the audio outputs 5 to 8 [snippet] 6. A plugin or Max device could send a gesture there as audio. I found no player who asks for it. Not a goal for version 1 [estimate].

### 2.7 Push 3 without a computer

- i3-1115G4 with 4 threads, 8 GB, 44.1 kHz, 128 samples, about 8.7 ms in all [read] 4.
- VST3 and AU plugins do not run there. Max devices do [memory]. The same script works on both [read] 4.
- Our eight Max instruments (Anvil M, Bend M, Hearth M, Hollow M, Nettle M, Rudiment M, Thud M, Tine M) are what a player gets there. `Technical/m4l/builder/device.py:636` marks a device as MPE only if it is a raw MIDI effect. **Tine M and Rudiment M set the mark themselves. The other six read notes, velocity and at most one bend for all notes** [read].

## 3. How gestures reach a tool

### 3.1 What Live sends

| | MPE mode on | MPE mode off |
|---|---|---|
| Channel | one per note, 2 to 16. Channel 1 speaks for all | everything on the first channel |
| Velocity | note-on | note-on |
| Pressure | channel pressure on the note's channel | poly pressure with the note number |
| Left-right | pitch bend on the note's channel, ±48 semitones | **dropped** |
| Up-down | CC 74 on the note's channel | **dropped** |
| Strip | bend on channel 1, or CC 1 | bend, or CC 1 |
| Pedal | CC 64 | CC 64 |

Source: Ableton's page for plugin makers [snippet] 10. The channel used by the strip is [estimate] from the MPE rules.

- **VST3:** the interface has no way to say "I support MPE". Live has a fixed list. Every other plugin must be switched on in the title bar menu, once per instance [snippet] 10. A Rack or a saved default keeps the setting [estimate].
- **AU:** a plugin can say it. Our wrapper does not yet (`14_live_native_integration.md`) [read].
- **Max:** a device needs `is_mpe`. Without it Live filters slide and bend, as one developer found [snippet] 11. Inside, `mpeparse` or our own script splits the channels.
- Live stores five things per note in a clip: pitch, slide, pressure, velocity, release velocity [snippet] 12.
- Live's tunings also arrive as per-note bend and need ±48 semitones [snippet] 13. **Side must therefore never swallow the bend that a tuning sends.**

### 3.2 What Live's own devices do with it

- **MPE Control:** Press, Slide and Note PB, each with a curve (a line with two points, or an S with three), smoothing with separate rise and fall, and routes to aftertouch, mod wheel or the strip's bend [snippet] 14. That is what players will expect from ours: curve, rise, fall.
- **Expression Control:** turns pressure, slide and others into any knob [snippet] 14.
- **Chord:** "Send Per Note Events to Generated Notes" copies a finger's gestures to every note of the chord. With scale awareness the bends stay in key [snippet] 15.
- **Expressive Chords** (Live 12.2 or later): one pad plays a chord, the gestures pass through and can also move its knobs [snippet] 8, 16.
- **Arpeggiator, Pitch:** bends can follow the scale [snippet] 15.
- All Live instruments accept MPE. Drift has bend on or off with a range, and pressure and slide as sources. Sampler: range 0 to 24 semitones, two targets per source. Wavetable: a table for Press, Note PB and Slide [snippet] 13, 17.
- Other makers' standard is the same: strike = velocity, press = pressure, left-right = bend, up-down = CC 74, lift = release velocity [snippet] 18.

### 3.3 What happens in our plugins

Our finished VST3 passes: bend, slide and pressure change only their own note in all 29 instruments on 16 channels, in our own test host [read] (`Technical/docs/evidence/vst3_per_note_all_live.txt`).

One fault remains without MPE mode: pressure from a host that sends no note numbers goes to the newest note, not to the pressed one. Of several bends in one block only the last arrives. A patch exists and passes its tests (`Technical/patches/README.md`). **It is not built in** [read]. If Live sends no note numbers (unknown), every Push 1 and 2 player, and every Push 3 player who did not switch MPE on, presses one pad and hears another.

### 3.4 Layouts and chords

- Layouts: 4ths, 3rds, Sequential, each In Key or Chromatic [snippet] 1. I found no chord layout in the manual. Chords on one pad need a device in front.
- Same notes on several pads, counted for 8 x 8 pads with my assumed row steps [estimate]:

| Layout | Row step | Different notes | Notes that exist more than once |
|---|---|---|---|
| Chromatic, 4ths | 5 semitones | 43 | 21 (two pads) |
| In Key, 4ths | 3 scale steps | 29 | 23 (two or three pads) |
| In Key, 3rds | 2 scale steps | 22 | 18 (up to four pads) |
| In Key, Sequential | 8 scale steps | 64 | 0 |

- So in the usual layout most notes have a twin. A player who rolls a chord across the pads hits twins often.
- With MPE each pad has its own channel. Two pads with the same note arrive as the same note on two channels.
- **Bend in a chord:** with 10 fingers down, each finger bends its own note. Nobody holds 10 fingers exactly still. In Tune Width is the setting that calms this [estimate].

### 3.5 More than 15 notes

- MPE has 1 channel for all and up to 15 for notes [snippet] 19. Usual advice for the 16th note: take a free channel that last played this note, then the next free one, then the channel of the nearest note [snippet] 20.
- What Live or Push does with note 16 was not found, in two searches. 10 fingers never get there. Chord devices, clips, the pedal and arpeggiators do.
- Without MPE mode there is no limit of 15: poly pressure carries the note number.

### 3.6 Measured on our own code

I compiled `touch.rs` and the voice allocator of `synth.rs` alone, outside the repository, and played seven cases [measured]. This tests the two modules, not a finished plugin.

| Case | Result |
|---|---|
| A bent note (+0.50) is released, a new note takes its channel | The dying note jumps to 0.00 within 20 ms |
| The new finger then bends 7 semitones | **The dying note goes to +6.99** |
| Pedal down, finger up, new finger on the same channel, and the voice still counts as held | The old note takes bend +7.00, pressure 1.00 and slide 1.00 from the new finger |
| Same note on two pads, one lifts | **The one shared voice is released** |
| Those two pads pressed 0.9 and 0.1 | The note reads 0.10: the later pad wins |
| 20 notes on 15 channels, one finger bends | 2 notes move |
| Finger lands in the middle | Slide starts at 0.50. From a keyboard it is 0.00 |
| Chord of 10, 16, 20 on 8 voices, played low to high | 8 sound. The lowest 2, 8 and 12 notes are gone |

The pedal case applies to instruments whose voices count as held under the pedal: Sextet, Bend, Partials, Drawbar, Pixel, Bowl, Mist and Weather at least [read]. The bend case applies to all that use `Finger::follow`.

## 4. What fingers can do

| Fact | Number | Source |
|---|---|---|
| A finger told to keep still for 4 s moves | 0.27 to 3.52 mm, mostly 0.5 to 1.5 mm, all below 30 Hz | [read] 21. Finger in the air, so an upper guide for a pad |
| Levels of pressure people can choose | 8 levels: 94.5 % right. 10: 92.1 %. 12: 91.3 %, with a display and 1.6 to 1.9 s time | [read] 22 |
| Older studies | 5 to 7 levels, only with something to look at | [snippet] 23 |
| Very light against very firm | 88.5 % against 95.7 % right. 4.29 against 1.59 crossings of the edge | [read] 22 |
| Smallest difference people feel | about 7 % between 2.5 and 10 N | [snippet] 24 |
| Holding steady without a display | varies by about 4 %, and sinks slowly within 15 s | [snippet] 25 |
| Comfort of pressing, of 7 | thumb 6.71, index 6.13, middle 5.85, ring 4.58, little 3.58 | [read] 22 |
| Fingers press along with their neighbours | most in ring and little finger, least in the index | [snippet] 26 |

What follows [estimate]:

- **Give 6 to 8 clearly audible steps over the whole range,** not 128 fine ones. Our present target is at least 4 (`Technical/docs/HYPERPLAN.md`).
- **In a chord nobody presses all fingers alike.** Ring and little finger will be behind. For loudness and shared targets use the strongest finger. An average would sink each time a weak finger is added.
- **Neighbours press along a little.** A dead zone of 5 % at the start keeps a chord calm when one finger leans in.
- **A long hold sinks slowly.** Falling values should be followed slowly, so that a held pad stays a pad.

## 5. The vocabulary

Everything in this section is a proposal [estimate], built on sections 2 to 4.

### 5.1 The eight words

Same names, same order, same place in every window, in the manual and on Push.

| Word | What the hand does | Default in every instrument | Can be set to |
|---|---|---|---|
| **Velocity** | hits hard or soft | louder and brighter | depth 0 to 100 %, curve |
| **Press** | leans on the pad | "more" of what this tool does best. Never quieter than without | 5 to 8 targets, depth -100 to 100 %, curve |
| **Side** | moves left or right | pitch of this note | Pitch, Vibrato, Tone, Pan, Tool's own, Off |
| **Slide** | moves up or down | tone colour of this note | 4 to 7 targets, depth, counted from the finger or from the pad |
| **Strip** | glides along the touch strip | pitch of all notes, ±2 semitones | 0 to 24 semitones |
| **Wheel** | turns the wheel, or the strip in wheel mode | vibrato, 50 cents at the top. Organ: rotor speed | any knob through Movement |
| **Pedal** | steps on the switch | holds notes | Hold, Hold only what is down now, Off |
| **Release** | lifts fast or slowly | nothing | length of the release, release noise |

- Keep the words Press and Slide. They are already the names of our parameters, and Live uses them.
- "Side" is new. It is short, plain and does not clash with Live's "Note PB".
- One group of 8 knobs named Touch fits one page of Push: **Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers.** Report 14 found that in 14 plugins this page is cut in two.
- The rest (Strip range, Wheel, Release, Slide from) belongs in a small settings area of the window, the same everywhere, because at most 64 parameters may be visible to the host.

### 5.2 One order in every menu

Today the lists differ in every instrument [read]. "Swell" is in 26 of 29, at places 2 to 6. The same idea is called Brightness, Brighten, Open, Tone, Cutoff or Filter. None has Off.

| Place | Press to | Slide to | Side to |
|---|---|---|---|
| 1 | the tool's own, best effect (default) | the tool's own tone control (default) | Pitch (default) |
| 2 | Brightness | Brightness | Vibrato |
| 3 | Swell (quiet start, pressure brings it in) | Vibrato | Tone |
| 4 | Vibrato | Level | Pan |
| 5 | Pitch | the tool's own, second | the tool's own |
| 6 and on | more of the tool's own | more of the tool's own | |
| last | Off | Off | Off |

**Do this before the first release.** Our presets and saved Sets store the place in the list as a number. The present presets must be converted by name in one step.

### 5.3 Every tool

Only what differs from 5.1. Velocity, Strip, Wheel, Pedal and Release are as above unless named. Names in brackets are today's plugins.

**Instruments**

| Tool | Press, default | Slide, default | Side, own choice | Different |
|---|---|---|---|---|
| Synth, Analogue (Vesper) | Brightness (filter opens) | Resonance | Detune | |
| Synth, Bass (Nettle) | Open (filter and drive) | Decay | Cutoff | One voice: the newest finger plays, the strongest finger presses |
| Synth, Lead (Wand) | Volume | Vowel | Vibrato | One voice. Side slides without steps |
| Digital Synth (Loom, Bend, Compass, Partials, Pixel, Mosaic) | Position in the sound | Warp, blend or second axis | the horizontal axis of the field, where there is one | Where the sound is a field, Side and Slide are its two axes |
| FM Synth (Sextet) | Brightness (more modulation) | Harmonics | Detune | |
| Texture Synth (Mist, Hollow, Thicket, Orbit, Weather, Tether) | Bloom, push, edge or storm | Position, tone or colour | Pan | Shared networks follow the strongest finger |
| Sampler | Swell between soft and hard recordings | Start of the sample | Pan | Slide from the pad, not from the finger |
| Electric Piano (Tine) | Growl | Bell | Tremolo depth | Pedal with half values. Release noise by lift speed |
| Organ (Drawbar) | Open bars | Rotor | none, Pitch off as a choice | Velocity off by default. Wheel = rotor |
| String Machine (Hearth) | Brightness | Octave | Vibrato | |
| Strings (Rosin, Zither) | Bow force, or bend for plucked strings | Bow or pluck place | Vibrato (fast small moves already are vibrato) | Slide from the pad: the place is meant |
| Winds and Brass (Reed) | Blow | Lip or mute | Growl | CC 2 (breath) acts like Press on all notes |
| Voice Synth (Vowel) | Sing out | Tongue | Vibrato | |
| Bells and Mallets (Anvil, Bowl) | Bow or rub | Position | Bend | Slide from the pad: the place of the strike |
| Drum Kit (Rudiment) | Roll in time | Place on the skin | Pitch | Lift ends the roll. Pedal = hi-hat foot |
| Kick (Thud) | Roll | Decay | Pitch | |
| Hand Drums (Palm) | Palm pressure (pitch rises) | Place from edge to middle | Bend | |
| Step Synth (Satchel) | Stutter | Tone | Half speed | Follows the strongest finger |
| Orchestral instrument (planned) | Dynamics: soft to loud layers, not only level | Tone: from far and dark to near and bright | Vibrato, pitch as a choice | CC 1 and CC 11 as is usual there: CC 1 = dynamics, CC 11 = level |

**Effects.** They get no notes today. Two ways lead a finger to an effect: the Max device Pad Pressure (Dig) sends pressure as a controller, and later "notes into effects" as an option. When it exists:

| Tool | Press | Slide | Side | Pedal |
|---|---|---|---|---|
| Filter | Cutoff | Resonance | Pan | |
| Drive, Guitar FX | Amount | Tone | | on and off |
| Delay | Feedback | Tone | Time | hold the loop |
| Reverb | Amount sent | Tone | | freeze |
| Modulation | Depth | Speed | | |
| Stutter | Repeat, harder = shorter | Filter | Pitch | latch |
| Pitch | Mix | Tone | Shift | |
| Granular FX | Density | Position | Pitch | freeze |
| Resonator | Level of this string | Tone of this string | Pitch of this string | strings ring on |
| Vocoder | Level of this note | Tone | Pitch of this note | hold the chord |
| EQ, Compressor, Ducker, Gate, De-Esser, Limiter, Transient Shaper, Utility, Meter | none | none | none | none: knobs only |

**Note devices** (Chords, Arpeggiator, Strummer, Step Sequencer, Pad Pressure): a finger's gesture goes to **every note it creates**, unless the player gives the gesture a job. Defaults: Chords: Press adds notes on top as a choice. Strummer: Side = direction, Slide = speed. Arpeggiator: Press = rate as a choice. Step Sequencer: hold a step, press and slide write into the step.

### 5.4 Chords: whose finger counts

One choice per tool, **Fingers**, with four words. It applies only to things that all notes share. What belongs to a note always follows its own finger.

| Word | Meaning | Good for |
|---|---|---|
| **Each** (default for per-note targets) | every finger moves its own note | brightness, pitch, vibrato, level, place |
| **Strongest** (default for shared targets) | the hardest press, or the finger furthest from its start | rotor, drive on the mix, room, stutter, Movement |
| **Average** | mean of the fingers that are down | slow pads, wide chords where one finger must not take over |
| **Together** | the strongest finger moves every note alike | chords from one pad, bar chords, "the whole hand bends" |

How it behaves by size:

| Notes | Side (pitch) | Press | Slide |
|---|---|---|---|
| 1 | free, with vibrato by hand | full depth | full depth |
| 2 to 4 | each finger alone. Together on request | each alone, gain of 6 dB divided by the root of the number of notes | each alone |
| 5 to 10 | each alone. Push's In Tune Width does the calming | as above: 1.9 dB at 10 notes | each alone |
| 11 to 15 | from devices, clips, pedal: channel is still its own | as above | each alone |
| 16 and more | **the older note on a shared channel freezes** | from there on by note number if the host sends it, else frozen too | freezes |
| 20 | works, with the loudness of 10 plus about 1.5 dB at most | 1.3 dB | |

- **Gain from pressure must shrink with the number of notes.** 6 dB / root(n) gives 6.0, 3.0, 1.9, 1.5 and 1.3 dB for 1, 4, 10, 16 and 20 notes. Ten full presses at +6 dB each would pass our limit of +6 dBFS true peak. Nine instruments already reach +2 to +6 dBFS with ten hard keys (`Technical/docs/KNOWN_FAULTS.md`) [read]. Colour (brightness, growl) need not shrink.
- **A chord from one pad:** all its notes get the finger's bend, pressure and slide. This is "Together" for free, because the device copies them.
- **Notes held by the pedal** keep the last gesture of their finger. They never listen to a new finger.

### 5.5 Curves, dead zones, speed

| | Press | Slide | Side as pitch | Side as something else |
|---|---|---|---|---|
| Start | below 5 % is 0 | ±8 % around the landing point is 0 (about 1 mm of 13) | none of ours. Push has In Tune Width | ±0.15 semitones are 0 |
| Full | at 90 % | 50 % of the pad's height away | what the host sends | ±2 semitones away from the start |
| Curve | power 1.5 = Normal. Soft 1.0, Firm 2.2 | straight | straight | straight |
| Rise | 8 ms | 8 ms | 3 ms | 8 ms |
| Fall | 35 ms | 8 ms | 3 ms | 20 ms |
| After release | frozen | frozen | frozen as soon as another note has the channel | frozen |

- Rise stays inside our target: half of the change within 15 ms.
- A slow fall costs nothing in playing: the finger is on its way up. It stops the sound from going dull just before the note ends.
- **Slide has two kinds of target.** Tone, level, vibrato: counted from where the finger landed. Place (bow, strike, sample start): counted from the pad's edge, because the landing point is the message. The tool knows which target is which. The player sees one switch, "Slide from: Finger or Pad".
- **Side and tunings:** when Side is not Pitch, the bend that is there at the start of the note stays pitch. Only the change after it is the gesture. Otherwise Live's tunings would play as vibrato or tone.
- **Release:** 0 and 64 both mean "not known". Push 2 always sends 0. Only other values change the sound. A choke must not count as a fast lift.

### 5.6 Knobs on Push

- First page: the 8 macros. Second page: Touch, uncut. A knob on either page must do something at once with the default sound.
- With the Set's scale unknown to plugins (report 14), Side as pitch in key is Push's work, not ours.
- The window should show a dot per finger: how hard, where, how far. It answers "does my plugin get my fingers?" in one second. If notes arrive with pressure but never on channels 2 to 16, show: **"Left-right and up-down do not arrive. Right-click this device's title bar and choose Enable MPE Mode."**

## 6. What is missing in our code

Paths from `Technical/`. All [read] unless marked.

| # | What | Where | Effect for the player |
|---|---|---|---|
| 1 | Bend goes on after release, also when the channel has a new note | `crates/ct-core/src/touch.rs:101` | Ringing notes slide away [measured] |
| 2 | One channel per key, no owner per channel | `touch.rs:12, 45, 62` | Same note on two pads: the later pad wins [measured] |
| 3 | Voices are found by note number only | `crates/ct-dsp/src/synth.rs:475` and `504` | First of two pads to lift ends the note [measured] |
| 4 | Slide is absolute | `touch.rs:77, 94` | Presets differ with MPE on and off [measured] |
| 5 | No curve, dead zone, slower fall, strongest or average | whole of `touch.rs` | Every plugin invents its own or has none |
| 6 | Release velocity ignored | `touch.rs:58`, 0 uses in 29 instruments | Lifting does nothing |
| 7 | Controllers 2, 11, 66, 67, 69 ignored, 64 only on or off | `touch.rs:53` reads CC 1 only | No half pedal, breath or expression pedal |
| 8 | Bend range fixed at 2 and 48 semitones, no setup message (RPN 0 and 6) read, no choice for the strip | `crates/ct-plugin/src/audio.rs:329` | Strip cannot dive an octave. Controllers with ±24 play wrong notes |
| 9 | Movement has no Side, Release, Pedal or number of fingers as a source | `crates/ct-core/src/movement.rs:27, 47` | Left-right cannot move a knob |
| 10 | Movement takes slide from the last message of any finger | `movement.rs:436` | In a chord the knob jumps between fingers |
| 11 | Our note plugins turn pressure per note into pressure for the channel | `audio.rs:346` | A chord behind them loses its separate fingers |
| 12 | 13 instruments ignore the wheel: Anvil, Bowl, Hollow, Mist, Nettle, Palm, Pixel, Rudiment, Tether, Thud, Tine, Weather, Zither | no `touch.wheel` in them | The strip in wheel mode is dead |
| 13 | 8 voices: Anvil, Bowl, Compass, Loom, Mist, Mosaic, Orbit, Pixel, Reed, Rosin, Satchel, Tether, Thicket, Vowel, Weather, Zither | for example `plugins/anvil/src/lib.rs:48` | Chords over 8 notes lose notes [measured] |
| 14 | The oldest held note is taken first | `synth.rs:489` | In a rolled chord that is the bass |
| 15 | The same voice handling is copied into 15 plugins (`hands.rs`, `poly.rs`, `pool.rs`, `voices.rs`) | `plugins/*/src` | Each fix must be made many times |
| 16 | Wrapper patch not built in | `patches/README.md` | Pressure may go to the wrong note without MPE |
| 17 | Load and loudness are tested with 4 notes, and the stored load table has none of the melodic instruments | `crates/ct-test/src/lib.rs:172, 228`, `Outputs/performance/load.csv` | Large chords are not tested |
| 18 | Six of eight Max instruments ignore gestures | `m4l/builder/device.py:636` and its `instrument` | Push 3 without a computer has velocity only |
| 19 | A negative depth does nothing when its knob is at zero, in 10 instruments | `docs/KNOWN_FAULTS.md:37` | A gesture seems dead |

## 7. What follows for us

### 7.1 Build, in this order

1. **One hand model in `ct-core`.** Replace the arrays by key with a list of up to 128 fingers: key, channel, bend, pressure, slide, landing point, down or not, owner of its channel or not. A voice keeps the number of its finger. Curve, dead zone, rise, fall, freeze, strongest, average and count live here once. Closes 1, 2, 4, 5, 6.
2. **One voice allocator,** found by finger, not by note. Taking order: released and quietest, then held by the pedal, then held. Never the lowest or the highest held note while another can go. Closes 3, 14, 15.
3. **Shell:** wrapper patch in, RPN 0 and 6 read, strip range, CC 2, 11, 64 with half values, 66, 67, pressure per note kept on the way out. Closes 7, 8, 11, 16.
4. **Touch group of 8** with Side and Fingers, menus in the order of 5.2, presets converted by name. Must come before the first release.
5. **Wheel in all 29,** one depth: 50 cents.
6. **Movement:** sources Side, Release, Pedal and Fingers, and strongest instead of last for slide.
7. **Racks with MPE on** for every instrument, the line of help in the window, the property for AU, and a request to Ableton to add us to Live's list.
8. **Max instruments:** use Tine M's way of reading MPE for the other six.

### 7.2 Voices

| Tool | Now | Goal | Why |
|---|---|---|---|
| Electric Piano, Organ, String Machine | 16, 24, 32 | 32 | light engines, pedal |
| Sampler | new | 64 | light, long tails |
| FM Synth, Synth (Analogue) | 12, 12 | 16, up to 32 | |
| Digital, Texture, Strings, Winds, Voice, Bells | 8 to 10 | 16, choice of 8, 16, 24 | heavy presets: the choice is the brake |
| Bass, Lead, Kick | 1 | 1 | one voice is the character. A chord plays newest or lowest |
| Drum Kit, Hand Drums | 11 pads | per pad 2 | rolls without cutting |

The heaviest presets now take 6 to 11 % of a core on average with ten keys, and 9 to 15 % in the worst block, on a shared machine [read] (`KNOWN_FAULTS.md`). With 20 notes expect about double, up to 23 % and 30 % [estimate]. So voices must be cheap when they fade, and presets above a set load must be thinned, not the voice count.

### 7.3 Tests for every instrument

| Test | Passes if |
|---|---|
| Chord of 1, 4, 10, 16, 20 notes, struck, pressed fully, slid and bent, then pedal and a second chord | no note missing up to the voice count, lowest note always there, true peak at most +6 dBFS (new tools 0), load noted for each size |
| One finger of 10 presses, slides, bends | the other nine change by less than -80 dB |
| Release a note, then reuse its channel and bend 12 semitones | pitch of the tail changes by less than 1 cent |
| Same note on two channels, lift one | the note goes on. Loudness may fall by at most 6 dB |
| 20 notes on 15 channels, bend one channel | exactly one note moves |
| Finger lands at 0.1, 0.5 and 0.9 and stays | same sound within 0.5 dB, except for "place" targets |
| Press from 0 to full in 8 equal steps | at least 6 steps are each audible, none jumps by more than twice the mean step |
| Strip, wheel, pedal, CC 11 | each changes the sound in every instrument, or the manual says why not |

### 7.4 First hour with a real Push

1. Which channel does the strip use in MPE mode, and what does Live send for pressure when MPE mode is off: with or without note numbers?
2. Load one of our VST3 instruments fresh. Does a sideways move play the neighbour pads? Switch MPE on. Does it stop?
3. How many semitones does one pad to the right give, In Key and Chromatic?
4. Does Push 3 send a release velocity other than 0 or 64?
5. What arrives for Slide at the lower edge, the middle and the upper edge? What for the lightest and the firmest press that feels natural?
6. Play notes one after another with long tails. After how many does a channel come back?
7. Chord device in front, 16 and 20 notes. Which channels does Live use?
8. Same note on two pads: one or two notes in the clip?
9. Hold a chord of five for 15 s. How far does pressure sink?

A plugin window that lists the last 20 messages would answer all nine. Our Max device Gridwork or Dig already gets raw bytes and could print them.

### 7.5 Not worth doing

- Taking over the pads from a script: melodic pads cannot be reached [read] 4.
- More than 8 menu places per gesture: nobody scrolls 12 places on a pad controller [estimate].
- A second dead zone on pitch: two dead zones in a row feel like a loose string [estimate].
- CV from gestures, before anyone asks.

## 8. What I assumed

- "Any number" of notes means: 10 fingers, 15 separate channels, and up to 32 sounding notes from devices, clips and the pedal.
- Side as pitch stays the default everywhere, because Push, Live and all other makers do it.
- Presets may still be converted, because nothing has been released.
- Numbers in section 5 are starting points for listening tests. None has been played.

## 9. Sources

1. Push 3 manual: https://www.ableton.com/en/push/manual/ and https://cdn-resources.ableton.com/resources/pdfs/push-manual/3/2025-09-17/push3-manual-en.pdf . [snippet]
2. Ableton, Push 2 MIDI and display interface: https://github.com/Ableton/push-interface . [read]. Its text and its examples disagree about the weight per step of the velocity table.
3. Push 1 and 2 aftertouch: https://help.ableton.com/hc/en-us/articles/209072349-Push-1-2-Aftertouch , MPE in Live: https://help.ableton.com/hc/en-us/articles/360019144999-MPE-in-Live-FAQ . [snippet]
4. Push 3 hardware notes, CC BY 4.0: https://github.com/cardamien/push3-max-lab-live13 (guides hardware-and-sysex, controls-and-live-api, how-live-talks-to-push, standalone). [read]. One author's notes, not Ableton's.
5. Push 3 technical FAQ: https://help.ableton.com/hc/en-us/articles/8483166334748-Push-3-Technical-FAQ . [snippet]
6. CV Tools on Push 3: https://help.ableton.com/hc/en-us/articles/21087935492636-CV-Tools-on-Push-3 . [snippet]
7. MPE on Push 3: https://help.ableton.com/hc/en-us/articles/8831904851740-Getting-Started-with-MPE-on-Push-3 , per track or not: https://forum.ableton.com/viewtopic.php?t=248238 . [snippet]
8. Push release notes: https://www.ableton.com/en/release-notes/push-12/ and https://www.ableton.com/en/release-notes/push-12-beta/ . [snippet]
9. Forum: https://forum.ableton.com/viewtopic.php?t=247480 , https://forum.ableton.com/viewtopic.php?t=253200 , https://forum.ableton.com/viewtopic.php?t=248048 . [snippet]. Single players.
10. MPE for plugin makers: https://ableton.github.io/plugins/mpe-support-plugins . [snippet]
11. Max devices and MPE: https://github.com/Ableton/maxdevtools [read], https://cycling74.com/articles/what's-new-in-live-11-part-1 and https://cycling74.com/forums/mpe-m4l-and-ableton-11-who's-to-blame! [snippet]
12. Editing MPE: https://www.ableton.com/en/live-manual/12/editing-mpe/ . [snippet]
13. Tunings: https://www.ableton.com/en/live-manual/12/using-tuning-systems/ . [snippet]
14. MPE Control and Expression Control: https://www.ableton.com/en/live-manual/12/max-for-live-devices/ . [snippet]
15. MIDI effects: https://www.ableton.com/en/manual/live-midi-effect-reference/ , https://help.ableton.com/hc/en-us/articles/11535349458588-MIDI-Tools-and-Device-Updates-in-Live-12-FAQ . [snippet]
16. Expressive Chords: https://www.ableton.com/en/packs/expressive-chords/ . [snippet]
17. Instruments: https://www.ableton.com/en/live-manual/12/live-instrument-reference/ . [snippet]
18. Five gestures of another controller in Live: https://support.roli.com/en/support/solutions/articles/36000488714-ableton-live-11-mapping-the-seaboard-2-to-ableton-s-instruments . [snippet]
19. Channels and zones: https://help.ableton.com/hc/en-us/articles/4409113250322-MPE-Zone-Configuration , https://midi.community/docs/mpe/ . [snippet]. The MPE specification itself (M1-100-UM) could not be opened.
20. Choice of channel: https://docs.juce.com/master/classMPEChannelAssigner.html . [snippet]
21. Fingertip movement, 8 people, 2025: https://arxiv.org/abs/2502.09422 . [read]
22. Levels of force, 12 people: https://arxiv.org/abs/2610.39459 . [read]. Thumb on a sensor, not fingers on pads.
23. Overview of pressure input: https://www.medien.ifi.lmu.de/pubdb/publications/pub/stewart2010pressure/stewart2010pressure.pdf . [snippet]
24. Difference threshold for force: https://link.springer.com/article/10.3758/BF03212187 . [snippet]
25. Holding force without a display: https://pmc.ncbi.nlm.nih.gov/articles/pmid/19544059 , https://pmc.ncbi.nlm.nih.gov/articles/PMC5097679 . [snippet]
26. Fingers that press along: https://pmc.ncbi.nlm.nih.gov/articles/PMC5167409 . [snippet]

Our own files: `Technical/crates/ct-core/src/touch.rs`, `movement.rs`, `Technical/crates/ct-plugin/src/audio.rs`, `Technical/crates/ct-dsp/src/synth.rs`, `Technical/crates/ct-test/src/lib.rs`, all 29 instruments under `Technical/plugins`, `Technical/m4l`, `Technical/docs`, `Technical/patches`. Only facts were taken from the sources above, no code, and no text except a few quoted words.
