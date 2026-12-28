# Finding a sound

Folders, tags, search words and the first screen, one system for all 54 tools and all presets. Written on 28 December 2026 from reports [15](../../Inputs/research/15_presentation_and_system.md) (4.2 to 4.4) and [33](../../Inputs/research/33_organisation_intuitive_use_and_fm.md) and three designs ([DESIGN_ROUND.md](DESIGN_ROUND.md)).
Marks: [counted] by a script here, [read] in a report, [memory], [estimate]. Nobody has listened to the sounds, and no stranger has tried any of this.

**The goal in one line.** From an empty track to a sound that fits: three moves, 60 seconds, without help.

## 1. What is wrong today

| Fact | Mark |
|---|---|
| 890 of 1,690 bank presets stand in groups called Moving, Touch, Camera and Extreme. That says how a sound moves, not what it is good for | [counted] |
| 748 different tags, 264 of them used once | [counted] |
| 30 names are used by 66 presets. "Under the ice" is a reverb and a synth, and nothing beside the name says which | [counted] |
| 64 names have more than 24 letters, 198 more than 22. How much a Push shows is not known | [counted] |
| Of 202 words that people type, 25 were in the old tool names. In the new ones 46, with Racks and Max devices 107, with our search words 168. The new list was made knowing the words, so this is too kind | [counted] |
| In studies people think in pictures and adjectives, long lists break the flow, and one designer's favourite word fails in 80 to 90 % of attempts | [read] |

## 2. One use, up to three words

### 2.1 Folders: 13 for instruments, 6 for effects

The same words in Live, in the window, on the web page. Never deeper than two steps.

| Instruments | Holds |
|---|---|
| **Bass** | anything that carries the low end as a line |
| **Keys** | pianos, organs, clavichords, struck and held chords |
| **Pads** | slow chords |
| **Leads** | one line in front |
| **Plucks** | short, falling, also stabs with a pitch |
| **Bells & Mallets** | metal, glass, wood with a pitch |
| **Strings** | bowed, single or many, also machines |
| **Winds & Brass** | blown |
| **Voices** | mouth and choir |
| **Drums** | kick, snare, hat, kits |
| **Percussion** | hands, skins, small things |
| **Textures** | drones, weather, noise, pulses without a tune |
| **Hits & Risers** | one moment: booms, rises, falls |

| Effects | Tools |
|---|---|
| **Space** | Reverb, Freeze, Delay, Granular FX, Resonator |
| **Dirt** | Drive, Clipper, Tape & Lo-fi, Guitar FX |
| **Movement** | Filter, Chorus & Phaser, Rotary Speaker, Volume Shaper, Stutter |
| **Level** | Compressor, Multiband Compressor, Ducker, Limiter, Transient Shaper, Utility, Meter |
| **Repair** | EQ, Gate, De-Esser |
| **Special** | Harmony, Frequency Shifter, Vocoder, Multi FX |

Every effect preset also says what it was made for, one of seven: Drums, Bass, Vocals, Guitars & Keys, Pads & Textures, Whole mix, Anything. These are the groups inside an effect's own window.

Rules: **every preset has exactly one use.** A tool shows only the uses it has. A folder with fewer than three sounds is not shown; its sounds stand under the next one.

### 2.2 Marks: worked out, never typed

**moves** (a movement route has a depth other than 0) · **touch** (Press, Slide or Side does something) · **chord** (Chord is not Off) · **camera** · **sidechain**. "Extreme" becomes a tag. Camera sounds are hidden until the camera program runs [read, report 15].

### 2.3 Tags: 67, no others

| List | Words |
|---|---|
| Measured, then confirmed by ear | bright, dark, thin, deep, wide, mono, short, long, soft start, hard start, still, moving, noisy, tonal |
| Character, chosen by a person, **one to three** | warm, clean, gritty, harsh, hollow, metallic, glassy, airy, breathy, woody, resonant, detuned, worn, gentle, heavy, tense, calm, playful, strange, extreme |
| Motion | in time, swell, pulse, gate, evolving, random, vibrato, tremolo, slide, riser |
| Style, only when it is obvious, at most two | ambient, breaks, cinematic, classical, disco, drum and bass, dub, electro, experimental, folk, funk, garage, hip-hop, house, industrial, jazz, lo-fi, pop, rock, soul, techno, trance, trap |

