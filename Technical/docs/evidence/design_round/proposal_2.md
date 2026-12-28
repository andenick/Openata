# Proposal 2: the suite as a film composer would build it

28 December 2026. Written without Live, Max or a Push. Nobody has listened to anything named here.

Marks: [measured] by me today unless a report is named, [read] in our files, [snippet] from a search result, [memory], [estimate]. "Report 30" to "Report 36" are the files in `Inputs/research/`.

**Work.** *Small*: one existing engine, no new sound code. *Medium*: a new knob table, an engine extension or a small new engine, with presets and tests. *Large*: a new engine or file format on which other work depends. I give no days. I have no basis for them.

## 0. Ten lines

1. **One new front door: Layer Synth.** Four layers, each with a soft and a loud sound. One finger blends them. Large.
2. **It must play light copies of our own engines, not the engines themselves.** Seven live engines on a chord of four notes cost 21.8 % of a core. The same idea with loops costs 4.2 % for a chord of **16** notes with three layers and a ground note [measured].
3. **One finger from quiet to loud works on paper.** 18.0 LU of loudness and 2.4 octaves of brightness in one press. Today one engine alone gives 5 to 6 LU [measured]. Three faults are left, see 2.6.
4. **54 tools instead of 35:** 27 instruments, 27 effects. Modes fall from 47 to 29, Sampler not counted in either. The rule: a mode stays only if six of eight knobs keep their meaning.
5. **Two FM tools.** FM Synth for keys and chords. FM Bass & Drums for growl, sub and drums, but only after a stop test with 12 sounds.
6. **Groovebox becomes Step Synth** and takes the 12 engines of Multi. It plays pulses from the chord you hold.
7. **Two more new tools:** Rise & Hit (a climb that lands on the bar) and Multi-Effect (twelve fixed chains, one set of eight knobs).
8. **Prepared chains go into a tool first, into Racks second.** Our Rack writer can write one chain and can map only the knobs of the first plugin [read, `Technical/crates/ct-loader/src/rack.rs`]. The twelve chains need knobs on several plugins at once. This corrects report 31, which calls the Racks a small job.
9. **Order:** every sound has one use out of 13, tags from a fixed list, a star, and a neighbour that is similar and one that is opposite.
10. **Before anything new:** chords. Finger movement on a grid of 32 samples, then one voice pool. All else rests on it.

## 1. The list of tools

### 1.1 The rule

A sound deserves its own tool if a person would search for it by name, or if more than two of its eight knobs would mean something else as a mode. The rule comes from report 33. I checked the pairs that are new here against the real control lists [measured, by script]:

| Pair | Knobs with the same meaning in both | Verdict |
|---|---:|---|
| Synth: Analogue, Phase | 7 of 8 | modes |
| Vector Synth: Corners, Terrain | 7 of 8 | modes |
| Drone Synth: Circle, Chaos | 8 of 8 | modes |
| Tape & Lo-fi: Tape, Lo-fi | 7 of 8 | modes |
| Chorus & Phaser: Chorus, Phaser | 7 of 8 | modes |
| Volume Shaper with Tremolo as a mode | 4 of 8 | **two tools** |

"Same meaning" is my own judgement, from the texts of the controls. One person, one pass. The modes that stay from today (Bells & Mallets, Compressor, Ducker, Gate, Reverb, Stutter, Pitch, Meter) were judged in report 33 and not again by me.

In the tables, "Press / Slide / Side" is what a finger does by default, per note, also inside chords. Side is always **pitch** first. The third word is what the tool offers instead. Velocity, touch strip, wheel, pedal and lift follow report 34.

### 1.2 Instruments

| # | Tool | For | Engines | Shape | First eight knobs | Press / Slide / Side, own choice | Change and why | Work |
|---:|---|---|---|---|---|---|---|---|
| 1 | **Layer Synth** | Large moving sounds from one finger; the front door | (new) reader; loops from our engines; tether as a source | 4 layers | Dynamics, Tone, Morph, Motion, Space, Length, Weight, Attack | Dynamics / Tone / Vibrato | NEW. Nothing today holds two whole sounds under one key | L |
| 2 | **Synth** | Warm chords, pads, brass-like stabs | vesper, bend | modes Analogue, Phase | Cutoff, Resonance, Filter env, Attack, Release, Detune, Drive, Width | Brightness / Resonance / Detune | Bass and Lead leave (3 and 5 of 8 names wrong), Phase comes in (7 of 8 fit) | M |
| 3 | **Bass Synth** | One line that talks | nettle | single | Cutoff, Resonance, Env amount, Decay, Accent, Glide, Wave, Drive | Open / Decay / Cutoff | Out of Synth | S |
| 4 | **Lead Synth** | One singing voice, also by hand in the air | wand | single | Tone, Voice, Vowel, Vibrato, Glide, Double, Air, Room | Volume / Vowel / Vibrato | Out of Synth | S |
| 5 | **Wavetable Synth** | Sharp, moving digital sounds | loom | single | Position, Warp, Detune, Cutoff, Resonance, Filter env, Motion, Space | Position / Warp / Position | Out of Digital Synth | S |
| 6 | **FM Synth** | Keys, bells, glass pads, in chords | sextet | single | Voice, Brightness, Harmonics, Fade, Length, Release, Dynamics, Chorus | Brightness / Harmonics / Detune | Out of Digital Synth; own decay per operator | M |
| 7 | **FM Bass & Drums** | Growl, sub, metal, one sound per copy | (new) | single | Ratio, Bite, Fade, Feedback, Sweep, Body, Drive, Length | Bite / Ratio / Wobble | NEW, after a stop test with 12 sounds | M |
| 8 | **Vector Synth** | A sound as a map under the finger | compass, orbit | modes Corners, Terrain | Across, Up, Map, Path, Path time, Brightness, Detune, Release | Path / Up / Across | Out of two hidden places; the pad is the map | M |
| 9 | **Additive Synth** | Glass, bowed metal, spectra | partials | single | Tilt, Odd & even, Stretch, Blur, Formant, Fade, Morph, Bloom | Tilt / Blur / Stretch | Out of Digital Synth | S |
| 10 | **Chip Synth** | Small, honest, game sounds | pixel | single | Voice, Shape, Arp, Sweep, Decay, Vibrato, Bits, Echo | Shape / Bits / Vibrato | Out of Digital Synth | S |
| 11 | **Granular Synth** | Clouds you can play | mist | single | Source, Position, Grain size, Density, Sparkle, Grain shape, Tone, Space | Density / Position / Pan | Out of Texture Synth | S |
| 12 | **Drone Synth** | Beds that growl or breathe | hollow, thicket | modes Circle, Chaos | Interval, Bite, Wildness, Drift, Tone, Width, Release, Space | Wildness / Tone / Pan | Out of Texture Synth | M |
| 13 | **Wind & Rain** | Weather, breath, surf, tuned drops | weather | single | Wind, Rain, Drops, Focus, Ring, Colour, Gusts, Space | Wind / Colour / Pan | Out of Texture Synth | S |
| 14 | **Electric Piano** | Struck metal, warm or barking | tine | single | Type, Hardness, Pickup, Tone, Decay, Bell, Drive, Tremolo | Growl / Bell / Tremolo | - | S |
| 15 | **Organ** | Drawbars and rotor | drawbar | single | Rotor, Percussion, Key click, Vibrato, Drive, Mic distance, Level, 16 foot | Open bars / Rotor / Off | - | S |
| 16 | **String Machine** | Velvet from the 1970s | hearth | single | Cello 16', Strings 8', Violin 4', Tone, Attack, Release, Ensemble, Age | Brightness / Octave / Vibrato | - | S |
| 17 | **Strings** | Bowed solo to section | rosin | single | Bow force, Position, Bite, Vibrato, Players, Body, Release, Room | Bow force / Position / Vibrato | Plucked leaves (4 of 8 wrong); four chairs, later starts | M |
| 18 | **Plucked Strings** | Harp, lute, zither colours | zither | single | Pick, Pluck place, Decay, Tone, Sympathy, Buzz, Box, Room | Bend / Pluck place / Bend | Out of Strings | S |
| 19 | **Winds & Brass** | Reeds, horns, low blasts | reed | single | Instrument, Breath, Lip, Bell, Growl, Vibrato, Air, Room | Blow / Lip / Growl | Fourth player per note, own bodies | M |
| 20 | **Voice Synth** | Choir and single voices | vowel | single | Tongue, Mouth, Tension, Breath, Throat, Vibrato, Singers, Room | Sing out / Tongue / Vibrato | Wider stereo, own throats | M |
| 21 | **Bells & Mallets** | Struck, bowed and rubbed bodies | anvil, bowl | modes Struck, Bowls | Material, Hardness, Brightness, Ring, Hit, Rub, Character, Space | Bow or rub / Position / Bend | Bow pressure must also brighten | S |
| 22 | **Drum Kit** | Whole kit on pads | rudiment | single | Tune, Length, Material, Snap, Tone, Drive, Room, Level | Roll / Place / Pitch | - | S |
| 23 | **Kick** | One deep drum | thud | single | Tune, Punch, Sweep, Decay, Click, Drive, Tone, Level | Roll / Decay / Pitch | - | S |
| 24 | **Hand Drums** | Skins played with fingers | palm | single | Tune, Ring, Overtones, Hand, Body, Slap, Room, Level | Palm / Place / Bend | - | S |
| 25 | **Step Synth** | One sound, one pattern: pulses | satchel, mosaic | single, more engines | Engine, Tone, Shape, Motion, Tail, Space, Swing, Level | Stutter / Tone / Half speed | Old Groovebox; takes the engines of Multi; steps can follow a held chord | M |
| 26 | **Sampler** | Your own recordings, and our packs | (new) | modes Keys, Slices | Start, Length, Pitch, Stretch, Cutoff, Character, Release, Space | Soft to hard / Start / Pan | As planned; also reads packs | L |
| 27 | **Rise & Hit** | A climb that lands on the bar | (new) | single | Length, Climb, Open, Noise, Gap, Hit, Boom, Tail | Push harder / Open / Pan | NEW. Only 1 of its 8 knob names is in Layer Synth, so not a mode of it | M |

