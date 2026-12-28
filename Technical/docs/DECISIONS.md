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
| Instruments offer MIDI and MPE for one channel through the wrapper | Otherwise Live's pitch bend never reaches VST3 instruments | The wrapper adds 131 helper parameters. **Open:** whether Live counts them towards 64 |
| Effects receive no notes | Same helper parameters, for little use | Pump and Tracer trigger from beat, sidechain or level |
| Parameters cannot be modulated by CLAP hosts | Smoothing and undo stay simple | Bitwig modulators act as automation |
| Audio runs in chunks of at most 32 samples, cut at notes | Sample-accurate notes with cheap control-rate code | About 1 % overhead |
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
| The repository becomes `openata` | "Ableton" is another company's trademark. We may say "works with Ableton Live", but not build our name from it | The owner renames it on GitHub; the program that connects this session to GitHub does not allow it. Old links are forwarded |
| The wavetable synth is called **Zoetrope** instead of Loom | Loom II is a synthesizer already on sale. A zoetrope turns a strip of still pictures into motion, as the synth does with a strip of waves | |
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

## Testing

| Decision | Why | Cost or alternative |
|---|---|---|
| Every plugin passes one common battery and proves its own claim with numbers | 63 plugins cannot be judged by ear here | Sound quality still needs musicians |
| Formats are checked with `clap-validator` and `pluginval` at strictness 8 | Independent programs written by others | They are not Live |

## Open

1. Nothing has been run in Ableton Live, Max or on a Push. `LIVE_CHECKLIST.md` is the list to work through.
2. macOS and Windows builds are only made and checked by the GitHub workflow.
3. Bundles are not signed or notarised. That needs paid developer accounts.
