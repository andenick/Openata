# Hyperplan: the next stage of Common Tone

Written 28 December 2026 from research reports 08 to 22, two independent checks of them, the documents in this folder and the source as it stood that day. This is a plan. It changes nothing by itself.

**How to read the status words**

| Word | Meaning |
|---|---|
| **done** | The code or file exists and its tests were reported as passing. It does **not** mean that anybody has heard it or opened it in Live |
| **running** | A team is working on it now. Do not start it a second time |
| **planned** | Does not exist |
| **reserve** | Planned only if a cheaper trial shows that somebody wants it |
| **refused** | We do not build it. The reason is in section 12 |

Marks on facts from outside: [read] the source itself was opened, [snippet] only a search result was seen, [memory] not checked. "08 §4.2" means report 08 in `Inputs/research`, section 4.2; those sections hold the links. Real product names appear here for study only (rule in section 9.4).

## 1. The aim, in five sentences

1. A musician who misses a famous instrument should find ours under a plain name, playable from Push pads, and know honestly how near it comes.
2. Most of those sounds belong into plugins we already have, so we extend first and add only seven new ones, each after a test that could stop it.
3. Before any of that, the ground must hold: bend and slide per note in Live, knob numbers that never move, silent plugins that cost nothing, and presets that people can find.
4. One catalogue generated from the code feeds every list, page, Rack and installer, so that 70 or 80 plugins stay one instrument collection and not 80 projects.
5. Nothing counts as finished until a person has heard it in Live, because so far nobody has heard any of it.

## 2. What exists

### 2.1 Counted

| What | Number | Status |
|---|---|---|
| Plugins | 70: 41 effects and 29 instruments, three of which are drum instruments (Thud, Rudiment, Palm) | done, never heard, never opened in Live |
| Presets | 1,689 in the banks and 587 essentials, 2,276 together (README) | done, judged by numbers only |
| Kits | 28, with 111 tracks | done, balanced by measurement |
| Max for Live devices | 45 | done in our simulator, never opened in Max; repairs running |
| Formats | CLAP and VST3 built and checked on Linux; macOS, Windows and Audio Units only by the build service | running |

The papers disagree today: `DECISIONS.md` says 40 effects and 23 instruments, others say 30 instruments. The numbers above were counted in the source for this plan. From wave 1 on no person writes such a number (section 9).

### 2.2 Being worked on by other teams

| Work | Status | What this plan expects from it |
|---|---|---|
| Performance fixes | running | Load table for all 70; tell us whether it also skips silent plugins (section 5, row 5) |
| Fault repairs and preset corrections | running | `KNOWN_FAULTS.md` brought up to date. More than 40 plugin folders have uncommitted changes |
| Agent connection to the plugins | running | Nothing here waits for it |
| Camera program | running | Built, 40 tests, never tried with a real camera |
| Max for Live repairs | running | Must be merged before anyone edits `Technical/m4l` |
| Installers for three systems | running | Built. Windows tried under Wine only, macOS scripts only |
| Loader with Rack writer | running | `ct-loader` writes `.adg` and `.vstpreset`. No file has been loaded in a real Live |
| Evaluation standard (`ct-evaluate`) | running | Supplies the measuring tools for section 8 and 10 |
| Komplete and iZotope coverage | running | Has its own briefs in reports 18 to 21. Section 4.8 says where it joins |

### 2.3 What we do not know

- Whether per-note bend and slide work in Live. In a VST3 test host they do since `num_midi_channels` returns 16: bend, slide and pressure reach only their own note on all 29 instruments (`Technical/tools/vst3_mpe_host`). Live itself has not been tried.
- Whether a written Rack loads, whether Live counts the wrapper's helper parameters, and what Push shows.
- How anything sounds. Report 13 found that 90 of 102 famous sounds "play today". That was judged from descriptions. Read it as "a related preset exists".

## 3. The catalogue of legends

"Ours" is the plugin where the sound lives. "W3" is build wave 3. The evidence column says where the facts, numbers and links are.

### 3.1 Analogue

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Prophet-5, Pro-One | Vesper | extend: voices that move voices | planned W3 | 08 §5.1, §6 |
| OB-X, OB-Xa, OB-8, SEM | Vesper | extend: 12 dB sweep through a notch | planned W3 | 08 §5.1 |
| Jupiter-8, Jupiter-4, Juno-60, Juno-106, Polysix, Synthex | Vesper | extend: chorus, low cut | planned W3 | 08 §5.1, §7 |
| Alpha Juno and its rave sound | Vesper | extend: chopped saw, two-octave sub | planned W3 | 08 §5.1; 13 §4 no. 19 |
| JP-8000 seven saws, Virus nine saws | Vesper; Loom plays a version now | extend | Loom done, Vesper planned W3 | 09 §2.1, §5.1 |
| CS-80, GX-1, Chroma | **Burnish** | new plugin | planned W4 | 08 §4.2 |
| Minimoog, Taurus, Odyssey, SH-101 | **Stoke** | new plugin, on trial | planned W4 | 08 §4.1, §4.3 |
| Memorymoog | Vesper is near | none | refused as a mode of Stoke | 08 §4.3 |
| Buchla 259, 292, Easel | **Pleat** | new plugin | planned W4 | 08 §4.4 |
| TB-303 | Nettle, Nettle M | none needed; accent rule in reserve | done | 08 §5.2 |
| MS-20 | Sluice, howling pair | extend | reserve | 08 §5.3 |
| String machines, Novachord | Hearth, Hearth M | none needed; Fall time in reserve | done | 11 §3.5; 12 §2.9 |
| Polymoog, PS-3100 | Hearth, three resonators | extend | reserve | 08 §5.4 |
| VCS3, ARP 2600, patch cords | none | none | refused | 08 §4.5 |

