# Layer Synth: the large film instrument

**Status: planned. The engine starts in wave 3, team Layers. The sounds follow beside wave 5 and belong to the first release.** Nothing of it exists. Short name `layer-synth`, instrument. Its 62 controls stand in [tools.json](../tools.json).
Marks: [measured] rendered or timed here on 28 December 2026, on a shared machine, by reports 30, 31, 32, 36, by the designers, by a critic or in the second round; [read]; [calculated]; [estimate] our own number, to be tuned. Nobody has listened to anything.

**In one sentence.** Beds, swells and pulses: one finger brings in a whole picture, a floor, a body, air above it and something that beats, from far and quiet to near and huge.

**What it is not.** Not a solo violin, not joined notes from a real player, not a whole orchestra score in one track. For one bowed line there is Strings, for one voice Voice Synth.

## The name

| Name | Verdict |
|---|---|
| Orchestra | Promises real players. We have none, and free recordings of choirs, brass groups and joined notes were not found [report 32] |
| Film Synth | Says for whom, not what. A pad for a song belongs in it too |
| Layers | A word of Live's own world: Racks and drum pads are layered. It is not clear that it plays by itself |
| **Layer Synth** | Says what it does, and stands beside Synth, FM Synth, Wavetable Synth |

Film, cinematic, orchestra, orchestral, hybrid, score, trailer, epic, tension, swell and drone are its **search words**, and "4 Film" is a folder ([FINDING_SOUNDS.md](../FINDING_SOUNDS.md)). In every text we say "orchestral colours", never "realistic".

The big sound library that the owner half remembered is, by report 30, most likely one of two things: a synth with thousands of layered sounds (45 %) or an orchestra library made by film people (25 %). This plan serves both.

## Why this and not something else

| Instead of | The difference |
|---|---|
| Four instruments in a Rack | No shared hand: each layer has its own pressure, its own loudness. All seven engines of one test under full pressure grew by 4.9 LU, one blended design by 18 [measured]. And 21.8 % of a core for one chord [measured] |
| Our Strings, Winds & Brass, Voice Synth | They model one thing deeply. Full pressure alone gives them 2 to 7 LU [measured] |
| A large library of recordings | Hundreds of gigabytes, rights of others, and one finger cannot reach inside a recording |

## Four layers with fixed jobs

| Layer | Job | Band | Notes it plays | Runs as | First sources |
|---|---|---|---|---|---|
| **Ground** | Weight | below 150 Hz, mono, no room | the lowest one only, one voice | live engine, one voice | Sub sine, Synth, Strings, Winds & Brass |
| **Body** | What you would hum | above 90 Hz | every note, each with its own finger | **live engine** | Strings, Winds & Brass, Voice Synth, String Machine, Synth, Electric Piano, Multi, Moving string |
| **Air** | Breath, shine, height | above 450 Hz | every note, also an octave up | loops | Voice Synth, Strings, Bowls, Winds & Brass, Wavetable, Wind & Rain |
| **Pulse** | A beat or a row, in time | above 900 Hz for held sounds, **above 200 Hz for short ones** | the row chosen with *Pulse notes*; above ten notes only the lowest and the highest | loops, or short sounds that are struck again | Strings, Wavetable, Granular, Wind & Rain, Moving string, Synth, Bells, Plucked Strings |

- The bands are gentle filters, 12 dB per octave, and belong to the layer, not to the sound.
- **Multi** and **Moving string** are the old plugins Mosaic and Tether. Their engines run unchanged as Body, with all their controls in the window. Their 76 presets open here with the other layers off and the sound untouched (switch "Plain" in the window: no Dynamics, no Tone, no room). That is what the null test checks.
- A layer can hold a second sound, **Loud**, that takes over between 40 and 80 % of Dynamics. **Loud is always a loop, also in Body**, so nothing changes its character when the chord grows. The script refuses a Loud that is darker than its Soft: brass over strings made the whole *darker* by 0.7 octaves in the first test [measured].
- **A source is held or short.** Held: a loop. Short: a bow stroke, a pluck, a breath, a hammer, 0.15 to 1.5 s, four renderings per place that take turns, made by our own engines. Rhythm **gates** a held source and **strikes** a short one again. There is no switch for it: the source decides.

