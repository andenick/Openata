# Proposal 3: the newcomer and the producer

Written 28 December 2026. Nobody here has Live, Max or a Push. Nothing below was tried in a music program or heard by a person.

Marks: [measured] by me or by a report, offline. [read] in our own files. [memory] and [estimate] as they say.

Cost: **S** small = tables, texts, generated files, no new sound code. **M** medium = new code in one place, with tests. **L** large = a new engine, or a change in every instrument.

Two people wrote this. One opened Live for the first time last week. One finishes a track every day. Where they disagreed, it says so.

## 0. The answer on one page

1. **56 tools instead of 35, but only 16 in front.** 26 instruments, 30 effects. Every name is one thing a person would type. The newcomer never sees the list of 56, only 16 starters and folders by use.
2. **One rule for modes.** Two engines share a tool only if at least 6 of the 8 first knobs keep their meaning. If not, the engine gets its own tool, provided that its name is a word people type. 10 finished tools keep 23 modes (today 14 tools with 47), plus the two of Sampler.
3. **FM: two tools.** FM Synth for chords. FM Bass & Drums for low and struck sounds, on trial.
4. **Step Synth** is the old Groovebox with 13 engines instead of 8.
5. **Layer Synth** is the film instrument. It is also the one door: it can play any of our 861 instrument bank presets [counted] with the same eight knobs.
6. **Multi FX** plays prepared chains with the same eight knobs. All twelve chains ship as Racks first; eleven of them fit into the tool.
7. **An engine without an everyday name gets no tool.** Its sounds live on in Layer Synth. That is where the presets of Moving string and Multi go.
8. **Chords come before everything else.** A tool that cannot hold ten moving fingers is not finished.

What we would do first is in section 7.

### Three things I measured for this proposal

All offline with our own library, one process, 48 kHz. Scripts: `p3_bake.py`, `p3_tone.py`, `p3_check.py`, `p3_words.py` in the same folder.

**A. Rendering a sound to short loops is quick, but only some sounds survive it.** Ten notes of 7 s (five keys, two strengths) took 0.6 to 1.8 s for each of 16 presets [measured]. Then I played one loop 3 and 6 semitones higher and compared it with the live note in thirds of an octave. The last column shows how much the live note differs from itself.

| Sound | 6 semitones up: mean difference | Same note twice |
|---|---:|---:|
| Bowls 0.3, Terrain 1.0, Moving string 1.0, Synth 1.1, Chaos 1.1, Wind & Rain 1.3, Wavetable 1.4, FM 1.7 dB | 0.3 to 1.7 dB | 0.0 to 1.6 dB |
| String Machine 3.2, Vector 3.6, Additive 4.1, Drone 4.6, Winds & Brass 4.6, Voice 4.7, Granular 4.8, Strings 6.4 dB | 3.2 to 6.4 dB | 0.1 to 1.7 dB |

At 3 semitones Strings are still 3.3 dB off and Voice 5.9 dB. A sound with a body or a throat does not move. One preset per engine, so this is a hint, not a law. One warning inside the good group: Chaos was 3.1 dB off at 3 semitones.

**B. "Tone" is not one thing.** I turned the most fitting control of each of 29 engines from 15 to 85 %. Only 13 of 29 got brighter by half an octave or more. Loudness moved by up to 27 LU (Synth, Cutoff) [measured, 3 presets each]. So eight common knobs cannot be a table that points at old knobs. They need their own sound code after the layer, with level correction.

**C. Names.** 202 search words of report 33: 48 are found in my tool names, 25 in the plan's. With modes 55 against 52. With 84 Racks 112. I chose the Racks after seeing the misses, so 112 is not a fair test [measured].

## 1. The list of tools

### 1.1 Why more names and not fewer

- The newcomer says: 35 or 56 rows, both are more than one screen. I will not read either. What hurts is opening "Texture Synth" and meeting "Edge" and "Warp".
- The producer says: "I type. If I type *clipper* and nothing comes, it does not exist."
- Racks exist only in Live. In the 13 other programs that load our VST3, the tool name is the only name [read, report 35].
- 40 of the 56 hold exactly one engine. A single engine needs no mode table and no null test per mode, so most splits remove work [read, report 33].
- After the first release a tool can be added, but not removed [read, REBUILD]. So a new tool may come later without harm. A wrong name may not.

**If 56 is too many**, take back in this order. Each step costs findability, not sound: Tremolo into Volume Shaper; Freeze into Reverb; Leveler and Multiband Comp into Compressor; Half Time into Stutter; Clipper into Drive (50 left); Drone Synth and Wind & Rain only as sounds in Layer Synth (48 left).

### 1.2 Instruments (26)

"Start" marks the 16 tools in front. If Layer Synth or Sampler ships later, Wavetable Synth and Voice Synth stand in for them.

| # | Tool | What it is for | Inside | Change against tools.json | Cost |
|---:|---|---|---|---|---|
| 1 | **Synth** (start) | Warm and classic sounds: pads, basses, brass, stabs | modes Analogue (vesper), Phase (bend) | Bass and Lead leave. Phase comes in from Digital Synth: 8 of 8 knobs mean the same. Wave replaces Drive on page 1 | S |
| 2 | **Bass Synth** (start) | One low voice that slides and accents | nettle; single | Was a mode of Synth | S |
| 3 | **Lead Synth** | One gliding, singing voice | wand; single | Was a mode of Synth | S |
| 4 | **Wavetable Synth** | Modern moving and wide sounds | loom; single | Was a mode of Digital Synth | S |
| 5 | **FM Synth** (start) | Chords and keys: electric keys, bells, glass, plucks, soft pads | sextet; single | Was a mode of Digital Synth | S, then M for more voices |
| 6 | **FM Bass & Drums** | Growl, wobble, stabs, kicks, snares, metal: one sound per copy | new, single | New engine, on trial | L |
| 7 | **Vector Synth** | Play a map of sounds with a fingertip | modes Corners (compass), Terrain (orbit) | Corners and Terrain leave two different tools and share one. Terrain's Brightness knob runs backwards inside | M |
| 8 | **Additive Synth** | Sound drawn from single partials | partials; single | Was a mode of Digital Synth | S |
| 9 | **Chip Synth** | 8-bit and game sounds | pixel; single | Was a mode of Digital Synth | S |
| 10 | **Granular Synth** | Clouds made of small grains | mist; single | Was a mode of Texture Synth | S |
| 11 | **Drone Synth** | Endless living tones, from calm to wild | modes Drone (hollow), Chaos (thicket) | Drone and Chaos leave Texture Synth together. 7 of 8 knobs mean the same | M |
| 12 | **Wind & Rain** | Wind, rain, sea and storm, playable | weather; single | Was a mode of Texture Synth | S |
| 13 | **Electric Piano** (start) | Tine and reed pianos | tine; single | Room replaces Tone on page 1 | S |
| 14 | **Organ** | Drawbar organ with rotating speaker | drawbar; single | New knob Open bars: 0 leaves the bars as drawn, up opens them all. Level and 16 foot leave page 1 | S |
| 15 | **String Machine** | Seventies ensemble strings | hearth; single | Space replaces Age on page 1 | S |
| 16 | **Strings** (start) | Bowed violin to bass, one to four players | rosin; single | Plucked leaves. Own words come back: Players, Bow force, Bow place | S |
| 17 | **Plucked Strings** | Harp, guitar, sitar, koto | zither; single | Was a mode of Strings | S |
| 18 | **Winds & Brass** | Clarinet, saxophone, flute, brass | reed; single | Players replaces Growl on page 1 | S |
| 19 | **Voice Synth** | Singers and choirs | vowel; single | Unchanged | S |
| 20 | **Bells & Mallets** | Bells, bars, skins, plates, singing bowls | modes Struck (anvil), Bowls (bowl) | Page 1 gets plain words: Mallet, Position, Release | S |
| 21 | **Drum Kit** (start) | Twelve drums from one copy | rudiment; single | Human replaces Level | S |
| 22 | **Kick** (start) | One kick drum | thud; single | Hold replaces Level | S |
| 23 | **Hand Drums** | Skin drums played by hand | palm; single | Human replaces Level | S |
| 24 | **Step Synth** (start) | Hold a key or chord, a drawn pattern plays | satchel + 5 of mosaic; single | Groovebox renamed. Engine list grows from 8 to 13: Pair, Chord, Bars, Air, Dust from Multi. Scale replaces Level | M |
| 25 | **Sampler** (start) | Play, cut and stretch your own sound | new; modes Keys, Slices | Unchanged plan: Keys and Slices | L |
| 26 | **Layer Synth** (start) | The large film instrument, and the player for every sound | new; four layers | New. Section 2 | L |

