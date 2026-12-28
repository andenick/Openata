# 19. Komplete, the sampled side: samplers, pianos, guitars, orchestras, drummers, cinematic and world instruments

Research date 2026-12-28. Builds on 08 to 17 and does not repeat them. The synthesisers and effects of Komplete, and the iZotope range, belong to other reports.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I opened the source itself |
| [snippet] | I only saw a search engine's summary of the page. Read the page before you code a number from it |
| [memory] | Background knowledge, no source opened |
| [repo] | Read in our own code or documents |
| [measured] | I downloaded the file and measured it (method in 6.4) |
| [calc] | My calculation from the facts next to it |
| [judgement] | My opinion |

**Access.** The network refused `www.native-instruments.com`, `zenodo.org`, `archive.org`, `huggingface.co` and the listing pages of `github.com`. I did not work around that. So **every statement about a commercial product here is [snippet]**: nobody opened a product, a manual or a full review for this report. Licences of open recordings are mostly [read], because `raw.githubusercontent.com` was allowed.

Nothing was built. Nothing was judged by ear.

**Checked on 28 December 2026** by a second reader: every licence file named in 5.1 and most in 5.2 opened again, plus the READMEs beside them. Changes carry `CORRECTED:`. The one that matters is at the top of 5.1: most sets of one author need his word before we pass them on.

---

## 1. Conclusions first

1. **The list has 139 sampled products** [calc from S1, S2]. Most are the same few ideas with different recordings. They reduce to eleven groups and about nine jobs.
2. **We cannot replicate them, and should say so.** Their value is mostly tens of gigabytes of recorded players. What we can offer openly is the *function*: playable instruments with real expression, editable patterns, tension, risers, and a small honest set of free recordings.
3. **Should we build an open sampler? No. Should we build a sample player? Yes, a narrow one.** Free samplers exist already (section 4). What does not exist, as far as I found, is a small set of cleaned free recordings that answers to pressure, slide and tuning on every note. Build one shared engine (`ct-sample`) and one plugin, working name **Attic**. No scripting, no copy of the big sampler.
4. **The same engine pays three times.** Snapshot (report 09), Offcut (report 10) and Attic need the same zone player, file decoder and background loader. Build it once.
5. **The most useful thing in this field needs no samples at all.** The loudest complaint about the session guitarists is that their patterns cannot be edited, and that odd metres and triplets are scarce [snippet, S7]. A Max for Live MIDI player, working name **Accomplice**, answers that, and can also run on Push 3 standalone, where no plugin can [repo, report 01].
6. **Two cinematic gaps deserve plugins:** a crowd of many light players that gathers into chords (**Throng**), and a riser and hit engine whose peak lands exactly on the beat (**Landfall**). Both are pure synthesis.
7. **Real acoustic kits need recordings.** Even a rival product built on drum modelling uses samples for its hi-hats and cymbals [snippet, S17], and cymbals are Rudiment's weakest part [repo]. Public domain kits exist. Working name **Backroom**.
8. **Refuse three things:** a full orchestra with recorded legato, a choir that sings words, and packs of traditional instruments made without the players.
9. **Free recordings are good enough for a start, but not as they come.** In 35 files I measured, notes were up to about 25 cents out, no file carried a loop mark, and soft violin notes took 1 to 2 seconds to swell to half their peak [measured]. Every pack needs a conversion step that tunes, levels, trims and loops.
10. **Recordings never go into Git.** They are files on a release page, listed in a small index with size, licence and SHA-256. The release page has no limit on total size or traffic [read, H1]; Git's large file storage counts every download against the owner [read, H2].
11. **This is a good moment for an open alternative.** The maker entered preliminary insolvency in January 2026, and a buyer signed in May 2026 [snippet, S4]. CORRECTED (brought up to date): the sale to inMusic closed on 30 June 2026; iZotope went to Boris FX on 2 July, Brainworx and Plugin Alliance back to their founder on 15 July [snippet, links in 18, N3]. Content that nobody can switch off is a real argument. Say it without gloating.

### 1.1 Ranked build list

Value and effort run from 1 to 10. My judgement.

| # | Build | Kind | Value | Effort | Why here |
|---|---|---|---|---|---|
| 1 | **Accomplice** | Max for Live device | 9 | 6 | Needs nothing else. Gives life to Zither, Rosin, Palm, and to Fret later |
| 2 | `ct-sample` and saved plugin-owned state | framework | 9 | 7 | Unblocks 3, 5, Snapshot and Offcut |
| 3 | **Attic** | new plugin | 9 | 6 more | The answer to "I need a real piano, cello, kit" |
| 4 | **Landfall** | new plugin | 7 | 4 | Small, no dependencies, a clear complaint to answer |
| 5 | **Backroom** | new plugin on the same engine | 8 | 5 more | Needs separate outputs (report 10, rank 3) |
| 6 | **Throng** | new plugin | 8 | 6 | Covers about eight cinematic products |
| 7 | Rosin: sections, harmonics, plucks, short bows | extension | 8 | 6 | Strings are the most used orchestral family |
| 8 | Vowel: syllables and soft consonants | extension | 7 | 6 | Fault first: output protection |
| 9 | Reed: brass section, overblow, real mute | extension | 7 | 6 | |
| 10 | Anvil and Palm tables, kits for keys and beats | presets | 6 | 3 | Covers the Play Series and the Kinetic pair |

Not repeated here, but they decide this field: **Parlour** (piano, report 11), **Fret** (guitar and bass, report 12), **Quill** and **Bellows** (report 11), **Dimple** (report 12).

---

## 2. The honest verdict per group

| Group | Products | Can modelling do it? | Needs recordings? | Decision |
|---|---|---|---|---|
| Sampler | 1 | Not applicable | It *is* the recordings | Narrow player, open formats |
| Acoustic pianos | 8 | Partly: felt, upright, prepared, in a mix. Not a bare concert grand | For the exposed grand | Parlour, plus one recorded grand as an optional pack |
| Electric pianos, organs | 8 | **Yes.** The oldest success of modelling | No | Covered by Tine and Drawbar; Quill for the struck and plucked string |
| Guitars | 12 | Picked and electric: yes. Open strummed steel strings: partly | For strummed acoustic | Fret plus Accomplice |
| Basses | 5 | Electric: yes. Upright: partly | Optional | Fret plus Walker and Accomplice; free bass packs |
| Drums and percussion | 19 | Skins and electronic: yes. Cymbals and rooms: no | **Yes** for acoustic kits | Backroom; Rudiment and Offcut for beats |
| Pop strings and horns | 3 | Section pads and stabs: yes | For exposed lines | Extend Rosin and Reed |
| Orchestra and choir | 17 | Expressive solo lines: partly. Full sections at every dynamic: no | **Yes, very many** | Sketch pack only. Refuse the rest |
| Cinematic and hybrid | 31 | **Mostly yes.** The result is processed anyway | About six need real players | Throng, Landfall, kits |
| Play Series | 28 | **Yes** | No | Presets and kits |
| World | 7 | Single instruments: yes. The ensemble feel: no | Only with the players' agreement | Physical models with respect rules |
| **Sum** | **139** | | | |

**What modelling does better** [judgement]: it bends and swells inside a note, never repeats a take, follows any tuning, loads at once and needs no disk.
**What recordings do better:** the first 50 milliseconds, the room, cymbals, human ensemble spread, and trust. People recognise a real cello at once.

---

## 3. Every product

139 products in 50 rows. Grouped names are near-identical in function: only the recorded instrument or the style differs. The names come from the maker's comparison tables and a dealer's list [snippet, S1, S2]. "Ours" is [repo]; "Do" is [judgement]. **A cell with a star (*) is background knowledge [memory], not research.** "Not found" means I found no source.

### 3.1 The sampler (1)

