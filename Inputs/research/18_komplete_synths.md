# 18. Komplete, part 1: synthesizers and drum machines

Research date 2026-12-28. Field: the synthesizers and drum machines in Native Instruments Komplete, plus Maschine and the Play Series. Builds on 08 (analogue), 09 (digital), 10 (drums), 11 (keys), 12 (acoustic world) and 13 (effects and sounds) and does not repeat them.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I opened the source and read the passage |
| [snippet] | I only saw a search engine's extract or summary |
| [repo] | Read in our own code or notes |
| [calc] | My own arithmetic or a small model I ran. Method in section 8 |
| [memory] | Background knowledge, no source opened |
| [judgement] | My opinion |

Products are named so that we know what we are talking about. None of these names belongs in a plugin, preset, picture or tag. Working names below are ours and are **not checked against trademarks**.

**Access.** The session's network refused `www.native-instruments.com` and `synthanatomy.com`, and I stopped there. Everything about the products comes from search extracts, including the official contents list. Nothing here was installed, heard or measured on the real products.

**Checked on 28 December 2026** by a second reader: licences and papers at the source, patents and catalogue facts as search extracts only. Changes carry `CORRECTED:`; section 9.2 lists them.

---

## 1. Conclusions

1. **The newest edition is Komplete 26, announced on 5 May 2026**, the successor of Komplete 15. The number is now the year. Its official comparison page lists 19 synthesizers, 19 drum products and 28 Play Series instruments [snippet, K1 to K4].
2. **Most of the synthesizers are old, and that is our opening.** NI says it has no plans for Reaktor 7. The last synth it made itself in Reaktor dates from 2020. FM8 was last updated in 2022 [snippet, R1, R2, F1]. Users complain about the same things again and again: small blurry windows, high load, the need for Reaktor, and no touch per note. Our plugins are designed without any of the four, but none has been opened in Live yet [repo].
3. **Of the 19 synthesizers, three need no new code (Reaktor, The Mouth, Retro Machines), four are already planned in 08 and 09 (FM8, Blocks, Monark, Super 8), five are extensions (Massive, Massive X, Prism, Flesh, Rounds), and seven lead to five new instruments.** Section 3 has every product.
4. **What recurs across their products and is missing from all of ours is one shared feature: blending whole sounds, and dice that stay musical.** Eight products in this field have one or the other (4.1). Our shared code has neither a blend between stored sounds nor a dice [repo]. Built once, 70 plugins get it. This is the best value in the report.
5. **The largest single sound gap is growl** in Loom: a second reader, modulation at audio rate, a second filter and feedback (5.1). Massive built its name on this, and Loom has the tables but not the wiring [repo].
6. **The drums are covered by report 10.** One correction to it: let each drum have its own machine, not one machine for the kit (5.3).
7. **Sampled drummers and most of the Play Series are recordings of other people's work.** We refuse to imitate the recordings, and answer with kits made from our own instruments (section 6).
8. **Five new instruments are worth a brief**, in this order: Ballast (kick and bass as one), Splinter (additive bass and lead), Sinew (feedback you can lean on), Passage (long drawn journeys), Traverse (a sound as a road). Be ready to stop after three. Traverse overlaps with Mist most, and becomes a mode of Mist if time is short.
9. **A small test changed my view of Ballast.** With a short kick and an offbeat bass, clashing phases matter little (up to 1.3 dB). With a long kick, or a bass that starts with the kick, the low end jumps by up to 14 dB depending on luck. One shared low oscillator stays within 1 dB [calc]. So the plugin is for long, tuned kicks, which is where the trouble is.
10. **Another test sets the rule for Sinew.** A feedback loop with a tuned resonator holds its pitch far better than expected, but only while the resonator is exactly in tune. One per cent off can be enough to pull the note 15 cents and break it up [calc].

## 2. What to build, in order

Value is what working musicians gain, effort is for this code base, both 1 to 10 [judgement].

| # | Build | Kind | Answers | Value | Effort | Note |
|---|---|---|---|---|---|---|
| 1 | **Corners and dice** (4.1) | framework | Massive XL, FM8, Skanner, Rounds, Retro Machines, SuperStarSaw, Absynth, Polyplex | 9 | 4 | 70 plugins at once |
| 2 | **Loom: growl** (5.1) | extend | Massive, Massive X, Massive XL | 9 | 5 | Mend its known DC offset first |
| 3 | **Movement: steps per note, drawn lanes, two new listeners** (4.2) | framework | Rounds, Massive X performers, Flesh | 8 | 4 | |
| 4 | **Rudiment: a machine per drum**, separate outputs (10; 5.3) | extend | Battery, Maschine drum synths, Polyplex, TRK-01 | 9 | 6 | Mostly in report 10 |
| 5 | **Ballast** (7.1) | new plugin | TRK-01 | 8 | 5 | Try it first as a rack, see 7.1 |
| 6 | **Splinter** (7.2) | new plugin | Razor, Lazerbass | 8 | 6 | Shares Partials' sine bank |
| 7 | **Sinew** (7.3) | new plugin | Kontour, Spark, part of Prism | 8 | 6 | |
| 8 | **Kits by kind of sound** (section 6) | presets only | Play Series, Retro Machines, sampled kits | 7 | 3 | After 1, so that a kit can hold blends |
| 9 | **Data block** (4.3) | framework | needed by 10 and 11, and by Snapshot, Offcut, Relay | 8 | 5 | Prerequisite |
| 10 | **Passage** (7.4) | new plugin | Absynth | 9 | 8 | |
| 11 | **Traverse** (7.5) | new plugin | Form, Skanner, Flesh | 7 | 7 | Or a mode in Mist |
| - | Sextet, Vesper, Stoke, Pegboard, Reed, Anvil additions | see 08, 09, 12 | FM8, Super 8, Monark, Blocks, Steam Pipe, Prism | - | - | Only my additions are in section 5 |

**Order inside the code.** A choice list stores its position for the host, so new entries shift old automation. Finish 1 to 4 before the first public release. **Limit to respect:** above 64 parameters Live opens the device with none visible [repo, `Technical/crates/ct-core/src/def.rs`]. Rudiment is already planned to use all 64.

---

## 3. Every product

"08" and so on are our reports. V and E are value and effort of *our* action. "Does", "loved for", "complaints" and "technique" are all [snippet] unless noted; years without a link are [memory]. Links by letter in section 11.

### 3.1 The 19 synthesizers of Komplete 26

Razor, Flesh and Skanner XT come only with Ultimate and Collector's; the other 16 are in Standard too [snippet, K2, K3].