### 1.3 Effects (30)

"As planned" = the work of REBUILD, nothing added.

| # | Tool | What it is for | Inside | Change against tools.json | Cost |
|---:|---|---|---|---|---|
| 1 | **Drive** (start) | Warmth to fuzz | ember; single | Tape, Lo-fi and Clipper leave | S |
| 2 | **Clipper** | Cut peaks off drums and mixes | shear; single | Was a mode of Drive (3 of 8 knobs fitted) | S |
| 3 | **Tape & Lo-fi** | Tape machine; worn speaker and sampler | modes Tape (reel), Lo-fi (keepsake) | Tape and Lo-fi leave Drive together (7 of 8 fit) | M |
| 4 | **Guitar FX** | Pedal, amp, cabinet, delay, reverb | backline and pedal, delay, reverb; chain | Unchanged chain | as planned |
| 5 | **EQ** (start) | Eight bands, and taming of ringing tones | contour, balm; chain | Unchanged chain | as planned |
| 6 | **Filter** | Sweeps, wah, movement | sluice; single | Unchanged | S |
| 7 | **Compressor** (start) | Even out level | squeeze; single | Multiband and Leveler leave. Ratio gets its real name back | S |
| 8 | **Leveler** | Ride a voice to one loudness | ride; single | Was a mode of Compressor. Its delay goes up to 4,800 samples, Compressor's to 485 | S |
| 9 | **Multiband Comp** | Lift and press three bands | press; single | Was a mode of Compressor | S |
| 10 | **Ducker** | Make room for the kick | modes Volume (pump), Spectral (berth) | Unchanged, 2 modes | as planned |
| 11 | **Gate** | Cut what is quiet | modes Volume (latch), Spectral (sieve) | Unchanged, 2 modes | as planned |
| 12 | **De-Esser** | Tame s sounds | hush; single | Unchanged | S |
| 13 | **Limiter** (start) | Last tool on the track or mix | ceiling; single | Unchanged | S |
| 14 | **Transient Shaper** | More or less attack | snap; single | Unchanged | S |
| 15 | **Reverb** (start) | Smooth, rooms and plates, shimmer | modes Smooth (clearing), Rooms (places), Shimmer (lantern) | Freeze leaves. Pre-delay replaces Character (Shimmer shows Swell there) | M |
| 16 | **Freeze** | Hold a moment for ever | stillness; single | Was a mode of Reverb. Delay of 4,096 samples; the others have 0 | S |
| 17 | **Delay** (start) | Echoes | orchard; single | Ping-pong replaces Character on page 1 | S |
| 18 | **Chorus & Phaser** | Width and slow movement | modes Chorus (sway), Doubler (twin), Phaser (spiral), Frequency shift (skew) | Chorus, Doubler, Phaser, Frequency shift: all 8 places keep their meaning, delay 0 to 240 samples | M |
| 19 | **Rotary Speaker** | Spinning horn and drum | whirl; single | Was a mode of Modulation | S |
| 20 | **Tremolo** | Swinging level, auto pan | tide; single | Was a mode of Modulation | S |
| 21 | **Volume Shaper** | Draw volume and filter over the bar | tracer; single | Was a mode of Modulation | S |
| 22 | **Stutter** | Repeats and fills | scatter; single | Half-time leaves | S |
| 23 | **Half Time** | Half speed, reverse, tape stop | slowtime; single | Was a mode of Stutter | S |
| 24 | **Harmonizer** | Up to three added voices in key | chorale; single | Was a mode of Pitch. Its delay is 739 to 2,134 samples, the Doubler's is 0. The name Pitch goes | S |
| 25 | **Vocoder** | Make a sound speak | graft; single | Carrier, Chord and Contrast on page 1 | S |
| 26 | **Resonator** | Ring in a chord | sympathy; single | Octave replaces Spread | S |
| 27 | **Granular FX** | Turn a sound into grains | cloudbank; single | Spray and Haze replace Spread and Freeze | S |
| 28 | **Utility** | Gain, width, low end | footing, breadth, keel; chain | Unchanged chain | as planned |
| 29 | **Meter** | Loudness, comparison | modes Loudness (plumb), Reference (yardstick) | Unchanged, 2 modes | as planned |
| 30 | **Multi FX** | Eleven prepared chains with the same eight knobs | our effect engines; prepared chains | New. Section 3 | M |

### 1.4 First eight knobs and gestures: instruments

The same in every instrument, and therefore not in the table: Velocity = louder and brighter. Side = pitch, with a small dead zone. Strip = pitch of all notes. Wheel = vibrato. Pedal = hold. Release = how fast a note ends [read, report 34]. Press and Slide are the start values; the Touch group changes them.

