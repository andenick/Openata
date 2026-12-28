# The design round of 28 December 2026

Three designers worked apart from each other, then one judge chose. Then two critics attacked the result, and it was revised. This page says what was proposed by whom, what was taken, what was refused and why, and what is open. The result stands in [REBUILD.md](REBUILD.md) and [tools.json](tools.json).

Base: reports [30](../../Inputs/research/30_film_and_definitive_synths.md) to [36](../../Inputs/research/36_large_chords_and_load.md) and the plan of the morning. **Nobody had Live, Max or a Push. Nobody has listened to anything.** Marks: [measured], [counted], [read], [snippet], [memory], [estimate]. Sections 1 to 6 describe the first round, with the corrections of the second written in; section 7 is the second round.

**What the owner asked, in short.** Test and judge the sounds. Order the tools better, make them easier to use. Fit to the Push: pressure, left-right, wheel, knobs, all of it in chords of any number. A great film synth with many sounds, and effects layered on it. FM as its own tool, or two, if the controls and the purpose differ. "Think a little bit more openly."

## 1. The three

| | Designer 1 | Designer 2 | Designer 3 |
|---|---|---|---|
| View | the player with a Push | the film composer | the newcomer and the producer |
| Tools | 52 | 54 | 56, with a way back to 48 |
| Modes left | 30 in 14 tools | 29 | 23 in 10 tools |
| Film instrument | Layer Synth, 4 layers with fixed jobs, 16 sources | Layer Synth, each layer with a soft and a loud sound, 154 ideas | Layer Synth, plays any of 861 presets |
| Layered effects | Racks, then Multi FX | tool first, then Racks; and Rise & Hit | Racks, then Multi FX with 11 chains; four daily chains |
| FM | two, with a stop rule | two, with a stop rule | two, with a stop rule |
| Measured for it | 216 knobs of 27 start sounds, press on 27 engines, two sets of layers | one finger from quiet to loud, price of a loop voice, mute test | which sounds survive as loops, "Tone" of 29 engines, 202 words |
| Strongest at | hands, chords, order on the Push | proof for the film instrument, numbers | finding sounds, honest limits |
| Weakest at | how a stranger finds things | knob order differs from tool to tool | the hand on the pad |

## 2. The scores

From 1 to 10. Use counts three times, clarity twice. "Work" and "Risk": high means little. One judge, one pass, so differences of less than 4 points mean nothing.

| | Use to the player ×3 | Clarity ×2 | Work | Risk | Fits what exists | Sum of 80 |
|---|---:|---:|---:|---:|---:|---:|
| Designer 1 | 9 | 8 | 6 | 5 | 8 | **62** |
| Designer 2 | 8 | 7 | 5 | 7 | 7 | **57** |
| Designer 3 | 7 | 9 | 7 | 7 | 7 | **60** |

- **1:** the only one who starts from the pad. Loses at risk, because the Sound knob and "Press adds notes" lean on things nobody has tried.
- **2:** the best evidence. Loses at work: three new tools besides the shared ones, and a growing Step Synth.
- **3:** the clearest for a stranger, and the most careful. Loses at use, because fingers and film get less thought.

No proposal was taken whole.

## 3. Where all three agreed

Without knowing of each other. These points count as settled until a hand or an ear says no.

1. Chords and fingers first. Everything rests on expression in steps of 32 samples and one voice pool.
2. **Layer Synth**, by this name, with four layers and one finger from quiet to loud. No tool called Orchestra. Never "realistic".
3. Two FM tools; the second one dies if twelve pairs do not convince.
4. Digital Synth, Texture Synth and Modulation go. Their names said nothing.
5. Bass Synth, Lead Synth, Wavetable Synth, Additive Synth, Chip Synth, Granular Synth, Wind & Rain, Plucked Strings, Freeze, Rotary Speaker, Tape & Lo-fi each stand alone. Vector Synth is Corners with Terrain, Drone Synth is Drone with Chaos, Synth is Analogue with Phase.
6. Multi and Moving string get no tool.
7. A thing is a mode only if about six of eight knobs keep their meaning.
8. The same twelve effect chains behind the same eight knobs. No free container.
9. 13 folders by use, 67 tags, a star, a trail, similar and opposite, and 16 tools in front.

## 4. Taken

