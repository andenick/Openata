# 32. An orchestra for a free suite: synthesis or free recordings

Research date 2026-12-28. Question: how can a free, open-source suite offer an orchestra? Part A: free recordings. Part B: synthesis with our own engines. Part C: what follows for us. Builds on report 19 (sections 4 to 6), 30 and 36, and does not repeat them.

## The ten lines that matter most

1. **Two free libraries carry the whole plan.** VSCO 2 Community Edition (3,168 WAV files, 3.2 GB) and VCSL (4,231 files, 6.1 GB) are both CC0, both reachable from here, and both were read file by file for this report [measured]. Every other set is small, needs credit, or has a doubt about its rights.
2. **Those two do not make a full orchestra.** I found no free choir, no horn, trumpet or trombone *section*, no double-bass section, no cor anglais, no legato, and only 2 dynamics in the string sections [measured for the two libraries, searches for the rest].
3. **No recording may be promised for a chord pad without work.** Only 6 of the 7,399 files have a loop mark, and all 6 belong to a piano. A held violin-section note ends after about 12 seconds and needs 1.6 seconds to reach its full level [measured].
4. **Our held string sections already spread like real ones.** A held note of our four-player presets is 9 to 16 cents wide. Recorded sections are 5 to 14 cents wide. Its level flutters by 0.39 to 0.59 against 0.37 to 0.51 [measured]. Nobody has listened yet, and these two numbers do not prove realism.
5. **Our players start too close together.** Real ensemble players are 24 to 50 ms apart (standard deviation) [read, snippet]. Ours are about 8 ms apart at the default setting and 17 ms at the maximum [calculated from the code].
6. **Four players are the threshold.** With 3 players 35 % of listeners say "ensemble", with 4 it is 78 %, with 9 it is 89 % [read]. Strings and voices have 4. Winds and brass stop at 3.
7. **One violin copied is not a section.** Copies of one player failed in a cited test, different violins worked [read]. All our players share one box [read]. Four bodies and four seats per instrument are the most useful change.
8. **Synthesis wins where fingers shape a held sound, recordings win where the first 100 ms decide.** So: strings, choir vowels and brass swells by synthesis; short strings, plucked strings, woodwind solos, timpani, cymbals, gongs, harp and piano as recordings [estimate].
9. **The packs are small enough.** Eight packs come to about 1.25 GB as 16-bit FLAC, between 95 and 200 MB each. One section with 6-second notes and loops needs 23 to 29 MB of memory, inside the 30 MB limit of the Sampler plan [calculated].
10. **Order:** starts, bodies and seats in the engines first (no download, helps every chord). Then the pack tool and one pack, "Orchestral Percussion". Then "Strings", mostly for short notes. Listen after each step. **Say plainly that it is an orchestral colour, not a replacement for an orchestra.**

---

## 0. How to read this

| Mark | Meaning |
|---|---|
| [measured] | I measured it today, or counted it in the files |
| [read] | I opened the source myself |
| [read, second hand] | I read a list or paper that reports it |
| [snippet] | I saw only a search engine's summary. Open the page before you rely on it |
| [memory] | General knowledge, no source opened |
| [estimate] | My judgement |
| [calculated] | Follows from numbers that are given here |

- **Refused by the network:** the sites of Iowa, Philharmonia, FreePats, Berklee, Versilian, SFZ Instruments, archive.org and Zenodo. Everything about them is [snippet], except licence files that also lie on GitHub.
- **The shared search budget ran out near the end.** Three searches did not run: seating plans of orchestras, CC0 sets of East Asian instruments, and the numbers in the paper of Pätynen, Tervo and Lokki.
- **Nobody listened.** All statements about sound come from numbers and papers.
- This is a reading of licence texts, not legal advice.

---

# Part A. Free recordings

## A1. The rule

Three things must be true before a recording ships with us:

1. The licence is CC0, public domain, or as free as that.
2. The licence text comes from the person who made the recording, and we keep a copy.
3. Nothing the maker wrote elsewhere contradicts it.

| Licence | Ship? | Why |
|---|---|---|
| CC0, public domain dedication, Unlicense | Yes | No conditions |
| CC BY | No, the user may load it | Everybody who passes a song project or a pack on must keep the credit |
| CC BY-SA | No | Changed versions must carry the same licence |
| Anything "NC" | No | Our users sell music |
| CC Sampling Plus | No | Forbids passing the whole on for money, and is retired [memory] |
| "Royalty free" | No | Free to use in music. It says nothing about passing on |
| "Not as is" | No | A sampler pack *is* "as is" |

## A2. May ship: the two large sets