**Voices per tool** follow report 36: 32 is the goal, 61 for String Machine and Organ, 16 for Step Synth. Bass Synth, Lead Synth and Kick have one voice today. See 4.2 for chords in them.

### 1.3 Effects

| # | Tool | For | Engines | Shape | First eight knobs | Change and why | Work |
|---:|---|---|---|---|---|---|---|
| 28 | **Drive** | Warmth to fuzz | ember | single | Drive, Character, Bias, Focus, Tone, Dynamics, Output, Mix | Clipper and Tape leave | S |
| 29 | **Clipper** | Cut peaks, keep punch | shear | single | Drive, Ceiling, Knee, Low guard, Quality, Listen, Output, Mix | Out of Drive (3 of 8 names shared) | S |
| 30 | **Tape & Lo-fi** | Age, wobble, noise | reel, keepsake | modes Tape, Lo-fi | Drive, Quality, Wobble, Noise, Age, Tone, Space, Mix | Out of Drive | M |
| 31 | **Guitar FX** | Pedal, amp, cabinet, echo, room | backline | chain | Amp, Gain, Pedal drive, Bass, Middle, Treble, Delay, Reverb | As planned | L |
| 32 | **EQ** | Shape and tame | contour, balm | chain | Low freq, Low gain, Low mid freq, Low mid gain, High mid freq, High mid gain, High freq, High gain | - | M |
| 33 | **Filter** | Sweeps, wah | sluice | single | Cutoff, Resonance, Morph, Drive, Envelope, LFO rate, LFO depth, Mix | - | S |
| 34 | **Compressor** | Hold and glue | squeeze, press, ride | modes Single band, Multiband, Leveler | Threshold, Amount, Attack, Release, Character, Range, Output, Mix | - | M |
| 35 | **Ducker** | Make room for the kick or voice | pump, berth | modes Volume, Spectral | Amount, Attack, Hold, Release, Shape, Threshold, Trigger, Output | - | M |
| 36 | **Gate** | Silence between notes | latch, sieve | modes Volume, Spectral | Threshold, Range, Ratio, Attack, Hold, Release, Smooth, Low limit | - | M |
| 37 | **De-Esser** | Tame sharp S sounds | hush | single | Amount, Threshold, Frequency, Width, Release, Turns down, Listen, Mix | - | S |
| 38 | **Limiter** | The last ceiling | ceiling | single | Drive, Ceiling, Release, Smooth, Clipping, Link, Target, Match level | - | S |
| 39 | **Transient Shaper** | More or less attack | snap | single | Attack, Sustain, Hit length, Hit tone, Band split, Clip, Output, Mix | - | S |
| 40 | **Reverb** | Rooms, plates, halos | clearing, places, lantern | modes Smooth, Rooms, Shimmer | Decay, Size, Type, Character, Tone, Low cut, Duck, Mix | Freeze leaves, so all modes have 0 samples delay and Mode may be automated | M |
| 41 | **Freeze** | Hold a moment for ever | stillness | single | Freeze, Blur, Smear, Tilt, Low, High, Drift, Mix | Out of Reverb: 85 ms delay, only Low cut and Mix truly shared | S |
| 42 | **Delay** | Echoes, tape, dub | orchard | single | Time, Feedback, Character, Tone, Diffuse, Wobble, Duck, Mix | - | S |
| 43 | **Chorus & Phaser** | Width and swirl | sway, spiral | modes Chorus, Phaser | Type, Rate, Depth, Feedback, Tone, Width, Delay, Mix | Out of Modulation | M |
| 44 | **Rotary Speaker** | Turning horn | whirl | single | Speed, Drive, Balance, Distance, Spread, Ramp, Output, Mix | Out of Modulation | S |
| 45 | **Tremolo** | Pulse in level or place | tide | single | Beat, Rate, Depth, Pan, Shape, Harmonic, Touch, Level | Out of Modulation; does not fit Volume Shaper (4 of 8) | S |
| 46 | **Volume Shaper** | Draw the rhythm | tracer | single | Shape, Length, Volume, Filter, Pan, Drive, Smooth, Mix | Out of Modulation | S |
| 47 | **Stutter** | Repeat, half speed, stop | scatter, slowtime | modes Repeats, Half-time | Division, Pitch, Chance, Length, Fade, Low bypass, Tone, Mix | - | M |
| 48 | **Pitch** | Harmony, doubles, shifts | chorale, twin, skew | modes Harmony, Doubler, Frequency shift | Shift, Voices, Key, Delay, Motion, Tone, Width, Mix | Own start time per double; Ring follows the note | M |
| 49 | **Vocoder** | Make things speak | graft | single | Bands, Formant, Attack, Release, Carrier, Chord, Noise, Mix | - | S |
| 50 | **Resonator** | Tune anything | sympathy | single | Root, Scale, Decay, Brightness, Spread, Exciter, Voices, Mix | - | S |
| 51 | **Granular FX** | Turn sound to cloud | cloudbank | single | Position, Size, Density, Pitch, Texture, Spread, Freeze, Mix | - | S |
| 52 | **Utility** | Level, width, low end | footing, breadth, keel | chain | Gain, Width, Balance, Mono below, Tighten, Sub, Harmonics, Listen | - | M |
| 53 | **Meter** | See and compare | plumb, yardstick | modes Loudness, Reference | Listen, Compare with, Averaging, Spectrum, Time span, Band, Capture, Trim | - | M |
| 54 | **Multi-Effect** | Twelve big chains, one set of knobs | (new, from engines above) | 12 fixed chains | Push, Tone, Dirt, Motion, Space, Length, Weight, Mix | NEW, for programs without Racks | M |