| From | What | Where it stands |
|---|---|---|
| 1 | The fixed jobs Ground, Body, Air, Motion (now Pulse), and "enters at 0, 0, 25, 50, 75 %" | [film_instrument.md](briefs/film_instrument.md) |
| 1 | One level curve and one tone curve for all layers, which makes the finger strong enough (12.9 to 19.2 LU over the whole way) [measured]. The second round found less from the resting point; the curve now asks for 25 LU | same |
| 1 | Pages in the same order everywhere; Touch and Play as whole pages | REBUILD.md, section 3 |
| 1 | Curves **Slow** and **Stay**, for tired hands | [PUSH_GESTURES.md](PUSH_GESTURES.md), 2 |
| 1 | The movement moves the finger, not the knob ("ghost hand"), so every note of a chord moves by itself without touching 27 engines | same, 5 |
| 1 | Chords inside the instrument, so that one finger moves all notes of its chord | [synth_chords.md](briefs/synth_chords.md) |
| 1 | Longer, not Roll, as the start of drums; Shimmer, not Bend, for plucked strings | PUSH_GESTURES.md, 3 |
| 1 | Pads that play effects, now a mode of the Max device Pad Pressure; one Lite device for each tool or mode, no merging | same; REBUILD.md, 6.2 |
| 1 | Start sounds in which all eight knobs speak, at one loudness; a full press never quieter | REBUILD.md, waves 2 and 5 |
| 1 | "Hold tools back, do not merge" and its order | REBUILD.md, section 3 |
| 2 | Loops of our own engines, made on the player's computer (0.087 % of a core per voice [measured]) | film_instrument.md |
| 2 | Loud sound per layer, and the rule that it must be brighter than the soft one | same |
| 2 | The computed level curve, because the first try had steps of 3.1 LU and went back once [measured] | same |
| 2 | The mute test: a layer that nobody misses goes | same |
| 2 | Ten groups by picture, and most of the sixty first names | same |
| 2 | Our Rack writer cannot make the chains yet, against report 31 [read, confirmed by the judge] | REBUILD.md, 6.1 and wave 1 |
| 2 | The trial by hand in Live before the engine. Its power to stop the tool was taken away in the second round | film_instrument.md |
| 3 | Which sounds survive as loops: strings and voices do not, therefore a loop every 2 semitones there and a live Body | same |
| 3 | "Tone is not one thing": common knobs need their own sound code behind the layers [measured on 29 engines] | same |
| 3 | The names Many Players (there "More Players"), Shimmer Halo, Held Chord, Fuzz Wall | [multi_effect.md](briefs/multi_effect.md) |
| 3 | One amount per step; the four chains for every day | same |
| 3 | Five numbered folders, two steps deep; Racks named after what people type; the test with five people before names freeze | [FINDING_SOUNDS.md](FINDING_SOUNDS.md) |
| 3 | No Rack may only repeat the name of a tool, except one plain Rack for each starter and instrument | REBUILD.md, 6.1 |
| 3 | Surprise with locks | FINDING_SOUNDS.md |
| 3 | Two makers in the plug-in list, if Live groups by maker | day with Live |

## 5. Where they differed, and the choice