| Product | What it does | Loved for | Complaints | Technique | What we have, what is missing | Do | V | E |
|---|---|---|---|---|---|---|---|---|
| **Absynth 6** (Dec 2025) | Three channels of source plus two modules, drawn envelopes of up to 68 points, unusual space effects | Sounds that never stop changing and that nobody else makes | Steep, dated look, no new sound engines | Envelopes with loops and tempo sync on almost everything; pipe with moving pickups; cloud filter [A1 to A7] | Mist, Weather, Hollow and Compass each do a part. **Nothing we have can draw a long story for each note** | **Passage** (7.4) | 9 | 8 |
| **Massive X** (2019) and **Massive XL** (Oct 2026, not in the bundle) | Wavetable synth with ten reading modes, insert oscillators, drawn performers. XL adds a four-corner Morpher, Mutator, Randomizer, tables | Deep, "gorgeous" sound; XL is much easier to play | X: load, empty manual at launch. XL: no MPE, one filter, sound-from-audio only picks an existing table | 100+ tables, per-mode warps, modulation at audio rate [M4 to M12] | Loom: 8 tables, 6 warps. **No second reader, audio-rate modulation, second filter, feedback** | **Loom growl**, Corners | 9 | 5 |
| **Massive** (2007) | Three wavetable oscillators, a modulation oscillator, feedback, two filters | Easy to program; the growl of dubstep [memory] | Small old window | Position and "Intensity" with a low-pass-like, a formant and three bend readings [M1 to M3] | As above | Loom growl | 9 | 5 |
| **FM8** (2006) | Eight operators in a free matrix, imports old cartridges | The matrix; morph square; light on the processor; bass | Small dated window, steep, no real update for years | Phase modulation; noise and filter operators; arpeggiator [F1 to F4] | Sextet: six operators, fixed algorithms. Free routing already planned in 09 | Sextet per 09, plus 5.2 | 8 | 5 |
| **Reaktor 6** | Building kit for instruments and effects, 70+ examples | Nothing is out of reach; thousands of user patches | No sharp display, stagnation, worry after the sale | Primary, Core and Blocks levels [R1 to R4] | Not our job. Live has Max. Pegboard (08) is our small patchable one | refuse a copy | 2 | 10 |
| **Blocks Primes** (with Blocks Base) | 23 rack modules, 50+ ready racks | Quick to patch, good sound | Lives inside Reaktor | Front-panel patching between modules [R5, R6] | Pegboard brief in 08; Pleat covers West Coast | Pegboard | 7 | 8 |
| **Monark** (2013) | One-voice bass and lead of the classic American kind | "Arguably the best" of its kind; first choice for bass | Reaktor needed | Three oscillators, ladder, feedback, three states of wear [O1 to O3] | Nettle, Vesper partly. Brief **Stoke** in 08 | Stoke | 8 | 5 |
| **Super 8** (2020) | Eight-voice analogue-style poly | Quick, warm | Load; hard to see what modulates | Two oscillators with four waves each, FM, filter with drive [O4, O5] | Vesper: covered once the additions of 08 and 09 are in. Load 3 % [repo] | Vesper per 08, 09 | 6 | 4 |
| **Razor** (2011) | Additive synth that looks like a subtractive one | Precise, sharp, impossible filters; tails that bend with the note | Reaktor, unusual controls | Up to 320 partials; filters, dissonance and even reverb act on partials [Z1 to Z8] | Partials: 96 partials, soft tools, no hard edges, no sync, no tail | **Splinter** (7.2) | 8 | 6 |
| **Kontour** (2014) | Two sines modulating each other, into a tuned comb, with feedback | Answers to the finger; "like an untamed animal" | About 30 % load, Reaktor | Phase modulation, shaping, comb kept in tune, feedback [N1 to N5] | Hollow has the wild loop as one shared drone. Sympathy, Tether partly. **Nothing per note** | **Sinew** (7.3) | 8 | 6 |
| **Reaktor Spark** (2008) | Pulse and sine with internal feedback | Made to be played, very alive | Hard to tame | Feedback drives FM and sync of the pulse [N6, N7] | as Kontour | Sinew (pulse as second source) | 6 | 1 on top |
| **Reaktor Prism** (2010) | Exciter into a bank of resonances with effects and feedback | Natural metal and wood | Learning curve; stuck in plucks and bells; load | Modal bank, delay in the loop [N8 to N10] | Anvil: 32 resonances, striker, string, bow. **Missing: live input as exciter, loop** | Anvil (5.4) | 6 | 3 |
| **Skanner XT** (2012) | Two oscillators scan a recording, from scratching to singing | Drastic, dirty, digital | "Not an everyday synth"; own samples only with full Reaktor | Read position moved at audio rate; blend of eight stored states [N11 to N14] | Orbit scans surfaces, Mist grains. **No scan of a recording** | **Traverse** (7.5), Corners | 7 | 7 |
| **Form** (2016) | A recording becomes an oscillator | The path of the playhead can be drawn | Guesswork, about 12 % load, the second oscillator is an add-on | Analysis and playback along a drawn path [T1 to T4] | Mist: six own sources, no path | Traverse | 7 | 7 |
| **Flesh** (2015) | Listens to a loop and plays four synths from it | Keeps the rhythm of the source | Pulled in two directions, no deep editing | Followers of onset and brightness [T5 to T7] | Movement follows loudness only | Movement (4.2) | 7 | 2 |
| **Rounds** (2014) | Up to eight sounds per engine take turns, note by note | Every note is another sound | Takes work to learn | 8 blocks of 4 cells, advance by note, time or sequence [T8 to T11] | Steps advance by time only [repo]. Relay (09) moves inside one held note | Movement plus Corners | 8 | 2 |
| **TRK-01** (2018) | Kick and bass that make room for each other | Fast, fits together, locks per step | At launch no notes from a keyboard, no export of patterns; closed | Two sequencers; the kick ducks any bass control [T12 to T17] | Thud, Nettle, Pump as separate plugins | **Ballast** (7.1) | 8 | 5 |
| **The Mouth** (2010) | Any sound becomes a tune in key | Instant | Specific harmony is hard | Pitch detection, scale, synth and vocoder [T18, T19] | Chorale and Graft; Contour for tuning | a rack of the two | 5 | 1 |
| **Retro Machines Mk2** | 16 sampled vintage synths, eight variations with a slider | Quick | "A modelled synth would do better" | Samples, 3.9 GB [T20, T21] | Vesper, Hearth, Loom, Sextet, Stoke later | presets, Corners | 5 | 2 |

### 3.2 Reaktor's own factory instruments

More than 70, not separate products [R3, R4]. I could not see the full list. Grouped by what they do; the names in each group are those I saw mentioned.

| Group | Names seen | What we have | Do |
|---|---|---|---|
| Additive bass | Lazerbass | Partials | Splinter |
| Blown pipe and struck tube | Steam Pipe 2 | Reed, Tether, Sympathy | Reed gets a noise exciter with body in the loop (12); nothing new |
| Drones and weather | SubHarmonic, Space Drone, Metaphysical Function | Hollow, Thicket, Weather, Mist, Stillness | presets only |
| Subtractive and FM classics | 2-Osc, Carbon, Akkord, FM4, Oki Computer 2, Equinoxe Deluxe, Green Matrix, Gaugear | Vesper, Loom, Sextet, Pixel | presets only |
| Grooveboxes | GoBox, Newskool, SineBeats, Skrewell (a drone, filed here) | Satchel, Rudiment, Gridwork | presets only |
| Sample and grain players | Travelizer, GrainStates | Mist, Scatter | Traverse, grain part of 09 |
| Sequencers, effects | SQX, Spiral, SpaceMaster, WaveWeaver | our Max for Live sequencers, Clearing, Places | none |

### 3.3 Drums (19 in Ultimate and Collector's, 14 in Standard)

| Product | What it does | Loved for, complaints | What we have | Do | V | E |
|---|---|---|---|---|---|---|
| **Battery 4** | Cells of samples with their own effects, vintage-sampler playback, stretch | Speed, deep per-cell editing. No large update since 2013, no sequencer [D1 to D3] | Live's Drum Rack does the same job. Rudiment, Keepsake, Offcut (10) | refuse a copy; Rudiment per 10 | 8 | 6 |
| **Polyplex** | Eight slots of four sample layers with dice | Dice at three levels with limits, so results stay useful. No drag and drop [D4 to D6] | no dice anywhere | Dice in 4.1 | 9 | 2 |
| **Drumlab** | Sampled acoustic hit layered with an electronic one | Quick kits. Load [D7] | Rudiment has no layer | Anvil or Ember under Rudiment, as a rack | 4 | 1 |
| **Studio Drummer; Butch Vig; Abbey Road 50s, 60s, 70s, 80s, Modern, Vintage; Session Percussionist** (9) | Recorded drummers in recorded rooms, with thousands of patterns | Real playing, real rooms, pattern search [D8, D9] | Nothing, and rightly so | **refuse** the recordings. Patterns: our own MIDI clips | 3 | 9 |
| **24K, 40's Very Own, Discoteca, Empire Breaks, Karriem Riggins, Marco Polo, Rudiments** (7) | Kits and patterns made by known producers. Marco Polo: 336 sounds, 21 kits, 16 patterns each. Empire Breaks: 247 sounds, 30 kits, 480 patterns [D7, D10, D11] | A known taste, finished sound, patterns to drag out | Rudiment, Keepsake, Reel, Squeeze | **presets only**: kits by style plus our own MIDI patterns | 6 | 2 |

### 3.4 Play Series (28, the same in all three large tiers)

One engine: two sources A and B (recordings or tables), a blend, a 16-step sequencer, six to eight knobs, 100 to 150 presets [P1 to P4]. **Loved** for finished sounds in seconds. **Criticised** as "just another rompler" with heavy processing [P5]. Near identical technically, so grouped by kind of sound. Where I found no description, I say so.

