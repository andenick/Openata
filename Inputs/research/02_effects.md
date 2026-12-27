# 02. Audio effects: landscape, gaps and the build list

Date: 2026-12-27. Scope: insert, send and master effects. Instruments and MIDI tools are covered elsewhere.

## 0. How to read this file

| Tag | Meaning here |
|---|---|
| VERIFIED | I read the primary source itself (a GitHub repo, licence file or source file). |
| REPORTED | Secondary source, or a primary page I could only see through a search engine's summary of it. |
| MEMORY | Model knowledge, not checked today. |
| UNKNOWN | Looked for and not found, or not checkable. |
| JUDGEMENT | My design opinion. Not a fact claim. |

**Access limit that affects everything about Live.** `ableton.com`, `help.ableton.com` and the music press sites were blocked from this session. No Ableton page was opened. Every Live 12.x and Live 13 feature claim below is REPORTED, even where the page behind the search summary is Ableton's own. The one Live source read directly is a public decompile of Live's own Push scripts [L1]. Someone with a Live 13 beta seat should confirm section 1 before positioning copy is written.

Statements about "what users love / complain about" come mostly from search summaries of 2026 roundups, many written by vendors or affiliates. Where I had only general knowledge the cell says MEMORY. Direct forum evidence is quoted as such.

## 1. What Live already ships

### 1.1 Audio effect classes in Live 12, read from the Push scripts

VERIFIED [L1]: `Push2/custom_bank_definitions.py` (decompiled; the file header says compiled 2024-03-11, so it reflects Live 12.0-era devices) defines encoder banks for these audio effect classes:

Amp, AutoFilter, AutoPan, BeatRepeat, Cabinet, ChannelEq, Chorus, Chorus2, Compressor2, Corpus, Delay, DrumBuss, Echo, Eq8, Erosion, FilterDelay, FilterEQ3, Flanger, FrequencyShifter, Gate, GlueCompressor, GrainDelay, Hybrid, Limiter, Looper, MultibandDynamics, Overdrive, Pedal, Phaser, PhaserNew, Redux, Redux2, Resonator, Reverb, Roar, Saturator, Shifter, Spectral, StereoGain, Transmute, Tube, Vinyl, Vocoder.

Internal name to product name (MEMORY): Hybrid = Hybrid Reverb, Spectral = Spectral Time, Transmute = Spectral Resonator, StereoGain = Utility, Tube = Dynamic Tube, Vinyl = Vinyl Distortion, PhaserNew = Phaser-Flanger, Chorus2 = Chorus-Ensemble. Tuner, Spectrum and Auto Shift are absent from that list; absence from this file does not mean absence from Live.

### 1.2 Ableton's own use of the 8 encoders is a free design spec

VERIFIED [L1], first bank of each device:

| Device | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Roar | Drive | Shaper type | Shaper amt | Bias | Filter freq | Comp amt | Output | Dry/Wet |
| Saturator | Type | Drive | Base | Freq | Width | Depth | Output | Dry/Wet |
| Glue Compressor | Threshold | Ratio | Attack | Release | Clip | Range | Makeup | Dry/Wet |
| Pedal | Type | Gain | Output | Bass | Mid | Treble | Sub | Dry/Wet |
| Overdrive | Filter freq | Filter width | Drive | Tone | Dynamics | (empty) | (empty) | Dry/Wet |
| Limiter | Gain | Ceiling | Link | Lookahead | Auto | Release | (empty) | (empty) |

Conventions to copy: the main verb is on encoder 1 or 2, Output on 7, Dry/Wet on 8. Empty slots are kept rather than shuffling Dry/Wet left, so muscle memory survives.

### 1.3 Changes since 12.0

| Version | Effect changes | Tag |
|---|---|---|
| 12.1 (Oct 2024) | Auto Shift, a monophonic pitch corrector with formant shift, in all editions. Limiter gained True Peak, Soft Clip, Mid/Side routing, Maximize and a continuous link. Saturator gained a Bass Shaper curve. | REPORTED [W1][W2][W3] |
| 12.2 | Auto Filter gained Vowel, DJ and Comb types, new modulation and a live display. Resonators and Spectral Resonator follow the Set's scale and tuning. | REPORTED [W4] |
| 12.3 (Nov 2025) | Auto Pan became Auto Pan-Tremolo, with Shape and Invert. Device A/B. Built-in stem separation. | REPORTED [W5][W6][W7] |
| 12.4 (5 May 2026) | Erosion, Delay and Chorus-Ensemble updated. Delay LFO has more shapes and Morph. Chorus has fixed times of 7 to 50 ms and 1 or 2 taps. | REPORTED [W8][W9] |
| 13 (public beta; announced 10 Nov 2026; release given as "early 2027"). CORRECTED: said 11 Nov, a press article's date; Push 13.0b25 is dated 10 Nov (REPORTED) | See next list. | REPORTED [W10][W11][W12] |

Live 13 effect additions, all REPORTED:

- **Clipper**: Soft and Hard modes and a Delta listen [W10][W11]. Coverage marks it **Suite only** [W13][W14].
- **Transient Shaper**: Attack, Sustain, Clip toggle, Dry/Wet and a sidechain section [W11][W15]. Also marked **Suite only** [W13].
- **Multiband Rack** (24 dB minimum phase, 6 dB minimum phase or 24 dB linear phase crossovers) and **Mid-Side Rack**; a table in one source lists both for all editions [W13][W14].
- **Looplet**: a Max for Live device with four playheads for layering and looping parts of a sample. Suite [W10].
- **Softube Classic Dynamics & EQ pack**: FET Compressor, Opto Compressor, BCA Compressor, BCA Equaliser, BCA Drive, as Max for Live devices. Suite [W11].
- **ARA 2**, with Melodyne Essential bundled in Suite [W10][W13]. Offline pitch editing is therefore not worth building.

### 1.4 What this leaves open (as far as I could establish)

| Gap | Evidence | Tag |
|---|---|---|
| No LUFS meter in stock Live 12 (peak and RMS only) | [W16][W17] | REPORTED |
| Whether Live 13 adds one | Searched, nothing found | UNKNOWN |
| No dynamic bands in EQ Eight | [W18] | REPORTED |
| No automatic resonance suppressor or spectral unmasker | Not in the 1.1 list or the Live 13 coverage I saw | JUDGEMENT from absence |
| No dedicated de-esser | One source builds one from Compressor sidechain EQ, one says "stock options" exist without naming them | UNKNOWN |
| No drawable multi-lane shaper of the ShaperBox kind | Not in either list. Auto Pan-Tremolo covers simple pumping [W19] | JUDGEMENT from absence |
| No CLAP hosting in Live | [W20] says VST3 and AU only; Live 13 status not stated | REPORTED |
| Clipper and transient shaping for Lite, Intro, Standard and all Live 12 users | [W13] | REPORTED |