### 3.2 Digital

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| DX7, TX81Z, console FM | Sextet | none needed; own lengths per operator in reserve | done | 09 §2.2, §5.5 |
| PPG Wave, Microwave | Loom | none needed; stepped position and grain in reserve | done | 09 §2.4, §5.6 |
| D-50 | a Rack first, then **Husk** | presets, then perhaps new | reserve | 09 §5.2 |
| Wavestation | **Handover** | new plugin | planned W5 | 09 §5.3 |
| Prophet VS | Compass | none needed | done | 09 §5.8 |
| CZ-101 | Bend, Bend M | none needed | done | 09 §2.5, §5.9 |
| SID, AY, NES, Game Boy | Pixel | none needed; filter, ring and sync in reserve | done | 09 §2.6, §5.7 |
| M1 piano and organ, Fairlight hit and breath choir | **Snippet**; organ in Drawbar | new plugin | planned W5 | 09 §5.4; 13 §5.6 |
| K5000, Synclavier | Partials | none needed | done | 09 §5.10 |
| VL1 | Reed | none needed | done | 09 §5.11 |
| JD-800, Nord Lead, Waldorf Q | Vesper, Loom, Sluice | presets | planned W3 | 09 §5.12 |
| FS1R, Nord Modular, Kyma | none | none | refused | 09 §5.13 to §5.15 |

### 3.3 Drum machines and samplers

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| TR-808 | Rudiment, machine *Struck*; Thud, body *Struck* | extend | planned W3 | 10 §2.1, §3.2, §3.3 |
| TR-909 | Rudiment, machine *Spark* | extend; its recorded cymbals are not copied | planned W3 | 10 §2.3, §3.2 |
| LM-1, LinnDrum, DMX, 707 | Rudiment, machine *Chip* | extend: storage and filter, our own drums | planned W3 | 10 §2.4, §3.2 |
| TR-606, CR-78, Simmons | Rudiment, Thud | presets on the above | planned W3 | 10 §2.2, §3.7 |
| MPC60 | Dig, Pocket, Gridwork | one swing law | devices done, law planned W1 | 10 §2.5 |
| Machinedrum | Gridwork | extend: slide lane | planned W3 | 10 §3.5 |
| SP-1200, S900, S950 | Snippet; Keepsake converters in reserve | part of the new plugin | planned W5 | 10 §2.4, §3.4 |
| Volca, Pocket Operators | Satchel | none needed | done | 10 §2.6 |
| Chopping breaks | Live's Simpler; Scatter | none | refused as a plugin | 10 §3.6 |

### 3.4 Keyboards

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Rhodes, Wurlitzer, Pianet | Tine | extend: measured tables, plucked type | planned W3 | 11 §3.1 |
| Hammond and Leslie | Drawbar, Whirl | extend: vibrato line, weight | Drawbar and Whirl done, extension planned W3 after a patent check | 11 §3.2, §3.3 |
| Vox, Farfisa | Drawbar, second generator | extend | reserve | 11 §3.2 |
| Clavinet, clavichord, harpsichord | **Jackdaw** | new plugin, clavinet type first | planned W4 | 11 §4.2 |
| Mellotron, Chamberlin | Snippet, a switch for one fixed take per key | part of the new plugin | planned W5 | 11 §4.4 |
| Celesta, toy piano | Anvil | extend | planned W3 | 11 §3.4 |
| Acoustic pianos, CP-70 | one plain house piano inside Snippet | part of the new plugin | planned W5; a concert piano is refused | 11 §4.1 |
| Pipe organ, accordion, harmonium | Partials and Hearth presets | none | refused for now | 11 §4.3 |

### 3.5 Acoustic, world and early electronic

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Marimba, vibraphone, chimes, mbira, gamelan metal | Anvil, object tables | extend | planned W3 | 12 §2.2 |
| Tabla, taiko | Palm | extend: second head, sticks, resting finger | planned W3, second in its team | 12 §2.3 |
| Sitar, tanpura, shamisen | Zither, buzzing bridge | extend | reserve, first in line | 12 §2.4 |
| Koto, kora, guzheng | Zither | none needed | done | 12 §2.10 |
| Steelpan, handpan, gongs | Anvil and Bowl | none | refused for now | 12 §2.5, §3.7 |
| Theremin, ondes Martenot | Wand | none needed; ondes tone in reserve | done | 12 §2.9 |
| Trautonium | Wand is near | none | refused for now | 12 §2.6 |
| Guitar, bass guitar, oud | Zither is near | none | refused | 12 §2.7 |
| Hurdy-gurdy | Rosin is near | none | refused for now | 12 §2.8 |
| Glass harmonica, Cristal Baschet, waterphone | Bowl | none needed | done | 12 §2.9 |
| Choir, overtone singing | Vowel | none needed; overtones in reserve | done | 12 §2.9, §2.10 |
| Violin family, winds, brass | Rosin, Reed | none needed | done, no claim of realism | 12 §2.10 |

### 3.6 Effects and studio machines

| Legend | What we call ours | Way | Status | Evidence |
|---|---|---|---|---|
| Space Echo, Echoplex, Echorec, dub desks | **Overspill**; Orchard presets until then | new plugin if the pad gesture works | planned W5 | 13 §3.1, §5.2 |
| Eventide H910, H949 | Orchard, Climb | extend | planned W3 | 13 §5.3 |
| Fairchild, 1176, bus compressor, LA-2A | Squeeze, Laws | extend | Squeeze done, Laws planned W3 | 13 §5.4 |
| Plates, springs, Lexicon halls, gated rooms | Places, Clearing | presets | planned W3 | 13 §3.2 |
| Dimension chorus, Small Stone, Bi-Phase | Sway, Spiral | presets | planned W3 | 13 §3.2 |
| Pultec, console channels, valve boxes, tape | Contour, Ember, Reel | presets | planned W3 | 13 §3.2 |
| Uni-Vibe | Spiral, Lamp | extend | reserve | 13 §5.5 |
| Talk box | Graft, Mouth | extend | reserve | 13 §5.7 |
| Sherman filter box | Sluice, Triggers, together with the howling pair | extend | reserve | 13 §5.8 |