| Kind of sound | Instruments | Our answer |
|---|---|---|
| Hip hop: dusty, warped, soulful | Homage, Stacks, Sway, Soul Sessions, 24K Keys, Cloud Supply, Deft Lines, Melted Vibes | Tine, Keepsake, Reel, Snapshot (09) |
| Pop and R&B keys | Ignition Keys, Luxa, Bouquet, Hypr (hyperpop), Roux (New Orleans bounce, brass and bass) | Tine, Hearth, Loom, Reed, Sextet |
| House and techno | Feel It, Nacht | Vesper, Drawbar, Nettle, Hollow |
| Vintage and modular synths | Analog Dreams, Modular Icons, Ethereal Earth (pads) | Vesper, Pleat (08), Mist, Weather |
| Voices, by name [judgement] | Glaze, Glaze 2, Halo Vox | Vowel, Choir table in Mist, Chorale |
| No description found | 40's Very Own Keys, Bazzazian Tapes, Discoteca Keys, Duets, Hybrid Keys, Lo-Fi Glow, Utopia | none planned |

**Do for all 28: presets only** (section 6), value 7, effort 3. What makes the Series pleasant is not the samples but the *form*: two sounds, one blend, few knobs. Corners gives our instruments that form.

### 3.5 Outside the bundle but in the field

| Product | Facts | Do |
|---|---|---|
| **Maschine software and its drum synths** | Not part of Komplete [X1]. One-voice engines, chosen per drum: about eight kicks, ten snares, four hats, toms, percussion [X2 to X4] | Rudiment, 5.3. The software itself: refuse, Live and Push do this |
| **Massive XL** (27 Oct 2026, $199) | See the first table. Came after Komplete 26 | Loom growl, Corners |
| **SuperStarSaw** (July 2026, $99) | Two banks of saws, four-corner morph, chord tools, glide per voice. No scaling of the window [X5, X6] | "Many saws" in Vesper (09), Corners |
| **Kontakt factory synths, expansions, effects such as The Finger** | Other reports | none here |

### 3.6 What the newest edition added or dropped (in this field)

- **Added:** Absynth 6 (Absynth had been discontinued), 24K Drums and Keys, Marco Polo Drums, Hypr, Halo Vox, Luxa, Roux and other Play Series [snippet, K1, K5, K6].
- **Dropped:** I found no synthesizer or drum product that left. One review says everything from 15 is included. A forum post says full Ozone was replaced by a smaller version [snippet, K7]. I did not see an official list of removals.
- **Counts disagree.** The page says 14 synthesizers for Standard and 17 for the larger tiers, and lists Absynth 6 and Massive X above that heading: 19. Another page says 18.
- **Ownership.** Preliminary insolvency in January 2026, sale to inMusic announced in May and completed by about September; iZotope went to Boris FX in July [snippet, K8 to K10].

---

## 4. Shared parts first

### 4.1 Corners and dice

**What it answers.** Massive XL: a pad whose four corners each hold eight knobs, a path that moves the point, and *Freeze*, which gives each new note its own position [snippet, M9, M10]. FM8 has a morph square, Skanner XT eight stored states, Rounds a blend between neighbouring sounds, Retro Machines a slider over eight variations, SuperStarSaw four corners, Absynth a Mutator, Polyplex dice with limits. Live's own racks store macro states but switch between them and do not blend [memory].

**What we have.** Movement can move sixteen targets from one source each [repo]. So a two-way blend of a few knobs is possible, but it is built route by route and nobody will do that.

| Part | Specification |
|---|---|
| Corners | Four complete settings of the same plugin. Fill from the current state or from any preset. Saved with the project and in presets |
| Blend | Bilinear, in each knob's own 0 to 1 scale, so frequencies move by ear. Lists and switches do not blend: they follow the nearest corner, with a margin of 10 % against flutter, or stay fixed ("hold", the default) |
| Moving the point | Mouse on the pad; Movement sources (LFO, steps, loop, pressure, slide, camera). Recorded moves work already |
| Automation | The blend is an offset on the audio side, as Movement is. It never writes to host parameters. Turning a knob while in the middle shifts all four corners by the same amount |
| Position as host parameters | X and Y only in plugins with 62 parameters or fewer, because of the limit of 64. Elsewhere reach it through Movement |
| **Per note** (step two) | At note start the voice keeps the position ("New note, new place": next corner, random, by key, by velocity). Needs voices to read their own copy of the knobs. Start with Vesper, Loom, Sextet, Partials |
| Dice | Each knob moves within the 10th to 90th percentile of **our own 30 presets of that plugin**, computed at build time; lists pick only entries those presets use. So the plugin has learned from us what is musical. Amount 0 to 100 %. Per group on or off. Macros first |
| Breed | Take each knob group from one of two parents chosen among the presets, then small dice |
| Safety | Eight steps back. Every roll plays a 300 ms test note in the background; silent or above -3 dBFS means roll again, at most five times |

**Targets.** A move from corner to corner in 50 ms makes no step larger than 2 times the steady tone. Blend at a corner equals that preset bit for bit. At least 95 of 100 rolls at 50 % pass the level test in each instrument. Extra load below 0.2 %. Agent bridge: read and set corners and point.

**Picture.** Four small versions of the plugin's own picture in the corners. The large picture in the middle is truly the blend, because our pictures are drawn from the settings. No product I saw does this [judgement].

**Rights.** Blending settings on a square is decades old [memory]; I searched no patent register.

### 4.2 Movement: three additions

| Add | Detail | Answers | Test |
|---|---|---|---|
| **Steps advance per note** | Choice: Clock, Note, Chord (notes within 30 ms count as one). Each voice keeps its step value until it ends | Rounds | Eight notes over eight steps give eight values in order; a held note never changes when the next is played |
| **Lanes** | Four drawn curves of 128 points, 1 to 16 bars, twelve patterns, switched by the lowest octave of keys if enabled | Massive X performers | Switch lands on the grid, no click. Users of XL dislike that its performers start only by launch or key [M12], so offer free run too |
| **Two listeners** | *Brightness* = level of the difference signal divided by level, scaled to Hz; *Onset* = rise of more than 6 dB in 10 ms over the last 100 ms, fires a pulse. Both on the input or sidechain | Flesh | A 1 kHz sine reads 1 kHz within 3 %; at least 9 of 10 hits found in our test drum loop |

Report 09 asks for a patent check before giving *each lane its own start, end and loop point*. Keep one length per pattern.

### 4.3 Data block

`PluginDef::save` keeps parameters and movement only [repo]. Passage, Traverse, Snapshot (09), Offcut (10) and Relay (09) need more. One shared part: named blobs in the state, three kinds only. The first is small and can come with Corners, which must be stored too.

- **Small lists:** a few numbers, for example a machine per pad in Rudiment.
- **Curves:** up to 16 per plugin, 64 points each, time, value, bend. Readable JSON, so that agents can write them.
- **Sound:** up to 30 s mono at 48 kHz, stored losslessly inside the project, so a set never loses it. About 2.9 MB at 16 bit before compression [calc].
- Loading and decoding never on the audio thread; swap by pointer at a block border, old sound fades over 10 ms.
- **Targets:** state survives save and load bit for bit; swapping during a chord makes no step above 2 times the steady tone; an unknown block from a newer version is kept, not deleted.

---

## 5. Extensions

### 5.1 Loom: growl (30 parameters now, 34 with report 09, 54 after)

**Why it matters.** The growl is a wavetable whose position and shape move *at audio rate*, then a vowel-like filter, then heavy levelling. Massive gives this with a modulation oscillator and feedback, Massive X with audio-rate phase inputs and insert oscillators [snippet, M1, M5]. Loom moves everything at control rate [repo]. Live's own Wavetable has two oscillators and two filters [memory], so "two of everything" is no advantage. Growl, feedback, touch and a picture are.

| Add | Parameters | Detail |
|---|---|---|
| **Second reader** | Table 2, Position 2, Level 2, Interval, Detune 2 (5) | Same table code. Default level 0, so presets keep their sound |
| **Pull** | Source (sine, reader 2, noise), Ratio, Amount, To (phase, position, ring) (4) | Phase, not frequency: in phase modulation an offset only shifts the phase, in frequency modulation it detunes [read, S1] |
| **Second warp** in series | Type, Amount (2) | Same list as now. Two different warps against each other make the "talking" |
| **Second filter** | Type, Offset, Resonance, Order (4) | Types: low, band, notch pair, tuned comb, vowel. Order: in series, side by side, one per reader |
| **Loop** | Amount, Tone (2) | Filter out back to reader 1's phase, through tanh and a DC block |
| **Press down** | Amount (1) | Three bands, lifting quiet and holding loud. Reuse the band code of Squeeze |
| **Second shape** | Attack, Decay (2) | Its amount goes to Pull |