| Question | 1 | 2 | 3 | Chosen, and why |
|---|---|---|---|---|
| Clipper | in Drive | alone | alone | **Alone.** 3 of 8 knobs fitted, and Ceiling was not on page 1 |
| Multiband Compressor | alone | mode | alone | **Alone.** 4 of 8 knobs mean something else |
| Leveler | mode | mode | alone | **Mode.** 11 controls; same question as a compressor |
| Tremolo | mode of Volume Shaper | alone | alone | **Mode.** With new knobs on page 1 six of eight fit. The closest call of all; its Racks Tremolo and Auto Pan carry the words |
| Half-time | mode | mode | alone | **Mode**, Rack Half Time. 43 idle knobs behind page 1 are the price |
| Doubler | Chorus & Phaser | Pitch | Chorus & Phaser | **Chorus & Phaser.** No tool called Pitch is needed then |
| Frequency Shifter | alone | mode of Pitch | mode of Chorus & Phaser | **Alone.** Ring and shift are searched, and Shift and Direction must be on page 1 |
| Harmonizer | alone | mode | alone | **Alone, named Harmony.** "Harmonizer" is a registered mark, from memory |
| Multi's engines | sources in Layer Synth | into Step Synth | five into Step Synth | **Whole into Layer Synth**, with all presets unchanged. Step Synth has 64 controls and no room |
| Rises and hits | presets | own tool Rise & Hit | presets | **No tool.** "Push over" in Multi FX lands on the beat; the sounds are presets. If people miss it, it can come later |
| Held Chord in the tool | yes | yes | Rack only | **Yes**, with the bed 82 ms behind the dry sound and the same reported delay |
| Racks or tool first | Racks | tool | Racks | **Racks**, after the writer can do it (wave 1), and as a test for the tool |
| Knob 1 of Layer Synth | Dynamics | Dynamics | Dynamics | Same |
| Its other seven | Blend, Brightness, Weight, Attack, Release, Motion, Space | Tone, Morph, Motion, Space, Length, Weight, Attack | Tone, Dirt and others | **Tone, Dirt, Motion, Space, Length, Weight, Attack**: six of them in the same place as in Multi FX and all chain Racks. One hand learns one row. (Blend was the eighth until the second round) |
| Chain inside instruments | no | no | in Layer Synth | **No list of chains.** Dirt and Space are built in; one Rack puts a chain behind |
| Racks | 29 | 33 and 36 | 84 | **77**, and 16 chains, 5 Drum Racks, 32 plain ones by rule |

## 6. Refused

| Proposal | From | Why |
|---|---|---|
| The Sound knob as a host control now | 1 | A control that changes others can harm saved songs. A place stays free; a small test decides ([FINDING_SOUNDS.md](FINDING_SOUNDS.md), 5) |
| Press adds notes to the chord | 1 | Steals the most important gesture; nobody can tell which note comes. Later, as one word in the list |
| Quality as a host control | 1 | Belongs to the computer, not to the song. Window only |
| Page 1 of the old plugins kept where presets do not need it | 1, 2 | Page 1 now covers 63 % of what presets change, pages 1 and 2 together 88 % [counted]. Before 62 and 81 |
| Rise & Hit | 2 | See above |
| Step Synth with 18 or 13 engines | 2, 3 | No room for controls; the old presets would change. The choice "Chord" in its Scale list is good and gets a spare place |
| Side starts as vibrato in Layer Synth | 1, 2 | One rule for all: Side starts as pitch. Vibrato is one step away |
| Layer Synth as a door to all 861 presets in the first version | 3 | Makes the first version large. "Send to Layer Synth" is the second step |
| Hiding tools behind 48 names | 3 | Kept as a way back, not as the plan |
| Rows of levels and pitches that repeat with different lengths | reports 30 and 31 | A patent register must be read first |
| Orchestra tool, free container, third FM tool, second sampler, two effect slots in every instrument, script language, thousands of presets, preset map on the pads, automatic mixing | all three | More doors, not more music |

**Old briefs.** Jackdaw becomes the mode Clavichord in Electric Piano and Overspill the mode Tape heads in Delay, if they pass the rule for modes. Handover, Burnish, Stoke and Pleat wait. Burnish's idea, leaning in with one finger, is now in Layer Synth.

## 7. The second round: two critics

A composer (20 points) and an engineer (18) attacked the merged plan. Every point was checked against the code, the reports or by a measurement of our own. **Yes** = taken, **partly** = taken with a change, **no** = refused. Of the 38, 31 are taken, four of them with another rule than the critic asked for; 7 are taken in part. None is refused whole. What was refused stands in **bold**.

### What we measured to decide

| Question | Result | Mark |
|---|---|---|
| Is one finger strong enough from the resting point? | With a curve that asks for 25 LU: 18.0, 15.3, 13.1 LU louder at velocity 0.3, 0.5, 0.8, and 1.7, 1.3, 0.95 octaves brighter. Before: 12.6, 10.9, 9.5 | measured, offline |
| Does drive in three bands save a chord? | No. Foreign tones at 3, 6, 10, 20 dB of drive: -25, -21, -17, -10 dB in one band, -31, -27, -23, -14 in three. One drive per note: below -77 | measured |
| What does one drive per note cost? | 0.092 % of a core for one stereo note: 0.9 % for ten, 1.4 for sixteen | measured, test program, loaded machine |
| Do loops repeat? | One reader: yes, 100 % alike on one note. New places every 5 to 9 s in a loop of 8 s: as lively as the live engine, 30 against 25 % for strings, 31 against 20 for voices. For synth sounds 3.5 s are enough | measured |
| EQ: who uses the low band as a low cut? | 18 of 39 presets | counted |