### 3.7 Loved, but nobody has researched them

Omnichord, Stylophone, small Casio keyboards (SK-1, VL-1, MT-40), Speak & Spell, Kaoss Pad, Octatrack, Monomachine, Triton, Proteus, JV-1080, OP-1, Emulator, banjo, cimbalom, shakuhachi, duduk, guitar amplifiers beyond Backline, wah, classic fuzz. There is **no evidence yet**, so nothing is planned. The Omnichord comes first, because our devices One Key (chords from one key) and Rake (strums) already do most of it: try them with Hearth M as a Rack before anyone writes code (reserve).

## 4. Build waves

### 4.1 Rules for every wave

- At most eight teams. A team owns whole crates or plugin folders. **No folder appears twice in a wave.** A team that needs a change elsewhere asks the owner of that folder.
- These files belong to the coordinator alone: root `Cargo.toml` and `Cargo.lock`, `ct-registry` (through `sync_registry.py`), `kits.json` unless listed, `README.md`, `ROSTER.md`, `KNOWN_FAULTS.md`, `.github`. Teams hand in the line they want.
- In waves 3 to 5 no team owns `ct-core`, `ct-plugin`, `ct-dsp`, `ct-ui` or `ct-test`. The coordinator keeps them and takes small, tested requests one at a time.
- New shared code is added beside the old. The old part is removed only when no plugin uses it any more, so that no wave leaves the build broken.
- A wave starts only when no running team still holds one of its folders, and ends when all its work is merged and the standard tests pass.
- Teams do not run `git`, `cargo fmt` or full builds. They build their own crate.
- A new plugin starts from its brief in `briefs/`. If the brief is wrong, the team corrects the brief first.

| Wave | Goal | Teams | New plugins | Status |
|---|---|---|---|---|
| 0 | Finish and merge what is running | the present ones | 0 | running |
| 1 | Ground: shared code that everything stands on | 7 | 0 | planned |
| 2 | One sweep through all 70 plugin folders | 8 | 0 | planned |
| Gate A | A person with Live, a Push and ears | people | 0 | planned |
| 3 | Plugins we have learn the most wanted legends | 8 | 0 | planned |
| Release | First public release: fifteen heard plugins, the rest as "Drafts" | coordinator and owner | 0 | planned |
| 4 | New instruments, first four | 7 | 4 | planned |
| 5 | New plugins, last three, and the reserve trials | 6 | 3 | planned |

### 4.2 Wave 1: ground

| Team | Folders | Work |
|---|---|---|
| Contract | `ct-core` | First day: the new fields in `def.rs`, then frozen so that others can build on them. Permanent numbers with `ids.lock`, saved state format 2, data block, `note_pitch`, key reader, swing law, soft edge for steps |
| Shell | `ct-plugin` | 16 MIDI channels, no number 0, patched wrapper, silent plugins cost nothing, notes into effects, extra outputs, category per plugin, page names |
| Voices | `ct-dsp` | One voice allocator that works per chunk and knows which keys are down. Repair Limiter, TruePeak, TransientDetector, Hysteresis, `Lfo::sync_to_beats`, Osc kernel |
| Window | `ct-ui` | Layout pass, choice lists not cut short, clickable tiles, free dragging, hidden spare entries, touch strip |
| Catalogue | `ct-suite`, `ct-kits` | `catalogue.json` from the code, word check, documents generated from it, kits that point to preset ids |
| Battery | `ct-test` | Standard tests for ids, pages of eight, bare names, silent load, latency, note edges. Uses `ct-evaluate`, does not edit it |
| Key and steps | `m4l` | Shared Key device; one swing law in the Max devices |

### 4.3 Wave 2: the sweep

Six teams take every plugin folder once and bring it to the contract. **The same eleven points in every folder:** numbers and `ids.lock` (marked provisional until the first release); choice lists final or with spare entries; full names that make sense alone; pages of eight; macro order; Output or Level knob; start sound; one use per preset, fixed tags, preset ids; product words out; the shared voice allocator instead of an own copy; open faults of that plugin. The sweep adds no new sound features.

| Team | Folders |
|---|---|
| Sweep 1, synths | vesper, nettle, hollow, bend, thicket, hearth, sextet, compass, loom, orbit |
| Sweep 2, synths and keys | mosaic, pixel, satchel, partials, tine, drawbar, anvil, bowl, mist, weather |
| Sweep 3, played and drums | rosin, reed, zither, tether, vowel, wand, palm, rudiment, thud |
| Sweep 4, level and measuring | berth, snap, press, pump, hush, ceiling, ride, squeeze, latch, keel, plumb, footing, breadth, yardstick |
| Sweep 5, tone, colour, pitch | balm, contour, sluice, sieve, shear, keepsake, ember, backline, reel, chorale, twin, sympathy, skew, graft |
| Sweep 6, space and motion | clearing, cloudbank, stillness, orchard, places, lantern, tracer, scatter, sway, spiral, slowtime, tide, whirl |
| Browser | `ct-ui`: preset browser with uses, tags, marks, favourites, search by legend |
| Sound parts | `ct-dsp`: struck resonator, metal bank, light gate, five-cell folder, per-stage ladder, two-line chorus, converter, live spring, tracked high-pass for many saws |