**Touch.** Pressure: Pull amount and vowel together. Slide: position of both readers in opposite directions.

**Targets.** First mend the DC offset of Bend, Sync and Steps [repo, KNOWN_FAULTS]: below -60 dBFS. Pull at full, reader at A3, ratio 1: alias at most -60 dB; at half amount -80 dB. Turn oversampling on by need: choose the table level from the momentary slope of the phase. Pitch with the Loop at 70 %: within 5 cents. Load: eight voices, both readers, no unison, at most 15 % (today 9.6 % with defaults, 22 % with 56 warped readers).

**Picture.** The woven surface shows reader 2 as a second thread. Pull makes the thread vibrate; draw it slowed down, not as a blur.

**Kit "Growl"** (12 sounds): press to talk, half-time neuro, reese that opens, sub with teeth, vowel stab, metal scream, laser fall, broken radio, choir turned to stone, FM slap, slow monster, clean version of each for layering.

### 5.2 Sextet: two operator kinds on top of report 09

- **Noise operator:** noise held at a ratio of the note, 0 to 100 % between sine and noise. For breath and drums.
- **Filter operator:** one operator slot becomes a two-pole filter for whatever is routed into it. This is why FM8 basses feel finished inside the synth [memory for the X and Z operators].
- Corners covers its morph square. Cartridge import: only files the user brings, none shipped, because the rights in the old factory sounds are unclear.
- V 6, E 3 on top of the plan in 09.

### 5.3 Rudiment: correction to report 10

Report 10 plans one *Machine* choice for the whole kit. The Maschine drum synths choose a model **per drum**, and that is how people build kits: 808 kick, 909 hat [judgement]. Rudiment has no room for eight more parameters. So: keep one choice, *Machine* = Drawn, Ring, Spark, Chip, **Own mix**. For Own mix the pad menu stores a machine per pad in the project state (4.3, small lists). Add dice per pad (4.1) and separate outputs (10). V 9, E 1 on top of report 10.

### 5.4 Small ones

| Plugin | Add | For | V | E |
|---|---|---|---|---|
| Anvil | Exciter that lasts (noise with its own fall, or the sidechain), and a loop: bank to delay of 1 to 50 ms back to bank, limited by tanh | Prism | 6 | 3 |
| Mist | *Path*: the reading place follows a drawn lane from 4.2 | Form, as a cheap first version of Traverse | 6 | 2 |
| Vesper | nothing beyond 08 and 09 | Super 8, SuperStarSaw | - | - |

---

## 6. Kits instead of sampled instruments

Eight kits of 12, all from our own instruments and effects, named by sound and use. Each holds four corners.

| Kit | Parts |
|---|---|
| Warped keys | Tine, Hearth into Reel and Keepsake |
| Hazy plucks and pads | Loom, Compass, Mist into Clearing |
| Sliding low end | Thud, Ballast, Nettle |
| Bright broken pop | Pixel, Sextet, Vowel, Chorale |
| Eighties dance floor | Vesper, Rudiment Spark, Sway |
| Late-night house | Drawbar, Sextet, Tine, Rudiment |
| Hard room | Nettle, Hollow, Anvil, Loom growl, Rudiment |
| Dusty breaks | Rudiment Chip, Offcut, Keepsake, Squeeze, plus 32 of our own MIDI patterns |

Name the sound, never a person, a label or a studio.

---

## 7. Five briefs

All follow the house rules: eight voices at most 15 % load unless stated, one note at velocity 0.8 peaks at -18 to -9 dBFS, four hard pressed notes stay below 0 dBFS, alias target -80 dB, first eight parameters are the macros, standard Touch group, Movement included. Loads are estimates until built.

### 7.1 Ballast: kick and bass that share one low end

**Why.** TRK-01 is loved because the two parts fit. Reviews say you cannot play it from a keyboard; one post mentions a later update that may have changed this [snippet, T12 to T17]. Two separate instruments fight whenever a long kick and a bass note overlap: my model gave between -8.4 and +5.4 dB depending on the starting phase, and -0.5 to +0.9 dB with one shared oscillator [calc, 8.1].

**Why not a rack of Thud and Nettle?** For short kicks a rack is fine, and we should ship one as a kit first. A rack cannot share an oscillator, cannot level the bass notes by ear, and shows two pictures. If the kit already satisfies everyone, stop here.

**Signal path**

```
lower keys (C1-B1) --> KICK: pitch fall, length, click, body
upper keys (C2 up) --> BASS: one voice, glide, last note wins
                              |
SUB (one sine, phase never jumps):
  level  e = (ek^6 + eb^6)^(1/6)            smooth maximum of both
  owner  w = eb^6/(ek^6+eb^6), smoothed 12 ms
  pitch  f = (1-w)*fk(t) + w*fb
TOPS:   kick click and body  +  bass partials 2 and up, locked to the SUB's phase
        bass source: folded sine | saw and filter | two-operator FM
STEP ASIDE: the kick's level envelope lowers any of: bass tops level, cutoff, dirt
DIRT:   tanh with antiderivative, on the sum ("together") or per part ("apart")
OUT:    one stereo pair; kick and bass apart when the framework has separate outputs
```

- **Kick over a held bass.** The sub must not jump. Absorb the phase error in the pitch fall: a fall from 280 to 50 Hz with an 18 ms time constant runs through 4.1 extra cycles, so a change of at most 12 % in the starting height corrects half a cycle [calc]. The knock then stays the same from hit to hit.
- **Levelling by ear.** An 808-type kick moved a fourth down, from 49.5 to 37 Hz, loses 11.8 dB as a bare tone but 4.5 dB with its overtones [read, S2]. CORRECTED (omission): both are calculations, not listening results. They add the median response of 36 near-field speakers (6.3 dB) to the ear's curve at 60 phon (5.5 dB); the second uses the five partials of one overdriven sample. On large speakers or headphones the loss is smaller, so test on both. So do not only raise the level: below 55 Hz lift partials 2 to 4 (*Speak*), and add at most 3 dB of level.
- Reuse the kick of Thud and the filter of Nettle.

**Targets**

| What | Target |
|---|---|
| Level below 110 Hz during the handover, 16 starting phases, kick of 1.2 s | within 1.5 dB of the louder part |
| Kick knock (first 30 ms) over 16 phases of a held bass | spread below 1 dB |
| Bass in tune after the handover | within 2 cents in 40 ms |
| Weighted loudness of notes E1 to E2 with Speak at 100 % | within 3 dB |
| Largest step at any handover | 2 times the steady tone |
| Load | 3 % |

**Macros:** Weight (sub against tops), Fall, Length, Tone, Dirt, Step aside, Speak (small speakers), Glide.

**Pressure.** On a kick key: rolls on the grid, as in Thud. On a bass key: opens tone and dirt while the sub stays where it is, so growling never thins the floor. **Slide.** Kick: click from felt to wood. Bass: fold.

**Picture.** One ribbon over the last bar. Thickness is the real low level, height is pitch, colour says who owns the low end. Where the bass steps aside you see the ribbon change colour without getting thinner. If it does get thinner, you have found your problem. Drag the border to move the handover.

**About 38 parameters.** Without a computer: a Max for Live version, since standalone Push runs no VST [R1 of report 13].

**Rights.** No samples. Combining and ducking are common techniques.

### 7.2 Splinter: a hard synth made only of sine waves

**Why.** Razor is loved for edges no filter has, controlled dissonance and tails that follow a bend. It needs Reaktor. **Why not Partials?** Partials is soft (drawn colours, blur, bells), will reach about 62 parameters with report 09, and has 96 partials. Splinter shares its sine bank but is a bass and lead instrument with cuts, sync and tails.

**Signal path, per note, every 32 samples**

```
SOURCE A, B: amplitude and phase per partial n = 1..N, N = min(256, 16 kHz / f0)
   saw | pulse | sync | stretched | clusters | noise bands
   sync: c'[n] = sum_k c[k] * sinc(n - k*P),  P = follower/leader   (after a shift of half a period)
 -> SPLINTER: f[n] = n*f0 * stretch; or every m-th partial moves by d cents; or pull to a fixed grid
 -> CUT A -> CUT B: gain per partial. Low, high, band, notch, teeth, vowel. Slope 6 dB/octave to a wall
      BITE: resonance that catches the nearest partial, hands over between two within 8 ms
 -> HOLD: level per third-octave band, lifts quiet partials
 -> WIDTH: partials dealt left and right; slow beating per partial. Partials below 120 Hz stay in the middle
 -> TAIL: after release each partial falls with its own time (low, high); echo = the partial's earlier
      levels from a ring buffer, played at the note's PRESENT pitch
 -> sine bank
```