### 2.4 Four numbers per sound

Worked out from one render, C3 minor chord (bass: one C1; drums: one hit) at velocity 0.7, 4 s held, 4 s tail; effects: the shared test loop, before and after.

| Number | From | To | How |
|---|---|---|---|
| **dark to bright** | 0 | 100 | spectral centre, 100 Hz to 8 kHz on a pitch scale |
| **short to long** | 0 | 100 | time until 30 dB below the peak, 50 ms to 8 s; held sounds 100 |
| **still to moving** | 0 | 100 | change of level and spectrum between 100 ms windows after the first 300 ms |
| **thin to wide** | 0 | 100 | share of the sides, 0 to 60 % |

They sort lists, draw the map, and give **similar** (nearest eight with the same use) and **opposite** (farthest with the same use). **Use, tags, marks and the four numbers stand in one new file per tool**, `Technical/uses/<tool>.json`: one line per sound, keyed by its final id (`tape-lofi.tape.master-polish`), built-in ones included. So the move of wave 4 does not touch these files either. No `presets.json` is touched. Two reasons: the voice teams of wave 2 write in the same preset files, and the 587 built-in presets have no field for a use or tags at all (`struct Preset` in `crates/ct-core/src/def.rs:56`); today they all get the group "Essentials" (`crates/ct-core/src/library.rs:44`) [read]. Team Host reads the new file in `library.rs`; that is the only Rust in this job.

### 2.5 Names

**Names of today's presets and kits stay**, by the owner's decision. Only nine with product or artist words get new ones ([REBUILD.md](REBUILD.md), 5.5). So a list never shows a name alone: the use and the tool, and where there are several the mode, stand beside it. That also solves the 30 repeated names.

For **new** presets:

1. The word that matters comes first: "Low strings, leaning", not "Leaning into low strings".
2. At most 22 letters, because the Push cuts names [memory; to be read off the device].
3. A name exists once in all of Openata.
4. No artist, film, maker, product or product number.
5. A name that is only a mood needs one plain word that says what sounds.

### 2.6 How the old presets get there

| Step | Result |
|---|---|
| A script proposes the use from group and tags | **693 of 801** bank presets in the 27 instruments get one at once; 108 are left for a person or an agent [counted, first simple rules] |
| Effects: folder from the tool, "made for" from the old group | nearly all [estimate] |
| Old tags are translated by the list of other words; what has no match is dropped from the presets and kept in the list for search | 748 to 67 |
| The four numbers are measured; tags of the first list follow from them | all 2,277 |
| Nine names with product or artist words | new ones; `Technical/crates/ct-kits/kits.json` changes in the same step |
| 1 in 10 is checked by hand | wrong use in at most 5 of 100 |

Size M, wave 2, beside the voice teams, in files of its own. **Tags and groups do not change a sound**, so the reference recordings are not touched.

**Fewer is better.** After the first real listening every group is put in order by liking. A sound that three listeners would not use goes to an "Archive" folder and out of the lists.

## 3. Search words

One file, `Technical/docs/words.json`, for the window, the web page, the Racks and the agents: word → tool, Rack, use or tag, or an honest answer. About 200 words at first. `tools.json` holds the first ones in the field `search`.

| Kind | Examples |
|---|---|
| Same thing, other word | distortion → Drive; echo → Delay; sidechain → Ducker; drum machine → Drum Kit, Step Synth; imager → Utility |
| A sound people name | supersaw → its Rack; stab → Synth Stab; wobble → Wobble Bass, FM Bass & Drums; braam → Layer Synth, "Low wall"; riser → Multi FX, Layer Synth |
| A place or style | cinematic, film, orchestra, trailer → Layer Synth, folder 4 Film; chiptune → Chip Synth |
| Not there | grand piano, harpsichord, taiko, steel drum, looper, pitch correction, metronome |

**No product, maker or artist word stands in the file**, not even as a hidden one, because the file ships. Who types one gets what every unknown word gets: the uses, and the entries that are spelled most like it.

**An honest answer** has three parts: "We have no grand piano. Nearest: Electric Piano, *Velvet chords*. Free elsewhere: …". The third part only where we know a free one and have checked it.