**Push 3 constraint.** Push 3 standalone does not run VST or AU plugins; most Max for Live devices do run (REPORTED [W21]). Tethered Push drives any plugin in Live. So each effect below carries a flag for whether a gen~ version is realistic.

**Latency constraint.** Compressor, Gate and Limiter add latency equal to lookahead, and Auto Shift is listed at 1536 samples (32 ms) with Live mode off (REPORTED [W22]). A forum poster on the Live 13 thread says tempo-synced devices after a high-latency device land off the grid (REPORTED [W23]). A zero-latency default with an optional quality mode is a real selling point.

## 2. Licence map: what we may port

Common Tone is MIT/Apache. Code under GPL, AGPL or LGPL must not be copied, translated line by line, or used as a source to port from. Read papers instead. All rows VERIFIED by reading the licence file or per-module licence tag unless noted.

### 2.1 Usable with attribution

| Repo | Licence | Useful for |
|---|---|---|
| airwindows/airwindows [G1] | MIT | 538 plugin folders under `plugins/LinuxVST/src`: tape, consoles, clippers, de-essers, reverbs, dither, lo-fi. Latest commit 2026-12-19. The richest legal source we have. |
| Signalsmith-Audio/basics, /dsp, /signalsmith-stretch [G2] | MIT | Analyser, chorus, crunch, dynamics, frequency shifter, limiter, reverb; pitch/time stretch |
| pichenettes/eurorack [G3] | MIT for STM32 projects (AVR projects are GPL3) | Clouds, Beads and Warps DSP: granular, phase vocoder, looping delay, vocoder, cross-modulation. "Mutable Instruments" is a registered trademark and may not name derivatives. |
| electro-smith/DaisySP [G4] | MIT | Small effect blocks |
| GhostNoteAudio/CloudSeedCore, ValdemarOrn/CloudSeed [G5] | MIT | Large algorithmic reverb |
| jpcima/stone-phaser, ensemble-chorus, string-machine, bbd-delay-experimental [G6] | BSL-1.0 | Phaser, BBD ensemble, BBD line (Holters and Parker 2018) |
| jpcima/fverb [G7] | BSD-2 | Dattorro plate |
| Chowdhury-DSP/ChowMatrix, chowdsp_wdf; jatinchowdhury18/ChowPhaser, KlonCentaur, RTNeural [G8] | BSD-3 | Delay network, wave digital filters, phaser, overdrive, neural inference |
| igorski/regrader, fogpad, transformant, homecorrupter [G9] | MIT | Degrading delay, freezing reverb, formant filter, rate/bit/speed reducer |
| tiagolr/tilr_jsfx [G10] | MIT | GATE-1, TIME-1, FLTR-1: 12-pattern MIDI-triggered curve editors. The same author's later JUCE versions are GPL/AGPL, so use only these. FLTR-1 uses "Saikes filters"; check their origin before touching them. |
| andrewreeman/SpectralSuite [G11] | Unlicense | Frequency magnet, morph, phase lock, spectral gate, bin scrambler |
| flucoma/flucoma-core [G12] | BSD-3 | Spectral decomposition algorithms |
| Faust libraries [G13] | Mixed, declared per function | MIT: `jpverb`, `greyhole`, `xfer_ott`, `valhallaSupermassive`. STK-4.3: `tapeStop`. GPL-3: `vital_rev`, `kb_rom_rev1` and the peak compression/expansion helpers. Check every function. |
| sdroege/ebur128 (Rust), jiixyj/libebur128 [G14] | MIT | LUFS M/S/I, LRA, true peak |
| xiph/rnnoise [G15] | BSD-style | Voice denoise |
| Rikorose/DeepFilterNet [G16] | MIT/Apache | Better voice denoise at 48 kHz; model size and CPU to be tested |
| sdatkinson/NeuralAmpModelerCore [G17] | MIT | Neural amp models |
| SolarLiner/valib (`src` only) [G18], SamiPerttu/fundsp, HEnquist/rubato and realfft [G19] | MIT, or MIT/Apache | Rust filters, saturators, resampling, FFT |
| jurihock/stftPitchShift [G20], sevagh/pitch-detection, alesgenova/pitch-detection [G21] | MIT | Formant-preserving shift, pitch tracking (the last is Rust, MEMORY) |
| bungee-audio-stretch/bungee [G22] | MPL-2.0 | File-level copyleft. Can be linked, not relicensed. |
| robbert-vdh/nih-plug framework [G23] | ISC | Framework only. Its VST3 bindings and the plugins checked are GPL-3. |

### 2.2 Study by ear and screenshot only

| Repo | Licence |
|---|---|
| nih-plug's plugins: Spectral Compressor, Diopser, Crisp, Buffr Glitch, Puberty Simulator, Safety Limiter, Loudness War Winner, Soft Vacuum, Crossover [G23] | GPL-3.0-or-later |
| Surge, sst-effects, sst-filters, sst-waveshapers, SpectrumWorx [G24] | GPL-3 |
| Vital [G25] | GPL-3 |
| ChowTape, BYOD, ChowMultiTool; chowdsp_utils' compressor, EQ, filter, reverb, waveshaper and visualizer modules [G26] | GPL-3 |
| ZL Equalizer 2, ZL Compressor, ZL Splitter [G27] | AGPL-3 |
| lamb-rs (Rust lookahead limiter), VoiceOfFaust [G28] | AGPL-3 |
| gate12, time12, reevr, qdelay [G29] / filtr, QuadMorphFilter [G30] | GPL-3 / AGPL-3 |
| LSP Plugins [G31] | LGPL-3-or-later per file headers |
| Dragonfly Reverb, PaulXStretch, PeakEater, Valentine, JS Inflator port, master_me, noise-repellent, EasyEffects, matchering, K-Meter, Squeezer, CTAGDRC [G32] | GPL-3 |
| zam-plugins, x42 fat1/fil4/meters, Argotlunar, Rubber Band, sc3-plugins [G33] | GPL-2 (Rubber Band also sold commercially, MEMORY) |
| phasepaw [G34] | AGPL-3 |
| acids-ircam/RAVE, nn_tilde [G35] | CC BY-NC 4.0. Not open source; keep out entirely. |

**One repository opts out.** `unplugred/vsts` (AGPL-3) carries a README request that people using AI, and AI agents, stay away from it. I saw that after cloning, removed the clone, and used nothing from it. Other agents should skip it.

