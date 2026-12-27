# 03. Instruments and MIDI tools: landscape, licences, gaps, ranked build list

Research date 2026-12-27. For Common Tone (MIT/Apache; Rust + CLAP/VST3/AUv2; Max for Live for Push standalone and MIDI Tools).

## 0. How to read the evidence tags

- **VERIFIED**: I read the primary source itself. Here that means files in a cloned Git repository (commit dates in section 3).
- **REPORTED-P**: the source is a primary page (ableton.com, help.ableton.com, docs.cycling74.com, vendor page), but the host was blocked, so I saw only search-engine extracts of it. Treat as REPORTED. Re-read the page before coding against it.
- **REPORTED**: secondary source (press, retailer, forum, blog).
- **MEMORY**: my background knowledge, no source fetched. **UNKNOWN**: looked for, not found. **JUDGEMENT**: my own assessment.

`www.ableton.com` and `docs.cycling74.com` could not be fetched from this session. Nothing about Live, Push or Max below is VERIFIED unless it cites a repo file.

## 1. Conclusions first

1. **Live 13 has closed part of the drum and step-sequencer gap.** It is in public beta, due early 2027 [A1, A2]. It adds Drum Synth (nine categories, 20+ engines), a Step Sequencer clip type, Looplet, Round Robin racks and 32 macros. Do not lead with "an 808 synth" or "a step sequencer".
2. **The open instrument gaps are organ, winds/brass, vocal tract, string machine, scanned synthesis, vector and drone/feedback.** None appears as a dedicated instrument in the Live device lists I could see (section 2). That is an inference from incomplete lists, not a statement by Ableton.
3. **Permissive DSP already exists for most of this list.** The key asset is `sourcebox/mi-plaits-dsp-rs`: a native Rust, `no_std`, MIT port of all the Plaits engines (24 slots) [G1, VERIFIED]. STK (MIT-style), DaisySP (MIT), string-machine (Boost), Open303 (MIT), msfa (Apache-2.0), Pink Trombone ports (MIT) and ymfm (BSD-3) cover much of the rest.
4. **The best-known open synths cannot be ported into an MIT/Apache repo.** Vital, Surge XT, Dexed's own code, Odin 2, OB-Xf, Helm, ZynAddSubFX, setBfree, Geonkick, RipplerX, Stochas, Cardinal and BespokeSynth are all GPL [VERIFIED]. Use them as references for behaviour only.
5. **MIDI Tools do not run on Push standalone** [A9, REPORTED-P]. Every note algorithm therefore needs a second shell: a real-time Max MIDI effect for Push, as well as the MIDI Tool for Live's Clip View.
6. **An agent cannot drive a MIDI Tool asynchronously.** Output that arrives late from `node.script` or `jweb` is rejected [G2]. Agents should set device parameters, or write clips through the Live API.
7. **Free is not enough of a pitch.** Vital Basic and Surge XT are already free. What seems to be uncommon is small, single-idea instruments with 8 controls, one live visualiser, a deterministic seed, and an agent interface (JUDGEMENT).

## 2. What Live already ships

### 2.1 Instruments

| Device | What it is | Edition / status | Tag |
|---|---|---|---|
| Drift | Subtractive, low CPU | All editions | REPORTED-P [A4, A5] |
| Meld | Bi-timbral, MPE, two macro-oscillator engines, 24 oscillator types (sine to swarm, FM, noise loops, ambient) | Suite | REPORTED-P [A4, A6] |
| Analog, Operator, Wavetable | VA; FM/additive hybrid; wavetable | Suite (editions: MEMORY) | MEMORY |
| Electric | Physically modelled electric piano, no samples or wavetables | Suite (edition: MEMORY) | REPORTED-P [A5] |
| Tension | Modelled string: two hammer types, pick, bow; fret, damper, soundboard | Suite (edition: MEMORY) | REPORTED-P [A5] |
| Collision | Mallet/noise into resonators, made with AAS | Suite (edition: MEMORY) | REPORTED-P [A5] |
| Bass, Poli | Max for Live synths | Suite | REPORTED-P [A4] |
| Granulator III | Granular, by Robert Henke | Suite | REPORTED-P [A7] |
| Sampler; Simpler, Impulse, Drum Rack, Drum Sampler | Sampling and drum racks | Sampler is Suite; Simpler, Impulse and Drum Rack are in Lite | REPORTED-P [A4] |
| **Drum Synth** (13) | Categories: Kick, Snare, Rimshot, Hihat, Clap, Tom, Percussion, Cymbal, FX. 20+ engines. Shared Pitch, Decay, Color, Volume. Velocity and MPE Slide to Volume and Timbre. Follows the tuning system | Live 13; edition UNKNOWN | REPORTED-P [A2]; REPORTED [B1] |
| **Looplet** (13) | Max for Live, four playheads on one sample | Suite 13, as a Pack | REPORTED-P [A2, A3] |

- Kick models include 808, 909 and CR-78 types; there is a "Zapp" rimshot, a Marbles clap, and FM, Metallic and Liquid models in FX (REPORTED, CDM hands-on [B1]).
- The Max for Live DS drum devices are deprecated in favour of Drum Synth (REPORTED-P [A2]).
- Instrument counts disagree between Ableton pages: 8/12/21 on one and 8/13/20 on another for Intro/Standard/Suite. Do not quote a number.

### 2.2 MIDI Tools (Clip View, Live 12+)

Standard and Suite have 14; Intro has none (REPORTED-P [A3]).

