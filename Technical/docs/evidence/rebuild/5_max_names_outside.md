# Part 5: Max for Live names, search, modes elsewhere, preset folders

Written 28 December 2026. Nothing in the repository was changed.

**Marks.** [counted] = counted by script in the repository today. [read] = I read the file or source. [search] = I saw only a search digest of the linked page; ableton.com, soundonsound.com and most other sites cannot be opened from here. [memory] = not checked. [estimate] = my own calculation with an assumption that is named.

## 0. The short version

1. **47 Max devices become 40.** 16 are "Lite" sound devices, 10 real-time note devices, 13 clip tools (6 generators, 7 transformations), 1 agent device. Seven pairs merge.
2. **"Openata" in front is good in the browser and bad on Push.** A Push column is 120 pixels wide. "Openata" alone needs an estimated 57 to 73 of them. The tool's word is cut to a few letters or less. Test this on a Push before any name is frozen.
3. **Live finds a plugin by its name, its maker and a coarse category, and by nothing else we send.** VST3 has no field for a description or tags. "Chorus", "tape", "FM", "sidechain" and "stereo width" find nothing in our 35 names. The way out is one small Rack per mode, named with the word people type.
4. **The category labels of at least eight tools are wrong or too coarse today** (table in B1). The wrapper turns pitch tools into "Pitch Shifter", which is not one of Steinberg's words, and has no entry at all for a gate. We can write the correct label for each tool ourselves.
5. **Parameter names must be right in every mode.** One developer reports that Live ignores a plugin's request to rename parameters while a Set is loading. So the eight knobs need names by role, not by mode.
6. **Presets: instruments sorted by use, effects sorted by mode.** The old plugin name becomes the mode. 1,690 presets then sit in folders of 43 or fewer, by a first automatic sorting.

---

## A. The Max for Live devices

### A1. Rules for the names

- "Openata", then what it is, then "Lite" if a big plugin of that name exists.
- The first word after "Openata" is the telling one: "Chord Progression", not "Progression of Chords".
- No two devices of one kind may start with the same word. That is why the chance device is "Chance" and not "Note Chance": beside "Note Echo" and "Note Splitter" all three would read "Openata Note…".
- At most 25 characters with "Openata" for a clip tool, 29 for a device. Both are the longest names below.
- One rule in `DEVICE_GUIDE.md` must go: "Never use the name of a device in Live". The owner's decision replaces it. New rule: a plain word that Live also uses is allowed, because "Openata" stands in front.

### A2. Sound devices: 20 become 16

18 exist and two are being built (`rudiment_m`, `tine_m`; both already carry their new names in `device.py`).

| Today | New name | Remarks |
|---|---|---|
| Hearth M | **Openata String Machine Lite** | |
| Nettle M | **Openata Synth Lite** | Conflict 1: today it is a one-voice acid bass with 12 parameters |
| Bend M | **Openata Digital Synth Lite** | Phase mode only. The description must say so in its first sentence |
| Hollow M + Weather M | **Openata Texture Synth Lite** | Merge. Modes Drone, Weather. 8 parameters have the same id, 25 together, 26 with Mode |
| Anvil M | **Openata Bells & Mallets Lite** | |
| Thud M | **Openata Kick Lite** | |
| (being built) | **Openata Drum Kit Lite** | |
| (being built) | **Openata Electric Piano Lite** | |
| Ebb + Skew M | **Openata Delay Lite** | Merge. 8 of 12 parameters have the same id, 16 together. Conflict 2 |
| Clearing M | **Openata Reverb Lite** | |
| Pump M | **Openata Ducker Lite** | |
| Ember M + Keepsake M | **Openata Drive Lite** | Merge as one chain in series, not as modes: 15 parameters together. Wobble, Crush, Hiss, Crackle and Space at 0 do nothing |
| Cloud M | **Openata Granular FX Lite** | |
| Spiral M + Steps M | **Openata Modulation Lite** | Merge. Modes Phaser, Steps. 43 parameters together (34 and 11, two shared). Conflict 3 |
| Sympathy M | **Openata Resonator Lite** | |
| Snap M | **Openata Transient Shaper Lite** | |

Parameter numbers are [counted] from `device.py` and `Outputs/max_for_live/index.json`.

**One limit on merging in Max.** gen~ computes both branches of a choice when anything in them has memory (`DEVICE_GUIDE.md`, "Pitfalls"). Two engines in one gen~ therefore both cost processor time, and Push has little.

