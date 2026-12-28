# 30. The film synth the owner meant, and the definitive instruments of the world

Research date 2026-12-28. Two questions. (a) Which "grand orchestral synth" did the owner mean? (b) Which synthesisers and playable instruments define the field up to today, and which of them do our tools cover? Builds on 08 to 13, 18 and 19 and does not repeat them.

## The ten lines that matter most

1. **No product fits both the name and the description.** The name he said sounds most like *Oberheim*. The description fits *Omnisphere* best (about 45 %), then *Albion* (about 25 %), then *Zebra* in its film edition (about 12 %) [estimate]. Three small products are really called Oberon. None is orchestral [snippet].
2. **The design is the same for all of them.** One key starts two to four complete sounds at once. Some are recorded, some synthetic. One or two big controls move all of them. Effects sit inside.
3. **We have nothing of that kind.** We have 15 instruments. None can hold two complete sounds under one key [read]. This is the largest gap, and it is one new tool.
4. **Zimmer's own instrument is a synthesiser, not an orchestra.** He says 90 % of his work is done on one software synth, and he asked its maker for more resonators, to print the spectrum of a Tibetan horn on a cello [snippet]. Resonators that act on each note are worth more than another oscillator.
5. **The newest instrument he praises is about fingers.** It gives each key its own pressure and sideways movement [snippet]. Push pads can do this. Of our 15 instruments, 0 have a knob for "what left and right does" beside pitch [read].
6. **Chords are too small today.** 16 of the 21 voice engines I counted stop at 8 notes [read]. Current instruments give 16 to 24 [snippet]. MPE itself gives 15 notes their own finger data by default [snippet]. So 16 notes is the right floor.
7. **We cannot win by number of sounds.** Omnisphere 3 is reported with 26,000 to 41,405 sounds [snippet]. We have 1,093 instrument presets [read]. Its own users complain that they cannot find things and see duplicates [snippet]. About 300 good layered sounds with a "vary this" button is a better aim.
8. **Of 55 definitive instruments or families, our tools cover 18 today and 22 in part. 7 are planned, 6 are missing, 2 are not our job** (section 3.4). Five of the six missing ones need layers, recordings or two states in one sound. The sixth is the piano.
9. **Recordings decide whether it sounds like an orchestra.** Live already sells or includes string and brass quartets with presets made for the pads [snippet]. A Rack that joins them with our layers gives real players on day one, without passing on a single recording.
10. **The ten gaps** are in section 4: layers, real players, big expressive chords, blending whole sounds, resonators per note, effects inside, movement per note, FM as its own instrument, piano and hits, and finding a sound.

---

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I opened it myself: our own files, or the source |
| [snippet] | I saw only a search engine's summary of the page. Open the page before you code a number from it |
| [memory] | Background knowledge, no source opened |
| [estimate] | My judgement or a small sum |
| [measured] | A number from a test. Here only numbers that our own teams measured and wrote into the NOTES files |

- **Access.** The network refused `www.musicradar.com` and `www.kvraudio.com`, and I then stopped opening web pages. So **every statement about a product is [snippet]** unless marked otherwise. The one outside file I opened is a README on GitHub.
- "08 §4.2" means report 08, section 4.2. S-numbers lead to section 6.
- Product and artist names are here for study. None of them belongs in a tool, preset, tag, picture or shop text.
- Nobody has heard any of our instruments yet. "Plays today" means: the engine exists and passes its tests.
- Years without a link are [memory].

---

## 1. Which instrument did he mean?

### 1.1 What he said, taken apart

| Clue | What it asks for |
|---|---|
| "an Oberon or something along those lines" | A name with this sound. He was not sure of it |
| "a grand orchestral synth" | Big, wide, orchestral colour, but he calls it a *synth* |
| "tons and tons of sounds and different presets" | A huge library in one instrument |
| "the kind of stuff that Hans Zimmer uses" | Film. Not necessarily his own tool |
| "any effects that might be layered upon that" | Effects belong to the idea |

One weak hint more: a longer transcript came with the task as background, its author not confirmed. There the word "OmniSense" appears where the sensors of the Push are described. It may be a slip of the speech recognition, or a word that begins with "Omni" was on the speaker's mind.

### 1.2 Products that are really called Oberon

| Product | What it is | Fits? |
|---|---|---|
| Oberon by Zvork, for Reason | Additive synth that morphs between waves, filter curves and oscillators; version 2 in 2017 [S27] | No. Not orchestral |
| Oberon by Land of Cockaigne | Free Windows synth, analogue type, about 2003, no longer available [S28]. A free set of recordings of it is called Oberom [S30] | No |
| Oberon by Wavediggerz | An 808 and sub-bass plugin for trap [S29] | No |

Two searches for an orchestral or cinematic library of this name found nothing.

### 1.3 The candidates

Points 0 to 2 for each clue. "Sounds alike" comes from a small script that compares the sounds of the words: 1.00 is the same word [estimate].

| Candidate | Orchestral | A synth | Huge number of sounds | Zimmer | Sounds alike | Sum | My odds |
|---|---:|---:|---:|---:|---|---:|---:|
| **Omnisphere** (now version 3) | 1 | 2 | 2 | 1 | 0 (0.19) | 6 | 45 % |
| **Albion** (Spitfire Audio, several volumes) | 2 | 1 | 1 | 1 | 1 (0.58) | 6 | 25 % |
| **Zebra**, film edition ZebraHZ with The Dark Zebra | 0 | 2 | 1 | 2 | 0 (0.34) | 5 | 12 % |
| **Oberheim** (OB-X8 and its ancestors) | 0 | 2 | 0 | 0 | 2 (0.70) | 4 | 8 % |
| **Osmose** (Expressive E) | 0 | 2 | 1 | 2 | 0 (0.20) | 5 | 4 % |
| Zimmer's own libraries, Symphobia, Hollywood Orchestra Opus, others | 2 | 0 | 1 | 1 | 0 (Opus 0.44) | 4 | 6 % |

### 1.4 The evidence for each

**Omnisphere.**
- One plugin that joins recorded sounds with wavetable, FM and granular synthesis [S9, S10]. Version 3 came on 21 October 2025 [S7].
- Sources give 41,405 sounds in all, or "26,000+ patches" [S7, S10]. They do not agree. Both are far beyond the others.
- A patch has up to four layers; "Quadzone" spreads them over key, speed or a control [S8, S9]. Each layer has its own effects, and all share a common rack [S8]. The 93 effects are also sold inside as a separate effects plugin [S10].
- **The tie to Zimmer is real but indirect.** Its sound library holds sounds recorded from his modular system, among them 1,027 drum recordings [S11], and older guitar recordings that carry his name [S11]. He is listed among the maker's artists [S11]. I found no source that says he scores with it.
- James Newton Howard, his co-composer on two Batman films [memory], praises "the sheer volume of sounds" and how easily the effects on board change them [S12]. That is nearly the owner's sentence.