**Precedent worth knowing.** Surge Synth Team's 2026 modernisation of SpectrumWorx states in its README that the port was produced "almost entirely" with Claude models over three weeks while preserving the original DSP, and it ships through CLAP plus clap-wrapper (VERIFIED [G24]). Our architecture and working method already have a public example from a respected team, with tests as the safety net.

### 2.3 Patents and names

- US 5,973,252 (Auto-Tune pitch detection), application 09/172,978, granted 1999-10-26 (REPORTED [P1]). A 20-year term from filing would have ended about October 2018 (inference; legal status not checked).
- iZotope holds US 10,763,812 and 11,469,731 on "identifying and remediating sound masking" (REPORTED [P2]). Whether they read on a sidechain spectral ducker is UNKNOWN. **Get this looked at before shipping effect no. 5 below.** A plain sidechain-driven multiband ducker is a much older idea (MEMORY).
- No patent on Soothe-style suppression or on SPL's transient method turned up. That is an absence of search hits, not clearance.
- Never use product names (OTT, Soothe, RC-20, Decapitator, Mutable) in our plugin names. Descriptive comparison in docs is a separate question for the maintainers.

## 3. Categories

For each: reference products, what people like and dislike, open source, Live, and where a free plugin adds value (JUDGEMENT unless tagged). 2026 market anchors: KVR Readers' Choice 2026 went to FabFilter Pro-C (dynamics), Pro-Q 4 (EQ/filter), ValhallaVintageVerb (reverb/delay), Ozone (mastering) and, for a fifth year, ShaperBox (multi-effect) (REPORTED [M1][M2]). Sources conflict on Favorite Free Effect; the more specific one says Illformed Glitch won and Supermassive moved to the Hall of Fame [M2].

### 3.1 Dynamics: compressor, gate, expander
- **Reference**: Pro-C 3, SSL-style bus, 1176/LA-2A types, Kotelnikov (free), DC1A (free).
- **Love**: Pro-C's display of what the detector is doing; DC1A's two-knob speed (MEMORY). TDR Kotelnikov is Bedroom Producers Blog's 2026 free pick, DC1A another list's (REPORTED [M3][M4]).
- **Complain**: too many near-identical hardware clones; controls whose effect is inaudible until level matched (MEMORY).
- **Open source**: Signalsmith `dynamics.h` (MIT), Airwindows Pressure6, ButterComp2, VariMu (MIT). GPL: ZL Compressor, CTAGDRC, LSP.
- **Live**: Compressor, Glue Compressor, Gate, Drum Buss, Multiband Dynamics. In 13 Suite, FET, Opto and BCA.
- **Value**: low as "another compressor". Real if it teaches: transfer curve, gain-reduction history and automatic level match on one screen, with one Character knob running clean to opto to FET-like.

### 3.2 EQ: static, dynamic, matching
- **Reference**: Pro-Q 4 ($199 list as of Dec 2026, REPORTED [E1]), TDR Nova (free), ZL Equalizer 2 (free, AGPL).
- **Love**: drag-on-spectrum workflow, instance list, spectral dynamics.
- **Complain**: Pro-Q price and paid major upgrades, spectral tools add latency, and one reviewer still reaches for Soothe (REPORTED [E1][E2]). Nova is manual and limited to a few bands.
- **Open source**: ZL Equalizer 2 is strong: 24 bands, 6 filter structures, 11 types, collision detection (VERIFIED [G27]), but AGPL. Airwindows SmoothEQ3 and Baxandall3 (MIT).
- **Live**: EQ Eight, EQ Three, Channel EQ. No dynamic bands (REPORTED [W18]).
- **Value**: high, but do not try to out-feature ZL. Win on 8-encoder playability, on-screen masking from a sidechain, and an agent that can read the spectrum and explain a move.

### 3.3 Resonance and tone control
- **Reference**: soothe3 (released 19 May 2026, rewritten DSP, REPORTED [R1]), Gullfoss, M-Clarity 2, smart:EQ.
- **Love**: fixes harshness without hunting for frequencies.
- **Complain**: price (soothe2 listed at $199 to $229, REPORTED [R2][R3]), CPU, over-use that dulls a mix (MEMORY). I found no first-hand CPU threads.
- **Free**: many 2026 entrants: ANINA, SOLVENT (Windows only), Quell. Sources contradict each other on whether ANINA is a full-band suppressor (REPORTED [R2][R4]). The free field is crowded, uneven and closed.
- **Open source**: none permissive that I found. Spectral Compressor (GPL) is adjacent.
- **Live**: nothing equivalent.
- **Value**: very high. The gap is a documented, tested, cross-platform, permissively licensed one with a delta listen and a zero-latency filterbank mode.

### 3.4 Saturation, distortion, clipping
- **Reference**: Decapitator, Saturn 2 (28 styles, six bands), Thermal, Trash, StandardCLIP, KClip 3, Gold Clip; Softube Saturation Knob and IVGI (free) (REPORTED [S1][S2][M3]).
- **Love**: Decapitator for character, Saturn for multiband control, one-knob simplicity (REPORTED [S1][S2]).
- **Complain**: clippers, from Gearspace and KVR posts: aliasing at high frequencies in KClip, StandardCLIP a "cpu hog", Gold Clip DC offset and price at $249 (REPORTED [S3][S4][S5], anecdotal and partly contradictory).
- **Open source**: very rich in MIT (Airwindows ClipOnly3, ADClip9, Mackity, Tube2, Spiral2), BSD (chowdsp_wdf).
- **Live**: Saturator, Overdrive, Pedal, Amp, Dynamic Tube, Redux, Erosion, Roar (Suite, REPORTED [W24]). Clipper in 13 Suite.
- **Value**: clipper high (not in Standard, Intro or Live 12), general saturator medium. Differentiator: antiderivative antialiasing plus oversampling with the measured alias floor published in the repo, always gain matched.

### 3.5 Transient and envelope
- **Reference**: SPL Transient Designer, Punctuate (26 bands, REPORTED [T1]), Spiff, Physion, SplitEQ; free: Kilohearts Transient Shaper, Couture (REPORTED [T2]).
- **Love**: two knobs, works at any level. **Complain**: broadband shapers shift tone when Attack is pushed (REPORTED [T2]).
- **Open source**: LSP Beat Breather (LGPL). Little that is permissive.
- **Live**: Drum Buss Transients knob. Transient Shaper in 13 Suite.
- **Value**: high. Add a tonal/transient split so each side can be soloed and processed.

