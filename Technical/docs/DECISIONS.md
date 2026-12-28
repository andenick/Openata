# Decisions

Every choice that a reasonable person might have made differently, with the reason and what it costs. Evidence is in `Inputs/research`. "Open" marks what only a test in real software can settle.

## Scope

| Decision | Why | Cost or alternative |
|---|---|---|
| "Every possible useful tool" became 40 effects, 23 instruments and about 30 Max for Live devices | The surveys (02, 03) ranked what adds something over Live's own devices and good free plugins | Left out: full-size neural amp loader, sample library instruments, vocal isolation. They need models or content that cannot be made or licensed here |
| Two product lines: plugins (CLAP, VST3, AU) and Max for Live devices | Push 3 in standalone mode runs no third-party plugins, only Max for Live (reported by Ableton's help pages, 01) | The Max devices are smaller and written separately, in generated gen~ and JavaScript |
| No emulations of named products; plain English names | Trademark and honesty | Names are not trademark-checked |

## Plugin technology

| Decision | Why | Cost or alternative |
|---|---|---|
| Rust, `clack` for CLAP, `clap-wrapper` for VST3 and AUv2 | One implementation for all formats under MIT or Apache licences; memory safety on the audio thread | JUCE is AGPL or paid; nih-plug's VST3 bindings are GPL |
| All plugins in one library | One download of a few megabytes instead of 63 copies of the same framework | Audio Units allow four plugins per library, so macOS gets one component each |
| Parameters exposed as 0 to 1, with our own text | Skewed knobs behave the same in every host | A host that ignores our text shows bare numbers |
| At most 64 parameters, the first eight are the macros | Live opens the panel empty above 64; Push shows banks of eight in declaration order (seen in Live's Push scripts, 01) | Large step sequencers use 16 steps |
| Instruments offer MIDI and MPE on 16 channels through the wrapper | With one channel, bend and slide from the other fifteen moved the plugin's first knob instead of the note (45 of 48 controllers). With 16, a VST3 test host shows that they reach only their own note, on all 29 instruments | The wrapper adds 2,096 helper parameters. Our patch hides them (`Technical/patches`). **Open:** how Live treats them |
| Effects receive no notes | Same helper parameters, for little use | Pump and Tracer trigger from beat, sidechain or level |
| Parameters cannot be modulated by CLAP hosts | Smoothing and undo stay simple | Bitwig modulators act as automation |
| Audio runs in chunks of at most 32 samples, cut at notes | Sample-accurate notes with cheap control-rate code | About 1 % overhead |
| Effects that heard nothing and gave nothing for 30 s, or for their tail if that is longer, are not run until something comes in, a knob moves or the transport changes | A silent VST3 track would cost as much as a playing one, because the wrapper does not tell the host that a plugin sleeps | An LFO of the plugin's own stands still meanwhile. Utilities always run, because they measure silence. Instruments do not rest yet: latched notes and the song's grid must be looked at one by one |
| Copies of an effect start up to 40 ms apart inside | Otherwise every Fourier transform of a set falls in the same block | Two copies are no longer sample for sample the same if an LFO runs free or a transform frames the sound |
| Output that is not finite is silenced, counted and the plugin reset | Speakers and ears first | A bug could hide; the counter is shown to agents and every test requires zero |

## Interface

| Decision | Why | Cost or alternative |
|---|---|---|
| `egui` drawn with OpenGL | Works in all three systems, renders the same picture offline for tests and docs | Apple has deprecated OpenGL; it still works |
| One flat colour per family with ink drawing on it | Recognisable at a glance, clear on Push-side lighting, no imitation hardware | Not to everyone's taste |
| Ten family colours chosen by a program | Ink contrast of 6:1 or more, and still told apart with the common kinds of colour blindness (smallest distance 8.8 in OKLab times 100); a test enforces both | The hues are less even than a designer's palette |
| Knob arcs start at the default, not at the minimum | The window shows at once what was changed | Unusual at first |
| Fonts: Atkinson Hyperlegible Next and Mono | Made for legibility, open licence | No arrows, sharps or flats |

## Agents

| Decision | Why | Cost or alternative |
|---|---|---|
| Off until the user switches it on, with a read-only level | A music session is private and loud mistakes hurt | One extra step |
| One local program (`common-tone mcp`) speaking the Model Context Protocol, plus the same functions as commands | Works with any agent, needs no cloud and opens no network port | Agents that cannot start a program cannot connect |
| Agents try settings offline on recorded audio, level-matched, before changing the live sound | An agent cannot hear; numbers for each candidate replace guessing, and louder is not mistaken for better | The recording is up to the last few seconds only |
| Every agent change is one undo step and is shown on the knobs for four seconds | The musician stays in charge | |
| Bridge, a Max for Live device that lets an agent work on the Live Set, although our own research (`Inputs/research/06`, section 12) advised against another Live control server and against Node in our devices | It was asked for, and the best server we found, Producer Pal, has no access control by design. That is the point of Bridge: Access opens Off every time, nothing in the Set can switch it on, it has levels (Read, Control, one switch for each kind of change), protects your notes, and opens no network port | A second server beside Producer Pal and others, with fewer functions. More to maintain. It depends on `node.script`, is untested in Live and on Windows, and does not run on Push standalone. Whoever already uses another server loses nothing by leaving Bridge out: the rest of the suite does not need it |

## Movement, touch and camera

| Decision | Why | Cost or alternative |
|---|---|---|
| Automation is built into the shared engine: three LFOs, a step row, a recorded knob move, loudness, touch and camera, with sixteen routes | Every plugin gets the same tools at once, learned once | Movement settings are not host parameters, because Live hides devices with more than 64. They are saved in the session, in presets and in undo |
| A mover adds to the knob; the knob and the host's automation stay where they are | Live's automation and ours can work together, and switching movement off restores the sound exactly | The host does not show the moving value; the ring on the knob does |
| Recording a move works by watching the parameter, not the mouse | It also records Push encoders and host automation | One recorded move at a time per plugin |
| The camera runs in its own program and passes numbers through a small shared file | A plugin asking for the camera inside Live would need Live's own camera permission and could take Live down with it. No picture leaves that program | A second program to start |
| Written from scratch, with Google's published hand models. The two closest public projects were not used: LOWK Hand Chords allows no commercial use, jweb-hands-landmarker is GPL | This suite is free to use for anything | More work |
| Every instrument has the same Touch group: Press to, Press depth, Slide to, Slide depth | The main player uses Push pads. The same four knobs are in the same place everywhere | Four of the 64 parameters |
| "Like the OP-X" was read both ways: as the OB-style analogue synth (Vesper) and as a pocket synth with a sequencer (Satchel) | The name fits SonicProjects' OP-X and teenage engineering's OP series | Neither claims to imitate the product |
| Large preset collections live in `presets.json` beside each plugin, in groups, and are built into the plugin | Sound designers can work without touching code | A new collection needs a new build |

## Our own versions of well-known products

| Decision | Why | Cost or alternative |
|---|---|---|
| "Replicating" a commercial product means building what it does for a musician with our own code: the function, the published technique, the kind of sound | Functions and techniques are free to use unless a patent runs; code, samples, presets, trained models, artwork and names belong to their makers | Results are comparable, not identical |
| No commercial product is opened, decompiled or sampled. Sounds come from synthesis, or from recordings whose licence allows passing them on | The suite must stay free for everybody, for any use | Instruments that live from recordings (pianos, orchestras, session players) can only be as good as open recordings allow |
| Product names appear only in documentation, to say what something is comparable to | Nobody may mistake this for their work | Less easily found in searches |

## Names

Decided by the owner on 28 December 2026, after five rounds of suggestions. Every name went through web searches; the suite name also through GitHub, npm, PyPI and crates.io. That is not a search of the trademark registers, which could not be opened from here. A person should do that before the first release.

| Decision | Why | Cost or alternative |
|---|---|---|
| The suite is called **Openata** (open + sonata) instead of Common Tone | The owner wanted one word, open source, musical and historical. Nothing with this name was found | One rename across the whole project, done once, before the first release and after the running work ends. All plugin identifiers change with it, so anything saved with an earlier build will not load |
| The project moved to a new repository, `andenick/Openata`, with its full history | "Ableton" is another company's trademark. We may say "for Ableton Live", but not build our name from it. The owner made the new repository | The first repository, `open-source-ableton-plugin-suite`, stops at commit f2f7db5 |
| The tools have no brand names. Each is called what it is: Synth, FM Synth, Sampler, Drive, Guitar FX. Hosts show "Openata Synth" | The owner prefers it. Beginners find a tool by what it does, and there is nothing to clash with. A search of the old names had found 17 that another product already uses for the same kind of thing | Plain names are harder to find on the web. All identifiers change, once, before the first release |
| Fewer, bigger tools: the 70 plugins become about 35 with modes inside | The owner chose it over one tool per job. Shorter list | Each window is fuller, and 64 controls have to cover several modes. The plan is in REBUILD.md |
| The light Max for Live versions have the same name plus "Lite" | You see at once which is which | |
| Presets and kits keep their descriptive names | Sounds need names you can remember | Words borrowed from products or artists still go |
| Inside the code, the prefix `ct-` becomes `oa-` | `ct` stood for Common Tone and would mean nothing | Done in the same step |
| Research reports, earlier handoffs and the progress log keep the old names | They are records of what was written then, and `Inputs/` is never changed | Readers meet the old name there |

## What the owner answered

| Question | Answer | What follows |
|---|---|---|
| How is Push 3 used? | Both on its own and with a computer | A drum kit and an electric piano for Max for Live move forward, because Push on its own runs only those |
| Computer and interface | Windows 11 and an Apollo with its own processors | The Windows installer comes first. The Apollo's processors run only Universal Audio's own plugins; ours run on the computer |
| Which sounds first? | Analogue synths, drums, keys, mixing and mastering, all four | The sweep keeps an even pace over the four |
| How are the pads used? | Chords and melodies, finger drumming, step sequencing, playing effects | All four are tested for every plugin they apply to |
| Which music? | Electronic, hip-hop, ambient and film, songs and bands | Preset groups cover all four |
| When is the first test in Live? | Later, keep building | We extend and repair what exists. New plugins wait until someone has listened (Gate A) |
| Buffer size in Live | Not known | Tests run at 64 samples, and the guide explains how to choose |
| Plan for the 35 tools ([REBUILD.md](REBUILD.md)) | "Happy with where you place all the stuff. Take the answers that I already have and then go" | The homes of the eight extra plugins stand |
| FM Synth | May be a tool of its own if its knobs differ from the other synths. Two FM synths are fine if each has its own controls, purpose and presets. "Think a little bit more openly" | FM leaves Digital Synth. Whether it becomes one or two tools, and what else deserves its own, is decided by the design round of 28 December |
| Groovebox | "Whatever you think is more appropriate" | It becomes **Step Synth**, because it plays one sound with one pattern |
| Synth Lite | "A synth should definitely have chords" | It is built new with many voices; Nettle M stays as its bass |
| Pads and controls on Push | Pressure, slide, left and right, touch strip and knobs must each have a function, in chords "of any number and any magnitude", and perform well | Eight voices are too few. Every instrument gets a voice count, a gesture table and a load test with large chords |
| Live and Push | The owner gives access on 29 December. Until then, build and test without it | **Gate A is lifted for building**: new tools may be built before anyone has listened. It still holds for the release |
| Rhythms of the world | Research them all and build rhythm tools that also play Ableton's own sounds. The owner's collected sources are on the computer that has Live | Our data has a place for them; they are added when access is given |
| A large orchestral and film instrument | Wanted, with many sounds and layered effects | Design round of 28 December |
| Version for the major IDEs | "Just note that we're going to build that" | Noted in [briefs/ide_version.md](briefs/ide_version.md). Nothing is built now |

## Testing

| Decision | Why | Cost or alternative |
|---|---|---|
| Every plugin passes one common battery and proves its own claim with numbers | 63 plugins cannot be judged by ear here | Sound quality still needs musicians |
| Formats are checked with `clap-validator` and `pluginval` at strictness 8 | Independent programs written by others | They are not Live |

## Open

1. Nothing has been run in Ableton Live, Max or on a Push. `LIVE_CHECKLIST.md` is the list to work through.
2. macOS and Windows builds are only made and checked by the GitHub workflow.
3. Bundles are not signed or notarised. That needs paid developer accounts.