### VSCO 2 Community Edition, version 1.1.0

CC0 1.0 [read: licence file]. Reachable through github.com [measured]. 44.1 kHz, stereo, 16 or 24 bit.

| Group | What is in it [measured] | Notes sampled | Dynamics | Takes |
|---|---|---|---|---|
| Violin section | Vibrato sustain 22 files, tremolo 21, short 44, plucked 44 | 11 | 2 | 1; short and plucked 2 |
| Viola section | Sustain 26, tremolo 24, short 48, plucked 46 | 12 to 13 | 2 | same |
| Cello section | Sustain 27, tremolo 25, short 52, plucked 52 | 13 to 14 | 2 | same |
| Double bass | **One player.** Sustain with and without vibrato 26 and 28, short 42, plucked 40, tremolo 16 | 13 to 14 | 2 | |
| Solo violin | Sustain 30, short 60, plucked 44, tremolo 27 | 15 | 2 | |
| Harp | 23 files | 23 | 1 | 1 |
| Horn | **One player.** Sustain 29, short 54, muted 17 | 9 to 11 | up to 4 | short 2 |
| Trumpet | **One player.** Sustain 20, short 66, vibrato 22, two mutes 16 each | 10 to 11 | 2 to 3 | short 2 |
| Tenor trombone | **One player.** Sustain 31, short 56, vibrato 12 | 11 | 3 | |
| Tuba | **One player.** Sustain 23, short 64 | 8 to 9 | 2 to 3 | short 4 |
| Flute, oboe, clarinet, bassoon | One player each: sustain, vibrato for three of them, short notes | about 11 | up to 3 | |
| Piccolo | 10 files only | | | |
| Organ | Loud 32, quiet 32 | | 1 each | |
| Two upright pianos | 79 and 69 files | | | |
| Percussion | Timpani 28 hits and 10 rolls, gongs, cymbals, triangles, snares, bass drums with up to 8 dynamics, marimba, xylophone, glockenspiel, hand drums | | | |

**Problems.** Held notes last about 10 to 12 seconds and have no loop. The violin section needs 1.6 s (middle value) from 10 to 90 % of its level, the cellos 1.0 s [measured]. Played from a pad, that feels late. Mostly every third or fourth key is sampled, so a note is moved by up to two semitones. The violin section goes from G3 to D6 and no higher; its file names are one octave too low [measured]. Report 19 measured a few solo files up to 27 cents out of tune; the section files are clean: middle 0, worst 10 cents [measured].

### VCSL, version 1.2.2-RC

CC0 1.0 [read: licence file]. Reachable [measured]. 4,231 WAV files, 6,149 MB, 44.1 or 48 kHz, 16 or 24 bit, no loop marks at all [measured]. The maker calls version 1 finished and plans a new one [read].

| For an orchestra | What is in it [measured] | Size |
|---|---|---|
| Timpani 2 | 204 hits, 3 dynamics, up to 3 takes, 24 bit | 292 MB |
| Timpani 1 | 30 hits, 10 rolls of about 24 s | 82 MB |
| Bass drum 2 | 30 files with rolls and swells, 5 dynamics | 55 MB |
| Two suspended, two clash cymbals | 63 files, up to 6 dynamics, bowed and swells | 128 MB |
| Gong | 7 files, 5 dynamics, up to 34 s | 31 MB |
| Tubular bells, two sets | 18 and 22 files | 141 MB |
| Vibraphone | Hard, soft, **bowed** (6) | 100 MB |
| Marimba, xylophone, glockenspiel, hand chimes | 30, 48, 18 and 27, 19 files | 134 MB |
| Concert harp | 45 files, 23 notes, up to 4 dynamics | 77 MB |
| Folk harp | 58 files, 29 notes, 2 dynamics | 83 MB |
| Grand piano (Steinway B) | 42 notes, 3 dynamics; pedal down, pedal up, releases; notes up to 42 s | 1,340 MB |
| Pipe organ, Renaissance organ | 65 and 81 files | 291 MB |
| Tenor saxophone, four recorders | 105 and 141 files | 291 MB |
| Wine glasses, rubbed | 4 glasses | 44 MB |

| From around the world | What is in it [measured] |
|---|---|
| Plucked metal tongues | 5 instruments from Kenya, Tanzania, Zimbabwe (2) and Mozambique, 109 files |
| Dan tranh (Vietnam) | 115 files: normal in 3 dynamics, vibrato, tremolo, slides; one channel |
| Balafon | 54 files, only 6 notes, 3 mallets, 3 dynamics |
| Drums | Conga 34, bongos 28, darbuka 20, frame drum 18, cajon 18 |
| Didgeridoo | 12 files |
| Small percussion | Agogo, cabasa, claves, guiro, shakers, slit drum, tambourines, triangles 63 |