- **Sync without alias.** The formula from Roth and others (2026) [read, S3]. I checked it against a direct analysis: error -147 to -159 dB for 128 source partials at ratios 1.3 to 4.8 [calc, 8.2]. Because sinc(n - kP) = +-sin(pi k P) / (pi (n - kP)), one sine per k is enough. 128 by 128 is 16,000 multiply-adds; update when the ratio changes, at most 375 times a second per voice, in turns. The authors warn that ratios below 1 are poor, so allow 1 to 8. CORRECTED (omission): they also warn that a fast-moving ratio can produce artefacts at each recalculation, and name 172 to 370 updates a second as a rate where that may be heard [read, S3]. Our 375 is no better. So never switch amplitudes: glide each partial from the old value to the new one, and test with a sweep. Their example code is on GitHub; I saw no licence and did not open it.
- **Low notes make stairs.** Partials 2 and 3 are 702 cents apart, 8 and 9 204 cents, 32 and 33 53 cents [calc]. A wall swept through a low note is heard as single overtones stepping. That is a feature; offer *Smooth* as well, which widens the slope to at least one partial.
- **Voices.** Partials uses 7.6 % for up to 960 partials [repo]. Scaled, 1,400 live partials cost about 11 % [calc], more if that test did not use all 960. Measure this first. Share a budget of 1,400: a 55 Hz note takes 256, a 440 Hz note 36. When it runs out, drop the quietest *tail* partials first.
- **Crest:** starting phases from aligned (sharp, high peaks) to spread (softer, lower peaks). It gains headroom without a limiter.

**Targets**

| What | Target |
|---|---|
| Loudest sound between partials, C5 and up | -110 dB |
| First partial beyond a wall | -100 dB |
| Peak of Bite while Cut sweeps through 40 partials | constant within 1.5 dB |
| Synced spectrum against a direct calculation | within 0.1 dB for partials above -60 dB |
| Tail bent by 12 semitones | every partial within 2 cents of the note |
| Tail time, low and high | within 5 % |
| Load with 1,400 partials | 12 % |

**Macros:** Cut, Edge (slope), Bite, Rip (sync), Splinter (dissonance), Hold, Width, Tail.

**Pressure:** Rip and Cut B open together ("Tear"). Other choices: Splinter, Hold, Vibrato. **Slide:** where the notch or vowel sits. Lifting the finger slowly holds the tail longer than lifting it fast (release velocity).

**Picture.** A plank seen from the side, one standing splinter per partial, height is its level. Cut is a blade you drag. Bite shows which splinter it has caught. Dissonance leans them over. In the tail they fall one by one at their true speed.

**About 52 parameters. Rights:** formula from an openly licensed paper (CC BY 4.0), to be credited. No patents searched. Make our own source types and do not copy Razor's list or names.

### 7.3 Sinew: feedback you can lean on

**Why.** Kontour, Spark and their hardware successor share one idea: a small loop that is musical *because* it fights back. Players ask for touch per note, which the hardware lacks, and complain of 30 % load [snippet, N1 to N5]. **Why not an extension?** Hollow shares one loop among all notes, Sextet has no resonator, Sympathy and Tether are strings.

**Signal path, per note, at twice the sample rate**

```
A = sin( pA + Ia*(A1+A2)/2 + Ib*B1 + 3.0*K*F1 )      A1, A2: one and two samples ago
B = sin( pB + Ia'*A1       + 1.5*K*F1 )              B may be a pulse, with sync from F
 -> SHAPER: fold and lean (asymmetry)
 -> COMB: delay T, inside the loop: damping, two allpass stages for stiffness, tanh
      T = 1/(f0*interval) minus the delay of damping and allpass at f0
 -> FILTER: state variable, band to low, follows the note
 -> F = tanh( DCblock( comb and filter mix ) ),  F1 = F one sample ago
 -> LEASH: measures how well the output repeats after one period, and lowers K when it does not
```

- **Use phase modulation.** In a loop, an offset in frequency modulation detunes; in phase modulation it does not [read, S1].
- **Where pitch breaks** [calc, 8.3; one note, 220 Hz]. "Likeness" compares the sound with itself four periods later; 1 is a perfect note.

| Resonator | Modulation | K = 0.5 | K = 1 | K = 2 |
|---|---|---|---|---|
| in tune | gentle (0.6 and 0.4 rad) | 1.000 | 0.999 | 0.952 |
| in tune | strong (1.2 and 0.8 rad) | 1.000 | 0.960 | 0.688 |
| 1 % sharp (17 cents) | gentle | 0.619, pitch +15 cents | 0.342 | 0.620 |
| an octave low | strong | 1.000, octave below appears | 0.999 | 0.688 |

- With strong modulation the same 1 % did no harm at K = 0.5 (1.000) and some at K = 1 (0.897). The danger is a quiet tone with an active loop.
- So keep the comb within 2 cents. Knob law for *Strain*: 0 to 70 % covers K = 0 to 0.7, the last 30 % goes to 2. Scale K down as modulation rises.
- **Octave drop:** resonator an octave low plus strong modulation gives a true octave below. Offer *Interval* as list: unison, octave down, fifth, two free.
- **The Leash is our own idea.** Likeness from the sum of products one period apart, smoothed over 50 ms, sets the largest K. Leash at 100 % should keep likeness above 0.98; at 0 the loop runs free. The idea is untested.

**Targets**

| What | Target |
|---|---|
| Pitch, C2 to C7, Strain 70 %, Leash 100 % | within 5 cents |
| Likeness, same condition | above 0.98 |
| Level from Strain 0 to 100 % | within 4 dB (model: 3.9 dB) |
| Never runs away: 10,000 random settings, 5 s each | below 0 dBFS, no invalid numbers |
| Pressing one note of a chord | other notes unchanged |
| Alias, Strain 0 / 70 % | -80 / -60 dB |
| Load, eight voices | 10 % |

**Macros:** Strike (exciter and level of attack), Twist (modulation), Fold, Ring (comb time), Interval, Colour, Strain, Leash.

**Pressure:** Strain. A light touch is a mallet, leaning in is a bow, full weight tears. **Slide:** Colour, with the comb's damping. Release: Ring decides whether the note stops or hangs.

**Picture.** Two strands twisted into a tendon between two points. Twist follows the modulation, tightness follows Strain. Frayed fibres show 1 minus the likeness the Leash really measures. When the drawing frays, the pitch frays.

**About 44 parameters. Rights:** the feedback-FM patent that the paper cites (US 4,249,447; Nippon Gakki, first filed in June 1978, granted 10 February 1981 [snippet, N1]) has expired by age [read for the number, S1; calc]. CORRECTED: said "of 1979". The hardware successor's code is GPL [memory]: **not opened, do not open it**.

### 7.4 Passage: every note is a journey

**Why.** Absynth came back because nobody replaced it. People love that a held note keeps telling something new; they dislike the learning curve and the look, and miss new engines [snippet, A1 to A7]. We have parts of the sound and nothing of the story. **Needs the data block (4.3).** It is the largest job here.

**Signal path, per note**

```
three LANES, each:
   SOURCE: two waves | FM pair | noise | grain of a bank sound | own recording | live input
     -> MODULE 1 -> MODULE 2: filter (4 kinds) | comb | folder | shift/ring | grain cloud
     -> level, place
SPACE (shared): pipe with two moving pickups | taps | cloud
STORY: position s, not time. Each lane has four curves over s: level, colour, bend, module depth
   ds/dt = Pace. Up to 32 points per curve, bend per piece, points can lie on beats
   LOOPS: a region repeats while held. Each round moves its points by up to +-Stray (seeded per note)
```

- **Why position, not time.** Then pressure can push a note onward, a slow lift can walk it home, and tempo only changes Pace. Absynth's envelopes run in time [snippet].
- Loop seam: the first and last value of a loop are the same point, so there is no jump. Stray is zero at the seam.
- **The pipe:** a delay of up to 50 ms with reflections at both ends, two reading places moved by curves. Reading places move at most 0.02 samples per sample, or pitch wobbles by more than 34 cents [calc].
- Agents and beginners do not draw points. Offer twelve stories (Swell and settle, Three rooms, Tide, Late bloom...) and one macro that stretches them.