### The composer

| # | Point | Verdict | What was done, or why not |
|---:|---|---|---|
| 1 | One finger gives 10 to 13 LU, not 15 to 20 | **Yes** | Curve asks for 25 LU, softest strike rests at 5 %, tests from the resting point at three velocities. The promise is now 17, 14, 12 LU |
| 2 | Dirt on the sum turns a chord into mud | **Yes**, stricter | One shaper per note, driven by its own finger; low layer and Pulse stay clean. **"6 dB on the sum as glue" refused**: it alone gives -21 dB of foreign tones and fails the critic's own limit of -30. Three bands help too little |
| 3 | The loops repeat | **Yes** | 8 s for strings and voices, 3.5 s for the rest, new place every 5 to 9 s, every note starts elsewhere, export waits, test with a formula |
| 4 | Late starts, chairs, seats: in no work list | **Yes** | Wave 2, team Voices B, before the reference ([synth_chords.md](briefs/synth_chords.md), section 2) |
| 5 | A composer's two faders do not work | **Yes**, with a choice | Controller 1, once moved, sets how much plays from 0 to 100 %, press adds on top. The window can turn that into "Adds". Controller 11 is level only, in every instrument |
| 6 | Missing for a real score: short notes, rows, stems, swells in bars, joined notes | **Partly** | Short sources that are struck again, "Pulse notes" with a row, Swell in 1 to 32 bars that lands on the beat, One line joins all layers. Extra outputs only if the probe shows that Live takes them. No switch "gate or strike": the source decides. The first sentence now says beds, swells and pulses |
| 7 | Three of eight knobs do little at the resting hand | **Yes** | Attack is knob 8, Blend goes to page 2, Motion and Dirt lower their own entry. All eight are tested at rest. The layer Motion is called Pulse |
| 8 | Pressure as loudness too weak in chords | **Yes**, with another rule | Every finger keeps its 6 dB; only what the sum gains beyond one full finger, at least 3 dB, is taken off |
| 9 | The melody finger swells the bass | **Yes** | The low layer follows the lowest note; dirt, box and room are per note; Pulse follows the strongest |
| 10 | The first door hides the hand | **Partly** | Macros 9 to 16 are the page Touch. **Mode instead of Fingers refused for now**: nobody knows whether macros pull the knobs back after a change of mode |
| 11 | "In key" chords leave the key | **Yes** | Every note glides along its own step of the scale; the text shows the key |
| 12 | "Each" is tiring on pads | **Partly** | New word **Hand**, start in Layer Synth and String Machine. **Refused for Strings and Voice Synth**: one voice that leans out of the group is what they are for. "Stay" now sinks |
| 13 | "Any number" is not true | **Partly** | The promise is reworded, every window says its number, doubled octaves go first. **Chord controls stay in Drone Synth**: one pad with a chord is what a drone is for |
| 14 | Slide has no way left near the edge | **Yes**, adjusted | Each direction has its own way, at least 20 % of the pad; the dead way grows to 1.5 mm in chords |
| 15 | Guards undo the gestures | **Yes** | Headroom by number of notes before the guard; the test runs at velocity 1 too |
| 16 | The trial Rack can kill the idea for the wrong reason | **Yes** | Listen first, pressure on the macro, another question, and no veto. The twelve sounds decide |
| 17 | Wrong first eight: Organ, EQ, Drum Kit, Step Synth, Lead Synth | **Partly** | Organ, Drum Kit and EQ changed; **Low gain stays on page 1 of EQ**, because a frequency without a gain does nothing. Step Synth starts with Brightness. Lead Synth: new order and a Rack "Synth Lead"; **the name stays**, it is the owner's word |
| 18 | Two pages disagree about notes into effects | **Yes** | One wording everywhere: declared in the first release or never, and only if the probe says yes |
| 19 | Loud near brass is promised, its engine is the weakest | **Yes** | Far and dark sounds first, saw or phase in the loud layer, "Low brass wall" is now "Low wall" |
| 20 | Racks cannot judge Multi FX fairly | **Yes** | Rack plus one rendered example per chain; Held Chord does not count |