### 3.6 Multiband dynamics
- **Reference**: Xfer OTT (free), Pro-MB, Maximus, Ozone.
- **Love**: instant density. **Complain**: "made to destroy the sound out of the box", Depth does not turn it into a normal multiband, harsh high-mids, fixed crossovers (REPORTED [O1][O2]).
- **Open source**: Faust `xfer_ott` (MIT). Polarity-MD is described as open source [O2]; I could not find its repo or licence (UNKNOWN).
- **Live**: Multiband Dynamics, whose preset OTT was based on (REPORTED [O2]). Multiband Rack in 13.
- **Value**: high. Same instant result with movable crossovers, separate up/down amounts, a high tamer and a picture of each band's window.

### 3.7 Modulation
- **Reference**: TAL-Chorus-LX (free), ValhallaSpaceModulator (free), PhaseMistress, UberMod, Dimension-D types.
- **Love**: recognisable vintage voices (Juno), low CPU (REPORTED [D1][D2]). **Complain**: chorus that collapses or thins in mono (MEMORY).
- **Open source**: permissive and good: stone-phaser, ensemble-chorus, ChowPhaser, Airwindows TakeCare.
- **Live**: well covered: Chorus-Ensemble, Phaser-Flanger, Shifter, Auto Pan-Tremolo.
- **Value**: medium. One device with BBD, ensemble, dimension, through-zero and barber-pole voices, with a mono-safety readout. Good early build because the DSP is known.

### 3.8 Delay
- **Reference**: EchoBoy, ValhallaDelay, Timeless 3; free: Deelay, Valhalla Freq Echo, Supermassive (REPORTED [Y1][Y2]).
- **Love**: many characters, ducking, diffusion. **Complain**: dated or crowded interfaces and price on the paid ones (MEMORY).
- **Open source**: ChowMatrix (BSD), Regrader (MIT), Airwindows TapeDelay2 (MIT). qdelay is GPL.
- **Live**: Delay, Echo, Filter Delay, Grain Delay, Spectral Time. Echo is excellent; one source lists it as Suite only [W24].
- **Value**: medium. Ducking, character, reverse and a per-step tap editor for non-Suite users.

### 3.9 Reverb
- **Reference**: ValhallaVintageVerb, Supermassive (free), Pro-R 2, Blackhole, Raum, Crystalline.
- **Love**: Supermassive is free with no paid tier, and Warp moves from taps to clouds. **Complain**: easy to flood a mix, runaway feedback, not a room (REPORTED [V1][V2]).
- **Free ducking reverbs already exist**: TAL-Reverb-4, Magic7, Lisc-Verb (REPORTED [V3]).
- **Open source**: CloudSeedCore (MIT), Airwindows k-series and Galactic3 (MIT), fverb (BSD), `jpverb` and `greyhole` (MIT). GPL: Dragonfly.
- **Live**: Reverb, Hybrid Reverb (Suite, REPORTED [W24]).
- **Value**: medium-high. Do not fight Supermassive on size. Build the reverb that stays out of the way: ducking, tail EQ, freeze, tempo-locked decay, visible decay by frequency.

### 3.10 Spectral
- **Reference**: Pro-Q spectral mode, MSpectral series, SpecOps, SpectrumWorx (free, GPL), FreqEcho types.
- **Love**: sounds nothing else makes. **Complain**: latency, smearing, unreadable controls (MEMORY). My search for user opinion returned almost nothing useful (UNKNOWN).
- **Open source**: SpectralSuite (Unlicense), FluCoMa (BSD), Clouds phase vocoder (MIT).
- **Live**: Spectral Resonator and Spectral Time (Suite, REPORTED [W24]).
- **Value**: high. Non-Suite users have nothing, and a spectrogram you can grab is the best visual in the suite.

### 3.11 Pitch and formant
- **Reference**: Auto-Tune, Melodyne, Little AlterBoy, MicroShift; free: Graillon 3 (current top free pick) and MAutoPitch (REPORTED [N1][N2]).
- **Love**: hard-tune, formant play, micro-shift width. **Complain**: subscriptions and licensing, latency and warble (MEMORY; I found no measured comparison).
- **Open source**: signalsmith-stretch (MIT), stftPitchShift (MIT), bungee (MPL). GPL: fat1, Rubber Band.
- **Live**: Auto Shift in all editions, Shifter.
- **Value**: low for a tuner (Graillon and Auto Shift are free). Medium-high for a scale-aware harmoniser and micro-shift doubler.

### 3.12 Stereo
- **Reference**: Wider (free), Ozone Imager (sources conflict on price), MicroShift.
- **Love**: Wider's result sums cleanly to mono (REPORTED [I1]). **Complain**: most wideners are one knob with no warning when mono breaks (MEMORY).
- **Open source**: Airwindows Srsly3, SweetWide (MIT).
- **Live**: Utility (Width, Bass Mono); Mid-Side Rack in 13.
- **Value**: medium-high and cheap to build. Per-band width with a live "what mono loses" readout in dB.

### 3.13 Lo-fi
- **Reference**: RC-20, SketchCassette II, iZotope Vinyl (free with sign-up), Decimort 2, ChowTape (free, GPL).
- **Love**: one screen of six ideas. **Complain**: reviewers agree no single free plugin replaces RC-20; people stack several (REPORTED [K1][K2]). One vendor (SCRAMBLE) now claims to fill this.
- **Open source**: Airwindows ToTape9, Flutter2, GrooveWear, DeRez5 (MIT), homecorrupter (MIT).
- **Live**: Vinyl Distortion, Redux, Erosion.
- **Value**: very high. Widely wanted, easy DSP, very visual.

### 3.14 Glitch, buffer, stutter
- **Reference**: Glitch2 (made free in August 2026 after its author Kieran Foster died, REPORTED [Q1]), Effectrix, Stutter Edit 2, Infiltrator.
- **Love**: step sequence of effects, MIDI-triggered scenes. **Complain**: an old review asks for non-4/4 and per-bar randomising (REPORTED [Q2]).
- **Open source**: TIME-1 (MIT), Clouds looping mode (MIT). Glitch2 is free, not open source as far as I found.
- **Live**: Beat Repeat, Looper.
- **Value**: high. Odd meters, probability and per-step locks, playable from Push pads through MIDI.

### 3.15 Rhythmic shaping and ducking
- **Reference**: ShaperBox, LFOTool ($49.95), Kickstart 2 (REPORTED [H1][H2]).
- **Love**: drawn curves, bands, instant pump. **Complain**: one-job tools, awkward MIDI routing to a VST in Live (vendor claim, REPORTED [H3]).
- **Open source**: GATE-1, TIME-1 and FLTR-1 (MIT). gate12, time12, filtr are GPL/AGPL.
- **Live**: Auto Pan-Tremolo, sidechain Compressor, Shaper (M4L, MEMORY).
- **Value**: very high. ShaperBox has won KVR's multi-effect vote five years running and I found no named free equivalent of the whole.