| Tool | Knobs 1 to 8 | Press | Slide | Side, second choice |
|---|---|---|---|---|
| Synth | Wave, Cutoff, Resonance, Filter env, Attack, Release, Detune, Width | Brightness | Resonance | Detune |
| Bass Synth | Wave, Cutoff, Resonance, Filter env, Decay, Accent, Slide time, Drive | Open the filter | Decay | Cutoff |
| Lead Synth | Voice, Tone, Vowel, Glide, Vibrato, Double, Air, Room | Volume | Vowel | Vibrato |
| Wavetable Synth | Table, Position, Motion, Unison, Cutoff, Filter env, Sub, Space | Position | Warp | Detune |
| FM Synth | Voice, Brightness, Harmonics, Fade, Length, Release, Dynamics, Chorus | Brightness | Harmonics | Detune |
| FM Bass & Drums | Ratio, Bite, Fade, Feedback, Sweep, Body, Drive, Length | Bite and Feedback | Vowel or Ratio | Wobble rate |
| Vector Synth | Waves, West to east, South to north, Path size, Brightness, Attack, Release, Space | Path size | South to north | West to east |
| Additive Synth | Tilt, Blur, Formant, Formant depth, Fade, Attack, Release, Width | Tilt | Formant | Blur |
| Chip Synth | Voice, Shape, Hit to shape, Decay, Release, Vibrato, Bits, Echo | Shape | Bits | Vibrato |
| Granular Synth | Source, Position, Grain size, Density, Sparkle, Wander, Tone, Space | Bloom (density) | Position | Pan |
| Drone Synth | Interval, Unrest, Feedback, Drift, Tone, Attack, Release, Space | Unrest | Tone | Drift |
| Wind & Rain | Wind, Rain, Colour, Focus, Gusts, Drops, Splash, Space | Storm | Colour | Pan |
| Electric Piano | Type, Hardness, Bell, Decay, Pickup, Drive, Tremolo, Room | Growl | Bell | Tremolo |
| Organ | Open bars, Rotor, Percussion, Key click, Vibrato, Drive, Mic distance, Release | Open bars | Rotor | none |
| String Machine | Cello 16', Strings 8', Violin 4', Tone, Attack, Release, Ensemble, Space | Brightness | Octave | Vibrato |
| Strings | Players, Bow force, Bite, Bow place, Vibrato, Attack, Release, Room | Bow force | Bow place | Vibrato |
| Plucked Strings | Pick, Pluck place, Tone, Decay, Sympathy, Course detune, Box, Room | Bend | Pluck place | Vibrato |
| Winds & Brass | Instrument, Breath, Lip, Bell, Vibrato, Air, Players, Room | Breath | Lip or mute | Growl |
| Voice Synth | Tongue, Mouth, Throat, Tension, Breath, Vibrato, Singers, Room | Sing out | Tongue | Vibrato |
| Bells & Mallets | Material, Mallet, Brightness, Ring, Position, Rub, Release, Space | Rub or bow | Position | Bend |
| Drum Kit | Tune, Length, Material, Snap, Tone, Drive, Human, Room | Roll | Place on skin | Pitch |
| Kick | Tune, Punch, Sweep, Decay, Click, Drive, Tone, Hold | Roll | Decay | Pitch |
| Hand Drums | Tune, Ring, Overtones, Hand, Body, Slap, Human, Room | Palm pressure | Place | Bend |
| Step Synth | Engine, Tone, Shape, Motion, Tail, Swing, Scale, Space | Stutter | Tone | Half speed |
| Sampler | Start, Length, Pitch, Stretch, Cutoff, Character, Release, Space | Swell | Start | Pan |
| Layer Synth | Dynamics, Tone, Dirt, Motion, Space, Length, Weight, Blend | Dynamics | Tone, far to near | Vibrato |

Rules for page 1:

- **Own words only.** No knob is called Shape, Amount or Character unless that is its real name in the engine.
- **Level is never on page 1 of an instrument.** It is knob 10, always in the same place. Knob 9 stays Mode, as in REBUILD; in tools without modes it is the control that presets change most after the first eight.
- **One "how wet" knob is always knob 8** where the tool has one: Space, Room or Mix. 17 of the 26 instruments follow this. The others are Synth, Bass Synth, FM Synth, FM Bass & Drums, Additive, Chip (Echo), Organ, Kick and Layer Synth (Blend). They have no such knob, or a better use for the place.
- Page 1 now holds 60 % of the settings that presets make, against 56 % in the plan [measured, chains and level left out]. Report 33 asked for 70 %. Eight knobs cannot reach that for instruments: their presets set 16 values on average [measured]. I would drop the goal of 70 % and test with people instead.

### 1.5 First eight knobs and gestures: effects

Effects listen to fingers only when notes are sent to them. That comes after the first release. Tools with "-" do not get it at all: nobody presses a mixing tool.

| Tool | Knobs 1 to 8 | Press | Slide | Side |
|---|---|---|---|---|
| Drive | Drive, Character, Bias, Focus, Tone, Dynamics, Output, Mix | Drive | Tone | - |
| Clipper | Drive, Ceiling, Knee, Low guard, Quality, Listen, Output, Mix | - | - | - |
| Tape & Lo-fi | Drive, Wobble, Noise, Age, Speed, Tone, Output, Mix | - | - | - |
| Guitar FX | Amp, Gain, Pedal drive, Bass, Middle, Treble, Delay, Reverb | - | - | - |
| EQ | Low freq, Low gain, Low mid freq, Low mid gain, High mid freq, High mid gain, High freq, High gain | - | - | - |
| Filter | Cutoff, Resonance, Morph, Drive, Envelope, LFO rate, LFO depth, Mix | Cutoff | Resonance | - |
| Compressor | Threshold, Ratio, Attack, Release, Character, Key low cut, Output, Mix | - | - | - |
| Leveler | Target, Range, Speed, Amount, Breaths, Listens over, Gate, Output | - | - | - |
| Multiband Comp | Depth, Push up, Push down, Time, High tame, Noise guard, Output, Mix | - | - | - |
| Ducker | Amount, Attack, Hold, Release, Shape, Threshold, Trigger, Output | - | - | - |
| Gate | Threshold, Range, Ratio, Attack, Hold, Release, Smooth, Low limit | - | - | - |
| De-Esser | Amount, Threshold, Frequency, Width, Release, Turns down, Listen, Mix | - | - | - |
| Limiter | Drive, Ceiling, Release, Smooth, Clipping, Link, Target, Match level | - | - | - |
| Transient Shaper | Attack, Sustain, Hit length, Hit tone, Band split, Clip, Output, Mix | - | - | - |
| Reverb | Decay, Size, Type, Pre-delay, Tone, Low cut, Duck, Mix | Amount | Tone | - |
| Freeze | Freeze, Blur, Smear, Tilt, Low, High, Drift, Mix | Freeze | Tilt | - |
| Delay | Time, Feedback, Tone, Diffuse, Wobble, Ping-pong, Duck, Mix | Feedback | Tone | Time |
| Chorus & Phaser | Type, Rate, Depth, Delay, Feedback, Tone, Width, Mix | Depth | Tone | - |
| Rotary Speaker | Speed, Drive, Distance, Spread, Horn top, Reflections, Balance, Mix | Speed | Drive | - |
| Tremolo | Beat, Rate, Depth, Pan, Shape, Harmonic, Split, Touch | Depth | Rate | - |
| Volume Shaper | Shape, Length, Volume, Filter, Closed at, Smooth, Pan, Mix | Volume | Filter | - |
| Stutter | Repeat, Length, Chance, Pitch, Fade, Smooth, Low bypass, Mix | Repeat | Filter | Pitch |
| Half Time | Speed, Window, Reverse, Stop, Crossfade, Tone, Low bypass, Mix | Stop | Speed | - |
| Harmonizer | Voice 1, Voice 2, Voice 3, Key, Scale, Humanise, Spread, Mix | Third voice | Formant | - |
| Vocoder | Carrier, Chord, Bands, Formant, Contrast, Release, Noise, Mix | - | - | - |
| Resonator | Root, Octave, Scale, Decay, Brightness, Exciter, Voices, Mix | Decay | Brightness | - |
| Granular FX | Position, Spray, Size, Density, Pitch, Texture, Haze, Mix | Density | Position | Pitch |
| Utility | Gain, Width, Balance, Mono below, Tighten, Sub, Harmonics, Listen | - | - | - |
| Meter | Listen, Compare with, Averaging, Spectrum, Time span, Band, Capture, Trim | - | - | - |
| Multi FX | Push, Tone, Dirt, Motion, Space, Length, Weight, Mix | Push | Tone | - |