**Albion.**
- An orchestra by film players in London, plus a synth part made from the same recordings: about 67 to 100 presets in the synth part, 90 in the loop part [S15, S16]. The counts differ from page to page.
- The maker also sells Hans Zimmer Strings (344 players) and Hans Zimmer Percussion [S15, S18]. It writes that Albion ONE and the Zimmer percussion are bought together more often than any other pair, and that the volume called Tundra easily gives "a Hans Zimmer sound" [S14, S15].
- Three syllables, a B in the middle, "-ion" at the end: the best match of name and description together.
- Against it: people call it a library, not a synth.

**Zebra in its film edition.**
- "90 % of what I do is done on one software synth", said Zimmer in 2025, and named it: the Dark Zebra HZ [S1].
- ZebraHZ is a version of Zebra2 made for him in 2012. It adds filters from the maker's analogue-type synth and more resonators. The sound bank has about 400 patches from the Batman films [S3, S4].
- Zebra2 holds up to 4 oscillators, 4 FM oscillators, 4 filters and comb filters per voice, laid out in lanes; only the parts in use are shown [S6]. Zebra 3 came in April 2026: 4 oscillators that run as wavetable with 16 voices or as up to 1,024 sine waves, FM where any signal can take part, a pad that mixes four sources, modal resonators, 13 filter models [S5].
- Against it: it is not orchestral, and 400 is not "tons and tons".

**Oberheim.** The name is the nearest by far. But it is an analogue polysynth, and I found no source that ties it to Zimmer. A colleague used an OB-Xa on *Deadpool* [S31]. We cover it already (08 §5.1).

**Osmose.** A keyboard on which each key moves down and sideways. Zimmer worked with its makers on *Dune: Part Two* and said they had built "exactly the instrument that should have been built 100 years ago" and that it lets you be "as expressive as a violin" [S24, S25]. 580 factory presets, 24 voices [S26].

**Others looked at.** Symphobia: whole groups recorded together, about 40 ready stacks, half of it effects such as clusters and rips [S20]. Hollywood Orchestra Opus: 944 GB, three "moods" per instrument [S21]. Kepler Orchestra with its 30-sound Mercury Synth [S32]. Zimmer's Symphonic Elements: four phrase players made from his recordings [S19]. Hybrid strings: Augmented Strings and Analog Strings, both in section 3.3.

### 1.5 Verdict

**Most likely Omnisphere, with the name borrowed from Oberheim. Albion is the serious second.** The points are equal. What tips it: he said *synth*, he stressed the number of sounds, and he asked for effects on top.

**Assumption for everybody who builds from this:** design for "a layered sound world with orchestral colour", not for a copy of any one of them.

**How to settle it in ten seconds:** play him one demo of each. What changes with his answer:

| If he says | Then |
|---|---|
| Omnisphere | Nothing changes |
| Albion | Real recordings move up: gap 2 before gap 1 |
| Zebra | Resonators move up: gap 5 first, fewer recordings |
| Oberheim | It is in Synth today; finish the additions of 08 §5.1 |

### 1.6 What they have in common

| # | Common trait | Numbers | We have it? [read] |
|---|---|---|---|
| 1 | One key, several complete sounds | Omnisphere 4 layers; Wavestate 4; Iridium MK2 4; Augmented Strings 2 layers with 2 sources each; Albion's synth part 2; Prophet X 2 [S9, S53, S54, S17, S22, S62] | No |
| 2 | Recorded and synthetic sound in the same patch | All of them | No |
| 3 | One to eight controls that move everything | Augmented Strings: Morph plus 7. Analog Strings: 4. Yamaha's Super Knob: up to 280 values. Osmose: 6 [S22, S23, S48, S26] | Eight macros, but over one sound |
| 4 | Effects per layer and for all | Albion's synth engine: 34 effects in 5 racks. Omnisphere: 93 [S17, S10] | Only a Space knob in some tools; 20 separate effect tools |
| 5 | Something always moves | Gates, slow wobbles and step rows per layer [S17, S62] | Yes, but one movement for all notes of a tool |
| 6 | The start is a finished picture, not an oscillator | Names of scenes, moods [S20, S21] | Kits do this across tracks, 28 of them |
| 7 | One key sounds like a whole group | Groups recorded together, octaves stacked [S20] | Ensembles of up to 4 players per note in Strings and Voice, 3 in Winds & Brass |

---

## 2. How film people use such an instrument

- "I've never approached sampling with the idea of, how do we fake an orchestra. It's always been how do we expand on an orchestra?" (Zimmer) [S67]. This is the right job for us. We cannot fake one (19 §1).
- His synth lines were later given to live players "so that they could coexist somewhat seamlessly" [S67]. A layer must therefore sit *beside* strings: slow start, few high partials, little stereo trickery [estimate].
- He asked for resonators to lay the spectrum of a Tibetan horn onto a cello [S2]. In another interview he tells of six resonating filters [S2].
- For *Dune* voices and flutes were altered until they no longer sounded like themselves [S65].
- Vangelis used a custom system: buttons chose the palette, volume pedals under his feet brought the sections in and out, all while he played [S63, enthusiast sources]. On Push the eight encoders can be those pedals: **one encoder per section, played live.**
- Early Kurzweils and the JV-1080 were studio standards for film because four to 32 layers per key were ready at once [S45, S46]. So the layered idea is about 40 years old and free by age [estimate].

---

## 3. The definitive instruments

**How to read the tables.** "Ours" names the tool and mode in `tools.json` [read]. State: **Yes** plays today. **Partly** a trait is missing. **Planned** a brief or a design exists in our folders. **No** nothing. **Not ours** we decided against it. Facts are [snippet] through the S-number, or stand in the report named. The column "Free idea" is [estimate]: functions and methods are free unless a patent runs, and I could not search a patent register.

### 3.1 Already described in 08 to 13, 18 and 19

Only what is needed for the comparison. Details, numbers and rights stand there.