### 3.16 Granular
- **Reference**: Portal, Efx Fragments, Emergence, Ribs (free).
- **Love**: turns plain sources into moving parts. **Complain**: Portal CPU with six or more instances on older Intel machines; prices $75 to $149 (REPORTED [Z1][Z2]).
- **Open source**: Clouds and Beads (MIT), GrainflowLib (check licence). Argotlunar is GPL-2.
- **Live**: Grain Delay; Looplet in 13 Suite.
- **Value**: high. Ideal Push instrument-effect, and gen~ feasible.

### 3.17 Vocal
- **Reference**: Nectar, Vocal Rider, Pro-DS; free: T-De-Esser 2, Lisp, TDR Nova, IA De-Esser (REPORTED [X1][X2]).
- **Love**: chains that work in a minute. **Complain**: subscriptions and update plans: Waves threads describe the plan as semi-subscription and its installer as a hassle (REPORTED [X3][X4]).
- **Open source**: Airwindows DeBess (MIT), RNNoise (BSD), DeepFilterNet (MIT/Apache).
- **Live**: Auto Shift, Channel EQ, Compressor, Vocoder.
- **Value**: high for de-esser and rider together. Low for denoise in music-making.

### 3.18 Mastering
- **Reference**: Ozone, Pro-L 2 (the benchmark), LoudMax (free).
- **Love**: Pro-L 2's clean loudness and clear display. **Complain**: a Gearspace tester says LoudMax pushed hard blurs lows and squashes transients (REPORTED [A1][A2]).
- **Open source**: Signalsmith limiter (MIT). lamb-rs, matchering, master_me are copyleft.
- **Live**: Limiter with True Peak since 12.1 is good enough for many (REPORTED [A2]).
- **Value**: medium. Show target, gain matching and codec-safe true peak in one place, and let an agent explain rather than decide.

### 3.19 Metering
- **Reference**: Youlean (free), SPAN (free), MiniMeters, Insight.
- **Love**: free and accurate. **Complain**: a third-party window per job, no Push view (MEMORY).
- **Open source**: ebur128 in Rust (MIT), libebur128 (MIT). GPL: x42 meters, K-Meter.
- **Live**: Spectrum, Tuner, peak/RMS meters. No LUFS in 12 (REPORTED [W16]).
- **Value**: high in our case for a reason others lack: it is the **ears of the agent interface**. Every agent action needs a before/after measurement, and this DSP is reused by every other plugin.

### 3.20 Utility and creative oddities
- **Reference**: Kick/bass phase tools (PHASE and FREAK PHASE are free, REPORTED [U1]), Metric AB, freqshifters, halftime tools, vocoders.
- **Open source**: Signalsmith frequency shifter (MIT), Warps vocoder (MIT), SpectralSuite morph (Unlicense).
- **Live**: Utility, Shifter, Vocoder, Corpus, Resonators.
- **Value**: medium. Low-end alignment and reference matching save real sessions; halftime and freeze are quick wins.

## 4. Where free adds value: summary

1. **Fill the edition gap.** Live 13 puts the clipper and transient shaper in Suite. Standard, Intro, Lite and Live 12 owners need them, as does every other DAW.
2. **Spectral fixes**: suppressor and unmasker. Prices of $129 to $229, no permissive source code.
3. **Drawn movement**: the ShaperBox space.
4. **One-screen lo-fi**: the RC-20 space.
5. **Honest loudness**: LUFS and true peak, gain-matched everything.
6. **What no competitor has**: 8 deliberate encoders, one visual language, an agent bridge, published test measurements, and source anyone may reuse.

Do not spend effort on: ARA pitch editing, a flagship tuner, another room of hardware compressor clones, a Supermassive rival on size, stem separation (Live 12.3 has it).

## 5. Ranked build list

Rank blends user value, distance from what Live and good free plugins do, reuse across the suite, and risk (JUDGEMENT). Names are working titles and **have not been checked for trademarks or existing plugins**.

- Controls are in encoder order 1 to 8. Convention: 7 is a trim or output, 8 is Mix or Amount, except where a mix makes no sense.
- **D** = difficulty, 1 easy to 5 research project, for shipping quality including tests.
- **M4L** = gen~ version for Push standalone: Y realistic, P partial or reduced, N not sensible.

