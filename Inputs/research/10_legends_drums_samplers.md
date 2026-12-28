# Legends: drum machines, samplers and grooveboxes

Researched 28 December 2026. No code was compiled and no plugin was changed for this report.

How each claim is marked:

- **[read]** I opened the source and read it. The link is next to the claim or in the source list.
- **[snippet]** I saw it only in a search result. Treat it as a good lead, not as proof.
- **[calc]** I calculated it here from numbers marked [read].
- **[ours]** Read in our own repository.
- **[memory]** From general knowledge, not checked.

The model names below belong to their makers. They are used here only to say what was studied. None of them should appear in the name of a plugin or a preset.

---

## 1. Conclusions

### 1.1 The answer in ten lines

1. **We do not need a new drum machine.** Rudiment (kit), Thud (kick), Satchel (pocket studio), Gridwork (step sequencer on Push's pads), Dig (pressure repeats) and Keepsake (converter dirt) already cover the ground. They miss specific things, and each of those things can be added.
2. **The largest gap is separate outputs.** Every machine in this field with a serious studio life had them. Our framework has one stereo output [ours]. Rudiment needs it now, and any later drum or sampler plugin will need it too.
3. **Rudiment should learn three more ways to make a drum**: *Ring* (808 type), *Spark* (909 type) and *Chip* (early sampled type). It has 48 parameters and room for 16 more [ours], and its pad map, choke, touch and picture can stay.
4. **The 808 is now fully documented in the open.** An Apache-2.0 document gives every voice with component values, checks them against the service notes and against recordings of a real unit [read]. Our DSP report listed the cymbal oscillator frequencies as an open question. They are answered in 2.1.
5. **Our hats and cymbals use the wrong set of squares for an 808.** We run six squares from 414 Hz with ratios taken from Plaits [ours]. The real machine runs 205.3, 304.4, 369.6, 522.7, 540 and 800 Hz through two narrow band-passes and a one-sided VCA, with no noise [read]. Cymbals are first on our own list of expected weakest sounds, so this is a repair as well as a legend.
6. **An 808 that repeats exactly is not an 808.** The drum resonators keep ringing when the next hit arrives, so every hit differs [read]. Thud restarts its phase at zero [ours]. A resonator that keeps its state is the most valuable single change to Thud.
7. **The samplers' sound is four rules, not sixteen presets**: how the numbers are stored, how pitch is changed, what filter follows, and whether that filter moves. Keepsake covers part of the first. Nothing we have pitches audio the way these machines did.
8. **Live has no gap for a clean slicer.** Simpler already slices and spreads slices over pads. A slicer of ours is worth building only if pitch works by clock rate, each voice has its own filter, and it captures live audio. Build it in Max for Live first, because there file dropping, saving and Push standalone come with the platform.
9. **Swing is a number, not magic.** It is the share of a pair that the first note takes: 50 % straight, 66 % triplet. Listeners in a funk pattern needed about 24 ms before they noticed swing on all instruments, musicians about 20 ms [read]. The tick grids of old machines differ from an exact percentage by under 1 ms. Agree on one swing law across the suite and stop there.
10. **Do not model clock jitter.** The measured figures are 0.1 to 4.5 ms [snippet], below what listeners notice in a groove [read]. In a controlled test, removing random deviations raised swing ratings slightly and doubling them lowered ratings clearly [read].

### 1.2 What to build, in order

Value is how much musicians would gain, 1 to 10. Effort is 1 to 10. The order follows value against effort, and what has to exist first.

| # | Build | Kind | Value | Effort | Why in this place |
|---|---|---|---|---|---|
| 1 | Drum Rack files that hold Rudiment, so Push shows its drum layout | presets only | 8 | 2 | Days of work, and it settles the "drum machine that Push plays" question. Needs one test on a Push |
| 2 | Gridwork: a Slide lane, a "Follow Live's swing" switch, four patterns | extend | 8 | 3 | A Slide lane gives every step its own tone on all our instruments, which is what made the Machinedrum loved |
| 3 | Separate outputs in the framework | framework | 8 | 5 | Mixing a kit needs it. Unblocks 4, 8 and 10 at their full worth. Until then a rack with one Rudiment per pad is a heavy way round |
| 4 | Rudiment *Ring* machine, plus the shared metal bank | extend | 9 | 6 | The most wanted sound in the field, and the repair of our weakest voices |
| 5 | Thud *Ring* body that keeps its state | extend | 7 | 3 | Uses the same resonator module as 4 |
| 6 | Keepsake converter types with fractional clock | extend | 7 | 3 | Every track can use it; also gives the modules for 8 and 9 |
| 7 | One swing law, one module, used by all | framework | 6 | 2 | Tidies five devices; small and safe |
| 8 | Rudiment *Spark* and *Chip* machines | extend | 8 | 6 | Second and third most wanted characters |
| 9 | Offcut M: slicer with old-sampler pitch | Max for Live | 7 | 5 | Tests the idea with little framework work, and may run on Push standalone |
| 10 | Offcut: the same as a plugin | new plugin | 8 | 8 | Only after 9 has proved itself. Needs audio stored in the plugin state |
| 11 | Preset banks: hexagon-pad toms, beat box, small silver box, early sampled kits | presets only | 6 | 2 | After 4 and 8 |
| 12 | Satchel: four patterns and a chain | extend | 5 | 3 | Fixes its stated limit |

Leave out: a new pocket machine, a stand-alone "808 plugin", a jitter model, a new note-repeat device, a new parameter-lock groovebox. Section 1.4 gives the reasons.

### 1.3 Machine by machine, against what we have

| Legend | Why people love it | What we have [ours] | Verdict |
|---|---|---|---|
| TR-808 | Long tuned kick, hats with no noise in them, drums that answer each other | Rudiment and Thud, both drawn curves rather than circuits | Extend both |
| TR-909 | Kick that knocks, snare with weight, hats with a hard papery edge | Thud can come close on the kick. No 6-bit hats | Extend Rudiment |
| TR-606, CR-78 | Thin, light, sits in a mix | Close with Rudiment settings, wrong metal | Presets on *Ring* |
| LM-1, LinnDrum, DMX | Early sampled drums that stay bright when tuned down; the kick's opening and closing filter | Nothing. Keepsake after a drum tunes nothing | Extend Rudiment: *Chip* |
| Drumulator, TR-707, RZ-1 | Cheaper relatives of the same idea | Nothing | Presets on *Chip* |
| Simmons SDS-V | The falling tom of the early 1980s | Thud and Rudiment both have drawn pitch falls and noise | Presets only |
| SP-1200 | Grit from skipped and repeated samples, warmth from two moving filters | Keepsake has bits and rate, no pitch by skipping | Extend Keepsake, then Offcut |
| MPC60 | Pads, note repeat by pressure, swing, a soft 12-bit store | Dig does pressure repeats, Pocket and Gridwork do swing | Presets, swing law |
| S900 and S950 | Pitch by clock, steep filter that follows | Nothing | Offcut |
| Machinedrum | Every step can have its own sound | Gridwork stores velocity, chance, ratchet, length and pressure per step. No slide | Extend Gridwork |
| Volca, Pocket Operators | Immediate, small, play with effects by hand | Satchel, with effects under pressure | Small extension |

### 1.4 What not to build, and why

- **A plugin that is only "an 808".** Live 13 brings Drum Synth with more than twenty engines in nine groups, among them modelled kicks of the 808, 909 and CR-78 type [snippet, isotonikstudios.com]. Sources disagree on which editions include it. What Live will not give is a whole kit in one device whose hats and cymbals share one metal bank, with pressure and slide, in Live 12 and in other hosts. That is Rudiment, extended.
- **A drum plugin with its own step sequencer window.** Push shows its drum step sequencer for Drum Racks, and pads belong to Live, not to a plugin. A sequencer inside a VST3 would be a mouse sequencer. Gridwork can already take the pads [ours]. Live 13 also adds a step-sequencer clip.
- **A note-repeat device.** Dig already repeats in time with pressure as loudness, with swing [ours].
- **A jitter or "clock feel" control.** See line 10 above.
- **Sampled drum content of any kind.** The hats and cymbals of the 909, and all sounds of the LinnDrum, DMX, 707 and RZ-1, are ROM recordings. We rebuild the storage and playback, and feed it with our own synthesised drums.

### 1.5 Rights

- **Patents.** These machines date from 1978 to 1989. Patents last at most about 20 years from filing [memory], so any on the original circuits have ended. I could not open a patent database, so this rests on dates and not on a search. Two areas might still have live patents and we avoid both: Roland's own modelling method from the 2010s [memory], and recent automatic slicing or stem-separation methods. Our designs use textbook parts: two-pole resonators, square oscillators, companding, sample-and-hold, onset detection by energy change.
- **Trade marks and look.** Roland has filed for the *look* of the 808 and 303, including the row of coloured buttons, in Germany and the United States. One outlet reports the German ones as registered; the state of the US filings for the look in 2026 is unknown [snippet, musicradar.com, 5mag.net, synthanatomy.com]. [CORRECTED 28 Dec 2026, added: the *name* TR-808 is a registered US mark for plug-in software that plays virtual instruments, no. 6,082,363, registered 23 June 2020; TR-909 and TB-303 were filed on the same day for similar goods [snippet, https://trademark.justia.com/792/62/tr-79262957.html]. That is exactly our field, so the name stays out of plugins, presets and tags.] **Our pictures must not show sixteen buttons running red, orange, yellow, white, nor hexagonal pads in the Simmons style.**
- **Code.** Read for facts: gf180-monosynth (Apache-2.0), single MAME files headed BSD-3-Clause. If numbers from them reach our code, credit both in the notices. The Replicant909 project (MIT) was read only for its README and contradicts the service notes in places, so it is not a reference. One AGPL project appeared in searches and was not opened.
- **The MPC60 filter numbers in 2.4** come from a MAME file that says it follows the machine code of a later machine. I use only the resulting frequency response, which is a measurable fact, and the engineer should design a filter to that response and not copy the integers.

---

## 2. Evidence

### 2.1 TR-808, voice by voice

Main source: *tr808-reference.md* in gf180-monosynth [read, S1]. It works from the 1981 service notes, the DAFx-14 and ICMC 2014 papers of Werner, Abel and Smith, and measurements of recordings of one real unit.

**Common to all.** A 1 ms trigger pulse. Accent raises the pulse from 4 V up to 14 V. So accent excites the circuit harder: about +10 dB on drums and +6 dB on hats, with a change of tone. Parts vary by 20 % (capacitors) and 5 % (resistors), so two machines may differ by about 10 % in pitch and 50 % in ring time.

| Voice | Source of tone | Numbers |
|---|---|---|
| Kick | One bridged-T resonator that keeps ringing between hits | Rest 49.4 Hz. Decay knob is feedback: Q 2.3 to 84, time constant 15 to 544 ms. Pitch does not move with decay. First 4 to 6 ms near 130 Hz. Then a small sigh down over some hundred ms, larger for harder hits. Tone is one low-pass pole, 305 Hz to 7.2 kHz, over body and click |
| Snare | Two resonators, the high one driven by the low one, plus noise | 238 and 476 Hz (1981 parts) with time constants of about 22 and 6.8 ms, or about 173 and 336 Hz (later parts) with 30 and 9.4 ms. [CORRECTED 28 Dec 2026: the text gave 30 and 9.4 ms for both.] Noise band-pass 2.75 kHz, Q 0.7, time constant about 30 ms. Snappy changes noise level only |
| Toms, congas | One resonator, toms with low noise | Toms 90, 135, 185 Hz, Q about 25, time constants 92, 58, 44 ms. Congas 185, 280, 400 Hz, Q 38 to 56. Tom pitch starts 6 to 24 % high (at most 34 %), more with accent and depending on tuning. [CORRECTED 28 Dec 2026: measured on the toms only. The source says that a conga without accent does not sweep at all, because a threshold is not reached.] Toms add pink noise below 400 Hz, time constant 85 ms |
| Rim | Two resonators into a one-sided VCA | 455 and about 1700 Hz, Q 6.7 and 13.5, gate 22 ms |
| Claves | One resonator | 2500 Hz, Q at least 100, gated 22 to 25 ms |
| Clap | White noise, band-pass, two paths | Band-pass 1.07 kHz, Q 1.6. Path one: three bursts 10 to 12 ms apart inside 30 ms. Path two: separate tail, time constant about 47 ms |
| Maracas | White noise | High-pass 10.6 kHz, Q 2.3, 25 to 35 ms |
| Cowbell | Squares 540 and 800 Hz | Two-slope decay, band-pass about 1.1 kHz, Q 2.8 |
| Hats | Six squares, **no noise** | Band-pass 7.1 kHz Q 6, one-sided VCA, then high-pass. Open: 7.8 kHz, 90 to 600 ms. Closed: 11.7 kHz, 50 ms. Closed stops open |
| Cymbal | The same six squares | Band-passes 3.45 and 7.1 kHz, Q about 6. Three VCAs with their own envelopes, then high-passes at 2.5, 8.84 and 10.32 kHz. Decay 350 to 1200 ms |

**The six squares**: 205.3, 304.4, 369.6, 522.7 Hz fixed and 540, 800 Hz trimmed. Duty about 48 %. They run all the time, so each hit catches a different phase. The four fixed ones vary from unit to unit. The conference paper on the cymbal circuit is the second source [snippet, S2].

**The one-sided VCA** passes one polarity about 40 times more strongly than the other: roughly `4s` above zero and `0.1s` below, then soft clipping [read, S1]. This makes new harmonics, and more of them at the start. It is why linear envelopes sound too clean.

**Tells of a poor copy**, from the same source: noise in the hats; every hit identical; accent as plain volume; a kick without its two pitch effects; square tunings copied from Plaits (only 540 and 800 match); a clap with one burst; a linear VCA.

**As a bass note.** A 2025 study confirms the resting pitch near 49.5 Hz and finds that tuning far from it costs loudness: five semitones down loses about 11.8 dB as heard [read, S3]. [CORRECTED 28 Dec 2026, condition added: 11.8 dB is for the bare fundamental on near-field speakers, 6.3 dB from the speaker and 5.5 dB from the ear. A driven kick with overtones loses only 4.5 dB in the same study.] A Thud preset an octave lower needs help from drive.

### 2.2 TR-606, CR-78, Simmons SDS-V

| Machine | Facts | Mark |
|---|---|---|
| TR-606 kick | Two damped resonators, about 60 Hz (Q 7) and 130 Hz (Q 3), the second quieter | [snippet, syntexisblog.blogspot.com, davidhaillant.com] |
| TR-606 metal | Six squares, higher than the 808's: the first three near 245, 309 and 368 Hz in a simulation. The same two band-pass centres as the 808, about 7.1 and 3.44 kHz. One envelope for both cymbal paths | [snippet, baratatronix.com] |
| CR-78 | Hats, cymbal and maracas share one circuit with a different envelope capacitor each. The cymbal adds a coil resonator near 9.1 kHz | [snippet of a GitHub project; the page itself returned "not found"] |
| SDS-V | One oscillator, one noise source, SSM2044 low-pass, everything in the modulation. Bend moves both pitch and filter. The click is the same filtered noise in a short burst | [snippet, syntherjack.net, VSDS-X manual] |
| SDS-V oscillator | **Disputed**: a triangle through a low-pass near 339 Hz (manual of a software version) or a sawtooth (a Japanese circuit reading) | [snippet] |

### 2.3 TR-909

| Voice | Facts | Mark |
|---|---|---|
| Kick | An oscillator, not a resonator: triangle rounded by two diodes. The Tune knob sets **how long the pitch sweep lasts**, not the base pitch. Attack is a pulse plus a short filtered noise | [snippet, S4 and colinfraser.com] |
| Kick range | From about 280 Hz down to 42 to 75 Hz, decay 0.15 to 1.1 s | [read, Replicant909 README, low trust] |
| Snare | Two oscillators with their own control voltages; noise with its own VCA and short envelope | [snippet, service notes on manualzz.com] |
| Noise | A shift register clocked fast, with taps at 13 and 31 | [snippet, electricdruid.net] |
| Clap, rim, toms | Analogue. I found no component-level numbers that I trust | |
| Hats, crash, ride | 6-bit ROM recordings, stored compressed to full level. An analogue envelope gives back the decay. Tune changes the read clock. Decay time does not follow tune | [snippet, colinfraser.com, patchandtweak.com, tapechild.com] |
| ROM sample rate | **Disputed**: 18, 30, 32 and 60 kHz are all claimed. No Roland figure found | [snippet] |

**What follows for DSP.** Because the envelope comes *after* the 6-bit converter, the grain stays the same distance below the sound during the whole decay: 6 bits give about 38 dB [calc]. If we quantise after the envelope, the tail breaks into steps and sounds wrong.

### 2.4 The sampled machines

| Machine | Store and converter | Rate and pitch | Filter after it | Mark |
|---|---|---|---|---|
| LM-1 | 8 bit, companded | 28 kHz, tuning per drum | First units none; later units CEM3320 on low voices | [snippet, S5, tapechild.com] |
| LinnDrum | 8 bit, companded (AM6070). Eight drums share one converter in turn | About 30 kHz per voice; snare, toms and congas on their own tunable clocks | Kick and toms: 4-pole low-pass that jumps open in about 5.6 ms and closes with a 100 ms time constant. Kick rests near 1.4 kHz, toms near 650 Hz. Snare almost open, about 24 kHz | [read, S6] |
| DMX | 8 bit, companded, one converter per card | Own clock per card. 3.3 nF cards 20.8 to 39.3 kHz, centre 27.2. Snare 31.1 to 58.9 kHz, centre 40.8 [calc] | Fixed and steep: six poles, 10.4 kHz for low drums, 16.0 kHz for others. The low one is 41 dB down at 16 kHz [calc] | [read, S7] |
| TR-707 | 8 bit; crash and ride 6 bit. **The envelope drives the converter's reference** | About 25 kHz, inferred from the address clock | Band-pass per voice; diodes in kick, snare and toms change tone with level | [read, S8] |
| Casio RZ-1 | 8 bit linear | 20 kHz | Not studied | [read, MAME rz1.cpp] |
| Drumulator | 8 or 12 bit: sources disagree | About 26 kHz | Not confirmed | [snippet] |
| SP-1200 | 12 bit linear | 26.04 kHz. Pitch by skipping or repeating samples | Outputs 1 and 2: SSM2044 that moves with the sound. 3 to 6: fixed. 7 and 8: none. The reissue sets 3 and 4 lower than 5 and 6 | [snippet, S9] |
| SP-12 | 12 bit linear | 27.5 kHz in the study by Yeh, Nolting and Smith; 26.04 on other pages | One group of outputs is the bare staircase | [snippet, S10] |
| MPC60 | 12 bit "non-linear" | 40.0 kHz fixed. The emulator steps through samples without interpolation | A gentle roll-off belonging to the store, see below. Ten outputs | [read, S11] |
| S900, S950 | 12 bit linear | 7.5 to 40 kHz, S950 to 48 [snippet]. **Pitch by changing the voice's own clock** | One steep switched-capacitor low-pass per voice with its own clock. [CORRECTED 28 Dec 2026, settled for the S900: the source lists nine MF6-50 chips. That chip is a sixth-order Butterworth low-pass, 36 dB per octave, with its corner at clock ÷ 50 [snippet, datasheet]. "Two poles" is wrong for this machine. The S950 is still unproved.] | [read, S12, for clocks and chip; chip data snippet] |

**Companded 8 bit against linear 12 bit.** I calculated the signal-to-noise ratio of a sine from the DAC table in MAME's dac76 file:

| Level of the sine | 8 bit companded | 12 bit linear | 8 bit linear |
|---|---|---|---|
| 0 dB | 39.5 dB | 74.0 dB | 49.9 dB |
| -20 dB | 37.1 dB | 53.9 dB | 29.5 dB |
| -40 dB | 34.7 dB | 33.8 dB | 11.1 dB |
| -60 dB | 20.4 dB | 15.0 dB | not usable |

So the early companded machines have grain that rides on the sound and vanishes with it. Linear 12 bit is clean when loud and rough in tails. These are two different sounds, and one "Bits" knob cannot give both.

**What "non-linear 12 bit" may mean in the MPC60.** The playback path in the emulator applies a low-pass that starts near 3.07 kHz and settles 13.7 dB down at the top [calc from S11]:

| 1 kHz | 3 kHz | 5 kHz | 10 kHz | 15 kHz | 18 kHz |
|---|---|---|---|---|---|
| -0.5 dB | -2.9 dB | -5.6 dB | -10.3 dB | -12.9 dB | -13.6 dB |

This is what a de-emphasis filter looks like. My reading is that treble is raised before storage and lowered after it, which pushes the 12-bit noise down in the treble. The source only says it "sounds closer". Treat it as a good guess. It is easy to build and to hear.

**Pitch method is the main difference between the samplers.** The middle column is my reasoning from the table above:

| Method | What tuning down does | Machines |
|---|---|---|
| Change the clock, fixed filter | Mirror images of the sound slide down into the open band of the filter: brighter dirt | DMX, LinnDrum snare and toms |
| Change the clock, filter follows the clock | Stays clean, gets darker | S900 and S950 with key follow |
| Fixed clock, repeat or skip samples | Uneven steps. The error pattern depends on the interval, so some intervals ring and others are clean | SP-1200; MPC60 as emulated |

At a fixed clock an octave up or down is regular. Tuning down by 5.2 semitones is the ratio of a 45 rpm record played at 33 [calc], the way producers bought more time from ten seconds of memory [snippet, headlinerhub.com].

### 2.5 Swing and timing

**Definition.** Linn: swing is the share of each pair of sixteenths that the first one takes. 50 is straight, 66 is triplet, 54 loosens a straight beat. He introduced it on the LM-1 in 1979 [snippet, attackmagazine.com interview; same text on forum.ableton.com]. The MPC60 manual limits it to 50 to 75 % [snippet, dreyandersson.com].

| Machine | Grid | Swing positions |
|---|---|---|
| LM-1 | 48 ticks per quarter [snippet] | Grid allows 50, 54.17, 58.33, 62.5, 66.67, 70.83, 75 [calc]. The panel says 50, 54, 58, 62, 66, 70 [snippet, melodiefabriek.com] |
| MPC60 | 96 ticks per quarter [snippet] | Twice as fine: 50, 52.08, 54.17, 56.25 and so on to 75 [calc] |
| TR-909 | 96 per quarter | Each shuffle step delays even sixteenths by 2 more ticks: 54.2, 58.3, 62.5, 66.7, 70.8 and perhaps 75 [snippet, kvraudio.com t=261858; first five also read in Replicant909]. Sources dispute whether there are six or seven positions |

The LM-1 and 909 therefore share one table. At 120 BPM a setting of 54 delays the second sixteenth by 10 ms, 58 by 20 ms, 62 by 30 ms and 66 by 40 ms [calc]. The rounding between "54" and 54.17 is 0.4 ms.

**What people hear** [read, S13]. In a five-part funk pattern at about 105 BPM, 64 listeners noticed swing at 24 ms when all parts swung and at 26 ms when only the drums did. Musicians needed about 19 to 20 ms. A single drum moved against the others was noticed at 19 to 24 ms, earlier when it came early than when it came late.

**What people like** [read, S14]. 160 listeners rated jazz piano recordings. Versions without random deviation were rated slightly more swinging than the originals (odds ratio 1.65). Doubled deviations were rated far lower (0.23). The mean swing ratio fell from about 2.1 at 140 BPM to 1.6 at 190 BPM: 68 % to 62 % as swing percentages [calc].

**A famous shuffle, measured** [read, S15]. The hi-hat of "Rosanna" has a ratio of 1.79, which is 64.2 % and not 66.7 [calc]. The on-beat hits are about twice as loud as the off-beat ones, and a pattern of timing and loudness repeats every two bars. The lesson: loudness alternation and a repeating two-bar shape matter, random error does not.

**Clock error, internal sequencer** [snippet]:

| Machine | Figure | Source |
|---|---|---|
| TR-909 | up to 4.46 ms | Innerclock, quoted on gearspace.com |
| TR-808 | about 1.9 ms | tubbutec.de |
| MPC60 | 0.37 ms between sixteenths. Another test of a mark II gives 4.04 ms | Innerclock, quoted on gearspace.com |
| MPC3000 | 0.10 ms | same |

### 2.6 Other grooveboxes

| Machine | What stands out | Mark |
|---|---|---|
| Machinedrum | 16 tracks, four synthesis methods, each step can hold its own value for many parameters, with glide between steps | [snippet, soundonsound.com, manual] |
| Volca Drum | Six parts with two layers each, five wave types, one shared waveguide resonator, wave folder | [snippet, korgusshop.com, sweetwater.com] |
| Pocket Operators | 16 effects held by hand while patterns run; sampling model with eight melodic and eight drum slots | [snippet, Wikipedia, gearank.com] |

Our nearest answers: Satchel for the pocket type, Mosaic plus Gridwork for the Machinedrum, Sympathy after Rudiment for the Volca Drum resonator [ours].

### 2.7 Ableton integration

| Fact | Mark | Consequence |
|---|---|---|
| Live reads up to 16 stereo outputs of a plugin through an audio track's "Audio From" | [snippet, help.ableton.com; also in our 01_platform.md] | Stay at 12 or fewer |
| Push shows the drum step sequencer when a Drum Rack is on the track. A drum plugin put on one pad and set to receive "All Notes" plays from the whole grid | [snippet, forum.ableton.com, about 13 years old] | Ship a rack. Test on Live 12 and a Push |
| In that setup the pads carry no drum names | [snippet, brilliantmindworks.com] | Try one empty, named chain per pad beside the "All Notes" chain. **Untested idea** |
| Push 3 has an encoder for the swing of repeated and quantised notes, 0 to 100 % | [snippet, Push manual] | |
| Max for Live can read and observe the set's `swing_amount` (0 to 1) and `groove_amount` | [snippet, docs.cycling74.com] | Gridwork, Dig and Pocket can follow Push's swing knob. How 0 to 1 maps to 50 to 75 % has to be measured |
| Live ships groove files named after the MPC and SP-1200. No 909 set was found in the core library | [snippet, ableton.com blog, a German guide] | Do not ship MPC grooves again. A small 909-type set, written by us from the table in 2.5, would be new |
| Simpler slices by transients, and Convert on Push makes a Drum Rack of the slices | [snippet, Push manual] | A slicer must offer sound, not slicing |
| Whether Live sends sidechain audio to a VST3 **instrument** is disputed. Several sources say yes; one developer reports it arrives on the main input | [snippet, forums.steinberg.net, lloydstellar.nl] | Test before planning live capture in a plugin |

---

## 3. Briefs

### 3.1 Separate outputs (framework)

**Need.** `PluginDef` offers one stereo output and an optional sidechain [ours].

**Design.**
- Add `outputs: &'static [&'static str]` to `PluginDef`: names of extra stereo outputs. Empty for all plugins except those that use them.
- `Ctx` gets `outs: &mut [Option<(&mut [f32], &mut [f32])>]`. A host may give fewer, so every entry can be missing.
- A drum whose output is not connected stays in the main mix. The CLAP, VST3 and AU wrappers report outputs in different ways, so do not trust "connected" alone. Give the user a switch: *Outputs: Mix, Split*. In Mix the extra outputs are silent. In Split each drum goes dry to its own output and leaves the main mix, while room and drive stay on Main. The classic machines worked the same way: plugging in a cable took the drum out of the mix [read, S8].
- Rudiment: Kick, Snare, Clap and rim, Toms, Closed, Open, Cymbals, Room. That is 8 extra outputs, 9 with Main. Satchel needs none: it plays one engine at a time.
- Movement, meters and the agent's offline render keep reading Main. The render tool should offer a render per output.

**Checks.** Split outputs plus Main equal the Mix render within -90 dB with room and drive at zero. No panic when the host passes 0, 1 or all extra outputs. Old sets load unchanged. In Live 12: the names appear in "Audio From". In Live's Freeze and Flatten: note what happens.

### 3.2 Rudiment: machines *Ring*, *Spark*, *Chip*

One new choice, **Machine**: Drawn (today's sound and the default, so old sets do not change), Ring, Spark, Chip. Pads, choke, Touch, room and drive stay as they are. Machines share four modules in `ct-dsp`:

1. **Struck resonator.** `x'' + (w/Q) x' + w² x = excitation`, trapezoidal state-variable form, band-pass output, state never cleared by a new hit. Inputs: pulse height, Q, and a momentary frequency factor.
2. **Metal bank.** Six free-running band-limited squares at the frequencies in 2.1, duty 48 %, one bank for the whole kit. A Unit seed moves the four untrimmed ones by up to 10 %.
3. **One-sided VCA.** Gain 4 above zero and 0.1 below, soft clip, two-times oversampled at least.
4. **Clocked store.** A source is computed at the machine's own clock, coded (6, 8 or 12 bit, linear or companded), held, and put on the host's time grid with band-limited steps at fractional positions.

**Ring, signal path**

| Drum | Path |
|---|---|
| Kick | Pulse of 1 ms, height 4 to 14 V from velocity → resonator at 49.4 Hz. While its drive is above a threshold (4 to 6 ms) the frequency factor is 2.6 and Q is about 6. After that a sigh of a few percent, scaled by level → one-pole Tone → output |
| Snare | Pulse → low resonator → high resonator, plus noise through the band-pass at 2.75 kHz. Wires sets noise level only |
| Toms | Resonator with pitch `f0 (1 + e · exp(-t / 20 ms))`, `e` from 0.06 soft to 0.34 hard; for congas `e` = 0 without accent [CORRECTED 28 Dec 2026]; low noise added on toms. The source writes the exponent as 3t / 60 ms |
| Rim | Two resonators → one-sided VCA |
| Clap | Noise → band-pass 1.07 kHz → three bursts, plus a separate tail |
| Hats, cymbal | Metal bank → band-passes → one-sided VCAs → high-passes, as in 2.1 |

**Spark, signal path**

| Drum | Path |
|---|---|
| Kick | Triangle → diode rounding → VCA. Pitch falls from about 280 Hz to 50 Hz. **Punch sets the length of the fall**, not its depth. A 1 ms pulse and a noise burst through a low-pass make the attack |
| Snare | Two triangles with their own short falls, plus shift-register noise split into a low-passed body and a high-passed rattle with separate envelopes |
| Toms, rim, clap | Ring's paths with a longer fall on the toms, until better evidence exists |
| Hats, cymbals | Our own metal and noise mix, levelled to full scale, through a **6-bit clocked store at 30 kHz**, then the envelope. Tune changes the clock |

**Chip, signal path**

The drawn kit's own voices, computed at the store's clock → 8 bit companded → held → per-drum filter → envelope. Kick and toms use the opening and closing 4-pole filter from 2.4. Tune changes the clock, so images come with it. Three filter sets: *Open* (none), *Steep* (10.4 and 16 kHz, fixed), *Moving* (the closing filter).

**The eight macros stay the same**: Tune, Length, Material, Snap, Tone, Drive, Room, Level. Material changes meaning by machine, and its description has to say so:

| Machine | Material | Snap |
|---|---|---|
| Drawn | as today | as today |
| Ring | how far this unit has drifted from the drawing | accent height, and with it the shifted first 5 ms |
| Spark | diode rounding, from triangle to nearly square | pulse and noise attack |
| Chip | converter and clock, from clean to coarse | how fast the filter opens |

**New parameters** (48 today, 64 allowed): Machine, Unit (seed), Accent split (velocity above which the accent acts), Chip filter, Outputs. That leaves 11 free.

**Pressure and slide** keep their choices: Roll, Pitch, Damp; Place, Length, Pitch. In Ring, Damp lowers Q while the drum rings, which the original could not do. Slide to Length moves the feedback. A held kick then gets longer under the finger.

**Picture.** Each drum shows its working parts instead of only an outline: a resonator as a circle whose radius is the ring that is left (it never snaps to zero in Ring), the six squares as six lines of light shared by all metal drums, and for Chip the held staircase drawn over the smooth wave. No coloured button row.

**Targets**

| Test | Pass |
|---|---|
| Ring kick, resting pitch after 100 ms | 49.4 Hz ± 0.5 |
| Ring kick, time constant at Length 25 % and 300 % | 15 ms and 540 ms, each within 10 % |
| Length moves the resting pitch | less than 0.3 Hz |
| Two kicks 120 ms apart, long Length | second hit differs from the first by at least 1 dB somewhere in 30 to 200 Hz, and by an amount that depends on the gap |
| Velocity 30 to 127 | level rises 9 to 11 dB on drums, 5 to 7 on hats, and the spectrum centre moves up |
| Hats and cymbal in Ring | removing the metal bank gives silence: there is no noise |
| Six squares | each within 0.5 % of 2.1 with Unit at zero |
| Clap | three peaks 10 to 12 ms apart, tail time constant 47 ms ± 5 |
| Spark kick, Punch from 0 to 1 | resting pitch unchanged, sweep length grows at least fourfold |
| Spark hat | noise floor 34 to 40 dB below the signal at the start **and** 200 ms later |
| Chip, companded sine | 39.5, 37.1 and 34.7 dB at 0, -20 and -40 dB, each within 1.5 |
| Chip, tuned -5 semitones | image energy above the original half clock rises by at least 12 dB with filter *Open* |
| Fractional hold | no sideband from one-sample jitter above -70 dB |
| Processor load | at or below 15 % for a busy kit |

### 3.3 Thud: body *Ring*

Add a choice **Body**: Drawn (default) and Ring. Ring replaces the oscillator with module 1. Decay becomes feedback, Punch the size of the first 5 ms shift, Sweep the sigh. Restarting never clears the state. Key follow retunes the resonator, and because low tuning loses loudness, add up to 6 dB of make-up below 49 Hz. Slide to Decay on a ringing note is the gesture to advertise. Targets as for the Ring kick above.

### 3.4 Keepsake: converter types

Add **Converter**: Today, Early 8 bit (companded), Twelve bit (linear), Soft twelve (treble raised before and lowered after, to the table in 2.4), Six bit (levelled before, level restored after). Replace the hold on whole host samples with the fractional hold, which removes the jitter that the notes list as a known limit [ours]. Add **Pitch trick**: 0 to +7 semitones up before the store and the same amount down after it, by skipping and repeating. This is the "sample it fast, tune it down" sound without a sampler. It needs a short crossfaded buffer, and adds latency, so it is off by default. Check: with everything at zero and Converter at Today, old presets render within -60 dB of before.

### 3.5 Gridwork, swing and the Drum Rack

- **Slide lane.** Each step stores the finger's position next to its pressure. Sent as controller 74 on the step's own MPE channel, or as a plain controller. All our instruments answer slide, so each step can have its own tone, length or place. Add a "glide to next step" switch.
- **Four patterns** (A to D) with a change at the bar, playable from four notes. Live 13's step sequencer clip is the competitor [ours, report 03]. Gridwork's reason to exist is recorded pressure and slide.
- **One swing law.** `position of every second step = pair × swing`, swing 50 to 75 %, pair = two steps. Marks at 50, 54, 58, 62, 66, 70 and 75. The same name, range and help text in Pocket, Gridwork, Dig, Satchel, Scatter and the Roll in Touch. Two extras are worth having: **Follow Live** (reads the set's swing) and **Ease at speed** (reduces swing as tempo rises, about 68 % at 140 BPM to 62 % at 190). No jitter control.
- **Accent with swing** in Pocket: off-beat hits at half the amplitude (-6 dB) and one slow two-bar shape, from the measured shuffle in 2.5.
- **The rack.** `Common Tone Kit.adg`: a Drum Rack with Rudiment on one chain set to "All Notes", 16 named pads, eight Macros mapped to Rudiment's eight. A second rack puts one Thud or Rudiment per pad for people who want Live's own mixer strips. Test on a Push: does the step sequencer appear, do the names show, does pressure reach Rudiment?

### 3.6 Offcut: a slicer that plays like an old sampler

*Offcut* is a working name: a piece left over from cutting. No other plugin or device of ours uses it.

**For whom.** Someone with a drum loop or a record who wants to replay it from pads with the weight and dirt of a 1980s sampler. Simpler already does it cleanly. So the sound of the pitch, the filter and the store is the product.

**Build it in Max for Live first** (*Offcut M*). A buffer there takes dropped files and is saved with the set, the device can record from its track, and Max for Live devices can run on Push standalone while plugins cannot [ours, reports 01 and 05]. The plugin follows if people use it. It needs two framework parts: audio stored in the plugin state (at most 20 s at 48 kHz mono 16 bit = 1.9 MB) and a file drop in the window. Live capture through a sidechain depends on the test in 2.7.

**Signal path**

1. **Take in.** Drop a file, or press Capture: the last 1, 2 or 4 bars that sounded are kept.
2. **Store.** Input filter → chosen rate → chosen code: *Twelve bit* 26 kHz, *Soft twelve* 40 kHz, *Early eight* 28 kHz companded, *Variable* 7.5 to 48 kHz at 12 bit. The store is a copy, so changes are reversible.
3. **Slice.** By onsets (energy change in three bands, 30 ms minimum gap), by equal parts, or by hand. Up to 16 slices on 16 pads from C1. Optional: one slice across the keys.
4. **Voice**, eight of them. Start point → pitch by *Skip* (fixed clock, whole samples repeated or dropped) or by *Clock* (the hold rate itself moves) → band-limited steps to the host rate → filter → envelope.
5. **Filter per voice**: *Open*; *Fixed*; *Moving* (4-pole, opens on the hit, closes in 20 to 400 ms); *Tracking* (6-pole Butterworth, cut-off follows pitch).
6. **Out.** Choke groups, pan, separate outputs for pads 1 to 8 in the plugin.

**Eight macros**

| Macro | Range | Does |
|---|---|---|
| Slice | 1 to 16, and Hand | How many pieces |
| Pitch | -24 to +12 semitones | Whole kit, by the chosen method |
| Grit | 0 to 100 % | From full rate and 16 bit to the chosen store, then beyond it |
| Filter | 200 Hz to open | Cut-off, or rest point of the moving filter |
| Close | 20 to 400 ms | How fast the filter closes; zero is fixed |
| Length | 5 to 100 % | How much of each slice sounds |
| Feel | 50 to 75 % | Swing of the built-in repeats |
| Level | -36 to +6 dB | Output |

**Touch.** Press to: *Repeat* (default: the held slice repeats on the grid, loudness from pressure), *Filter*, *Pitch*. Slide to: *Start* (default: the start point moves through the slice, heard on the next repeat), *Filter*, *Length*. Hard press with slide at the top reverses the slice.

**Picture.** The wave across the full width, cut into slices with real gaps, like pieces of tape on a table. Playing slices lift and brighten, a head runs through each one. Zoomed in at high Grit the wave becomes the actual staircase. Drag a cut to move it.

**Targets**

| Test | Pass |
|---|---|
| Skip at 0 semitones, Grit at the store, filter open | sample-exact copy of the store |
| Skip at -5.2 semitones on a 1 kHz sine | error lines at the calculated frequencies within 1 dB |
| Clock at -12 semitones on a 26 kHz store | first image band starts at 6.5 kHz |
| Tracking filter | -3 dB point within 3 % of the setting; 36 dB per octave ± 2 |
| Onsets on 20 of our own rendered loops | at least 95 % found, at most 5 % false |
| Pad to sound | no added delay beyond the buffer |
| Set saved, closed and opened | same sound, bit for bit |
| Load | at or below 15 % with eight voices |

### 3.7 Preset banks (after 3.2 and 3.3)

Eight to twelve presets each, under plain names:

- **Falling toms** (SDS-V type): Rudiment and Thud, large drop of 200 to 400 ms, click as short filtered noise, filter falls with the pitch.
- **Tea-room beat box** (CR-78 type): Ring, short, small Length, hats with a peak near 9 kHz.
- **Silver box** (606 type): Ring, kick with a second resonator near 130 Hz, squares raised by a quarter of an octave (245 Hz instead of 205 for the lowest).
- **Early sampled kits**: Chip with *Moving* (LinnDrum type), *Steep* (DMX type), 25 kHz with level-dependent tone (707 type), 20 kHz linear (RZ-1 type).

---

## 4. Sources

**Read**

- S1. TR-808 reference with component values, checks and measurements, Apache-2.0: https://github.com/2AMLogic/gf180-monosynth/blob/main/docs/tr808-reference.md and `docs/drum-verification.md` beside it
- S3. Harmonic and transposition constraints arising from the use of the Roland TR-808 bass drum: https://arxiv.org/abs/2502.07524
- S6. LinnDrum emulation with circuit notes, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/linn/linndrum.cpp
- S7. DMX, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/oberheim/dmx.cpp and the companding converter: https://github.com/mamedev/mame/blob/master/src/devices/sound/dac76.cpp
- S8. TR-707 and 727, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/roland/roland_tr707.cpp
- S11. MPC60 and its voice chip, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/akai/mpc60.cpp and https://github.com/mamedev/mame/blob/master/src/devices/sound/l4003.cpp
- S12. Akai S900 family, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/akai/s900.cpp
- Casio RZ-1, BSD-3-Clause: https://github.com/mamedev/mame/blob/master/src/mame/casio/rz1.cpp
- S13. Just noticeable differences of timing in a groove: https://www.alphaxiv.org/abs/psyarxiv:jsg94
- S14. Does it swing? Microtiming deviations and swing feeling in jazz: https://arxiv.org/abs/1904.03442
- S15. Timing and dynamics of the Rosanna shuffle: https://arxiv.org/abs/2411.06892
- Replicant909, README only, MIT, low trust: https://github.com/DanimanX/Replicant909
- pitcher, SP-12 and SP-1200 tool, README only, MIT: https://github.com/mwcm/pitcher

**Seen only as search results**

- S2. TR-808 cymbal, ICMC 2014: https://quod.lib.umich.edu/i/icmc/bbp2372.2014.221/3/--tr-808-cymbal-a-physically-informed-circuit-bendable-digital
- S4. TR-909 sound modifications: https://www.firstpr.com.au/rwi/tr-909/TR-909-Sound-Mods.pdf ; http://colinfraser.com/tr909/909mods/909mods.htm ; http://www.colinfraser.com/tr909/my909.htm
- TR-909 service notes: https://manualzz.com/doc/1060785/roland-tr-909-service-notes ; noise generator: https://electricdruid.net/tr-909-noise-generator/
- TR-909 overviews: https://www.patchandtweak.com/tr-909-the-analog-digital-hybrid-that-redefined-dance-music/ ; https://tapechild.com/blog/roland-tr-909
- S5. LM-1: https://www.alyjameslab.com/wa_files/VLINN_LINN_LM-1_DRUMS_USER_MANUAL.pdf ; https://tapechild.com/blog/linn-drum-machine
- TR-606: https://www.baratatronix.com/blog/606-cymbal-and-hi-hat-synthesis ; http://syntexisblog.blogspot.com/2010/05/roland-tr-606-bass-drum-schematic.html ; https://www.davidhaillant.com/606bd-1-2-tr-606-bass-drum-clone/
- SDS-V: https://syntherjack.net/sdsv-voice-board/ ; https://understandcircuit.seesaa.net/article/201101article_5.html ; https://manualzz.com/doc/65958784/aly-james-lab-vsds-x-simmons-drums-extended-vst-user-manual
- S9. SP-1200: https://www.rossum-electro.com/products/sp-1200 ; https://archive.org/stream/synthmanual-emu-sp-1200-owners-manual/emusp-1200ownersmanual_djvu.txt ; https://tapechild.com/blog/e-mu-sp-1200
- S10. Physical and behavioral circuit modeling of the SP-12 sampler, 2007: https://ccrma.stanford.edu/~dtyeh/papers/yeh07_icmc_sp12.pdf ; slides: https://ccrma.stanford.edu/~dtyeh/sp12/yeh2007icmcsp12slides.pdf
- Drumulator: https://en.wikipedia.org/wiki/E-mu_Drumulator ; https://www.vintagesynth.com/e-mu/drumulator
- S900 and S950: https://www.vintagesynth.com/akai/s900 ; https://modwiggler.com/forum/viewtopic.php?t=192607 ; https://www.polynominal.com/akai-s950/
- MPC60: https://www.muzines.co.uk/articles/akai-mpc60/1079 ; https://www.rogerlinndesign.com/support/support-mpc-3-10-faqs ; https://dreyandersson.com/music-production-terms/akai-mpc60/
- Swing: https://www.attackmagazine.com/features/interview/roger-linn-swing-groove-magic-mpc-timing/ ; https://forum.ableton.com/viewtopic.php?t=204626 ; https://melodiefabriek.com/sound-tech/mpc-swing-reason/ ; https://www.kvraudio.com/forum/viewtopic.php?t=261858 ; https://www.modwiggler.com/forum/viewtopic.php?t=135002
- Clock error: https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1022404-there-way-improve-tr-909-timing-jitter.html ; https://tubbutec.de/blog/tr-808-timing-groove-and-jitter/ ; https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1111297-mpc-swingin-experts-please.html
- Machinedrum: https://www.soundonsound.com/reviews/elektron-sps1-machinedrum ; https://lumbeat.com/drum-machine/machines/elektron-machinedrum/
- Volca Drum and Pocket Operators: https://korgusshop.com/products/volcadrum ; https://en.wikipedia.org/wiki/Pocket_Operators
- Live and Push: https://help.ableton.com/hc/en-us/articles/209773065-Using-multi-out-plug-ins ; https://forum.ableton.com/viewtopic.php?t=192046 ; https://www.brilliantmindworks.com/using-3rd-party-drum-plugins-ableton-push/ ; https://www.ableton.com/en/push/manual/ ; https://docs.cycling74.com/apiref/lom/song/ ; https://www.ableton.com/en/blog/get-mpc-swing-your-beats/ ; https://forums.steinberg.net/t/signal-sidechains-in-vst3i-not-all-hosts-support-it/736622
- Live 13: https://isotonikstudios.com/ableton-live-13-drum-synth-clipper-transient-shaper-first-look/ ; https://www.attackmagazine.com/news/live-13-introduces-step-sequencer-drum-synth-ara-2-new-racks/
- Roland's design marks: https://www.musicradar.com/news/it-looks-like-roland-is-trademarking-its-tr-808-and-tb-303-designs-so-why-now ; https://5mag.net/gear/roland-behringer-trademark-germany/ ; https://synthanatomy.com/2019/02/roland-registered-tb-303-tr-808-as-trademarks-clone-wars-news.html

---

## 5. What I could not find out

**Sites that the network refused.** Direct reading failed for dafx14.fau.de, speech.di.uoa.gr, attackmagazine.com and electricdruid.net. I did not work around it. That is why most machine facts outside the 808 and the emulated ones are marked [snippet]. The service notes of the 909, 606, CR-78, SDS-V and Drumulator were not read.

**Open questions, with what they block**

1. The 909's ROM clock (18 to 60 kHz claimed) and its filter values. Blocks nothing: 30 kHz is a fair start, and tuning is a control anyway.
2. The 909's clap, rim and tom component values. *Spark* borrows them from *Ring* until someone reads the service notes.
3. Whether the SDS-V oscillator is a triangle or a sawtooth. Below its 339 Hz low-pass the difference is small.
4. Cut-off frequencies of the SP-1200's fixed outputs. An MIT tool uses 7.5 and 10 kHz [read]; I found no measurement.
5. What "non-linear" means in the MPC60. My de-emphasis reading in 2.4 is an inference.
6. The S950's filter order (the S900's is settled, see 2.4), and whether any of these samplers interpolated in the chip itself. The emulator does not interpolate; it is not proof.
7. Whether the Drumulator stored 8 or 12 bits.
8. Patent status, by search. No patent text was opened.
9. Roland's US design marks in 2026, and whether the US registrations for TR-909 and TB-303 went through.
10. Which editions of Live 13 get Drum Synth.

**Needs a machine with Live and a Push**

- Does a Drum Rack with one "All Notes" chain show the step sequencer, and can the pads carry names?
- Does Live give a VST3 instrument its sidechain, and on which input?
- How does the set's `swing_amount` map to a percentage?
- Do our extra outputs keep their names in "Audio From" for VST3 and AU?

**Not done.** No listening tests, no recordings of real machines, and no code. The targets in section 3 come from published numbers, not from my own measurements.

---

## 6. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | 808 kick, claves, hats, metal bank, one-sided VCA | tr808-reference.md in gf180-monosynth (Apache-2.0) |
| Corrected | Snare ring times: 22 and 6.8 ms for the 1981 parts, 30 and 9.4 ms for the later ones | same file |
| Corrected | The pitch drop was measured on toms. A conga without accent has none | same file |
| Limited | "11.8 dB quieter five semitones down" is for a bare fundamental; 4.5 dB with drive | arXiv 2502.07524 |
| Holds, opened | LinnDrum, DMX, TR-707, RZ-1, MPC60 store and clocks; DAC table | single MAME files (BSD-3) |
| Settled for the S900 | Filter is sixth order: nine MF6-50 chips | MAME s900.cpp opened; chip datasheet searched |
| Holds, opened | Swing findings | arXiv 1904.03442 and 2411.06892 |
| Added, searched | TR-808 is a registered US mark for plug-in software | Justia digest |

**A trap in the 808 source.** It corrects itself in several places after new measurements in September 2026. An older copy gives a tom drop of 1.7 times, which none of 99 recordings of a real machine shows. Use the amended numbers.

**Still open:** the S950 filter, everything about the 909 beyond the store, and all design registers.