### The engineer

| # | Point | Verdict | What was done, or why not |
|---:|---|---|---|
| 1 | The day plan misses the trials the design needs | **Yes** | Exact list and place in REBUILD.md, wave 0. LIVE_DAY.md belongs to another team; the coordinator has to put it there |
| 2 | The finger cannot reach its note in the Body | **Yes** | The strip: one function per voice before the sum, in the voice pool |
| 3 | Layer Synth does wait for Core | **Yes** | Values that are saved but not shown to the host are the first job of wave 1 |
| 4 | Six instruments miss the load limit | **Partly** | Limits "must" and "goal", per tool. **One player from nine notes on refused**: it saves only about 1 % of a core at ten notes. Faster engines stay in wave 5 |
| 5 | The checking script cannot fail | **Yes** | Rewritten; 34 planted faults, all found |
| 6 | Three groups edit the same files | **Yes** | Uses and tags in files of their own; the touch script runs once, before the teams |
| 7 | Work without owners | **Yes** | An owner for each file of `ct-core`; team Window; the test with five people is a gate |
| 8 | The release cannot pass its own gate | **Yes** | Guitar FX in a first form, only 51 tools frozen, the sixty sounds are part of the release |
| 9 | Notes into effects contradict each other | **Yes** | See composer 18 |
| 10 | Load of Layer Synth understated | **Yes** | Calculated again with every part; 16 notes promised, not 32 |
| 11 | The stop of FM Bass & Drums never stops | **Yes** | 9 of 12 preferred, hidden equal pairs, rivals by somebody else; chains need 4 of 5 |
| 12 | The repeat test contradicts the loop | **Yes** | See composer 3 |
| 13 | "2 % more load" cannot be measured | **Yes** | 0.05 % of a core for the frame, with an empty engine |
| 14 | Five tools break the rule for modes | **Partly** | Written as an exception for four; Volume Shaper is repaired by 1.7 ms of padding. **Spectral tools of their own refused for now**: the owner agreed to these homes. The gap in Live decides before the names freeze |
| 15 | Side may not reach drums | **Yes** | Side starts Off there; one question for the day |
| 16 | Parallel chains stay open | **Yes** | No Rack with a dry branch until Live has answered |
| 17 | An export may differ | **Yes** | It builds the loops first; the sound revision of every source is stored |
| 18 | Small ones | **Yes** | Repaired faults marked, disk figure, one device Pad Pressure with a mode "Effect pads" in wave 5a, words of Vector Synth, no delay in Layer Synth |

## 8. What changed against the plan of the morning

| | Before | Now |
|---|---:|---:|
| Tools | 35 | **54** (26 instruments, 28 effects) |
| Tools that hold several old plugins as modes | 14 | 13 |
| Tools with a Mode knob (with Sampler, and with places kept in Electric Piano and Delay; now also Multi FX) | 17 | 17 |
| Modes made of old plugins | 47 | 28 |
| Host controls | 1,121 | 1,681, of them 176 planned |
| Idle places on page 1 | 24 of 376 | 16 of 224 |
| Racks named after words | 75 | 77, and 16 chains |
| Light devices | 16 | 21 |
| Of 202 words found by tool names; with Racks; with search words | 25; 67; 128 | 46; 107; 168 |

The last row flatters us: the names were chosen knowing the list.

New: Layer Synth, FM Bass & Drums, Multi FX. (Sampler was planned already.) Names that went: Digital Synth, Texture Synth, Modulation, Pitch, Groovebox. The check script changed with the rules; 16 points stand at its top.

**Are 54 "fewer, bigger tools"?** No. It is the price of the owner's second wish, that a thing with its own knobs and purpose may stand alone. 34 of the 54 hold one old plugin and need no new machinery. A person sees 16. A tool may be added after the release but never taken out, so holding back is free and merging later is not.

## 9. Order of work, and why

Two teams at a time, because the machine carries two builds. Team Window is light and builds one crate.