| Product | What it does | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Kontakt 8**, its free Player, the factory library (about 1,000 instruments), the Leap loop packs (12 with the sampler, 20 in the bundle) and tools for chords and phrases [S1, S5, S32] | Plays and edits multisampled instruments; scripts give each its own panel | The standard: nearly every library needs it. Large templates load well | Upgrade price; "worked much like" older versions; heavy; panels do not scale; the free Player stops after 15 minutes with libraries that are not licensed for it | Zones by key and velocity, round robin, groups, disk streaming, scripts, a spectral filter that morphs between dynamics [S6] | No sample input anywhere; the framework cannot save a file path | **New plugin Attic**, narrow. Chords and phrases: covered by One Key, Rake, Rungs, plus Accomplice |

### 3.2 Pianos and keys (16)

| Products | What they do | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Noire** | Concert grand, normal and with felt; a "particles" engine makes rhythms from the notes [S9] | Dark tone, the particles | Large | About 22 velocity layers, 16 GB, plus delays and grains | No piano | Parlour (11); particles = Parlour into Cloudbank or Scatter, as a kit |
| **The Grandeur, The Maverick, The Gentleman, The Giant, Alicia's Keys, Claire** | Four grands, one upright, one very tall upright | A sensible choice per style * | Static next to newer pianos *; no reviews found for The Giant and Claire | Many velocity layers, resonance, noises | No piano | Parlour bodies; one recorded grand as a pack |
| **Una Corda** | One string per key; pure, felt or cotton [S10] | Character; a control for every noise | Narrow by design * | Three recorded preparations, noise layers | Tine is not a piano | Parlour, body "one string" |
| **Electric Keys: Diamond, Jade, Phoenix, Teak, Ember, Moonshell; Alicia's Electric Keys** | Seven electric pianos: tine, reed, felt hammer, and a struck-string clavichord type [S28] | Condition of the instruments, effects * | Not found | Velocity layers plus amp and effects * | Tine models tine, reed and pickup | **Covered.** Add Tine tables and Quill (11). Presets by feel: felt, bark, glass |
| **Vintage Organs** | Tonewheel and transistor organs | Simple, good rotor * | Fewer controls than models * | Samples per drawbar * | Drawbar computes every wheel | **Covered** |

### 3.3 Guitars and basses (17)

| Products | What they do | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Strummed Acoustic, Strummed Acoustic 2** | Hold a chord, hear a strummed part | "Sounds like real guitars"; fast demos | "How do you stop the pattern?" Patterns fixed; few in 3/4, 6/8 or triplets [S7] | Recorded strums cut and matched to tempo | Rake strums MIDI; no steel strings | **Accomplice**; Fret for the sound |
| **Picked Acoustic, Picked Nylon, Acoustic Sunburst Deluxe** | Picked patterns and free melody | Natural picking | One long thread calls the newest acoustic disappointing [S7] | Pattern player plus multisamples | Zither (12-string, harp, koto types) | Fret plus Accomplice |
| **Electric Sunburst Deluxe, Electric Vintage, Electric Mint, Electric Neon, Electric Ruby Deluxe, Electric Storm Deluxe** | The same with electric guitars, pedals and amps | Finished sound at once | Same fixed patterns; newer ones let you drag out MIDI | Direct samples into amp models | Backline and Stoke for the amp; no guitar | Fret into Backline, as kits |
| **Session Ukulele** | The same, four strings | Not found | Not found | Same | Zither preset possible | Accomplice with four strings, presets |
| **Session Bassist Upright, Prime, Icon, Jam** | Bass lines on held chords; patterns can be dragged out [S8] | Speed * | Tied to one style * | Patterns plus multisamples | Walker writes lines; no bass guitar | Fret (bass), Accomplice (bass player), free bass packs |
| **Scarbee Rickenbacker Bass** | One famous bass, deeply sampled | Detail, right-hand choices * | Old panel * | Many articulations, automatic fingering * | As above | Presets of Fret, named without the maker |

### 3.4 Drums and percussion (19)

| Products | What they do | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Abbey Road 50s, 60s, 70s, 80s, Modern and Vintage Drummer** | Kits recorded in a famous studio, with grooves | The most liked sound of the family [S16] | Grooves are bars, not songs; pieces cannot all be swapped | Many layers, close, overhead and room microphones | Rudiment is synthetic; cymbals are its weakest part | **Backroom** |
| **Studio Drummer, Butch Vig Drums** | The same for rock and produced rock | Easy mixer | "Only two snares", heavier than rivals [S16] | Same; the second is processed | Same | Backroom; the processed sound = kit with Squeeze, Ember and Reel |
| **Battery 4** | Drum sampler on a cell grid | Fast * | Ageing * | One-shot sampler | Rudiment; Offcut planned | Live's Drum Rack does this. **Leave out** |
| **Drumlab, Polyplex** | Acoustic plus electronic layers; random layered kits | Quick variation * | Not found | Several layers per pad * | Rudiment, Thud; Satchel makes kits | **Covered**, one more Rudiment bank |
| **Empire Breaks, Karriem Riggins Drums, Marco Polo Drums, Rudiments** | Played or cut breaks in hip-hop taste | Taste and feel of the person * | Tied to one style * | Recorded loops and hits | Rudiment, Dig, Pocket, Ghost | Offcut (10) with our own breaks rendered from Backroom |
| **40's Very Own Drums, 24K Drums, Discoteca Drums** | Finished kits for a style | Ready to use * | Date quickly * | One-shots, macros, patterns * | Rudiment, Thud, kits | **Presets only**; no artist names |
| **Session Percussionist** | Hand percussion with patterns: 5.8 GB, 2,000 patterns [S8] | Adjustable patterns | No samples of your own | Patterns plus multisamples | Palm models skins; slaps weakest | Fix Palm's slap; Accomplice hand patterns |

### 3.5 Strings, horns, orchestra, choir (20)

| Products | What they do | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Session Strings Pro 2, LCO Producer Strings** | Pop string section; a small characterful section | Fast, fits in a mix * | No review of the current versions found | Sections, several articulations | Rosin: up to four players a note | **Extend Rosin**: section mode |
| **Session Horns Pro** | Pop horn section with automatic voicing [S29] | "Very convincing" when played right | Held notes sound fake; no key noise; fixed line-ups | About 30 GB, voice splitting | Reed: up to three players | **Extend Reed**; voicing by Accomplice |
| **Symphony Series String Ensemble** | Full section with automatic division and polyphonic legato | Division of players, legato | Legato start not controllable; division sometimes senseless [S11] | Very many layers, transitions recorded | Rosin | **Refuse** full scale. Sketch pack; Rosin's own division of players |
| **Symphony Series Brass Ensemble, Brass Solo, Woodwind Ensemble, Woodwind Solo, Percussion** | The same for the other families | Same | Same | Same | Reed, Palm, Anvil | **Refuse** full scale. Sketch pack |
| **Action Strings 2, Action Woodwinds** | Recorded phrases rearranged by keys | Real playing, fast result | Steep editor, little control of single notes, one style [S13] | Phrase modules up to two bars | Rungs, Hook, Rosin | **Refuse** recorded phrases. Accomplice ostinato plus Rosin short bows |
| **Action Strikes** | The same with large percussion | Very easy | "Those after intricacy should look elsewhere" [S14] | Phrases | Palm, Thud | Accomplice into Palm and Thud, as a kit |
| **Emotive Strings** | Slow legato phrases | Smooth lines | Two microphones cannot be mixed [S14] | Phrases | Rosin | Rosin section presets |
| **Valves Pro** | Mellow brass ensemble | Soft tone | Not found | Multisample plus layers | Reed | Reed presets after the brass extension |
| **Choir: Omnia** | 40 singers, four sections, builds syllables | Syllables, polyphonic legato | Over 5 GB of memory per section; fiddly; slow [S15] | 66 to 70 GB, five microphones | Vowel: four singers, consonants M N D B S H, no words | **Extend Vowel** with syllable chains. **Refuse** words and full scale |
| **Stradivari Violin, Guarneri Violin, Amati Viola, Stradivari Cello, Cremona Quartet Ensemble** | Five famous solo instruments | Agile, expressive | Vibrato felt simulated; harsh top; heavy [S12] | Many articulations, recorded transitions | Rosin: real bow model, no pluck, no harmonics | **Extend Rosin.** Pressure as bow weight is where a model can win |