### 1.4 What changes against `tools.json`

| Today | Becomes | Why |
|---|---|---|
| Synth (Analogue, Bass, Lead) | **Synth** (Analogue, Phase), **Bass Synth**, **Lead Synth** | Bass has 3, Lead 5 wrong names of 8 [report 33]. People search "bass" and "lead" |
| Digital Synth, 7 modes | name goes. **Wavetable Synth, FM Synth, Vector Synth, Additive Synth, Chip Synth**. Phase to Synth. Multi to Step Synth | 54 % of its knobs change meaning [report 33] |
| Texture Synth, 6 modes | name goes. **Granular Synth, Drone Synth** (with Chaos), **Wind & Rain**. Terrain to Vector Synth. Moving string to Layer Synth, as a source | 38 % change meaning. Nobody searches "moving string" |
| Strings (Bowed, Plucked) | **Strings**, **Plucked Strings** | 4 of 8 wrong |
| Groovebox | **Step Synth** | decided already |
| Drive, 4 modes | **Drive**, **Clipper**, **Tape & Lo-fi** | Tape has 34 % wrong names in its tool. A clipper is searched by name |
| Modulation, 5 modes | name goes. **Chorus & Phaser, Rotary Speaker, Tremolo, Volume Shaper** | In Live the word "modulation" means something else |
| Reverb, 4 modes | **Reverb** (Smooth, Rooms, Shimmer), **Freeze** | Freeze is 85 ms late. A mode change that changes the delay may interrupt the song |
| - | **Layer Synth, FM Bass & Drums, Rise & Hit, Multi-Effect** | new |

Four names disappear: Digital Synth, Texture Synth, Modulation, Groovebox. 23 names are new, 31 stay. All 70 engines have a place, each exactly once [measured, by script]. No tool or knob name is longer than 16 letters. In the tools whose lists I changed, these page 1 names are new words for a control that exists: Glide (Slide time), Across, Up, Map, Path, Wildness, Quality, Type, Odd & even. The knobs of the four new tools do not exist yet.

**Hidden modes that come out (18):** Bass, Lead, Wavetable, FM, Vector, Additive, Chip, Granular, Drone, Weather, Plucked, Tape, Clipper, Freeze, Chorus, Rotary, Tremolo and Shaper make their own tools or lead one. **Moved to another tool as a mode or source:** Phase, Terrain, Chaos, Lo-fi, Phaser, Multi, Moving string.

**Is 54 too many?** Report 33 says 48. I add Layer Synth, Rise & Hit, Multi-Effect, Clipper, Tremolo and Freeze. The number does not matter if the first screen shows 16 (section 5). A tool with one engine is cheaper than a mode: no table, no null test, no page of value texts. If it must be fewer, take back in this order: Tremolo into Chorus & Phaser, Clipper into Drive, Multi-Effect into Racks. Then 51.

**Work:** 29 tools small, 22 medium, 3 large (Layer Synth, Sampler, Guitar FX) [estimate]. Not counted: windows and guides, which every tool needs.
**Test without Live:** a script checks for each mode that every knob has a control behind it, that its name is at most 16 letters, that at least 6 of 8 are not idle, and that no engine is lost. Null tests: every engine that moves must give the same samples as today. 202 search words must each lead to a tool or an answer.

### 1.5 FM: two, with a stop

- **FM Synth** (Voice, Brightness, Harmonics, Fade, Length, Release, Dynamics, Chorus). Keys, bells, pads, up to 32 notes. 48 presets, the 38 of today sorted in first. New: each operator has its own decay. *Medium.*
- **FM Bass & Drums** (Ratio, Bite, Fade, Feedback, Sweep, Body, Drive, Length). Three of eight knobs are shared in job, five are not. Other purpose, other presets. That is the owner's own condition for a second FM. 48 presets and 4 Drum Racks. *Medium.*
- **The stop.** Build the engine and 12 sounds. Make the same 12 with FM Synth and Drive. If a listener picks the right one in fewer than 9 of 12 pairs, drop the tool and ship the sounds as Racks. 9 of 12 happens by luck in 7 % of cases [calculated].
- **Test without Live:** load under 1 % of a core per drum, ten notes at once under +6 dBFS true peak, aliasing under -60 dB at the highest bass note. The pair test needs a listener but no Live.

### 1.6 Step Synth

Not a groovebox: one sound, one pattern. For film it is the **pulse maker**. Three changes.
1. The engine list grows from 8 to 18. Multi brings 12, but Swarm and Fold exist twice. Only the list grows, because the tool already has 64 controls [read].
2. The choice "Scale" gets a new value **Chord**. A step then says "third note of the chord you hold", not "plus 7". Hold a new chord and the pulse follows.
3. Patterns of 5, 7, 11 and 13 steps against the bar, from the world rhythm data we already collect.
*Medium.* **Test without Live:** steps land within one sample of the grid at 60 to 180 beats a minute. The notes of a held chord come out in the right order for 1 to 10 notes. The 38 presets of Multi are rendered before and after. Those that differ by more than 3 dB per band go on a list for the ear.

## 2. The large film instrument: Layer Synth

### 2.1 What it is

One key gives a whole picture. A light finger gives strings in the distance. A full finger gives strings, brass, choir and a floor that shakes. The name says what it does.

**Four layers with fixed jobs:**

| Layer | Job | Band | Enters at | Rule |
|---|---|---|---|---|
| **Ground** | weight | under 180 Hz | 0 % | plays only the lowest note held. Pure mono under 80 Hz. Never goes into the room |
| **Body** | the chord | over 90 Hz | 0 % | every note, with own finger |
| **Air** | height, breath | over 450 Hz | 10 to 40 % | may play one octave up |
| **Motion** | something that moves | over 900 Hz | 40 to 80 % | must differ from Body in source **and** rhythm |

**Each layer holds two sounds: Soft and Loud.** Dynamics blends from one to the other. This is what the large commercial libraries do with recordings [report 30, report 31]. We do it with our own engines. Loud must be brighter than Soft. A script refuses a preset that breaks this rule.