### 1.6 The three decisions

**FM: two tools.** The owner's condition was other knobs, other purpose, other presets. Three of eight knobs are shared (Fade, Length, and depth under two names).

- FM Synth: 48 presets, chords first, 24 to 32 voices. **S** for the split, **M** for the voices.
- FM Bass & Drums: four operators, clean sine under it, vowel filter, drive. One sound per copy, up to 6 notes. Below 1 % of a core per pad. **L**.
- Stop rule: engine and 12 sounds first. If a listener cannot tell its basses from FM Synth with Drive, it dies and its sounds become Racks.
- Without Live: tuning, alias, load per pad, spectral distance to the nearest FM Synth preset. With people: the blind test of 12 pairs.

**Step Synth.** Hold a key or a chord, a drawn pattern plays it. It is not a groovebox: it has one pattern and one sound, so the old name promised too much.

- Multi has 12 small engines. 7 of them double what Step Synth or a neighbour has. The other five go in: Pair, Chord, Bars, Air, Dust. Only the list grows, not the 64 controls. **M**.
- All 30 Multi presets stay playable in Layer Synth. 9 of them use the five engines and become Step Synth presets as well [measured by script].
- Without Live: the existing pattern tests for all 13 engines, and the load.

**Hidden modes.** Today 47 modes sit in 14 tools. 18 come out as single tools: Bass, Lead, Wavetable, FM, Additive, Chip, Granular, Wind & Rain, Plucked Strings, Clipper, Leveler, Multiband Comp, Freeze, Rotary Speaker, Tremolo, Volume Shaper, Half Time, Harmonizer. Four become single because their neighbours left: Drive, Compressor, Strings, Stutter. Two get no tool: Moving string and Multi. The other 23 stay in ten tools. These groups are new or changed:

| New group | Modes | First eight that keep their meaning |
|---|---|---:|
| Synth | Analogue, Phase | 8 |
| Vector Synth | Corners, Terrain | 8, Brightness runs backwards in Terrain |
| Drone Synth | Drone, Chaos | 7 (Feedback is Bite in Chaos) |
| Tape & Lo-fi | Tape, Lo-fi | 7 (Speed is Bits in Lo-fi) |
| Chorus & Phaser | Chorus, Doubler, Phaser, Frequency shift | 8, one idle in Doubler |
| Bells & Mallets | Struck, Bowls | 7 (Position is Beat in Bowls) |
| Reverb | Smooth, Rooms, Shimmer | 7 (Pre-delay is Swell in Shimmer) |

Two exceptions fail the rule and stay as modes, because nobody types their name: Spectral in Ducker and Reference in Meter.

### 1.7 A fair warning about two names

- **Bass Synth** promises every bass. The engine is one oscillator, a sub, a filter and accents. The missing half (two detuned oscillators for wide basses) is **M** and should be the first thing added after the release. Until then the Racks Detuned Bass, Growl Bass and Wobble Bass point to Wavetable Synth.
- **Strings** and **Winds & Brass** promise players. They give playable colours. The first line in the window says so.

## 2. Layer Synth: the large film instrument

### 2.1 What it is

One key starts up to four sounds with fixed jobs. One finger decides how big they get.

| Layer | Job | Runs as | Sources in the first version |
|---|---|---|---|
| **Ground** | Below about 120 Hz, in the middle, dry | Sine or loop | Sub sine, Synth, Bowls, Chaos, FM, Terrain |
| **Body** | What you would hum. Follows every finger | **Live engine** | Any of our 29 instrument engines |
| **Air** | Breath, shine, distance | Loop | Wind & Rain, Wavetable, FM, Bowls |
| **Motion** | Pulse or slow drift, in time with the song | Loop | Wavetable, Terrain, Moving string, Synth, FM, Chaos |

**The split follows measurement A.** Strings, brass and voices play live, because they do not survive being moved. The loops come only from the eight engines that do. So the first version needs 8 loop sources plus a sine, not 29.

**It is also the front door.** With one layer it plays any instrument preset we have. The newcomer opens one tool, picks "soft piano-like keys" and never learns what a wavetable is. The producer scrolls through 861 sounds in one window without loading a device. When that is not enough, the window says "This sound comes from Wavetable Synth" and stores it as "last sound", so that the real tool opens with it. In programs without Racks this is the only place where all sounds sit together.

### 2.2 How it stays light

| Part | Number | Source |
|---|---|---|
| Loops are made on this computer when the preset loads | 0.6 to 1.8 s per layer, 10 notes | [measured] |
| Then kept on disk, so the second load is quick | about 11.5 MB per layer in memory (10 notes, 6 s, stereo, 16 bit) | [estimate] |
| Until loops are ready | the layer plays live for the notes you hold, then changes over | design |
| Body, 10 moving notes | Winds & Brass 3.2 %, Strings with 2 players 4.4 %, Voice 6.8 % of a core | [read, report 36] |
| Three loop layers, 10 notes | about 3.6 % (0.12 % per loop) | [estimate] |
| Its own dirt, movement and room | about 4 % | [estimate] |
| **Together, 10 notes** | **about 11 to 14 %** | [estimate] |
| 16 notes | about 15 to 21 % | [estimate] |
| A full Multi FX chain after it | 9 to 17 % more, off at the start | [read, report 31] |

- Gate before release: ten moving notes with four layers below 12 % mean and 15 % worst block, chain off. Voice as Body misses that today; it needs step 1 of section 4 first.
- 64 layer voices. When they run out, Motion goes first, then Air. The lowest, highest, newest and hardest pressed notes never go.
- Ground sounds once per chord, on the lowest note. That alone keeps ten fingers from making mud, and it saves nine voices.
- The pulse of Motion is a pattern of level and filter laid over the loop. So a change of tempo needs no new loops.
- Loops are never shipped. The download stays small and the rights are clear: it is our own sound, made on the player's machine.