**Respect.** A CC0 mark does not tell us whether the players agreed or what the instrument is used for (report 12, section 2.10). Show the place and the real name of the instrument, never "ethnic". Note that the balafon files themselves are named "EthnicXylo".

## A3. May ship: small additions

| Set | Content | Licence | Note |
|---|---|---|---|
| Meta Open Sound | Upright piano, 88 keys, 4 dynamics, 352 files; nylon guitar 348; steel guitar 375; electric bass 156; 24 bit, 48 kHz | CC0 [read] | The best keyboard coverage. Its neighbour, the Oculus Audio Pack, is CC BY |
| Steel drum (J. Learman) | 24 notes, 5 dynamics, 44 MB FLAC, made in Trinidad | Unlicense, public domain [read] | |
| FreePats upright piano KW | One piano | CC0 [read] | |
| FreePats World and Rare Percussion | Cajon, darbuka, claves, maracas and others | CC0 [snippet] | Part of it is VCSL again |
| Double bass (D. Smolken) | One player, 1958 instrument | CC0 file [read]; another site says "royalty-free" [read] | One sentence from the author would settle it. **Corrects report 19 section 5.3:** the licence file exists |
| Virtuosity Drums | Drum kit, 1.1 GB | CC0 [read earlier, report 19] | |

**Correction to report 19.** Etherealwinds Harp II CE is listed there as probably CC0. Two sites say **CC BY 4.0** [snippet]. It moves to "the user may load it".

## A4. Ask first

One friendly letter each. Until an answer is there, do not ship.

| Set | What is missing |
|---|---|
| University of Iowa instrument samples | About 20 orchestral instruments, three dynamics, mostly recorded without a room. "Freely available without any restrictions on their use since 1997" [snippet]. That is a sentence, not a licence. A reply "yes, also as part of a sampler pack" is enough. **The most valuable letter:** recordings without a room can be placed on our stage |
| Karoryfer sets (tuba, saxophones, five Ghanaian drums and others) | CC0 file beside a README that says "royalty-free, copyright" [read earlier] |
| Splendid Grand Piano, 256 MB | "Released as public domain in early 2000 by Akai company" [read]. No proof beside it |
| Steel drum (M. Kastendieck) | No licence file in the repository [measured: not found]; "public domain" in a list [read, second hand] |
| SM Drums, 2.2 GB | The author gives up his rights in a forum post [snippet] |
| Musopen orchestra recordings | Whole pieces by a professional orchestra, marked public domain [snippet]. Not samples. An idea for grains and hits, only with proof for each file |

## A5. Not for shipping, but the user may load it

The guide may name these. Our Sampler should open them if their file format allows it.

| Set | Content | Terms |
|---|---|---|
| KBH Real and Swelling Choirs | **The only free choir with several files that I found** | CC BY 4.0, by a forum report [snippet] |
| Salamander Grand | Large grand piano | CC BY 3.0 [snippet] |
| Etherealwinds Harp II CE | Lever harp, 2 dynamics, 2 takes | CC BY 4.0 [snippet] |
| Mridangam Stroke Dataset | About 7,000 single strokes of the South Indian drum, 10 stroke names, 6 tunings | CC BY 3.0 [snippet]; one copy has its own terms |
| Berklee Intersectional Soundbox Archive | Erhu, tar, quena, frame drums, riq, davul | CC BY [snippet] |
| Virtual Playing Orchestra, 618 MB | A complete sketch orchestra | Mixed: Sampling Plus, BY-SA, Iowa and others [snippet] |
| Sonatina Symphonic Orchestra, 1.4 GB | Sections, also a choir | Sampling Plus; the author is unsure of some origins [read earlier] |
| FluidR3, MuseScore General, GeneralUser GS | General MIDI banks | MIT or own terms. The author of GeneralUser GS "cannot be 100 % sure" where all samples came from [read] |
| TinySOL | 2,913 notes, 14 instruments | CC BY 4.0 on Zenodo, "non-commercial" in the paper [snippet]. **Use it only for measuring** |
| Choir research sets | Single singers of a choir, for study | Licences not confirmed. Only for measuring |

## A6. Never

| Set | Why |
|---|---|
| Philharmonia samples | "Must not be sold or made available 'as is' (i.e. as samples or as a sampler instrument)" [snippet]. A copy on GitHub claims another licence. That claim does not help us |
| Total Composure Orchestra | Says "only public domain samples" but names no sources [snippet] |
| Free products of sample companies (BBC SO Discover, LABS and others) | Free of charge, not free to pass on [memory; the search found the user terms but not the exact sentence] |
| Pianobook | Terms forbid passing on (report 19) |
| Freesound in bulk | Each file has its own licence. Single CC0 files only after a check |