| Wave | Teams | Playable afterwards |
|---:|---|---|
| **0**, 29 December | the owner, with today's build | 70 plugins, 48 Max devices, Synth Lite with chords, a hand-made layer Rack |
| **1** | Fingers; Host. Beside: uses and tags, words, the picture for the test with five people | five instruments with 24 to 61 moving notes, chords from one pad |
| **2** | Voices A; Voices B with players who are people. Beside: chain Racks | all instruments. Then the reference is taken |
| **3** | Core (three pilots); Layers; Window. Beside: **the test with five people** | **Layer Synth with twelve sounds, 16 notes** |
| **4** | the coordinator alone | the same, with the new names |
| **5** | Instruments; Effects; Window. Beside: 60 film sounds, Max, agents, Racks | all tools that need no new engine; Guitar FX in its first form |
| **8** | everything together | **the first release, 51 tools**, after people have listened |
| **6** | FM; Chains | FM Bass & Drums (or not), Multi FX |
| **7** | Guitar FX; Sampler | |

- Fingers and voices come before the reference recordings, because they change the sound slightly. The other way round every preset would have to be compared twice.
- Layer Synth starts early, in wave 3. It waits for the fingers, the strip in the voice pool and a place to save its values, all of wave 1 and 2, but not for the machinery of modes.
- Names freeze at wave 4, so the test with five people comes before it. It needs a picture only.

## 10. Seen on the way

| Found | By | For whom |
|---|---|---|
| A full press makes 8 of 27 engines quieter, two of them by more than 1 LU [measured] | 1 | wave 2 |
| 18 of 216 knobs on the first pages do nothing audible in the start sounds [measured; clicks and vibrato are hard to see] | 1 | wave 5 |
| Start sounds of 21 chord instruments lie between -14.1 and -24.9 LUFS [measured] | 1 | wave 5 |
| "Fog over the estuary" (Tether) gives -46.9 LUFS on a plain held note; it may need pressure [measured] | 3 | wave 2 |
| Terrain's Brightness and Tape's Tone run backwards inside | 3 | done, field `reversed` |
| Chaos was 3.1 dB off when moved by 3 semitones, although it seemed to survive as a loop [measured, one preset] | 3 | team Layers |

## 11. Least sure

In order of what a mistake would cost.

1. **Nobody has listened.** All sound numbers come from a script. Gate A of the plan still stands before a release.
2. **54 names.** They cannot be taken back after the release. The test with five people comes before they freeze.
3. **Does Live carry three finger directions into a plugin in a Rack, and do parallel chains line up?** Day with Live.
4. **Loops of our own engines** in Air and Pulse. By the measure they are now as lively as the live engine; the ear has not judged. If they sound dead, Layer Synth gets live layers and fewer notes.
5. **Loads above today's note counts** are straight lines from 1 and 8 notes.
6. **Are 15 LU under one finger natural or tiring?** Curve, resting point 38 %, 60 % for Hand, 5 points of slack are guesses.
7. **FM Bass & Drums** may be FM Synth with Drive. That is why it has a stop.
8. **Doubler** in Chorus & Phaser: only five of eight knobs mean exactly what they say; one is idle. **Tremolo** in Volume Shaper. **Half-time** in Stutter with 43 idle knobs.
9. **Left-right in chords:** how much dead way, whether anybody wants it as vibrato at the start, and whether it reaches a drum pad.
10. **Extra outputs and notes into effects.** If Live refuses them, stems and played filters need another way, and after the release it is too late.
11. **The Sound knob.** Tempting, untested.
12. How many letters a Push shows, and whether the maker name splits Live's list.
13. "Harmonizer" as a mark is from memory. The rules for names (`Inputs/research/15`, section 9) ask for a look into the registers before any name is final.

## 12. For the owner

- **Your own collected sources** stay on your computer until you give access. Nothing in this plan reads or needs them. When they come, they are kept apart, never published, and could serve as a yardstick, as own sounds in Sampler, and later as sources in Layer Synth.
- Please look at the points 7 to 15 in [REBUILD.md](REBUILD.md), section 12, when it suits you. The first three matter most: Bass Synth and Lead Synth as tools of their own (you had named them with the analogue synth as one family), the 54 names, and the name Layer Synth. Without an answer the plan stands.

## 13. Where the originals are

The three proposals, the two attacks and the scripts of both rounds were working files outside the repository: `design2/proposal_1.md` to `_3.md`, `design2/rev` and `design2/eng` in the scratch folder of 28 December. What is needed from them stands in the documents linked here. The lists of about 150 sounds each from designers 1 and 2 are worth keeping: whoever writes the sixty sounds should copy them to `Inputs/` first, because scratch folders are cleared.