| Type | Built in | What it does |
|---|---|---|
| Transform | Arpeggiate | Same 18 styles as the Arpeggiator device |
| Transform | Chop | Splits notes into up to 64 parts, with gaps and variation |
| Transform | Connect | Fills gaps between notes; spread, density, rate |
| Transform | Glissando, LFO | MPE pitch glide; LFO on pitch bend, slide or pressure |
| Transform | Ornament | Flams and grace notes |
| Transform | Quantize, Recombine | Partial quantise; shuffle, mirror or rotate position, pitch, duration or velocity |
| Transform | Span, Strum, Time Warp | Legato/tenuto/staccato; chord strum curve; speed curve with up to 3 breakpoints |
| Transform | Velocity Shaper (Max for Live) | Looping velocity envelope |
| Generate | Rhythm | Up to 16 steps; Pattern, Density, Split, accents |
| Generate | Seed, Shape, Stacks | Random notes in ranges; drawn contour melody; chord voicings |
| Generate | Euclidean (Max for Live) | Up to four voices with rotation and velocity |

Sources: manual chapter [A8, REPORTED-P]; Recombine, Span, Strum and Time Warp detail from SOS and guides [B2, REPORTED].

Packs that fill more of the space (REPORTED-P):
- **MIDI Tools by Philip Meyer** (12.1+): Phase Pattern, Polyrhythm, Stages, Retrigger, Slice Shuffler [A9, A10].
- **Generators by Iftah** (12.3+): Sting (16-step acid lines) and Patterns (six-voice algorithmic drums) [A11].
- **Sequencers** (12.2+): SQ (with a Condition feature), StepArp, Rhythmic Steps (four lanes, nested subsequences) [A12].

### 2.3 Real-time MIDI effects and Live 13

- Arpeggiator, CC Control, Chord, Expressive Chords, MIDI Monitor, MPE Control, Note Echo, Note Length, Pitch, Random, Scale, Velocity, Melodic Steps (REPORTED-P [A13]; list may be incomplete).
- Expressive Chords turns single notes into chords. It arrived in 12.2; Chord Edit and Learn came with 12.3 (REPORTED-P [A14]).
- Live 13 Step Sequencer: per-row length, rate, direction and swing; per-step velocity, chance, repeat and pitch bend; converts to and from MIDI clips. Listed for all editions (REPORTED-P [A1, A3, A15]). A CDM reviewer wanted more direction options and gives a length range up to 128 steps [B1].
- Round Robin cycles notes through rack chains, all editions (REPORTED-P [A3]).

### 2.4 Push 3 facts that shape this list