| # | Working title | Concept in one line | 8 headline controls | Signature visualiser | D | M4L |
|---|---|---|---|---|---|---|
| 1 | Contour Shaper | Draw the movement: volume, filter, pan, crush and time lanes, synced or note triggered | Lane, Pattern, Rate, Depth, Smooth, Swing, Trigger, Mix | Waveform before/after scrolling under an editable curve | 4 | P |
| 2 | Soften | Automatic resonance and harshness suppressor with delta listen | Depth, Sharpness, Selectivity, Speed, Focus Freq, Focus Width, Delta, Mix | Spectrum with a falling curtain showing what is being removed | 4 | N |
| 3 | True Level | LUFS, true peak, LRA, correlation and spectrum; the agent's ears | Target, Window, Slope, Speed, Freeze, Reference, Mono check, Trim | Loudness history as a landscape with the target as a horizon | 2 | P |
| 4 | Clip Line | Transparent peak clipper with a published alias floor | Drive, Ceiling, Knee, Shape, Low guard, Oversample, Output, Mix | Waveform with the shaved peaks glowing, plus transfer curve | 2 | Y |
| 5 | Make Room | Sidechain spectral ducker: moves only the clashing bands (see patent note 2.3) | Depth, Precision, Attack, Release, Low limit, High limit, Mid/Side, Mix | Two spectra overlaid, collision zones lit and yielding | 4 | N |
| 6 | Keepsake | One-screen lo-fi: noise, wobble, drive, digital, space, age | Noise, Wobble, Drive, Bits, Space, Age, Tone, Mix | Tape and vinyl cross-section that physically warps | 3 | Y |
| 7 | Equaliser | Dynamic EQ with sidechain masking and encoder-first band focus | Band, Freq, Gain, Q, Type, Dyn range, Threshold, Output | Draggable curve over spectrum, with ghosted dynamic excursion | 3 | N |
| 8 | Snap | Transient shaper with tonal/transient split and solo | Attack, Sustain, Speed, Split, Focus Freq, Clip, Output, Mix | Hits overlaid and aligned, before versus after envelope | 2 | Y |
| 9 | Pressure Cooker | Up and down three-band compressor that can also be gentle | Depth, Up, Down, Time, Low X, High X, High tame, Mix | Three breathing columns, each squeezed between two plates | 3 | Y |
| 10 | Scatter | Step-sequenced buffer effects with probability and odd meters | Effect, Length, Repeat, Pitch, Chance, Steps, Seed, Mix | Loop as a ring of coloured slices with the read head visible | 4 | P |
| 11 | Pump | One-knob ducker: sync, note or sidechain, no routing puzzle | Amount, Length, Curve, Offset, Low split, Trigger, Output, Mix | Kick waveform and duck curve on one timeline | 2 | Y |
| 12 | Clearing | Algorithmic reverb that stays out of the way: ducking, tail EQ, freeze | Size, Decay, Pre-delay, Damping, Low cut, Motion, Duck, Mix | Decay by frequency as a slowly collapsing surface | 4 | P |
| 13 | Low End | Kick/bass alignment, bass mono, sub harmonics | Delay, Phase, Polarity, Mono below, Sub amount, Sub freq, Tighten, Output | Sum-versus-parts meter and overlaid low-band waves | 3 | P |
| 14 | Cloudbank | Real-time granular texture with freeze | Position, Size, Density, Pitch, Texture, Spread, Freeze, Mix | Grains as particles over the captured buffer | 3 | Y |
| 15 | Stillness | Spectral freeze, blur and smear | Freeze, Blur, Smear, Tilt, Low, High, Drift, Mix | Spectrogram that visibly holds and melts | 3 | N |
| 16 | Warmth | Multi-character saturator, always gain matched | Drive, Character, Bias, Focus, Tone, Dynamics, Output, Mix | Harmonic bars rising above the transfer curve | 3 | Y |
| 17 | Ess | De-esser with a relative detector and listen | Amount, Freq, Width, Sensitivity, Speed, Mode, Listen, Mix | Time-frequency strip flagging each caught sibilant | 2 | Y |
| 18 | Echo Garden | Character delay with ducking, diffusion and tap pattern | Time, Feedback, Character, Diffuse, Filter, Wobble, Duck, Mix | Taps as fading blooms, brightness showing tone | 3 | Y |
| 19 | Final | True-peak limiter with target assist | Drive, Ceiling, Release, Character, Clip blend, Link, Match, Bypass-matched | Gain reduction ribbon over waveform plus LUFS pointer | 4 | N |
| 20 | Width | Per-band stereo width that shows what mono loses | Width, Low, Mid, High, Low X, High X, Decorrelate, Output | Goniometer with a mono-loss gauge per band | 2 | Y |
| 21 | Ride | Vocal and bus level rider that can write automation through the agent | Target, Range, Speed, Gate, Breath hold, Sidechain, Output, Mix | Fader path drawn over the phrase it is levelling | 2 | Y |
| 22 | Squeeze | Teaching compressor: clean to opto-like to FET-like on one knob | Threshold, Ratio, Attack, Release, Character, SC filter, Makeup, Mix | Moving ball on the transfer curve with a gain-reduction trail | 3 | Y |
| 23 | Chorale | Scale-aware harmoniser and formant shifter | Voice 1, Voice 2, Voice 3, Key/Scale, Formant, Humanise, Spread, Mix | Voices as lines on a live staff | 4 | P |
| 24 | Doubler | Micro-pitch and micro-delay thickener, mono-safe | Detune, Delay, Voices, Drift, Width, Tone, Output, Mix | Copies orbiting the dry signal | 2 | Y |
| 25 | Ensemble | BBD chorus, string ensemble, dimension, through-zero | Rate, Depth, Voice, Taps, Feedback, Tone, Width, Mix | Delay lines swaying, with sweep position | 2 | Y |
| 26 | Spiral | Phaser and barber-pole with 2 to 24 stages | Rate, Depth, Stages, Centre, Feedback, Spread, Env, Mix | Notches climbing an endless staircase | 2 | Y |
| 27 | Sympathy | Resonator bank tuned to the Set's scale or incoming notes | Root, Scale, Decay, Brightness, Spread, Exciter, Voices, Mix | Strings that vibrate with the real energy of each partial | 3 | Y |
| 28 | Slowtime | Half-time, reverse, tape stop and vari-speed performer | Speed, Division, Reverse, Stop, Crossfade, Tone, Low bypass, Mix | Tape reel with true read and write heads | 2 | Y |
| 29 | Morph Filter | Two filters morphing, with envelope, LFO and drive | Cutoff, Resonance, Morph, Drive, Env, LFO rate, LFO depth, Mix | XY pad with the live response curve | 3 | Y |
| 30 | Reference | Level-matched A/B against a track, with tonal difference | Slot, Match, Band, Mid/Side, Loop, Smoothing, Tilt, A/B | Your spectrum inside the reference's normal range band | 3 | N |
| 31 | Drift Shift | Frequency shifter and ring modulator in a feedback loop | Shift, Fine, Feedback, Delay, Direction, LFO, Tone, Mix | Partials sliding on a log ruler | 2 | Y |
| 32 | Crossbreed | Vocoder and spectral cross-synthesis of two inputs | Bands, Formant, Attack, Release, Carrier, Morph, Noise, Mix | Two spectra weaving into a third | 4 | P |
| 33 | Places | Convolution with morphing between impulse responses | IR A, IR B, Morph, Size, Decay, Pre-delay, Tone, Mix | Impulse responses as landscapes blending | 3 | P |
| 34 | Spectral Gate | Bin-wise gate and scrambler for texture or cleaning | Threshold, Contrast, Attack, Release, Low, High, Scramble, Mix | Spectrogram where only surviving bins shine | 3 | N |
| 35 | Shimmer | Pitch-shifting feedback reverb and swells | Decay, Interval, Amount, Swell, Damping, Motion, Duck, Mix | Light climbing in octaves | 3 | P |
| 36 | Amp Room | Neural amp and cabinet loader for NAM models | Model, Input, Gate, Bass, Mid, Treble, Cab, Output | Input level against the model's trained sweet spot | 4 | N |

### 5.1 Suggested waves

| Wave | Effects | Why |
|---|---|---|
| 1, prove the shell | 3, 4, 8, 11, 20 | All D2, no FFT latency. Exercises meters, sidechain, MIDI, oversampling, gain matching and the Push layout. |
| 2, headline | 1, 2, 6, 7, 9, 17 | The effects people will download the suite for. |
| 3, sound design | 10, 12, 14, 15, 16, 18, 25, 26, 28 | Mostly MIT or BSD groundwork to build from. |
| 4, specialist | 5, 13, 19, 21 to 24, 27, 29 to 36 | After the patent check on 5 and once the STFT and pitch engines are solid. |