## Signal path

Everything that belongs to a note happens before the notes are added. That is new in the second round, and it is what keeps a chord clean.

```
notes -> chord -> fingers (one value d per note, 0 to 1)

per note:   Body voice (live) + Loud reader + Air readers
               -> level(d) -> tone(d) -> Dirt(d), one shaper for this note -> sum
                                             |-> share for Box, share for Space, both by d
Ground      live engine, 1 voice, d of the lowest note ---> low 150 Hz, mono, clean ---+
Pulse       readers, d of the strongest finger -> Rhythm -> band, clean ---------------+
Hit         short start sound, once per strike ----------------------------------------+
Box, Space  linear, one each for the whole tool, fed by the shares of the notes -------+-> Width -> Level -> guard -> out
```

- **No delay to report: 0 samples.** (The first plan had 82, for a drive on the sum.)
- **Dirt works on each note alone.** One drive for the whole chord makes tones that belong to no note. Measured with four notes and today's Drive: they lie at -25 dB with 3 dB of drive, -17 at 10, -10 at 20, -6.5 at 30. One drive per note: -77 dB or lower. Splitting the sum into three bands helps by only 4 to 6 dB. So nothing drives the sum, not even as glue, and **Ground and Pulse stay clean**.
- The shaper: a smooth curve, twice the rate with short recursive filters, level matched. 0.092 % of a core for one stereo note [measured, test program]. Aliases with 20 dB of drive: -76 dB at C5, -44 at C6, -42 at C7 [measured]; above C6 the drive falls by 6 dB per octave.
- **Box:** 8 fixed resonances, placed by pitch range, not by note: cello box, horn, tube, bell. Chosen in the window, amount on the knob.
- **Hit:** six start sounds made by our engines (bow noise, breath, hammer, low drum, metal, bell), 50 to 400 ms, chosen in the window.
- **Space:** one room at a time. Room, Hall, Cathedral and Plate from the Rooms engine (1.1 % of a core), Endless from the Smooth engine (4.0 %) [measured, `PERFORMANCE.md`].
- **Guard** at -1 dBFS from shared code, behind the headroom rule of [synth_chords.md](synth_chords.md), section 3.

**What the engine needs from the voice pool.** Today an instrument hands out one finished sum of all notes (`Processor::process`, `ct-core/src/engine.rs:153` [read]), so level, tone and dirt of one note cannot be reached. `ct-dsp/src/pool.rs` therefore calls one function per voice and per 32 samples with the finished stereo sound of that voice, before it is added: the **strip**. Tine, Vesper and Hearth get it in wave 1, Rosin, Reed, Vowel, Mosaic and Tether in wave 2. A neutral strip must give identical samples. Rooms, chorus and other parts that an engine puts behind its sum are switched off in Body.

### The loops

| Point | Decision | Why |
|---|---|---|
| Made where | On the player's computer, by our own engines, in a builder thread. **Never shipped** | Small download, clear rights |
| Length | 0.4 s settling, then **8 s for strings and voices, 3.5 s for everything else**, joined over 0.4 s at the best match | Beating inside the sound stays: strength differs by at most 0.03 [measured] |
| **Reading** | A voice reads at one place. Every 5 to 9 s it fades over 1 s to another place of the same loop. Steps and places come from a fixed row of numbers. **Every note starts at another place** | With one reader the loop comes back: see the table below |
| Places | One loop every 4 semitones, C1 to C6: 16. **Every 2 semitones for voices and strings:** 31 | Moved by 2 semitones, Synth loses 0.7 dB per third of an octave, brass 0.6, strings 1.8, voices 2.8 [measured] |
| Size | 16 bit, stereo, 48 kHz. 3.5 s: 0.67 MB each, 11 MB for 16 places. 8 s: 1.54 MB, 48 MB for 31. Short sounds: 4 x 16 places x 0.5 s = 6 MB. **At most 128 MB** for one sound, and at most two loops of 8 s in it | [calculated] |
| Order | First the place under the finger, 25 to 110 ms for 4 s of sound [measured]. Then outward from it | The place that is needed comes first |
| Until a loop is there | **Body plays alone**, it is live. Air and Pulse join a new note as soon as their loop is there; a held note gets them with a fade of 300 ms. No live stand-in | The first sound comes at once and never changes under the finger |
| **Export** | An export builds all loops first and waits | An export sounds like playing. The song stores the sound revision of all sources |
| Kept | On disk, named by a checksum of engine, sound revision and settings. At most 2 GB, the oldest go first. Copies of the tool share one memory | Second load only reads |
| Movement | Movement of the source is off while the loop is made. Rhythm is laid over it afterwards | A new tempo needs no new loops |
| Reader | Two linear phases, cubic reading, one filter, one level: 0.067 % of a core per voice, 0.086 while two places are read [measured, test program] | 48 voices about 3.3 % |