### 2.2 Sources

- **First version:** 25 engines, played as loops: Synth, Phase, Lead, Wavetable, FM, Vector, Terrain, Additive, Chip, Granular, Drone, Chaos, Wind & Rain, Moving string, Electric Piano, Organ, String Machine, Strings, Plucked Strings, Winds & Brass, Voice Synth, Bells, Bowls, Kick, Hand Drums. Any preset of these tools can be a source: "Send to Layer Synth". Bass Synth and Drum Kit stay outside, because their own touch is the point.
- **Later:** recorded sounds from our own free packs, read by the same reader.
- **One layer may stay live** ("Live engine: Off, Body, Air"). For a solo bow or one singer the real model is better than a loop.
- **An attack sound** per layer, with its own level: bow noise, breath, hammer, drum.

### 2.3 How it stays light

| Question | Result [measured, 28 December, one shared machine, thread time] |
|---|---|
| Seven engines live, chord of 4 | 21.8 % of a core |
| One voice as a loop: soft and loud blended, filter, level | 0.087 % |
| 16 notes, three layers, one ground = 49 voices | 4.2 %, worst 4.6 % |
| 128 voices | 11.2 %, worst 12.2 % |
| 32 notes, three layers, one ground = 97 voices | about 8.4 % [estimate, straight line] |
| Making the loops for one sound: 13 zones, 3.5 s each | 0.3 to 1.4 s of one core |
| Four layers with soft and loud | 4 to 8 s of one core, 70 MB |

So loops are the answer for load, and loading is the new problem. Plan:
1. Turn the preset. The zone under your fingers is made first: 25 to 110 ms per sound [measured], so 0.2 to 0.9 s of one core for all eight sounds [calculated].
2. Until it is there, the live engine plays, with at most four notes. Then a crossfade of 20 ms.
3. The other zones follow in the background. The result is kept on disk. The second time costs only reading.
4. Copies of the tool with the same sound share one memory.

**Does a loop still sound like the engine?** I made a loop of 3.5 s for six engines and compared it with the live note, first at the same pitch, then moved up by 2 semitones [measured]:

| Engine | Same pitch: mean / worst difference per third of an octave | Moved by 2 semitones |
|---|---|---|
| Strings, 4 players | 0.5 / 1.3 dB | 1.8 / 6.4 dB |
| Brass, 3 players | 0.4 / 2.0 | 0.6 / 1.7 |
| Voice, 4 singers | 0.4 / 0.8 | **2.8 / 7.1** |
| String Machine | 0.1 / 0.5 | 1.0 / 2.7 |
| Synth, pairs | 0.1 / 0.3 | 0.7 / 1.3 |
| Granular | 0.4 / 1.3 | 0.5 / 1.3 |

The beating inside the sound stays the same: its strength differs by at most 0.03. What suffers is the body: a mouth or a wooden box must not move with the pitch. **Rule:** zones every 4 semitones for most sources, every 2 for voices and strings. That doubles memory and loading time for those two. *Not tested:* whether the ear hears the 3.5 s repeat in a long note. Two readers at different places in the loop would hide it, at twice the price per voice.

**Large chords:** players per note fall with the size of the chord, as in reports 32 and 36: up to 8 notes four players each, up to 10 three, up to 16 two, then one. The lowest and the highest note are never dropped.

### 2.4 Knobs

First eight, always the same in every preset:

| Knob | Does | Finger |
|---|---|---|
| **Dynamics** | quiet to loud: blends Soft into Loud, lets the layers in, opens the filter, adds level | **Press**, per note. Wheel for all notes |
| **Tone** | dark and far to bright and near | **Slide**, per note |
| **Morph** | from mix A to mix B of the same eight sounds. No extra voices | touch strip |
| **Motion** | how much moves, and how fast it seems | |
| **Space** | room | |
| **Length** | end of the note and tail of the room together | lift speed |
| **Weight** | Ground and everything under 120 Hz | |
| **Attack** | from a stroke to a slow swell | velocity |

Side gives pitch, or vibrato as a choice. Then, per layer: Soft sound, Loud sound, Level, Octave, Enters at, Colour, Movement, Hit, Width (36 controls). Chord: Spread, Strum, Players, Ground plays (4). Inside effects: two places with type and amount (4). Touch page (8). Level (1). Together **61** of 63 [counted].

**Inside effects:** only engines without delay: Reverb Smooth, Rooms, Shimmer, Chorus, Phaser, Tremolo. The same code is used by Multi-Effect.

**Movement** may last up to 32 bars, once or again and again. Today the longest is 8 bars [read, `movement.rs`]. Film swells need more.

### 2.5 One finger brings the orchestra

Chord D A D F, a press that grows over 10 seconds. Low strings to low brass, strings to brass, choir to bright synth strings, tremolo strings. Mixed offline from live renders, not from loops [measured]:

| Press | 0 % | 25 % | 50 % | 75 % | 100 % |
|---|---:|---:|---:|---:|---:|
| Loudness, LUFS | -25.5 | -20.1 | -16.4 | -11.7 | -7.5 |
| Centre of the sound, Hz | 274 | 443 | 741 | 1029 | 1444 |
| What enters | low strings, strings | choir is coming in, brass begins | low brass, tremolo and bright strings begin | everything | brass leads |

Alone, Strings give 6.0 LU and 0.18 octaves, Winds & Brass 5.0 LU and 0.69 octaves with a full press. All seven at once, each with its own pressure, give 4.9 LU. **So stacking does not make it grow. Blending does.**

What was needed, in this order:
1. Blending soft into loud gave 13.8 LU, but the sound got *darker* by 0.71 octaves when the brass came.
2. Loud sounds brighter by 9 dB over 1.2 kHz, layers cut to their bands, a filter that follows: 2.4 octaves *brighter*.
3. The program works out the level curve for each preset, so that loudness rises evenly. Result: 18.0 LU, as asked.

To hear it: `Outputs/listening/film_ideas/01_one_finger_quiet_to_loud.flac`, and with a pulse on top `design2/p2/out/swell_with_pulse.wav`. Rough drafts from offline renders, not the instrument.

### 2.6 What failed, or is open

- **Not smooth yet.** The largest step for 5 % of press is 3.1 LU, and it goes *back* by 1.6 LU in one place. Cause, probably: chords beat, and my curve has only 11 points measured over 0.8 s. Goal: no step over 2 LU, no step back over 0.5. Cure to try: 33 points, 2 s each, mean of three chords.
- **Peaks over 0 dBFS.** +2.9 dBFS, with the pulse +4.5. A guard at the end is needed, and less gain per finger in large chords: 6 dB divided by the root of the number of notes [report 34].
- **Motion was not heard at first.** Tremolo strings over strings: mute them and the best band falls by 0.6 dB. Five other sources at the same level: 0.5 to 1.3 dB. At 6 dB more, strings in eighths pass with **3.7 dB**. The pulse above 1 kHz then has a strength of 0.33, against 0.02 without them. Bells and wavetable in eighths miss with 2.9 and 2.3 dB, rain 2.3, grains 1.6. **So Motion needs a rhythm and a level set after its filter, and the mute test must also count rhythm.**
- The other three layers pass the mute test (3 dB in the own band): Ground 20, Body 7, Air 7 dB.

### 2.7 First version and later