### 2.3 Its knobs

| 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|
| **Dynamics** | **Tone** | **Dirt** | **Motion** | **Space** | **Length** | **Weight** | **Blend** |
| Quiet to loud, the same as Press | Dark and far to bright and near | Clean to torn | Still to restless | Dry to huge | Short to endless, start and end together | Thin to heavy, below 120 Hz | From state A to state B |

- Knobs 2 to 7 have the same name and place in Multi FX and in all chain Racks. Knob 1 is "how much" in all of them (Dynamics here, Push there). One hand learns one set.
- Knobs 2, 3 and 7 are own sound code after the layers, with level correction: at most 2 LU change from end to end (measurement B is the reason).
- Blend moves all layer levels, filters and times between two stored states. The four sounds stay.
- The other pages: four pages of eight for the layers (Sound, Level, Octave, Enters at, Attack, Release, Filter, Place), Touch 8, Chord 5, and Level, Chain, Chain mix, Swell time, Pattern, Voices. Together 59 of 63 controls [count].

### 2.4 One finger, from quiet to loud

A soft hit starts at the top row. A hard hit starts lower down, and the finger goes on from there: value = start + (1 - start) x pressure.

| Pressure | Who plays | Loudness | Brightness | What you feel |
|---:|---|---:|---:|---|
| 0 % | Body: one player, near the bridge, much air | 0 LU | 0 | One person in a dark hall |
| 25 % | Two players, vibrato starts. **Ground enters** | +5 | +0.25 octave | The floor appears |
| 50 % | Three players. **Motion enters**, in time | +10 | +0.5 | Something is coming |
| 75 % | Four players. **Air opens** | +14 | +0.75 | The room gets wide |
| 100 % | Brass leans into its edge, bows bite, a little dirt | +18 | +1 octave | All of it |

- Today full pressure gives 2.1 to 7.1 LU and 0.07 to 1.4 octaves [read, report 31]. The goal is 15 to 20 LU.
- Layers enter with 5 points of slack, so a trembling finger does not switch them. Up in 20 to 60 ms, down in 150 to 400 ms.
- **Each finger owns its note, the strongest finger owns the layers.** Press one finger of a chord harder and that note steps forward. The floor and the pulse open once, for the hand.
- No pressure pads? Wheel or Dynamics does the same. Or Swell time: a held chord grows by itself in 1 to 8 s, or over 1 to 8 bars.
- A guard at the end holds the peak below -1 dBFS.
- Rule for every preset, checked by script: mute one layer, and its own band must fall by at least 3 dB. A layer that nobody misses is taken out.

### 2.5 150 sounds in nine groups

In brackets: Ground, Body, Air, Motion. 0 = empty. A star = in the first version (48).

Short names: Sub sine; An Synth Analogue; Ph Synth Phase; WT Wavetable; FM; Vec Vector; Te Terrain; Add Additive; Chip; Gr Granular; Dr Drone; Ch Chaos; WR Wind & Rain; EP Electric Piano; Or Organ; SM String Machine; Str Strings; Pl Plucked; Win Winds & Brass; Vo Voice; Be bells, bars, skins; Bo Bowls; HD Hand Drums; MS Moving string.

**Strings and beds (20).** Quiet Low Bows* (Sub Str WR 0); Slow String Bed* (An Str WR WT); Bows Near the Bridge* (0 Str FM MS); Muted Night Strings* (Sub Str 0 Te); One Bow, Then Many* (An Str 0 0); Rising Bows* (An Str FM 0); Long Cello Line* (Sub Str 0 0); Frozen Harmonics* (0 Str Bo Te); Nervous Bows (0 Str WR MS); Wide Open Fifths (An Str Bo 0); String Machine Bed (An SM WR Te); Old Ensemble Haze (Sub SM 0 WT); Bows and Glass (0 Str Bo FM); Grain Strings (Sub Gr WR 0); Viola Cloud (Sub Str WT Te); Short Bows, Soft Tail (0 Str Bo 0); Short Bows, Hard (Sub Str 0 MS); Plucked Bed (An Pl Bo 0); Harp in Fog (0 Pl WR Te); Strings Under Water (An Str 0 WT).

**Brass and blasts (18).** Soft Horns* (Sub Win WR 0); Horns From Dark to Blaze* (An Win FM 0); Low Brass Swell* (Sub Win 0 MS); Wide Brass Wall* (An Win WT Te); Horns Under Bows* (An Str FM WT); Synth Brass Rise* (Sub An WT 0); Muted Trumpets (0 Win WR 0); Brass Falls One Step (An Win 0 MS); Rough Low Blast (Sub Win FM Ch); Tight Blast (Sub Win WT 0); Blast With a Tail (An Win Bo WT); Two-Note Warning (Sub Win FM MS); Metal Blast (An Win Bo Ch); Distant Horn Call (0 Win WR Bo); Breath Into Brass (Sub Win WR 0); Overblown Reeds (An Win WR Ch); Slow Brass Cluster (An Win WT Te); Short Brass Punches (Sub Win 0 0).

**Choirs and breath (16).** Closed Mouth Choir* (Sub Vo WR 0); From Oo to Ah* (An Vo WR 0); Low Chant Floor* (Sub Vo 0 Bo); High Voices in Air* (0 Vo Bo WR); Whispered Bed* (Sub Vo WR Te); Voices Over Bows* (An Vo WT MS); Lone Voice Far Away (0 Vo WR Bo); Breathing Room (Sub Vo WR WT); Choir on Bowls (Bo Vo WR 0); Vowel Pulse (An Vo 0 WT); Throat Ground (Sub Vo Ch 0); Machine Congregation (FM Vo WT MS); Choir in Grains (Sub Gr WR Te); Sighs (0 Vo WR 0); Long Held Breath (Sub Vo WR Bo); Voices Turn to Wind (0 Vo WR Te).

**Hybrid pads (24).** Big Simple Pad* (Sub An WT 0); Warm Wide Start* (An Str WR WT); Dark Floor, Light Top* (Sub SM Bo 0); Slow Tide Pad* (An Vec WR Te); Saw Cloud* (Sub WT WR An); Glass Over Fog* (An Gr FM Bo); Phase Bloom* (Sub Ph WT Te); Ten Winds* (0 Vec WR MS); Dawn in Partials* (Sub Add Bo WR); Sine Halo* (An FM Bo WT); Worn Tape Bed (An SM WR 0); Unsteady Memory (Sub Ph WR MS); Cold Ground, Warm Sky (Te Str An 0); Rust and Silk (Ch Str FM 0); Thin Ice Pad (0 Add Bo WR); Slow Filter Sunrise (Sub An WT FM); Fifths That Drift (An Dr WR Te); Dust Choir Pad (Sub Vo WR Ch); Organ Under the Sea (Sub Or WR WT); Electric Piano Cloud (Sub EP WT Te); Rain on Strings (An Str WR Bo); Broken Toy Pad (Sub Chip WR MS); Quiet Machine Room (FM Dr WR Ch); Pad That Opens for You (An WT FM Te).