**Does the ear find the repeat?** The likeness of the loudness movement with itself, 1 to 10 s later, over 30 s, below 4 Hz [measured in the second round]:

| Sound | | Live | Loop 3.5 s, one reader | Loop 8 s, one reader | **Loop with new places** |
|---|---|---:|---:|---:|---:|
| Strings, 4 players | one note | 25 % | 100 | 100 | **30** (8 s), 69 (3.5 s) |
| | chord of 4 | 42 | 65 | 66 | **29** (8 s), 35 (3.5 s) |
| Voices, 4 singers | one note | 20 | 100 | 100 | **31** (8 s), 61 (3.5 s) |
| | chord of 4 | 24 | 64 | 64 | **25** (8 s), 43 (3.5 s) |
| Synth pad | one note | 40 | 100 | 100 | 19 (8 s), **45** (3.5 s) |
| | chord of 4 | 25 | 78 | 56 | 27 (8 s), **31** (3.5 s) |

So a longer loop alone does not help, a moving reader does, and strings and voices need both.

## The hand, from quiet to loud

For every note one value **d** from 0 to 1:

```
velocity v up to 0.5:   rest = K x (0.13 + 1.74 v)              K = knob Dynamics, starts at 38 %
velocity v above 0.5:   rest = K + (1 - K) x 0.56 x (v - 0.5)
d = rest + (1 - rest) x press x amount                          press after the Curve
```

So a strike without any pressure already is a complete sound, on any keyboard, and the softest strike is nearly silent. What is left for the finger, on the first set of layers with the curve below [measured, offline]:

| Velocity | Rest | Louder by leaning | Brighter |
|---:|---:|---:|---:|
| 0 | 5 % | 25 LU | 2.2 octaves |
| 0.3 | 25 % | 18.0 | 1.7 |
| 0.5 | 38 % | 15.3 | 1.3 |
| 0.8 | 48 % | 13.1 | 0.95 |
| 1 | 55 % | 11.3 | 0.7 |

With Dynamics at 100 % everything sounds and the finger has nothing left to add. That is meant so; the help line says it.

| d | What comes in |
|---:|---|
| 0 | Body, dark and thin. Ground very low |
| 25 % | **Air** enters, fully there 30 points later |
| 50 % | **Pulse** enters |
| 75 % | **Box** and **Dirt** open, Ground reaches its full weight |
| 100 % | Everything, brightest and nearest |

A layer that enters leaves again 5 points lower, so a trembling finger switches nothing. **Two knobs pull their own entry down**, so that they are heard without leaning: Motion from 30 to 70 % moves Pulse's entry from its set value to 0; Dirt from 10 to 50 % moves its opening from 75 % to 0.

- **Level and tone:** one curve for loudness and one filter from 1.2 to 16 kHz, shared by all layers. **The curve asks for 25 LU from d = 0 to 1** and is computed for each sound: 33 steps, 2 s each, mean of three chords, then the inverse, so that loudness climbs evenly. It is stored in the preset. On the first set the way of 25 LU was reached, but one step of 5 % was still 3.4 LU and one went back by 1.2 [measured]. The table below asks for less.
- **Whose finger:** each finger moves Body, Air, Dirt and its shares for Box and Space of its own note. **Ground follows the finger on the lowest note.** Pulse follows the strongest finger. So leaning on the melody does not swell the bass or dirty the chord.
- **Fingers starts on Hand:** each note takes the larger of its own finger and 60 % of the strongest one. Weak fingers do not leave thin notes. Set it to Each and every note stands alone.
- **Swell** lets d climb by itself while the key is held: 0.1 to 16 s, or 1 to 32 bars. In bars the top lands on a bar line of the song within 1 ms; when the song stands, the tempo counts from the strike.
- **One line:** overlapping notes join in all four layers, with Glide.