| # | Instrument | Loved for | Build | Known sound | Free idea | Ours | State | See |
|---:|---|---|---|---|---|---|---|---|
| 1 | Minimoog, Moog modular | One note fills the low end and growls when pushed | Three oscillators, mixer that overloads, 24 dB ladder | Bass, solo lead | Output fed back into the input | Synth: Bass, Lead | Partly | 08 §4.3 |
| 2 | ARP 2600, EMS VCS3, MS-20 | You learn synthesis by patching, and it surprises you | Fixed modules, cords or pins | Alien effects, screaming bass | Two howling filters in a row | Filter comes near | Not ours | 08 §4.5 |
| 3 | Buchla 200, Music Easel | Sounds like wood, skin and water | Folded sine into a gate that closes like a lamp | Plucks without a filter | Fold, then the gate | none | Planned | 08 §4.4 |
| 4 | Yamaha CS-80 | Each finger swells its own note | Two full layers per key, high and low cut each, pressure per key | Slow brass of *Blade Runner* | Two layers under one finger | none | Planned | 08 §4.2 |
| 5 | Prophet-5, Prophet-10 | Chords with memory, and voices that bend each other | Two oscillators, 24 dB, fast cross modulation | Sync leads, clangs, soft pads | An oscillator that moves the filter | Synth: Analogue | Partly | 08 §5.1 |
| 6 | Oberheim SEM, OB-X to OB-X8 | Wide, loose, never quite equal voices | Two oscillators, 12 or 24 dB, each voice different | Brass stabs | A place in the stereo field for each voice | Synth: Analogue | Yes | 08 §5.1 |
| 7 | Jupiter-8, Juno-60 and 106 | Always sounds good, at any setting | One or two oscillators, high cut and low cut, chorus | Pads and round basses | Chorus with two buttons | Synth: Analogue, then Modulation | Partly | 08 §5.1 |
| 8 | TB-303 | A line that talks | One oscillator, ladder of diodes, slide, accent | Acid | Accents that pile up | Synth: Bass | Yes | 08 §5.2 |
| 9 | Solina and other string machines | Instant velvet | Divided tones, three-line chorus | 1970s strings | Two slow and fast swings at once | String Machine | Yes | 11 §3.5 |
| 10 | DX7, TX81Z | Bells and bite no filter gives | Six or four sines that bend each other | Electric piano, plucked bass | Every operator its own decay | Digital Synth: FM | Partly | 09 §2.2, §5.5 |
| 11 | PPG Wave, Microwave | Glassy waves that step | Rows of short waves, analogue filter | Cold sweeps | Hard steps between waves | Digital Synth: Wavetable | Yes | 09 §5.6 |
| 12 | D-50 | A breath, then a warm body | Short recorded attack joined to a synth | "Fantasia" pads | Attack and body from two worlds | none | Partly | 09 §5.2 |
| 13 | M1 | A finished record under each finger | Recordings, two oscillators, effects | House piano and organ | Effects belong to the sound | Organ; piano missing | Partly | 09 §5.4 |
| 14 | Wavestation, Prophet VS, Wavestate | One chord becomes a rhythm | Four sources on a stick; rows of sounds | Moving pads | Sounds that hand over to each other | Digital Synth: Vector | Planned | 09 §5.3 |
| 15 | JP-8000 | The widest lead in dance music | Seven saws in one oscillator | Trance lead | Many saws per note | Digital Synth: Wavetable plays one | Yes | 09 §5.1 |
| 16 | Fairlight, Synclavier | The world as an oscillator | Early sampling, additive | Orchestra hit, breath choir | A recording played over too many keys | Sampler is designed, not built | Planned | 09 §5.4 |
| 17 | SID, AY and game chips | Hard, honest, small | Pulse, noise, few bits | Game music | Fast arpeggio as a chord | Digital Synth: Chip | Yes | 09 §5.7 |
| 18 | TR-808, TR-909 | The drums of three genres | Ringing circuits, noise, some recordings | Long kick, hard hats | Drums whose state carries over | Kick, Drum Kit | Partly | 10 §2, §3 |
| 19 | MPC60, SP-1200 | The feel of the pads | 12-bit sampling, swing | Hip-hop drums | Repeat by pressure, one swing number | Max devices; Drive: Lo-fi | Partly | 10 §2.4 |
| 20 | Hammond with Leslie | Alive under two hands and one foot | 91 wheels, drawbars, rotor | Gospel, rock, jazz | Drawbars as eight knobs | Organ; Modulation: Rotary | Yes | 11 §3.2 |
| 21 | Rhodes, Wurlitzer | Touch turns into tone | Struck metal in front of a pickup | Soul, film, lo-fi | Bark by velocity | Electric Piano | Yes | 11 §3.1 |
| 22 | Mellotron | Eight seconds of a tired orchestra | A tape for each key | Flutes of 1967 | The same take every time | Drive: Tape helps | Planned | 11 §4.4 |
| 23 | Theremin, ondes Martenot, Trautonium | A voice without words | One tone, loudness by hand | Science fiction, Messiaen | Loudness only from the finger | Synth: Lead | Yes | 12 §2.6, §3.1 |
| 24 | Massive, Massive X, Massive XL | The growl | Wavetables with a second reader, feedback, two filters | Dubstep bass | Modulation at audio speed | Digital Synth: Wavetable | Partly | 18 §5.1 |
| 25 | Reaktor, Kyma, Nord Modular | Nothing is out of reach | Building kits | Own machines | none for us | Live has Max | Not ours | 18 §3.1, 09 §5.14 |
| 26 | Kontakt 8 | Nearly every library runs in it | Zones, groups, scripts | Every orchestra since 2002 | Zones, takes in turn, soft joins between dynamics | Sampler is designed, not built | Planned | 19 §4 |

### 3.2 Not yet in our reports: hardware