Sweep 6 also decides whether `SuperSaw`, `DiodeSvf` and other unused parts stay: the sound-parts team owns that answer.

### 4.4 Gate A: people

No agent can do this. It can begin **today** with the present build, because tests 1, 2 and 5 need no new code.

| Step | Who | What it decides |
|---|---|---|
| 1 | Owner, Live 12 | Save one Rack with Thud by hand and send the `.adg`. The loader compares its own files with it (17 §9, test 1) |
| 2 | Owner, Live 12 and Push | The 13 tests of 14 §8 in order. Tests 1 to 3 decide bend and slide |
| 3 | Owner, Push | One pad: can it hold a "throw" on an effect while the other pads play? (section 5, row 8) |
| 4 | Owner, Push | One Drum Rack with Rudiment. Do names, step sequencer and pressure arrive? |
| 5 | Two to five musicians | Fifteen plugins, keep, maybe or drop for each sound, one word why |

**The fifteen:** Vesper, Nettle, Loom, Sextet, Tine, Drawbar, Zither, Rudiment, Thud; Orchard, Clearing, Squeeze, Ember, Sway, Ceiling. They cover a whole track, and wave 3 changes seven of them.

Wave 3 may start before Gate A is complete, since it repairs known differences. **Wave 4 may not.** If fewer than half of the sounds in the fifteen plugins are kept, stop all new plugins and repair those first.

### 4.5 Wave 3: what we have grows up

| Team | Folders | Work |
|---|---|---|
| Vesper | vesper | One person writes one parameter list, at most 63, with its Push pages, then adds the seven additions, seven saws and Gather in that order |
| Drums | rudiment, thud | Machine **per drum group**: Drawn, Struck, Spark, Chip. Thud gets the struck body |
| Keys | tine, drawbar, whirl | Measured tables and the plucked type; vibrato line after the patent check; rotor weight |
| Struck things | anvil, palm | Object tables, Pair in hertz, Fan, Tube, Rattle. Palm only when Anvil is accepted |
| Echo and grip | orchard, squeeze | Climb; three laws, slow release, middle and side. Squeeze only after its level match is repaired |
| Pads and steps | `m4l` | Gridwork slide lane and four patterns; Drum Rack kit; a throw for Ebb; standalone set if the owner says so (section 14) |
| Machine room | places, clearing, spiral, contour, ember, reel, sluice | Presets only: the nine missing settings of 13 §3.2 and the chains |
| Racks | `ct-loader` | Racks with touch switched on, named macros, one per use for the fifteen. Compared with the file from Gate A |

### 4.6 Wave 4: the first new instruments

Starts after Gate A has passed.

| Team | Folders | Brief |
|---|---|---|
| Burnish | `plugins/burnish` | [briefs/burnish.md](briefs/burnish.md) |
| Jackdaw | `plugins/jackdaw` | [briefs/jackdaw.md](briefs/jackdaw.md) |
| Pleat | `plugins/pleat` | [briefs/pleat.md](briefs/pleat.md) |
| Stoke | `plugins/stoke` | [briefs/stoke.md](briefs/stoke.md). Begins with a trial that can end it |
| Recordings | `ct-bank` (new crate) | The engine for section 5, row 9, and the first ten recordings, made offline by our own models |
| Pages | `ct-suite`, website folder | Website and manual from the catalogue, sound previews |
| Repairs | folders named by listeners, none of the above | What Gate A found |

### 4.7 Wave 5: the last three, and the trials

| Team | Folders | Brief |
|---|---|---|
| Snippet | `plugins/snippet` | [briefs/snippet.md](briefs/snippet.md). Only if listeners keep at least one of the first three recordings |
| Handover | `plugins/handover` | [briefs/handover.md](briefs/handover.md). Only if its one-day Rack trial shows that a Rack is not enough |
| Overspill | `plugins/overspill` | [briefs/overspill.md](briefs/overspill.md). Only if step 3 of Gate A worked |
| Trials | `ct-kits`, `ct-loader` | Racks for the reserve: attack and body (Snippet with Vesper), chord and strum, howling pair |
| Buzzing bridge | zither | Only if Gate A keeps Zither |
| Demo sets | `Outputs/demo_sets` | Six kits as Live Sets. Saved by a person in Live, never written by script |

### 4.8 Where the other stream joins

The team for Komplete and iZotope coverage has 19 candidates with briefs in reports 18 to 21. This plan does not repeat or rank them. Three points must be agreed, or both streams build the same thing twice:

| Shared part | They need it for | We need it for | Owner |
|---|---|---|---|
| Data block for curves and recordings (18 §4.3, 21 §1) | Passage, Traverse, Hedge, Sieve's noise print | Snippet, a machine per drum | Contract team, wave 1 |
| One recording engine (19 §1) | Attic, Backroom | Snippet | Recordings team, wave 4. Extend `ct-bank`, do not add `ct-sample` beside it |
| Notes into effects (20 §5.1) | Handful, Understudy | Overspill | Shell team, wave 1 |

Corners and dice (18 §4.1), Reach (20 §5.1) and the growl extension of Loom (18 §5.1) are good and planned by that stream. They can come after the first release: new knobs may be added later without harm. Only choice lists may not.

## 5. Shared framework work that must come first