| Gesture | Does | Can be set to |
|---|---|---|
| Velocity | Rest point of d, and how much Hit is heard | depth |
| **Press** | d of this note, amount 100 % | Dynamics, Brightness, Swell, Vibrato, Pitch, Motion, Off |
| **Slide** | Tone of this note, from where the finger landed, 50 % | Tone, Vibrato, Level, Air level, Blend, Off |
| **Side** | Pitch of this note | Pitch, Vibrato, Tone, Pan, Air level, Off |
| Strip | Pitch, 2 semitones, or **Blend** by a choice in the window | |
| **Wheel (controller 1), breath (2)** | Once moved, it **sets d for all notes**, 0 to 100 %, instead of the rest point; press adds on top. A line drawn from 0 to 127 is a fade from near silence to full. Measured offline: 0, -7, -13, -19, -25 LU below full at 127, 96, 64, 32, 0. In the window: Sets (start) or Adds | |
| **Expression (controller 11)** | Level only, down to silence | |
| Pedal | Holds. Held notes keep their last d | |
| Lift | Fast lift: half the release. Slow: double. 64 and 0 change nothing | |

Curve starts on **Slow** here: up in 120 ms, down in 400 ms. **Stay** lets a chord stand loud without pushing on; it sinks towards the finger, half of the way in 6 s.

## Controls: 62 in eight pages

| Page | Contents |
|---|---|
| 1 | **Dynamics, Tone, Dirt, Motion, Space, Length, Weight, Attack** |
| 2 | Blend, Swell, Rhythm, Hit, Box, Space type, Width, Level |
| 3 Touch | Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers |
| 4 Ground | Level, Octave, Enters at, Tone, Attack, Release, Moves, Notes |
| 5 Body, 6 Air | Level, Octave, Enters at, Tone, Attack, Release, Moves, Place |
| 7 Pulse | Level, Octave, Enters at, Tone, Attack, Release, Notes, Place |
| 8 Play | Play, Glide, Chord, Voicing, Chord spread, Strum |

| Control | Range | Start | What it moves |
|---|---|---|---|
| Dynamics | 0 to 100 % | 38 % | K above |
| Tone | -100 to 100 % | 0 | The shared filter by two octaves either way, and near or far in Space by a quarter of its way |
| Dirt | 0 to 100 % | 10 % | 0 to 30 dB of drive on each note of Body and Air, level matched within 2 LU; and where it opens |
| Motion | 0 to 100 % | 30 % | Level of the Pulse layer from Off to +6 dB, where it enters, and the three "moves" |
| Space | 0 to 100 % | 35 % | Mix 0 to 60 %, and the body steps back |
| Length | 0 to 100 % | 50 % | All releases from a quarter to four times, the room's tail likewise |
| Weight | 0 to 100 % | 50 % | Ground from Off to +6 dB, and a shelf at 120 Hz by ±6 dB |
| Attack | 0 to 4,000 ms | per sound | Added to the attack of every layer; from 100 ms on Hit fades out |
| Blend | 0 to 100 % | 0 | From balance A to balance B: **level, tone and "enters at" of the four layers**, 12 stored distances. The sources stay |
| Swell | Off, 0.1 to 16 s, then 1, 2, 4, 8, 16, 32 bars | Off | d climbs by itself |
| Rhythm | Off, 1/4, 1/8, 1/8 dotted, 1/8 triplet, 1/16, Gallop, Offbeat, Long short short, Three over four, Heartbeat, One rise per bar, 4 spare | Off | Gates or strikes Pulse; moves the level and filter of the other layers as far as "moves" says |
| **Pulse notes** | All, Up, Down, Up and down, As played, Lowest and highest, 2 spare | All | Which notes of the held chord Pulse plays, one per step of Rhythm |
| Hit, Box, Width, Level | 0 to 100 %, 0 to 100 %, 0 to 150 %, -36 to 12 dB | per sound, 100 %, -6 dB | |
| Enters at | 0 to 100 % of d | Ground 0, Body 0, Air 25, Pulse 50 | |
| Ground notes | Lowest, Root, Follow | Lowest | Root needs a chord from one pad. Follow: the lowest note with 80 ms of glide |
| Place | near to far, 0 to 100 % | Body 20, Air 60, Pulse 45 | Delay to the room, treble, early echoes |
| Levels, octaves, tones, attacks, releases | as in `tools.json` | per sound | In hosts the layer's name comes first: "Ground level", "Air attack", "Pulse tone" |