| # | Instrument | Loved for | Build | Known sound | Free idea | Ours | State | Source |
|---:|---|---|---|---|---|---|---|---|
| 27 | Emulator II (1984) | Samples that sound like a synth | 8 bit, 27.7 kHz, analogue 24 dB filter per voice | Shakuhachi of "Sledgehammer", strings of "West End Girls" | A warm moving filter behind a rough recording | Sampler (designed) has converter and filter | Planned | S44 |
| 28 | JV-1080 (1994), Kurzweil K2000 (1991) | A studio in a box for film and TV | 4 tones per voice, 64 voices, expansion boards; the other up to 32 layers and freely chosen blocks | Pads, pizzicato, ethnic winds of 1990s scores | Layer first, edit later | none | No | S45, S46 |
| 29 | Korg OASYS, Kronos (2005, 2011) | Nine different engines behind one set of knobs | Software synth in a keyboard, nine engines together | Stage piano plus pad plus organ | Several engines under one hand; old notes ring on after a change of sound | Tools with modes, but one mode at a time | Partly | S47 |
| 30 | Yamaha Montage M (2023) | One knob moves the whole sound | Three engines, 128 + 128 + 128 + 16 notes | Giant layered performances | A single macro with its own curve for each target; phones and hands can turn it | Movement has 16 routes | Partly | S48 |
| 31 | Access Virus TI | Dense, polished, sits in any mix | Modelled analogue plus many-saw and wavetable oscillators | Trance, metal, film pulses. Zimmer is listed as a user | Nine saws per note | Wavetable and Synth | Partly | S49, 09 §5.1 |
| 32 | Nord Lead, Nord Stage | One hand, one wheel, five knobs move | Modelled analogue; wheel, pedal or pressure move any set of knobs | Stage keyboards everywhere | Morph is set by *turning the knob while holding the wheel* | Movement, set in a window | Partly | S50 |
| 33 | microKORG (2002) | Cheap, small, finds a sound in seconds | Modelled analogue, vocoder, sounds sorted by genre on a big dial | Indie and electro of the 2000s; about 100,000 sold | Eight genres on one knob as the way in | Racks "Start here"; Vocoder | Yes | S51 |
| 34 | Hydrasynth (2019), Leviasynth (2026) | Deep digital sound that answers each finger | Three oscillators through "mutators"; the new one 16 voices of eight oscillators in 140 or more arrangements, analogue filter | Metallic pads, moving basses. Named best new synth at NAMM 2026 | FM where each operator is any wave; pressure per key and a long ribbon | Digital Synth: FM has six sines | Partly | S52 |
| 35 | Waldorf Quantum, Iridium (2018, 2020) | Any method in any oscillator slot | Three oscillators, each of six kinds: wavetable, wave, grains, resonator, FM kernels, one new; two layers, four in the MK2 | Evolving digital film pads | Choose the *kind* of source per slot | Digital Synth and Texture Synth, one kind at a time | Partly | S53 |
| 36 | Prophet X (2018) | Real recordings through real filters | 2 recordings plus 2 oscillators per voice, analogue filter, 150 GB, two layers | Choirs and strings with synth weight | Recording and oscillator share *one* filter and one envelope | none | No | S54 |
| 37 | PolyBrute 12 (2024) | The whole key travel is expression | Analogue, 12 voices; every patch has two states A and B; a pad that reads x, y and depth | Pads that turn into something else | Two states per sound, moved by one finger; light touch and deep press as **two** separate controls | none | No | S55 |
| 38 | Moog One, Moog Muse, OB-X8 | Today's proof that people still want the big analogue sound | Muse: 8 voices, analogue from end to end | Wide brass, stacked bass | Two sounds layered or split over the keys | Synth: Analogue, one layer | Partly | S56 |
| 39 | Osmose, Haken Continuum | "As expressive as a violin" | One engine made for the finger, 24 voices, six macros | *Dune: Part Two*: imagined folk instruments | Every sound is unfinished until you press. A composer: "the preset is 50 % of the sound" | Pressure and slide on all 15; sideways only bends | Partly | S24 to S26 |
| 40 | OP-1, OP-1 field | Limits that make you finish | Small engines with four knobs each, four-track tape | Sketches, lo-fi pop | Four coloured knobs per engine; a tape as the sketch book | Groovebox | Yes | S57 |
| 41 | Digitone II (2024) | FM without tears | Few big FM controls, 16 voices, 16 tracks, own settings on each step | Clean techno, bells, soft pads | FM with eight meaningful knobs, and a different value per step | FM mode exists; steps move one row | Partly | S58, 10 §3.5 |
| 42 | Plaits, Rings, Clouds, Beads | Three knobs that always mean the same, over many methods | Small modules, code published | Modern modular: struck strings, frozen clouds | The three-knob contract. **Beads was published under MIT in October 2026** [snippet]; the README confirms it stands in the collection and that this family's code is MIT [read] | Digital Synth: Multi; Bells & Mallets; Granular FX | Yes | S59 |

### 3.3 Not yet in our reports: software

| # | Instrument | Loved for | Build | Known sound | Free idea | Ours | State | Source |
|---:|---|---|---|---|---|---|---|---|
| 43 | **Omnisphere 3** (2025) | There is always a sound that fits | Up to 4 layers, recordings or waves, 36 new filters, effects per layer and common | Film beds, pop pads, plucks | Four layers with zones; one-click variation; the effects also as a separate plugin | none | No | S7 to S13 |
| 44 | **Zebra2, ZebraHZ, Zebra 3** | Goes as deep as you want and shows only what you use | Lanes of modules, resonators, up to 1,024 partials | *The Dark Knight* pulses and drones | Resonators per note; parts appear only when used | Texture Synth, Bells & Mallets | Partly | S1 to S6 |
| 45 | Serum 2 (2025) | You see what you hear | Wavetable, recordings, multisamples, grains and spectra as oscillators; two filters; arpeggio and clip player | Bass music, pop | One picture per control; drag to connect | Digital Synth: Wavetable | Yes | S33 |
| 46 | Vital, Surge XT | Free and first class | Spectral wavetables; the other three oscillators of many kinds, MPE, tunings | Everything electronic | Being free is not enough. Both are GPL: do not open their code | Digital Synth, Synth | Yes | S34 |
| 47 | Pigments 7 (Dec 2025) | Big and still easy | Two engines of any kind plus noise, vocoder; colours for modulation | Modern pads and plucks. One year-end list calls it the best soft synth | A *play view* that shows the sound before the knobs | Digital Synth plus our pictures | Yes | S35 |
| 48 | Phase Plant | Starts empty, grows as you add | Any number of sources that bend each other, effects as snap-ins | Sound design | The same small effects run alone and inside the synth | Effects are separate tools | Partly | S36 |
| 49 | Falcon 3 | The Swiss knife | 20 oscillator types, over 100 effects, scripts; new: bowed string, six-band resonator | Film sound design | Resonator with six tuned bands | Texture Synth, Strings, Resonator | Partly | S37 |
| 50 | Diva (2011) | Sold people out of their hardware | Parts of five classic synths, freely combined; filters solved exactly; more than 1,200 presets. Loved and cursed for its load | Analogue everything | Pick the filter *character* by name; a draft and a best quality | Synth: Analogue | Yes | S38 |
| 51 | Sylenth1, Nexus | The sound of a decade, one click away | Four unison oscillators; the other plays finished recordings with a gate | EDM leads, trance gates | A first page that is only: pick, play, four knobs | Synth, Racks | Yes | S39 |
| 52 | Equator2 with Seaboard | Made for the finger from the start | Up to six sources: recordings, grains, waves, noise; about 1,300 presets | Bent strings, breathing pads | A curve per gesture: strike, glide, slide, press, lift. Each preset in two versions, for pads and for plain keys | Press and slide on all; one shared curve | Partly | S40 |
| 53 | Keyscape, Pianoteq 9 | Keys you do not want to stop playing | 36 collector's keyboards, 30 to 80 GB; the other models everything in about 50 MB | Soft uprights, felt, grand | Two instruments mixed as one "duo"; modelled piano needs no disk | Electric Piano; no acoustic piano | No | S41, S42 |
| 54 | SWAM strings and winds | A solo line that lives | Physical models, no recordings, 120 to 290 MB, heavy load | Exposed solo cello, sax | Breath or pressure is the bow: no pressure, no tone | Strings: Bowed; Winds & Brass | Yes | S43 |
| 55 | Albion, Symphobia, Augmented Strings, Analog Strings | Sounds like a film after one chord | Whole groups recorded; two sides A and B with a mixer between; gates; 4 to 8 macros; 500 presets each in the last two | Trailers, series, games | Two sides, one big knob; group instead of soloist; a gate that follows the song | Kits do it over several tracks | No | S14 to S17, S20, S22, S23 |