### 5.2 Shared engines to build once

Zero-delay SVF and crossover bank. STFT frame with one latency contract (serves 2, 5, 15, 30, 32, 34). Oversampler with ADAA shapers (4, 6, 16, 19). Curve editor widget and pattern store (1, 11, 18). Envelope, transient and loudness detectors (nearly all). Grain and buffer engine (10, 14, 28). Pitch engine (23, 24, 35). FDN reverb core (12, 35).

### 5.3 Acceptance tests every effect should pass (JUDGEMENT)

- Null test at Mix 0 and at neutral settings, with latency compensated.
- Reported latency equals measured latency at 44.1, 48 and 96 kHz and block sizes 1 to 4096.
- Alias floor for a 5 kHz sine at full drive measured and published.
- Bypass and mix are loudness matched within 0.5 LU for the drive effects.
- No denormals, NaNs or allocation on the audio thread; parameter sweeps do not click.
- Mono sum loss reported for every stereo effect.

## 6. Open questions

1. Do Live 13's final editions keep Clipper and Transient Shaper in Suite only? Coverage says so; Ableton's comparison page was not readable.
2. Does Live 13 add a LUFS meter? Found nothing either way.
3. Do the iZotope masking patents affect effect no. 5?
4. Does Push 3 standalone accept v8 and gen~ devices at the CPU cost of a granular or multiband effect? Needs hardware.
5. How many plugin parameters does Live auto-map to Push for a VST3, and in what order? The first eight parameters must be the headline controls; platform research should confirm the rule.
6. Real user complaints. Forum threads were not directly readable, so the "complain" lines lean on roundups. A pass through r/ableton, KVR and Gearspace with proper access would sharpen the ranking.
7. ANINA, Quell, SOLVENT and SCRAMBLE should be installed and measured before claiming a gap in categories 3.3 and 3.13.

## 7. Sources

Web entries are search-result summaries of these pages; the pages were not opened.

**Live**
- L1 https://github.com/gluon/AbletonLive12_MIDIRemoteScripts (file `Push2/custom_bank_definitions.py`; unofficial decompile, facts used only, no code reused)
- W1 https://www.ableton.com/en/release-notes/live-12/
- W2 https://weraveyou.com/2024/07/ableton-live-12-1-features/
- W3 https://www.ableton.com/en/blog/live-121-adds-auto-shift-drum-sampler-and-more-now-in-public-beta/
- W4 https://www.ableton.com/en/blog/live-12-2/
- W5 https://www.ableton.com/en/blog/live-12-3-is-here/
- W6 https://cdm.link/ableton-live-12-3-guide/
- W7 https://synthanatomy.com/2025/11/ableton-live-12-stay-creative-and-in-focus-an-overview-of-the-new-features.html
- W8 https://www.ableton.com/en/blog/live-12-4-is-out-now/
- W9 https://sonicbloom.net/erosion-chorus-ensemble-delay/
- W10 https://www.synthtopia.com/content/2026/11/11/ableton-announces-live-13-adding-step-sequencing-ara-2-support-new-sound-design-tools/
- W11 https://www.ableton.com/en/release-notes/live-13-beta/ (builds 13.0b26 to 13.0b31 listed)
- W12 https://www.ableton.com/en/live/
- W13 https://mixing.co.kr/en/44431 and https://weraveyou.com/2026/11/ableton-live-13-whats-new/
- W14 https://synthanatomy.com/2026/11/ableton-live-13-major-update-brings-step-sequencer-ara-2.html
- W15 https://sleepfreaks-dtm.com/en/arrange-view-live/ableton-live-13/
- W16 https://mastering.to/mastering-in-ableton
- W17 https://www.audeobox.com/learn/ableton/how-to-master-in-ableton/
- W18 https://gear-book.app/guides/ableton-live-native-plugins-best-upgrades
- W19 https://borncreativeaudio.com/blog/best-sidechain-plugins
- W20 https://www.antarestech.com/blog/vst3-au-aax-clap-plugin-formats-2026
- W21 https://help.ableton.com/hc/en-us/articles/8483166334748-Push-3-Technical-FAQ
- W22 https://help.ableton.com/hc/en-us/articles/360001820360-Viewing-the-latency-of-a-plugin-or-Live-device
- W23 https://gearspace.com/threads/ableton-live-13.1471168/
- W24 https://synthanatomy.com/2023/11/ableton-live-12-intro-standard-and-suite-what-are-the-differences.html and https://www.sendandreturnaudio.com/ableton-live-editions