**The 34 of the 202 words without a match in `tools.json` today** [counted]:

| 12 get a target in the file | 13 get an honest answer | 9 stay out, product or artist words |
|---|---|---|
| orchestral hit, braam (Layer Synth); vocal chops (Sampler, Slices); soundscape, sound effects (Textures, Hits & Risers); house piano (Electric Piano); fm drums (FM Bass & Drums); vocal synth (Voice Synth); lfo (the Movement page); mid side, channel strip (Utility, chain Racks); tilt eq (EQ) | grand piano, upright piano, harpsichord, steel drum, shaker, cowbell, taiko, modular, pitch correction, linear phase, auto filter, looper, metronome | they are in report 33, section 3.1 |

Goal: 180 of 202 lead to a sound or a tool, 13 to an honest answer.

**Search rules in the window:** letters are enough ("wa pa" finds Warm Pad); hyphens, capitals and plural do not matter; several words narrow; first names, then uses and tags, then other words; one typing error is forgiven in words of five letters or more.

## 4. The first screen

### 4.1 In Live and on the Push

```
Openata
  1 Start here       16 tools, one Rack each, in the order of start_here
  2 Sounds           13 folders: Racks, and presets of all instruments
  3 Effects          6 folders
  4 Film             Layer Synth, the 12 film chains, the ten groups
  5 Notes and drums  Max devices, Drum Racks
```

- The numbers hold the order, because Live sorts by name. Racks are named after what people type ([REBUILD.md](REBUILD.md), 6.1).
- **The sixteen:** Layer Synth, Synth, Bass Synth, Wavetable Synth, FM Synth, Electric Piano, Strings, Step Synth, Drum Kit, Kick, Drive, EQ, Compressor, Reverb, Delay, Multi FX. Granular FX holds the last place until Multi FX exists (wave 6). Layer Synth is part of the first release with its 60 sounds; if it misses its gate in wave 3 twice, String Machine takes the first place.
- "1 Start here" begins with one Live Set, **Load this first**: a bass, a chord, a drum kit, one effect, eight bars, and the hand at work: automation of Press and Slide, so that it is also heard without a Push.
- **The plug-in list** shows all 54 names. The wrapper could give the 38 others the maker "Openata More" [read in its source, not tried]. The day with Live decides; after the first release it never changes.
- On a Push the way is: Add, User Library, Openata, folder, sound. Four turns and presses [memory].

### 4.2 In every window

```
+-----------------------------------------------------------------------+
| Slow colours            *   <  >   Similar  Opposite  Surprise   ...  |
+-----------+-----------------------------------------------------------+
| What do   |  dark ................................. bright            |
| you need? |  short      o Slow colours        o Two skies             |
|  Bass     |        o Morning haze     o Grain clouds                  |
|  Keys     |  long                          (map or list, one click)   |
| > Pads    +-----------------------------------------------------------+
|  Leads    |  the picture, and a dot for every finger                  |
|  ...      +-----------------------------------------------------------+
|  Search   |  the eight knobs, large, with words                       |
+-----------+-----------------------------------------------------------+
                                       [ Eight knobs | Everything ]
```

- Click a use: the first sound is ready for the next key. The held chord plays on in the old sound until it is released.
- **Map and list**, one click apart. Every dot has its name: maps without names lose in studies [read]. Axes in words.
- **Keys:** up and down try, Enter keeps, Escape brings back exactly what was there, F stars, typing searches. Everything works without a mouse.
- **Star.** A file: `Documents/Openata/Favourites/<use>/<name>`, and a preset for Live in the User Library. So favourites show on the Push and outlive a new version. One file for all copies of a tool.
- **Trail.** The last 20 sounds and states with back and forward. Hold B to hear the one before, let go to be back.
- **Surprise** stays inside the use and has four locks: Notes, Tone, Space, Movement. It changes at most half the open controls, stays within 3 dB, and enters the trail.
- **Same loudness** while trying: every sound within 2 LU. Off when it is kept.
- **Eight knobs or Everything:** remembered per tool. Nothing moves by itself: 7 of 20 people did not notice when menus changed by themselves [read].
- **The mode in words**, always, never only as a colour.