### 3.4 The count

| State | Rows | Which |
|---|---:|---|
| Yes | 18 | 6, 8, 9, 11, 15, 17, 20, 21, 23, 33, 40, 42, 45, 46, 47, 50, 51, 54 |
| Partly | 22 | 1, 5, 7, 10, 12, 13, 18, 19, 24, 29, 30, 31, 32, 34, 35, 38, 39, 41, 44, 48, 49, 52 |
| Planned | 7 | 3, 4, 14, 16, 22, 26, 27 |
| No | 6 | 28, 36, 37, 43, 53, 55 |
| Not ours | 2 | 2, 25 |

Sum: 55, counted by script from the last-but-one columns of the three tables. The state of each row is my judgement from `tools.json` and the notes of the engines, not from listening [estimate].

**What this says.** Our single sounds are broad: nearly every classic *method* is there. What is missing is what the instruments since about 1990 added on top: several sounds in one, recordings beside synthesis, two states with a way between them, and effects inside.

**Where people agree on the canon.** Lists of the most influential synths name Minimoog, DX7, Prophet-5, the Moog modular, Jupiter-8, ARP 2600 and Fairlight again and again [S66]. We cover the sound of all but the patching. Software hardly appears in such lists. For 2025 and 2026 reviewers name Pigments 7, Absynth 6, Zebra 3 and Leviasynth [S52, S66].

---

## 4. The ten gaps that matter most

Order: value to this player, then effort. Value and effort run from 1 to 10 [estimate], as in the earlier reports.

| # | Gap | Value | Effort | Kind of work |
|---:|---|---:|---:|---|
| 1 | Several complete sounds under one key | 10 | 8 | New tool |
| 2 | Real players in the sound | 9 | 7 | Racks now, recordings later |
| 3 | Big chords in which every finger counts | 10 | 5 | Shared code |
| 4 | A way between two whole sounds, and a "vary this" button | 9 | 4 | Shared code |
| 5 | Resonators per note that print one body on another | 8 | 4 | Shared part, first used in the new tool |
| 6 | Effects inside the instrument | 8 | 4 | Shared part |
| 7 | Movement and rhythm that belong to one note or one layer | 7 | 5 | Shared code |
| 8 | FM as an instrument of its own | 7 | 5 | One tool, perhaps two |
| 9 | Piano, hits and rises for film | 8 | 8 | New modes |
| 10 | Finding a sound | 8 | 2 | Data and browser |

### Gap 1. Several complete sounds under one key

- **Where we stand.** 15 instruments, one sound each [read]. A layer today means a Rack or a kit with several tracks.
- **Close it with** one new instrument of four layers. Each layer: source, level, octave, start, brightness, attack, release, place, movement. Sources come from engines we have: bowed group, brass, voices, string machine, analogue, wavetable, grains, glass and bells, air. Later also recordings.
- **It fits the 63 controls:** 8 macros + 4 layers × 9 = 44; touch 6 = 50; shared (mode, glide, chord, spread, strum, velocity, tune, two effect amounts, room) 10 = 60 [estimate].
- **Load decides the design.** Our own figures [measured, NOTES files]: Analogue 2.6 % of a core for 12 notes, so about 0.22 % per note. Bowed 7.3 % for 8 notes of four players, so about 0.23 % per string. Grains 2.6 % for four-note chords, two a second, so 0.33 to 0.65 % per note, depending on how many old notes still ring. Four layers at 16 notes, two of them analogue, one grains, one bowed with two players, come to 19 to 25 % of a core [estimate]. The present goal is 3 % on average and 8 % in the worst block for a whole instrument. So heavy models should render loops when the preset loads, as Granular already does, and only one layer may run a live model.
- **Proof.** Ten notes with four layers under 12 % of a core on average. That is four times today's goal for one tool, so the goal needs its own line for this one [estimate]. Each layer alone sounds like its own tool within 1 dB per third-octave. No layer louder than -1 dBFS alone or together.

### Gap 2. Real players in the sound

- **Where we stand.** No recording is in the suite [read]. Report 19 explains why we cannot offer a full orchestra, and lists what may be passed on (19 §5).
- **Step 1, days, not weeks of code** [estimate]: Racks that put our layers beside Live's own sounds. Live's String Quartet and Brass Quartet packs have presets made for MPE [S61]. Orchestral Strings now belongs to Live 12 Standard [S61]. We pass on nothing; the Rack only points to what the user owns. Test on 29 December whether a Rack finds the packs.
- **Step 2:** the recording engine already planned for Sampler, with the 150 MB sketch orchestra of 19 §5.6 as a separate download.
- **Say it plainly.** Free orchestras exist: one has 44 instruments in 5.7 GB [S64]. They may not be passed on by us. Name them in the guide as good company.
- **Proof.** A held chord with one real and three synthetic layers. Listeners should not be able to say which is which more often than 6 times in 10.

### Gap 3. Big chords in which every finger counts

- **Where we stand.** 8 notes: Anvil, Bowl, Compass, Loom, Mist, Mosaic, Orbit, Pixel, Reed, Rosin, Satchel, Tether, Thicket, Vowel, Weather, Zither. 10: Bend, Partials. 12: Sextet, Vesper. 16: Tine [read]. A five-note chord followed by another within the release time needs ten.
- **What others give.** 24 voices (Osmose), 16 (Leviasynth, Digitone II, Iridium MK2), 64 (JV-1080) [S26, S52, S53, S58, S45].
- **The limit outside us.** An MPE zone has 15 note channels by default [S60]. From the 16th held note on, two notes share one finger's data. Say this in the guide. Do not promise "any number".
- **Close it with** the one shared voice allocator (HYPERPLAN section 5, row 6), at least 16 voices, and a quality step that drops players per note before it drops notes.
- **Gestures.** Today every tool has Press to and Slide to. Missing: **left and right to something other than pitch**, the touch strip, and a second stage of pressure. Movement knows a mod wheel, but no left-right source [read, `movement.rs`]. PolyBrute 12 treats light and deep pressure as two controls; Equator2 has a curve for each of five gestures [S55, S40].
- **Proof.** 15 notes, each with its own pressure, slide and side movement: every note changes alone (others within 0.3 dB). Worst block under 25 % of the block time.