| # | Work | Status | Where | Why first | Accepted when |
|---|---|---|---|---|---|
| 1 | **Bend and slide per note.** 16 MIDI channels, no parameter number 0, bounds check and hidden helpers in the wrapper | planned W1 | `ct-plugin` | Everything here is sold on pressure and slide | In Live: two notes, one bent, the other within 1 cent of its pitch; macro 1 does not move |
| 2 | **Permanent numbers.** 1000 for the first macro, then steps of 10, `ids.lock` per plugin | planned W1, applied W2 | `ct-core` | After a release a moved number breaks automation | A test fails when a locked line changes |
| 3 | **Choice lists.** The wrapper sends position divided by entries minus one, so every new entry shifts recorded automation, **even at the end** | planned W2 | all plugins | Cannot be repaired later | Every list is declared final or carries spare entries that sound like the default |
| 4 | **Saved state, format 2,** with version, sound revision, preset id and name, "edited" | planned W1 | `ct-core` | Old sets must reopen with their old sound | Old sets still open; one per release stays in the tests |
| 5 | **Silent plugins cost nothing.** Skip the engine, wake on note, sound, knob, movement, camera or transport | planned W1 unless the performance team has it | `ct-plugin` | 70 plugins invite large sets | Under 0.1 % of a core when silent; wakes in the same block |
| 6 | **One voice allocator** per chunk that says whether a key is down, with glide, pedal and stealing | planned W1, adopted W2 | `ct-dsp` | Several instruments carry their own copy | Copies are gone; note edges below -60 dB |
| 7 | **Data block:** small lists and curves in the saved state. Recordings up to 30 s come with row 9 | planned W1 | `ct-core` | A machine per drum, recordings, learned curves | Bit for bit after save and load; unknown blocks from newer versions are kept |
| 8 | **Notes into effects,** optional per plugin, off by default | planned W1 | `ct-core`, `ct-plugin` | Overspill's pad gesture | An effect that does not ask for notes looks the same to the host as today |
| 9 | **Recordings of our own** (`ct-bank`): made by our models, seeded, computed in the background, shared by all copies | planned W4 | new crate | Snippet, Handover, later Husk | Chosen recording ready in 0.5 s; at most 30 MB; silence until ready |
| 10 | **Factory wavetables** as formulas in code, no files | done in Loom and Compass | plugins | Handover reuses them | Alias below -80 dB |
| 11 | **Separate outputs** | planned W1 in the shell, no user yet | `ct-core`, `ct-plugin` | A Drum Rack with one drum per pad already gives mixer strips. Rudiment gets them only if Gate A shows the need | Host passes 0, 1 or all outputs without a fault |
| 12 | **Output knob** where it is missing: Latch, Pump, Slowtime, Scatter, Skew, Chorale, Graft, Hush, Orchard, Cloudbank, the reverbs | planned W2 | plugins | Level matching by hand is impossible | Every plugin has one, named Level |
| 13 | **Pitch as a target of movement** (`note_pitch`, 24 semitones at full depth) | planned W1 | `ct-core` | Sirens, scoops, alarms in 29 plugins at once | +12 semitones at half depth within 1 cent; without a route bit for bit as before |
| 14 | **Scale awareness.** One function: "Follow Live" reads the key from Shared Key, or tunes to the notes just played | planned W1 and W2 | `ct-core`, six plugins, `m4l` | A wrong key is the commonest way to make Chorale and Sympathy sound bad | Heard within 300 ms; correct for every scale in Live's list and for a loaded tuning |
| 15 | **One swing law,** 50 to 75 % | planned W1 | `ct-core`, `m4l` | Five devices differ today | Same number, same groove, within 0.1 ms |
| 16 | **Shared sound parts** (4.3, last row) | planned W2 | `ct-dsp` | Each is needed twice | Figures in the briefs and in 08 §4.1, 10 §3.2 |

**Two corrections from reading the code**

- The converter module cannot be called `grain` as report 09 suggests. `ct_dsp::grain` already exists and holds the grain engine. Use `ct_dsp::converter`.
- Report 13 wants to move the spring of Places into the shared code. Places renders its spring **once** into a stored response (`plugins/places/src/place.rs`). A spring that answers feedback and can be kicked is new work, listed under sound parts.

**Merged so that nothing is built twice**

| Proposed several times | Built once as |
|---|---|
| Seven additions, seven saws, Gather, hoover, pitch sweep for Vesper | One parameter list, one owner |
| Snapshot, Offcut, Spool, attacks of Flint, `ct-sample` | `ct-bank` and Snippet |
| Ringing resonator in Rudiment and in Thud | Struck resonator in `ct-dsp` |
| 12-bit and 8-bit colour in 09, in 10 and in Keepsake | `ct_dsp::converter` |
| Howling pair (08) and triggers (13) for Sluice | One visit to Sluice, reserve |
| "If you are looking for" page, sounds index, tags, catalogue | One index in the catalogue |
| Numbers and Racks in 14, 15 and 17 | Rows 2 to 4 here, Racks in the loader |

## 6. Native integration

| Item | Status | Route |
|---|---|---|
| Racks (`.adg`) as the main way to load a sound or a kit track | Writer done, untested in Live; wave 3 fills it | Touch switched on inside the Rack, eight named macros, one folder per use |
| `.vstpreset` files | Writer done, untested | Second choice. Do not ship both, or every sound appears twice |
| Whole Live Sets | planned W5 | Saved by a person in Live. **Never written by script:** hand-made Sets have crashed Live (17 §1) |
| Knobs in useful eights on Push | planned W2 | 51 groups in 37 plugins are cut by a page edge today (14 §3.3). Page 1 macros, page 2 opens with Touch |
| Names that make sense alone | planned W2 | "Filter attack", not "Attack". 120 bare names in 36 plugins today |
| Category per plugin | planned W1 | So that Live's own tags fit |
| Shared Key, a small Max device for scale, root and tuning | planned W1 | Only Max can read the Set's scale. Six plugins get "Follow Live": Chorale, Sympathy, Wand, Zither, Satchel, Graft |
| Gridwork: finger position per step | planned W3 | Needs row 1 of section 5, or sends a plain controller |
| Drum Rack kit | planned W3 | After step 4 of Gate A |
| Ask Ableton to list our instruments as touch-ready (MPE) | planned, owner | Until then players switch it on by hand or load a Rack |
| Preset names in the host's own menu | reserve | One report says Live shows only "Default" (14 §3.4) |