**Window only**, saved in the song: sound and Loud sound of each layer, body of Box, kind of Hit, the 12 distances of Blend, Quality (Automatic, Best, Light), key and scale, what the strip does, Wheel (Sets, Adds), Plain. A source is chosen as a preset of the tool it comes from.

**Outputs.** Four more stereo outputs, silent until somebody uses them: Ground, Body & Air, Pulse, Room. A mixer of film music wants them, and a program fixes the outputs of a plugin when it loads it. They come **only if the probe on the day with Live shows that Live takes them**, and then in the first release ([REBUILD.md](../REBUILD.md), 8.4).

Knobs 2 to 7 have the same name and place in Multi FX and in all chain Racks. Knob 1 is "how much" in all of them. One hand learns one row.

## Picture

Four bands, one above the other, as wide as the window: Ground at the bottom, Pulse on top. Each is the real outline of what that layer plays now. Its brightness is how far it has come in, its height how loud it is. From every held pad a thread runs up to the bands it feeds. You press, and see the bands light up one after the other. The question: *who is playing now, and what would come next?*

## Numbers to pass

All by script, without Live, for **every** preset.

| Test | Pass |
|---|---|
| **Press from rest to full** over 8 s, D minor over two octaves, one low, one high note, struck at velocity 0.3 / 0.5 / 0.8 | at least 17 / 14 / 12 LU louder and 1.4 / 1.1 / 0.8 octaves brighter |
| Wheel 0 to 127 to 0 without pressure | at least 20 LU, the same way up and down within 1 LU |
| Steps of 5 % on that way | none above 2.5 LU, none back by more than 0.5 LU |
| **All eight knobs of page 1, end to end, at the rest point of velocity 0.5** | each at least 3 dB per twelfth of an octave, 0.3 octaves or 8 points of width; Attack: half of the level at least 0.5 s later. Knobs 2 to 6 move loudness by at most 2 LU |
| Mute one layer | its own band falls by at least 3 dB, or its beat is 3 times weaker. Otherwise the layer goes |
| Blend from A to B in 11 steps | loudness within 3 LU of a straight line, no hole |
| **Tones that belong to no note**, chord of four, Dirt 50 %, full pressure | below -30 dB. Aliases below -40 dB up to C7 |
| One finger of ten presses, Fingers on Each, velocity 0.7 and 1 | its note changes by at least 3 dB in its own band, the other nine by less than -60 dB. Pulse is off for this test, because it follows the strongest finger |
| Ten notes, all fully pressed | peak at most -1 dBFS, the guard takes at most 3 dB |
| Below 80 Hz | left and right the same |
| **Repeat.** 30 s held, RMS in 20 ms, below 4 Hz, in dB, likeness with itself at every shift from 1 to 10 s; one note, and a chord of four | at most 15 points above the live engine, never above 50 % |
| Loop against live engine at the same pitch | under 1 dB mean and 3 dB worst per third of an octave |
| Loop joins, layers entering | no 1 ms window above 8 kHz more than 6 dB over its neighbours |
| Load, 48 kHz, blocks of 64, moving fingers, Room or Hall | 10 notes: 12 % mean (14 with Voice Synth as Body), 25 % worst block. 16 notes: 15 %. Endless: 3 points more |
| First sound after choosing a preset | 150 ms. All loops ready: 20 s, second time 0.5 s |
| Export with an empty store | equal to the second export, every sample |
| Null test of the 76 old presets | every sample identical |
| 200 presets in a row, tool closed in the middle | no leak, no thread left, no file half written |

**Load, worked out from parts** [calculated from report 36, common part included, and the two test programs]. Air, Loud and Pulse at 0.07 % a voice, Dirt 0.092 a note, Ground 0.3, Box 0.1, Rooms 1.1:

| Body | 10 notes | 16 notes | with Endless |
|---|---:|---:|---:|
| Winds & Brass, one player | 9.0 % | 12.1 | +2.9 |
| Strings, two players | 9.8 | 13.7 | +2.9 |
| Voice Synth, two singers | 12.1 | 13.8 with 12 voices | +2.9 |
| String Machine; Electric Piano; Synth | 7.1 to 7.6 | 9.0 to 9.6 | +2.9 |

**Notes: 16 in the first version** (12 with Voice Synth as Body). **32 come later**, with Quality on Light: there Body is a loop as well, about 9.5 % [calculated]. The new players and bodies of wave 2 cost something too; the table is made again at its end.

## Presets: 60 in ten groups, six each

**Every one is heard by a person before it ships.** Two designers wrote about 150 ideas each; the rest of them stays in their proposals. The names below were checked against today's 2,277 presets: none is used. In brackets the 13 uses of FINDING_SOUNDS.md. Order in the recipe: Ground; Body; Air; Pulse.

| Group | Six sounds |
|---|---|
| **Full and wide** (Strings) | *First light, slowly*: low strings; strings; choir; grains. *Everyone stands up*: low brass; strings; high strings; wind. *Nobody moves*: none; still strings; flutes; none. *Lean in, light up*: none; strings; rubbed glass; none, Slide opens the choir. *Wide valley*: low strings; string machine; far brass; none. *The big chord*: all four, full weight only at the end |
| **Low and wide** (Strings) | *Low strings, leaning*: sub; low strings. *Cellos and sub*: sub; strings an octave down. *Deep bow*: none; one bow, dry. *Black water*: sub; low strings; none; moving string. *Low octaves*: strings in two octaves. *Slow weight*: Swell on 4 bars |
| **High and quiet** (Strings) | *High and still*: high strings without vibrato. *Glass harmonics*: bow near the bridge; rubbed glass. *Thin light*: no low end. *Solo over pad*: one bow; string machine far behind. *Muted strings, near*: dark and close. *Swell and stop*: lift ends it at once |
| **Choirs and breath** (Voices) | *Soft oo, open ah*: press opens the mouth. *Men below*: sub; low voices. *High voices, far*: large room. *Choir by finger*: silent until pressed. *Whisper choir*: air before tone. *Choir into strings*: Blend |
| **Brass and power** (Winds & Brass) | **Far and dark ones first:** *Far horns*: soft, large room. *Soft brass pad*: slow and round. *Horns come closer*: press takes the room away. Then, with saw or phase sound in the Loud layer: *Low wall*: low brass; brass; none; sub pulse. *Big low call*: low brass, Dirt, long room. *Three steps up*: a layer at 25, 50 and 75 % |
| **Small and close** (Keys) | *Felt keys and air*; *Felt keys and strings*: strings from 30 %. *Music box, slow*; *One bow, one room*; *Glass bowls, close*; *Clarinet and felt* |
| **Pads and skies** (Pads) | *Morning haze*: string machine; air. *Slow colours*: analogue, every voice opens at its own time. *Analogue and choir*; *Machine strings, wide*; *Grain clouds*; *Two skies*: Blend from dark to bright |
| **Pulses and clocks** (Textures) | *Quiet clock*; *Sixteenths in strings*: short bows, Pulse notes Up. *Low engine*: low strings in eighths. *Pulse that opens*; *Bass steps*; *Offbeat breath* |
| **Dark and tense** (Textures) | *Under the floor*: sub; moving string. *Slow cluster*; *Metal, bowed*; *Long shadow*: darkens for 12 s. *Cold wind, low string*; *Rust*: low brass, worn, narrow |
| **Hits, rises, falls** (Hits & Risers) | *Low boom*; *Metal hit*; *Hit and tail in key*; *Sub drop*; *Swell, backwards*; *Rise, 4 bars*: Swell on 4 bars |

- **At least 12 of the 60 hold a second balance for Blend**; in the others Blend is empty and the window says so.
- **No name says near or loud brass** until three people have heard the sound and agree. Loud brass is the weakest of our engines [report 32]: under full pressure it gets 0.48 octaves brighter, its start sound 0.11 [measured].
- **The first twelve** (wave 3): First light, slowly; Lean in, light up; Low strings, leaning; High and still; Soft oo, open ah; Far horns; Low wall; Felt keys and strings; Two skies; Sixteenths in strings; Under the floor; Rise, 4 bars. Together they use every source kind, both kinds of Pulse, Blend and Swell in bars.
- Not to be made: many voices sliding together into one huge chord. The best-known one is a registered sound mark of a cinema system [report 30].