### Gap 4. A way between two whole sounds

- **Where we stand.** Designed as "corners and dice" in 18 §4.1. Not built. `tools.json` has no such control [read].
- **Why it moves up.** Five film or stage instruments make it their main control: PolyBrute, Augmented Strings, Albion's synth part, Nord, Montage [S55, S22, S17, S50, S48]. Omnisphere 3 adds one-click "mutations" [S10].
- **Close it with** two states first (A and B), four corners later. Put the way between them on one macro, on pressure and on the touch strip.
- **Proof.** As in 18 §4.1. In addition, the loudness on the way stays within 3 dB.

### Gap 5. Resonators per note

- **Where we stand.** Bells & Mallets has 32 tuned modes per voice, inside. Resonator is an effect with one tuning for everything that passes [read].
- **Close it with** a shared part "Body": 6 to 12 resonances per note that follow the pitch or stand still, filled from tables we compute (horn, cello box, bell, tube, throat). One knob: how much of the body is printed on the source.
- **Reuse** the modal code of Anvil. Tables come from our own models or from measured CC0 recordings, not from a product.
- **Proof.** White noise through "horn" shows the peaks of the table within 1 dB and 5 cents.

### Gap 6. Effects inside the instrument

- **Where we stand.** 20 effect tools, better than most synths have inside. But a player on Push must load each by hand, and presets of an instrument cannot carry them [read].
- **Close it with** two slots per instrument that call our existing effect engines: Drive, Modulation, Delay, Reverb, Granular FX. For the film tool add one slot per layer. The rule of Phase Plant and Omnisphere: *the same effect alone and inside* [S36, S10].
- **Watch** latency: only engines without delay (Reverb Smooth, Rooms and Shimmer, Chorus, Phaser, Tremolo are at 0 samples [read, REBUILD 4.3]).
- **Proof.** The same preset inside and outside: every sample equal.

### Gap 7. Movement per note and per layer

- **Where we stand.** 3 LFOs, a step row, a recorded move, 16 routes, one set for all notes [read].
- **Close it with** the rows of 18 §4.2 and the planned Handover: a 16-step level and pitch row per layer, in time with the song, started by the song or by the note.
- **Rights.** Rows in which level, pitch and sound each have their *own* length and loop point: check a patent register first (09 §7). One common length is free by age.
- **Proof.** Steps within 1 sample of the beat; two layers with 3 and 4 steps meet again after 12.

### Gap 8. FM as an instrument of its own

The owner allows one or two, if the knobs differ. What the field says:

| Kind | Who shows it | Controls | Proposal |
|---|---|---|---|
| **Played FM**: few, big, musical knobs | Digitone II, OP-1 | Character, Brightness, Body, Bite, Decay, Movement | Keep as "FM" on the big eight: this is today's engine with better envelopes |
| **Built FM**: free wiring | Leviasynth (8 oscillators, 140 or more arrangements), Zebra 3 (any signal as operator), FM8 | Matrix, ratios, wave and envelope per operator | Its own tool only if its first page is the *matrix* and not eight macros |

- **My advice:** one tool, "FM Synth", with two modes **Play** and **Build**. Two separate tools would share the engine, the ratios and the presets [estimate].
- **Needed for both:** own decay per operator, a second stage, eight waves per operator, fixed pitch (09 §5.5).
- **Proof.** The bell-and-body electric piano, plucked bass and tubular bell of 09 §5.5 recognised by 8 of 10 listeners.

### Gap 9. Piano, hits and rises

- **Where we stand.** No acoustic piano (11 §4.1). No orchestra hit. Rises exist only as presets [read].
- **Evidence.** Pianoteq needs about 50 MB for a modelled piano [S42]. Symphobia is about half effects: clusters, rips, risers that land on a beat [S20].
- **Close it with** the felt upright first (11 §4.1), then *Landfall* (19 §7.5) and *Throng* (19 §7.4) as **modes or sources of the film tool**, not as separate plugins. That saves two windows.
- **Proof.** As in 11 and 19. Rises land within 1 ms.

### Gap 10. Finding a sound

- **Where we stand.** 1,093 instrument presets [read]. 21 of 60 plain search words find nothing (13 §2).
- **Evidence.** The largest library in the field is criticised for lost folders and double names; its maker made "casual browsing" a goal [S13]. microKORG sold about 100,000 with a dial of eight genres [S51].
- **Close it with** four questions on Push: *What for? How bright? How much movement? How long?* plus "more like this" by our own measurements. Never two presets with one name.
- **Proof.** Someone new finds a dark film pad in under 30 seconds, without typing.

**Next in line, not in the ten:** the pressure synth after the CS-80 (`briefs/burnish.md`), whose place is a two-layer mode in Synth; growl in Wavetable (18 §5.1); the attack-and-body sound of the D-50, which the film tool gives for free once it has layers.

---

## 5. What follows for us

1. **Build one layered instrument.** Plain name, by our rule: **Layer Synth**. "Film Synth" says less about what it does. The search words are film, cinematic, orchestra, pad, hybrid.
2. **Four layers, always the same four jobs:** Ground (low), Body (middle), Air (high), Motion (rhythm or noise). A player then knows where to look in every preset. Omnisphere and the workstations leave this open, and that makes them hard to read [estimate].
3. **Page 1 on Push:** Morph, Dynamics, Brightness, Body, Motion, Attack, Release, Space. **Page 2:** Mode, then the four layer levels, so that sections come and go under the fingers while a chord is held.
4. **Fingers.** Strike: attack. Press: Dynamics, which means louder *and* brighter *and* more players. Slide: Morph for this note. Left and right: vibrato near the start point, bend beyond it. Strip: Dynamics for all. All of it for 15 notes.
5. **Presets.** Aim at 300 in eight groups, not thousands. Every group has two versions: for pads and for plain keys, as Equator2 does.
6. **Order.** Gap 3 and 6 are shared code and serve all 15 instruments. Do them first. Then gap 4 and 5. Then the new tool. Gap 10 and step 1 of gap 2 can run beside it at once.
7. **Try before building.** Make the instrument first as a Rack: four of our tools in parallel, eight macros. Our loader can write Racks. If the Rack already pleases him on the 29th, the tool is worth it. If it does not, we have lost little.
8. **Do not** build an orchestra, a script language, a patch-cord synth, a second sampler, or a copy of any panel.
9. **Names and rights.** All product names stay out. Do not use a composer's name in any preset or shop text. The gathering-chord sound of a cinema trailer is a registered sound mark (13 §6). Free: layers, morphs, vector mixing, resonators, gates, macros, variation by chance [estimate, by age and wide use]. Check first: separate loop points per row.
10. **Code we may study:** the MIT part of the Mutable collection, now with Beads [read, S59], if the name stays out of ours and the notice goes into our credits. Not Vital, Surge XT or anything else under GPL.