**Push 3 without a computer** runs our Max devices only. That set has no drum kit, no electric piano and no analogue-style polysynth. If the owner plays that way, three devices move into wave 3 and 4: a drum kit, an electric piano, and Burnish M (section 14, question 1).

**Wording.** Say "for Live 12; the Live 13 beta is untested". Live 13 is expected in early 2027 [snippet, 15].

## 7. Interface and presets

| Item | Status | What |
|---|---|---|
| One picture per plugin that shows the true state | done | Keep. New plugins name the question their picture answers |
| Layout pass | planned W1 | Even lines, first macro larger, touch strip always in the same place, no window above 620 points, compact size (15 §4.5) |
| Preset browser | planned W2 | Filters by use and character, favourites, keyboard, same loudness while trying, own presets with notes (15 §4.4) |
| Uses | planned W2 | 15 uses, one per preset. 727 of 889 unclear ones can be decided by a tag they already have, 162 by a reader |
| Tags | planned W2 | 67 fixed words in four lists instead of 747 |
| Marks | planned W2 | *Moves*, *touch*, *camera*, *sidechain* are computed, never typed |
| Start sound and one hint | planned W2 | A sound worth keeping within three minutes for four of five new players |
| Sounds that seem broken without pressure | running, checked in W2 | "Swell" presets at -43 to -56 LUFS until pressed. **Rule: no sound starts below -30 LUFS without a finger** |
| Search by legend | planned W2 | "House piano" or "dub echo" finds something. Whether model numbers are search words is question 2 |

**One word, one meaning.** The word file in `ct-evaluate` is running. This plan fixes the clashes it must contain:

| Word | Means only | Not for |
|---|---|---|
| Ring | how long a struck thing sounds | ring modulation (**Clang**), the light gate's tail (**Afterglow**), a machine in Rudiment (**Struck**) |
| Space | built-in reverb of an instrument | Room, except in a modelled room |
| Brightness | how bright the source is | Brilliance |
| Drift | slow wander of pitch | Wobble is for tape |
| Snapshot | not used | a stored setting in many programs; our instrument is Snippet |

**A preset is accepted when** it has a use, a sentence that says what it is for, a level within 3 LU of its plugin, a distance of at least 3 audible steps from its nearest neighbour, something for pressure or slide where that makes sense, and one keep vote from a person. Twelve loved sounds beat thirty filled places.

## 8. The improvement loop

Status: tools running in `ct-evaluate`, the loop itself planned from wave 2 on.

```
measure  ->  criticise  ->  fix one thing  ->  measure again  ->  a person listens
   ^                                                                    |
   +-------------------------- not yet -----------------------------------+
```

1. **Measure.** The scans of section 10, on the changed plugin only, under three minutes. Everything at night.
2. **Criticise.** By someone who did not build it: what would a player dislike first? One page, ranked, at most five points. Numbers alone may not be called a critique.
3. **Fix** the first point only. Several changes at once hide which one helped.
4. **Measure again** with the same phrase and both random starts. A difference counts only when it is at least twice the sound's own spread.
5. **Listen.** Old against new, blind, at equal loudness within 0.2 LU.

**Stop when**

- all gates pass and the last round changed nothing by more than one audible step: finished;
- two rounds in a row brought no gain: write down the best number, park it in `KNOWN_FAULTS.md`, go on;
- three rounds have been spent on one plugin in one wave: stop, whatever the state;
- a fix makes another gate fail twice: take it back and change the design instead;
- a listener prefers the old one: the old one stays, even if the numbers of the new one are better.

**Never** change a limit so that a plugin passes. A limit changes in the one file for limits, with a reason, for everybody. When an ear finds a fault, first write the test that would have found it.

## 9. The system that keeps it consistent

### 9.1 One catalogue

Status: planned W1. Two halves exist: the plugin list of `ct-suite` and the `index.json` of the Max devices.

```
plugin code + presets.json + kits.json + Max index  --generate-->  catalogue.json
quality.json (measured) + quality.yaml (written by people)  -------------^
                                     |
     README numbers, ROSTER, KITS.md, manual, website, search index, tags,
     Racks and their folders, installer lists, issue forms, agent data
```

- Nobody edits `catalogue.json`. The build makes it and fails when a generated text in the repository differs.
- A plugin's folder is its only home. A fact that is needed twice is generated.
- `packaging/parts.json` stays the one description of folders and parts for the installers and reads its counts from the catalogue.
- Three more files are checked by machine: `ids.lock` in each plugin, the word file, and `reserved_words.txt`.

### 9.2 Grades

| Grade | Means | Who can give it |
|---|---|---|
| Draft | Builds and passes the battery. **All 70 are here** | machine |
| Bronze | Numbers locked, words, pages and layout checked, presets with uses, manual page | machine and one reviewer |
| Silver | Opened in Live on Windows and macOS: save, reopen, automate, freeze, Push pages | a person with Live |
| Gold | Heard by at least five musicians, weak sounds removed, Racks and a demo set | people |

A normal release holds Bronze and better. Drafts are a separate download.

### 9.3 Sounds that stay the same

Every plugin has a sound revision. It rises when a reference render changes beyond the limit. An old set opens with the old revision and offers the new one. Status: planned W1.

### 9.4 Names and rights

- Real product names: in `Inputs/`, in this plan, in NOTICE and on one documentation page. Never in the name of a plugin, preset, tag, knob, kit, file or picture. Agent data may carry them if the owner agrees (question 2).
- Presets that break this today: words such as 808, Suitcase, Clavinet and Reese in ten plugins and `kits.json` (15 §9.10). Status: planned W2, then checked by machine.
- Code is read only under permissive licences and is credited. Nothing from a ROM, a preset or a panel is copied.