**Targets**

| What | Target |
|---|---|
| Two loop rounds with Stray 0 / 50 % | identical / clearly different spectrum, no step above 2 times steady |
| Point placed at 2 beats | within 1 ms at 60 to 180 BPM |
| Same project rendered twice | bit identical (seeded) |
| Eight notes, three lanes, two modules each | 15 % |
| Editing a curve while a chord sounds | no click |
| A new user makes a sound that changes for 30 s | under 2 minutes, five people tested |

**Macros:** Pace, Linger (how strongly loops hold a note), Stray, Colour, Depth, Balance (which lane leads), Bend, Space.

**Pressure:** onward. Pressing leaves the loop and walks into the next region, as far as you press; let go and it settles in the nearest loop. **Slide:** balance between lanes. Velocity: how far into the story the note begins.

**Picture.** Three paths across a landscape. Every held note is a walker with a light. Loops are ponds they circle. Press, and the walker takes the way out. Drag the path itself; it *is* the envelope.

**About 60 parameters plus 12 curves.** Build in two steps: first two lanes and the twelve stories without drawing, then curves. Stop after step one if it does not move people.

**Rights.** Multi-point envelopes with loops are old [memory]. Do not copy names, layout or presets. The caution on independently looping *wave-sequence* lanes (09) may touch this: one shared loop for all curves of a lane, and a patent check before release.

### 7.5 Traverse: a sound as a road

**Why.** Form and Skanner share one thought: what matters is not the recording but how you travel over it. **Overlap:** Live has Granulator III with live capture and MPE [snippet, X7], and Mist covers clouds. What neither has is one continuous knob from a hand scratching to an oscillator. **First step:** the Path addition to Mist (5.4). Build Traverse only if people use it.

**Signal path**

```
ROAD: up to 30 s: our own bank sounds (ct-bank, 09) | user's file | captured sidechain. Data block 4.3
WHEEL position p(t) = Place + drawn path + Reach/2 * sin(2 pi * Rate * t)
   Rate 0.05 Hz ... 20 Hz: gesture.  Locked to the note above that: the scan becomes the pitch
   KEEP: 0 % pitch follows wheel speed (tape); 100 % pitch comes from the key (two crossed grains)
LANDMARKS: found onsets; the wheel slows near them (Pull)
 -> CARRIER: up to 24 sines that follow the strongest partials at p -> filter -> SPACE
```

- **Speed decides the alias.** The largest reading speed is pi x frequency x reach. Scanning 10 ms at 110 Hz reads at 3.5 times normal speed, 80 ms at 28 times [calc]. So store the sound at six levels, each an octave lower, and choose by momentary speed. A direct read would fold badly.
- Pitch is exact in scan mode, because the scan itself is the period.

**Targets**

| What | Target |
|---|---|
| Scan mode pitch, C1 to C6 | within 1 cent |
| Alias, 440 Hz scan over 20 ms (28 times) of a band-limited test sound | -60 dB |
| Sweep of Rate from 1 Hz to 220 Hz | no level jump over 3 dB, no click |
| Keep at 100 %: pitch while the wheel stands still | within 3 cents |
| Load, eight voices | 12 % |

**Macros:** Place, Reach, Rate, Keep, Pull, Carrier, Colour, Space.

**Pressure:** Reach, so leaning in widens the stretch of sound you hear. **Slide:** Place, your finger is the wheel.

**Picture.** The recording as a road seen from the side, hills are loud. One wheel per note leaves a track where it has been. At audio rate the wheel becomes a bright band as wide as Reach.

**Rights.** The user's own recordings stay in the user's project. We ship only sounds we compute.

---

## 8. Tests I ran [calc]

Small Python models, not our Rust code and not the products. Scripts sit in the session's scratch folder only; the method is here so that anyone can repeat them.

**8.1 Kick and bass.** Kick: sine from 280 to 50 Hz with 18 ms time constant, falling 60 dB in 0.4 or 1.2 s. Bass: five saw partials at 0.8 of the kick's level, 50 or 66.7 Hz, 16 starting phases. Level below 110 Hz in 40 ms windows against the louder part alone.

| Kick, bass starts after | Two oscillators, worst to best | Swing by phase | One oscillator |
|---|---|---|---|
| 0.4 s, with the kick | -5.0 to +3.5 dB | up to 8.4 dB | -0.5 to +0.2 dB |
| 0.4 s, after 121 ms | -0.7 to +0.6 dB | 1.3 dB | -0.5 to +0.4 dB |
| 0.4 s, after 242 ms | -0.1 to +0.1 dB | 0.2 dB | -0.5 to +0.3 dB |
| 1.2 s, with the kick | -8.4 to +5.4 dB | up to 13.8 dB | -0.5 to +0.9 dB |
| 1.2 s, after 121 ms | -4.9 to +3.3 dB | up to 8.2 dB | -0.5 to +0.4 dB |
| 1.2 s, after 242 ms | -2.2 to +1.8 dB | up to 4.0 dB | -0.5 to +0.3 dB |

An earlier version that simply faded the kick out while the bass faded in left a dip of about 3 dB, and ordinary ducking made the dip deeper, up to 12 dB. A shared *level* matters as much as a shared phase.

**8.2 Sync.** Saw with 64, 128 and 256 partials, ratios 1.3, 2.37 and 4.8. Formula against a dense numerical analysis: error -138 to -168 dB.

**8.3 Feedback.** The loop of 7.3 at 96 kHz with comb loop gain 0.97, 0.36 s, second half analysed. At 55 and 880 Hz with loop gain 0.9 and gentle modulation the likeness stayed above 0.99 up to K = 1. Not tested: chords, moving knobs, other filters, stiffness.

## 9. Rights

- **Names.** Do not use any product or company name, nor a joke on one. Check Ballast, Splinter, Sinew, Passage, Traverse in a trademark register before release.
- **Content.** No wavetables, samples, presets, patterns or cartridge sounds from any product. Our tables stay computed.
- **Software.** Protected products are not opened, decompiled or probed. A third-party project that reads FM8's compiled code turned up in the search; I did not open it and nobody should.
- **Code licences.** Most free synths near this field (Vital, Surge XT) are GPL [snippet, X8]. Not opened. Mutable Instruments' MIT code is already our reference [repo].
- **Patents.** No register opened. Known caution: wave-sequence lanes (09); a second search found no number for them. Expired by age: feedback FM.
- CORRECTED (omission): **Native Instruments holds patents of its own** [snippet, N2]. US 10,430,069 is about touching a marked region in a picture of a sound so that it plays from that marker. US 9,336,762 and 9,552,801 are about touch-sensitive hardware instruments. I saw fragments of claims only, and the dates disagree between sources. Until somebody has read the first one, let a touch in Traverse, Snapshot, Offcut and Attic play from the place under the finger, not from a stored marker that the touch selects.
- **Open point:** the sale of NI changes who owns these names, not that they are owned. Since July 2026 there are three owners: inMusic (Native Instruments, closed 30 June), Boris FX (iZotope, announced 2 July), and the founder's own company (Brainworx and Plugin Alliance, 15 July) [snippet, N3].

### 9.1 Names and rights

For reports 18 to 22 and everything built from them. Report 15 has no section of this name; this one follows its rules (2.4 on product words in presets, 4.2 on wording, 4.8 on names and licences). **This is not legal advice.** It is a careful habit, and it does not replace a trademark search or a lawyer.

**What we may write**

| Where | Allowed | Example |
|---|---|---|
| Documentation, never in the product | A product's name, once, in plain type, to say what ours is comparable to, together with "independent of" | "Loom is a wavetable synthesizer, comparable in kind to Massive. Common Tone is independent of Native Instruments." |
| Anywhere | The common word for a kind of sound or method | wavetable, phase modulation, ladder filter, tonewheel organ, drawbar, spring, gated, de-esser |
| Anywhere | Our own measurements, with the method | "Side bands within 0.05 dB of theory" |
| Anywhere | A fact measured from one instrument, credited | "Decay follows one electric piano we measured" |
| Credits | Exactly what the author asks for: name, licence, link, changes made | "Salamander Grand Piano, CC BY 3.0, shortened and levelled" |

**What must never appear**