## A7. The holes

| Missing | What I found | What we do |
|---|---|---|
| Choir | One search for a CC0 choir with several notes: nothing. One list names a CC0 "Choir Aahs", without a link that I could confirm | Voice Synth, or record our own singers |
| Brass sections | Only solo players in VSCO | Winds & Brass with more players |
| Double-bass section | One player | Bowed string engine, or the solo bass with a synthetic group |
| Legato | None | Synthesis: a slide between overlapping notes is what a string model does by itself |
| More than 2 dynamics in strings | None | Synthesis on top, driven by pressure |
| Koto, erhu, taiko, sitar, santur | No CC0 set found. The last search did not run | Plucked string engine with honest names; user packs |

---

# Part B. Synthesis

## B1. What makes a section, in numbers

| What | Measured in real players | Source |
|---|---|---|
| **How many** | Listeners who say "ensemble", with near microphones: 1 player 4 %, 2: 13 %, 3: 35 %, 4: 78 %, 6: 74 %, 9: 89 % (54 people). They guess nine violins as about five | [S1, read] |
| **Pitch, violins** | Spread between players per note (standard deviation): 4 players 3.7 to 8.6 cents, 9 players 5.1 to 13.5 cents | [S1, read] |
| **Pitch, choir** | 20 to 26 cents from moment to moment, 4 singers per part | [S2, read] |
| **Pitch, what people like** | 0 to 5 cents between the mean pitches of singers, tolerated up to 14 | [S5, snippet] |
| **Starts, trios** | 30 to 50 ms between players (standard deviation); recorders 30, reeds 37, strings 37 and 49. Tighter in quick music. Up to 100 ms and more passes unnoticed | [S3, read] |
| **Starts, string quartets** | 24 and 28 ms at a quick tempo | [S4, snippet] |
| **Starts and ends, choir** | First to last of four singers: 93 to 134 ms | [S6, read] |
| **Which matters most** | Made from one voice, score 1 to 5: timing and voice 2.3; pitch and voice 2.6; pitch and timing 3.0; all three 3.2 (17 people) | [S6, read] |
| **Different instruments** | One violinist recorded several times failed as an ensemble. Different violins worked better | [S1, read, second hand] |
| **Vibrato** | Soloists: 6.6 Hz, 63 cents wide. Typical 30 cents. No figure for the spread within a section found | [S7, snippet] |
| **Room and seats** | Sound needs 3 ms per metre [read, S3]. Wide microphones raise "ensemble", one far pick-up lowers it: with 4 players 78 % near, 40 % far | [S1, read] |

**In plain words.** A section is at least four different instruments, that start at different moments, disagree a little about pitch, and sit in different places. Pitch *and* time are both needed. More than four are hardly counted, so more players per note buy little.

A usual string section has 16, 14, 12, 10 and 8 players [memory]. We do not need them. In a chord of five notes with four players each, 20 strings already play.

## B2. What our engines do today

| Engine, tool | As a section | Spread at the default setting [read, calculated] | Cost [read] |
|---|---|---|---|
| **rosin**, Strings: Bowed | 1 to 4 players per note, 8 notes | Fixed pitch 2.3 cents (5.2 at most); starts 2 to 20 ms; vibrato rate ±6 %; **one shared box** | 7.3 % of a core for 32 strings |
| **reed**, Winds & Brass | 1 to 3 players, 8 notes | Fixed pitch 2.1 cents; starts 1 to 12 ms | 10.2 % for 24 players |
| **vowel**, Voice Synth | 1 to 4 singers, 8 notes, throat length ±2 % | Fixed pitch 2.5 cents, wander on top; starts 2 to 24 ms | 9.6 % for 32 singers |
| **hearth**, String Machine | Not players: one moving ensemble effect. Any chord up to 32 keys | None needed | 3.1 % |
| **anvil**, **bowl**, Bells & Mallets | Struck and bowed solo bodies | Not a section | 3.4 to 4.4 % |
| **zither**, Strings: Plucked | Harp and lute colours, 14 strings ring along | Two strings per note | Not looked up |
| **mist**, **hollow**, Texture Synth | Clouds and beds under a section | Grains spread in time and pitch | Not looked up |
| **places**, Reverb: Rooms | One room for everything. Ten rooms, 0.5 to 6 s, no delay | **No seats** | 1.9 to 2.5 % |