**Pulses (20).** Steady Eighths* (Sub An 0 WT); Ticking Strings* (Sub Str WR FM); Low Engine Pulse* (Sub Ph 0 Ch); Sixteenth Shimmer* (0 Vec Bo WT); Heartbeat Ground* (Sub Vo WR An); Three Against Two Pads* (An Str 0 FM); Chopped Choir (Sub Vo 0 WT); Gated Saw Wall (Sub An WT WT); Bouncing Bows (0 Str WR MS); Metal Ticks (Sub Be Bo FM); Dotted Echo Pulse (Sub WT WR An); Growing Pulse (An Win 0 WT); Broken Clock (Sub Be WR Te); Muted Guitar Pulse (Sub Pl 0 An); Rubber Low Pulse (Sub Ph 0 FM); Signal Code (0 Chip WR FM); Sub and Sparks (Sub Gr Bo WT); Slow Train (An Win WR WT); Seven to the Bar (Sub Pl Bo WT); Pulse That Follows You (Sub An FM WT).

**Low ground and drones (14).** Deep Sine Floor* (Sub Dr 0 0); Room Tone Low* (Sub WR WR 0); Bowed Metal Ground* (Sub Be Bo 0); Growling Floor* (Sub Win 0 Ch); Bowl Drone* (Bo Bo WR 0); Dark Water (Sub Gr WR Te); Loop That Sings (An Dr WR 0); Two Low Reeds (Sub Win 0 MS); Storm Under Glass (Ch Add Bo WR); Far Thunder Bed (Sub Gr WR Ch); Organ Pedal Hall (Sub Or WR 0); Slow Beating Fifth (An Dr 0 MS); Machine Below (FM Dr Ch WT); Drone With One Voice (Sub Vo WR MS).

**Bells, glass and keys (14).** Soft Keys and Air* (Sub EP WR 0); Bell Over Strings* (An Str Bo FM); Glass Rubbed Slowly* (0 Bo WR Te); Small Bells Far Off* (0 Be WR Bo); Bowls and Choir* (Bo Vo WR 0); Frozen Music Box (0 Be Bo WR); Thumb Piano in Rain (Sub Be WR 0); Slow Bar Fog (An Be WT Te); Metal Flowers (0 FM Bo MS); Backwards Bells (An Be Bo WT); Small Piano Ghost (0 Be WR Te); Church Keys (Sub Or Bo 0); Harp and Halo (An Pl FM Bo); Keys That Bloom (An EP WT FM).

**Hits (10).** Big Low Hit* (Sub Be WR Bo); Short Orchestra Stab* (Sub Str An 0); Metal Door Hit (Sub Be Ch Bo); Skin and Sub Hit (Sub HD WR 0); Swell Into Hit (An Be WR WT); Glass Break Hit (0 Be FM Bo); Row of Big Drums (Sub HD WR 0); Soft Felt Hit (Sub Be WR 0); Hit With a Long Tail (Sub Be Bo Te); Chord Stab Hit (An Win WT 0).

**Rises and falls (14).** Rise Over Two Bars (An Str WR WT); Rise Over Eight Bars (An Win WR WT); Endless Rise (Sub WT WR 0); Endless Fall (Sub WT WR 0); Noise Lift (0 WR WR Te); Strings Slide Up (An Str 0 MS); Choir Lift (An Vo WR 0); Rise That Stops Dead (An Str FM WT); Backwards Swell (An Win Bo 0); Down Into Black (Sub Dr WR Ch); Slowing Machine (Sub WT WR 0); Metal Rise (Ch Be Bo FM); Breath Before the Drop (0 Vo WR 0); Rise Under Your Finger (An Str WR WT).

Checked by script: 150 names, none twice, none longer than 24 letters, none already used by our 1,690 bank presets, no product, film or artist name. Every loop layer uses only the eight engines that passed measurement A, plus the sine. A name stays only if two of three listeners pick the same group for it.

Do not make: a chord of many voices that slides together into one huge chord and imitates the well-known cinema sound mark [read, report 30].

### 2.6 When

| Step | What | Cost | Without Live |
|---|---|---|---|
| 1 | **Three trial Racks** from tools we have: Strings + Synth + Wind & Rain + one chain, eight macros in the order above | S | Offline copy of the chain: loudness at 5 pressures, load. Whether pressure reaches all parts of a Rack needs Live |
| 2 | **First version:** four layers, Body live, 8 loop sources, table 2.4, Blend, guard, 16 notes, 48 starred sounds | L | Everything in 2.2 and 2.4; clicks at loop joins; loops against live in thirds of an octave; 1, 4, 10, 16, 20 notes |
| 3 | Any instrument preset as Body, one browser for 861 sounds | M | Each preset must sound the same as in its own tool, to -80 dB |
| 4 | Rises that land on the bar within 1 ms, endless rise and fall, 14 sounds of the last group | M | Fully |
| 5 | The other 88 sounds; four corners instead of A and B | M | Loudness, mute test |
| 6 | **Sound packs**, public domain (CC0), one click, never in the installer. Order: Orchestral Percussion 200 MB, then Strings 165, Harp & Tuned Percussion 180, Brass 130, Woodwinds 115, World 180, Organ 95, Grand Piano 185 [read, report 32] | L | Loop points, tuning, loudness, licence list |

If neither of two testers finds a sound worth keeping in ten minutes with step 1, step 2 gets smaller: three layers and 24 sounds.

**Ready in the first version:** the film sounds a player shapes with fingers. **Later as packs:** whatever is decided in the first 100 ms of a real recording: drums, plucks, short bows, a real grand piano. Best later idea: a recorded start of 0.2 to 0.4 s that flows into our live body.

## 3. Layered effects: Racks first, then one tool

**Both.** The Racks are ready sooner. The tool works in every program and lines up its own dry path.

- **Racks: S.** Settings exist and are measured for all twelve [read, report 31]. Each has the same eight macros: Push, Tone, Dirt, Motion, Space, Length, Weight, Mix. 74 of the 84 macros can be heard clearly; the 10 weak ones need new ranges.
- **Multi FX: M.** Same engines, same numbers. You pick a chain, not a wiring plan. Each of up to 8 steps can be switched off and has one amount knob: 1 + 8 + 16 + a few = about 30 controls. No free order.
- The tool holds eleven of the twelve. It reports one fixed delay of at most 264 samples (5.5 ms), so changing the chain does not interrupt the song. Held Chord needs 4,096 samples more. It stays a Rack around Freeze.
- **The same code sits inside Layer Synth** as its "Chain" setting. No second effect system for instruments.
- Reports 20 and 31 advise against an effects container. They mean free patching: hidden delay, load without limit, a maze. A list of eleven tested chains is not that.

