# Part 3: effects for tone, colour and dynamics

Written 28 December 2026. Nothing in the repository was changed, nothing was built, nobody has listened.

**Marks.** [counted] = by script from the `params!` tables, `presets.json` and the presets in `src/lib.rs` of the 23 old plugins. [read] = I read the source or NOTES.md. [measured] = from `Outputs/performance/load.csv` (48 kHz, blocks of 64 samples, share of one core) or from a plugin's NOTES.md. [estimate] = mine, unproven. Old plugins are called by their old names so that the source can be found.

## 0. The short version

1. **23 plugins become 12 tools.** 360 controls become 358. No tool has more than 60. No engine and no sound is dropped.

| Tool | Built from | Shape | Controls | Presets | Effort |
|---|---|---|---:|---:|---|
| **Drive** | Ember, Reel, Keepsake, Shear | 4 modes | 45 | 119 | large |
| **Guitar FX** | Backline | one chain, 7 pedals | 56 | 29 | large |
| **EQ** | Contour, Balm | EQ, plus a section | 60 | 65 | medium |
| **Filter** | Sluice | one engine | 22 | 39 | small |
| **Compressor** | Squeeze, Press, Ride | 3 modes | 45 | 78 | medium |
| **Gate** | Latch, Sieve | 2 modes | 27 | 54 | medium |
| **Ducker** | Pump, Berth | 2 modes | 24 | 53 | medium |
| **De-Esser** | Hush | one engine | 12 | 25 | small |
| **Limiter** | Ceiling | one engine | 10 | 26 | small |
| **Transient Shaper** | Snap | one engine | 14 | 27 | small |
| **Utility** | Keel, Breadth, Footing | 3 sections | 23 | 75 | medium |
| **Meter** | Plumb, Yardstick | 2 modes | 20 | 38 | medium |
| **12 tools** | 23 plugins | | 358 | 628 | |

2. **All 628 presets carry over** [counted]. 626 need only new ids and units, two need a small rearrangement that gives the same sound ("Backing voices, further off" in section 4, "Wide shimmer" in section 7). One preset sounds slightly different on purpose: "Only the edges" plays its Listen signal in phase (section 12). Two pairs of names collide inside one tool. "Mono check" is now the same preset twice, so 627 remain.
3. **No control changes its meaning with the mode.** A control is shared only if it asks the same question, in the same unit, with a start value that suits all its modes. Everything else belongs to one mode. This costs dead knobs on Push page 1 in some modes (table in 1.2). The remedy is one Rack per mode, not renamed parameters.
4. **Three plugins without a home:** Ride becomes the mode **Leveler** in Compressor, Sieve the mode **Spectral** in Gate, Berth the mode **Spectral** in Ducker. All three fit by their controls. Berth and Sieve bring 21 to 171 ms of delay into tools that otherwise have none or 1 ms.
5. **EQ and Utility are not mode tools.** Resonance taming is a section of EQ that can be switched on, and level, width and low end are sections of Utility that work together. A musician wants them at the same time.
6. **Drive keeps one delay for all modes** (158 samples today, 3.3 ms), so browsing its 119 presets never makes the host restart it. *Quality: Live* is the way out for playing.
7. **Guitar FX fits** in 56 controls with gate, compressor, drive pedal, amp, cabinet, modulation, delay, reverb and tuner. It adds no delay beyond the amp's 79 samples (1.6 ms). The processor is its problem: 11 to 16 % of a core [estimate] against our limit of 15 %. Your own cabinet recordings need file access, which the core does not have.

---

## 1. Rules that all my tools follow

These touch the core, so the architect has to decide them once for the whole suite.

### 1.1 What may be shared between modes

Three cases, and only two of them are used:

| Case | Rule | Where |
|---|---|---|
| **Shared** | Same id, same question, same unit, same direction for the ear, one start value that suits every mode | Drive, Tone, Output, Mix, Level match, Quality in Drive; Threshold, Range, Attack, Release in Gate; Amount, Attack, Threshold in Ducker |
| **One mode** | The id belongs to one or two modes. In the others the window hides it, and the host reads "not in Tape" | Everything else |
| **Meaning changes with the mode** | **Not used** | |

Why not the third case, although it would fill Push page 1 in every mode:

- **Recorded automation.** A lane drawn for *Wow* would turn *Bias* after a change of mode. With separate controls it moves something silent.
- **Names.** Our wrapper can only pass on a new title. Range and number of steps stay as they were [read, `clap-wrapper` 0.18, `param_rescan`]. Part 5 also found a report that Live ignores new titles while a Set loads.
- **Going back.** With separate ids each mode keeps its own settings, so you can compare Saturation and Tape by turning one knob. With shared slots the second mode starts wherever the first one left the knob.
- **Agents, presets and movement** address controls by id. One id with four meanings would have to be explained everywhere.

What this costs: 45 controls in Drive where slots would need about 26.

**The one borderline case** is *Amount* in Ducker: 100 % is silence in one mode and 24 dB in the other. I share it because both ask "how far down" and louder ducking is always to the right. The value text says the dB.

**One id for one role in the whole suite.** The old plugins disagree: `lookahead` and `look_ahead`, `match` and `level_match`, `low` and `low_limit`. The tables below already use one spelling. De-Esser's old `mode` ("Turn down") becomes `turn_down`, because `mode` must mean the same thing everywhere.

### 1.2 Push page 1 and the eight big knobs

A host reads one fixed order. Push shows it in pages of eight [read, `01_platform.md` §6]. So page 1 is the same in all modes. I give it to the first mode and to the shared controls, and every other mode gets a page of its own, right behind.

| Tool | Mode | Live knobs on page 1 | Silent there | Its own page |
|---|---|---:|---|---:|
| Drive | Saturation | 8 of 8 | none | page 1 |
| Drive | Tape | 6 of 8 | Character, Bias | 2 |
| Drive | Lo-fi | 6 of 8 | Character, Bias | 3, 5 |
| Drive | Clipper | 6 of 8 | Character, Bias | 4 |
| Compressor | Single band | 8 of 8 | none | 4 |
| Compressor | Multiband | 3 of 8 | Threshold, Ratio, Attack, Release, Character | 2, 5 |
| Compressor | Leveler | 3 of 8 | Threshold, Ratio, Attack, Release, Character | 3 |
| Ducker | Whole sound | 8 of 8 | none | 2 |
| Ducker | Spectral | 5 of 8 | Length, Shape, Rate | 3 |
| Gate | Whole sound | 8 of 8 | none | 3 |
| Gate | Spectral | 7 of 8 | Hold | 2 |
| Meter | Loudness | 6 of 8 | Capture, Reference | 2 |
| Meter | Reference | 7 of 8 | Target | 3 |

Three things make up for it:

1. **One Rack per mode**, as Part 5 proposes. Its eight macros are the "eight big knobs" listed under each tool. This is what a Push player should load. A Rack with our plugins inside has never been opened in a real Live.
2. **The window** shows the big knobs of the chosen mode. Needed in `ct-ui`: a list of eight ids per mode. Today `layout()` takes the first eight visible controls.
3. **CLAP hosts** get pages per mode through remote controls. Today the pages follow the plain order [read, `main_thread.rs`].

### 1.3 Changing the mode

- **By hand:** shared knobs stay, the mode's own knobs come back as they were. The engines crossfade in 15 to 30 ms. Ember, Keepsake and Shear already have such a fade inside, for their own lists.
- **By automation:** harmless only where all modes report the same delay (Drive at High or Best, Meter). In Compressor, Ducker and Gate the host is asked to restart when the delay changes, 0.33 s after the knob stands still [read, `audio.rs`, `watch_latency`]. What Live does to the sound at that moment is **not tested**. The window should say it next to Mode.
- **By movement (LFO, steps, touch):** never, in any tool. `latency_for` sees the knob but not the movers, so the reported delay would be wrong. The core needs a mark for such controls. *Tame* in EQ, *Resolution* and *Quality* need it too.
- **Only the chosen engine runs.** The others are prepared but idle. The load of a tool is the load of its mode.
- **Tail.** The core asks for the tail once, when the plugin starts, and one number holds for all settings [read, `audio.rs`]. Drive would then report Lo-fi's 6 s in every mode and rest 6 s later than needed. The tail should follow the mode.
- **Sidechain.** The input belongs to the plugin, not to the mode [read, `def.sidechain`]. Compressor, Gate, Ducker and Meter show it in modes that ignore it. The window has to say so.

### 1.4 Lists need free places without ugly names

`Range::Choice` stores position divided by entries minus one, so one more entry later moves every recorded value [read, `param.rs`]. I need a choice with a fixed number of places that is larger than its list, "4 entries, room for 8". Places without an entry act like the last real entry, and the window does not show them. A small change in `ct-core`, but it must exist **before** the first tool is merged. Below, "final" means that I am sure that the list will not grow.

Three movement routes point at a list (Reel *Speed*, Pump *Rate* twice). All three lists are final, so their depths stay.

### 1.5 How presets move

A script rewrites the old `presets.json` and the built-in presets:

1. Set Mode, and Level match where it is new.
2. Translate ids and units with one table. It exists as a draft for all 23 plugins: `(temporary folder)/etd/spec.py`, `MAP`. The scratch folder is temporary.
3. **Write out every value whose old start value differs from the new one.** That is so for 20 controls (appendix A). If this step is forgotten, presets change their sound silently.
4. Correct the depth of 30 of the 241 movement routes, because their knob now has a longer travel (appendix B). The factor is exact for straight and for logarithmic ranges. No route points at a curved range that changed.

**How to read the control tables.** Pages are Push pages of eight. "Works in" names the modes, "all" means every mode. The last column says where the control comes from: "ember 32/33+5r" means that 32 of Ember's 33 presets move it and 5 movement routes point at it. "new" exists in no old plugin.

**The proof before the old crates go:** play each of the 628 presets through the old plugin and the new tool, line up the delay, subtract. The rest must stay below -100 dB. The old crates remain as test material until this passes. Another team is changing `ct-dsp` right now, so both sides of the test have to be built from the same state.

---

## 2. Drive

**Modes:** Saturation (Ember), Tape (Reel), Lo-fi (Keepsake), Clipper (Shear).

The first mode is not called "Drive", because "Openata Drive, mode Drive, knob Drive" helps nobody. Saturation covers its six characters from Smooth to Fold.

**Eight big knobs**

- **Saturation:** Mode · Drive · Character · Tone · Bias · Dynamics · Output · Mix
- **Tape:** Mode · Drive · Tape · Speed · Wow · Flutter · Output · Mix
- **Lo-fi:** Mode · Drive · Noise · Wobble · Bits · Space · Age · Output
- **Clipper:** Mode · Drive · Ceiling · Knee · Low guard · Level match · Output · Mix