Report 36 has the load for large chords. Strings and voices are among the seven dearest engines there.

## B3. Measurement: recorded sections against ours

**How.** From VSCO I took all held notes of the three sections and the solos. From our side every preset of four engines, played by our evaluation program. It holds the chord C G C E three times. In both I looked at single overtones in 1.4 seconds of held sound, ±45 cents around each. Two numbers: *width* in cents (how far the energy spreads around the pitch) and *flutter* (how much the level of one overtone moves; one steady tone gives 0, very many independent players give 0.52). For our chords only overtones 3 and 7 of the G are free of the other notes.

| Sound | Width, middle (10 to 90 %) | Flutter | Left-right likeness, 200 to 1,000 Hz |
|---|---|---|---|
| Recorded violin section, 22 notes | 9.2 (6.6 to 11.6) | 0.48 (0.41 to 0.51) | 0.01 |
| Recorded viola section, 26 | 9.3 (5.1 to 14.4) | 0.46 (0.37 to 0.51) | 0.68 |
| Recorded cello section, 27 | 10.6 (4.5 to 14.2) | 0.46 (0.40 to 0.50) | 0.44 |
| Recorded solo violin, vibrato, 30 | 8.2 (4.3 to 15.4) | 0.42 (0.31 to 0.52) | 0.21 |
| Recorded solo double bass, 26 | 4.5 | 0.20 | 0.12 |
| Ours: The whole section breathes, 4 players | 15.1 | 0.43 | 0.29 |
| Ours: Swell every two bars, 4 | 15.5 | 0.59 | 0.46 |
| Ours: Low ceiling, heavy bows, 4 | 8.8 | 0.39 | 0.53 |
| Ours: Cloud under ten fingers, 4 | 10.4 | 0.47 | 0.26 |
| Ours: Horn section, 3 | 5.9 | 0.44 | 0.71 |
| Ours: Far-off horns, 3 | 3.2 | 0.44 | 0.50 |
| Ours: Evening choir | 17.1 | 0.48 | 0.75 |
| Ours: Men at low tide, 4 | 10.1 | 0.48 | 0.85 |
| **Check:** Straight as organ pipes (no spread, no vibrato) | 1.0 | 0.02 | 0.98 |
| **Check:** Robot monk | 0.9 | 0.03 | 0.94 |

All [measured].

**What it says.**
- The held sound of four strings is as wide and as lively as the recorded sections. No bigger detune is needed there. I had expected the opposite from B1.
- The choir is more alike left and right than the recorded string sections: 0.71 to 0.87 against 0.01 to 0.68. It is too narrow.
- The brass is narrow in pitch, because its vibrato is small. I have no recorded brass section to compare it with.

**What it does not say.** One solo violin with vibrato reads almost like a section (8.2 and 0.42). So these numbers can reject a bad section, but they cannot prove a good one. Our numbers come from one key, the recorded ones from the whole range. A first run with a wider window was wrong, because the other notes of the chord fell into it. The two checks showed that, and the table holds the corrected run.

**Short notes** [measured, 10 to 90 % of the level]:

| Recorded | ms | Ours | ms |
|---|---|---|---|
| Violin section, short | 106 (67 to 158) | Short and hard | 15 |
| Cello section, short | 72 (42 to 108) | Small room, short bows | 21 |
| Cello section, plucked | 55 | Bouncing bow | 36 |

Our short bows start 3 to 7 times faster than a recorded section. That is the lateness of the players and the room. It is audible as "a synth" [estimate]. The two sides played different notes, so read the factor as a direction, not as an exact value.

## B4. Where synthesis convinces and where it does not

No listening test that compares synthetic and recorded orchestral sections turned up. This table is my judgement [estimate], backed where noted.

| Task | Synthesis | Recordings |
|---|---|---|
| Held string chord that swells under each finger | **Better.** Pressure moves the bow itself. Two recorded dynamics can only be faded | Good for one level |
| Slides, vibrato and growth by finger | **Better.** Praised in a review of a commercial modelled section [snippet, S8] | No legato in the free sets |
| Tremolo and slow beds | Good, exists | Good |
| Choir on vowels, far away | Good | Nothing free |
| Choir with words, near | Bad | Nothing free |
| Quiet, dark brass swell | Good | Solo players only |
| Loud brass, near | Doubtful: no breaks between registers, a filter for a mute [read] | Better, but solo |
| Solo violin, oboe, flute, near | Bad without listening work. The ear knows them too well | **Better** |
| Short and plucked strings | Short: too fast today. Plucked: missing | **Better** |
| Timpani, gongs, cymbals, snares | Tuned bodies good; cymbals and rolls weak | **Better** |
| Harp, piano | Harp colour yes, a real harp or grand no | **Better** |
| New sounds: bowed metal, frozen choir, strings made of glass | **Only here** | |