- Drive Lite and Delay Lite: harmless, because they are one signal chain.
- Texture Synth Lite and Modulation Lite: each mode needs its own gen~ or poly~, and the unused one must be switched off. For poly~ the guide already has the method (`mute 1` to `thispoly~`). Whether a stopped voice wakes up is on our list of unproven points. **If it fails in Live, these two stay two devices.**

**Rule for a Lite.** It may have fewer modes than its big sibling. It must do the first thing that its name promises.

### A3. Note devices that run in real time: 11 become 10

| Today | New name | Why this word |
|---|---|---|
| Gridwork | **Openata Step Sequencer** | Live 13 brings its own Step Sequencer, reported as a clip type and not a device [[search]](https://www.attackmagazine.com/technique/tutorials/building-beats-with-ableton-live-13/). Keep the name |
| Rungs | **Openata Arpeggiator** | Live's own has fixed orders; ours has a pattern you write |
| Deja | **Openata Random Melody** | A random melody that can lock into a loop |
| Condition | **Openata Chance** | Chance, every n-th time, rolls |
| One Key + Roots | **Openata Chords** | Merge. Both sit between the pad and the synth and both add a bass. 24 parameters with one shared id; with the double bass and key settings removed about 21 [estimate] |
| Rake | **Openata Strummer** | "Strum" is the name of a Live clip tool |
| Ripple | **Openata Note Echo** | Live has a "Note Echo" too. Same case as Delay |
| Hocket | **Openata Splitter** | Deals notes to 2 to 6 parts. "Hocket" is the correct term, but few people know it. Put it in the description |
| Dig | **Openata Pad Pressure** | |
| Lens | **Openata Camera Control** | Needs the program Openata Camera, so not on Push alone |

The planned "Shared Key" becomes **Openata Song Key**.

### A4. Clip tools: 15 become 13

Live 12 keeps **generators** and **transformations** in two menus of the clip view, and Max stores them as two kinds of file. A generator can never merge with a transformation, and neither can merge with a real-time device. Reported place: at the bottom of each menu, under "User" [[search]](https://help.ableton.com/hc/en-us/articles/14462716734876-Using-third-party-MIDI-Tools).

| Kind | Today | New name | Remarks |
|---|---|---|---|
| Generator | Progress | **Openata Chord Progression** | |
| Generator | Hook | **Openata Melody** | |
| Generator | Acidline + Walker | **Openata Bassline** | Merge. Styles Acid, Walking. 6 shared ids, 24 together, about 22 after joining leaps and key [estimate] |
| Generator | Beatmap | **Openata Drum Pattern** | |
| Generator | Spokes | **Openata Euclidean Rhythm** | Live has "Euclidean". Not merged with Beatmap: 25 and 16 parameters would need at least nine tabs in a field 152 pixels wide |
| Generator | Automaton | **Openata Evolving Pattern** | "Cellular automaton" goes into the description |
| Transformation | Pocket | **Openata Groove** | Swing, lean, looseness, accents. "Groove" also avoids humanise against humanize |
| Transformation | Ghost | **Openata Ghost Notes** | |
| Transformation | Doctor | **Openata Note Repair** | |
| Transformation | Voicelead | **Openata Voice Leading** | |
| Transformation | Mutation + Learner | **Openata Variation** | Merge. Ways Change, Learn. Both answer "give me another version of this". 18 parameters together, four tabs |
| Transformation | Motif | **Openata Motif** | A musical term, not a brand. A third way inside Variation would make 27 parameters: too many |
| Transformation | Remap | **Openata Key & Scale** | Both words that people use are in it |

The merges in this table swap tabs with the Style or Way menu. Hiding controls from a script in a clip tool is unproven (`DEVICE_GUIDE.md`, "Differences from real devices", Medium). If it fails in Live, undo both merges.

### A5. The agent device

Bridge becomes **Openata Agent Access**. It says what the device grants, and its main control is already called Access.

### A6. How the names look when they are cut

**Push.** The display is 960 by 160 pixels with eight buttons above and eight below [[read]](https://github.com/Ableton/push-interface/blob/main/doc/AbletonPush2MIDIDisplayInterface.asc) (Push 2; I assume the same for Push 3). That makes 120 pixels per column. I found no source for the font size or for how Push shortens a name. I measured our 27 Push devices with the font Inter Medium and 112 usable pixels [estimate]:

| Text height | "Openata" alone | What is left of "Openata Drive Lite" | "Openata Electric Piano Lite" | Names that become the same | Without "Openata": complete names |
|---|---|---|---|---|---|
| 14 px | 57 px | Openata Drive… | Openata Electr… | 0 of 27 | 21 of 27 |
| 16 px | 65 px | Openata Dri… | Openata Ele… | 2 of 27 | 16 of 27 |
| 18 px | 73 px | Openata D… | Openata El… | **17 of 27** | 13 of 27 |

So a chain of four of our devices could read "Openata D…  Openata S…  Openata R…  Openata C…".

- "Lite" is always the first word to vanish. On Push alone that does no harm, because the big plugins do not run there.
- A person can rename a device in Live. Forum posts from 2016 to 2020 say that Push still shows the original name [[search]](https://forum.ableton.com/viewtopic.php?p=1771080). Whether that is still so is unknown.

**Live's device title.** No problem. The narrowest of our Max devices is 428 pixels wide [counted, `patchers/*.maxpat`]. The longest name, "Openata Transient Shaper Lite", needs about 159 pixels at 11 px text [estimate]. It also fits the 169-pixel height of a folded device, but only just.

**Clip tool menu.** The field is 152 pixels wide. "Openata Chord Progression" needs about 146. It will lose a few letters and stay readable.

**Why the telling word is not first.** The owner chose "Openata Synth", and in the browser that form is the better one: our tools stand together, and "Openata Delay" cannot be taken for Live's Delay. I therefore keep it. Three things soften the loss on Push:

1. Factory sounds arrive as Racks, and a Rack shows the **sound's** name. Whoever loads "Evening brass" sees "Evening brass".
2. Racks for modes put the telling word first: "Chorus (Openata)" (section B3).
3. If the test shows cut names, the Max devices alone could be called "Drive Lite (Openata)". This is question 1. It has to be answered before release, because a Max device is found again by its file name.

Words inside the devices that must change with the names: "Common Tone Camera" in Lens and "Acidline" in a hint of Nettle M [counted in the text of all 47 `device.py`; other old names occur only in comments and in a device's own text]. The `tags` field in `builder/device.py` says "Common Tone" plus the family; it should say "Openata" plus the search words of B2. Whether Live reads that field is unknown.

---

## B. The plugin names against Live and against what people type

### B1. What Live's search can see

| We send | Does Live use it? | Evidence |
|---|---|---|
| Plugin name | Yes. A user reports that the search also matches a word inside a longer name | [[search]](https://forum.ableton.com/viewtopic.php?p=1825782) |
| Maker | Yes, as the tag "Creator" | [[search]](https://www.soundonsound.com/node/4931445) |
| VST3 category | Yes, since 12.1, if it matches one of Live's own | [[search]](https://edu.garnishmusicproduction.com/?p=25155) |
| Description, tags | **No.** VST3's class information holds name, maker, version and category only | [read] `ipluginbase.h`, Steinberg, MIT, in the wrapper we use |
| Sound tags on a plugin | No. Third-party plugins do not appear under "Sounds", even when tagged by hand | [[search]](https://help.ableton.com/hc/articles/11425042663708) |
| Name of a file in the User Library | Yes | [[search]](https://www.ableton.com/en/live-manual/12/using-plug-ins/) |
| Tags for our own files | I found no supported way to ship them, nor did reports 14 and 15 | One unconfirmed hint: a sound seller ships `.vstpreset` files so that buyers can use tags on them (report 14) |

If the search compares letters only, "deesser" will not find "De-Esser" and "lofi" will not find "Lo-fi". Test both.

**Category labels.** Today every plugin gets the label of its colour family (`ct-plugin/src/entry.rs`), and the wrapper translates it [read, `categories.cpp`]:

| Tool | Label today | What is wrong | Label to write |
|---|---|---|---|
| Pitch | Fx, Pitch Shifter | Steinberg's word is "Pitch Shift" | `Fx\|Pitch Shift` |
| Delay | Fx, Reverb, Delay | Reverb comes first | `Fx\|Delay` |
| Filter | Fx, EQ, Filter | EQ comes first | `Fx\|Filter` |
| Vocoder, Resonator | Fx, Pitch Shifter | Neither shifts pitch | `Fx\|Vocals`, `Fx\|Filter` |
| Guitar FX | Fx, Distortion | "Guitar" is missing | `Fx\|Guitar\|Distortion` |
| Meter | Fx, Tools, Mixing | "Mixing" is not one of Steinberg's words | `Fx\|Analyzer` |
| Electric Piano | Instrument, Synth | "Piano" exists | `Instrument\|Piano` |

Exact labels per tool cannot be reached through the CLAP words alone: the wrapper has no entry for "gate" or "expander", turns "transient-shaper" into Distortion and "de-esser" into Restoration. `get_vst3_info` returns nothing today; it can return the label itself.

### B2. The 35 tools

"Same word" = Live has a device of exactly this name. "Not in our name" = words that a search in Live would miss. Live's device names are partly from search digests ([instruments](https://www.ableton.com/en/live-manual/12/live-instrument-reference/), [Live 13](https://www.musicradar.com/music-tech/ableton-live-13-is-here-everything-you-need-to-know-about-lives-latest-update)) and partly [memory]. The words people type are my judgement, supported by shop and directory headings such as [Transient Shaper](https://www.pluginboutique.com/product/2-Effects/36-Transient-Shaper/7748-Transient-Shaper-2), [Stereo Width](https://www.pluginboutique.com/product/2-Effects/27-Stereo-Width/5699-WidthShaper-2), [Saturation](https://www.pluginboutique.com/product/2-Effects/44-Saturation/1801-Decapitator), [Envelope Shaper](https://www.pluginboutique.com/product/2-Effects/63-Envelope-Shaper/16921-Duck-2) and the [directory of a free-plugin site](https://bedroomproducersblog.com/free-vst-plugins/). I had no search statistics.

| Tool | Live has | Not in our name, but typed | Label |
|---|---|---|---|
| Synth | Analog, Drift, Poli, Bass | analog, analogue, bass, lead, acid, poly, pad | Instrument\|Synth |
| Digital Synth | Wavetable, Operator, Meld, Vector FM | wavetable, FM, phase distortion, vector, additive, chiptune, 8-bit | Instrument\|Synth |
| Texture Synth | Granulator III, Emit | granular, drone, ambient, pad, noise, rain | Instrument\|Synth |
| Sampler | **same word**, Simpler, Drum Sampler | slice, chop, sample | Instrument\|Sampler |
| Electric Piano | Electric | e-piano, EP, keys, tine, reed | Instrument\|Piano |
| Organ | - | drawbar, tonewheel, rotary | Instrument\|Synth |
| String Machine | - | string ensemble, strings pad | Instrument\|Synth |
| Strings | Tension | violin, cello, bowed, plucked, orchestral | Instrument\|Synth |
| Winds & Brass | - | flute, sax, trumpet, horn, woodwind | Instrument\|Synth |
| Voice Synth | - | choir, vocal, vowel, formant | Instrument\|Synth |
| Bells & Mallets | Collision | marimba, vibraphone, kalimba, singing bowl | Instrument\|Synth |
| Drum Kit | Drum Rack, Impulse; Live 13: Drum Synth | drums, drum machine, snare, hat | Instrument\|Drum |
| Kick | DS Kick | bass drum, sub, 808 | Instrument\|Drum |
| Hand Drums | - | percussion, conga, tabla, bongo | Instrument\|Drum |
| Groovebox | - | sequencer, beat maker | Instrument\|Synth |
| Drive | Saturator, Roar, Overdrive, Redux; Live 13: Clipper | saturation, distortion, tape, lo-fi, clipper, bitcrusher | Fx\|Distortion |
| Guitar FX | Amp, Cabinet, Pedal | amp, cab, amp sim, pedal | Fx\|Guitar\|Distortion |
| EQ | EQ Eight, EQ Three, Channel EQ | equalizer, equaliser, dynamic EQ, resonance, harsh | Fx\|EQ |
| Filter | Auto Filter | wah, low pass, sweep | Fx\|Filter |
| Compressor | **same word**, Glue Compressor, Multiband Dynamics | multiband, OTT, glue, leveler, vocal rider | Fx\|Dynamics |
| Ducker | - | **sidechain**, pump, volume shaper | Fx\|Dynamics |
| Gate | **same word** | expander, noise gate, spectral gate | Fx\|Dynamics |
| De-Esser | - | deesser, de esser, sibilance | Fx\|Dynamics\|Vocals |
| Limiter | **same word** | maximizer, loudness, true peak, mastering | Fx\|Dynamics\|Mastering |
| Transient Shaper | **same word in Live 13**, Drum Buss | punch, attack, envelope shaper | Fx\|Dynamics |
| Reverb | **same word**, Hybrid Reverb | hall, room, plate, spring, shimmer, freeze, convolution | Fx\|Reverb |
| Delay | **same word**, Echo, Grain Delay | echo, dub, ping pong, tape echo | Fx\|Delay |
| Modulation | Chorus-Ensemble, Phaser-Flanger, Auto Pan-Tremolo | **chorus, phaser, flanger, tremolo**, auto-pan, rotary, vibrato | Fx\|Modulation |
| Stutter | Beat Repeat | glitch, beat repeat, half time, tape stop, reverse | Fx\|Modulation |
| Pitch | Shifter, Auto Shift | harmonizer, harmoniser, doubler, octave, detune | Fx\|Pitch Shift |
| Vocoder | **same word** | robot voice, talkbox | Fx\|Vocals |
| Resonator | Resonators, Corpus, Spectral Resonator | sympathetic, tuned, comb | Fx\|Filter |
| Granular FX | Grain Delay, Spectral Time | texture, cloud, freeze | Fx\|Delay |
| Utility | **same word** | gain, **stereo width**, widener, mono, low end, phase | Fx\|Tools\|Spatial |
| Meter | Spectrum, Tuner | LUFS, loudness, analyzer, analyser, reference | Fx\|Analyzer |

**Result.** Nine of 35 names are identical to a Live device: Sampler, Compressor, Gate, Limiter, Reverb, Delay, Vocoder, Utility, and Transient Shaper from Live 13 on. That is acceptable with "Openata" in front. Say "Openata Delay" in every text and never "the Delay".

**The weakest names for search** are the broad ones: Digital Synth, Texture Synth, Modulation, Drive, Pitch, Utility, Ducker. Nobody types "digital synth" when looking for FM. The owner's own example was "FM Synth", and that name does not exist in the agreed list.

**Live 13 changes the picture.** The public beta contains a Transient Shaper, a Clipper with soft and hard modes, a Drum Synth with many engines and a step sequencer [[search]](https://cdm.link/ableton-live-13-hands-on-whats-new/). Four of our tools meet free competition from the host in early 2027. Transient Shaper and Clipper are reported for the Suite edition only.

### B3. Proposal: one Rack per mode

The loader already writes Racks. Add a small set that holds one tool in one mode with its default sound, named with the word people type and "(Openata)" behind it. Folder: `Openata/Start here/`.

| Tool | Racks |
|---|---|
| Synth | `Analogue Synth`, `Acid Bass`, `Lead Synth` |
| Digital Synth | `Wavetable Synth`, `FM Synth`, `Phase Distortion Synth`, `Vector Synth`, `Additive Synth`, `Chip Synth` |
| Texture Synth | `Granular Synth`, `Drone Synth`, `Chaos Synth`, `Terrain Synth`, `Wind and Rain` |
| Strings | `Bowed Strings`, `Plucked Strings` |
| Voice Synth | `Choir` |
| Bells & Mallets | `Marimba`, `Singing Bowl` |
| Drive | `Saturation`, `Tape`, `Lo-fi`, `Clipper` |
| Guitar FX | `Guitar Amp` |
| EQ | `Equalizer`, `Resonance Tamer` |
| Compressor | `Multiband Compressor`, `Vocal Rider` |
| Ducker | `Sidechain Ducker` |
| Gate | `Spectral Gate` |
| Reverb | `Room Reverb`, `Shimmer Reverb`, `Freeze Reverb` |
| Modulation | `Chorus`, `Flanger`, `Phaser`, `Tremolo`, `Auto Pan`, `Rotary Speaker` |
| Stutter | `Glitch Repeats`, `Half Time`, `Tape Stop` |
| Pitch | `Harmonizer`, `Doubler`, `Frequency Shifter` |
| Utility | `Stereo Width`, `Low End` |
| Meter | `Loudness Meter`, `Reference Compare` |

That is 49 Racks. They cost no plugin and no parameter, and the words can be extended after release, because a new Rack breaks nothing. Condition: Racks with our plugins inside have never been opened in a real Live, neither for instruments nor for effects (`LOADER.md`). If they do not load, ship `.vstpreset` files with the same names.

Inside our own window and in the loader the whole word list of B2 becomes a list of synonyms, so that "sidechain" finds the Ducker. "808" and "OTT" are names borrowed from products. They stand in B2 only to show what is typed; they must not become tags.

---

## C. How others handle several modes in one plugin

| Product | How the mode is shown | The knobs | Lesson |
|---|---|---|---|
| **Good: Soundtoys Decapitator** | Five buttons, A E N T P, always visible at the bottom | The same few in every style: Drive, Tone, cuts, Mix. Drive has automatic output matching | Best case for Drive: the mode changes the character, never the meaning of a knob [[search]](https://www.soundtoys.com/wp-content/uploads/Decapitator-Manual.pdf) |
| **Good: Valhalla VintageVerb** | One menu, bottom left. 8 modes in 2012, 20 now | Each mode is a separate algorithm behind one panel | A mode can be a whole engine. Modes were added over the years, which is what our VST3 lists cannot do unless places are kept free [[search]](https://valhalladsp.com/2023/02/10/valhallavintageverb-the-modes/) |
| **Good: Mutable Instruments Plaits** | A row of lights | Three knobs with a **role**: Harmonics (ratio, spread), Timbre (dark to bright), Morph (sideways). The detail differs per model | The model for Digital Synth and Texture Synth. Mosaic, with twelve engines behind three knobs, already works like this [[search]](https://pichenette.readthedocs.io/en/latest/modules/plaits/manual/) |
| **Good: Ableton Meld** | Menu per engine | Two macro knobs per engine whose names follow the oscillator type; everything else stays | Keep the changing part small and in one place [[search]](https://www.ableton.com/en/packs/meld/) |
| **Bad: Guitar Rig 5 and 6** | A rack of modules | Automation numbers inside modules are given out dynamically and depend on the present rack. Users report that reordering changes the behaviour, and that an update broke existing automation | Never let the meaning of an automation number depend on what is loaded [[search]](https://native-instruments.com/ni-tech-manuals/guitar-rig-manual/en/automation-and-midi-control), [[search]](https://forums.steinberg.net/t/guitar-rig-5-automation-of-parameters/614191), [[search]](https://community.native-instruments.com/discussion/comment/55636) |

Worth watching: **Drum Synth in Live 13.** Four common controls (Transpose, Decay, Color, Volume) and a few engine-specific ones beside the menu, reported to show up on Push [[search]](https://cdm.link/ableton-live-13-hands-on-whats-new/), [[search]](https://www.attackmagazine.com/technique/tutorials/building-beats-with-ableton-live-13/).

I found no maker who documents what happens to recorded automation when the mode changes. Our rules must therefore be our own.

**One technical fact decides much.** A VST3 plugin may ask the host to read its parameter names again. A developer reports that Live ignores this request while a Set is being loaded, so lanes come back with other names [[search]](https://forums.steinberg.net/t/restartcomponent-kparamtitleschanged-during-session-recall/1001494). Changing names, as Meld does inside Live, is not safe for us.

**Ideas for our tools**

1. **Mode stands at one fixed place:** knob 1 of page 1 in every tool that has modes. The window shows it as a row of named buttons, and the drawing changes with it.
2. **Seven knobs have a role and one name for all modes.** Effects: amount, tone, time or rate, character, movement, width, Mix. Instruments: shape, colour, motion, attack, release, space, level.
3. **A test for every pair of knob and mode:** more of the knob goes the same way for the ear in all modes. More "tone" is never darker in one mode.
4. **Say it when a knob does nothing.** The name stays, the value reads "not in Tape". The window draws it faint. It stays automatable.
5. **Changing the mode by hand** keeps the shared knobs and brings back the values that this mode had last. **Changing the mode by automation** moves no other knob, because Live would see new values it did not write.
6. **The change is a crossfade of 10 to 20 ms,** and the old engine finishes its tail. Reverb and Delay need longer.
7. **The mode list is final before release** and carries at least two free places at the end, reading "(free)" and sounding like the first mode. Knob 1 on Push will stop at them. That is the price.
8. **Presets and Racks switch modes, not automation.** Say so in the manual: for two modes in one song, use two chains in a Rack.

---

## D. Folders, tags and search for 1,690 presets

### D1. How the groups are named today [counted, all 70 `presets.json`]

| What | Number |
|---|---|
| Presets | 1,690 in 70 plugins; 575 with movement |
| Group names | 61; 39 of them occur in one plugin only |
| Presets grouped by how they work | 890 of 1,690: Moving 284, Extreme 213, Camera 208, Touch 185 |
| Next largest groups | Pads 112, Drums 100, Bass 85, Guitar & keys 84, Vocals 78 |
| Different tags | 748; 264 used once; 153 used ten times or more |
| Names used twice or more | 30 names, 66 presets |
| Longest name | 28 characters. 989 names have more than 16, so most are cut on Push as well |

Merging without a new order would make this worse. Digital Synth would show 238 presets, 51 of them under "Touch".

### D2. The new order

**Three levels, one meaning each.**

| Level | Instruments | Effects with modes | Effects without modes |
|---|---|---|---|
| Folder 1 | Tool | Tool | Tool |
| Folder 2 | **Use** (Pads, Bass, Keys ...) | **Mode** (Chorus, Phaser, Tape ...) | **Use** (Voices, Drums ...) |
| Name | the sound | the sound | the sound |

Why different: for an instrument people ask "a pad, please". For an effect they ask "a chorus" or "tape", and each mode has 10 to 30 presets [counted], a good folder size. In the window both are filters, so nothing is lost: a pad player can also filter by mode, and an effect by use.

```
Openata/
  Start here/      Chorus (Openata).adg, FM Synth (Openata).adg ...
  Sounds/          Digital Synth/Pads/Glass whistle.adg
  Effects/         Modulation/Phaser/...      De-Esser/Voices/...
  Kits/            Four on the floor/1 Kick.adg ...
  Yours/           Synth/...
```

This is the tree of `ct-loader/src/library.rs` with the old plugin and group names replaced. "Yours" moves up one level, so that own sounds are found in one place. An alternative is to keep it inside each tool, as today.

**Uses:** the 15 of report 15 stay: Bass, Leads, Pads, Keys, Plucks, Bells & mallets, Strings, Brass & winds, Voices, Drones & textures, Drums, Guitar, Mix bus, Repair, Transitions.

**Marks, computed and never typed:** mode, moves, touch, camera, sidechain. "Moving", "Touch" and "Camera" disappear as groups. "Extreme" becomes a tag. Camera sounds are shown only while the camera program runs or the mark is chosen.

**Tags:** the 67 fixed words of report 15. The other old tags become synonyms that the search understands and nobody sees.

### D3. What each tool receives

Assumed homes for the eight plugins that the list does not mention: Tracer in Modulation, Ride in Compressor, Sieve in Gate, Berth in Ducker, Mosaic and Tether in Digital Synth, Bowl in Bells & Mallets, Zither in Strings. The other parts of this study decide that; the numbers change with it.

| Tool | Presets | Folders after a first sorting by script (largest first) |
|---|---|---|
| Digital Synth | 238 | Pads 43, Bass 37, Leads 30, Keys 29, Drones 15, Bells 14, open 31 |
| Texture Synth | 149 | Keys 26, Drones 24, Pads 24, Bass 18, Leads 12, open 22 |
| Modulation | 111 | by mode: Tracer 29, Tremolo 22, Chorus 20, Phaser 20, Rotary 20 |
| Synth | 91 | Bass 26, Leads 20, Voices 9, Keys 8, Pads 7, open 8 |
| Drive | 86 | by mode: Drive 24, Tape 23, Lo-fi 21, Clipper 18 |
| Reverb | 83 | by mode: Reverb 29, Rooms 18, Shimmer 18, Freeze 18 |
| Strings 60, Bells & Mallets 60, Pitch 56, Compressor 54, Utility 54 | 284 | Pitch: Doubler 21, Shifter 18, Harmoniser 17 |
| EQ 48, Stutter 45, Gate 37, Ducker 36 | 166 | |
| 19 more tools | 482 | 17 to 30 each |
| Sampler | 0 | needs a collection of its own |

**How far a script gets.** Use follows from today's group for 617 presets and from the tags for 656 more. For 164 several uses fit, and for 253 none does. So 417 need a reader. Report 15 found only 162 open cases with a looser rule; my rule table is stricter, not better.

### D4. Finding, step by step

1. **Search covers** name, description, use, mode, tags, tool and synonyms. Typing two words narrows the result. "warm chorus" finds Modulation sounds in the mode Chorus with the tag warm.
2. **Synonyms in one file,** used by window, loader, website and agents: the words of B2, both spellings (harmonizer, harmoniser; lofi, lo-fi), and the old tags. Not the 70 old plugin names: nobody outside knows them.
3. **The list shows** name, mode, use. So two sounds with one name can be told apart.
4. **Favourites:** one star and one file for plugin windows, loader and agents. The loader has this file already (`favourites.json`), with keys such as "thud: Club kick"; the plugin windows do not have it yet. The key must become the permanent id.
5. **Permanent id:** tool, first mode, name, for example `modulation.phaser.slow-tide`. It never changes, even if the name does. It also solves the five names that would occur twice in one tool: Glass whistle and Square root and Paper marimba (Digital Synth), Sub waits for the kick (Ducker), Glacier (Reverb). No sound needs a new name for this.
6. **In Live:** star a Rack with a Collection colour. In Live 13 presets are reported to be grouped by sound tags for instruments and by device tags for effects [[search]](https://www.ableton.com/fr/release-notes/live-13-beta/). Our folder names should then be Live's own words. Compare the 15 uses with Live's list on a real computer.

### D5. What breaks if it is forgotten

- **Kits.** 28 kits with 111 tracks point to 217 plugin and preset pairs by old name, in 48 plugins [counted, `ct-kits/kits.json`]. One script must translate them from the same table as the presets.
- **Knob ids.** Every preset stores values by the old plugin's knob ids. When four engines share knobs, the values must be translated and the sound compared before and after. That is the work of the other parts; the preset table needs a column for it.
- **Words from products** still in names: "808 stays clean", "808 heard on phones", "Bark clavinet", "Reese with teeth", "Reese with a firm middle", "Reese under ice". Also the group "808 & bass", 12 tags, 8 descriptions and one kit track. The owner allows these changes.
- **Descriptions** that explain a sound through its old group ("Extreme", "Touch") should be read once after the move. I did not read all 1,690.

**Test of the result:** give ten search words to someone who does not know the suite (sidechain, chorus, FM bass, tape, house piano, shimmer, choir, kick, vocal, wide). Eight must find a fitting sound within three actions.

---

## Conflicts with the agreed grouping

1. **Synth Lite.** Nettle M is a one-voice acid bass. The name promises a full synth, and Push alone still has no analogue-style polysynth, although analogue synths are one of the owner's four first sounds. I advise: add a polyphonic mode first, then release under this name.
2. **Skew M goes into Delay Lite, not Pitch Lite.** It is an echo whose repeats drift in pitch. It shares 8 of 12 controls with Ebb and cannot harmonise or transpose. The big Skew can stay in Pitch.
3. **Modulation Lite would have no chorus.** That is the first thing people look for in it. Hearth M's three-phase ensemble (`devices/hearth_m/shared.genexpr`) could supply one.
4. **Steps M and Tracer have no place in the list.** I put both into Modulation: tremolo and auto-pan are also volume and pan moved by a shape, and Tide already covers part of it.
5. **"FM Synth" was the owner's own example,** but in the agreed list it is a mode of Digital Synth. The Rack "FM Synth (Openata)" brings the name back without a 36th tool.
6. **"Strings" and "String Machine"** look the same on a cut Push screen up to the sixth letter. Not a reason to change the list, but "Bowed" and "Plucked" as mode names help.
7. **Prefix against Push:** section A6.

## Questions for the owner

1. If a test on your Push shows that names are cut to "Openata D…", may the Max devices carry the word in front, "Drive Lite (Openata)"? The plugins would stay "Openata Drive".
2. May we add about 49 ready-made starting points such as "Chorus (Openata)" and "FM Synth (Openata)" to Live's browser? They are not new tools. They make the modes findable. I advise yes.
3. Should Synth Lite wait until it can play chords, or appear first as a bass-only device? I advise waiting.

## To test in Live and on a Push, before names are frozen

| # | Test | Decides |
|---|---|---|
| 1 | Load four of our Max devices on one track and photograph the Push display. Rename one in Live and look again | Question 1 |
| 2 | Type chorus, deesser, lofi, Openata, and "openata drive" into Live's search | B1 |
| 3 | Look at the Device tags that Live gives each plugin; write down Live's whole list | Labels in B2 |
| 4 | Load a mode Rack for an effect and for an instrument | B3 |
| 5 | Record automation, change the mode, save, reopen: do lanes keep their names? | C, rules 4 and 5 |
| 6 | Switch the unused engine off in a merged Max device and watch the load on Push | Merges in A2 |

## What I did not check

- I opened no page of ableton.com, Sound on Sound, KVR or any shop. Everything marked [search] rests on a digest.
- Push's font, text size and way of shortening names. The table in A6 is an estimate with another font.
- Live's list of Device and Sounds tags, and which VST3 categories it accepts.
- Trademark registers. Plain words are hard to protect for anyone, but I looked nothing up.
- How the 47 devices sound or whether they open. Nobody has opened one in Live.
- Search statistics. The words people type are my judgement.
- My use table for presets was not checked against the sounds.