### 3.6 Cinematic and sound design (31)

| Products | What they do | Loved for | Complaints | Technique | Ours | Do |
|---|---|---|---|---|---|---|
| **Thrill, Mysteria** | One pad controls clusters: left to right blends sources, up is intensity. The second uses voices | One gesture makes a scene | "300 EUR too much"; only dark; few settings [S18] | 31 GB of orchestra effects; own pitch and pan per voice | Mist, Vowel, Chorale | **Throng** |
| **Arkhis, Straylight, Pharlight, Ashlight** | Blend of sources, grains plus samples; middle, voice and dark versions | Movement; rhythmic presets of the dark one [S20] | Not found | Grain layer plus sample layer | Mist, Compass, Cloudbank | **Covered**; presets, and Throng for the ensemble sources |
| **Moments: Vocal Clouds, Vocal Colors, Piano Colors** | Voice or piano material turned into textures | Not found | Not found | Samples, grains, effects | Vowel or Parlour into Cloudbank | Kits |
| **Rise & Hit** | Risers that land on a hit | Lands on the change of section | Rise and hit set separately; faint crossfade; no pitch from MIDI; swooshes alike [S19] | Four layers each, up to 32 beats | Riser recipes exist only as presets of Mosaic, Weather, Loom and others | **Landfall** |
| **Damage** | Huge percussion and loops | Impact * | Overused * | Processed recordings * | Thud, Palm, Anvil, Ember | Kits; Landfall for the hits |
| **Kinetic Metal, Kinetic Toys** | Metal objects and old toys, four layers morphing | A world in one knob | Sameness, "too processed", no envelope controls [S22, S23] | 1,751 samples plus synth waves | Anvil and Tether model struck objects | **Covered.** Anvil object tables (12); presets |
| **Erosia** | Friction sounds with grain, wave and sample engines, four sources [S25] | Morphing textures | Poor controller mapping | 6.6 GB of contact-microphone recordings | Rosin's bow model on other bodies; Compass | Extend Anvil with a "rub" exciter |
| **Circular, Sequis, Mallet Flux** | Layered loops and sequences of different length | Polyrhythm [S26] | Takes time to master | Four layers, step sequencers | Rungs, Gridwork, Orbit, Mosaic | **Covered** by built-in movement and Max devices; kits |
| **Schema: Dark, Schema: Light** | Sequenced layers (from the name and the family) | Not found | Not found | Not found | Same as above | **Covered**, unverified |
| **Playbox** | One key plays a random chord with layered samples | "Most creative" [S24] | Hard to steer * | Dice for chords and sounds | One Key, Satchel | **Covered**; a "surprise" button belongs in Accomplice |
| **Conflux** | Wave and sample hybrid | Movement * | Not found | Two layers, with frequency and ring modulation | Loom, Relay (09) | **Covered** |
| **Fables, Lores, Odes** | Small sets of ancient and orchestral instruments; the third is about rhythm and has kamancheh and horse-head fiddle [S21, S27] | Rare instruments, playable at once | 70 GB for one of them | Deep multisamples, sequencers | Rosin, Zither, Reed, Crank planned | Models where they exist. **Refuse** to sample |
| **Kithara** | Cinematic plucked strings | Only in the newest sampler, which angered owners [S5] | Forced upgrade | Not found | Zither | Zither presets; Fret |
| **Scene: Bloodplant, Lotus, Nightshade, Saffron, Willow** | Five moods for film composers | Not found | Not found | Layers and macros | Our kits do this across plugins | **Presets only**: five kits by mood |
| **Claire: Avant** | Experimental sequel to a grand piano | Not found | Only in the top bundle | Extended playing, probably | No piano | Parlour's preparations |

### 3.7 Play Series (28)

| Products | What they do | Ours | Do |
|---|---|---|---|
| **Keys and soul:** 24K Keys, 40's Very Own Keys, Bazzazian Tapes, Discoteca Keys, Duets, Feel It, Hybrid Keys, Ignition Keys, Soul Sessions, Stacks | Preset players: a few layers, eight macros, a style | Tine, Drawbar, Vesper, Sextet, Reel, Keepsake | **Presets only** |
| **Synths:** Analog Dreams, Deft Lines, Homage, Hypr, Modular Icons, Nacht, Sway, Utopia | The same with recorded synths | Vesper, Nettle, Loom, Orbit | **Presets only** |
| **Soft and lo-fi:** Bouquet, Cloud Supply, Ethereal Earth, Glaze, Glaze 2, Halo Vox, Lo-Fi Glow, Luxa, Melted Vibes, Roux | Soft textures, processed voices | Mist, Vowel, Reel, Keepsake, Graft | **Presets only**; Vowel for the voice types |

All 28 names were on the dealer's list [snippet, S31]. My sorting into three shelves is a guess from the names. Loved for: speed and taste *. Complaint: little to edit *. Our kits are the open version, since every knob stays reachable.

### 3.8 World (7)

| Products | What they do | Loved for | Complaints | Ours | Do |
|---|---|---|---|---|---|
| **West Africa, Cuba** | Percussion ensembles with editable patterns, some melody instruments [S30] | Complex patterns with real feel | Weak as solo voices | Palm | Palm (12), Accomplice with patterns credited to named players |
| **Balinese Gamelan** | Six bronze instruments in pairs, two tunings [S30] | Paired tuning | Few reviews | Anvil | Anvil gangsa key and paired tuning (12) |
| **India, Middle East, East Asia, Ireland** | Drums, plucked and blown instruments, drones | One place for many colours | Not found | Zither, Palm, Reed, Bowl | Models from report 12. Refuse a "world pack" |

Report 12 has the respect rules. The point that matters here: a CC0 mark on a file does not tell us whether the players agreed to it.

---

## 4. The big question: an open sampler?

### 4.1 What exists

| Tool | Licence | What it means for us |
|---|---|---|
| Simpler, Drum Rack, Sampler in Live | Part of Live (Sampler: Suite) | Slicing and one-shots are solved. Report 10 found no gap for a clean slicer |
| sfizz | BSD-2-Clause [read, F2] | A full free SFZ player as CLAP, VST3, AU and LV2 [read, F3]. No need to write a second one |
| Shortcircuit XT | Own source MIT since January 2026, but the finished program is AGPL because of its libraries [read, F4] | A capable open sampler. We may study only the MIT part, and need not compete |
| DecentSampler | Free, closed source | Many small free libraries exist for it, often without clear rights to pass them on * |

So a general open sampler exists twice. **A third would be wasted work.**

### 4.2 What is missing

- Free libraries are uneven: tuning, level, start time and loops differ from file to file (6.4).
- Players treat pressure and slide as controllers that somebody must map first. Attic would have them set on every pack.
- Free recordings are spread over dozens of sites. Licences are often unclear.
- Third-party plugins do not run on Push 3 standalone. Live's own devices do.

### 4.3 Decision

1. Build `ct-sample`: zones, decoder, background loader, streaming.
2. Build **Attic** on it: a curated player with our own pack format. It also reads a plain subset of SFZ.
3. Write the *same packs* out as Live racks, so that Push gets them too. The file format is undocumented (report 14), so this needs a reference file saved by Live itself. Users disagree whether Sampler works in standalone mode; Simpler and Drum Rack are reported to work. Presets moved alone can lose their samples [snippet, S33]. Test before promising.
4. No scripts, no custom panels, no encrypted packs, no import of closed library formats. Ever.

### 4.4 Formats