A company that sells modelled string sections uses the same small number: 4 to 6 violins, 3 to 5 lower strings for one part. It builds large orchestras from several such groups, plays **one note per instance**, and asks for a 2.5 GHz computer with four cores for one instance [snippet, S8, S9]. We play eight notes with four strings each in 7.3 % of one core. That is our advantage: chords under ten fingers. It also means that our single string is simpler.

---

# Part C. What follows for us

## C1. The decision

**Three parts, one stage.**

1. **Ships inside, all synthesis.** String, brass, wind and choir sections, bells, harp-like plucks, beds. No download, no licence question, every finger shapes its own note.
2. **Optional packs, all CC0.** For what synthesis does badly. Loaded by Sampler. Nothing is downloaded without a click.
3. **The user's own.** Report 30 found that Live 12 Standard includes orchestral strings. Racks may point to what the user owns.

**No separate "Orchestra" tool.** The Layer Synth of report 30 is the place where Ground, Body, Air and Motion come together. "Orchestral" is a preset group there and in Strings, Winds & Brass, Voice Synth and Sampler. That is an assumption, it follows the owner's wish for "a grand orchestral synth" and the rule of plain names.

**Attack and body.** The strongest single idea: a recorded start of 0.2 to 0.4 s, then a synthetic held sound that follows the finger. The recording gives the first moment, the model gives the life. Join them over 80 to 150 ms, equal in level within 1 dB and in pitch within 3 cents [estimate].

**What we say about it.** "Orchestral colours that you can play with your fingers." Not "a realistic orchestra".

## C2. Changes in the engines

| # | Change | Number | Where | Why |
|---|---|---|---|---|
| 1 | Later players | First player at once, so the pad answers at once. Others 5 to 60 ms late at the default. Harder strokes: half of that | rosin, reed, vowel | B1: 24 to 50 ms real, about 8 ms ours |
| 2 | Lateness follows the attack | Largest lateness is a third of the attack time, but never below 30 ms and never above 90 ms | same | Slow starts allow a wide spread, short notes do not [read, S3] |
| 3 | Players also **stop** apart | 10 to 60 ms | same | Choir ends spread like starts [read, S6] |
| 4 | **Four chairs** | Chair 1 to 4, each with its own body, tuning habit, vibrato speed and seat. Player *n* of **every** note sits on chair *n*. So four bodies in all, not four per note | rosin first, then vowel (throat) and reed (bell) | One shared box today. The cost is fixed: 112 resonances instead of 28 |
| 5 | **Seats** | Per chair: own delay left and right (0 to 12 ms), own share of the room, two or three early echoes, distance 3 to 12 m | shared, in `ct-dsp`; Rooms may use it too | Spread by place, not only by pan |
| 6 | Players by chord size | At most 32 players sound: up to 8 notes four each, 9 to 10 notes three, 11 to 16 two, more notes one. Notes that already sound keep theirs | shared voice pool of report 36 | Keeps the load near today's value. More than four are not counted by the ear |
| 7 | Fourth brass player | 3 to 4 | reed | 35 against 78 % "ensemble". Costs a third more; needs report 36 first |
| 8 | Wider choir | Left-right likeness from 0.75 to below 0.6 | vowel | B3 |
| 9 | **Leave the held pitch spread alone** | 2.3 cents fixed plus wander and vibrato | rosin | B3 shows it is enough |
| 10 | Plucked section | Several players of the plucked engine with the chairs of the bowed one | Strings | Missing today, and typical film music |

**Bodies from facts.** The box of rosin was placed by hand [read]. The CC0 solo violin, solo bass and cello section can be measured, and the four chairs set from the results. The licence allows it, and no recording has to ship for it. That works without the Sampler.

**Tests.** (a) The two checks of B3 stay at width below 2 cents and flutter below 0.05. (b) Four players: width 5 to 15 cents, flutter 0.37 to 0.6. (c) Starts: standard deviation between players 20 to 40 ms for slow, 8 to 20 ms for short notes. (d) First sound within 5 ms of the key. (e) Load of 8 pressed notes at most 9 % mean. (f) 32 moving notes as in report 36. (g) A blind comparison with the VSCO sections. No preset is called "section" or "ensemble" before a person has heard it.

## C3. The packs