**Repositories (licence files read directly)**
- G1 https://github.com/airwindows/airwindows (`LICENSE`, `Airwindopedia.txt`)
- G2 https://github.com/Signalsmith-Audio/basics , /dsp , /signalsmith-stretch
- G3 https://github.com/pichenettes/eurorack
- G4 https://github.com/electro-smith/DaisySP
- G5 https://github.com/GhostNoteAudio/CloudSeedCore , https://github.com/ValdemarOrn/CloudSeed
- G6 https://github.com/jpcima/stone-phaser , /ensemble-chorus , /string-machine , /bbd-delay-experimental
- G7 https://github.com/jpcima/fverb
- G8 https://github.com/Chowdhury-DSP/ChowMatrix , https://github.com/Chowdhury-DSP/chowdsp_wdf , https://github.com/jatinchowdhury18/ChowPhaser , /KlonCentaur , /RTNeural
- G9 https://github.com/igorski/regrader , /fogpad , /transformant , /homecorrupter
- G10 https://github.com/tiagolr/tilr_jsfx
- G11 https://github.com/andrewreeman/SpectralSuite
- G12 https://github.com/flucoma/flucoma-core
- G13 https://github.com/grame-cncm/faustlibraries (`reverbs.lib`, `compressors.lib`, `misceffects.lib`)
- G14 https://github.com/sdroege/ebur128 , https://github.com/jiixyj/libebur128
- G15 https://github.com/xiph/rnnoise
- G16 https://github.com/Rikorose/DeepFilterNet
- G17 https://github.com/sdatkinson/NeuralAmpModelerCore
- G18 https://github.com/SolarLiner/valib
- G19 https://github.com/SamiPerttu/fundsp , https://github.com/HEnquist/rubato , https://github.com/HEnquist/realfft
- G20 https://github.com/jurihock/stftPitchShift
- G21 https://github.com/sevagh/pitch-detection , https://github.com/alesgenova/pitch-detection
- G22 https://github.com/bungee-audio-stretch/bungee
- G23 https://github.com/robbert-vdh/nih-plug (`README.md`, each `plugins/*/Cargo.toml`)
- G24 https://github.com/surge-synthesizer/surge , /sst-effects , /sst-filters , /sst-waveshapers , /SpectrumWorx
- G25 https://github.com/mtytel/vital
- G26 https://github.com/jatinchowdhury18/AnalogTapeModel , https://github.com/Chowdhury-DSP/BYOD , /ChowMultiTool , /chowdsp_utils
- G27 https://github.com/ZL-Audio/ZLEqualizer , /ZLCompressor , /ZLSplitter
- G28 https://github.com/magnetophon/lamb-rs , /VoiceOfFaust
- G29 https://github.com/tiagolr/gate12 , /time12 , /reevr , /qdelay
- G30 https://github.com/tiagolr/filtr , https://github.com/OTODESK4193/QuadMorphFilter
- G31 https://github.com/lsp-plugins/lsp-plugins
- G32 https://github.com/michaelwillis/dragonfly-reverb , https://github.com/essej/paulxstretch , https://github.com/vvvar/PeakEater , https://github.com/tote-bag-labs/valentine , https://github.com/Kiriki-liszt/JS_Inflator_to_VST2_VST3 , https://github.com/trummerschlunk/master_me , https://github.com/lucianodato/noise-repellent , https://github.com/wwmm/easyeffects , https://github.com/sergree/matchering , https://github.com/mzuther/K-Meter , https://github.com/mzuther/Squeezer , https://github.com/p-hlp/CTAGDRC
- G33 https://github.com/zamaudio/zam-plugins , https://github.com/x42/fat1.lv2 , /fil4.lv2 , /meters.lv2 , https://github.com/mourednik/argotlunar , https://github.com/breakfastquay/rubberband , https://github.com/supercollider/sc3-plugins
- G34 https://github.com/SpeakingColors/phasepaw
- G35 https://github.com/acids-ircam/RAVE , /nn_tilde

**Patents**
- P1 https://patents.google.com/patent/US5973252 , https://uspto.report/patent/grant/5973252
- P2 https://patents.justia.com/assignee/izotope-inc

**Market and opinion**
- M1 https://www.kvraudio.com/readers-choice-awards/2026/
- M2 https://www.kvraudio.com/best-audio-and-midi-software---2026-kvr-readers-choice-awards-winners-announced
- M3 https://bedroomproducersblog.com/free-vst-plugins/
- M4 https://mixinggpt.com/blog/best-free-vst-plugins-2026
- E1 https://musicproductionwiki.com/articles/fabfilter-pro-q-4-review , https://mixinggpt.com/blog/fabfilter-pro-q-4-review-2026
- E2 https://musictech.com/reviews/plug-ins/fabfilter-pro-q-4-review/
- R1 https://www.musicmanta.com/news/oeksound-soothe3 , https://oeksound.com/manuals/soothe3/
- R2 https://nolvra.com/guides/free-soothe-alternatives (vendor)
- R3 https://kernaudio.io/guides/resonance/soothe-2-alternatives (vendor)
- R4 https://bedroomproducersblog.com/2026/03/04/free-trackspacer-alternatives/
- S1 https://www.soundshaper.org/blog/best-saturation-plugins
- S2 https://artistsindsp.com/the-best-17-saturation-vst-plugins/
- S3 https://gearspace.com/threads/kazrog-kclip-how-does-it-compare.1016938/page-5
- S4 https://www.kvraudio.com/forum/viewtopic.php?t=598135
- S5 https://artistsindsp.com/the-ultimate-guide-to-the-9-best-clipper-vst-plugins-2025/
- T1 https://lordreverb.com/plugins/newfangled-audio-punctuate-review/
- T2 https://www.soundshaper.org/blog/best-transient-shaper-plugins
- O1 https://www.kvraudio.com/forum/viewtopic.php?t=577750&start=15
- O2 https://bedroomproducersblog.com/free-vst-plugins/ott/
- D1 https://plugindrop.net/posts/best-free-chorus-flanger-vst/
- D2 https://rolling-notes.com/reviews/best-phaser-flanger-plugins-2026/
- Y1 https://output.com/blog/best-delay-plugins
- Y2 https://bedroomproducersblog.com/free-vst-plugins/delay/
- V1 https://thepluginreport.com/2025/08/18/valhalla-supermassive-in-2025/
- V2 https://upsound.org/en/software/valhalla-supermassive/
- V3 https://bedroomproducersblog.com/free-vst-plugins/reverb/ , https://frctlaudio.com/blog/sidechain-reverb-ducking
- N1 https://bedroomproducersblog.com/free-vst-plugins/autotune/
- N2 https://www.musehub.com/learn/best-free-autotune-plugins
- I1 https://polyversemusic.com/products/wider/ , https://kernaudio.io/guides/stereo/stereo-imaging-plugins
- K1 https://producelikeapro.com/blog/rc-20-retro-color-review/
- K2 https://zeroplugs.com/free-alternatives-to/xln-rc-20-retro-color/ , https://scrambleplugin.com/rc-20-alternative/ (vendor)
- Q1 https://illformed.com/ , https://synthanatomy.com/2026/08/illformed-glitch%C2%B2-fx-plugin-is-now-free-in-memory-of-the-creator-kieran-foster.html
- Q2 https://www.kvraudio.com/product/glitch-by-illformed
- H1 https://www.soundshaper.org/blog/kickstart-2-vs-shaperbox-3
- H2 https://blog.dubspot.com/plugins/lfo-tool
- H3 https://slynk.gumroad.com/l/db2 (vendor)
- Z1 https://www.soundshaper.org/blog/portal-vs-efx-fragments
- Z2 https://drzysz.com/blog/output-portal-alternatives/
- X1 https://ghostnotesupply.com/blogs/magazine/best-free-de-esser-plugins
- X2 https://bedroomproducersblog.com/2026/08/13/immanent-audio-ia-de-esser/
- X3 https://www.kvraudio.com/forum/viewtopic.php?p=9260950
- X4 https://gearspace.com/threads/waves-v10.1219179/page-2
- A1 https://gearspace.com/threads/loudmax-is-the-best-limiter-heres-why.594222/page-2
- A2 https://borncreativeaudio.com/blog/best-limiter-plugins , https://www.audiopluginguy.com/best-limiter-plugins-in-2026-transparent-loudness-punch-and-master-bus-control/
- U1 https://www.kvraudio.com/forum/viewtopic.php?p=9349999 , https://pmeexperts.com.br/freakphase/