| Format | Facts | Use |
|---|---|---|
| **SFZ** | Plain text beside audio files. Free for any use; the documentation text is CC0 [read, F1]. The syntax list names **433 opcodes**: 128 in version 1, 215 in version 2, 87 from one player maker, 3 others [calc from F1] | **Import a subset** |
| **DecentSampler** | XML plus a folder. No licence statement found for the format or its guide | Convert offline later, if a pack we want exists only there |
| **SF2** | One binary file. A pure Rust player exists, MIT, no dependencies (`rustysynth`) [read, F5] | Low value: old content, unclear rights. Leave out |
| **Live racks and presets** | Undocumented | Export only, from our own generated files |

**How much of SFZ is needed?** I counted opcodes in five CC0 libraries [measured]: 120 different ones, between 17 and 85 per library. Only about ten appear in all five. The orchestral set VSCO 2 CE uses about 12. **About 50 opcodes will play most free libraries** [judgement]. The rest (curves, variables, extra envelopes) are a trap: convert those libraries offline and list what was dropped.

### 4.5 Free code we may use

Licences checked in the crate register [read, F5]: `claxon` (FLAC, Apache-2.0), `hound` (WAV, Apache-2.0), `rubato` (resampling, MIT or Apache), `creek` (real-time disk streaming, MIT or Apache), `sofiza` (SFZ reader, MIT or Apache, last release 2022), `sha2`, `ureq`, `memmap2` (MIT or Apache), `zip` (CORRECTED: MIT only). All read again in the register on 28 December 2026. `symphonia` is MPL-2.0: usable, but its own files stay under that licence. Prefer `claxon` and `hound`.

---

## 5. Recordings that may really be passed on

### 5.1 Safe: CC0, licence file opened at the source [read]

**CORRECTED (28 December 2026): one letter is needed before the first shelf.** This section said that only two Karoryfer sets carry a contrary sentence. I opened the READMEs of 20 Karoryfer sets: **18 of them say "Royalty-free for all commercial and non-commercial use. Copyright (year) Karoryfer Lecolds"** beside a licence file that is plain CC0. They are Growlybass, Fashionbass, Swagbass, Meatbass, Black and Green Guitars, Shinyguitar, Emilyguitar, War Tuba, Bear Sax, Weresax, Gogodze I and II, String Cyborgs, Caveman Cosmonaut, Cowsynth, 272 Merry Orks, Horse Pulse and Squidpipes. (Big Rusty Drums and Unruly Drums have no README at the usual place; their licence files are CC0. Weresax adds that it is open source and that reuse is welcome.) The licence file is the stronger text, and it is probably an older sentence left standing. Still, two texts disagree, and we would pass the files on in another format. **Write to the author once, name all sets, ask for one sentence that CC0 is meant.** Without an answer, start with the clean ones: **Sneakybass** (README says CC0), **Pastabass** (README allows conversion to other formats and redistribution inside larger libraries), VSCO 2 CE, VCSL and Virtuosity Drums.

| Set | Content | Size | Quality | Link |
|---|---|---|---|---|
| **VSCO 2 Community Edition** | Small orchestra: strings, brass, winds, harp, percussion | 2.3 GB | 44.1 kHz, 16 bit; two dynamics on the violin; no loops in the 16 files I checked [measured] | https://github.com/sgossner/VSCO-2-CE |
| **VCSL** | Steinway B, uprights, harpsichords, pipe organ, mallets, winds, percussion | over 4 GB; 20 to 75 MB per instrument | 44.1 or 48 kHz; mostly every second key; 2 to 3 dynamics; one take | https://github.com/sgossner/VCSL |
| **Virtuosity Drums** | Jazz kit, six microphone positions, rimshot, flam, buzz, half-open hats, hand percussion | 1.1 GB | The best free kit I found for Backroom | https://github.com/sfzinstruments/virtuosity_drums |
| **Big Rusty Drums, Unruly Drums, Gogodze Phu II** | Oversized Polish kit of the 1980s; a kit where every drum is a snare; a kit from lo-fi to hi-fi with several microphones | 2.3 GB, 2 GB, 140 MB | Up to 8 layers and 4 takes in the first [snippet]; the third is 16 bit [measured] | https://github.com/sfzinstruments (`karoryfer.big-rusty-drums`, `.unruly-drums`, `.gogodze-phu-vol-ii`) |
| **Growlybass, Fashionbass, Pastabass, Swagbass** | Electric basses; the third is a six-string bass | 167, 316, 301, 138 MB | Growlybass: 24 bit mono, four dynamics, four takes, release noises [measured] | same place, `karoryfer.*` |
| **Meatbass, Sneakybass** | Double basses; the second plucked very quietly | not noted, 340 MB | Not checked. One web page shows CC BY 4.0 for Meatbass [snippet]; its licence file says CC0 [read] | same place |
| **Black and Green Guitars, Shinyguitar, Emilyguitar, Ganjo** | Two hollowbody electrics, an archtop, a general guitar, a six-string banjo | 482 MB, 352 MB, not noted, 23 MB | First one: 24 bit mono, several dynamics and four takes [measured] | same place. CORRECTED: Ganjo is by another author ("itsclipping") in `sfzinstruments/Ganjo`; its `LICENSE.md` is CC0 |
| **War Tuba, Bear Sax, Weresax** | Tuba, baritone and alto saxophone | 109 MB, rest not noted | 1,443 files in the tuba | same place |
| **Gogodze Phu I** | Five bobobo drums from Ghana and a cajon | not noted | Not checked. The only West African instruments I found under CC0 | same place |
| **Horsepulse, Squidpipes** | A plucked bass tagelharpa; a joke bagpipe | 180 MB (CORRECTED: said 148), not noted | Licence file says CC0, README says "Copyright, royalty-free", as most of these sets do: see above | `Karoryfer.HorsePulse`, `karoryfer.squidpipes` |
| **String Cyborgs, 272 Merry Orks, Caveman Cosmonaut, Cowsynth** | Double bass and cello notes used as oscillators (CORRECTED: said violin); growled female voices; a 1983 transistor organ; bagpipes as oscillators. CORRECTED: **Scarypiano moved to 5.3** | not noted | Colour, not basics | same place |

Contents are from the public catalogue [read, R1]; "not noted" means the catalogue gives no size.

Also CC0 by report 11: an open 88-key piano with four dynamics, two FreePats pianos and a button accordion.

### 5.2 Good, but the author must be named (CC BY, licence file opened) [read]

| Set | Licence | Content | Size |
|---|---|---|---|
| **Salamander Grand Piano** | CC BY 3.0 | Yamaha C5, 16 dynamics, every third key, 48 kHz, 24 bit | 1.18 GB, or 394 MB |
| Headroom Piano | CC BY 4.0 | Yamaha C3, five dynamics | 156 MB |
| Greg Sullivan E-Pianos | CC BY 3.0 | Three electric pianos | 21.5 MB |
| DRSKit, MuldjordKit, Naked Drums | CC BY 4.0 | Acoustic kits; the last has 16 microphones and ten takes | 754 MB, 347 MB, 1.3 GB |
| MTG Solo Sax | CC BY 4.0 | Soprano, alto, tenor and baritone saxophone, 24 bit, mono, already looped | 110 MB |
| Ixox Flute, Dim Cabasa | CC BY 4.0 | One flute, one shaker | 10.7 MB, small |
| TinySOL | CC BY 4.0 [snippet] | 2,913 single notes of 14 orchestral instruments. Good for **measuring** Rosin and Reed | not checked |

CC BY allows this if a credits file goes with the pack and the panel shows the name.

### 5.3 Ask first