**Must be ready first:**
1. The reader, loops from our engines, the disk store, the live start.
2. Four layers, soft and loud, the computed level curve, the guard.
3. Eight knobs, Press, Slide, Side, 32 notes.
4. Two inside effects.
5. **60 presets that a human has heard**, six in each of ten groups. Not 150.
6. The ten groups as the first screen.

**Second step:** Morph map with four corners, two readers per voice, the other 65 ideas that need no recordings, a live layer, "Send to Layer Synth" from every tool.

**Sound packs, later:** all free of rights (CC0), taken only on request, one by one [report 32]: Orchestral Percussion 200 MB first, because it needs no loops. Then Strings 165 MB. Then Harp and Tuned Percussion, Woodwinds, Brass, Grand Piano. Together about 1,250 MB. Use: a recorded start of 0.2 to 0.4 s joined to our own held sound over 80 to 150 ms. **What we must not promise:** a realistic orchestra. No free choir, brass sections or legato were found. We say "orchestral colours". Preset names contain no "section" and no "orchestra" until a human has listened.

**Work:** reader and loops *large*. Level curve and guard *small*. Preset checks *small*. 60 presets *medium*. First pack with its tool *medium*, each further pack *small to medium*.

**Test without Live, for every preset, by script:**

| Test | Pass |
|---|---|
| Press from 0 to 100 % | 15 to 20 LU, at least 1 octave brighter |
| Steps of 5 % | none over 2 LU, none back over 0.5 LU |
| Mute each layer | at least 3 dB in its band, or three times the rhythm |
| 1, 4, 10, 16, 32 notes, all pressed | peak under 0 dBFS, load under 10 %, worst block under 15 % |
| Loop against live engine | under 1 dB mean per third, under 3 dB worst |
| Under 80 Hz | the same left and right |
| Loading | first sound under 150 ms, all under 8 s, second time under 0.5 s |

**Try it before building:** on the first day with Live, put four of our tools into one Instrument Rack by hand, with Press on Dynamics. If playing that is not a joy, stop and think again.

### 2.8 Preset ideas: 154 in eleven groups

How to read: *Ground; Body soft > loud; Air; Motion*. No mark: only our own engines. [2]: second step. [P]: needs a pack. The first six without a mark in each of the ten Layer Synth groups are the 60 for the first version. The last group belongs to Rise & Hit. 126 have no mark, 12 have [2], 16 have [P]. No name is used twice, and none exists among our 1,654 preset names of today [measured, by script].

**Warm walls** (14)

- Lamp left on: analogue sub; string machine > analogue; soft choir; slow drift
- Wool and copper: phase bass; analogue > brass; none; slow drift
- First light in valley: low strings; string machine > strings; overtones; grains
- Slow tide coming in: analogue sub; phase > wavetable; string machine; 8-bar swell
- Six coats of varnish: low strings; strings > string machine; choir; none
- Red velvet curtain: organ 16 foot; string machine > brass; none; slow drift
- Bridge at evening: analogue sub; analogue > analogue wide; bells far; 1/8 pulse
- House full of sleepers: soft reeds; choir > strings; breath; none
- Amber in the hand: FM sine; FM pad > phase; glass; slow drift
- Long way home: analogue sub; string machine > analogue; moving string; 4-bar swell
- Paper lanterns rising: none; grains choir > strings; overtones; grains up an octave
- Ground swell [2]: drone; analogue > low brass; none; 16-bar swell
- Wide as the plain [2]: low strings; strings > brass; choir; grains
- Sunday engine [2]: organ; organ > organ full; string machine; rotor

**Bowed** (14)

- Frost on the strings: none; strings near bridge > strings; high strings; tremolo
- One bow, then many: low strings; one player > four players; high strings; none
- Letters never sent: low strings; strings soft > strings pressed; solo voice; none
- Low bows, slow anger: low strings; low strings > low brass; none; tremolo
- Horsehair and iron: bowed metal; strings > bowed metal; high strings; none
- Dust in the hall: none; string machine > strings; breath; grains
- Harmonics at dawn: none; strings light > overtones; bowls rubbed; slow drift
- Eight bars of longing: low strings; strings > string machine; choir; 8-bar swell
- Bows on the breeze: weather; strings > strings; grains; gusts
- Trembling floor: low strings; strings tremolo > low brass; none; tremolo
- Glass fiddles [2]: none; overtones > strings; glass; 1/16 light
- Short bows, close [P]: plucked low; recorded short strings > strings; none; 1/8
- Row of basses [P]: recorded basses > low strings; low strings; none; none
- Pinched and plucked [P]: plucked; recorded plucked > plucked; bells; 1/8

**Brass** (14)

- Gate opens: low brass; reeds > brass; none; none
- Iron morning: analogue sub; brass soft > brass blaring; high brass; none
- Six horns on a hill [2]: low brass; brass far > brass near; none; none
- Ship in the fog: low brass alone; low brass > fuzz brass; none; beating at half pitch
- Copper sky: FM bass; FM brass > analogue brass; strings; slow drift
- Rust and thunder: low brass; brass > phase saw; bowed metal; growl by press
- Wall of bells and brass: low brass; brass > brass; struck bars; 1/4 strike
- Old king wakes: drone; low brass > low brass; choir; 8-bar swell
- Breathing metal: breath; reeds > brass; none; breath noise
- Mountain answering: low brass; brass > brass; echo of itself; 1/2 echo
- Two notes of doom: analogue sub; low brass > wavetable growl; low choir; none
- Soft gold: none; brass muted > brass; string machine; none
- Trombones in a tunnel [P]: recorded trombone > low brass; brass; none; none
- Fanfare in the rain [P]: weather; recorded trumpet > brass; strings; drops

**Voices** (14)

- Cold cathedral: organ 16 foot; choir > choir open; breath; none
- Nobody on the stairs: none; one singer > choir; breath; slow drift
- Hum before words: soft reeds; closed mouths > open mouths; none; none
- Hundred quiet voices: low choir; choir > choir; grains choir; grains
- Vowels turning: analogue sub; choir ah > choir ee; overtones; vowel path 2 bars
- Choir under ice: drone; choir > glass; bowls; slow drift
- Mouth of the cave: low choir; low choir > low brass; breath; none
- Angels with engines: phase bass; choir > wavetable; high choir; 1/16 gate
- Whisper wall: none; breath > choir; breath; stutter
- Child on the top stair: none; one singer > strings; bells; none
- Monks at the turbine: low choir; low choir > drone; none; beating at half pitch
- Prayer wheel: moving string; choir > choir; bowls; 1/4 turn
- Sung through a wire [2]: none; choir > phase; none; formant steps
- Voices as weather [2]: weather; choir > choir; weather; gusts

**Pulses** (14)