| # | Name | What it does | Steps | Load |
|---:|---|---|---|---:|
| 1 | More Players | One string or voice becomes a group | Saturation, Doubler, Chorus, Rooms, EQ, Level | 8.6 % |
| 2 | Shimmer Halo | A pad above and behind any chord | Saturation, Chorus, Smooth, Shimmer, Level | 16.9 % |
| 3 | Held Chord (Rack only) | The chord stands still, you play over it | Freeze, Saturation, Chorus, Smooth, Level | 10.5 % |
| 4 | Grain Cloud | A tail of small pieces | Granular FX, Saturation, Delay, Smooth, Level | 14.6 % |
| 5 | Big Brass | A low note becomes a wall that barks | Saturation, Doubler, Multiband Comp, EQ, Tremolo, Rooms, Low end, Level | 10.6 % |
| 6 | Big Hit | A drum gets size and floor | Transient Shaper, Saturation, Rooms, Low end, EQ, Clipper | 11.4 % |
| 7 | Rise | Anything climbs | Filter, Frequency shift, Phaser, Smooth, EQ, Level | 12.3 % |
| 8 | Fall | Anything sinks and slows | Half Time, Tape, Filter, Delay, Smooth, EQ, Level | 15.4 % |
| 9 | Pulse | A held pad beats in time | Volume Shaper, Filter, Delay, Smooth, Ducker, Level | 12.1 % |
| 10 | Metal | Drums sound like bowed sheets | Resonator, Ring, Saturation, Rooms, Level | 14.0 % |
| 11 | Fuzz Wall | Plucks become one loud sheet | Smooth, Fuzz, Chorus, EQ, Rooms, Level | 11.8 % |
| 12 | Old Speaker | Small, worn, far away | Lo-fi, Amp and cabinet, EQ, Rooms, Level | 14.6 % |

Loads in % of one core [measured, report 31]. Names changed from Section, Halo and Wall, which say nothing to a newcomer.

**What the producer misses: the daily four.** Vocal Chain, Drum Bus, Bass Bus, Track Finish. Four more Racks, **S**. They are not measured yet. They ship with gain-matched settings and a line that says "start here, then move Push". One study found that a fixed chain for everything scored worse than none [read, report 31], so none of the four is called automatic.

Without Live: loudness at both ends of all macros (within 2 LU, Push 5 to 9), peak in 72 random positions, load, dry path against wet path. Only in Live: whether Racks correct delay inside parallel branches. Until that is known, no Rack has a dry branch beside Saturation, Freeze or a spectral tool.

## 4. Chords

"Of any number and any magnitude, and they should all perform well." Four steps, in this order.

### 4.1 Make ten fingers cheap (L, first of all work)

1. Move finger values on the 32-sample grid. Offline this took Partials with 32 moving notes from 21.7 to 4.1 %, Orbit from 16.5 to 5.9, Vowel from 14.4 to 6.5 [read, report 36]. It changes the sound by tiny amounts, so it must happen **before** the presets are frozen by the null test.
2. Notes that are silent stop costing.
3. One shared way to hand out voices. Never take the lowest, highest, newest or hardest pressed note.
4. Voice counts: 32 for all chord instruments; 48 Electric Piano; 61 Organ and String Machine; 24 Chaos; 16 sounding nodes in Drone. Lead, Bass and Kick stay at one voice, and say "one note at a time" in the window.
5. Players per note follow the chord: 4 up to 8 notes, 3 up to 10, 2 up to 16, then 1.

Gate: 1, 4, 10, 16 and 20 notes, all fingers moving. 32 moving notes at most 10 % mean and 15 % worst block. All of it runs offline.

### 4.2 Every finger moves its own note (L, together with 4.1)

- The Touch group of report 34, the same eight controls in all instruments: Press to, Press, Slide to, Slide, Side to, Side, Curve, **Fingers** (Each, Strongest, Average, Together).
- Repairs first: a released note must not follow the next finger; the same note on two pads is two notes; pressing six notes must not be six times as loud (+6 dB divided by the root of the number of notes).
- **When three or more notes are held, Side needs twice the way before it bends pitch.** Fingers in a chord are never still. Without this, chords go sour. My number, to be tuned on a Push.
- Slow movement gives each finger its own starting point. Ten notes with the same wobble sound like one machine.
- Honest limit: per-finger control has 15 channels. From the 16th note on, the oldest finger stops moving its note, but the note goes on [read, report 34]. The help line says so.
- The Racks for Push ship with per-finger mode switched on, because Live drops Side and Slide without it [read, report 34].

### 4.3 Chord helpers inside the instruments (M)

Five controls, one shared piece of code, one window panel called **Chord**:

| Control | Choices |
|---|---|
| Chord | Off; Octave; Fifth; Three notes in key; Four notes in key; Stacked fourths; Copy of the last chord you held |
| Key | 12 keys, and major, minor, dorian, five notes. A plug-in cannot read Live's scale, so it is set by hand |
| Spread | 0 to 3 octaves: the same notes, wider apart. Lowest note stays |
| Strum | -120 to +120 ms: down or up. Harder playing is quicker |
| Voicing | As played; Closest move from the last chord; Open; Low note doubled |

- One pad then plays a whole chord, and one finger moves all of it. Several fingers: each owns its own chord notes.
- First in Layer Synth, Synth, FM Synth and Electric Piano. Then in all chord instruments, before the control numbers freeze. Step Synth has no room (64 controls): the panel is window-only there.
- The Max devices Chords, Strummer and Voice Leading stay. They do the same for other people's instruments, and only in Live. The words and ranges must be the same in both places.
- Synth Lite must play chords. A one-voice bass under that name is a broken promise. Eight voices, Press and Slide, **M**.

Without Live: every chord type in every key as a table; strum times to the sample; closest-move voicing against a brute-force search; hanging notes when a chord changes under held pads.

### 4.4 Test for the ear

Five chords, each held 8 s, one finger pressing: a triad, a wide ten-note chord, a low cluster, a high cluster, 16 notes. For each instrument the note under the pressed finger must rise by at least 3 dB in its own band and the others stay within 1 dB. Offline. **S** to write once the Touch group exists.

## 5. Finding sounds

### 5.1 What is wrong today

- 890 of 1,690 bank presets sit in groups called Moving, Touch, Camera and Extreme: how a sound moves, not what it is for [measured by script].
- 748 different tags, 264 of them used once [measured].
- 30 names are used by 66 presets. "Under the ice" is a reverb and a synth. In one list of all sounds that breaks [measured].

### 5.2 What to do