| Set | Why |
|---|---|
| University of Iowa instrument samples | "May be downloaded and used for any projects, without restrictions", but no formal licence [snippet, R5]. Fine for measuring. Ask for one written sentence before we pass them on |
| Splendid Grand Piano, Ethan Winer's collection | Public domain only by a sentence in a README [read]. The first names its source: samples by Akai, released as public domain by the company around 2000 |
| **Scarypiano** (CORRECTED: stood under "safe") | CC0 file, but its README says it is made from the University of Iowa piano, run through a commercial voice effect [read]. So it stands or falls with the Iowa row above |
| The Karoryfer sets named in 5.1 | One sentence for all of them |
| Swirly Drums, Black and Blue Basses, Frankensnare, D. Smolken double bass, Bigcat Cello, Etherealwinds Harp II CE | Listed as CC0 in the catalogue [read, R1]; I did not find the licence file itself |
| Casa da Musica Javanese gamelan | Artistic License 2.0 in the repository [read], CC BY on another site [snippet] |

### 5.4 Do not ship

| Set | Why |
|---|---|
| **Sonatina Symphonic Orchestra** | CC Sampling Plus 1.0, and its author writes that he does not know where some of the sounds came from [read, R3] |
| **Philharmonia** | Must not be made available "as is", as samples or as a sampler instrument [snippet, R4]. That is exactly what we would do |
| Pianobook | The terms forbid passing on, also changed [snippet, R6] |
| Freesound in bulk | Single CC0 files are fine after a check of each. The programming interface has its own terms [snippet, R7] |
| Salamander Drumkit, Sam's Sonor | Share-alike. Legal only as a separate untouched pack. Not worth the confusion |
| Rickenbacker 4001 set, jRhodes3c, York gamelan | Noncommercial |
| Kay banjo; G-Town Church; Unreal, Maestro and Terkelsen sets; Virtual Playing Orchestra; Dagstuhl ChoirSet | GPL; Sampling Plus; own or missing terms; mixed; conflicting |

### 5.5 What no free recording covers

No free set of library quality turned up for: a choir with several vowels and dynamics, a full string section with legato, strummed acoustic guitar, or complete sets from West Africa (only the five drums above), Cuba, India, the Middle East and East Asia. **For guitar the best way is to record our own:** one player, one day, a written CC0 release. This also fits percussion, with the player paid and named.

### 5.6 A first shelf

Own cut, FLAC, two or three dynamics. Sizes are targets, not results [judgement].

| Pack | From | Target |
|---|---|---|
| Grand | VCSL, or the 88-key set from report 11 | 120 MB |
| Sketch orchestra | VSCO 2 CE | 150 MB |
| Room kit | Virtuosity Drums | 200 MB |
| Bass pair | Growlybass, one more. CORRECTED: start with Pastabass and Sneakybass, whose terms are clean today; Growlybass, the electric guitar and the low brass wait for the author's answer (5.1) | 90 MB |
| Electric guitar | Black and Green Guitars | 120 MB |
| Mallets and small keys | VCSL | 80 MB |
| Low brass | War Tuba | 40 MB |

In all about 800 MB [calc]. Pack titles name the kind of instrument. The maker's name stands only in the credits.

---

## 6. How the sounds get to the user

### 6.1 The rule

Git holds a small text index and nothing else. The recordings are files on the release page of a **separate content repository**. Reasons: a release file may be up to 2 GiB and there is no limit on total size or traffic [read for the second part, snippet for the number, H1, H3]; GitHub shows a SHA-256 for new release files and offers releases that cannot be changed later [snippet, H3].

### 6.2 The index

One entry per pack, checked into the main repository and built into the loader:

```json
{ "id": "low-brass-1", "title": "Low brass", "version": "1.0.0", "format": 1,
  "file": "low-brass-1-1.0.0.ctpack", "bytes": 0, "sha256": "...",
  "url": "https://github.com/OWNER/CONTENT/releases/download/low-brass-1.0.0/low-brass-1-1.0.0.ctpack",
  "licence": "CC0-1.0", "credit": "Karoryfer Samples",
  "source": "https://github.com/sfzinstruments/karoryfer.war-tuba",
  "source_sha256": "4f0b065c18b89111df4281df34c5120cd2d5b9a0c6b316835ec08d7891fd88d9",
  "changes": "Tuned, levelled, trimmed, looped, FLAC" }
```

The source checksum is real. I downloaded two originals and computed them [measured]; both sizes match the public catalogue:

| Original | Bytes | SHA-256 |
|---|---|---|
| War Tuba v1.002 | 109,135,588 | `4f0b065c18b89111df4281df34c5120cd2d5b9a0c6b316835ec08d7891fd88d9` |
| Growlybass v1.002 | 167,454,256 | `b92dca75494fa39d6e8d8b8addaabfe70c5aaa59b5f9a0f624be6de51a2374bc` |

### 6.3 The steps

1. The installer never downloads anything. Report 16 says why: programs that download during setup look suspicious, and the loader was planned "without network".
2. **This needs a small change to report 16:** Common Tone Setup gets one more page, **Sounds**. It goes online only after a click. It shows title, size, licence and author. Nothing is ticked beforehand.
3. The person may choose the folder, also on another drive. Default: the user's own data folder `Common Tone/Packs` (`ct-core/src/paths.rs` already knows the place).
4. Check free space. Download to a temporary name. Continue after a break: release files answer requests for a part of a file [measured].
5. Compare size and SHA-256. If wrong: delete, say so, offer to try again. If right: rename in one step. A half-finished pack never has its final name.
6. Unpack safely: refuse paths that lead outside the folder, refuse links, refuse anything over the size in the index, accept only `.flac`, `.json`, `.txt`.
7. Write `LICENCE.txt` and `CREDITS.txt` into the pack folder. The plugin shows the credit.
8. **Without a network:** every pack is an ordinary file on the release page. "Add a pack from a file" does the same checks.
9. Remove and move from the same page. Updates are new versions side by side, so old songs keep their sound.
10. **The plugin itself never goes online.** If a pack is missing, the panel names it and says where to get it. It never plays something else instead.
11. Keep a private copy of each original with its checksum. Free sets do disappear.

### 6.4 What the raw recordings look like [measured]

I measured 35 single files with my own script: start time, level, pitch against the named note (harmonic sum over one second, about plus or minus 3 cents, less sure for the lowest harp strings) and loop marks.

| Set | Files | Tuning, middle and worst | Findings |
|---|---|---|---|
| VSCO 2 CE solo violin, vibrato | 8 | +3, 20 cents | Soft notes reach half their peak after 1.1 to 2.0 s; loud ones after 0.02 to 0.4 s. One starts 264 ms late |
| VSCO 2 CE harp | 8 | -10, 27 cents | 32 dB between the softest and loudest string at the same velocity, also after the map's own volume. One low string peaks at -47 dBFS |
| Growlybass | 7 | +8, 19 cents | Clean, starts at once, 24 bit |
| Black and Green Guitars | 7 | +8, 25 cents | Starts up to 21 ms late; short notes sharpest, as on a real guitar |
| Gogodze Phu II (kit) | 5 | not pitched | Clean starts; 34 dB between soft and loud, as a kit should |

**No file carried a loop mark** (a map can still set loops outside the file). A held violin note ends after 12 to 16 seconds. This is a small sample of large sets: it shows the kind of work, not an average.

### 6.5 The conversion tool

An offline program (`ct-pack`), run by us and never by the user:

1. Read SFZ or file names. List every opcode it did not understand.
2. Trim to 2 ms before the start. Measure pitch. Store the correction in cents; do not resample.
3. Level every zone to a smooth curve over keys and dynamics. Store gains; leave the audio alone.
4. Find loops of 1 to 3 seconds in held notes. Refuse a loop whose repeat is audible as a level step over 0.5 dB.
5. Compute the brightness curve of each dynamic for the pressure morph (7.2).
6. Write FLAC, manifest, checksums and a one-page quality report.

---

## 7. Five briefs

Working names. None is checked against trademarks. All use only published textbook methods and our own code.

### 7.1 Accomplice: a player who listens to your chord