---

## 6. Sources

All opened as search summaries on 28 December 2026 [snippet], except where [read] stands.

- S1 https://www.musicradar.com/music-tech/90-percent-of-what-i-do-is-done-on-one-software-synth-hans-zimmer-on-the-synth-plugin-that-hes-been-working-with-for-years-and-still-hasnt-run-out-of-ideas and https://musictech.com/news/music/hans-zimmer-soft-synths/
- S2 https://www.kvraudio.com/interviews/a-kvr-interview-with-hans-zimmer-55982 (resonators, horn and cello) and https://www.bonedo.de/artikel/hans-zimmer-ueber-seinen-lieblings-synthesizer-den-score-von-dune-und-seine-studios/
- S3 https://www.musicradar.com/music-tech/pluginweek-hans-plugin and https://www.gearnews.com/soundtrack-synths/
- S4 https://u-he.com/downloads/manuals/soundsets/zebra2/The-Dark-Zebra-user-guide.pdf and https://www.kvraudio.com/news-print.php?id=19640
- S5 https://u-he.com/products/zebra3/ and https://www.musicradar.com/music-tech/its-been-a-very-long-time-in-the-making-u-he-releases-zebra-3-after-more-than-a-decade-of-development
- S6 https://www.kvraudio.com/product/zebra-by-u-he and https://bedroomproducersblog.com/2015/05/08/u-he-zebra2-review/
- S7 https://synthanatomy.com/2025/10/spectrasonics-omnisphere-3-flagship-synthesizer-plugin.html and https://www.synthtopia.com/content/2025/10/15/spectrasonics-omnisphere-3-is-one-of-the-most-impressive-synthesizers-weve-ever-seen/ (date, price, number of sounds; the summary did not say which page gives 41,405)
- S8 https://www.soundonsound.com/reviews/spectrasonics-omnisphere-3 and https://support.spectrasonics.net/manual/Omnisphere/concepts/all.htm
- S9 https://www.musicradar.com/music-tech/soft-synths/spectrasonics-omnisphere-3-review
- S10 https://blog.imseankim.com/omnisphere-3-review-26000-patches-omni-fx-rack-hardware-profiles-2026/ and https://www.gearnews.com/spectrasonics-omnisphere-3-synth/
- S11 https://www.spectrasonics.net/products/tribute, https://www.spectrasonics.net/artists/epersing.php and https://www.soundonsound.com/reviews/spectrasonics-omnisphere
- S12 https://www.spectrasonics.net/news/news-content.php?id=46
- S13 https://vi-control.net/community/threads/omnisphere-3-how-to-improve-the-new-browser.167319/post-5793863 and https://www.kvraudio.com/forum/viewtopic.php?p=9146403
- S14 https://support.spitfireaudio.com/en/articles/11816031-navigating-the-spitfire-audio-albion-series
- S15 https://www.spitfireaudio.com/en-us/products/albion-one and https://www.kvraudio.com/product/albion-one-by-spitfire-audio
- S16 https://www.soundonsound.com/reviews/spitfire-audio-albion-one and https://musictech.com/2016/02/spitfire-audio-albion-one-review/
- S17 https://www.spitfireaudio.com/edna-earth and https://sonicscoop.com/?p=55106
- S18 https://www.kvraudio.com/product/hans-zimmer-strings-by-spitfire-audio
- S19 https://www.ujam.com/symphonic-elements/
- S20 https://www.native-instruments.com/en/products/nks-partners/projectsam/symphobia-1/ and https://www.musicradar.com/reviews/tech/projectsam-symphobia-197872
- S21 https://www.musictech.com/news/gear/east-west-hollywood-orchestra-opus-edition/ and https://www.soundonsound.com/reviews/eastwest-hollywood-orchestra-opus-edition
- S22 https://www.arturia.com/products/software-instruments/augmented-strings/overview (another shop page says 250 presets)
- S23 https://www.soundonsound.com/reviews/output-analog-strings?amp and https://www.bonedo.de/artikel/output-analog-strings-test/
- S24 https://cdm.link/inside-the-dune-2-score-with-osmose-and-hans-zimmer/ and https://www.synthtopia.com/content/2024/12/26/film-scoring-with-the-expressive-e-osmose/
- S25 https://musicradar.com/music-tech/synths/this-should-have-been-built-100-years-ago-it-may-well-become-the-story-of-21st-century-music-hans-zimmer-on-the-next-gen-synthesizer-he-used-for-the-dune-part-two-score and https://composer.spitfireaudio.com/en/articles/how-hans-zimmers-sonic-experiments-shaped-the-world-of-dune-part-two (partly the maker's own film)
- S26 https://www.expressivee.com/osmose, https://www.soundonsound.com/reviews/expressive-e-osmose?amp and https://engadget.com/expressive-e-osmose-review-a-game-changing-mpe-keyboard-but-a-frustrating-synthesizer-170001300.html
- S27 https://www.kvraudio.com/product/oberon-by-zvork and https://reasonstudios.com/shop/rack-extension/oberon-synthesizer
- S28 https://www.kvraudio.com/product/oberon_by_land_of_cockaigne
- S29 https://www.kvraudio.com/product/oberon-by-wavediggerz
- S30 https://kvraudio.com/product/oberom-by-samplescience
- S31 https://www.gearnews.com/soundtrack-synths-get-that-blockbuster-sound/
- S32 https://musictech.com/news/spitfire-audio-aims-to-elevate-scoring-for-film-tv-and-games-with-kepler-orchestra/
- S33 https://cdm.link/serum-2/ and https://www.kvraudio.com/news/xfer-records-releases-serum-2---free-update-63286
- S34 https://bedroomproducersblog.com/2026/06/10/vital-vs-surge/ and https://vital.audio/
- S35 https://www.arturia.com/products/software-instruments/pigments/update and https://www.synthtopia.com/content/2025/12/16/arturia-pigments-7-a-free-upgrade-adds-new-effects-more/
- S36 https://www.kvraudio.com/news/kilohearts-releases-phase-plant---new-era-synthesis-45203 and https://www.kvraudio.com/forum/viewtopic.php?p=9244446 (version 3 shown, not released as far as I found)
- S37 https://www.musicradar.com/reviews/uvi-falcon-3-review and https://www.bonedo.de/artikel/uvi-falcon-3-test/
- S38 https://www.soundonsound.com/reviews/uhe-diva and https://u-he.com/products/plug-ins/diva/index.html
- S39 https://splice.com/blog/taking-closer-look-lennar-digital-sylenth1-plugin/ and https://www.musicradar.com/reviews/tech/refx-nexus2-173279
- S40 https://www.soundonsound.com/reviews/roli-equator2 and https://www.attackmagazine.com/reviews/gear-software/roli-equator2/
- S41 https://www.spectrasonics.net/products/keyscape
- S42 https://www.soundonsound.com/reviews/modartt-pianoteq-9
- S43 https://www.soundonsound.com/reviews/audio-modeling-swam-string-sections and https://www.soundonsound.com/reviews/audio-modeling-swam-solo-instruments
- S44 https://www.synthtopia.com/content/2018/03/13/iconic-sounds-of-the-e-mu-emulator-ii-sampling-synthesizer/ and https://www.vintagesynth.com/e-mu/emulator-ii
- S45 https://en.wikipedia.org/wiki/Roland_JV-1080 and https://roland.com/products/jv-1080/ ("most recordings" is the maker's claim)
- S46 https://en.wikipedia.com/wiki/Kurzweil_K2000 and https://www.muzines.co.uk/articles/kurzweil-k2000r/2419
- S47 https://en.wikipedia.com/wiki/Korg_KRONOS and https://www.wikiwand.com/en/Korg_OASYS
- S48 https://usa.yamaha.com/products/music_production/synthesizers/montagem/index.html
- S49 https://en.wikipedia.org/wiki/Access_Virus
- S50 https://www.nordkeyboards.com/products/nord-stage-4/specifications/ and https://www.manualslib.com/manual/1279441/Nord-Stage-3.html?page=25
- S51 https://www.synthtopia.com/content/2009/05/22/the-korg-microkorg-the-most-popular-synthesizer-of-all-time/ (unofficial figure) and https://perfectcircuit.com/signal/korg-microkorg-retrospective
- S52 https://www.soundonsound.com/reviews/asm-leviasynth?amp, https://www.synthtopia.com/content/2026/01/19/asm-intros-leviasynth-16-voice-hybrid-synthesizer/ and https://www.synthtopia.com/content/2026/01/27/the-best-new-synths-electronic-music-gear-of-the-2026-namm-show/
- S53 https://www.zzounds.com/item--WDFIRIDIUMMK2 and https://www.soundonsound.com/reviews/waldorf-iridium-keyboard?amp
- S54 https://www.soundonsound.com/reviews/sequential-prophet-x and https://8dio.com/products/prophet-x
- S55 https://www.soundonsound.com/reviews/arturia-polybrute-12 and https://www.arturia.com/products/hardware-synths/polybrute-12/details
- S56 https://www.soundonsound.com/reviews/moog-muse and https://oberheim.com/products/ob-x8/
- S57 https://www.soundonsound.com/reviews/teenage-engineering-op-1-field
- S58 https://www.soundonsound.com/reviews/elektron-digitone-ii and https://www.bonedo.de/artikel/elektron-digitone-ii-test-digitaler-groovebox-fm-synthesizer/
- S59 https://raw.githubusercontent.com/pichenettes/eurorack/master/README.md [read] and https://synthanatomy.com/2026/10/mutable-instruments-beads-is-now-open-source-the-clouds-reinvention.html
- S60 https://midi.org/wp-content/uploads/2025/04/CCRMA-OH24-presentation.pdf and https://docs.cycling74.com/reference/mpeformat
- S61 https://help.ableton.com/hc/en-us/articles/8831904851740 (MPE presets in the quartet packs) and https://www.ableton.com/en/live/compare-editions/ (Orchestral Strings in Standard)
- S62 https://www.soundonsound.com/reviews/korg-wavestate and https://www.soundonsound.com/reviews/korg-modwave
- S63 https://www.redsharknews.com/audio/item/1432-how-does-he-do-this-vangellis-plays-an-entire-orchestral-films-score-live and https://gearspace.com/threads/vangelis-controller.1350680/
- S64 https://bedroomproducersblog.com/2025/11/11/spitfire-symphony-orchestra-discover/ and https://bedroomproducersblog.com/free-vst-plugins/orchestral/
- S65 https://www.soundonsound.com/techniques/dune-hans-zimmer-friends and https://www.thomann.de/blog/en/inspire/the-sounds-of-dune-part-two
- S66 https://mixmag.net/feature/the-10-most-influential-synths-of-all-time, https://www.musicradar.com/news/the-10-greatest-synthesizers-of-all-time-the-machines-that-changed-music and https://www.gearnews.com/best-software-synths-of-2026-synth/
- S67 https://www.musictech.com/features/hans-zimmer-interview/ and https://www.theringer.com/2017/07/20/pop-culture/hans-zimmer-christopher-nolan-scores-dark-knight-inception-dunkirk-ff95a61d4038