**All controls**

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Mode (`mode`) | Saturation / Tape / Lo-fi / Clipper (room for 8) | Saturation | all | new |
| 2 | Drive (`drive`) | -12 to 36 dB | 8 dB | all | ember 32/33+5r; reel 29/31+4r; keepsake 27/29; shear 25/26+4r |
| 3 | Character (`character`) | Smooth / Tube / Iron / Diode / Fuzz / Fold (room for 12) | Tube | Saturation | ember 25/33 |
| 4 | Tone (`tone`) | -100 to 100 % | 0 % | all | ember 25/33+5r; keepsake 12/29+3r |
| 5 | Bias (`bias`) | 0 to 100 % | 20 % | Saturation | ember 27/33+3r |
| 6 | Dynamics (`dynamics`) | -100 to 100 % | 0 % | all | ember 20/33 |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | all | ember 4/33; reel 3/31; keepsake level 12/29; shear 8/26+4r |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | ember 5/33+1r; reel 2/31; keepsake 0/29; shear 4/26+1r |
| | **Page 2: Tape** | | | | |
| 9 | Tape (`tape`) | Studio / Vintage / Modern / Cassette (room for 8) | Studio | Tape | reel 23/31 |
| 10 | Speed (`speed`) | 30 ips / 15 ips / 7.5 ips / 3.75 ips / 1.875 ips (final) | 15 ips | Tape | reel 22/31+1r |
| 11 | Tape bias (`tape_bias`) | -100 to 100 % | 0 % | Tape | reel bias 19/31+3r |
| 12 | Wow (`wow`) | 0 to 80 ct, curved | 3 ct | Tape | reel 29/31+1r |
| 13 | Flutter (`flutter`) | 0 to 60 ct, curved | 2 ct | Tape | reel 26/31+1r |
| 14 | Hiss (`hiss`) | -90 to -30 dB | -80 dB | Tape | reel 30/31+1r |
| 15 | Head bump (`bump`) | 0 to 200 % | 100 % | Tape | reel 21/31 |
| 16 | Age (`age`) | 0 to 100 % | 0 % | Tape, Lo-fi | reel 8/31+2r; keepsake 27/29+3r |
| | **Page 3: Lo-fi** | | | | |
| 17 | Noise (`noise`) | 0 to 100 % | 25 % | Lo-fi | keepsake 28/29+2r |
| 18 | Wobble (`wobble`) | 0 to 100 % | 30 % | Lo-fi | keepsake 27/29+1r |
| 19 | Bits (`bits`) | 0 to 100 % | 20 % | Lo-fi | keepsake 28/29+3r |
| 20 | Space (`space`) | 0 to 100 % | 20 % | Lo-fi | keepsake 28/29+2r |
| 21 | Noise type (`noise_kind`) | Vinyl / Tape / Hum / Rain / Radio (room for 12) | Vinyl | Lo-fi | keepsake 13/29 |
| 22 | Wobble type (`wobble_kind`) | Warp / Drift / Flutter / Slip (room for 8) | Warp | Lo-fi | keepsake 10/29 |
| 23 | Preamp (`drive_kind`) | Warm / Crunch / Torn (room for 8) | Warm | Lo-fi | keepsake 9/29 |
| 24 | Space type (`space_kind`) | Room / Hall / Spring (room for 8) | Room | Lo-fi | keepsake 11/29 |
| | **Page 4: Clipper** | | | | |
| 25 | Ceiling (`ceiling`) | -24 to 0 dB | -1 dB | Clipper | shear 21/26+1r |
| 26 | Knee (`knee`) | 0 to 12 dB, curved | 1.5 dB | Clipper | shear 25/26 |
| 27 | Low guard (`low_guard`) | 0 to 100 % | 35 % | Clipper | shear 24/26 |
| 28 | Guard below (`guard_below`) | 60 to 400 Hz | 140 Hz | Clipper | shear 3/26 |
| 29 | Strict ceiling (`strict`) | off / on | off | Clipper | shear 4/26 |
| 30 | Listen (`listen`) | Output / Shaved off (final) | Output | Clipper | shear 1/26 |
| 31 | Level match (`level_match`) | Follow / Fixed / Off (final) | Follow | all | ember match 1/33; shear match 2/26 |
| 32 | Quality (`quality`) | Live / High / Best (final) | High | all | shear 6/26 |
| | **Page 5: Lo-fi detail** | | | | |
| 33 | Noise follow (`noise_follow`) | -100 to 100 % | -100 % | Lo-fi | keepsake follow 4/29 |
| 34 | Wobble rate (`wobble_rate`) | 0.2 to 6 Hz | 0.8 Hz | Lo-fi | keepsake 9/29 |
| 35 | Spread (`spread`) | 0 to 100 % | 25 % | Lo-fi | keepsake 6/29 |
| 36 | Bits or rate (`bits_style`) | -100 to 100 % | 0 % | Lo-fi | keepsake 7/29 |
| 37 | Smooth (`smooth`) | off / on | on | Lo-fi | keepsake 4/29 |
| 38 | Space length (`space_length`) | 0.2 to 6 s | 1 s | Lo-fi | keepsake seconds 14/29 |
| 39 | Drop-outs (`dropouts`) | 0 to 100 % | 40 % | Lo-fi | keepsake 16/29 |
| 40 | Focus (`focus`) | -100 to 100 % | 0 % | Saturation | ember 12/33+1r |
| | **Page 6: Detail** | | | | |
| 41 | Clean below (`clean_below`) | 20 Hz to 1 kHz | 20 Hz | all | ember 12/33+1r |
| 42 | Clean above (`clean_above`) | 1 to 20 kHz | 20 kHz | all | ember 11/33 |
| 43 | Azimuth (`azimuth`) | 0 to 0.3 ms | 0.008 ms | Tape | reel 6/31 |
| 44 | Wow rate (`wow_rate`) | 0.3 to 4 Hz | 0.7 Hz | Tape | reel 8/31 |
| 45 | Flutter rate (`flutter_rate`) | 5 to 30 Hz | 9 Hz | Tape | reel 4/31 |

**Shared controls in detail**

| Control | Why it is the same thing everywhere | What has to be done |
|---|---|---|
| Drive | dB pushed into the stage. Lo-fi's old 0 to 100 % is 0 to 32 dB in the code (`amount × 32`), so its picture already writes dB. Tape needs the 12 dB below zero, Saturation the 36 above | Extend the loudness tables: Saturation starts at 0 dB, Tape ends at +30 dB including the hotter tapes. Lo-fi's preamp is off at 0 dB and below |
| Tone | Darker to brighter around a middle. Saturation turns 6 dB each way around 900 Hz, Lo-fi 9 dB around 800 Hz. Each mode keeps its own strength, so that presets stay as they are | Tape and Clipper get Saturation's filter. At 0 % it must pass the signal untouched, or Clipper loses its exactness below the knee |
| Dynamics, Clean below, Clean above | Ember works these out by comparing input and result, so they can stand around any engine | New for three modes. Neutral at the start, so no preset changes. In Tape the clean part does not wobble along, which can be heard around the border. In Clipper, *Strict ceiling* must come after Dynamics |
| Age | How worn the medium is | Nothing. Both are 0 to 100 % |
| Level match | Keeps loudness equal. *Follow* measures, *Fixed* uses the table, *Off* lets Drive get louder | Ember has Follow and Fixed, Reel and Keepsake only Fixed, Shear Off or "minus Drive" (which becomes its Fixed). Following has to move out of Ember into a shared part |
| Quality | Live, High, Best, as Shear has it | See below |

**What goes:** nothing. 56 old controls and the mode fit in 45. Keepsake's Mix is moved by none of its 29 presets, but it is shared anyway.

**Presets:** 119 (Ember 33, Reel 31, Keepsake 29, Shear 26). All carry over by values. Reel and Keepsake presets get "Level match: Fixed", most of Shear's get "Off".

**Differences between the modes**

| | Saturation | Tape | Lo-fi | Clipper |
|---|---|---|---|---|
| Delay today, samples [measured] | 82 | 158 | 127 | 83, Live 5 to 6 |
| Load, mean / worst block [measured] | 4.4 / 5.1 % | 9.9 / 12.7 % | 4.4 / 4.7 % | 1.9 / 2.3 % |
| Load while movers turn knobs [measured] | 4.5 % | **20.9 %** | 4.6 % | 1.9 % |
| Tail | 0.2 s | 0.3 s | 6 s | 0.05 s |

- **Delay.** High and Best: every mode is padded to the longest, 158 samples at 48 kHz. Changing mode or preset then never restarts anything, and Mode may be automated. `Clipper::pad_to` in Shear already does this for its qualities. Live: each mode is as fast as it can be, about 5 samples for Saturation and Clipper, 53 for Lo-fi and 84 for Tape [estimate: their delay today minus the 79 samples of the linear oversampler]. Changing mode in Live quality may therefore restart the plugin. One of the 119 presets uses Live, "Finger drumming".
- **Price of the padding:** Saturation and Clipper get 1.6 ms later than today.
- **Best** doubles the oversampling only in Clipper. For Tape it would cost about twice the load. Elsewhere the value should read "High", not pretend.
- **Tape's motion** makes the sound arrive later than reported when Wow is deep, as today (`lag_ms` says how much).
- **Sidechain:** none. **Stereo:** all four treat left and right alike.

**Picture:** the old four, one per mode. Saturation: the curve with the sound running on it, and bars for the harmonics. Tape: two seconds of tape riding sharp and flat, with the response at this speed. Lo-fi: its present picture. Clipper: a close-up of the last clipped moment.

**Effort: large.** Riskiest point: Saturation and Lo-fi in Live quality. The fast oversampler bends the phase near the top, and both modes mix with the dry sound, so Mix below 100 % may comb in the highs. Shear avoids this by sending only the clipped part through the filter. If it cannot be solved, Live stays a choice for Clipper alone. Second: Tape with movers is above our 15 % limit today and must be fixed on the way.

---

## 3. Guitar FX

A tool to plug a guitar or a bass into. One fixed chain, no modes:

**Tuner → Gate → Compressor → Drive pedal → Amp → Cabinet and microphone → Modulation → Delay → Reverb → Output**

Modulation can also stand before the amp, where a phaser belongs for many players. No other reordering: a free order cannot be automated safely (see Part 5 on Guitar Rig) and does not fit into 63 controls.

**What a player on Push reaches first**

- **(chain):** Amp · Gain · Pedal drive · Modulation · Delay · Reverb · Output · Mix

- **Page 1** is the whole rig: which amp, how hot, how much of each pedal. Each amount at 0 is off. All eight work in every sound.
- **Page 2** is the amp's front panel, in the order of a real one.
- **Page 3** is the pedalboard: one switch per pedal that keeps its settings, Tuner first.