**For whom:** somebody who plays one chord on Push and wants a guitarist, bassist or percussionist to do something with it, and then wants to change what they do.
**Kind:** Max for Live MIDI device. It drives any instrument: Zither, Rosin, Palm, Fret, or somebody else's.

**Signal path (notes only)**

```
held notes -> chord reader -> hand model -> pattern -> feel -> notes out
                 |               |            ^
            scale of Live   strings, frets    |
                                    drawn or picked pattern -> write to clip
```

1. **Chord reader.** Collect notes for 15 ms, then name root, third, seventh, extensions and bass note. Keep the last chord while hands move.
2. **Hand model.** Six strings, tuning, frets 0 to 15. At most four choices per string gives at most 4,096 shapes [calc]: try them all. Rules: a stretch of at most four frets, at most four fingers, one barre, bass note lowest. Cost: movement from the last shape, missing notes, muddy low thirds. Other hands: bass (one note, prefers low positions), four-string, bow pairs (two strings), hand drum (no pitch, but thumb, open, slap).
3. **Pattern.** A grid of strings by steps. Any bar from 2 to 15 beats, straight or triplet, set per beat. Each cell: up or down stroke, strength, length, mute, chance. Cells say "third string" or "root", never a fixed pitch.
4. **Feel.** Stroke spread 5 to 60 ms, small timing and strength differences that follow the bar and are not plain noise.
5. **Stop is a pattern too.** Release ends on the next stroke, rings, or is damped. That answers "How do you stop the pattern?" [S7]

**Measurable targets**

| Test | Target |
|---|---|
| Playable shapes | 100 % of 5,000 random chords obey the finger rules |
| Hanging notes | 0 after 1,000 random chord changes, stops and device bypasses |
| New chord | Heard at the next step, never later than one sixteenth |
| Metres | 3/4, 4/4, 5/4, 6/8, 7/8, 12/8 and one mixed bar, each with written patterns |
| Timing in Live | Within 2 ms of the grid. Unknown until measured |
| Write to clip | The clip plays the same notes as the device, note for note |
| Musical test | Three musicians stop, change metre and change one stroke, without help, inside a minute |

**Eight macros:** Busy, Swing, Stroke (spread), Strength, Position (up the neck), Damp, Loose, Fill.
**Pressure:** how hard they play. First the strokes grow, then ghost strokes appear, then full ones. **Slide:** from damped to open strings.
**Picture:** the hand itself. Lines for the strings, a warm shadow where the fingers lie, and each stroke crosses the strings as a short wave at the speed you hear. You draw on the same lines.
**Extends** Rake, One Key, Rungs and Walker; share their code. **Rights:** write our own patterns. Never transcribe those of a product.
**Test first on hardware:** which script engine runs on Push standalone (report 01 lists it as unknown), and whether one channel per string gets through.

### 7.2 Attic: found recordings, played with your fingers

**For whom:** somebody who needs a real cello, tuba or grand for eight bars.
**Kind:** instrument plugin plus the crate `ct-sample`.

**Signal path, per note**

```
note -> pick zone (key, strength, take) -> reader (pitch, start, loop) -> brightness filter
     -> envelope -> body and noise mix ------------------------------> room -> width -> guard -> out
pressure --------------------------------------^
```

1. **Reader.** Windowed-sinc interpolation, 16 points, 512 phases; a half-rate copy for shifts above seven semitones. `ct_dsp::grain`'s four-point reader aliases above about 1.5 times speed [repo] and is not good enough here.
2. **Pressure without crossfading.** Mixing two dynamics of one note makes holes, because the two recordings are not in phase. Instead play **one** recording and filter it toward the brightness of the next dynamic. The converter stores a smooth curve for each dynamic (32 bands, every 20 ms). The plugin turns the difference into a minimum-phase filter of 64 points and renews it every 10 ms. For 32 stereo notes that is about 200 million multiplications a second [calc], affordable with vector instructions.
3. **Notes that are missing** use the nearest zone, with the formant region held by the same filter.
4. **Loading.** Version 1 holds a whole pack in memory, shared by all copies in one process, up to 256 MB. Version 2 streams: the first 250 ms of each zone in memory (96 kB each, 34 MB for 352 zones), the rest from disk. 32 stereo notes with a second layer need about 18 MB/s [calc].
5. **Threads.** A loader thread reads and decodes, then hands over a finished pack by swapping a pointer. The audio thread never opens a file, waits or frees memory.

**Framework work this needs:** a place in the saved state for plugin-owned text (today `PluginDef::save` writes only parameters and movement [repo]): pack id, version and checksum, never a bare path. A drop target and a pack browser. Later, separate outputs.

**Measurable targets**

| Test | Target |
|---|---|
| Tuning after conversion | Every zone within 3 cents (raw files: up to about 25) |
| Even level | Neighbouring keys at one strength within 1.5 dB (raw harp: 32 dB over the range) |
| Start | Sound within 3 ms of the note, except slow bows |
| Aliasing | Below -70 dB at 7 semitones up |
| Pressure sweep | Level moves without a dip over 1 dB; brightness rises all the way |
| Loops | No level step over 0.5 dB; hold 60 s |
| Repeats | Never the same take twice in a row, when there is more than one |
| Load | 32 notes under 15 % of a core; no allocation in the audio thread |
| Reopen | Same pack and version gives the same output bit for bit; a missing pack gives a clear message |
| Hostile files | 24 hours of random damaged packs and SFZ files without a crash |

**Eight macros:** Tone (dark to bright dynamic), Attack, Release, Age (small tuning and level wear), Noise (keys, breath, fingers), Start, Room, Width.
**Pressure:** true swell: the played note moves to the next dynamic. **Slide:** where the sound starts for short sounds, bow position or vowel-like colour for held ones. The pack says which.
**Picture:** the recording's own outline as a hillside. Each note is a small lamp that walks along it. Pressure raises the light, a loop is a short path the lamp walks again. Every take has its own true shape.
**Leave out:** scripting, editing of zones, slicing, effects racks. Live has these.

### 7.3 Backroom: a real kit you can take apart

**For whom:** somebody whose drums need air and cymbals. Second front end of `ct-sample`.

**Signal path**

```
pad -> piece (strength, take, position) -> close mic ----+-> piece strip -> kit bus -> guard -> out
                                      \-> overheads ----+                      \-> separate outs
                                      \-> room mic -> squash -+
kick and toms -> snare-wire model -> close mic of the snare
```

1. **Pieces are separate.** Every kick, snare, tom, hat and cymbal can be swapped, also between packs. This answers the first complaint in 3.4.
2. **Three microphone groups** kept in phase: one common start time for all of a hit, never trimmed one by one.
3. **Hi-hat** from recorded openings, with the brightness filter of 7.2 between them. Closing the hat damps what rings.
4. **Snare wires** answer the kick and toms: filtered noise driven by their level. A model, since no pack can hold every combination.
5. **Rolls:** pressure on a held pad repeats strokes, soft to strong, alternating hands and takes.
6. Skins from Rudiment may be layered under a recorded piece.

**Measurable targets**

| Test | Target |
|---|---|
| Phase | Close and overhead of one hit: the bass below 120 Hz loses less than 1 dB when summed |
| Swap | Any piece in under 200 ms, without interrupting what plays |
| Repeats | 16 equal strokes: no two outputs alike (correlation below 0.98) |
| Hat | Decay time falls steadily through 16 pedal positions |
| Roll | 8 to 30 strokes a second, no gap or double stroke over 5 ms |
| Load | Full groove, three microphone groups: under 15 % of a core |
| Memory | Starter kit under 256 MB, the limit of version 1 |

**Eight macros:** Room, Overheads, Damp, Tune, Wires, Squash, Hat, Strength.
**Pressure:** rolls on drums, choke on cymbals. **Slide:** centre to edge, and openness on the hat.
**Picture:** the kit from above as rings in still water. Each hit sends a ring outwards, at the speed of its real decay. Raising Room lets rings reflect at the edge.
**Grooves:** none recorded. Patterns come from Pocket, Ghost, Gridwork and Accomplice.
**Order:** only after separate outputs. Until then the kit cannot be mixed piece by piece in Live, and the plugin is worth less.