| # | Proposal | Cost | Test without Live |
|---:|---|---|---|
| 1 | **13 folders by use**, the same words everywhere: Bass, Keys, Pads, Leads, Plucks, Bells & Mallets, Strings, Winds & Brass, Voices, Drums, Percussion, Textures, Hits & Risers. For effects 6: Space, Dirt, Movement, Level, Repair, Special. At most two levels | S | Script: every preset has exactly one folder |
| 2 | **One use, up to three adjectives.** 67 fixed tags. Moving, Touch and Camera are tags. Each preset name once | S | Script |
| 3 | **Search that knows other words.** "Distortion" finds Drive, "echo" finds Delay, "sidechain" finds Ducker, "drum machine" finds Drum Kit. About 200 words. In our window and in Rack names | S | The 202-word test; then 50 fresh words from people who did not see it |
| 4 | **84 Racks:** 38 sounds (Sub Bass, House Piano, Church Organ, Impact, Riser …), 30 known words (Gated Reverb, Dub Delay, Tape Stop, Exciter …), 16 chains. Racks that only repeat a tool name go away, except one for each of the 16 starters: 100 files | M | Word test. Each sound Rack ships only if 2 of 3 listeners name it |
| 5 | **Stars and a trail.** A star on any sound. The last 20 sounds you heard, with one click back | M | Window test by script |
| 6 | **More like this, and the opposite.** Distance from four numbers a script can measure: brightness, length, noise, movement | M | Ten listeners' pairs later; before that, does it find the same family |
| 7 | **Try it in your song:** next and previous sound with the arrow keys while the clip plays, all sounds at the same loudness | M | Loudness within 2 LU |
| 8 | **Surprise, with locks:** change everything except what you locked | M | 1,000 surprises: none silent, none above -1 dBFS |

### 5.3 The first screen

**In Live, folder Openata.** Five rows, in this order: `1 Start here` (16 tools, one Rack each), `2 Sounds` (13 folders), `3 Effects` (6 folders), `4 Film` (Layer Synth and chains), `5 Notes and drums` (Max devices). The number keeps the order, because Live sorts by name. `1 Start here` begins with one set called "Load this first". **S**.

**In every tool window.** Left third: big words for uses, not engines. "What do you need?" Pads, Keys, Bass … Click one, the first sound plays at once on the next key. Right: the picture and the eight knobs. One small button: **Eight knobs / Everything**. It remembers per tool. Nothing moves by itself: 7 of 20 people in one study did not notice when menus changed [read, report 33]. **M**.

**In Layer Synth.** The same screen, with all 861 sounds.

**Two makers in the plug-in list.** The wrapper can give each tool its own maker name [read in the wrapper's source]. If Live groups by that name, the 16 starters could stand under "Openata" and the other 40 under "Openata More". I do not know whether Live reads the name per tool or per file. Test it once on the day with Live, before any release, because the maker name should never change after it. **S**.

### 5.4 How we know it works

- Newcomer: from opening Live to a sound worth keeping in 60 s, without help. 4 of 5 people.
- Producer: "a warm pad", "a short clap-like hit", "make this voice wider": 20 s each, 4 of 5 people.
- 12 tasks of 60 s; 10 of them solved by 4 of 5 people, before the names freeze [read, report 33]. A click-through copy of the first screen is enough for this. **S**, and no Live needed.

## 6. What I would not build

1. **An orchestra imitation.** We have playable colours. Someone who wants a real section owns one already.
2. **A separate "Orchestra" or "Film" tool** next to Layer Synth. Film is a folder.
3. **An effects container with free wiring.** Racks do that.
4. **A tool for one sound**, such as a blast or riser machine. It is a preset.
5. **A third FM tool**, or an FM mode inside anything else. Feedback FM may come later in Drone Synth.
6. **More modes, only to have fewer names.** A mode is a hidden door.
7. **Thousands of presets.** 150 good film sounds and 48 per instrument. The producer throws away nine of ten anyway.
8. **Presets made by moving sliders at random.** Surprise is a button, not a bank.
9. **Copies of famous panels or names.** Also no "808" in a name: say Sub Bass or Long Kick.
10. **Knobs that rename or move themselves** to fit your habits.
11. **A second sampler** inside Layer Synth. Packs arrive as finished sounds, not as an editor.
12. **A script language, a wiring page or a formula page.**
13. **Automatic mixing.** Nobody can say why it did what it did.
14. **New engines from the old briefs before chords work.** Two of the seven are worth keeping for later: the clavinet and harpsichord (both words are searched; until then two Racks from Plucked Strings come near) and the dub desk.

## 7. Order of work, costs, tests

| # | Work | Cost | Why here | Without Live |
|---:|---|---|---|---|
| 1 | Finger values on the grid, voices, repairs of Touch (4.1, 4.2) | L | Must come before the presets freeze | Fully, except the feel |
| 2 | Names, splits, page 1 (section 1) | S per tool, M for five groups | Names cannot change later | Null test of all 1,690 bank presets; knob rule by script |
| 3 | First screen, folders, tags, 30 double names, search words (5) | S to M | Biggest gain for the newcomer | Paper test with 5 people |
| 4 | Twelve chain Racks and the daily four (3) | S | Quick joy for the producer | Loudness, peak, load |
| 5 | Three trial Racks for the film instrument (2.6, step 1) | S | Decides the size of step 7 | In part |
| 6 | Chord panel (4.3) | M | Needs its control numbers before the freeze | Fully |
| 7 | Layer Synth, first version | L | Needs 1 and 6 | Fully, except the feel |
| 8 | Multi FX | M | Shares code with 7 | Fully |
| 9 | FM Bass & Drums, engine and 12 sounds, then decide | L | Can be dropped without harm | Blind pairs |
| 10 | Step Synth engines, Synth Lite with chords | M | Independent | Synth Lite in part |
| 11 | Sampler, as planned in REBUILD | L | Unchanged; files, licences and Push capture are open questions there | In part |
| 12 | Sound packs, starting with percussion | L | Needs Sampler | Files and licences |

**First release:** 1 to 6, and 10. Layer Synth, Multi FX and FM Bass & Drums may follow a release later, because adding a tool never breaks a song. Then 53 tools ship first, or 52 if Sampler is not ready. The Step Synth engine list must be complete before the release, or keep spare places.

**What only the day with Live can show**

- Do fingers reach all parts of a Rack with per-finger mode on?
- Does Live line up parallel branches inside a Rack?
- Is the maker name read per tool?
- Does Push show the first eight knobs in our order, with full names? The longest has 14 letters (South to north).
- Does the twofold dead zone in chords feel right?

## 8. Assumptions and doubts

- I assume that a person types a word before scrolling a list. The newcomer in me is not sure. The paper test (5.4) can prove me wrong before anything is built.
- 56 is above the owner's first wish of about 35. I read "think more openly" as permission. Section 1.1 says how to get back to 48.
- The meaning of "keeps its meaning" is my own judgement from the control texts, not a test with people.
- The eight-engine rule for loops rests on one preset each. Before building, measure ten presets per engine at 2, 4 and 6 semitones.
- All loads of Layer Synth are sums, not runs.
- "Smooth down in 150 to 400 ms", "twofold dead zone" and "5 points of slack" are starting numbers.
- Seen on the way: the Moving string preset "Fog over the estuary" gave only -46.9 LUFS on a plain held note at velocity 0.7, while the other 15 presets lay between -13 and -23. It may need pressure to open. Someone should look.
- Terrain's Brightness and Tape's Tone run backwards in the engine. tools.json has a field for that ("reversed"), so the null test can still pass [read].