Our own files [read]: `Technical/docs/tools.json`, `REBUILD.md`, `DECISIONS.md`, `HYPERPLAN.md`, `KNOWN_FAULTS.md`, `KITS.md`, `evidence/rebuild/2_instruments.md`, `crates/ct-core/src/movement.rs`, the voice constants in `plugins/*/src`, and the NOTES of Vesper, Mist, Rosin, Reed, Vowel, Loom, Sextet, Anvil and Sympathy.

---

## 7. What I could not find out

1. **What he really meant.** Only he can say. Section 1.5 has the ten-second test.
2. **Whether Zimmer uses Omnisphere or Albion in his scores.** I found ties between the companies and him, not a statement of use.
3. **How many sounds Omnisphere 3 has.** 26,000 and 41,405 are both in print.
4. **Patents** on layering, morphing between states, variation by chance, two-stage pressure or separate step rows. No register could be opened.
5. **How these instruments sound beside ours.** Nobody here has heard either.
6. **Whether Live's Racks find the quartet packs** when our loader writes the path, and which packs the owner has.
7. **What Push 3 sends when more than 15 notes are held.** The figure of 15 is the default of the standard, not a test on a Push.
8. **The true load of four layers.** 19 to 25 % is a sum of figures from a busy machine, not a run.
9. **The odds in 1.3** are judgement. The sound-alike numbers come from my own rough table of word sounds; a linguist would do it better.