### 7.4 Throng: many players, one hand

**For whom:** film, games, ambient and club breakdowns: tension with one finger.

**Signal path**

```
note(s) -> gatherer: 48 players get pitches -> player: source A <-> B -> own drift, vibrato, noise
        -> place in the half circle -> intensity filter -> shared room -> guard -> out
```

1. **Players are cheap.** Each reads a loop computed when the plugin loads, as Mist does today [repo], but built for *one* player and not a whole section. Five families: bowed, sung, blown, struck metal, breath. Four intensities by three registers each.
2. **No two alike.** Own start (0 to 60 ms), vibrato (4.5 to 6.5 Hz), drift (slow random walk, about 8 cents), place and brightness.
3. **Gather** is the heart. At 0 the players sit spread over a chosen width in semitones. At full they stand on the held chord. Each player walks to the nearest free chord note, at its own speed.
4. **Intensity** opens the filter, adds bow and breath noise, then trembling bows, then slides.
5. **Sources A and B** blend by moving *players* across one by one, not by a crossfade. So the middle is a mixed ensemble.

**Measurable targets**

| Test | Target |
|---|---|
| Gathered | Players within 5 cents (standard deviation) of the chord |
| Spread | Pitches fill the chosen width evenly |
| Intensity | Brightness rises at every step, at least one octave in all |
| Blend | Loudness within 2 dB from A to B |
| Mono | No more than 3 dB lost |
| Independence | No common vibrato: correlation between two players below 0.2 |
| Load | 48 players under 15 % of a core |
| Peak | Never above -1 dBFS, at full pressure (Vowel and Rosin fail this today [repo]) |

**Eight macros:** Blend, Intensity, Gather, Width (semitones), Players, Restless, Distance, Tail.
**Pressure:** intensity, with nerves: above two thirds the bows begin to tremble. **Slide:** gather.
**Picture:** a flock at dusk. Each player is a bird, height is pitch, left to right is place. Gather, and the flock lands on a wire: your chord.
**Rights:** the famous cinema sound of thirty voices sliding to a wide chord is a registered sound mark (report 13). No preset goes from a narrow low cluster to a wide sustained major chord.
**Strict note:** if 48 separate players do not sound better than Mist with its own spread turned up, stop and make it a mode of Mist. Build the player loop first and compare by ear.

### 7.5 Landfall: rises that land

**For whom:** everybody who drags a riser so that it ends at the drop.

**Signal path**

```
host beat -> landing clock (0 to 1) -+-> air: noise through two moving bands ---+
note -> key and length               +-> tone: harmonics climbing to the key ---+-> rise level -> gap -+-> room -> guard
                                     +-> pulse: beats that divide faster -------+                      |
                                     +-> undertow: the hit's own tail, backwards+                      |
                                                               hit: low drop, skin, metal, debris -----+
```

1. **The clock.** At the note, find the landing: next bar line, or the bar line after 1, 2, 4, 8, 16 or 32 beats. In every block take progress from the host's beat position, never from a timer. So tempo changes, jumps and loops stay right. When the host stands still, count from the note at the current tempo.
2. **One gesture.** Rise and hit share key, room and material. The undertow *is* the hit, computed in the background at the note, reversed and stretched to arrive in time. This ties them together, which people miss in 3.6.
3. **Tone** climbs by a chosen interval and reaches the played key exactly at the landing. It can also fall.
4. **The gap:** silence from none to half a beat before the hit.
5. **Falls:** the same after the landing, downwards.

**Measurable targets**

| Test | Target |
|---|---|
| Landing | Hit within 1 ms of the beat, 60 to 200 beats a minute; within 3 ms during a tempo ramp |
| Rise | Loudness grows without falling back more than 1 dB (pulse off) |
| Key | Within 3 cents at the landing |
| Variety | 20 presets: brightness curves differ measurably, no pair above 0.9 correlation |
| Peak | At most -1 dBFS |
| Bass | Below 120 Hz mono |
| Load | Under 10 % of a core |
| Offline and live render | Same landing |

**Eight macros:** Length, Climb, Air, Tone, Pulse, Gap, Weight (of the hit), Tail.
**Pressure:** holds back or pushes the rise's strength; the landing does not move. **Slide:** colour, from air to tone.
**Release early:** the rise folds away in a short fall. No hit.
**Picture:** a wave seen from the side, running to a shore drawn at the exact beat. You see the seconds left. At the landing it breaks, and the foam draws back as the tail.

---

## 8. How to judge all this

The request asks for quality, consistency, usefulness, and accuracy of simulation and movement. For this field:

| Question | How to measure | Pass |
|---|---|---|
| **Quality** | Peak, aliasing, clicks, noise floor of every preset | The limits in section 7 |
| **Consistency** | Loudness of all presets; tuning and level from key to key | Presets within 3 LU; keys within 3 cents and 1.5 dB |
| **Usefulness** | Each preset in one eight-bar piece, next to other parts, blind | Kept by two of three listeners |
| **Accuracy of simulation** | Same note, same strength, model against a CC0 recording: levels of the first 12 partials, decay times, brightness of the first 50 ms | Partials within 4 dB on average, decays within 20 % |
| **Accuracy of movement** | Ask for a change, measure what arrives: pressure to brightness, slide to position, bend to cents | Steady in one direction, no steps, bend within 2 cents |

The third and fourth limits are proposals [judgement]. Good reference recordings: TinySOL for bowed and blown notes, VCSL for keys and mallets, Virtuosity for skins, Growlybass for bass. **Measuring against a recording does not copy it.**

---

## 9. Rights

- **Names.** The product names here stand for comparison only. None may appear in a plugin, preset or picture.
- **Name checks for the owner.** One current Play Series title is the same word as our **Sway**. One drum title is one letter longer than our **Rudiment**. A third-party choir plugin called "Vesper" exists [snippet, R9]. These are risks to check, not legal findings.
- **Morph filter.** I found no patent on the spectral morphing filter of the big sampler, but I could not reach the patent sites. Our method is different: one recording, one stored curve, one filter.
- **Recordings.** CC0 frees the author's rights in the recording. It says nothing about makers' trademarks or about the players' wishes.
- **The full list** of what we may write and what must never appear is in report 18, section 9.1.
- **Imitated people.** No artist names, no "in the style of" a living player in preset names.
- **AGPL.** Do not open the `libs` folder of Shortcircuit XT. DecentSampler is closed: do not probe it.

---

## 10. Evidence behind the main claims

- **The bundle.** Komplete 26 appeared in May 2026 [snippet, S3]. The maker's own pages disagree on its size: more than 190 or more than 340 instruments and effects [snippet, S1]. CORRECTED: mostly no contradiction, the counts belong to different editions; shop texts give about 180 for Standard, 280 for Ultimate and 340 for the Collector's Edition [snippet].
- **The sampler.** Its brightness morph dates from version 4 and analyses several dynamics of one note, then filters between them [snippet, S6]. Version 8.10 added a tool that makes pressure for each note [snippet, S5]: a sign that players want it.
- **Guitarists.** One magazine asked how to stop the pattern; users ask for editing, triplets and waltz time. Newer titles let you drag MIDI out [snippet, S7]. I found no sign that patterns can be *drawn* in the instrument, but could not open a manual.
- **Drums by modelling.** A rival's drum modeller holds more than 6 GB of cymbal and percussion samples [snippet, S17].
- **Choir.** 66 to 70 GB, and over 20 GB of memory for all sections [snippet, S15].
- **World.** One reviewer of the West African set praises the metres and finds the instruments weaker as solo voices [snippet, S30].

## 11. Sources

**Commercial products (all [snippet])**