## Later

| What | When |
|---|---|
| Any preset of any of our instruments as a source: "Send to Layer Synth" | Second step |
| 32 notes with Quality on Light | After the first release |
| Blend with four corners | If people use Blend at all |
| **Free recordings as packs**, one click, never in the installer: percussion 200 MB, strings 165, harp and tuned percussion 180, brass 130, woodwinds 115, world 180, organ 95, grand piano 185 [report 32] | After Sampler, which brings the file code |
| A recorded start of 0.2 to 0.4 s that flows into our live sound | The strongest later idea of report 32 |
| The owner's own collection | When he gives access. Nothing here waits for it |

## Rights

- No recording of others in the first version. Loops come from our engines, on the player's machine.
- Packs: only recordings given away without conditions (CC0), proof per file, listed in `NOTICE.md`.
- No names of composers, films, libraries, halls or products in names, tags or texts.
- Rows of levels, pitches and sounds that each repeat with their own length are **not** in the design: a patent register must be read first [report 30]. Rhythm is one pattern for level, filter and the row of Pulse, all of one length.

## Test first, and when to stop

1. **On the day with Live, 15 minutes.** First listen to the offline trial `swell_one_finger.wav` (one finger, nothing but our engines; it must be copied out of the scratch folder into the day's package). Then one Instrument Rack with four chains of today's plugins. Vesper, "Sub with a knuckle", keys below C3 only. Rosin, "The whole section breathes". Vowel, "Oohs behind the lead", 9 dB lower. Loom, "Speaking in eighths", 12 dB lower. MPE on for all four. Macro 1 on the four chain volumes and on Rosin's Bow force, and **pad pressure on Macro 1** through a Live or Max device that maps pressure to a control (Expression Control in Live 12 [memory]); if none does, the other hand turns the macro.
2. **The question is: would you want this under your finger? Not: is the Rack good?** Stacked plugins without the shared curves grew by at most 4.9 LU, so the Rack is weaker than the plan. What it says goes into this brief. **It does not cancel or shrink the tool.**
3. **In wave 3 the twelve sounds decide.** Five listeners. If fewer than 6 of the 12 would be used by 3 of 5, the first version gets **three layers and 24 sounds**: Ground, Body, Air. If loops sound dead beside the live engine to 3 of 5, Air becomes live too and the chord limit falls to 8 notes.
4. **If the tool misses its gate in wave 3 twice,** String Machine takes its place in "1 Start here" and the release does not wait.

## Needs first

| What | Where |
|---|---|
| Fingers, voice pool **with the strip**, chords | wave 1, team Fingers ([synth_chords.md](synth_chords.md)) |
| Values that are saved but not shown to the host ("window only"). Layer Synth has 62 host controls and about 100 values more; the common test refuses more than 64 host controls (`ct-test/src/lib.rs:378`) and today every control goes to the host (`ct-plugin/src/main_thread.rs`) [read] | first job of wave 1, team Host: `state.rs` |
| The strip in Rosin, Reed, Vowel, Mosaic, Tether; later starts, seats and bodies of players | wave 2, team Voices B |

The tool player is not needed: it starts as a plugin of the present kind in `Technical/plugins/layers`.

## Not settled

Whether 15 LU under one finger feel natural or tiring. Whether 60 % of the strongest finger is right for Hand. Whether the evened curve can be held below 2.5 LU per step with four layers entering. Whether a chain in a Rack gets all three finger directions. Whether Live takes the four outputs. Peaks: one test reached +2.9 dBFS without a guard [measured].

## Sources

Reports [30](../../../Inputs/research/30_film_and_definitive_synths.md), [31](../../../Inputs/research/31_film_sound_and_layered_effects.md), [32](../../../Inputs/research/32_orchestra_by_synthesis_or_free_recordings.md), [36](../../../Inputs/research/36_large_chords_and_load.md). Who proposed what, and what the critics said: [DESIGN_ROUND.md](../DESIGN_ROUND.md).