**All controls**

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Amp (`amp`) | Clean / Crunch / Lead / Bass (room for 12) | Crunch | Amp | backline 19/29 |
| 2 | Gain (`gain`) | 0 to 10 | 5 | Amp | backline 26/29+3r |
| 3 | Pedal drive (`pedal_drive`) | 0 to 36 dB | 0 dB | Drive pedal | new |
| 4 | Modulation (`modulation`) | 0 to 100 % | 0 % | Modulation | new |
| 5 | Delay (`delay`) | 0 to 100 % | 0 % | Delay | new |
| 6 | Reverb (`reverb`) | 0 to 100 % | 0 % | Reverb | new |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | all | backline 11/29+1r |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | backline 7/29 |
| | **Page 2: Amp** | | | | |
| 9 | Bass (`bass`) | 0 to 10 | 5 | Amp | backline 21/29+1r |
| 10 | Middle (`middle`) | 0 to 10 | 5.5 | Amp | backline 28/29 |
| 11 | Treble (`treble`) | 0 to 10 | 5.5 | Amp | backline 28/29+3r |
| 12 | Presence (`presence`) | 0 to 10 | 4 | Amp | backline 17/29+5r |
| 13 | Master (`master`) | 0 to 10 | 5 | Amp | backline 15/29 |
| 14 | Sag (`sag`) | 0 to 100 % | 35 % | Amp | backline 18/29 |
| 15 | Tight (`tight`) | 20 to 500 Hz | 60 Hz | Amp | backline 13/29 |
| 16 | Cabinet (`cabinet`) | 1x12 open / 2x12 open / 4x12 closed / 8x10 bass / Pocket / None (room for 16) | 2x12 open | Cabinet | backline 22/29 |
| | **Page 3: Switches** | | | | |
| 17 | Tuner (`tuner`) | off / on | off | Tuner | new |
| 18 | Compressor on (`comp_on`) | off / on | on | Compressor | new |
| 19 | Drive on (`drive_on`) | off / on | on | Drive pedal | new |
| 20 | Modulation on (`mod_on`) | off / on | on | Modulation | new |
| 21 | Delay on (`delay_on`) | off / on | on | Delay | new |
| 22 | Reverb on (`reverb_on`) | off / on | on | Reverb | new |
| 23 | Amp on (`amp_on`) | off / on | on | Amp | new |
| 24 | Gate (`gate`) | -90 to -30 dB | -90 dB | Gate | backline 2/29 |
| | **Page 4: Front pedals** | | | | |
| 25 | Compress (`compress`) | 0 to 100 % | 0 % | Compressor | new |
| 26 | Comp attack (`comp_attack`) | 0.5 to 60 ms | 8 ms | Compressor | new |
| 27 | Comp blend (`comp_blend`) | 0 to 100 % | 100 % | Compressor | new |
| 28 | Pedal (`pedal`) | Boost / Overdrive / Distortion / Fuzz (room for 12) | Overdrive | Drive pedal | new |
| 29 | Pedal tone (`pedal_tone`) | -100 to 100 % | 0 % | Drive pedal | new |
| 30 | Pedal level (`pedal_level`) | -18 to 18 dB | 0 dB | Drive pedal | new |
| 31 | Gate release (`gate_release`) | 20 ms to 1 s | 90 ms | Gate | new |
| 32 | Input (`input`) | -12 to 24 dB | 0 dB | all | new |
| | **Page 5: Modulation** | | | | |
| 33 | Mod type (`mod_type`) | Chorus / Ensemble / Flanger / Phaser / Tremolo (room for 12) | Chorus | Modulation | new |
| 34 | Mod rate (`mod_rate`) | 0.05 to 12 Hz | 0.8 Hz | Modulation | new |
| 35 | Mod beat (`mod_beat`) | Free, then the 21 note lengths (final) | Free | Modulation | new |
| 36 | Mod depth (`mod_depth`) | 0 to 100 % | 50 % | Modulation | new |
| 37 | Mod feedback (`mod_feedback`) | 0 to 100 % | 20 % | Modulation | new |
| 38 | Mod place (`mod_place`) | After amp / Before amp (final) | After amp | Modulation | new |
| 39 | Mod width (`mod_width`) | 0 to 100 % | 100 % | Modulation | new |
| 40 | Mic position (`mic`) | 0 to 100 % | 35 % | Cabinet | backline 18/29+2r |
| | **Page 6: Delay** | | | | |
| 41 | Delay time (`delay_time`) | 21 note lengths, 1/64 to 8 bars (final) | 1/8D | Delay | new |
| 42 | Delay ms (`delay_free`) | 30 ms to 1.5 s, curved | 350 ms | Delay | new |
| 43 | Delay sync (`delay_sync`) | off / on | on | Delay | new |
| 44 | Repeats (`repeats`) | 0 to 100 % | 35 % | Delay | new |
| 45 | Delay type (`delay_kind`) | Clean / Tape / Analog / Digital (room for 8) | Tape | Delay | new |
| 46 | Delay tone (`delay_tone`) | -100 to 100 % | -20 % | Delay | new |
| 47 | Ping-pong (`ping_pong`) | 0 to 100 % | 0 % | Delay | new |
| 48 | Duck (`duck`) | 0 to 24 dB | 0 dB | Delay, Reverb | new |
| | **Page 7: Reverb and cabinet** | | | | |
| 49 | Reverb type (`reverb_kind`) | Room / Hall / Plate / Spring (room for 8) | Room | Reverb | new |
| 50 | Reverb length (`reverb_decay`) | 0.2 to 10 s, curved | 1.6 s | Reverb | new |
| 51 | Reverb damp (`reverb_damp`) | 0 to 100 % | 45 % | Reverb | new |
| 52 | Pre-delay (`pre_delay`) | 0 to 150 ms, curved | 10 ms | Reverb | new |
| 53 | Room (`room`) | 0 to 100 % | 10 % | Cabinet | backline 25/29+1r |
| 54 | Cabinet low cut (`cab_low_cut`) | 20 to 500 Hz | 20 Hz | Cabinet | new |
| 55 | Cabinet high cut (`cab_high_cut`) | 1.5 to 20 kHz | 20 kHz | Cabinet | new |
| 56 | Tuner A (`tuner_ref`) | 430 to 450 Hz | 440 Hz | Tuner | new |

**Which engine feeds what**

| Part | From | Remark |
|---|---|---|
| Gate | Already in Backline (`ct_dsp::dynamics::Gate`) | Opens in 0.5 ms, holds 60 ms. Its fixed 90 ms release becomes a knob. No look ahead, so no delay |
| Compressor | `ct_dsp::dynamics::Compressor` | One knob, Compress: lowers the threshold and makes up the level. Not Squeeze, whose colour stage has an oversampler of its own (4x) |
| Drive pedal | The curves of Ember (`core.rs`): Smooth, Tube, Diode, Fuzz | Boost, Overdrive, Distortion, Fuzz. The curves exist. The cuts in front of them that make a pedal (tight lows, a hump in the middle) are new and have to be heard |
| Amp, cabinet, microphone, room | Backline, complete | 4 amps, 5 cabinets and None |
| Modulation | Sway (Chorus, Ensemble, Flanger), Spiral (Phaser), Tide (Tremolo) | Sway's flanger waits 5 ms to pass through zero. The one here must not, or the guitar gets 5 ms late |
| Delay | Orchard's echo and its colours | Without reverse, pattern and tape slide |
| Reverb | Room and Hall from the reverb in Backline, Plate from `ct-dsp`, Spring from Keepsake (`space.rs`) | Not Clearing: 8.3 % of a core alone |
| Tuner | `ct_dsp::pitch::Yin` | Mutes the output while on. With the lowest string of a five-string bass in range it needs 72 ms of sound before the first reading and then renews it every 9 ms [worked out from `Yin::prepare` with 28 Hz as lowest note]. Run it on a signal reduced to 12 kHz, or its transform of 8,192 points lands in one block |

**Not in the first version, places kept:** a rotary speaker (Whirl adds 108 samples of delay and 4.2 % load; use Openata Modulation after it), wah and octave fuzz (no engine; HYPERPLAN notes "no evidence yet"), more amps.

**Delay:** 79 samples, 1.6 ms at 48 kHz. That is the amp's oversampler. The pedal has to run **inside** the same oversampler, not in one of its own. Two in a row would give about 160 samples. All parts after the amp add nothing.

**Load at 64 samples**

| Part | Share of a core | Basis |
|---|---:|---|
| Backline as it is, two different sides | 8.3 %, worst block 9.4 % | [measured] |
| Gate | below 0.2 % | [measured] for all of Latch |
| Compressor | about 0.5 % | [estimate] |
| Pedal inside the amp's oversampler | 1 to 1.5 % | [estimate]; Ember alone is 4.4 %, with its own oversampler at 8x |
| Modulation | 0.6 to 1.1 % | [measured] for all of Spiral, Tide, Sway |
| Delay | up to 2.9 % | [measured] for all of Orchard |
| Reverb, beyond the room that already runs | 1 to 1.5 % | [estimate] |
| **Everything on, two different sides** | **about 15 to 16 %** | over the limit of 15 % for the worst block |
| **Everything on, one guitar** | **about 11 to 12 %** | [estimate] both sides are equal, so Backline computes the amp once |

Backline waits 4 s until it trusts that both sides are equal (`SAME_S`), and at a restart it assumes so. A guitar on a mono input fulfils this from the first sample. A part whose amount is 0 or whose switch is off must not run at all.

**Presets:** all 29 of Backline carry over by values, bit for bit if silent pedals are really skipped. The tool needs its own guitar presets on top, made by somebody who listens.

**Your own cabinet recordings.** Everything for the sound exists: `Convolver` in Places adds no delay, and a cabinet of 0.2 s is far shorter than its rooms. Missing in the core:

1. A way to choose a file, and to read and resample it, outside the audio thread. The core "stores parameters only and loads no files" (DECISIONS.md).
2. A place in the saved state. The planned data block (HYPERPLAN §5, row 7) is enough: 0.2 s in mono at 24 bit is 29 kB, about 38 kB as text.
3. A rule for a preset whose recording is missing. Proposal: say so in the window and use 2x12 open.

The Cabinet list has room for 16, so this can be added after the release without breaking a Set. Until then: Cabinet at None and a loader behind it, as Backline's NOTES say. Captured amplifiers stay out, as decided.

**Picture:** the signal line In → Preamp → Power amp → Speaker from Backline, now with the pedals drawn as stations on the same line, the active ones lit. A click opens the station's knobs. Tuner on: the whole field becomes the tuner, with the note in large type and a needle in cents.

**Clashes:** the tail grows from 0.6 s to the length of delay and reverb. The tool overlaps with Drive, Modulation, Delay and Reverb. That is intended, because a guitarist opens one thing. But then `bucket.rs` (Sway), `chain.rs` (Spiral), `echo.rs` and `colour.rs` (Orchard), `space.rs` (Keepsake) and `core.rs` (Ember) must move into a **shared library first**, or we keep every one of them twice.