- S1 https://www.native-instruments.com/en/products/komplete/bundles/komplete-26-collectors-edition/compare · https://www.native-instruments.com/en/products/komplete/bundles/komplete-26-ultimate/compare/ · https://www.native-instruments.com/en/products/komplete/bundles/komplete-26-standard/compare/ · https://www.native-instruments.com/products/komplete-collectors-edition
- S2, S31 https://www.sweetwater.com/store/detail/Komp26C--native-instruments-komplete-26-collectors-edition-music-production-bundle · https://en.audiofanzine.com/native-instruments/play-series/
- S3 https://www.gearnews.com/native-instruments-komplete-26/ · https://musictech.com/reviews/software-instruments/native-instruments-komplete-26-review/
- S4 https://cdm.link/ni-ma-update/ · https://weraveyou.com/2026/05/native-instruments-inmusic-brands-acquisition/
- S5 https://gearspace.com/threads/kontakt-8-worth-the-upgrade.1438895/ · https://vi-control.net/community/threads/what-do-you-think-about-native-instruments-kontakt-8.156117/ · https://musicproductionwiki.com/articles/kontakt-8-review · https://community.native-instruments.com/discussion/39/ · https://community.native-instruments.com/discussion/11913/kontakt-alternative/p1
- S6 https://www.soundonsound.com/reviews/native-instruments-kontakt-4
- S7 https://www.soundonsound.com/reviews/native-instruments-session-guitarist-strummed-acoustic · https://vi-control.net/community/threads/ni-session-guitarist-acoustic-sunburst-deluxe-is-disappointing.153718/
- S8 https://synthandsoftware.com (articles of March 2022 on the bassist and July 2024 on the percussionist)
- S9 https://www.soundonsound.com/reviews/native-instruments-noire
- S10 https://www.soundonsound.com/reviews/native-instruments-una-corda · https://ra.co/reviews/19972
- S11 https://www.soundonsound.com/reviews/native-instruments-symphony-series-string-ensemble
- S12 https://musictech.com/reviews/software-instruments/native-instruments-cremona-quartet/
- S13 https://www.soundonsound.com/reviews/native-instruments-action-strings-2 · https://vi-control.net/community/threads/action-strings-2-does-anyone-like-it.140827/
- S14 https://www.musicradar.com/reviews/tech/native-instruments-action-strikes-591421 · https://www.musicradar.com/reviews/tech/native-instruments-emotive-strings-621329
- S15 https://pluginerds.com/choir-omnia-review/ · https://www.soundonsound.com/reviews/native-instruments-komplete-14
- S16 https://www.kvraudio.com/forum/viewtopic.php?t=398226 · https://vi-control.net/community/threads/ni-studio-drummer.25351/ · https://gearspace.com/threads/ni-studio-drummer-vs-addictive-drums.695638/
- S17 https://www.soundonsound.com/reviews/ik-multimedia-modo-drum
- S18 https://www.soundonsound.com/reviews/native-instruments-thrill · https://ra.co/reviews/21217
- S19 https://ra.co/reviews/15951 · https://www.soundonsound.com/reviews/native-instruments-rise-hit · https://www.musicradar.com/reviews/tech/native-instruments-rise-hit-603137
- S20 https://musictech.com/reviews/software-instruments/native-instruments-ashlight-review/ · https://vi-control.net/community/threads/native-instruments-ashlight-review.113167/
- S21 https://www.audiotechnology.com/reviews/native-instruments-komplete-14-collectors-edition
- S22 https://www.soundonsound.com/reviews/native-instruments-kinetic-metal
- S23 https://www.producerspot.com (review of the toy instrument)
- S24 https://futuremusic.com/2022/11/native-instruments-playbox-review/
- S25 https://synthanatomy.com/2025/08/native-instruments-erosia-multi-layer-cinematic-instrument.html · https://kk-access.com/2025/09/01/erosia-by-native-instruments/
- S26 https://www.soundonsound.com/reviews/native-instruments-circular
- S27 https://magneticmag.com/2025/10/native-instruments-odes-brings-motion-and-texture-to-modern-scoring/
- S28 https://www.native-instruments.com/products/definitive-electric-keys-collection · https://www.thomannmusic.com/native_instruments_definitive_electric_keys_coll.htm
- S29 https://www.soundonsound.com/reviews/ni-session-horns-pro · https://www.musicradar.com/reviews/tech/ni-session-horns-pro-607551 · https://equipboard.com/items/native-instruments-session-horns-pro
- S30 https://www.kvraudio.com/product/spotlight-collection-west-africa-by-native-instruments/reviews · https://en.audiofanzine.com/native-instruments/spotlight-collection/user_reviews/ · https://pluginerds.com/9-best-ethnic-kontakt-libraries/
- S32 https://www.native-instruments.com/products/kontakt
- S33 https://www.musicradar.com/reviews/ableton-push-3 · https://www.elektronauts.com/t/push-3-users-thread/194831?page=89 · https://www.kit-maker.com/ableton-drum-kits/

**Formats and code ([read])**

- F1 https://github.com/sfz/sfz.github.io (files `docs/index.md`, `data/sfz/syntax.yml`)
- F2 https://github.com/sfztools/sfizz · F3 https://github.com/sfztools/sfizz-ui
- F4 https://github.com/surge-synthesizer/shortcircuit-xt (README, section on licensing; LICENSE)
- F5 https://crates.io (licence fields of the crates named in 4.4 and 4.5)

**Recordings**

- R1 https://github.com/sfzinstruments/sfzinstruments.github.io (catalogue `data/sfz/instruments.yml`, 148 entries (CORRECTED: said 151), 37 marked CC0) [read]
- R2 Licence files in the repositories linked in 5.1 and 5.2 [read]
- R3 https://github.com/peastman/sso [read]
- R4 https://philharmonia.co.uk/resources/sound-samples/ [snippet, several secondary sources]
- R5 https://theremin.music.uiowa.edu/MIS.html [snippet]
- R6 https://www.pianobook.co.uk/terms-conditions/ [snippet]
- R7 https://freesound.org/help/tos_api/ [snippet]
- R8 https://zenodo.org/record/3685367 (TinySOL) [snippet] · https://github.com/Digitopia/CDM-GAMELAN-SAMPLE-LIBRARY [read]
- R9 https://vesper.im-a-bird.com/ [snippet]

**Hosting**

- H1 https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases [its source text read; the number of the size limit is a placeholder there, so 2 GiB and 1,000 files are snippet]
- H2 https://github.com/github/docs, `content/billing/concepts/product-billing/git-lfs.md` [read]
- H3 https://github.com/orgs/community/discussions/23512 [snippet]

## 12. What I could not find out

- **The official list on the maker's own site.** The host is blocked. Counts match the maker's tables as search results showed them; two lines (a producer string set, the ukulele) rest on the dealer's list. Which bundle level holds which world title is partly unclear.
- **Descriptions** of Schema Dark and Light, the five Scenes, Mallet Flux, Moments, Piano Colors, Vocal Colors, Claire and The Giant. Their rows are guesses from names and families.
- **The names of the 20 loop packs.** Loops only, so nothing depends on it.
- **Older titles no longer in the tables** (for example the earlier Scarbee keys and basses, Funk Guitarist, Kinetic Treats, the first Action Strings, the Evolve pair) are not in the count [memory]. They add no new function.
- **Patents** on spectral morphing between dynamics, and on phrase players.
- **Sampler and racks on Push 3 standalone:** sources disagree. Only the device can answer.
- **How the free sets sound.** I measured 35 files. Nobody listened.
- **Whether the authors mind.** CC0 does not require asking, but see the correction in 5.1: for most Karoryfer sets we should. It would be kind to write to them, and it could bring better originals.

**To check this properly, the network would need:** `www.native-instruments.com`, `www.soundonsound.com`, `zenodo.org`, `theremin.music.uiowa.edu`, `philharmonia.co.uk`, `freesound.org` and a patent site.