Sizes are calculated from the real file lists, 16-bit FLAC, long notes shortened to 12 s (piano and gongs longer). FLAC came to 27 to 42 % of a 16-bit file and 11 to 24 % of a 24-bit file, on 58 string files [measured]. I used the upper ends, 42 and 24 %. Choosing fewer takes makes them smaller.

| Pack | From | Files | Size | Wave |
|---|---|---|---|---|
| **Orchestral Percussion**: timpani, bass drum, cymbals, gongs | VCSL, VSCO | about 340 | 200 MB | 1 |
| **Strings**: three sections, solo bass; short, plucked, tremolo, held | VSCO | 474 | 165 MB | 1 |
| **Harp and Tuned Percussion** | VCSL | 335 | 180 MB | 2 |
| **Woodwinds** (solo) | VSCO | 380 | 115 MB | 2 |
| **Brass** (solo, one per chair) | VSCO | 426 | 130 MB | 2 |
| **Grand Piano** | VCSL, pedal-down notes; or the Meta upright | 126 | 185 MB | 2 |
| **World Percussion and Plucked** | VCSL 135 MB, steel drum 44 MB | about 640 and the drum | 180 MB | 3 |
| **Organ** | VCSL | 146 | 95 MB | 3 |
| Together | | | **about 1,250 MB** | |

This refines the shelf of report 19 (section 5.6): its "Sketch orchestra" of 150 MB becomes Strings, Woodwinds and Brass with 410 MB. For people with little space, one **Sketch** pack of about 60 MB makes sense: short strings, one timpani layer, one cymbal swell, one gong.

**Format.**
- FLAC, 44.1 or 48 kHz as recorded, 16 bit. Keep 24 bit only where a long quiet end needs it (gongs, piano).
- One small text index per pack: key, dynamic, take, start, loop, gain, tuning, kind of note, source file, checksum. Add `licence` and `source` **for every file**.
- Release files of a separate content repository. Never in Git. One pack is one file, far below the 2 GiB limit [snippet, report 19].
- Every pack also opens by hand from a file, without a network.
- Reading other people's SFZ files: the small set of about 50 commands from report 19. This opens the sets of A5 for the user.

**Memory.** One section, 22 to 27 notes of 6 s with a loop, stereo, 16 bit: 23 to 29 MB [calculated]. It fits the 30 MB of the Sampler plan **only** if one kind of note is loaded at a time and notes are cut to 6 s plus loop. The piano (126 notes of up to 42 s) does not fit. It needs reading from disk while playing. So the piano comes later than the strings.

**Work per pack.**
1. Cut the start: 2 ms before the sound. For held notes also skip the slow swell of 1 to 1.6 s and give its level back by an envelope.
2. Store the tuning error, do not resample.
3. Set loops of 1 to 3 s, at least 80 % of them by the program, the rest by hand.
4. Even out the levels: report 19 found 32 dB between the harp strings.
5. Listen to every note once: 474 files of 6 s are 47 minutes.

## C4. Order of work

| Step | What | Needs | Done when |
|---|---|---|---|
| 1 | Lateness, ends, chairs and seats in rosin; measure the bodies from the CC0 files | Nothing new | Tests a to e pass |
| 2 | The same in vowel and reed; wider choir | Step 1 | Same tests |
| 3 | Shared voice pool with players by chord size | Report 36 | 32 notes in the load limit |
| 4 | 24 orchestral presets for pads: 8 strings, 6 choir, 6 brass and winds, 4 whole-orchestra Racks from our own tools | Steps 1 to 2 | Heard by the owner on a Push |
| 5 | Pack tool (`ct-pack`) and index; pack **Orchestral Percussion**. No loops and hardly any tuning, so it tests the path with the least work | Sampler step 1 (files) | Loads in 0.5 s, wrong checksum refused |
| 6 | Pack **Strings**, first short and plucked, then held notes with loops | Step 5 | Blind test against the raw files |
| 7 | Recorded start with synthetic body, in Layer Synth | Steps 1, 6 | One preset that beats both parts alone |
| 8 | The remaining packs; disk reading; piano | Step 6 | |
| 9 | Letters: Iowa, Karoryfer, D. Smolken, Akai piano | The owner sends them | Written answers stored |

Steps 1 to 4 need no download and no Sampler. They can begin at once.

**Our own recordings.** The holes in A7 are small jobs: one afternoon with 4 to 8 singers (three vowels, two dynamics, every third key) [estimate] gives the CC0 choir that I could not find. The same for three horns. Written consent, payment and names of the players belong to it (report 19, section 5.5).

## C5. Assumptions