**Effort: large.** Riskiest point: the tone stack does little once the amp is driven. Treble moves 2 to 3 dB instead of 19 (KNOWN_FAULTS.md). A guitarist notices that in the first minute. It has to be repaired before pedals are added. Second: the load.

---

## 4. EQ

**Built from:** Contour (all of it) and Balm as a section named **Resonances**.

**Not a mode.** Taming harsh spots and shaping tone are done together on one voice. Two modes would mean two copies of EQ in a row. *Tame* switches the section on.

**Order inside:** EQ first, then the taming, so that it also catches what the EQ has raised.

**Eight big knobs, one set per tab of the window**

- **Bands:** Low freq · Low gain · Low mid freq · Low mid gain · High mid freq · High mid gain · High freq · High gain
- **Resonances:** Tame · Depth · Sharpness · Selectivity · Recovery · Focus · Focus width · Output

**All controls**

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Bands** | | | | |
| 1 | Low freq (`low_freq`) | 20 Hz to 20 kHz | 100 Hz | Bands | contour 30/39+2r |
| 2 | Low gain (`low_gain`) | -18 to 18 dB | 0 dB | Bands | contour 12/39 |
| 3 | Low mid freq (`lowmid_freq`) | 20 Hz to 20 kHz | 350 Hz | Bands | contour 27/39+2r |
| 4 | Low mid gain (`lowmid_gain`) | -18 to 18 dB | 0 dB | Bands | contour 21/39+3r |
| 5 | High mid freq (`highmid_freq`) | 20 Hz to 20 kHz | 2.5 kHz | Bands | contour 25/39+4r |
| 6 | High mid gain (`highmid_gain`) | -18 to 18 dB | 0 dB | Bands | contour 20/39+2r |
| 7 | High freq (`high_freq`) | 20 Hz to 20 kHz | 8 kHz | Bands | contour 26/39+1r |
| 8 | High gain (`high_gain`) | -18 to 18 dB | 0 dB | Bands | contour 20/39+3r |
| | **Page 2: Width and dynamics** | | | | |
| 9 | Low Q (`low_q`) | 0.25 to 16 | 0.71 | Bands | contour 8/39 |
| 10 | Low mid Q (`lowmid_q`) | 0.25 to 16 | 1 | Bands | contour 20/39 |
| 11 | High mid Q (`highmid_q`) | 0.25 to 16 | 1 | Bands | contour 23/39 |
| 12 | High Q (`high_q`) | 0.25 to 16 | 0.71 | Bands | contour 2/39 |
| 13 | Low dyn (`low_dyn`) | -18 to 18 dB | 0 dB | Bands | contour 3/39 |
| 14 | Low mid dyn (`lowmid_dyn`) | -18 to 18 dB | 0 dB | Bands | contour 4/39 |
| 15 | High mid dyn (`highmid_dyn`) | -18 to 18 dB | 0 dB | Bands | contour 7/39 |
| 16 | High dyn (`high_dyn`) | -18 to 18 dB | 0 dB | Bands | contour 1/39 |
| | **Page 3: Resonances** | | | | |
| 17 | Tame (`tame`) | off / on | off | Resonances | new |
| 18 | Depth (`tame_depth`) | 0 to 24 dB | 10 dB | Resonances | balm depth 23/26+5r |
| 19 | Sharpness (`sharpness`) | 0 to 100 % | 50 % | Resonances | balm 22/26+1r |
| 20 | Selectivity (`selectivity`) | 0 to 15 dB | 3 dB | Resonances | balm 24/26+1r |
| 21 | Recovery (`recovery`) | 20 ms to 1.5 s | 140 ms | Resonances | balm 25/26 |
| 22 | Focus (`focus`) | 80 Hz to 16 kHz | 3.5 kHz | Resonances | balm 26/26+2r |
| 23 | Focus width (`focus_width`) | 1 to 10 oct | 4 oct | Resonances | balm 25/26+1r |
| 24 | Output (`output`) | -12 to 12 dB | 0 dB | both | contour 10/39+1r; balm 3/26 |
| | **Page 4: Movement and check** | | | | |
| 25 | Attack (`attack`) | 0.5 to 200 ms | 10 ms | Bands | contour 10/39 |
| 26 | Release (`release`) | 10 ms to 1.5 s | 140 ms | Bands | contour 11/39 |
| 27 | Reacts to (`key`) | Input / Sidechain (final) | Input | Bands | contour 2/39 |
| 28 | Dyn amount (`dyn_amount`) | 0 to 200 % | 100 % | Bands | contour scale 0/39 |
| 29 | Level match (`level_match`) | off / on | off | both | contour match 7/39; balm match 5/26 |
| 30 | Listen (`listen`) | Off / Low / Low mid / High mid / High / Band 5 / Band 6 / Band 7 / Band 8 / Tamed (room for 12) | Off | both | contour 0/39; balm delta 3/26 |
| 31 | Tame where (`tame_place`) | Stereo / Mid / Side (final) | Stereo | Resonances | balm place 2/26 |
| 32 | Resolution (`resolution`) | Fast / Normal / Fine (final) | Normal | Resonances | balm 12/26 |
| | **Page 5: Shape** | | | | |
| 33 | Low type (`low_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Low shelf | Bands | contour 25/39 |
| 34 | Low mid type (`lowmid_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Bell | Bands | contour 4/39 |
| 35 | High mid type (`highmid_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Bell | Bands | contour 1/39 |
| 36 | High type (`high_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | High shelf | Bands | contour 9/39 |
| 37 | Low thresh (`low_thresh`) | -60 to 0 dB | -30 dB | Bands | contour 3/39 |
| 38 | Low mid thresh (`lowmid_thresh`) | -60 to 0 dB | -30 dB | Bands | contour 3/39 |
| 39 | High mid thresh (`highmid_thresh`) | -60 to 0 dB | -30 dB | Bands | contour 7/39 |
| 40 | High thresh (`high_thresh`) | -60 to 0 dB | -30 dB | Bands | contour 1/39 |
| | **Page 6: Place and band 5** | | | | |
| 41 | Low place (`low_place`) | Stereo / Mid / Side / Left / Right (final) | Stereo | Bands | contour 2/39 |
| 42 | Low mid place (`lowmid_place`) | Stereo / Mid / Side / Left / Right (final) | Stereo | Bands | contour 4/39 |
| 43 | High mid place (`highmid_place`) | Stereo / Mid / Side / Left / Right (final) | Stereo | Bands | contour 0/39 |
| 44 | High place (`high_place`) | Stereo / Mid / Side / Left / Right (final) | Stereo | Bands | contour 5/39 |
| 45 | Band 5 type (`b5_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Off | Bands | contour 3/39 |
| 46 | Band 5 freq (`b5_freq`) | 20 Hz to 20 kHz | 60 Hz | Bands | contour 3/39 |
| 47 | Band 5 gain (`b5_gain`) | -18 to 18 dB | 0 dB | Bands | contour 2/39 |
| 48 | Band 5 Q (`b5_q`) | 0.25 to 16 | 1 | Bands | contour 1/39 |
| | **Page 7: Bands 6 and 7** | | | | |
| 49 | Band 6 type (`b6_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Off | Bands | contour 3/39 |
| 50 | Band 6 freq (`b6_freq`) | 20 Hz to 20 kHz | 700 Hz | Bands | contour 3/39 |
| 51 | Band 6 gain (`b6_gain`) | -18 to 18 dB | 0 dB | Bands | contour 3/39 |
| 52 | Band 6 Q (`b6_q`) | 0.25 to 16 | 1 | Bands | contour 2/39 |
| 53 | Band 7 type (`b7_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Off | Bands | contour 2/39 |
| 54 | Band 7 freq (`b7_freq`) | 20 Hz to 20 kHz | 4.5 kHz | Bands | contour 2/39 |
| 55 | Band 7 gain (`b7_gain`) | -18 to 18 dB | 0 dB | Bands | contour 1/39 |
| 56 | Band 7 Q (`b7_q`) | 0.25 to 16 | 1 | Bands | contour 1/39 |
| | **Page 8: Band 8** | | | | |
| 57 | Band 8 type (`b8_type`) | Off / Bell / Low shelf / High shelf / Low cut 12 / Low cut 24 / High cut 12 / High cut 24 / Notch / Tilt (room for 16) | Off | Bands | contour 1/39 |
| 58 | Band 8 freq (`b8_freq`) | 20 Hz to 20 kHz | 12 kHz | Bands | contour 1/39 |
| 59 | Band 8 gain (`b8_gain`) | -18 to 18 dB | 0 dB | Bands | contour 1/39 |
| 60 | Band 8 Q (`b8_q`) | 0.25 to 16 | 1 | Bands | contour 1/39 |

**What goes: 13 controls.** Contour alone has 63, so something had to.

| Gone | Presets that use it | What a musician loses |
|---|---:|---|
| Dyn and Thresh on bands 5 to 8 (8 controls) | 0 of 39 | Only four of the eight bands can react to level. No preset has more than two that do |
| Place on bands 5 to 8 (4 controls) | 1 of 39 | Mid, side, left or right only on the four main bands |
| Mix of Balm | 0 of 26 | Depth does nearly the same |

I also looked at keeping only six bands. Presets argue for it: 38 of 39 use five or fewer [counted]. But "Tuned to A" needs all eight, and eight fit.

**Presets:** 65 (Contour 39, Balm 26). The one that needs work is "Backing voices, further off": its band 6 is a dip in the middle signal at 900 Hz. Its *Low mid* band is unused, so the dip moves there. The result is the same, because still filters may change places. Balm's presets set *Tame* to on. Its *Delta* becomes the entry *Tamed* in Listen.

**Differences**

| | Bands | Resonances on |
|---|---|---|
| Delay, samples | 0 | 1,024 / 2,048 / 4,096 (21, 43, 85 ms) with Resolution at Fast / Normal / Fine |
| Load, mean / worst block [measured] | 0.1 / 0.1 % | 1.2 / 4.6 % (sum of both) |
| Sidechain | yes, for bands that react | no |

An EQ with 43 ms of delay on every track is not acceptable, so there is no padding: *Tame* on or off changes the delay and the host is asked to restart. The window must show the milliseconds next to the switch, and *Tame* must be barred from movers. *Depth* may be automated. Taking it to 0 dB is the clean way to switch taming off during a song.

**Picture:** Contour's curve with its handles. With Tame on, Balm's curtain hangs into the same spectrum from above, with its limit line. Two tabs, Bands and Resonances, decide which handles can be grabbed. The telemetry has four curves; Balm needs three and Contour draws its curve from the settings, so it fits [read].

**Effort: medium.** Riskiest point: a window with 60 controls that must not look like one. Old fault to repair: Balm cuts at most 8 to 12 dB although Depth says 24 (KNOWN_FAULTS.md).

---

## 5. Filter

**Built from:** Sluice, unchanged. One engine, no Mode. The kinds of filter are its two lists.

- **(one engine):** Cutoff · Resonance · Morph · Drive · Envelope · LFO depth · Output · Mix

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Cutoff (`cutoff`) | 30 Hz to 18 kHz | 700 Hz | all | sluice 36/39+10r |
| 2 | Resonance (`resonance`) | 0 to 100 % | 40 % | all | sluice 36/39+5r |
| 3 | Morph (`morph`) | 0 to 100 % | 30 % | all | sluice 36/39+4r |
| 4 | Drive (`drive`) | 0 to 36 dB | 6 dB | all | sluice 30/39+2r |
| 5 | Envelope (`envelope`) | -100 to 100 % | 35 % | all | sluice 38/39 |
| 6 | LFO depth (`lfo_depth`) | 0 to 100 % | 15 % | all | sluice 39/39+1r |
| 7 | Output (`output`) | -24 to 12 dB | 0 dB | all | sluice 18/39+3r |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | sluice 4/39 |
| | **Page 2: Filters and LFO** | | | | |
| 9 | Filter A (`type_a`) | Low-pass 24 / Low-pass 12 / Band-pass / High-pass 12 / High-pass 24 / Notch / Comb / Vowel (room for 16) | Low-pass 24 | all | sluice 20/39 |
| 10 | Filter B (`type_b`) | Low-pass 24 / Low-pass 12 / Band-pass / High-pass 12 / High-pass 24 / Notch / Comb / Vowel (room for 16) | Band-pass | all | sluice 15/39 |
| 11 | B offset (`offset`) | -36 to 36 st | 0 st | all | sluice 5/39 |
| 12 | Keep bass (`keep_bass`) | 0 to 100 % | 50 % | all | sluice 14/39 |
| 13 | LFO rate (`lfo_rate`) | 0.02 to 20 Hz | 0.5 Hz | all | sluice 9/39 |
| 14 | Shape (`lfo_shape`) | Sine / Triangle / Ramp up / Ramp down / Square / Steps / Wander (room for 12) | Sine | all | sluice 8/39 |
| 15 | LFO sync (`lfo_sync`) | off / on | on | all | sluice 1/39 |
| 16 | Stereo (`lfo_stereo`) | 0 to 180 deg | 0 deg | all | sluice 9/39 |
| | **Page 3: Envelope** | | | | |
| 17 | Attack (`env_attack`) | 0.5 to 300 ms | 4 ms | all | sluice 12/39 |
| 18 | Release (`env_release`) | 10 ms to 2 s | 160 ms | all | sluice 12/39 |
| 19 | Full at (`env_full`) | -40 to 0 dB | -9 dB | all | sluice 6/39 |
| 20 | To morph (`env_morph`) | -100 to 100 % | 0 % | all | sluice 0/39 |
| 21 | Follows (`env_key`) | Input / Sidechain (final) | Input | all | sluice 1/39 |
| 22 | LFO to morph (`lfo_morph`) | -100 to 100 % | 0 % | all | sluice 1/39 |

**Changed:** only the order. *Output* takes the place of *LFO rate* on page 1: 18 of 39 presets move Output, 9 move the rate.

**What goes:** nothing. *To morph* is moved by no preset. It stays, because there is room, but somebody should make a preset for it or take it out.

**Presets:** 39, all by values. **Delay** 71 samples. **Load** 7.0 / 7.4 %, above the 5 % aim for a simple effect. **Tail** 2 s. **Sidechain** yes, one preset uses it. **Picture:** as now, the response with a puck and its trail.

**Effort: small.** Riskiest point: none in the merge. Two presets are too quiet and need a new level: "Funk quack" at -34.6 LUFS and "Talking bass" at -30.9 (KNOWN_FAULTS.md). The lists must get their free places now, because later filter models would go there.

---

## 6. Compressor

**Modes:** Single band (Squeeze), Multiband (Press), Leveler (Ride).

**Why Ride belongs here:** it answers the same question, "loud and quiet parts should lie closer together", with a sidechain and look ahead like Squeeze. It is a fader, not a compressor, so the mode carries its own name. People who look for a vocal rider find it through a Rack.

- **Single band:** Mode · Threshold · Ratio · Attack · Release · Character · Output · Mix
- **Multiband:** Mode · Amount · Push up · Push down · Time · High tame · Output · Mix
- **Leveler:** Mode · Target · Amount · Fader range · Speed · Breaths · Leave alone below · Output

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Mode (`mode`) | Single band / Multiband / Leveler (room for 8) | Single band | all | new |
| 2 | Threshold (`threshold`) | -60 to 0 dB | -20 dB | Single band | squeeze 25/26+3r |
| 3 | Ratio (`ratio`) | 1:1 to 20:1, curved | 3:1 | Single band | squeeze 23/26+1r |
| 4 | Attack (`attack`) | 0.05 to 150 ms | 10 ms | Single band | squeeze 25/26 |
| 5 | Release (`release`) | 10 ms to 2 s | 120 ms | Single band | squeeze 25/26 |
| 6 | Character (`character`) | 0 to 100 % | 0 % | Single band | squeeze 18/26+2r |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | all | squeeze 5/26; press 8/26; ride 5/26+4r |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | squeeze 3/26+1r; press 1/26 |
| | **Page 2: Multiband** | | | | |
| 9 | Amount (`amount`) | 0 to 100 % | 60 % | Multiband, Leveler | press depth 23/26+2r; ride 22/26+1r |
| 10 | Push up (`up`) | 0 to 100 % | 75 % | Multiband | press 24/26 |
| 11 | Push down (`down`) | 0 to 100 % | 75 % | Multiband | press 24/26 |
| 12 | Time (`time`) | 10 to 1000 % | 100 % | Multiband | press 22/26 |
| 13 | High tame (`high_tame`) | 0 to 100 % | 35 % | Multiband | press 24/26 |
| 14 | Leave alone below (`floor`) | -90 to -20 dB | -60 dB | Multiband, Leveler | press noise_guard 8/26; ride gate 8/26 |
| 15 | Solo (`solo`) | All / Low / Mid / High (final) | All | Multiband | press listen 0/26 |
| 16 | Level match (`level_match`) | off / on | on | Single band, Multiband | squeeze 4/26; press 3/26 |
| | **Page 3: Leveler** | | | | |
| 17 | Target (`target`) | -40 to -8 dB | -20 dB | Leveler | ride 16/26+2r |
| 18 | Fader range (`fader_range`) | 0 to 24 dB, curved | 8 dB | Leveler | ride range 24/26 |
| 19 | Speed (`speed`) | 1 to 100 dB/s | 14 dB/s | Leveler | ride 25/26 |
| 20 | Breaths (`breaths`) | 0 to 100 % | 35 % | Leveler | ride 23/26 |
| 21 | Follow mix (`follow`) | 0 to 100 % | 0 % | Leveler | ride 2/26 |
| 22 | Listens over (`listens_over`) | 80 ms to 2 s | 350 ms | Leveler | ride window 16/26 |
| 23 | Leveler look ahead (`leveler_look_ahead`) | 0 to 100 ms | 0 ms | Leveler | ride lookahead 9/26 |
| 24 | Moves (`moves`) | Both ways / Only up / Only down (final) | Both ways | Leveler | ride 6/26 |
| | **Page 4: Single band detail** | | | | |
| 25 | Knee (`knee`) | 0 to 24 dB | 6 dB | Single band | squeeze 14/26 |
| 26 | Range (`range`) | 1 to 40 dB | 40 dB | Single band | squeeze 3/26 |
| 27 | Key low cut (`key_low_cut`) | 20 to 500 Hz | 60 Hz | Single band | squeeze low_cut 20/26 |
| 28 | Listens to (`key`) | Input / Sidechain (final) | Input | Single band | squeeze 1/26 |
| 29 | Measures (`detector`) | Peaks / Average (final) | Peaks | Single band | squeeze 5/26 |
| 30 | Stereo link (`link`) | 0 to 100 % | 100 % | Single band | squeeze 1/26 |
| 31 | Look ahead (`look_ahead`) | 0 to 10 ms | 0 ms | Single band | squeeze lookahead 10/26 |
| 32 | Auto release (`auto_release`) | off / on | off | Single band | squeeze 2/26 |
| | **Page 5: Multiband bands** | | | | |
| 33 | Low split (`low_split`) | 40 to 500 Hz | 120 Hz | Multiband | press 10/26 |
| 34 | High split (`high_split`) | 1 to 10 kHz | 2.8 kHz | Multiband | press 12/26 |
| 35 | Low level (`low_level`) | -12 to 12 dB | 0 dB | Multiband | press 6/26+2r |
| 36 | Mid level (`mid_level`) | -12 to 12 dB | 0 dB | Multiband | press 2/26+2r |
| 37 | High level (`high_level`) | -12 to 12 dB | 0 dB | Multiband | press 8/26+4r |
| 38 | Low ceiling (`low_ceiling`) | -60 to 0 dB | -28 dB | Multiband | press 3/26 |
| 39 | Mid ceiling (`mid_ceiling`) | -60 to 0 dB | -30 dB | Multiband | press 6/26 |
| 40 | High ceiling (`high_ceiling`) | -60 to 0 dB | -38 dB | Multiband | press 7/26 |
| | **Page 6: Multiband floors** | | | | |
| 41 | Low floor (`low_floor`) | -70 to 0 dB | -38 dB | Multiband | press 5/26 |
| 42 | Mid floor (`mid_floor`) | -70 to 0 dB | -40 dB | Multiband | press 6/26 |
| 43 | High floor (`high_floor`) | -70 to 0 dB | -50 dB | Multiband | press 8/26 |
| 44 | Colour (`colour`) | 0 to 200 % | 100 % | Single band | squeeze 9/26+2r |
| 45 | Listen (`listen`) | Result / Removed / Detector (final) | Result | Single band | squeeze 1/26 |

**Shared and not shared**

- **Amount** (Press *Depth*, Ride *Amount*): how much of the worked-out change is applied, 0 to 100 % in both.
- **Leave alone below** (Press *Noise guard*, Ride *Gate*): what is quieter is not raised. One range, -90 to -20 dB.
- **Level match** in Single band and Multiband.
- **Range** of Squeeze (1 to 40 dB, "no limit" at the start) and of Ride (0 to 24 dB, 8 at the start) means the same, but one start value does not suit both: a rider that may move 40 dB is broken. So there are two: *Range* and *Fader range*. The same goes for the two *Look ahead* controls, 10 ms against 100 ms.
- **Threshold, Ceiling, Target** look alike and are not. Threshold is where work begins, Target is where the level should end up.

**What goes:** nothing, 50 controls and the mode become 45.

**Presets:** 78 (Squeeze 26, Press 26, Ride 26), all by values.

| | Single band | Multiband | Leveler |
|---|---|---|---|
| Delay, samples | 5 + look ahead (up to 480) | 0 | look ahead (up to 4,800) |
| Load, mean [measured] | 2.3 % | 1.1 % | 0.7 % |
| Sidechain | key | none | Follow mix |
| Tail | 0.1 s | 0.2 s | 0.2 s |

Multiband and Leveler get 5 samples of padding. Then all modes agree while look ahead is 0, which is so in 17 of Ride's 26 presets and 16 of Squeeze's 26. The Mix of Multiband blends with its own split signal, not with the raw input. That stays.

**Picture:** as now, one per mode: level history running into the curve; three columns with plates for ceiling and floor; the path of the fader with bars to the target.

**Effort: medium.** Riskiest point: Level match in Squeeze and Press starts again at every knob movement and fights with movers (KNOWN_FAULTS.md). Merging is the moment to replace both by one shared part, and that changes how presets settle in their first seconds. Room for later: HYPERPLAN §3.6 plans classic compressor laws for Squeeze. They can come as new entries in Mode (room for 8).

---

## 7. Gate

**Modes:** Whole sound (Latch), Spectral (Sieve).

**Why Sieve belongs here:** it is a gate for each frequency. Threshold, Range, Attack, Release, Listen, Output and Mix ask the same questions. 7 of the 8 knobs on page 1 work in both modes, the best case of all my tools.

- **Whole sound:** Mode · Threshold · Range · Attack · Hold · Release · Output · Mix
- **Spectral:** Mode · Threshold · Contrast · Smooth · Attack · Release · Output · Mix

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Mode (`mode`) | Whole sound / Spectral (room for 6) | Whole sound | both | new |
| 2 | Threshold (`threshold`) | -90 to 0 dB | -90 dB | both | latch 26/26+5r; sieve 26/28+5r |
| 3 | Range (`range`) | 0 to 80 dB, curved | 40 dB | both | latch 24/26; sieve 7/28 |
| 4 | Attack (`attack`) | 0.05 ms to 1 s | 0.5 ms | both | latch 25/26; sieve 20/28 |
| 5 | Hold (`hold`) | 0 ms to 1 s, curved | 25 ms | Whole sound | latch 25/26+3r |
| 6 | Release (`release`) | 5 ms to 4 s | 150 ms | both | latch 26/26+3r; sieve 24/28+1r |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | both | sieve 15/28+1r |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | both | sieve 1/28 |
| | **Page 2: Spectral** | | | | |
| 9 | Contrast (`contrast`) | 0 to 100 % | 60 % | Spectral | sieve 27/28 |
| 10 | Smooth (`smooth`) | 0 to 100 % | 25 % | Spectral | sieve 23/28 |
| 11 | Tilt (`tilt`) | 0 to 9 dB/oct | 4.5 dB/oct | Spectral | sieve 8/28 |
| 12 | Low limit (`low_limit`) | 20 Hz to 20 kHz | 20 Hz | Spectral | sieve low 8/28+2r |
| 13 | High limit (`high_limit`) | 20 Hz to 20 kHz | 20 kHz | Spectral | sieve high 0/28 |
| 14 | Keep (`keep`) | Loud / Quiet (final) | Loud | Spectral | sieve 3/28 |
| 15 | Counts from (`threshold_mode`) | Loudest / Fixed (final) | Loudest | Spectral | sieve 2/28 |
| 16 | Resolution (`resolution`) | Short / Normal / Long / Extra long (final) | Normal | Spectral | sieve 17/28 |
| | **Page 3: Decision** | | | | |
| 17 | Ratio (`ratio`) | 1.1:1 to 100:1, curved | 100:1 | Whole sound | latch 5/26 |
| 18 | Hysteresis (`hysteresis`) | 0 to 24 dB | 4 dB | Whole sound | latch 19/26 |
| 19 | Look ahead (`look_ahead`) | 0 to 10 ms | 1 ms | Whole sound | latch lookahead 9/26 |
| 20 | Key low cut (`key_low_cut`) | 20 Hz to 8 kHz | 20 Hz | Whole sound | latch 10/26 |
| 21 | Key high cut (`key_high_cut`) | 60 Hz to 20 kHz | 20 kHz | Whole sound | latch 7/26 |
| 22 | Listens to (`key`) | Input / Sidechain (final) | Input | Whole sound | latch 1/26 |
| 23 | Listen (`listen`) | Result / Removed / Key (final) | Result | both | latch 1/26 |
| 24 | Link stereo (`link`) | off / on | on | Spectral | sieve 2/28 |
| | **Page 4: Scramble** | | | | |
| 25 | Scramble (`scramble`) | 0 to 100 % | 0 % | Spectral | sieve 5/28+2r |
| 26 | Reach (`scramble_reach`) | 0.25 to 4 oct | 1 oct | Spectral | sieve 7/28+1r |
| 27 | Shuffle every (`scramble_every`) | 21 note lengths, 1/64 to 8 bars (final) | 1/8 | Spectral | sieve 5/28 |

**Shared in detail**

- **Threshold:** -90 to 0 dB. In Whole sound it is the level of the signal. In Spectral, *Counts from* says whether it is counted from the loudest frequency or fixed. At -90 dB the gate is off (Latch: at -80; no preset is there).
- **Range** 0 to 80 dB, **Attack** 0.05 ms to 1 s, **Release** 5 ms to 4 s: the wider of the two old ranges. Spectral cannot act faster than its window, so its shortest attack is 1 ms as before.
- **Output and Mix** are new for Whole sound. That also settles the missing Output knob of Latch.

**What goes:** nothing. Sieve's *High* is moved by no preset but belongs to *Low*.

**Presets:** 54 (Latch 26, Sieve 28). One needs arithmetic: Sieve applies Output **before** Mix, the rest of the suite after it. Only "Wide shimmer" has a Mix below 100 % (60 %, Output +4 dB). Mix 70.4 % and Output +2.6 dB give exactly the same sum.

| | Whole sound | Spectral |
|---|---|---|
| Delay, samples | look ahead, 48 at the start | 1,024 / 2,048 / 4,096 / 8,192 (21 to 171 ms) |
| Load, mean / worst [measured] | 0.2 / 0.2 % | 1.5 / 6.0 % |
| Sidechain | yes | no |

No padding is possible. A change of mode asks the host for a restart.

**What fits badly:** *Scramble* swaps neighbouring frequencies. It is a creative effect, 7 of Sieve's 28 presets use it, and nobody looks for it in a gate. It stays, because it only works on the gate's own spectrum, on the last page. Old fault to repair first: it builds up rumble below 100 Hz.

**Picture:** Whole sound: key level, the strip of decisions, the wave with its envelope. Spectral: two seconds of spectrogram with the present spectrum and the threshold as a handle.

**Effort: medium.** Riskiest point: that people meet 43 ms of delay in something called Gate. The window has to say it.

---

## 8. Ducker

**Modes:** Whole sound (Pump), Spectral (Berth).

- **Whole sound:** Mode · Amount · Attack · Length · Shape · Rate · Output · Mix
- **Spectral:** Mode · Amount · Precision · Attack · Release · Threshold · Output · Mix

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Mode (`mode`) | Whole sound / Spectral (room for 6) | Whole sound | both | new |
| 2 | Amount (`amount`) | 0 to 100 % | 60 % | both | pump 26/27+2r; berth depth 23/26+4r |
| 3 | Attack (`attack`) | 0.5 to 300 ms | 8 ms | both | pump drop 19/27; berth 24/26 |
| 4 | Length (`length`) | 5 to 100 % | 80 % | Whole sound | pump 26/27+2r |
| 5 | Shape (`shape`) | -100 to 100 % | 0 % | Whole sound | pump 18/27+2r |
| 6 | Rate (`rate`) | 21 note lengths, 1/64 to 8 bars (final) | 1/4 | Whole sound | pump 7/27+2r |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | both | berth 3/26 |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | both | berth 0/26 |
| | **Page 2: Trigger and curve** | | | | |
| 9 | Trigger (`trigger`) | Beat / Sidechain / Free (final) | Beat | Whole sound | pump 5/27 |
| 10 | Threshold (`threshold`) | -70 to 0 dB | -36 dB | both | pump key_level 2/27; berth 24/26 |
| 11 | Key high cut (`key_high_cut`) | 60 Hz to 18 kHz | 180 Hz | Whole sound | pump 2/27 |
| 12 | Hold (`hold`) | 0 to 90 % | 6 % | Whole sound | pump 19/27 |
| 13 | Offset (`offset`) | -100 to 100 ms | 0 ms | Whole sound | pump 0/27 |
| 14 | Free time (`free_time`) | 40 ms to 4 s | 500 ms | Whole sound | pump 2/27 |
| 15 | Highs (`highs`) | 0 to 100 % | 100 % | Whole sound | pump 2/27 |
| 16 | Split (`split`) | 40 Hz to 2 kHz | 180 Hz | Whole sound | pump 2/27 |
| | **Page 3: Spectral** | | | | |
| 17 | Precision (`precision`) | 0 to 100 % | 50 % | Spectral | berth 25/26 |
| 18 | Release (`release`) | 10 ms to 2 s | 160 ms | Spectral | berth 26/26+2r |
| 19 | Low limit (`low_limit`) | 20 Hz to 20 kHz | 20 Hz | Spectral | berth low 11/26 |
| 20 | High limit (`high_limit`) | 20 Hz to 20 kHz | 20 kHz | Spectral | berth high 8/26+1r |
| 21 | Mid/Side (`mid_side`) | -100 to 100 % | 0 % | Spectral | berth 5/26+2r |
| 22 | Counts from (`threshold_mode`) | Loudest / Fixed (final) | Loudest | Spectral | berth 1/26 |
| 23 | Resolution (`resolution`) | Fast / Normal / Fine (final) | Normal | Spectral | berth 15/26 |
| 24 | Listen (`listen`) | Result / Taken / Sidechain (final) | Result | both | berth 1/26 |

**Shared in detail**

| Control | Whole sound | Spectral | Why it is honest |
|---|---|---|---|
| Amount, 0 to 100 % | 100 % is silence | 100 % is 24 dB in the bands that are hit. Berth's *Depth* in dB is Amount × 24 | "How far down". The Spectral value should read "33 % (8 dB)" |
| Attack, 0.5 to 300 ms | Pump's *Drop* | Attack | How fast it goes down |
| Threshold, -70 to 0 dB | Pump's *Key level* | Threshold | How loud the trigger has to be. In Whole sound it works only with Trigger at Sidechain |

Pump's *Length* (share of a beat) and Berth's *Release* (ms) are different things and stay apart.

**What goes:** nothing. *Offset* is moved by no preset but is the only way to line up with a late kick. Output and Mix are new for Whole sound.

**Presets:** 53 (Pump 27, Berth 26), all by values. "Sub waits for the kick" exists in both. Proposal for the spectral one: "Sub lets the kick through".

| | Whole sound | Spectral |
|---|---|---|
| Delay, samples | 0 | 1,024 / 2,048 / 4,096 |
| Load, mean / worst [measured] | 0.5 / 0.5 % | 1.5 / 6.1 % |
| Sidechain | optional | **required**, does nothing without it |

**Picture:** Whole sound: one beat with the curve and its handles. Spectral: the shape of the sidechain, the line of the sound, ink between them. Without a sidechain the window says what to connect.

**Effort: medium.** Riskiest point: **patents.** Berth's NOTES name US 10,763,812 and US 11,469,731 on masking. It stays clear because it never compares the two signals. The merge must not add such a comparison, for example an "automatic amount". The review before release is still open. Old fault: Berth hardly ducks when a whole drum bus is the sidechain (0 dB against 12 dB with a kick alone).

---

## 9. De-Esser

**Built from:** Hush, unchanged, plus an Output knob, which it lacks.

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Amount (`amount`) | 0 to 24 dB | 8 dB | all | hush 22/25+2r |
| 2 | Threshold (`threshold`) | -36 to 0 dB | -11 dB | all | hush 23/25+1r |
| 3 | Frequency (`frequency`) | 1.5 to 16 kHz | 7 kHz | all | hush 22/25+1r |
| 4 | Width (`width`) | 0.4 to 4 oct, curved | 1.6 oct | all | hush 22/25 |
| 5 | Release (`release`) | 5 to 400 ms, curved | 35 ms | all | hush 22/25 |
| 6 | Turn down (`turn_down`) | Band / Above / All (final) | Band | all | hush mode 9/25 |
| 7 | Output (`output`) | -24 to 24 dB | 0 dB | all | new |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | hush 0/25 |
| | **Page 2: Detector** | | | | |
| 9 | Listen (`listen`) | Output / Detector / Taken off (final) | Output | all | hush 1/25 |
| 10 | Look ahead (`look_ahead`) | off / on | on | all | hush 2/25 |
| 11 | Stereo link (`link`) | 0 to 100 % | 100 % | all | hush 1/25 |
| 12 | Ignore below (`floor`) | -90 to -20 dB | -60 dB | all | hush 1/25 |

**Presets:** 25, by values. **Delay** 144 samples with look ahead (3 ms), 0 without. **Load** 0.7 / 0.8 %. **Sidechain** none. *Mix* is moved by no preset; page 1 has room for it. **Picture:** as now.

**Effort: small.** Riskiest point: none.

---

## 10. Limiter

**Built from:** Ceiling, unchanged.

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Drive (`drive`) | 0 to 24 dB | 6 dB | all | ceiling 25/26+3r |
| 2 | Ceiling (`ceiling`) | -12 to 0 dB | -1 dB | all | ceiling 15/26+2r |
| 3 | Release (`release`) | 5 ms to 1 s, curved | 80 ms | all | ceiling 25/26+1r |
| 4 | Smooth (`smooth`) | 0 to 100 % | 40 % | all | ceiling 25/26 |
| 5 | Clip share (`clip`) | 0 to 100 % | 10 % | all | ceiling 23/26 |
| 6 | Stereo link (`link`) | 0 to 100 % | 80 % | all | ceiling 18/26 |
| 7 | Target (`target`) | -24 to -5 LUFS | -14 LUFS | all | ceiling 17/26 |
| 8 | Level match (`level_match`) | off / on | off | all | ceiling match 0/26 |
| | **Page 2: Check** | | | | |
| 9 | Listen (`listen`) | Output / Taken off (final) | Output | all | ceiling 0/26 |
| 10 | Keep reading (`keep`) | off / on | off | all | ceiling 0/26 |

**Presets:** 26, by values. *Level match*, *Listen* and *Keep reading* are moved by no preset. They are tools for checking, not for sounds, and stay. No Output knob on purpose: *Ceiling* is the output. **Delay** 486 samples (10.1 ms). **Load** 3.2 / 5.0 %. **Picture:** as now.

**Effort: small.** Riskiest point: the true-peak detector in `ct-dsp` is too short (KNOWN_FAULTS.md), so a promise in dB true peak is not safe yet.

---

## 11. Transient Shaper

**Built from:** Snap, unchanged.

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Attack (`attack`) | -18 to 18 dB | 6 dB | all | snap 25/27+4r |
| 2 | Sustain (`sustain`) | -18 to 18 dB | -3 dB | all | snap 25/27+4r |
| 3 | Hit length (`length`) | 2 to 120 ms, curved | 18 ms | all | snap 21/27+1r |
| 4 | Hit tone (`tone`) | -100 to 100 % | 0 % | all | snap 9/27 |
| 5 | Band split (`split`) | 0 to 100 % | 60 % | all | snap 24/27 |
| 6 | Clip (`clip`) | -18 to 0 dB | 0 dB | all | snap 18/27 |
| 7 | Output (`output`) | -24 to 12 dB | 0 dB | all | snap 6/27 |
| 8 | Mix (`mix`) | 0 to 100 % | 100 % | all | snap 0/27 |
| | **Page 2: Detect and bands** | | | | |
| 9 | Listen (`listen`) | All / Hit / Body (final) | All | all | snap 1/27 |
| 10 | Threshold (`threshold`) | 0.5 to 12 dB | 1.5 dB | all | snap 5/27 |
| 11 | Tail time (`tail`) | 60 ms to 2 s | 400 ms | all | snap 16/27 |
| 12 | Look ahead (`look_ahead`) | off / on | on | all | snap 1/27 |
| 13 | Low below (`low_below`) | 60 to 600 Hz | 180 Hz | all | snap 0/27 |
| 14 | High above (`high_above`) | 1 to 10 kHz | 3 kHz | all | snap 0/27 |

**Presets:** 27, by values. *Mix*, *Low below* and *High above* are moved by no preset and stay, there is room. **Delay** 101 samples, 5 without look ahead. **Load** 2.3 / 2.5 %. **Picture:** as now.

**Effort: small.** Faults that come along: Clip overshoots by 3.6 to 7.7 dB on noisy snares, Threshold does not spare ghost notes, and "Loop to clicks" sets a knob that does nothing.

---

## 12. Utility

**Built from:** Keel (level), Breadth (width), Footing (low end). **No modes: three sections that work at the same time.** 31 old controls become 23.

**Order inside:** Flip → Phase → Delay → Mono below → Width, Spread, Guard → Rotate → Tighten → Sub, Harmonics → Balance → Output → Listen. Each old preset uses one section only and meets its old order [read].

- **(sections):** Width · Balance · Mono below · Tighten · Sub · Harmonics · Output · Listen

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Width (`width`) | 0 to 200 % | 100 % | Width | keel 8/23+4r; breadth 14/26+4r |
| 2 | Balance (`balance`) | 100 L to 100 R | centre | Level | keel 0/23+2r |
| 3 | Mono below (`mono_below`) | 20 to 500 Hz | 20 Hz | Low end | keel 12/23; footing 12/26 |
| 4 | Tighten (`tighten`) | 0 to 100 % | 0 % | Low end | footing 10/26+1r |
| 5 | Sub (`sub`) | 0 to 100 % | 0 % | Low end | footing 8/26+3r |
| 6 | Harmonics (`harmonics`) | 0 to 100 % | 0 % | Low end | footing 10/26+2r |
| 7 | Output (`output`) | -36 to 36 dB | 0 dB | all | keel gain 9/23+2r; breadth 11/26+1r; footing 14/26+3r |
| 8 | Listen (`listen`) | Stereo / Mono / Mid / Side / Left / Right / Low end / With kick (room for 12) | Stereo | all | keel 3/23; breadth 2/26; footing 2/26 |
| | **Page 2: Width by band** | | | | |
| 9 | Low width (`low_width`) | 0 to 200 % | 100 % | Width | breadth low 24/26 |
| 10 | Mid width (`mid_width`) | 0 to 200 % | 100 % | Width | breadth mid 7/26+2r |
| 11 | High width (`high_width`) | 0 to 200 % | 100 % | Width | breadth high 14/26+2r |
| 12 | Low below (`low_below`) | 50 to 800 Hz | 180 Hz | Width | breadth 19/26 |
| 13 | High above (`high_above`) | 1 to 12 kHz | 4 kHz | Width | breadth 8/26 |
| 14 | Spread (`spread`) | 0 to 100 % | 0 % | Width | breadth 13/26+5r |
| 15 | Guard (`guard`) | off / on | off | Width | breadth 6/26 |
| 16 | Most lost (`most_lost`) | 0.3 to 12 dB, curved | 3 dB | Width | breadth 6/26 |
| | **Page 3: Alignment** | | | | |
| 17 | Delay (`delay`) | 0 to 20 ms | 0 ms | Low end | footing 3/26+1r |
| 18 | Phase (`phase`) | 0 to 180 deg | 0 deg | Low end | footing 1/26 |
| 19 | Phase at (`phase_at`) | 30 to 150 Hz | 55 Hz | Low end | footing 0/26 |
| 20 | Flip (`flip`) | Off / Both / Left / Right (final) | Off | Level | keel invert_l 0/23; keel invert_r 1/23; footing 1/26 |
| 21 | Rotate (`rotate`) | -45 to 45 deg | 0 deg | Level | keel 2/23+2r |
| 22 | Low band (`low_band`) | 60 to 250 Hz | 120 Hz | Low end | footing 9/26 |
| 23 | Sub below (`sub_below`) | 30 to 80 Hz | 50 Hz | Low end | footing 4/26 |

**What was double**

| Now | Before | Same sound? |
|---|---|---|
| Output, ±36 dB | Keel Gain, Breadth Output, Footing Output | Yes, all stand at the end |
| Width | Keel Width, Breadth Width | Yes. With equal bands Breadth's splitter gives back the input exactly [read] |
| Mono below, 20 to 500 Hz | Keel, Footing (to 300 Hz) | Yes. The same two filters with the same formula [read] |
| Flip: Off, Both, Left, Right | Keel Flip left, Flip right, Footing Flip | Yes. Three switches become one list |
| Listen, 8 entries | three lists | One change: Breadth's *Sides* played the difference with opposite signs left and right, Keel's *Side* plays it equal on both. I keep Keel's. It affects one preset, "Only the edges" |

**What goes:** nothing else.

**Presets:** 75 (Keel 23, Breadth 26, Footing 26). "Mono check" exists in Keel and in Breadth and does the same: one of them goes.

| | Level | Width | Low end |
|---|---|---|---|
| Delay | 0 | 0 | 0 (its Delay knob is wanted, so it is not reported) |
| Load, mean [measured] | 0.1 % | 1.3 % | 1.1 % |
| Sidechain | no | no | kick, for the measurement |

**The one real danger:** people put a Utility on every track. Added up it costs 2.5 %, twenty times Keel. Utilities are never put to rest (`Engine::rest`), and Breadth and Footing measure all the time. Therefore: a section at its neutral setting is skipped, and measuring runs only while the window is open or an agent watches (`Shared::watching` exists). *Guard* needs its measurement always when it is on. Target: 0.2 % when neutral.

**Picture:** three tabs. Level: the goniometer with correlation. Width: what is lost in mono, over 12 bands. Low end: the two low waves and their sum. The pictures of Breadth and Footing together need five curves and the telemetry has four [read, `viz.rs`], so only the visible one is sent.

**Effort: medium.** Riskiest point: the idle load.

---

## 13. Meter

**Modes:** Loudness (Plumb), Reference (Yardstick).

- **Loudness:** Mode · Target · Peak limit · Time span · Slope · Channel · Band · Trim
- **Reference:** Mode · Capture · Reference · Source · Level match · Band · Channel · Averaging

| No. | Control (`id`) | Range | Start | Works in | Old control: presets that move it |
|---:|---|---|---|---|---|
| | **Page 1: Main** | | | | |
| 1 | Mode (`mode`) | Loudness / Reference (room for 6) | Loudness | both | new |
| 2 | Target (`target`) | -36 to -6 LUFS | -14 LUFS | Loudness | plumb 9/19 |
| 3 | Source (`source`) | Mix / Captured / Sidechain (room for 6) | Mix | both | yardstick listen 3/19 |
| 4 | Channel (`channel`) | Stereo / Mono / Side (final) | Stereo | both | plumb listen 6/19; yardstick 3/19 |
| 5 | Band (`band`) | Full / Low / Low mid / Mid / High mid / High / Bass / Phone (room for 12) | Full | both | plumb listen 6/19; yardstick 7/19 |
| 6 | Trim (`trim`) | -24 to 24 dB | 0 dB | both | plumb 2/19 |
| 7 | Capture (`capture`) | off / on | off | Reference | yardstick 2/19 |
| 8 | Reference (`reference`) | A / B / C (room for 8) | A | Reference | yardstick slot 2/19 |
| | **Page 2: Readings** | | | | |
| 9 | Peak limit (`peak_limit`) | -6 to 0 dB | -1 dB | Loudness | plumb 5/19 |
| 10 | Time span (`span`) | 10 s / 30 s / 1 min / 3 min / 10 min (final) | 30 s | Loudness | plumb 11/19 |
| 11 | Slope (`slope`) | 0 to 6 dB/oct | 4.5 dB/oct | Loudness | plumb 4/19 |
| 12 | Spectrum speed (`speed`) | 50 ms to 3 s | 400 ms | Loudness | plumb 4/19 |
| 13 | Measure (`measure`) | off / on | on | Loudness | plumb 0/19 |
| 14 | Fresh on play (`restart_on_play`) | off / on | on | Loudness | plumb 1/19 |
| 15 | Tolerance (`tolerance`) | 0.1 to 3 LU | 1 LU | Loudness | plumb 5/19 |
| 16 | Smoothing (`smoothing`) | 0.33 to 2 oct | 0.67 oct | Reference | yardstick 6/19 |
| | **Page 3: Reference** | | | | |
| 17 | Level match (`level_match`) | off / on | on | Reference | yardstick match 1/19 |
| 18 | Capture from (`capture_from`) | This track / Sidechain (final) | This track | Reference | yardstick 2/19 |
| 19 | Reference trim (`reference_trim`) | -12 to 12 dB | 0 dB | Reference | yardstick 0/19 |
| 20 | Averaging (`averaging`) | 1 to 30 s | 6 s | Reference | yardstick 11/19 |

**The three old Listen lists are one question asked three times.** Now: *Source* (what), *Channel* (which side), *Band* (which range). Plumb's *Bass* and *Phone* become entries of Band; its *Mono* and *Side* are the same sums as Yardstick's [read].

**What goes:** nothing. *Measure* and *Reference trim* are moved by no preset, but the first is a stop button and the second a correction by hand.

**Presets:** 38 (Plumb 19, Yardstick 19), all by values. "Apple Music" has to be renamed, for example "Streaming at -16".

| | Loudness | Reference |
|---|---|---|
| Delay | 0 | 0 |
| Load, mean / worst block of 64 [measured] | 1.5 / **20.5 %** | 0.4 / **10.4 %** |
| Worst block of 32 [measured] | **38.4 %** | **20.3 %** |
| Memory | small | up to 23 MB when three references are captured |
| Sidechain | no | yes |

- **Spikes.** Both do their analysis in one block. At 32 samples that is more than a third of the time available. It has to be spread out, merge or not.
- **What keeps running:** the loudness measurement continues in Reference mode, because a reading over a whole song must not break when somebody compares. The reference engine runs only in its mode. Captured references are kept until the plugin is removed.
- **Capture must not be stored as on.** A Set saved while capturing starts capturing again when opened and overwrites the reference (KNOWN_FAULTS.md). It has to load as off.
- The scalar slots fit: Plumb uses 0 to 26 and 40, Yardstick 0 to 20 and 30, and 64 exist. One of them has to be renumbered.

**Picture:** the old two. Both show the loudness number.

**Effort: medium.** Riskiest point: the spikes.

---

## 14. Homes for the three plugins that the agreed list does not name

| Plugin | Proposal | For it | Against it |
|---|---|---|---|
| Ride | Compressor, mode Leveler | Same question, same helpers. An own tool with 11 controls would be the smallest but one | Hidden for people who look for a rider. A Rack solves it |
| Sieve | Gate, mode Spectral | 7 shared controls besides Mode, 7 of 8 live knobs on page 1 | Delay up to 171 ms. Scramble is a creative effect |
| Berth | Ducker, mode Spectral | 6 shared controls besides Mode | Delay up to 85 ms. Patent review open |

Part 5 assumed the same three homes independently.

## 15. Names

- **Products and artists in preset names:** "808 without buzz", "808 stays clean", "Reese with teeth", "Reese under ice", "Reese with a firm middle", "Apple Music". Also "808" in the descriptions of "Kick harmonics", "Kick weight" and Pump's "Sub waits for the kick". "Broadcast R 128" names a standard and may stay.
- **Kits:** 25 of the 28 kits call plugins of my part, 91 times [counted, `ct-kits/kits.json`]. The same table translates them.
- **Light versions for Max:** Ember M, Keepsake M, Pump M and Snap M belong to my part. Ember M and Keepsake M would both be "Openata Drive Lite". Part 5 proposes to join them as one chain. I agree.

## 16. Order of building

1. Core: lists with free places, eight big knobs per mode, "not in this mode", a mark for controls that movers may not turn, the translation script, the subtraction test.
2. Filter, De-Esser, Limiter, Transient Shaper. They prove the script and the renaming at low risk.
3. Gate, Ducker, Compressor. The first real modes.
4. EQ, Utility, Meter.
5. Shared library of effect parts, then Drive.
6. Repair of Backline's tone stack, then Guitar FX. It needs the parts of Drive, Modulation and Delay.

## 17. What I did not check

- **Nothing was heard, built or measured by me.** Loads come from one table, delays from NOTES.md and that table.
- How Live behaves when a plugin asks for a restart because its delay changed.
- Whether Live shows a changed value text ("not in Tape") at once on Push.
- The delays in Live quality for Saturation, Tape and Lo-fi. They are subtraction, not measurement.
- That "bit for bit" survives the move. The filters and formulas are the same on paper; section 1.5 has the test.
- The picture code of most plugins, `footing/src/picture.rs`, and the Max devices beyond their names.
- Whether two engines in one plugin raise the memory or the loading time noticeably.
- Patents, beyond what Berth's NOTES say.

---

## Appendix A. Old start values that must be written into the presets

| Old control | Old start | New start |
|---|---:|---:|
| Ember Drive | 12 dB | Drive Drive: 8 dB |
| Reel Drive | 4 dB | Drive Drive: 8 dB |
| Keepsake Drive | 9.6 dB | Drive Drive: 8 dB |
| Keepsake Age | 30 % | Drive Age: 0 % |
| Shear Drive | 6 dB | Drive Drive: 8 dB |
| Press Depth | 50 % | Compressor Amount: 60 % |
| Press Noise guard | -70 dB | Compressor Leave alone below: -60 dB |
| Ride Amount | 80 % | Compressor Amount: 60 % |
| Ride Gate | -50 dB | Compressor Leave alone below: -60 dB |
| Pump Amount | 75 % | Ducker Amount: 60 % |
| Pump Drop | 6 ms | Ducker Attack: 8 ms |
| Pump Key level | -40 dB | Ducker Threshold: -36 dB |
| Berth Depth | 33.3 % | Ducker Amount: 60 % |
| Berth Attack | 12 ms | Ducker Attack: 8 ms |
| Berth Threshold | -32 dB | Ducker Threshold: -36 dB |
| Latch Threshold | -80 dB | Gate Threshold: -90 dB |
| Sieve Threshold | -34 dB | Gate Threshold: -90 dB |
| Sieve Attack | 10 ms | Gate Attack: 0.5 ms |
| Sieve Release | 180 ms | Gate Release: 150 ms |
| Sieve Range | 60 dB | Gate Range: 40 dB |

New Level match: "Fixed" for Reel and Keepsake, "Off" for Shear unless its Match was on.

## Appendix B. Factors for the depth of movement routes

| Old control | Routes | Factor | Why |
|---|---:|---:|---|
| Ember Drive | 5 | 0.750 | 0 dB to 36 dB becomes -12 to 36 dB |
| Reel Drive | 4 | 0.750 | -12 dB to 24 dB becomes -12 to 36 dB |
| Shear Drive | 4 | 0.500 | 0 dB to 24 dB becomes -12 to 36 dB |
| Shear Output | 4 | 0.750 | -24 dB to 12 dB becomes -24 to 24 dB |
| Latch Threshold | 5 | 0.889 | -80 dB to 0 dB becomes -90 to 0 dB |
| Latch Release | 3 | 0.957 | 5 ms to 3 s becomes 5 ms to 4 s |
| Sieve Output | 1 | 0.750 | -18 dB to 18 dB becomes -24 to 24 dB |
| Breadth Output | 1 | 0.500 | -24 dB to 12 dB becomes -36 to 36 dB |
| Footing Output | 3 | 0.500 | -24 dB to 12 dB becomes -36 to 36 dB |

Two of these routes run into the end of the knob in the old plugin ("Stop sign", "Dying battery" of Latch). They hit the upper end, 0 dB, which has not moved.

## Appendix C. Controls that no preset moves, with values or with movement

32 of 360 [counted]. Eleven of them are band controls that EQ drops (the twelfth, the place of band 6, is moved by one preset), one is Balm's Mix, which goes too. These 20 stay for the reasons given above:

Keepsake Mix, Contour Amount, Contour Listen, Contour High mid place, Sluice To morph, Press Listen, Pump Offset, Berth Mix, Sieve High, Hush Mix, Ceiling Match level, Ceiling Listen, Ceiling Keep reading, Snap Mix, Snap Low below, Snap High above, Keel Flip left, Footing Phase at, Plumb Measure, Yardstick Reference trim.