**Working names in this plan.** Web search only, 28 December 2026. No trademark register was open to us, so a person must look before release.

| Name | Was called | Search result |
|---|---|---|
| Burnish | Burnish | No hit in two searches |
| Stoke | Stoke | No exact hit. [Strokes](https://www.pluginboutique.com/products/11892-Strokes) and [Stoq](https://www.kvraudio.com/product/stoq-by-xoxos/details) are near [snippet] |
| Pleat | Pleat | No hit in two searches |
| Jackdaw | Quill | [Quill](https://midi.org/?p=7294) is a prototype of a sound-capture instrument that may become a plugin [snippet]. Jackdaw: no hit |
| Snippet | Snapshot, Spool, Offcut | No exact hit; an old, withdrawn synth was called [Snip](https://www.kvraudio.com/get/1091.html) [snippet] |
| Handover | Relay | No hit. Baton was dropped: an [equaliser](https://www.kvraudio.com/product/blonder-tongue-audio-baton-by-antelope-audio) has it |
| Overspill | Throw | No hit; [Overflow](https://www.kvraudio.com/product/overflow_by_sound_consulting) is near [snippet] |
| Husk (reserve) | Flint | No hit. Oddment, Remnant and Plectrum were dropped: all three are music products |
| Shared Key | Shared Key | No hit |
| Loom | in the suite today, becomes a mode of a plainly named tool | Clash with [Loom II](https://www.pluginboutique.com/products/3854-Loom-II) (15 §9.7). Owner decides before the first release |

### 9.5 One budget for the processor

Status: planned, numbers are proposals until the performance team has finished.

| Case, 48 kHz, 64 samples | Limit |
|---|---|
| Any silent plugin | 0.1 % of a core |
| Simple effect | 5 % |
| Heavy effect, or eight voices | 15 % worst block, 10 % aim for new plugins |
| The reference set: the kit "Four on the floor" playing, 6 tracks and 11 plugin instances | 40 % of one core |
| Fifty plugins of which forty are silent | 45 % of one core |

## 10. Quality gates, with numbers

Status: about a third is covered by the common battery (done), the scans are running in `ct-evaluate`, the rest is planned in the battery (W1). Most limits are proposals from 22 §3 to §7, to be tuned on the first full run.

| Gate | Pass |
|---|---|
| Loudness of one note, velocity 0.8 | peak -18 to -9 dBFS |
| Loudest preset, four notes, full pressure | at most +6 dBFS true peak; new plugins at most 0 |
| Constant offset | below -60 dBFS |
| Turning any knob | click below -60 dB; change of engine below -45 dB |
| Note start, release, stolen voice | below -60 dB |
| Alias | plain waves -80 dB; drive, folding and FM -60 dB, at the extreme -48 dB; stated exceptions in NOTES |
| Silence after the tail | effects -100 dBFS, instruments -90 dBFS, or a hiss that can be switched off |
| Latency | exact to the sample; Mix at 50 % flat within 0.1 dB |
| 44.1 to 192 kHz | loudness 0.3 LU, pitch 1 cent, decay 5 % |
| Knob travel | at least 5 audible steps from end to end; at most 25 % dead travel; no 5 % move with more than 20 % of the effect |
| Loudness inside a plugin | 90 % of sounds within 3 LU of the middle one |
| Effects at their default | within 1 LU of bypass, and clearly heard |
| Pressure and slide | at least 4 audible steps, half of it within 15 ms, the other notes unchanged below -80 dB |
| Without pressure | no preset below -30 LUFS |
| Bend | within 2 cents over ±48 semitones |
| Movement | rate within 0.01 %, steps on the grid within 1 ms, note on the grid gets its own step |
| Parameters | at most 63, first eight are macros, no group cut by a page |
| Load | section 9.5 |
| Formats | `clap-validator` and `pluginval` at strictness 8 without a fault |
| Legend sounds | the figures in the brief are met, **and** a listener chooses it in 10 of 12 blind pairs (22 §8.3) or writes a plain verdict. Without it we say "in the spirit of", never "sounds like" |

## 11. Risks

| Risk | Sign | Answer |
|---|---|---|
| Nobody listens | Wave 3 is merged and Gate A is empty | No wave 4. More plugins make every other problem larger |
| Live does not send bend per note even with 16 channels | Tests 3 and 4 fail | Racks with touch on, then ask Ableton, then Max helpers. Do not promise it before |
| 16 channels add 2,096 helper parameters and Live opens an empty panel | Test 1 | Hide them in the wrapper; if that fails, offer the change to the wrapper's authors and stay with one channel |
| Racks do not load | 17 §9 tests 3 to 5 | `.vstpreset`, then Racks saved by hand |
| The sweep touches 70 folders and breaks sounds | Reference renders differ | Renders before the sweep starts; one plugin at a time; no sound features in wave 2 |
| Two streams edit the same code | Same folder in two lists | Section 4.8; the coordinator holds one table of owners |
| Free rivals appear faster than we build | In late 2026 alone: a circuit-modelled mono, [CA-72](https://musictech.com/news/gear/minimoog-model-d-plugin-model-ca-72-free/), a modelled [concert piano](https://www.synthtopia.com/content/2026/12/14/free-physically-modeled-concert-piano-resonant-grand-for-mac-windows/) and a modelled [electric piano](https://synthtopia.com/content/2026/12/16/rubigo-electric-piano-is-a-free-physically-modeled-rhodes-style-instrument), all free [snippet] | Every brief says why ours and not that. If the answer is weak, do not build |
| Patents | US 10199024 B1 (tonewheel tones from audio, perhaps until June 2037), a possible one on separate lanes in wave rows, US 8,145,496 (gestures over repeated slices, until October 2030) near Scatter | A person reads the claims before release of Drawbar's vibrato and before Scatter ships. Handover uses one row without separate lanes |
| Names | Project folder and possibly the public name contain "ableton". "TR-808" is a registered US mark for plug-in software [snippet, 15] | Owner decides (questions 2 and 4) |
| Vesper becomes a machine nobody understands | 35 knobs grow to about 60 | One owner, eight macros that suffice, and Burnish and Stoke take what does not fit |
| Unsigned files are blocked on some Windows 11 machines | 16 §1 | Say it on the download page; sign after the first release |

## 12. What we refuse to build, and why

| Refused | Why |
|---|---|
| A concert grand as an instrument of its own | Value depends on being heard alone, where a model is judged hardest. Free modelled ones exist now. A plain bright piano for stabs comes inside Snippet |
| The tape-keyboard as a plugin | Its two ideas, one fixed take per key and a tape that ends, are two switches in Snippet |
| Realistic orchestra, solo violin, saxophone, choir with words, workstation sets | They live from recordings of players. We would disappoint and could not ship the content |
| Strummed acoustic guitar, nylon guitar | Same reason. If strings are ever extended, only an electric bass |
| Recorded acoustic drum kits, famous breaks | Rights, and size |
| The exact recorded cymbals of the 909, the sounds of the LinnDrum | They are recordings in a ROM. We rebuild the storage and play our own drums through it |
| Exact named patches of the D-50, Fairlight, Wavestation, DX7 | Copying content. We rebuild the technique |
| Patch-cord synthesizer, FS1R, Nord Modular, Kyma | Max for Live exists. High effort, few players |
| A plugin only for breaks | Simpler slices, Scatter plays with slices |
| Pipe organ and accordion, trautonium, hurdy-gurdy, handpan as new plugins | Good research, no sign yet that anyone would use them. A preset or Rack that people keep would reopen the question. Handpan shapes are also in court |
| Another 303, string machine, combo organ or "808 plugin" | We have them, or they are one choice in a plugin we have |
| Six-note mode in Stoke | Vesper does chords |
| Live Sets written by script | They have crashed Live |
| Turning any audio into an organ | The claims of US 10199024 B1 |
| Separate loop points per lane in a wave row | Possible patent, not cleared |
| Learned music separation, voice cloning, names or tags written by a model that has not heard the sound | No clean rights, or no truth in it |
| Skins that imitate hardware | Not ours, and our pictures say more |

## 13. The order in one list

| # | Thing | Wave | Kind |
|---|---|---|---|
| - | Groundwork: rows 1 to 8 and 12 to 16 of section 5 | 1, 2 | framework |
| 1 | Vesper grown up | 3 | extend |
| 2 | Rudiment with a machine per drum group, Thud with a struck body | 3 | extend |
| 3 | Drum Rack kit and Gridwork's slide lane | 3 | Max, Rack |
| 4 | Tine with measured tables and a plucked type | 3 | extend |
| 5 | Anvil with object tables | 3 | extend |
| 6 | Burnish | 4 | new |
| 7 | Jackdaw, clavinet type first | 4 | new |
| 8 | Pleat | 4 | new |
| 9 | Stoke, if its trial says yes | 4 | new |
| 10 | Snippet | 5 | new |
| 11 | Overspill, if the pad gesture works | 5 | new |
| 12 | Handover | 5 | new |

This differs from the critic's order in two points. Extensions come before all new plugins, because they are cheaper and players can hear the difference at once. Stoke moved down, because a free, open, circuit-modelled rival with a feedback knob appeared in October 2026 [snippet].

**Reserve, in order:** Zither's buzzing bridge, Drawbar's second generator, chord and strum Rack, Husk after its Rack, Sluice (howling pair and triggers), Sextet's own lengths, Pixel's filter, Keepsake's converters, Spiral's Lamp, Graft's Mouth, Wand's ondes tone.

## 14. Questions only the owner can answer

Answered on 28 December 2026 (details in [DECISIONS.md](DECISIONS.md)): question 1, both ways, so the Max drum kit and electric piano move forward; question 3, later, so new plugins wait; question 4, the suite becomes **Openata**, lives in the repository `andenick/Openata`, and its tools get plain names instead of brands, merged into about 35 (REBUILD.md, being written). Questions 2, 5 and 6 are open, and the plan's assumptions hold until they are answered.

1. Is your Push 3 the standalone model, and do you play it without a computer? If yes, a Max drum kit, a Max electric piano and Burnish M move forward.
2. May model numbers such as "808" and "909" be search words in the shipped product, or only appear on one documentation page? This plan assumes the page only.
3. When can you do steps 1 to 4 of Gate A, about two evenings, and who are the two to five listeners?
4. Public name and repository name without "ableton", and does *Loom* keep its name?
5. Who looks up the names in the registers and reads the claims named in section 11, or do we leave Drawbar's new vibrato out?
6. First public release after wave 3 with about fifteen heard plugins and the rest as "Drafts", or everything at once? This plan assumes the first.

## 15. What this plan does not know

- Nothing was heard, built or run for it. Status words rest on the repository, its documents and a reading of single files. Uncommitted work of other teams may already have changed some of them.
- Reports 08 to 15 were read in full except parts of the long table in 13. Of 16 to 22 the conclusions and the framework sections were read, not every brief.
- Three sites could not be reached from this session (Ableton's help pages, KVR, Bedroom Producers Blog), so every fact about free rivals and pads is a search result only.
- Effort figures of the reports were made separately. They are good for order, not for dates.