- "Orchestra" means colours for chords and film music, not a mock-up of a score.
- CC BY sets do not ship, although the licence would allow it with credit. This follows the rule in REBUILD.md section 7 ("released without conditions").
- Sampler is built as planned; Layer Synth is accepted.
- The owner writes letters and publishes packs. No program and no agent does that.
- The names of recording projects stand in credits and documents, never in the names of packs or presets.

## C6. What I am unsure about

1. **Whether it sounds right.** Everything here is numbers. The solo violin shows how little two numbers prove.
2. **The start times of real string sections.** My figures come from trios, quartets and small choirs, not from ten violins that follow a leader. Real sections may be tighter or looser.
3. **How late feels late on a pad.** The first player starts at once, so it should feel direct. Only a person with a Push can tell.
4. **The cost of four chairs and seats.** I estimate 1 to 2 % of a core. Nobody has measured it.
5. **Whether recorded start and synthetic body join without a seam.** It is an old idea and works in many products [memory]. With our engines it is untested.
6. **Sets that I could only see through search summaries**, above all Iowa, SM Drums, FreePats percussion and the KBH choir.
7. **Whether a CC0 choir exists after all.** One list names one. I could not find it.
8. **The CC0 marks themselves.** We trust the makers. VSCO and VCSL are by the same small studio, so a doubt about one would touch both.
9. **Pack sizes**, about ±25 %. The FLAC values come from string files only.

---

## Sources

**Papers**
- S1 Ioannou and Kob, how many violins make an ensemble, ISMA 2019: https://www.pub.dega-akustik.de/ISMA2019/data/articles/000093.pdf [read]
- S2 Cuesta and others, unison choir, 2019: https://arxiv.org/pdf/1904.05086 [read]
- S3 Rasch, synchronisation in ensembles, 1979 (Dutch): https://publications.tno.nl/publication/34637177/fvRTQS/rasch1979synchronisatie.pdf [read]
- S4 Wing and others, string quartets, 2014 [snippet]
- S5 Ternström, scatter in choirs, 1993 [snippet, and reported in S2]
- S6 Chandna, Cuesta, Gómez, unison singing from one voice, 2020: https://arxiv.org/pdf/2009.09875 [read]
- S7 Vibrato of violin soloists; Fletcher and Sanders [snippet]
- Pätynen, Tervo, Lokki, a violin section made from one recording, 2011; thesis https://core.ac.uk/download/80704016.pdf [snippet; the file did not open. The method uses mostly measured time differences]

**Products, for comparison only**
- S8 https://www.soundonsound.com/reviews/audio-modeling-swam-string-sections [snippet]
- S9 https://kb.audiomodeling.com/en/c/known-issues and https://kb.audiomodeling.com/en/swam-string-sections/swam-string-sections---release-notes [snippet]

**Recordings and licences**
- https://github.com/sgossner/VSCO-2-CE and https://github.com/sgossner/VCSL [read, files measured]
- https://github.com/facebookincubator/Meta-open-sound [read]
- https://github.com/sfzinstruments/dsmolken.double-bass, https://github.com/sfzinstruments/jlearman.SteelDrum, https://github.com/sfzinstruments/Kastendieck.SteelDrum, https://github.com/sfzinstruments/SplendidGrandPiano [read]
- https://github.com/smpldsnds (list of free sample sets) [read]; https://github.com/hcsrtg/libre-instrument-audio-database (list, 71 of 128 General MIDI sounds with free audio) [read]
- https://github.com/sfzinstruments/Discord-SFZ-GM-Bank [read: every instrument has its own licence]
- https://scancode-licensedb.aboutcode.org/generaluser-gs-2.0.LICENSE [read]
- https://theremin.music.uiowa.edu/, https://philharmonia.co.uk/audio-sound-samples/, https://freepats.zenvoid.org/Percussion/world-and-rare-percussion.html, https://remix.berklee.edu/bisa/, https://versilian-studios.com/etherealwinds-harp/, https://musical-artifacts.com/artifacts/387, https://archive.org/details/TheTotalComposureOrchestraV1.0, https://sfzinstruments.github.io/drums/sm_drums, https://zenodo.org/records/4068196, https://zenodo.org/record/3685367, https://os.zynthian.org/factory_sfz/Other/VPO3-perf/Documentation/license.htm, https://commons.wikimedia.org/wiki/Category:Musopen_Kickstarter_Project [all snippet]

**Our own files:** `Technical/plugins/rosin`, `reed`, `vowel`, `hearth`, `anvil`, `bowl`, `zither`, `places` (NOTES.md and code), `Technical/docs/REBUILD.md`, `DECISIONS.md`, `KNOWN_FAULTS.md`, `tools.json`, reports 11, 12, 19, 30, 36 [read]