- **In names, tags, search words, file names, pictures, code, commit titles, repository titles or topics:** a product, company, artist, studio or model name, a joke on one, or a number that stands for one. "808" in presets goes; whether it stays as a hidden search word is the owner's decision (15, section 2.4).
- **Claims we cannot prove:** "sounds like", "the same as", "clone", "replacement for", "better than" next to a product name without a listening test behind it. Also "authentic", "official", "compatible with" unless tested.
- **People:** no artist names and no "in the style of" a player, producer or singer.
- **Their work in any form:** samples, presets, wavetables, impulse responses, trained models, patterns, text, artwork, panel layout or colours that mark one maker. Known marks from earlier reports: drum buttons running red, orange, yellow, white and hexagonal pads (10); coloured lever panels (08); a green panel with a red window and a twelve-position dial (13). Also no preset built from a narrow low cluster that spreads into a wide held major chord: that cinema sound is a registered sound mark (13).
- **Anything learned by opening a protected product.** Also no code under GPL, AGPL, noncommercial or no licence, not even to look.
- **A page that looks like theirs.** Searches for these products lead to GitHub pages posing as their installers (20, section 6.3). Our repository and installer say "Common Tone" first and carry no product name in title, description or topics.

**To check before a release**

| Names | Why |
|---|---|
| **Sway**, **Rudiment**, **Vesper** (exist today) | A Play Series title is also Sway; a drum title of the same maker is Rudiments; a choir plugin is called Vesper [snippet]. Same trade, so look here first |
| Corners, Ballast, Splinter, Sinew, Passage, Traverse, Attic, Accomplice, Backroom, Throng, Landfall, Handful, Whittle, Understudy, Posy, Cloister, Walkthrough, Hedge, Mend, Booth, Shares | Working names. **None was looked up in a register.** Search the EU and US registers in class 9 (software) and class 15 (instruments), and the plugin shops |

**Marks we do name** in documentation belong in the "Names" section of `NOTICE.md`. Before the first page that names them goes public, add Native Instruments, Komplete, Kontakt, Massive, Reaktor, Maschine, iZotope, Ozone, RX, Neutron and Nectar there, each with its owner on that day. Owners changed in 2026.

### 9.2 What the check changed

| Where | Before | Now |
|---|---|---|
| 7.1 (levelling) | 11.8 and 4.5 dB given as if heard | Calculated for median near-field speakers at 60 phon |
| 7.2 (sync) | 375 updates a second, no caution | Glide amplitudes; the paper warns about this rate |
| 7.3 | Patent "of 1979" | First filed 1978, granted 1981 |
| 9 | No patents of the maker named | Three found, one of them near our touch gestures |
| Held up | Komplete 26 of 5 May 2026; Massive XL of 27 October 2026 at $199 (introductory $99 to 31 December) [snippet]; the sync formula and its limit [read]; phase against frequency modulation. **Not confirmed again:** the counts 19, 19 and 28 | |

## 10. What I could not find out

- **The official pages themselves.** I saw the contents list only as search extracts of NI's comparison pages. Read K2 to K4 in a browser before quoting the counts.
- **An official list of what left the bundle** since Komplete 15.
- **The complete Reaktor 6 factory library.** I saw about 25 names of "more than 70".
- **Descriptions** of seven Play Series instruments (3.4), of 40's Very Own Drums and of Rudiments.
- **Whether TRK-01 today accepts notes.** Reviews from 2018 say no; one forum post speaks of an update.
- **Exact inner workings.** Razor's, Kontour's and Absynth's methods come from reviews and developer statements, not from papers.
- **Load comparisons.** User reports (Kontour 30 %, Massive X 17 %, Form 12 %) come from unknown machines and cannot be set against our numbers.
- **How any of this sounds next to ours.** Nobody has listened to our plugins yet. The most useful next step for this field is an hour with Loom, Partials, Rudiment and the free players of the originals side by side, by ear.
- **Hosts to allow** if someone continues: www.native-instruments.com, docs.native-instruments.com, community.native-instruments.com, soundonsound.com, musicradar.com, ra.co, kvraudio.com, cdm.link, synthanatomy.com, musictech.com.

## 11. Sources

Papers were opened [read]; everything else was seen as an extract [snippet].

**Read**
- S1 Lazzarini and Timoney, Higher-Order FM Synthesis: https://www.alphaxiv.org/abs/2305.07909
- S2 Deruty, Harmonic and Transposition Constraints Arising from the Use of the Roland TR-808 Bass Drum (ISMIR 2024): https://www.alphaxiv.org/abs/2502.07524
- S3 Roth and others, Alias-Free Oscillator Synchronization via Additive Synthesis (DAFx26, CC BY 4.0): https://www.alphaxiv.org/abs/2608.27648

**Added by the check, all [snippet]**
- N1 https://patents.google.com/patent/US4249447A/en
- N2 https://patents.justia.com/assignee/native-instruments-gmbh , https://patents.google.com/patent/US9552801
- N3 https://borisfx.com/press/boris-fx-acquires-izotope-the-award-winning-leader-in-intelligent-audio-technology/ , https://bedroomproducersblog.com/2026/07/17/dirk-ulrich-plugin-alliance , https://cdm.link/ni-after-ni-which-brand-is-where-and-who-owns-whom/

**Edition and company**
- K1 https://blog.native-instruments.com/komplete-26/ and https://bedroomproducersblog.com/2026/05/05/native-instruments-komplete-26/ and https://www.soundonsound.com/news/native-instruments-release-komplete-26
- K2 https://www.native-instruments.com/en/products/komplete/bundles/komplete-26-standard/compare/
- K3 https://www.native-instruments.com/en/products/komplete/bundles/komplete-26-ultimate/compare/
- K4 https://native-instruments.com/en/products/komplete/bundles/komplete-26-collectors-edition/included-products
- K5 https://www.kvraudio.com/marketplace/komplete-26-collectors-edition-by-native-instruments
- K6 https://mixdownmag.com.au/news/native-instruments-drops-komplete-26-with-new-instruments-effects-and-the-return-of-absynth/
- K7 https://community.native-instruments.com/discussion/51719/komplete-collectors-edition-15-to-26-worth-it-whats-new
- K8 https://www.mixonline.com/business/inmusic-acquires-native-instruments-izotope-plugin-alliance-brainworx
- K9 https://bedroomproducersblog.com/2026/07/03/izotope-boris-fx/
- K10 https://www.lukaswojcik.com/blog/en/music-production/what-happened-to-native-instruments-2026-insolvency-inmusic-brand-split/

**Absynth**
- A1 https://docs.native-instruments.com/ni-tech-manuals/absynth-6-user-guide/en/patch-page
- A2 https://www.soundonsound.com/reviews/native-instruments-absynth-6
- A3 https://synthandsoftware.com/2026/04/native-instruments-absynth-6-the-synth-and-software-review/
- A4 https://musictech.com/reviews/plug-ins/native-instruments-absynth-6-review/
- A5 https://rekkerd.org/review-absynth-6-by-native-instruments/
- A6 https://weraveyou.com/2026/01/absynth-6-review-is-native-instruments-classic-synth-still-worth-using/
- A7 https://forum.ableton.com/viewtopic.php?t=130705

**Massive, Massive X, Massive XL**
- M1 https://docs.native-instruments.com/online-guides/massive-manual/en/oscillator-section
- M2 https://www.emusician.com/gear/native-instruments-massive-11-macwin
- M3 https://www.kvraudio.com/forum/viewtopic.php?t=552331
- M4 https://docs.native-instruments.com/online-guides/massive-x-manual/en/wavetable-oscillators
- M5 https://native-instruments.com/ni-tech-manuals/massive-x-manual/en/modulation
- M6 https://native-instruments.com/ni-tech-manuals/massive-x-manual/en/performers
- M7 https://www.soundonsound.com/reviews/native-instruments-massive-x?page=2 and https://www.kvraudio.com/product/massive-x-by-native-instruments/reviews
- M8 https://www.synthtopia.com/content/2026/10/27/native-instruments-announces-successor-to-massive-x-massive-xl/
- M9 https://cdm.link/massive-xl-first-impressions/
- M10 https://sleepfreaks-dtm.com/en/dtm-materials/massive-xl-review/
- M11 https://musictech.com/reviews/plug-ins/native-instruments-massive-xl/
- M12 https://www.kvraudio.com/forum/viewtopic.php?p=9320648 and https://www.kvraudio.com/product/massive-xl-by-native-instruments/reviews