- Clock behind the wall: kick soft; analogue pluck > FM; none; 1/8 steps
- Running, not looking back: low strings; strings > strings; bells; 1/16 strings
- Countdown in blue: analogue sub; phase pluck > wavetable; none; 1/16 steps
- Heart, two rooms away: kick; string machine > strings; none; 1/4 heart
- Wheels at night: analogue sub; analogue > analogue bright; grains; 1/8 dotted
- Morse from the deep: FM bass; FM > FM bright; bowls; uneven steps
- Bows in sixteenths: low strings; strings > brass; high strings; 1/16 strings
- Metal rain machine: struck bars; struck bars > overtones; drops; 1/16 drops
- Five against the floor: kick; analogue pluck > phase; none; 5 steps over 4
- Generator hall: drone; wavetable > wavetable; none; 1/8 gate
- Patient machine: FM bass; chip soft > analogue; none; 1/4 to 1/16 with press
- Pulse of glass: none; glass > overtones; bells; 1/8 dotted
- Walk into the storm [2]: low strings; strings > brass; weather; 1/8 strings
- Drummers under the hill [P]: recorded drum; analogue > brass; none; 1/16 hands

**Bells and glass** (14)

- Snow on a music stand: none; bells soft > bells; glass; none
- Bowls in the crypt: bowl low; bowls struck > bowls rubbed; overtones; none
- Chimes after the war: low choir; bars > bells; strings; slow random
- Ice organ: organ; glass > organ; overtones; none
- Little lights below: none; FM bells > FM bells hard; grains; grains
- Frozen carousel: none; bells > chip bells; string machine; 3/4 turn
- Silver on silk: analogue sub; string machine > strings; bells; none
- Bells under the ground: low bell; low bell > bowed metal; none; none
- Glass towers: FM bass; overtones > glass; high glass; 1/8 light
- Star map: none; bells > overtones; grains; slow random
- Broken music box: none; bells detuned > struck metal; none; uneven steps
- Halo of coins: none; struck metal > bowls; shimmer; none
- Harp in the ruins [P]: recorded harp > plucked; strings; bells; none
- Celesta for two ghosts [P]: recorded celesta > FM bells; choir; none; none

**Low grounds** (14)

- Bedrock: pure sub; drone > low brass; none; none
- Under the ice sheet: pure sub; low bowed metal > drone; none; slow drift
- Cellar full of engines: pure sub; phase growl > wavetable; none; 1/8 gate
- Whale road: pure sub; low strings > low reeds; far voices; glide
- Black water: pure sub; analogue dark > analogue; none; 16-bar swell
- Tectonic: pure sub; chaos > fuzz brass; none; beating at half pitch
- Lowest organ pipe: organ 32 foot; organ > drone; breath; none
- Slow giant steps: kick long; low strings > low brass; none; 1/2 steps
- Tunnel air: pure sub; weather > drone; none; gusts
- Weight of water: pure sub; moving string > low strings; none; none
- Furnace door [2]: pure sub; FM growl > FM growl; bowed metal; growl by press
- Double floor [2]: pure sub; low strings > phase; low choir; none
- Great drum, endless [P]: recorded drum roll; drone > low brass; none; roll
- Gong under glass [P]: recorded gong; low bell > bowed metal; glass; none

**Dark and tense** (14)

- Something in the pipes: pure sub; bowed metal > chaos; none; slow random
- Teeth of the bow: low strings; strings at bridge > strings scraped; high strings; none
- Breath held too long: none; breath > high strings; none; none
- Wrong floor: drone; choir close notes > choir; none; slow drift
- Needles: none; high strings > overtones; glass; 1/16 random
- Crawling ceiling: low strings; slow glides > brass; grains; glides
- Red corridor: pure sub; phase > chaos; none; heart 1/4
- Engine that hates you: drone; chaos > wavetable growl; bowed metal; press growl
- Two notes too close: none; beating pair > beating pair; none; beating 30 to 90 Hz
- Insects at the wire: none; grains > chaos high; weather; stutter
- Doll with a motor: none; bells detuned > chip; none; uneven steps
- Smile in the dark: low choir; choir > overtones stretched; none; slow stretch
- Metal dreams of rust [2]: bowed metal; bowed metal > struck metal; breath; slow random
- Scrape of the hull [P]: recorded bowed metal; bowed metal > drone; none; none

**Air and weather** (14)

- Edge of the map: weather; string machine > choir; weather; gusts
- Rain on tin gods: none; tuned drops > struck bars; weather; drops
- Dune song: drone; weather > moving string; none; gusts
- Sea seen from space: pure sub; phase > strings; surf; 16-bar swell
- Birds made of glass: none; glass > overtones; grains up; random high
- Forest at half speed: soft reeds; grains reeds > reeds; weather; grains
- Aurora: none; overtones > string machine; glass; path 8 bars
- Desert radio: drone; phase > lo-fi strings; hiss; slow random
- Wind learns a chord: weather; weather tuned > choir; none; gusts
- Cloud factory: none; grains strings > strings; grains; grains
- Moss on the north side: soft reeds; string machine dark > strings; none; slow drift
- Orbit decay: pure sub; terrain > terrain rough; glass; path 16 bars
- Thunder in the next county [P]: recorded drum; weather > low brass; weather; slow random
- Wood, wind and one flute [P]: weather; recorded flute > reeds; breath; none

**Small and near** (14)

- One reed, one room: none; one reed > reed pressed; breath; none
- Tin whistle at sea: none; lead sine > lead bright; breath; vibrato
- Violin with a cough: none; one bow > one bow pressed; bow noise; none
- Toy piano, big heart: none; bells short > struck metal; string machine; none
- Pocket choir: none; two singers > three singers; breath; none
- Old lute, new strings: none; plucked soft > plucked hard; string resonance; none
- Lullaby motor: none; electric piano > bells; string machine; 1/8 light
- Kettle and cello: breath; low bow > low bow pressed; none; none
- Thumbs on wood: none; bars soft > bars hard; plucked; none
- Kitchen gamelan: low bell; struck metal > bowls; none; 1/8 uneven
- Singing saw: none; lead > lead with choir; glass; vibrato
- Last match in the box: none; electric piano > phase; grains; none
- Upright by the door [P]: recorded piano > electric piano; string machine; none; none
- Clarinet in a coat [P]: recorded clarinet > reeds; none; none; none

**Rises and hits (Rise & Hit)** (14)

- Four bars to the edge: noise and filter; 4 bars; hit with sub
- Eight bars, no mercy: strings up two octaves; 8 bars; low brass hit
- Stairs without end: endless tone; 16 bars; no hit
- The floor drops: fall of two octaves; 2 bars; sub
- Lift with a cut cable: endless fall; 8 bars; metal hit
- Reverse the bell: bell backwards; 1 bar; bell
- Bows climb in clusters: strings, each voice its own path; 8 bars; none
- Breath before the blow: breath; 1/2 bar; gap 1/4; drum and sub
- One blow, long hall: no rise; drum, metal, sub; 6 s tail
- Iron door shuts: no rise; struck metal, noise; 4 s tail
- Sub only: no rise; sine fall 90 to 32 Hz; 3 s
- Pass by the ear: whoosh left to right; 1 bar; none
- Choir to the brink [2]: choir, vowel opens; 8 bars; choir cut
- Timpani run up [P]: recorded roll; 4 bars; recorded stroke

## 3. Layered effects

### 3.1 Both, but in this order

**Multi-Effect**: one tool, twelve fixed chains, always the same eight knobs: Push, Tone, Dirt, Motion, Space, Length, Weight, Mix. Not a container. You choose a chain, you do not build one.