**Who builds it.** Team **Window**, waves 3 to 5: one team owns the window code (`ct-ui`, later `oa-ui`) from wave 3 on, writes `words.json` with the search, and nobody else edits there. The first plan gave this work to nobody.

Layer Synth opens on the same screen with ten large tiles, one per group of its brief, each with a line in plain words.

## 5. The Sound knob: open

**The idea** (designer 1): a knob whose value text is the name of a sound. On a Push you turn it while a chord is held, and the next sound fades in, without the browser.

**Why it is not in the list of controls yet**

| Doubt | |
|---|---|
| One control that moves others is a danger for saved songs | On load it could write old values over the player's own changes |
| Live may record it as automation and then undo our edits | |
| Hosts differ in what they do when many values change at once | |
| No other tool of ours has a control that changes others, except Mode, and Mode keeps every value | |

**How it would be built, if the day with Live says yes.** Number 980. It lists starred sounds, then the tool's own, 128 places. It loads **only when its value changes while the program runs**, never when a song opens. Old sound out in 100 ms. Movement cannot turn it. Not automatable where the format allows that. Each change enters the trail.

**Until then** next and previous are commands of the window, and of the agent bridge. One place stays free for it in every tool that has room; Sampler (63 controls) and Step Synth (64) have none and get it only through the window.

**Test:** two of our plugins, a test control of that kind in one of them, a Live Set saved, opened, undone, with automation. Then ten minutes on a Push. Question list: REBUILD.md, 8.4.

## 6. Work and order

| # | What | Size | Wave | Needs |
|---:|---|---|---|---|
| 1 | `words.json`; `Technical/uses/<tool>.json` for all presets | M | 2, beside. **Can start now**: no file of another team is touched | nothing |
| 2 | The four numbers, similar and opposite | S | 2, at its end, because the voices change the sound a little | the render tool |
| 2a | `library.rs` reads these files | S | 1, team Host | the form of the file, 1 |
| 3 | Folders in Live, 16 + 77 + 16 + 5 Racks | M | 5c | Rack writer with macros for several devices (1, Host) |
| 4 | Star, trail, keys, search in the window | M | 3 to 5a, team Window, once in shared code | 1 |
| 5 | Map, surprise with locks | S each | 5c, team Window | 2, 4 |
| 5a | **The test with five people** | S | **beside wave 3, and its result is the gate of wave 4** | a picture with places to click |
| 6 | "Load this first" | S | 8 | a real Live |
| 7 | Web page "If you are looking for …" | S | 8 | 1 |

## 7. How we know that it works

| Test | Pass | Who |
|---|---|---|
| Every preset has one use, 1 to 3 character tags, only words from the list; every new name exists once and has at most 22 letters | all | script |
| 202 words | 180 lead to a sound or a tool, 13 to an honest answer; the file holds no product, maker or artist word | script, one person |
| List opens; next sound ready; neighbour in Layer Synth | 100 ms; 50 ms; 150 ms | script |
| Any sound in the window | three actions, also without a mouse | script |
| Star, close, open; new version over it | same samples | script |
| 1,000 surprises | none silent, none above -1 dBFS, all within 3 dB | script |
| **Five musicians who do not know Openata** write down 20 words each before they see anything | these 100 words replace our list | people |
| Then 12 tasks of 60 s: "a growling bass", "make the piano less bright", "a warm pad", "make this voice wider", "a boom that is in tune" … | 10 of 12 solved by 4 of 5 people | people |
| 30 pairs "which is brighter, longer, more moving, wider?" | 24 of 30 as the numbers say | three people |

**The names of tools are frozen after the test with five people, not before.** Wave 4 writes the names into about 794 files, so the test must be over by then. A picture with clickable places is enough for it; no plugin and no Live are needed. It can be drawn today.

## 8. Not planned

A database that must be kept in step with the files. More than 67 tags. Stars as marks out of five. Folders by genre. A cloud account. Sounds sorted by a black box: people must see why a sound stands where it stands. A preset map on the 64 pads: later, as a Max device, if somebody misses it. The owner's own collection of sounds stays on his computer until he gives access; it would be sorted by the same script, with the same words, into a folder of its own that is never published.