**FM8**
- F1 https://blog.dubspot.com/plugins/fm8
- F2 https://www.kvraudio.com/product/fm8-by-native-instruments/reviews
- F3 https://vibesdj.io/learn/gear/fm8
- F4 https://en.audiofanzine.com/virtual-fm-synth/native-instruments/fm-series-fm8/user_reviews/

**Reaktor, Blocks, factory library**
- R1 https://synthanatomy.com/2026/08/is-native-instruments-reaktor-7-with-vst-export-in-the-pipeline.html
- R2 https://www.gearnews.com/reaktor-7-native-instruments-synths/ and https://gearspace.com/board/music-computers/1424852-your-reaktor-7-feature-wishlist.html
- R3 https://www.native-instruments.com/fileadmin/ni_media/downloads/manuals/REAKTOR_Factory_Library_Manual_English_2015_11.pdf
- R4 https://lordreverb.com/plugins/reaktor-ensembles-guide/ and https://llllllll.co/t/looking-for-non-subtractive-reaktor-ensembles-and-esoteric-sequencers/15001
- R5 https://www.native-instruments.com/en/products/komplete/synths/blocks-primes/
- R6 https://musictech.com/news/gear/native-instruments-reaktor-6-update-brings-about-front-panel-patching-and-more/

**Monark, Super 8**
- O1 https://www.musicradar.com/reviews/tech/native-instruments-monark-574536
- O2 https://www.soundonsound.com/reviews/native-instruments-monark
- O3 https://www.kvraudio.com/forum/viewtopic.php?p=5316023
- O4 https://www.musicradar.com/reviews/native-instruments-super-8
- O5 https://musictech.com/reviews/software-instruments/native-instruments-super-8/

**Razor**
- Z1 https://www.musicradar.com/reviews/tech/native-instruments-razor-442988
- Z2 https://www.kvraudio.com/product/razor-by-native-instruments
- Z3 https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/678565-razor-additive-synth.html
- Z4 https://ra.co/reviews/9141
- Z5 https://bedroomproducersblog.com/2011/06/24/bpb-review-native-instruments-razor/
- Z6 https://thequietus.com/interviews/errorsmith-interview/
- Z7 https://www.factmag.com/2017/10/22/errorsmith-interview-superlative-fatigue/
- Z8 https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1458421-ni-newskool-lazerbass-metaphysical-function.html (Lazerbass)

**Kontour, Spark, Prism, Skanner**
- N1 https://ra.co/reviews/16907
- N2 https://www.native-instruments.com/en/products/komplete/synths/kontour/developer-feature/
- N3 https://lordreverb.com/plugins/native-instruments-kontour-review/
- N4 https://www.kvraudio.com/forum/viewtopic.php?t=540321
- N5 https://www.nonlinear-labs.de/product/synth-engine/synth-engine.html and https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1074540-nonlinear-labs-c15.html
- N6 https://cdm.link/inside-the-mind-of-stephan-schmitt-a-new-synth-and-thoughts-on-playability/
- N7 https://rekkerd.org/review-native-instruments-reaktor-spark/
- N8 https://ra.co/reviews/8029
- N9 https://www.kvraudio.com/forum/viewtopic.php?t=303887
- N10 https://www.synthtopia.com/content/2010/09/08/native-instruments-reaktor-prism/
- N11 https://www.amazona.de/test-native-instruments-skanner-xt-powered-by-reaktor/
- N12 https://www.native-instruments.com/products/skanner-xt/?tab=demo-version
- N13 https://ra.co/news/16480
- N14 https://www.pluginboutique.com/product/1-Instruments/4-Synth/18568-Skanner-XT

**Form, Flesh, Rounds, TRK-01, The Mouth, Retro Machines**
- T1 https://www.musicradar.com/reviews/tech/native-instruments-form-644224
- T2 https://rekkerd.org/review-form-synthesizer-instrument-by-native-instruments/
- T3 https://ra.co/reviews/19845
- T4 https://www.native-instruments.com/fileadmin/ni_media/downloads/manuals/FORM_1_1_Manual_English.pdf
- T5 https://ra.co/reviews/18552
- T6 https://cdm.link/2015/11/flesh-from-tim-exile-transforms-sounds-into-performances/
- T7 https://www.kvraudio.com/forum/viewtopic.php?f=1&start=45&t=450725
- T8 https://musictech.com/reviews/native-instruments-rounds/
- T9 https://ra.co/reviews/16971
- T10 https://rekkerd.org/review-native-instruments-rounds/
- T11 https://www.pluginboutique.com/product/1-Instruments/4-Synth/12393-Rounds
- T12 https://www.musicradar.com/reviews/native-instruments-trk-01
- T13 https://ra.co/reviews/22813
- T14 https://www.kvraudio.com/forum/viewtopic.php?t=505521&start=45
- T15 https://www.elektronauts.com/t/native-instruments-trk-01/56898/61 (mentions the later update)
- T16 https://sleepfreaks-dtm.com/en/softsynth/trk-01-1/
- T17 https://gearspace.com/threads/native-instruments-releases-trk-01-creative-kick-and-bass-instrument.1217511/
- T18 https://www.soundonsound.com/reviews/native-instruments-mouth
- T19 https://www.musicradar.com/reviews/tech/native-instruments-the-mouth-363950
- T20 https://soundsandgear.com/native-instruments-retro-machines-mk2-review/
- T21 https://www.kvraudio.com/forum/viewtopic.php?t=494706

**Drums**
- D1 https://www.native-instruments.com/fileadmin/ni_media/downloads/manuals/BATTERY_4_Manual_15_12_2021.pdf
- D2 https://pluginreviewlab.com/best-sampler-plugins/
- D3 https://www.kvraudio.com/product/battery-by-native-instruments/reviews
- D4 https://musictech.com/reviews/native-instruments-polyplex-review/
- D5 https://sleepfreaks-dtm.com/en/softsynth/polyplex-1/
- D6 https://equipboard.com/items/native-instruments-polyplex
- D7 https://equipboard.com/items/native-instruments-drumlab?sort_reviews=new and https://equipboard.com/items/native-instruments-empire-breaks
- D8 https://www.native-instruments.com/products/studio-drummer
- D9 https://www.native-instruments.com/en/products/komplete/drums/session-percussionist/
- D10 https://www.native-instruments.com/en/products/komplete/play-series/marco-polo-drums/
- D11 https://www.native-instruments.com/en/products/komplete/play-series/karriem-riggins-drums/

**Play Series**
- P1 https://docs.native-instruments.com/ni-tech-manuals/play-series-manual/en/welcome-to-play-series
- P2 https://www.native-instruments.com/collections/play-series
- P3 https://native-instruments.com/en/products/komplete/bundles/komplete-26-collectors-edition/compare
- P4 https://www.native-instruments.com/en/products/komplete/play-series/modular-icons/ and https://www.native-instruments.com/products/stacks
- P5 https://synthanatomy.com/2019/10/native-instruments-ethereal-earth-review-kontakt-6-play-series.html

**Outside the bundle**
- X1 https://community.native-instruments.com/discussion/8100/no-maschine-in-komplete-ultimate
- X2 https://www.native-instruments.com/ni-tech-manuals/maschine-software-manual/en/working-with-plug-ins
- X3 https://www.native-instruments.com/en/products/maschine/production-systems/maschine/sound-details/
- X4 https://www.soundonsound.com/reviews/ni-maschine-studio
- X5 https://synthanatomy.com/2026/07/native-instruments-superstarsaw-a-playground-for-supersaw-synth-sounds.html
- X6 https://weraveyou.com/2026/08/native-instruments-superstarsaw-review-is-a-synth-built-for-one-sound-worth-it/
- X7 https://www.ableton.com/en/packs/granulator-iii/
- X8 https://brinolo.com/open-source/serum/ and https://upsound.org/en/software/vital/ (sources disagree on Vital's exact terms)

**Kick and bass phase**
- https://sample.agency/blogs/news/how-to-phase-align-kick-and-bass
- https://wagnerwho.com/en/learn/align-kick-and-bass-phase-automatically/

**Ours [repo].** README, `Technical/docs/{ROSTER, DECISIONS, KNOWN_FAULTS, PLUGIN_GUIDE, PRESET_GUIDE}.md`, `Technical/crates/ct-core/src/{def, movement}.rs`, and the NOTES of anvil, compass, hollow, loom, mist, mosaic, nettle, orbit, partials, rudiment, satchel, sextet, tether, thicket, thud, vesper.