Why a tool first:
- 16 of 18 programs we looked at can load us [report 35]. Racks as we write them open only in Live.
- Our Rack writer cannot do it yet: one chain only, and only the first plugin's knobs [read].
- Dry and wet must arrive together. A shift of 82 samples makes holes of 44 dB [report 31]. Inside one tool we control this. For parallel chains in a Live Rack I found no official statement that they are lined up. A help page says only that the program delays all tracks to the slowest one [snippet, [Delay Compensation FAQ](https://help.ableton.com/hc/en-us/articles/209072409)].

Why Racks second: a Rack shows each tool, so a user can learn and change it. Live's Racks also store variations and have a random button [snippet, [Macros and Variations FAQ](https://help.ableton.com/hc/en-us/articles/360019103480)]. **Work:** Multi-Effect *medium* once the inside effects of Layer Synth exist, *large* without them. A better Rack writer *medium*. It needs a frame saved by Live.

### 3.2 The twelve chains

Settings, ranges and measurements stand in report 31, section 4. They are drafts for the ear.

| # | Chain | For | Order | Push does | Load, delay [report 31] |
|---:|---|---|---|---|---|
| 1 | **Section** | one voice becomes many | Drive, Doubler, Chorus, Rooms, EQ | more players | 8.6 %, 1.7 ms |
| 2 | **Halo** | a light above a chord | Drive, Chorus, Smooth, Shimmer | the light grows | 16.9 %, 1.7 ms |
| 3 | **Held chord** | a bed that never ends | Freeze, Drive, Chorus, Smooth | melts longer | 10.5 %, 87 ms |
| 4 | **Grain cloud** | plucks become dust | Granular FX, Drive, Delay, Smooth | thicker cloud | 14.6 %, 1.7 ms |
| 5 | **Big brass** | the low blast | Drive, Doubler, Multiband, EQ, Tremolo, Rooms, Utility | +7 LU | 10.6 %, 1.7 ms |
| 6 | **Big hit** | a drum becomes a building | Transient Shaper, Drive, Rooms, Utility, EQ, Clipper | +9 LU | 11.4 %, 5.5 ms |
| 7 | **Rise** | into the next part | Filter, Frequency shift, Phaser, Smooth, EQ | 0 to 100 % over the bars | 12.3 %, 1.6 ms |
| 8 | **Fall** | the machine stops | Half-time, Tape, Filter, Delay, Smooth, EQ | slower, darker | 15.4 %, 5.1 ms |
| 9 | **Pulse** | a held chord in sixteenths | Volume Shaper, Filter, Delay, Smooth, Ducker | deeper gate | 12.1 %, 3.2 ms |
| 10 | **Metal** | drums become sheets | Resonator, Ring, Drive, Rooms | more metal | 14.0 %, 1.8 ms |
| 11 | **Wall** | one loud sheet | Smooth, Drive, Chorus, EQ, Rooms | +5 LU | 11.8 %, 1.7 ms |
| 12 | **Old speaker** | a small machine next door | Lo-fi, Amp, EQ, Rooms | older | 14.6 %, 4.3 ms |

Changes I ask for:
- **One delay for all chains: 266 samples (5.5 ms).** Then changing the chain never changes the delay. Only Held chord is later. There the dry sound stays on time and the bed comes 82 ms behind it. It fades in over 400 ms, so I expect no harm [estimate].
- **"Section" needs another shown name:** *Many players*. The word promises real players.
- **Amp in Old speaker** costs 9.6 % of a core. Use only its cabinet.
- **Smooth to Rooms** where only a room is needed: 4.5 % against 1.5 % [report 31].
- **Surprise button** with a lock per knob. 72 random positions gave no peak over -0.9 dBFS [report 31].

**Test without Live:** each knob from end to end changes the sound by at least 3 dB, 0.3 octaves or 8 points of width. 74 of 84 pass today [report 31]. Only Push and Weight may change loudness by more than 2 LU. Mix at 50 % on a click: no hole over 3 dB. Chain change while sound runs: no click. Load under 15 % for every chain (Halo and Fall fail today).

### 3.3 Rise & Hit

A rise must land. That is a matter of the clock, not of an effect. Knobs: Length (1/2 to 32 bars), Climb, Open, Noise, Gap (0 to half a beat), Hit, Boom, Tail. Hold a key: it climbs and lands on the bar. Let go early: it falls. The pitch follows the key, so a chord can climb. The endless tone is a kind of Climb: eight sines, an octave apart. *Medium.* **Test without Live:** lands within 1 ms at 40 to 200 beats a minute and through a change of tempo. Loudness grows by 5 to 8 LU. No low end left before the hit. The endless tone stays within 0.1 LU.

## 4. Chords

### 4.1 The promise

Any number of notes, any instrument, every finger counts, no click, and the program tells you when it thins the sound out.

1. **Movement on a grid of 32 samples.** Today each finger cuts the block. With 32 moving fingers this alone brings Additive from 21.7 to 4.1 % of a core [report 36]. *Small per tool, medium for all.* First job of all.
2. **One voice pool for every instrument.** 32 voices. The quietest note leaves, never the lowest or the highest. *Medium.*
3. **The ladder.** Fewer players per note over 8, 16, 24 notes. Three words: Best, Automatic, Light. *Medium.*
4. **Fifteen fingers have their own channel** in MPE. From the 16th note the older one freezes [report 34]. Plucked and held notes in clips are not touched by this.

### 4.2 Instruments with one voice today

Bass Synth, Lead Synth and Kick. The owner said: a synth should have chords. So **Play: One line, Chords** in Bass and Lead. In Chords each finger has its own glide and vibrato, up to 8 notes. *Medium.* The price per voice is not measured, so measure it first. If 8 notes cost over 10 % of a core, stay at 4. Kick stays at one: two deep drums at once only cancel each other.

### 4.3 Per finger

| Gesture | In a chord |
|---|---|
| **Press** | swells this note only. Level gain 6 dB / root of the number of notes. Colour does not shrink |
| **Slide** | tone of this note, counted from where the finger landed |
| **Side** | pitch or vibrato of this note, with a dead zone, so chords stay in tune |
| **Strip, Wheel, Pedal** | the whole chord |
| **Lift** | fast lift: short end. Slow lift: long end |
| **Fingers** | Each, Strongest, Average, Together. For things all notes share |

**Movement per finger:** a choice, "Movement runs: per note, together". Per note: every note starts its own swell when it is struck and Press sets its depth. A chord of four then moves like four players. Ten notes with ten movements must stay inside the load limit of section 2.7. *Medium.*

### 4.4 Chord helpers

Four controls on page 3 of 12 instruments that hold notes (Layer Synth, Synth, Wavetable, FM, Vector, Additive, Granular, Drone, String Machine, Strings, Winds & Brass, Voice Synth):

| Control | Values |
|---|---|
| **Chord** | Off, Octave, Fifth, Three notes, Four notes, Learn (play a chord once, then one key gives it) |
| **Voicing** | As played, Open, Wide, Low note down. Nearest: each note goes to the closest new one |
| **Spread** | 0 to 2 octaves |
| **Strum** | 0 to 400 ms, up or down. Players of one note start 5 to 60 ms apart by themselves |

"Three notes" and "Four notes" stay in the key: the tool uses the key that Live gives us, or its own choice. A chord from one pad shares the finger: press it and all notes swell. The Max devices Chords, Strummer and Voice Leading stay for people who want more. In other programs the four controls are all there is. *Medium, once, in shared code.* The other 15 instruments do not get them. Drums do not need them. Where a tool has no room under 63 controls, it does without.

**Test without Live:** 1, 4, 10, 16, 20, 32 moving notes for each instrument. Mean load under 10 %, worst block under 15 %. No click: no step at voice change over -60 dB. After lift no other finger moves the note. Nearest: total distance never larger than with "As played", for 1,000 random chord pairs. Strum within one sample.

## 5. Finding the right sound in ten seconds

### 5.1 One use, a few words, a star

- **13 uses, the same everywhere:** Bass, Keys, Pads, Leads, Plucks, Bells & Mallets, Strings, Winds & Brass, Voices, Drums, Percussion, Textures, Hits & Risers [report 33]. In the folder, in the window, on the web page. Never deeper than two steps.
- **Tags from a fixed list of 67 words.** Today there are 747 different tags, 263 used once [report 33].
- **Layer Synth has ten groups of its own**, by picture and not by instrument: Warm walls, Bowed, Brass, Voices, Pulses, Bells and glass, Low grounds, Dark and tense, Air and weather, Small and near. Each preset also has one of the 13 uses.
- **Every sound knows four numbers**, measured from its own render: dark to bright, short to long, still to moving, thin to wide. They sort the list and draw the map.

### 5.2 Search words

One word file for the window, the web page and the tags. It holds what people type, not what we call things: "braam" leads to *Ship in the fog*, "riser" to Rise & Hit, "reese" to Bass Synth, "lofi" to Tape & Lo-fi. Those words stay in the search file and never become names. Test words: 202. Tool names alone find 25 of them today, with Racks and Max devices 67, with our own search words, presets and tags 154 [report 33]. **Splitting tools alone does not help:** 41 words from tool names, but with the 33 Racks that stay only 63. With 36 Racks named after sounds ("Sub Bass", "Vinyl Crackle", "Gated Reverb") it was 99 [report 33]. So ship those 36 as well. They need one tool each, and our Rack writer can do that. Goal: 180, and for the rest an honest "We do not have this. Nearest: ...". *Small.*

### 5.3 Stars and the way back

- **Star** on every sound, one file for all tools, kept when tools are updated.
- **Trail:** the last 20 sounds and states, back and forward. Hold a key to hear the one before.
- **Similar, Opposite:** two buttons at each sound. Worked out once, from our own renders.
- **Surprise** inside one use, with locks for notes, effects, filter.
*Medium, once, in shared code.*

### 5.4 The first screen

**In the program's browser:** a folder "Start here" with **16 tools**: Layer Synth, Synth, Bass Synth, Wavetable Synth, FM Synth, Electric Piano, Strings, Step Synth, Drum Kit, Kick, Drive, EQ, Compressor, Reverb, Delay, Multi-Effect. Sampler joins when it can load files.

**In Layer Synth:** ten large tiles, one per group, each with a line in plain words. Touch a tile: 14 sounds, dark to bright. The sound changes while the chord is held. Three moves from an empty track to a sound: tool, tile, sound. All other tools open on their eight knobs, with the name of the sound large on top.

**On a Push:** knob 1 of a browse page turns the group, knob 2 the sound, knobs 3 and 4 filter dark to bright and still to moving. A map on the 64 pads needs a Max device. *Later.*

**Test without Live:** script counts moves from the start to each of 154 sounds: at most three. Every search word gives at least three sounds or an honest answer. Loading a neighbour under 150 ms. **What a script cannot say:** whether it takes ten seconds. That needs five people and twelve tasks [report 33].

## 6. What I would not build

| Not | Why |
|---|---|
| A free container for effects | Every program has one. Twelve good chains with one set of knobs help more |
| A separate orchestra tool | Two front doors for one wish. Layer Synth has a group for it |
| A tool with thousands of presets | A person must have heard each. 1,093 instrument presets of today are not sorted yet |
| Our own tool for the low brass blast | It is a preset and a chain |
| More than four layers | Two of my four already struggled to be heard |
| Dynamics that is only louder | It must also get brighter, or it is a volume knob |
| All engines live in all layers | 21.8 % for four notes |
| Loading packs without asking | Up to 1,250 MB |
| Reading protected libraries of others | Rights. People can use them in a Rack beside us |
| Free wiring of everything to everything | Eight knobs and three finger directions, each with one clear job |
| Surround with more than two channels | Not asked for, large, cannot be tested here |
| Rows of levels, pitches and sounds that each repeat with their own length | A patent register must be checked first [report 30]. Nobody has done it |
| Moving string as a tool | Nobody searches for it. It lives on as a source |
| A third FM tool | Feedback FM may become a mode of Drone Synth later |

## 7. Order and price

| Step | What | Work | Done when |
|---:|---|---|---|
| 1 | Grid of 32 samples, voice pool, ladder | medium, three times | 32 moving notes under 10 % in every tool |
| 2 | Tool list, names, knobs, null tests, 36 Racks named after sounds | 29 small, most of 22 medium | script finds no lost engine, no wrong knob |
| 3 | Uses, tags, search words, star, trail | medium | 180 of 202 words |
| 4 | Hand-made Rack of four tools in Live | small, needs the owner's computer | the owner wants to go on playing |
| 5 | Layer Synth, first version | large | table in 2.7, 60 heard presets |
| 6 | Multi-Effect | medium | table in 3.2 |
| 7 | Rise & Hit, Step Synth | medium each | lands within 1 ms |
| 8 | FM Synth growth, FM Bass & Drums up to the stop | medium each | 9 of 12 pairs |
| 9 | Sampler, pack tool, Orchestral Percussion | large | loads in 0.5 s |
| 10 | Strings and the other packs | small to medium each | blind test |

Steps 1 to 3 are needed whatever else is chosen. Step 4 decides about step 5.

**Only Live or a Push can answer:** whether parallel chains in a Rack are lined up. Whether changing Mode in Freeze interrupts the song. How Push cuts names of 16 letters. Whether a new sound may load while a chord is held. Whether the hand likes Dynamics on Press with a curve of 1.5.

## 8. Assumptions, and what I am unsure about

- The owner's word "Oberon" may mean a large film library or a layered synth. Report 30 gives 45 % to the most likely one. This plan fits all four guesses.
- The owner's own sources lie on his computer and come later. Nothing here waits for them.
- Four names of the present list go away. The owner named analogue, bass and lead as one family before. I split them because he now asks to think more openly. **He should confirm it.**
- My loop reader is a small test program, not our code. Real code may cost up to twice as much [estimate].
- All load numbers come from a shared machine with an older build of our library.
- One chord, one set of sounds and one length of swell were tested. Other keys may behave worse.
- Layering, morphing between two states and random variation: nobody could open a patent register [report 30].
- The 154 preset ideas are descriptions. None exists as a sound yet.
- 60 heard presets need many hours of listening by a person. I cannot say how many.
- Knob names shared by two modes were judged by one person.

## 9. How the numbers were made

Scripts and results: `design2/p2/`. `reader.c` price of the loop reader. `zones.py` time to make loops. `swell.py`, `mix2.py`, `mix3.py` one finger, mute tests. `loop.py` loop against engine. `tools2.py` tool list and pairs. `presets.py`, `pcheck.py` names. They run our own library offline at 48 kHz. Nothing in the repository was changed.