- Standalone runs no VST or AU plugins; only Max for Live reaches it (REPORTED-P [A16]).
- Third-party Max devices are not guaranteed on standalone, and before Push 13.0b30 new samples cannot be loaded inside Max devices there (REPORTED-P [A17]). **Synthesised sources remain the safer choice on standalone, and the only one on the Live 12 line.**
- CORRECTED: the line above stated the sample limit without a version. Push 13.0b30 release notes, as quoted by file 01 and by the push3-max-lab guide, say samples can now be loaded onto Max devices. The guide measured it on a virtual Push only: the device needs a `live.drop` with Parameter Mode on. REPORTED (https://github.com/cardamien/push3-max-lab-live13, `guides/samples-from-push.md`).
- The MIDI Tools pack page says MIDI Tools are not available on Push standalone (REPORTED-P [A9]; page may predate Live 13). A developer memo from June 2024 also says they are not available for Push and that their parameters cannot be automated [G2, VERIFIED that the memo says so]. Live 12.3 did add a Push 3 Drum Rack layout for the Rhythm Generator (REPORTED-P [A14]).
- New in Live 13: `live.push` lets a device draw its own Push screen from a 960 x 160, 4-plane char (ARGB) `jit.matrix`. The Push 13 beta notes call the API under development and possibly breaking. Looplet uses it (REPORTED-P [A15, A18]). Behaviour on standalone hardware: UNKNOWN.

### 2.5 Plugin constraints for MIDI tools inside Live

- AU plugins have no direct MIDI output in Live; VST2/VST3 do. You route a second MIDI track's "MIDI From" to the plugin (REPORTED-P [A19]).
- Live merges channels when routing MIDI track to track (REPORTED-P [A19]). So per-note MPE from a VST3 note generator is likely to be lost on that route (inference; test it).
- CLAP hosting in Live: no evidence found. Treat as unsupported.
- Consequence: for Live, MIDI tools should be Max devices first. A CLAP/VST3 build is for Bitwig, Reaper, FL and similar.

## 3. Open-source implementations and licences

All licence statements in this section are VERIFIED from the repository's licence file, README or source header (cloned 2026-12-27; URL is `https://github.com/` + name). The date is the last commit.

### 3.1 Usable in an MIT/Apache repo (keep notices)

| Repo | Licence | Last commit | What to take |
|---|---|---|---|
| sourcebox/mi-plaits-dsp-rs | MIT | 2026-12-27 | Rust, `no_std`. Engines: VA, VA+VCF, waveshaping, FM, grain, additive, wavetable, chord, speech (naive, SAM, LPC), swarm, noise, particle, string, modal, kick, snare, hat, six-op FM, phase distortion, wave terrain, string machine, chiptune |
| pichenettes/eurorack | MIT for STM32 projects, **GPL-3 for AVR projects** | 2026-10-12 | `elements` (bow/blow/strike exciter, tube, resonator), `rings` (modal, sympathetic strings), `braids` (macro shapes incl. VOSIM, FOF vowel, bowed, blown, fluted), `clouds` (grains), `marbles` (looping randomness incl. a Markov T-generator), `tides2`, `stages` |
| thestk/stk | MIT-style | 2025-03-29 | Clarinet, Saxofony, BlowHole, BlowBotl, Brass, Flute, Bowed, BandedWG, Sitar, Mandolin, StifKarp, ModalBar, Shakers, Rhodey, Wurley, BeeThree, VoicForm, Mesh2D |
| electro-smith/DaisySP | MIT | 2026-09-28 | Analog and synthetic kick/snare, hi-hat, Karplus string, modal voice, VOSIM, formant and Z oscillators, particle, grainlet, drip |
| jpcima/string-machine | Boost 1.0 | 2022-02-19 | String ensemble with BBD model and Solina-type chorus; Faust sources for three-phase LFO and PWM |
| maddanio/open303 | MIT (Robin Schmidt, 2009) | 2019-09-17 | TB-303-type voice. The `open303/open303` fork carries the Unlicense instead; use the MIT one with its notice |
| google/music-synthesizer-for-android (msfa) | Apache-2.0 | 2017-09-12 | Six-operator FM core, DX7 patch semantics |
| aaronsgiles/ymfm | BSD-3 | 2026-12-09 | Yamaha OPM, OPN, OPL and OPLL families, plus SSG |
| PaulBatchelor/Soundpipe | MIT | 2020-08-06 | `voc` vocal tract (from Pink Trombone), FOF, FOG, PADsynth, bar, pluck, drip |
| SamiPerttu/fundsp | MIT / Apache-2.0 | 2026-03-03 | Rust graph DSP: band-limited saw/pulse, organ and Hammond wavetables, Moog, SVF, reverbs, oversampling |
| micknoise/Maximilian | MIT | 2025-01-04 | Granular and general synthesis |
| hundredrabbits/Orca | MIT | 2025-11-16 | Grid-language sequencing ideas |
| ideoforms/isobar | MIT | 2026-11-09 | Python patterns: Markov learner, L-system, Euclidean, arpeggiator, Perlin, Metropolis. **Best algorithm reference for our MIDI set** |
| tonaljs/tonal | MIT (package.json) | 2026-12-24 | JS theory: chord detection, voicing, voice leading, progressions, scales. Candidate for `v8` devices |
| magenta/magenta-studio | Apache-2.0 | 2026-12-14 | Continue, Generate, Groove, Interpolate, Drumify as a Max device. Uses `jweb` and Node, so not a MIDI Tool pattern |
| surge-synthesizer/tuning-library | MIT | 2026-12-19 | Scala .scl/.kbm parsing |
| adamjmurray/producer-pal | MIT | 2026-12-23 | An existing MCP server for Live: prior art for clip-writing agents |

Conditional cases:
- **Faust libraries** (`physmodels.lib`, `synths.lib`, others): LGPL-2.1+ with an exception. *Compiled Faust output* may carry any licence; hand-translating the `.lib` source does not get that exception. `pinktrombone.lib` is MIT throughout and handles sample-rate scaling explicitly. `physmodels.lib` holds violin, clarinet, flute, brass, guitar, marimba, djembe, bells and an FOF formant singer. Check each function: some carry their own licence.
- **baconpaul/six-sines**: its own source is MIT, but it links JUCE. Six-operator full-matrix PM/AM; readable reference.
- **surge-synthesizer/monique-monosynth**: dual GPL-3/MIT. **shortcircuit-xt**: MIT outside `libs/`, GPL/AGPL dependencies inside.
- **sst-basic-blocks**: GPL-3 except three named headers (Lanczos resampler, Hilbert transform, elliptic BLEP oscillators) that are also MIT.
- **csound** (`scansyn`): LGPL-2.1. Take scanned synthesis from the published algorithm, not from this file.
- **h1data/M4L-MIDI-tool-examples**: no licence file found. Read it, do not copy it.

### 3.2 Reference only (copyleft or closed)

| Project | Licence | Notes |
|---|---|---|
| mtytel/vital | GPL-3 | Last public commit 2022-04-20. Name, web services and factory presets are also restricted |
| surge-synthesizer/surge | GPL-3 | Active, version 1.4.2 in CMake. Its Twist oscillator already wraps the Plaits C++ code |
| asb2m10/dexed | GPL-3 app, Apache-2.0 msfa core | Take msfa from Google's repo, not Dexed's additions |
| TheWaveWarden/odin2, surge-synthesizer/OB-Xf, mtytel/helm, tiagolr/ripplerx, aaronaanderson/Terrain, Geonkick, ryukau/VSTPlugins | GPL-3 | RipplerX names Chromaphone and Collision as its models: 9 resonator types, 64 partials |
| reales/OB-Xd | Freeware | The repo now holds only a README; OB-Xd 2 moved into Retromulator |
| pantherb/setBfree, zynaddsubfx, amsynth, FigBug/PAPU | GPL-2 (setBfree source: v2 or later) | setBfree is the reference open tonewheel organ |
| tildearrow/furnace | mostly GPL-2+ | Chip tracker |
| VCVRack/Fundamental, AudibleInstruments, DISTRHO/Cardinal, BespokeSynth | GPL-3 | Bespoke has a large set of note modules worth studying for coverage |
| surge-synthesizer/stochas, helio-fm, sjaehn/BSEQuencer, sjaehn/BOops, tidalcycles/Tidal | GPL-3 | Stochas is the main open probability sequencer |
| tidalcycles/strudel | AGPL-3 | |

### 3.3 Licence traps

1. `eurorack/grids` is AVR code and GPL-3, **including its drum map tables**. A topographic drum tool needs its own pattern data.
2. The `*_test.cc` files in Plaits, Rings, Elements, Marbles and others carry GPL headers even though the DSP beside them is MIT. Do not copy the tests.
3. "Mutable Instruments" is a registered trademark. The author asks that the name not be used on derivatives and that module names not be kept. Credit it in NOTICE only.
4. Vital wavetables and presets may not be redistributed. Generate our own.
5. Avoid maker names and model numbers (808, 909, 303, DX7, CZ, Solina, Hammond, Rhodes) in product names. "In the style of" text in docs needs its own check (JUDGEMENT, not legal advice).
6. Patents: secondary sources agree the core Chowning FM patent expired in the mid-1990s and disagree on the year [B3]. Phase distortion, Karplus-Strong and scanned synthesis patent status: UNKNOWN here.

### 3.4 Porting note for the Plaits crate

The README says the original runs at 48 kHz and that other rates give "noticeable differences in sound"; `REF_SAMPLE_RATE` is 48000 [G1, VERIFIED]. Run it at 48 kHz internally and resample. The Pink Trombone port has the same property: tract length, and so every formant, scales with tick rate.

## 4. Landscape by synthesis type

Prices are REPORTED retailer or press figures and go stale quickly.

| Type | Reference products | Permissive source | In Live? | Gap |
|---|---|---|---|---|
| Subtractive / wavetable | Serum 2 ($249), Vital (free tier), Surge XT (free), Pigments, Phase Plant, Massive X [B4] | Plaits VA and wavetable, fundsp | Drift, Analog, Wavetable, Meld | **Low.** Saturated and very expensive to match |
| FM | FM8, DX7 V (MEMORY), Dexed, Six Sines | msfa, Plaits six-op, ymfm | Operator (4-op, MEMORY) | Medium: six operators, matrix, SysEx import |
| Phase distortion | Arturia CZ V ($149), VirtualCZ [B5] | Plaits PD engine | None seen | Medium-high |
| Vector | Arturia Prophet-VS V ($149) [B6], Korg Wavestation (MEMORY) | Any oscillator set | None seen | Medium |
| Additive | Razor, Harmor (MEMORY) | Plaits additive | Operator partials (MEMORY) | Medium: spectral drawing and resynthesis |
| Struck/plucked, modal | Chromaphone 3 ($199 listing), Kaivo, Atoms (mass-spring + bow) [B7]; RipplerX (GPL) | Rings, Elements, DaisySP, STK | Collision, Tension (Suite only) | Medium in Suite, high elsewhere and as one Push device |
| Blown, brass, bowed solo | SWAM saxophones ($229 to $250; needs expression control) [B8] | STK, Elements, Faust output | Tension bows; no wind seen | **High** |
| Vocal / formant | Plogue chipspeech, Alter/Ego (free) [B9] | Pink Trombone ports, FOF, VOSIM, SAM and LPC | None seen as an instrument | **High** |
| Organ | Arturia B-3 V (about $199) [B10], IK B-3X, Blue3 (MEMORY) | fundsp Hammond wave, STK BeeThree. setBfree is GPL | None seen | **High** |
| Electric piano | Lounge Lizard EP-5, Pianoteq add-ons, Stage-73 V [B10] | STK Rhodey/Wurley (FM only) | Electric | Low in Suite |
| String machine | Arturia Solina V [B11] | string-machine (Boost), Plaits | None seen | **High**, and cheap to build |
| Drum synthesis | D16 Nepheton 2 and Drumazon 2 ($119 each), Microtonic [B12]; Geonkick (GPL) | Plaits, DaisySP | Drum Synth (13), older DS devices | Low in 13, medium in 12 and other DAWs |
| Granular | Granulator III, Quanta 2, Grainferno (2026), Phonon (2026), Portal [B13] | Clouds, Maximilian | Granulator III, Looplet | Medium: a version with synthetic grains works on Push standalone |
| Chiptune | Chipsounds, Magical 8bit Plug 2 (GPL), miniBit [B14] | Plaits chiptune, ymfm | None seen | Medium |
| Drone / noise / texture | UVI Drone ($149), DroneDie [B15], Lyra-8 (MEMORY) | Plaits swarm, noise, particle | Meld algorithms in part | High as a playable instrument |
| Wave terrain | Terrain (GPL) | Plaits terrain | None seen | Medium-high; excellent visual |
| Scanned | Scanned Synth Pro 2, Enzyme (both old) [B16] | Published algorithm; Faust `mi.lib` says its core algorithms are public domain | None seen | **High novelty**, small audience |

Commercial note tools: Scaler 3 (list $99) [B17]; Cthulhu ($39.99); Stepic (about EUR 39 / $45); Riffer (list EUR 69 / $79, varies); HY-RPE2 [B18]. Sources for the last four are affiliate-type blogs that disagree on price.

## 5. Value gaps in note tools

1. **Learning from the user's own clip.** No built-in Live tool I saw trains on selected notes. A Markov or variable-order model does this in a few hundred lines, offline and explainably.
2. **Harmony that moves well.** Stacks and Expressive Chords produce voicings. Voice leading (least movement, no parallels, range limits) is what paid chord tools sell.
3. **Data-driven groove.** The Groove MIDI Dataset (13.6 h, 10 drummers) is CC BY 4.0 [B19]. We can ship derived timing and velocity statistics with attribution, without an ML runtime.
4. **Repeatable randomness.** Seed, lock, and a loop-probability control in the Marbles sense: move smoothly from fixed loop to free random.
5. **Explaining and repairing clips.** Key and chord analysis, overlapping or stuck notes, unplayable spans, out-of-range notes. Useful to people and to agents as a check step.
6. **Generators on Push standalone**, given that MIDI Tools are absent there.

### 5.1 MIDI Tool contract (from h1data's memo, June 2024 era [G2])

The second outlet of `live.miditool.in` supplies:

```
clip:  { time_selection_start, time_selection_end, insert_marker_time?, first_note_start,
         last_note_end, lowest_pitch, highest_pitch }
scale: { scale_mode, root_note, scale_intervals[], scale_name }   // scale_name since Live 12.0.5
grid:  { interval, enabled }                                       // beats
```

- First outlet: `{notes:[...]}` in the `get_notes_extended` format. Required on return: `pitch`, `start_time`, `duration`. Velocity is a float.
- The reply must be synchronous. Late or missing dictionaries raise an error in Live's status bar.
- Transformation output replaces the selection; Generator output is added to the clip (REPORTED-P [A20]).
- Rate-limit parameter changes (`qlim`) and avoid quadratic loops over notes.

## 6. Ranked instruments

**Score = Gap + Demand + Reuse - Difficulty** (each 1 to 5). All four inputs are JUDGEMENT; Demand has no survey behind it. Ties are ordered by strategic use. Names are placeholders and avoid upstream module names. Eight controls fill one bank of Push's eight encoders. Difficulty covers DSP, UI and tests with permissive code available.

| # | Placeholder and concept | 8 headline controls | Visualiser | Base | G/D/R | Diff | Score |
|---|---|---|---|---|---|---|---|
| 1 | **Ensemble**: string machine, divide-down, three-phase BBD chorus | Registers, Tone, Attack, Release, Ensemble Depth, Ensemble Rate, Phaser, Age | Three delay taps orbiting; bucket noise shimmer | string-machine, Plaits | 5/4/4 | 2 | 11 |
| 2 | **Acid**: mono bass with diode-type ladder, slide, accent | Cutoff, Resonance, Env Mod, Decay, Accent, Slide, Wave, Drive | Live filter curve with accent afterimage | Open303 (MIT) | 4/5/4 | 2 | 11 |
| 3 | **Macro**: every engine behind three meaningful knobs | Engine, Harmonics, Timbre, Morph, Decay, Colour, Mod Amount, Spread | Waveform morphing between engine thumbnails | mi-plaits-dsp-rs | 3/4/5 | 2 | 10 |
| 4 | **Struck**: modal and string resonator with strike, noise, bow | Exciter, Force, Brightness, Structure, Damping, Position, Coupling, Body | Vibrating bar/membrane/string with mode amplitudes | Rings, Elements | 3/4/5 | 3 | 9 |
| 5 | **Drums**: 8-voice analog, FM and modal kit, choke groups, separate outs | Voice, Model, Tune, Decay, Tone, Snap, Drive, Humanise | Eight pads with per-hit envelope and spectrum | DaisySP, Plaits | 2/5/5 | 3 | 9 |
| 6 | **Drone**: four to eight cross-modulated voices with a feedback network | Voices, Detune, Cross-mod, Feedback, Hold, Drift, Filter, Space | Coupled node graph glowing with energy flow | Own design | 5/4/2 | 2 | 9 |
| 7 | **Chip**: pulse, triangle, noise, wave RAM, tables | Channel Mode, Duty, Arp, Sweep, Bit Depth, Envelope, Vibrato, Noise Rate | Pixel oscilloscope per channel | Plaits, ymfm later | 4/3/4 | 2 | 9 |
| 8 | **Weather**: noise, dust, particle and wind textures, playable by pitch | Density, Pitch Focus, Resonance, Colour, Spread, Motion, Grain, Gate | Particle field, one dot per real event | Plaits, DaisySP | 4/3/4 | 2 | 9 |
| 9 | **Tract**: vocal tract, glottis and nasal model, vowel pad | Vowel X, Vowel Y, Tenseness, Breath, Tract Length, Nasal, Vibrato, Consonant | Mid-sagittal throat cross-section, draggable tongue | Pink Trombone, FOF | 5/3/4 | 4 | 8 |
| 10 | **Breath**: reed, flute, brass waveguide built for MPE and pressure | Instrument, Pressure, Embouchure, Bore, Growl, Vibrato, Noise, Bell | Standing wave in the bore with pressure nodes | STK, Elements | 5/3/4 | 4 | 8 |
| 11 | **Drawbar**: tonewheel organ and rotary speaker | Registration, Percussion, Key Click, Leakage, Vibrato/Chorus, Drive, Rotor Speed, Mic Distance | Nine drawbars and rotating horn and drum | Published theory; not setBfree | 5/4/2 | 3 | 8 |
| 12 | **Six**: six-operator FM, matrix, SysEx import, macro first | Algorithm, Brightness, Ratio Spread, Feedback, Op Envelope, Detune, Velocity Depth, Texture | Operator graph with live modulation strength | msfa, Plaits six-op | 3/4/4 | 3 | 8 |
| 13 | **Bend**: phase distortion with two lines | Shape A, Shape B, Distortion, Resonance, Dist Env, Line Mix, Detune, Ring | Phase transfer curve beside the output wave | Plaits PD | 4/3/3 | 2 | 8 |
| 14 | **Mist**: granular over internal synth sources; sample input in the plugin | Source, Position, Size, Density, Pitch Scatter, Shape, Spread, Freeze | Grains drawn on source waveform or spectrum | Clouds | 3/5/3 | 4 | 7 |
| 15 | **Compass**: four-corner vector synth with recorded paths | X, Y, Corner Set, Path, Path Rate, Detune, Filter, Drift | Vector square with moving trail | Plaits wavetable | 4/3/3 | 3 | 7 |
| 16 | **Partials**: additive with drawn spectra and offline resynthesis | Tilt, Odd/Even, Stretch, Count, Blur, Formant, Drift, Morph | Partial bars by time, editable | Plaits additive | 4/3/3 | 4 | 6 |
| 17 | **Scan**: slowly moving mass-spring string read at audio rate | Hammer, Stiffness, Damping, Centring, Scan Path, Motion Rate, Tension, Filter | The moving string itself with scan path overlaid | Published algorithm | 5/2/2 | 3 | 6 |
| 18 | **Contour**: orbit over a 3D surface | Surface, Orbit, Size, X, Y, Rotation, Meander, Saturation | 3D surface with orbit | Plaits terrain | 4/2/3 | 3 | 6 |
| 19 | **Tine**: electric piano, tine and reed, pickup geometry | Type, Hardness, Pickup Distance, Pickup Offset, Decay, Bell, Drive, Tremolo | Tine moving past the pickup | Own model | 2/4/2 | 4 | 4 |
| 20 | **Bow**: expressive bowed string, solo and small section | Bow Speed, Bow Force, Position, Vibrato, Body, Players, Rosin Noise, Attack | Helmholtz corner travelling on the string | STK, Elements | 3/2/3 | 5 | 3 |
| 21 | **Table**: full wavetable poly | Position, Warp, Unison, Cutoff, Resonance, Env, LFO, Space | 3D wavetable | Plaits, fundsp | 1/5/2 | 5 | 3 |

### Suggested waves

- **Wave 1 (prove the framework):** Macro, Ensemble, Acid. All have permissive code and difficulty 2. Macro also gives a tested engine library for later devices.
- **Wave 2:** Struck, Drums, Drone, Chip, Weather, Bend.
- **Wave 3 (identity pieces, strong visuals):** Tract, Breath, Drawbar, Six, Scan.
- **Wave 4:** Mist, Compass, Partials, Contour.
- **Defer:** Tine, Bow, Table. Vital and Surge XT already serve Table's users at no cost.

Max for Live candidates for Push standalone: Ensemble, Drone, Weather, Bend, Scan and Acid look cheapest because they need no samples and modest state. Actual gen~ CPU use on Push: UNKNOWN, needs hardware measurement.

## 7. Ranked MIDI tools

Shells: **T** = MIDI Tool transformation, **G** = MIDI Tool generator, **R** = real-time Max MIDI effect (the Push standalone route), **P** = CLAP/VST3 note plugin for other DAWs. Same scoring as section 6.

| # | Placeholder and concept | Shells | 8 headline controls | Visualiser | G/D/R | Diff | Score |
|---|---|---|---|---|---|---|---|
| 1 | **Deja**: random melody and gates that can lock into a loop | R G P | Loop Lock, Length, Spread, Bias, Steps, Density, Scale Pull, Seed | Ring buffer showing kept and replaced steps | 4/4/4 | 2 | 10 |
| 2 | **Doctor**: key and chord analysis; finds overlaps, stuck notes, unplayable spans; repairs | T | Check Set, Range Low, Range High, Max Span, Overlap Fix, Min Length, Scale Fix, Strength | Piano roll with flagged notes and reasons | 5/3/4 | 2 | 10 |
| 3 | **Progress**: chord progressions with functional harmony and reasons shown | G R P | Key Colour, Length, Tension, Borrowing, Cadence, Rhythm, Voicing, Seed | Chord-function graph with path taken | 4/5/4 | 4 | 9 |
| 4 | **Feel**: humanise from measured drummer statistics | T R P | Amount, Style, Push/Pull, Swing, Velocity Depth, Tightness, Limb Limits, Seed | Offset scatter per beat position | 4/5/3 | 3 | 9 |
| 5 | **Learn**: variable-order Markov model trained on the selected clip | T G | Order, Novelty, Rhythm/Pitch Link, Length, Range, Scale Lock, End on Tonic, Seed | Transition graph, live path lit | 5/4/3 | 3 | 9 |
| 6 | **Lead**: re-voice chords for least movement | T R | Voices, Range Low, Range High, Spread, Smoothness, Bass Rule, Parallel Check, Doubling | Voice lines across chords | 5/4/3 | 3 | 9 |
| 7 | **Orbits**: multi-lane Euclidean with independent lengths and probability | R G P | Lane, Steps, Pulses, Rotate, Rate, Chance, Accent, Ratchet | Concentric rings with playheads | 3/4/4 | 2 | 9 |
| 8 | **Mutate**: controlled variation, keeping an anchor | T R | Distance, Pitch, Rhythm, Velocity, Anchor Beats, Contour Keep, Variation Slot, Seed | Ghosted original against the variant | 4/4/3 | 2 | 9 |
| 9 | **Motif**: invert, retrograde, augment, sequence and fragment by scale degree | T | Operation, Axis, Stretch, Sequence Step, Repeats, Fragment, Overlap, Diatonic | Contour before and after | 4/3/4 | 2 | 9 |
| 10 | **Remap**: scale, mode and microtonal mapping, degree-preserving | T R P | Source Scale, Target Scale, Root, Rule, Chromatic Handling, Octave Fold, Tuning, Amount | Two linked pitch-class wheels | 3/4/4 | 2 | 9 |
| 11 | **Condition**: per-note chance, every-N, first/not-first, ratchet | R T | Chance, Every, Of, Offset, Ratchet, Ratchet Shape, Fill Mode, Seed | Timeline of the next 8 cycles | 3/4/3 | 2 | 8 |
| 12 | **Grow**: cellular automata and L-system patterns | G R | Rule, Axiom, Generation, Density, Pitch Map, Length, Mirror, Seed | Growing automaton grid or branching plant | 4/2/4 | 2 | 8 |
| 13 | **Arp**: editable pattern arp with MPE pass-through and polymeter | R P | Pattern, Rate, Octaves, Gate, Swing, Strike Chance, Accent Length, Latch | Held chord as nodes with travelling path | 2/5/3 | 3 | 7 |
| 14 | **Fill**: reads the groove and writes fills or answers at phrase ends | T G | Every Bars, Fill Length, Intensity, Voices, Answer/Fill, Syncopation, Keep Kick, Seed | Bar map with intensity ramp | 4/4/2 | 3 | 7 |
| 15 | **Slideline**: acid lines with coupled slide and accent logic | G R | Density, Root, Range, Slide, Accent, Rest, Scale, Seed | 16 steps with slide arcs | 2/4/3 | 2 | 7 |
| 16 | **Hocket**: deals notes to voices by pitch, order, chance or velocity | R T | Voices, Rule, Rotate, Overlap, Range Split, Chance, Channel Map, Seed | Notes falling into coloured lanes | 3/2/4 | 2 | 7 |
| 17 | **Beatmap**: X/Y style map for drums with per-voice fill | R G P | X, Y, Kick Fill, Snare Fill, Hat Fill, Chaos, Swing, Seed | Terrain map with live hits | 4/4/1 | 3 | 6 |
| 18 | **Strummer**: instrument-aware voicings and strum patterns | T R | Instrument, Position, Direction, Speed, Curve, Mute, Velocity Slope, Pattern | Fretboard with pick movement | 2/3/3 | 2 | 6 |
| 19 | **Counter**: second-voice counterpoint by species-type rules | T G | Species, Above/Below, Interval Bias, Motion, Dissonance, Rhythm Offset, Range, Seed | Two voices with interval labels | 5/2/2 | 4 | 5 |
| 20 | **Gesture**: generated MPE bends, slides and pressure swells | T | Dimension, Shape, Depth, Onset, Rate, Per-note Variation, Follow Velocity, Seed | Per-note curve overlay | 3/2/3 | 3 | 5 |

Notes:
- 1 and 7 overlap Live's Euclidean, Seed and Polyrhythm. The difference is the loop-lock control, real-time use and Push standalone reach.
- 11 and 15 overlap Live 13 step chance/repeat, SQ's Condition and Sting. Build them for non-Suite users and other DAWs.
- 17 needs original pattern data (trap 3.3.1). Derive the map from Groove MIDI Dataset statistics (CC BY 4.0, with attribution).
- 20 overlaps the built-in Glissando and LFO tools. Lowest priority.
- **First six to build:** Deja, Orbits, Doctor, Feel, Learn, Lead. Then Progress, which needs the harmony library that Lead creates.

## 8. Design implications

1. **One pure note core.** Write each algorithm as `f(notes, context, params, seed) -> notes` with no clock and no global random. Shells: MIDI Tool (`v8`), real-time Max MIDI effect, Rust plugin, MCP tool. Share JSON test vectors across JS and Rust.
2. **Agent verbs for note tools:** `propose` (returns notes, seed and reasons), `preview`, `commit`, `revert`. Commit through the Live API, not through a MIDI Tool.
3. **Agent verbs for instruments:** describe, set by name in real units, randomise within bounds, render a test note, return measured features (pitch, centroid, decay, peak). Measurement gives the agent a way to check its work.
4. **Eight controls is a hard limit** for the front page. It matches one encoder bank and forces macro design.
5. **The visualiser must show real state** (modes, grains, string shape), read from the DSP by a lock-free snapshot. Decorative motion should be excluded.
6. **Design the Push view at 960 x 160** alongside the egui view, behind a Live 13 feature check with plain parameters as fallback.
7. **Fixed internal rate wrapper** (48 kHz plus resampler) as a shared component, needed by Plaits-derived engines and Tract.
8. **Provenance per crate:** a NOTICE entry, upstream commit and licence for every ported file. CI should reject GPL headers. People implementing a device should not read GPL source for the same feature.
9. **MPE from the start** for Struck, Tract, Breath, Bow and Drone. Live 13's Drum Synth maps velocity and Slide to volume and timbre, so users will expect the same.
10. **No samples in Max instruments** unless frozen inside the device. CORRECTED: this holds for the Live 12 line; from the 13.0b30 beta a `live.drop` parameter can take samples from Push (see 2.4).

## 9. Open questions

1. Which editions include Drum Synth, and what are its final parameter names? Read the Live 13 manual on release.
2. Do MIDI Tools reach Push standalone in Live 13? The only statement found may predate it.
3. Does `live.push` drawing work on standalone hardware, and at what frame rate?
4. How much gen~ and `v8` load does Push 3 standalone sustain? No figures found.
5. Is the MIDI Tool dictionary format unchanged in Max 9 and Live 13? The source memo dates from 2024 with later edits.
6. Does Live preserve MPE when a VST3 plugin's MIDI output is routed to another track?
7. Patent status for phase distortion and scanned synthesis (likely old, not confirmed).
8. Real user demand. The Demand scores need testing against forum requests or a poll.

## 10. Sources

**Git repositories read directly (VERIFIED)**
- [G1] https://github.com/sourcebox/mi-plaits-dsp-rs (commit a6eaa2e: README, Cargo.toml, LICENSE.txt, src)
- [G2] https://github.com/h1data/M4L-MIDI-tool-examples (commit 7b7e586: memo/README.md)
- https://github.com/pichenettes/eurorack (f4cfa76: README licence section, source headers)
- https://github.com/mtytel/vital (636ca0e), https://github.com/surge-synthesizer/surge (bde9702), https://github.com/asb2m10/dexed (7e7478a), https://github.com/baconpaul/six-sines (1c2bc90)
- https://github.com/grame-cncm/faustlibraries (physmodels.lib, pinktrombone.lib, mi.lib headers)
- https://github.com/surge-synthesizer/sst-basic-blocks, https://github.com/surge-synthesizer/monique-monosynth, https://github.com/surge-synthesizer/shortcircuit-xt (licence notes)
- Every other repository named in section 3, at `https://github.com/` + the name given

**Primary pages seen only as search extracts (REPORTED-P)**
- [A1] https://www.ableton.com/en/blog/live-13-is-coming/ and https://www.ableton.com/en/live/
- [A2] https://www.ableton.com/en/release-notes/live-13-beta/
- [A3] https://www.ableton.com/en/live/compare-editions/ and https://www.ableton.com/en/shop/live-13/?tab=buy-now
- [A4] https://www.ableton.com/en/live/compare-editions/#compatible-hardware and https://www.ableton.com/en/products/live-lite/features/
- [A5] https://www.ableton.com/en/manual/live-instrument-reference/
- [A6] https://www.ableton.com/en/packs/meld/
- [A7] https://www.ableton.com/en/packs/
- [A8] https://www.ableton.com/en/live-manual/12/midi-tools/
- [A9] https://www.ableton.com/en/packs/midi-tools/
- [A10] https://www.ableton.com/en/blog/live-121-is-out-now/
- [A11] https://www.ableton.com/en/packs/generators-by-iftah/
- [A12] https://www.ableton.com/en/packs/sequencers/
- [A13] https://www.ableton.com/en/manual/live-midi-effect-reference/ and https://www.ableton.com/en/upgrade-live/
- [A14] https://www.ableton.com/en/blog/live-12-3-is-coming/ and https://www.ableton.com/en/blog/live-12-3-is-here/
- [A15] https://www.ableton.com/en/release-notes/push-13-beta/
- [A16] https://help.ableton.com/hc/en-us/articles/8483166334748-Push-3-Technical-FAQ
- [A17] https://help.ableton.com/hc/en-us/articles/8506527153308-Max-for-Live-Devices-on-Push-3-standalone
- [A18] https://docs.cycling74.com/reference/live.push
- [A19] https://help.ableton.com/hc/en-us/articles/209070189-Accessing-the-MIDI-output-of-a-VST-plug-in
- [A20] https://docs.cycling74.com/legacy/max8/refpages/live.miditool.out and https://docs.cycling74.com/userguide/m4l/live_miditools/

**Secondary (REPORTED)**
- [B1] https://cdm.link/ableton-live-13-hands-on-whats-new/
- [B2] https://www.soundonsound.com/techniques/ableton-live-12-midi-transformations and https://edu.garnishmusicproduction.com/ableton-midi-generators-and-transformations/
- [B3] https://ccrma.stanford.edu/~jos/sasp/Frequency_Modulation_FM_Synthesis.html and https://5mag.net/gear/history-science-yamaha-dx7/
- [B4] https://www.musicradar.com/music-tech/the-ultimate-soft-synth-showdown-serum-2-pigments-6-phase-plant-vital-and-massive-x-but-which-is-best and https://musiclibraryreport.com/software-reviews/serum-synth-alternatives/
- [B5] https://www.arturia.com/products/software-instruments/cz-v/overview and https://musicradar.com/news/tech/plugin-boutique-virtualcz-emulates-classic-80s-casio-synths-606953
- [B6] https://www.arturia.com/products/software-instruments/prophet-vs-v/overview and https://www.pluginboutique.com/products/11233
- [B7] https://blog.dubspot.com/plugins/best/physical-modeling
- [B8] https://vintageking.com/products/audio-modeling-swam-saxophones-plugin-electronic-delivery and https://audiomodeling.com/swam-engine
- [B9] https://www.kvraudio.com/product/alter-ego-by-plogue and https://www.musicradar.com/news/tech/plogue-chipspeech-plugin-recreates-80s-voice-synth-chips-613579
- [B10] https://cdm.link/lounge-lizard-ep-5/ and https://www.sweetwater.com/c1530--Capsule_Audio_VST_Plug-ins_Virtual_Organ__and__Piano_Software?pn=all
- [B11] https://www.soundonsound.com/reviews/arturia-solina-v
- [B12] https://www.pluginboutique.com/products/11709-Nepheton-2 , https://www.pluginboutique.com/products/11175-Drumazon-2 , https://attackmagazine.com/reviews/the-best/ten-of-the-best-drum-synth-plugins/7
- [B13] https://www.kvraudio.com/the-best-granular-synthesis-plugins-in-2026-from-theory-to-practice and https://www.attackmagazine.com/news/baby-audio-introduces-grainferno-granular-synthesizer-instrument/
- [B14] https://www.musicindustryhowto.com/chiptune-vst-plugins/
- [B15] https://www.pluginboutique.com/products/16933-Drone and https://www.adsrsounds.com/product/software/34audiovisuals-dronedie-analog-drone-synthesizer-plugin/
- [B16] https://www.musicradar.com/reviews/tech/humanoid-sound-systems-scanned-synth-pro-2-160403 and https://www.soundonsound.com/reviews/humanoid-sound-systems-enzyme
- [B17] https://www.pluginboutique.com/products/14563-Scaler-3 and https://www.soundonsound.com/news/scaler-music-introduce-scaler-3
- [B18] https://artistsindsp.com/the-11-best-arpeggiator-and-midi-sequencer-plugins-in-2026/ and https://blog.dubspot.com/plugins/best/midi-tool
- [B19] https://magenta.tensorflow.org/datasets/groove
