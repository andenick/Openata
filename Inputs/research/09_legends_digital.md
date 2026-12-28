# 09 Digital legends: what they did, what we have, what to build

Written December 2026. Field: DX7 and FM, D-50, M1, PPG Wave, Prophet VS, Wavestation, CZ, Synclavier, Fairlight, K5000, VL1, JD-800, JP-8000, Virus, Nord Lead and Modular, Waldorf Microwave and Q, Kyma, home computer and console chips.

**How claims are marked.** [read] = I opened the source and read the passage. [snippet] = I saw only a search result or a summary of one. [memory] = from memory, not checked. [own check] = my own arithmetic or a small numerical test, described in section 6. [inferred] = follows from a read fact, but no source says it outright. Legends are named here so that we know what we are talking about. None of these names belongs in a plugin, a preset or a picture.

---

## 1. Conclusions

1. **We already cover more than half of this field.** FM, phase distortion, wavetables, vector, additive, waveguide winds and strings, chip pulse and noise all exist as plugins with their own waves. Eight plugins deserve an extension. The rest needs only presets, or nothing.
2. **Three things musicians love are missing completely.**
   - *A recorded-style attack that opens into a synth body* (D-50). Nothing in the suite joins a transient to a synthesised sustain.
   - *A row of different sounds handed from step to step* (Wavestation). Compass moves between four fixed corners, which is a different thing.
   - *Short recordings played like an early sampler or workstation*: bright house piano, orchestra hit, breath choir (Fairlight, M1). The suite has no acoustic piano and no hit at all.
3. **The best return on effort is the seven-saw oscillator.** `ct_dsp::osc::SuperSaw` exists and is measured, but no instrument uses it, its detune knob is linear, and the pitch-following high-pass that the original has is missing. Putting it into Vesper costs little and gives the suite its trance lead and pad.
4. **The old character comes from four small rules, not from circuits.** Coarse numbers (8, 9 or 12 bits), held samples, hard steps between stored waves, and pitch by changing the reading speed. They can live in one shared module, `ct_dsp::grain`, and mean the same thing in five plugins. For periodic waves they cost nothing at run time (section 2.4).
5. **Single-cycle waves read at variable speed alias gently.** All leftovers of a held, pitch-locked cycle fall on harmonics of the note. We can have that brilliance with no foreign tones, so the suite's -80 dB rule stays intact. For longer recordings the leftovers are not harmonic, but they move with the pitch, which is why they sound like part of the instrument.
6. **No patent I found is likely to be in force for these methods, but I could not open a patent register.** One item needs a check before use: independent lanes with separate loop points as in the 2020 wave-sequencing products. The brief for Relay avoids it.
7. **Do the extensions before the first public release.** Adding an entry to a choice parameter shifts existing Live automation of that parameter, because the host stores it as position divided by number of choices minus one [read in `Technical/crates/ct-core/src/param.rs`]. [CORRECTED 28 Dec 2026: this holds for VST3, so for Live, **even when the entry is added at the end**. CLAP hosts get the whole number. See the notes at the end of this file.] Report 08 also proposes additions to Vesper: do both sets together, and count to 64 first.

### 1.1 Ranking

Value is what a working musician would gain. Effort is for this code base, 1 to 10. Order is by gain against effort, with dependencies respected.

| # | Legend | Action | Target | Value | Effort | Why here |
|---|---|---|---|---|---|---|
| 1 | JP-8000 supersaw, Virus nine-saw oscillator | extend plugin | vesper (plus fix in ct-dsp) | 9 | 3 | Engine exists, unused |
| 2 | All | framework | "If you are looking for ..." page and data | 8 | 2 | People search by legend. Today they cannot find what we already do |
| 3 | PPG Wave, Microwave | extend plugin | loom | 7 | 3 | Position rounding and new tables, no new oscillator |
| 4 | D-50 | new plugin | Flint | 9 | 6 | Biggest hole in the suite |
| 5 | Wavestation | new plugin | Relay | 8 | 6 | Rhythm from one held chord, locked to Live's clock |
| 6 | DX7, TX81Z, console FM | extend plugin | sextet | 8 | 5 | Most famous sounds of the decade, engine is good, envelopes too simple |
| 7 | M1 piano and organ, Fairlight, Synclavier sampler | new plugin | Snapshot | 8 | 6 | House piano, hit, breath choir. Shares its bank with 4 and 5 |
| 8 | SID, AY, Game Boy, NES | extend plugin | pixel | 7 | 5 | The filter, ring and sync are what people mean by "SID" |
| 9 | same, on Push alone | Max for Live device | pixel_m | 6 | 4 | No chip sound among our seven M4L instruments |
| 10 | Prophet VS | extend plugin | compass | 5 | 2 | Grain setting and times per path point |
| 11 | CZ-101 and family | extend plugin | bend | 5 | 3 | Two shapes taking turns, free window |
| 12 | K5000, Synclavier timbre frames | extend plugin | partials | 6 | 5 | Moving drawn formant, spectra in a row |
| 13 | VL1 | extend plugin | reed | 5 | 4 | Throat, and a reed on a string |
| 14 | JD-800, Nord Lead, Waldorf Q | presets only | vesper, loom, sluice, kits | 5 | 2 | Already playable with what we have |
| 15 | Amiga Paula, SNES | presets only | keepsake, pixel | 4 | 1 | Two filters and a sample rate |
| 16 | FS1R, Nord Modular, Kyma | skip | - | - | - | See 5.13 to 5.15 |

A bank of our own recordings (`ct-bank`, value 6, effort 5) is a building block for rows 4, 5 and 7. Build it first with Flint.

---

## 2. Facts that decide the design

### 2.1 Supersaw

| Fact | Mark |
|---|---|
| Seven plain counters, one per saw, in 24-bit integers that wrap. No wavetable, no band-limiting. 88,200 Hz, from 67.7376 MHz / (16 x 3 x 16). Random start phases at every note. Detune proportional to pitch. Sum goes through a **high-pass that follows the pitch** | [read] U1, which reports a chip-level talk of December 2025 (39C3) |
| The type and slope of that high-pass are not documented publicly | [read] U1 |
| Detune table: U1 prints 0, ±128, +816/-824, +1408/-1440. A blog on the same talk prints 0, ±128, +408/-412, +704/-720 | [read] U1, [snippet] S1 |
| **The second table is the right one.** Scaled so that 720 equals Szabo's 0.110, it gives 0.0196, 0.0623/0.0630, 0.1076. Szabo measured 0.0195/0.0199, 0.0622/0.0629, 0.1075. The first table would put the inner pair at half that width | [own check] |
| At full detune the seven saws sit at -201.8, -112.4, -34.1, 0, +34.1, +104.4, +176.7 cents | [own check] from the constants already in `osc.rs` |
| The detune knob is far from linear: narrow for most of its travel, wide only near the end | [snippet] S2, S3 |
| Szabo measured the centre saw falling and the sides rising in a curve as Mix goes up; the code reading says fixed centre and sides scaled by one number | [snippet] S4, [read] U1. Ours follows Szabo and stays level, keep it |
| Virus TI: 1 to 9 saws **as a continuous knob**, a sub-oscillator for each saw, and a synced version | [snippet] S5, S6 |
| Nord Modular G2: saws are also plain and aliased, at 96 kHz audio and 24 kHz control, and oscillators start at random phase | [read] P1 |

So two of the famous "virtual analogue" machines did not suppress aliasing. They ran the plain wave fast. That is a sound choice, and we can offer it as one.

### 2.2 FM

| Fact | DX7 | Four-operator chips |
|---|---|---|
| Rate | 49,096 Hz, 96 slots = 6 operators x 16 voices [read] G1 | clock/64: 55.9 kHz at 3.58 MHz (YM2151) [read] Y1 |
| Sine | log-sine table and exponential table instead of a multiplier [read as a guess in G1, confirmed by S7 snippet] | quarter wave of 256 entries, 10-bit phase (1,024 steps) [read] Y1 |
| Level | 12-bit logarithmic, about 0.0235 dB a step [read] G1 | 10-bit logarithmic [read] Y1 |
| Pitch | 14-bit logarithmic, about 1.2 cents a step [read] G1 | table with coarse and fine detune [read] Y1 |
| Feedback | average of the last two outputs, gain in powers of two [read] G1 | same, levels 0 to 7 [read] Y1 |
| Envelope | 4 rates, 4 levels. Attack jumps at once to about 40 dB above the floor, then rises almost linearly. Decay is exponential [read] G1 | attack, two decays, sustain level, release [read] Y1 |
| Graphs | 32 [memory] | 8 [read] Y1 |
| Other waves | none | OPZ (TX81Z): 8 per operator (sine, squared sine, their half-wave and double-speed forms). OPL2: 4. OPL3: 8 [read] Y1 |
| Fixed-pitch operators | yes [memory] | OPZ yes [read] Y1 |
| Output | 12-bit converter with stepped gain: sign, 11 bits and a 2-bit exponent, then about 16 kHz low-pass [snippet] S8, S9 | YM2612: 9 bits, one channel after another, with a **gap around zero**: negative values are shifted by -3, others by +4. The later YM3438 has no gap [read] Y1 |

What the gap does [own check]: a sine at -24 dB gets a third harmonic at -23 dB and is 2.1 dB louder; at -36 dB the third harmonic is at -15 dB and the level is 6.5 dB up. Quiet tails become louder and buzz. That is the "console bass" people ask for, and it needs one line of code per channel.

### 2.3 Attack and body, wave rows

| Fact | Mark |
|---|---|
| D-50: up to four partials a note in pairs, each a synth partial (square or saw with a filter) or a stored recording, 7 ways to pair them, two chorus units, parametric EQ and reverb inside | [snippet] S10, S11, S12 |
| The synth chip of the D-50 is clocked at 32.768 MHz, which divided by 1,024 is exactly 32,000 Hz | clock [read] M1, rate [inferred] |
| JD-800: 108 waves, 44.1 kHz, 24 voices, four tones a note; mixer chip clocked at 28.224 MHz = 640 x 44,100 | [snippet] S13, clock [read] M2 |
| M1: 4 MB of recordings, 16 voices. The piano used few recordings, stretched over wide key ranges, which gives the metallic edge. Organ 2 is organ 1 with the attack cut off | [snippet] S14, S15 |
| Wavestation: up to 255 steps, each with its own wave, pitch, fine tune, level, length and crossfade. Loops forward or there and back, can follow MIDI clock | [snippet] S16, S17 |
| Wavestation patch: up to four such rows mixed by a joystick path of five points | [read] E1 |

### 2.4 Stored waves

| | PPG Wave | Microwave | Prophet VS | Fairlight | CZ |
|---|---|---|---|---|---|
| Length | 64 stored, second half mirrored in time and sign = 128 [snippet] S18, S19 | 64 waves of 128 samples [snippet] S20 | 128 [snippet] S21 | 16,384 = 128 segments of 128 [read] M3 | cosine of 2,048 steps [read] M4 |
| Bits | 8 [snippet] S18 | 8 [snippet] S20 | 12 [snippet] S21 | 8 [read] M3 | 12 [read] M4 |
| Rate | variable [snippet] S22 | fixed, about 250 kHz [snippet] S23 | variable or about 250 kHz, sources disagree [snippet] S21, S24 | variable, 10-bit pitch and octave from a 34.29 MHz clock [read] M3 | 40 kHz [read] M4 |
| Between waves | filled in when the table is built, then **jumped** [snippet] S25 | smooth or stepped, sources disagree | mixed as analogue levels [snippet] S21 | jumped, segment by segment [read] M3 | crossfade not possible, shape is bent |
| After it | analogue low-pass | Curtis low-pass | Curtis low-pass | two 2-pole low-passes that follow the octave [read] M3 | none |

Consequences I checked [own check]:

- A wave whose second half is mirrored in time and sign contains only sine-phase partials and no constant offset. Neighbouring waves therefore never fight each other in phase, and a table scan is a clean change of partial strengths. This is why those scans sound "glassy" and never hollow.
- 8-bit rounding of such a wave leaves an error 46 dB below it, fixed in pitch to the note. It is part of the timbre, not hiss.
- Holding each of 128 samples puts copies at harmonics 127 and 129, 42 dB down. At A1 (55 Hz) they lie near 7 kHz, at A2 near 14 kHz, above A3 they are out of hearing. Low notes get a sheen, high notes do not.
- All of this is periodic. Our `Wavetable` holds 1,024 partials, so it can store the held, rounded wave exactly. **No new oscillator is needed, only tables computed differently.** Jumping between waves is the existing position control rounded to 60 places, because the waves in between are straight mixtures of the key waves.

### 2.5 Phase distortion, all from the chip model M4 [read]

- 8 lines at 40 kHz. Each line has **two** waves that take turns on every other cycle, and a window over both.
- Waves: saw, square, pulse, double sine, saw-pulse, resonance, plus a second pulse nobody documented. Windows: none, saw, triangle, trapezoid, pulse, double saw. The panel offers only some combinations.
- Resonance: the inner cosine runs up to about 16 times faster and restarts with the note, under the window.
- The steep part of the bent phase is never shorter than four samples. That is the chip's own guard against aliasing.
- Pitch of one line can be pushed by the other line (up to ±7.5 semitones) or by noise (0 or +32 semitones), renewed every 8 samples.
- The stacked voices of the CZ-1 start at phases 0, 1/16, 1/8 and 3/16 of a cycle.
- Taking turns adds partials between the harmonics. With my own saw and square at 90 % bend: -18.7 dB at half the pitch, -14.4 dB at one and a half times the pitch. [own check]

### 2.6 Sound chips

| Chip | Facts | Mark |
|---|---|---|
| SID | 3 voices. 24-bit counter, 12-bit waves and pulse width. Triangle, saw, pulse, 23-bit noise. Two waves at once give roughly a bitwise AND. Ring: the triangle flips with the neighbour's top bit. Sync from the neighbour. Fall in six straight pieces (rate divided by 1, 2, 4, 8, 16, 30). Filter: 11-bit cutoff to about 11.3 kHz [CORRECTED 28 Dec 2026: was "about 12 kHz"; the table in the source ends there], Q 0.7 to about 2.6, low, band and high can be added | [read] C1 |
| SID versions | 6581: cutoff bent and different from chip to chip, distorts with level. 8580: close to straight and clean. Both waves-at-once and the filter differ | [snippet] S26, S27 |
| AY-3-8910 | 3 squares, 1 noise, 16 levels on a log curve, one envelope with 16 shapes that can repeat at audio rate and act as a saw or triangle bass | [read] C2 |
| NES | pulse of 8 steps, triangle of 32 steps at 4 bits, noise of 15 bits with a short loop of 93 or 31, 1-bit delta samples, and a mixer that is not linear: `95.88 / (8128/(p1+p2) + 100)` for the pulses | [snippet] S28 |
| Game Boy | 2 pulses, 32 samples of 4 bits, noise of 15 or 7 bits, envelope at 64 Hz, sweep at 128 Hz | [read] D1 |
| Amiga Paula | 4 channels of 8 bits, hard left and right, held samples at up to about 31.4 kHz. A500 output: 4,421 Hz at 6 dB per octave, and a switchable 3,091 Hz at 12 dB (Q 0.66) | [read] A1 |
| SNES | 8 voices, 32 kHz, a soft four-point interpolation, echo through 8 filter taps | [snippet] S29 |

### 2.7 Additive, waveguide

| Fact | Mark |
|---|---|
| K5000: 64 harmonics per source, each with its own envelope that can loop. A drawn filter of **128 bands** with a bias (it shifts along the keyboard), its own looped envelope, its own LFO, and velocity and key scaling | [read] K1 |
| Synclavier: up to 24 harmonics a timbre, frequency modulation added on top by one sine, spectra set in a row and crossfaded | [snippet] S30, S31 |
| VL1: driver (reed, lips, air jet, bow) into a pipe or string, with pressure, embouchure, tonguing, growl, throat, damping and absorption as playable controls. Two notes at once | [snippet] S32, S33 |
| VL1 used four special DSPs at 24.576 MHz (= 512 x 48 kHz) | clock [read] M5, rate [inferred] |
| Its saxophone is said to use two cylinders in place of a cone | [read] P2 |

### 2.8 What people love

| Sound | Evidence | We have |
|---|---|---|
| DX electric piano with a bell on top | on about 40 % of US number ones of 1986 by one account [snippet] S34 | Sextet, Tine |
| DX plucked bass in octaves; the TX81Z bass | "Take On Me", "Danger Zone"; "one of the most popular presets" without a citation [snippet] S34, S35 | Sextet: partly, needs two-stage decay and other waves |
| M1 organ bass and bright piano | "Show Me Love" and much of early 90s house [snippet] S36 | organ: Drawbar, Sextet; piano: **no** |
| D-50 pads and plucks with breath or chiff | factory names still copied today [snippet] S11 | **no** |
| Fairlight breath choir and orchestra hit | "Planet Rock" and most early 80s dance records [snippet] S37 | choir: Vowel, partly; hit: **no** |
| Seven-saw lead | defined trance [read] U1 | parts of it in Vesper, Loom, Mosaic |
| Wavestation rhythm pads | sold again as software in 2004 and as the Wavestate in 2020 [snippet] S16 | **no** |
| Console FM bass | the chip's flaw is the feature [snippet] S38 | **no** |

---

## 3. What our plugins already do, and what is missing

Read from the sources, NOTES and presets in December 2026. Numbers in brackets are declared parameters of 64.

| Plugin | Covers | Missing against the legend |
|---|---|---|
| sextet [31] | 6 operators, 12 own voices, averaged feedback, ratios, drawn levels, alias -88 dB | own decay per operator, second decay stage, choice of graph, fixed pitch, other operator waves, converter colour |
| bend [26] | two lines, 8 shapes, resonance, ring, detune, chorus | shapes taking turns, free window, noise on pitch, longer envelopes |
| loom [30] | 8 own tables of 12 waves, 6 warps, 1 to 7 readers, alias -111 dB | jumps, 8-bit grain, mirrored tables, envelope only for the position |
| compass [41] | four corners, 16 own waves, drawn path in time | time per point, grain, rows of waves |
| partials [40] | 96 partials, 16 drawn bars, stretch, two-bump formant, morph of two spectra | many-band moving formant, looped group envelopes, rows of spectra |
| pixel [28] | pulse, stairs, 8 short waves, noise with tuned loops, arpeggio to 60 Hz, stepped volume, bits, echo | resonant filter, ring, sync, two waves at once, envelope as a tone |
| vesper [35] | 12 voices, stacks of 2, 4 and 12, sync, 24 dB filter | many saws **per voice**, so a chord of supersaws is impossible today: a stack of four leaves three notes |
| mosaic [25] | seven saws up to 2.8 cents, 2-operator, sync | too narrow for the wide lead |
| mist [25] | grains over its own rendered sources, ready after about 0.8 s | no attacks or hits, by its own notes |
| reed, rosin, wand, vowel | breath, lip, growl, tonguing, bow, voice | throat coupled to the reed, reed on a string |
| drawbar, tine | organ, electric piano | - |
| none | - | acoustic or workstation piano, orchestra hit, attack and body, wave rows |

---

## 4. Shared parts to build once

**`ct_dsp::grain`.** One choice with the same four entries wherever it appears, group "Grain":

| Entry | Does | Expected result |
|---|---|---|
| Clean | nothing | present alias targets |
| 12 bit | 12 bits with gain steps of 6 dB (sign, 11 bits, 4 ranges) | error 68 to 74 dB below the note, following its level [own check, by formula] |
| 8 bit | 8 bits, held samples, pitch-locked | error about -46 dB, copies at partials 127 and 129 at -42.1 dB |
| Console | 9 bits per channel with a gap of 7 steps around zero | third harmonic -23 ±1 dB for a sine at -24 dB |

Report 10 proposes converter types for Keepsake (early 8 bit, twelve bit, soft twelve, six bit) and a hold with a fractional clock. Build **one** module for both lists, with the same names.

For stored waves (loom, compass, relay) apply it when the table is computed. For sextet and snapshot apply it per voice at twice the rate, then filter down.

**`ct-bank`.** Attacks, hits and multi-key recordings that the suite computes for itself: deterministic, seeded, computed on a background thread, held once per process and shared by all instances. Store 16 bits at 32 kHz, which is enough for this sound and halves the memory. Compute only what a preset asks for. Targets: attacks ready in 1 s and one multi-key recording in 0.5 s on a quiet four-core machine, 30 MB at most when everything has been used, no allocation on the audio thread, silence and not noise until ready. Mist's own sources need about 0.8 s on a busy machine, so this is realistic. Offline rendering can use the slow, good methods: 200 modes, bowed strings from Rosin, brass from Reed, noise through Vowel's tract. This is why the results will be ours and not copies.

**A page and a data file "If you are looking for ...".** One row per legend: technique in one sentence, plugin, preset names, kit, what differs from the original. The same data as JSON for the agent interface, so that "give me something like a D-50 pad" finds a preset. Real names appear here as plain description, with a line that we are not connected with the makers. No such name in plugin or preset names.

---

## 5. Briefs

### 5.1 Vesper: seven saws (extend)

- **Path.** New entry "Many saws" for Wave 1. Sum of up to nine saws (`SuperSaw`) → high-pass at the played pitch → existing mixer, filter, envelopes. One key uses one voice, so twelve notes remain.
- **Fix first in ct-dsp.** Tracked high-pass (start with second order, corner at the pitch, then judge by ear, since the original's type is unknown). Knob law of our own, `0.2x + 0.8x^8`: outermost saws near ±20 cents at half travel, ±55 at 80 %, full width only at the end. Seven to nine saws with a continuous count.
- **New parameters (5).** Saws 1.0 to 9.0; Spread; Blend; Air (off, on); Sub per saw. "Spread" joins the choices of Press to.
- **Air** uses plain counters at twice the host rate without band-limiting. Expect the strongest foreign tone of a single saw near -36 dB at 1 kHz and -56 dB at 110 Hz. Say so in the description. It is an intended exception to the alias rule.
- **Targets.** Seven offsets as in 2.1 within 0.5 cent at full spread. Level within ±1 dB over Saws and Blend. No step above 1.1 times the running level while Saws moves. Eight notes of seven saws at most 8 % of a core. Air off: alias -80 dB.
- **Picture.** Each voice in the existing Voices picture opens into a fan of as many rays as there are saws, with the true angles.
- **With it.** Six presets and one kit: lead, gated pad with Tide or Pump, wide bass without phase trouble (Spread low, Width zero), choir of saws, pluck, stab.

### 5.2 Flint (new): a struck, blown or breathed attack that opens into a synth body

- **Path per note.** *Attack*: one of 24 own recordings from `ct-bank` (breath, chiff, bottle, pick, mallet, key click, bow scrape, bell strike, spit, cymbal edge ...), 40 to 400 ms or short loop, transposed by a selectable amount from none to full. *Body*: saw, pulse with motion or a stored wave through its own 12 or 24 dB low-pass and envelope. Then *Meeting*: side by side, body rings the attack, attack rings the body with both dry, two attacks, two bodies. An optional second pair, detuned or an octave away. Then a two-phase chorus and a short bright reverb inside, because this sound was never heard without them.
- **Macros.** Attack, Body, Balance, Brightness, Swell (how slowly the body arrives), Length, Chorus, Room.
- **Press.** Default: raises the body and opens its filter, so a held chord blooms. Others: ring, vibrato, attack again (re-strikes at the pressed level). **Slide.** Default: start point inside the attack, from full strike to only its tail. Others: ring, chorus, balance.
- **Targets.** No dip deeper than 1.5 dB in 10 ms level windows where attack and body meet, at default. Pitched attacks within 2 cents. Three renderings of each attack taken in turn. Ring product alias -80 dB. First sound 0 samples after the note. Eight notes with two pairs at most 10 % of a core.
- **Picture.** A spark at the left whose shape is the true envelope of the chosen attack, and out of it a rounded flame or field that is the body's envelope. The overlap shows Balance. A line runs through it with the note.

### 5.3 Relay (new): one held chord, a row of sounds that hand over to each other

- **Path.** Row of 16 steps. Each step has Wave (32 single waves, 12 attacks and hits from the bank, noise, rest), Pitch (-24 to +24) and Length (1/32 to 1 bar, dotted and triplet). Two readers per note fade from step to step → low-pass → width → room. In time with Live from song position, or restarted by each note.
- **Parameters.** 48 for the row, 8 macros, 4 touch, and Attack, Order (loop, there and back, once, by chance with a fixed seed), Start (with the song, with the note), Level: 64 exactly. If Movement or anything else needs room, use 12 steps.
- **Macros.** Speed, Blend (0 = cut, 100 % = always between two sounds), Brightness, Reach (how many steps are used), Stagger (each further note of a chord starts one step later), Release, Width, Space.
- **Press.** Default: stay on this step while pressed, go on when released. Others: brightness, double speed, swell. **Slide.** Default: Blend. Others: brightness, jump to a step.
- **Targets.** Step start within 1 sample of the host's beat over 64 bars and after a tempo change. Power in a fade within ±1 dB for unlike waves. Cut without a click: ramp of 1 ms, no step above 1.3 times the running level. Two runs from the same song position are identical. Eight notes at most 10 %. Alias -80 dB.
- **Rights.** Use one row in which each step carries all its values, as in 1990. Do not build separate lanes with separate loop points until someone has searched the patent registers.
- **Picture.** Sixteen cards on a track, as wide as their length, each with its true wave. A baton moves along and tilts into the next card during a fade.

### 5.4 Snapshot (new): short recordings it makes of itself, played like an early sampler

- **Path.** Ten own recordings computed at load: bright piano, organ with a hard click, full orchestra hit, breath choir, bottle, string stab, brass stab, mallet, room snare, low drum. → choice of how many keys were recorded → reader (pitch by speed, or clean) → `grain` → low-pass that follows the octave, two 2-pole stages as in 2.4 → envelope → room.
- **Why Stretch matters.** The house piano is bright and odd because few recordings cover many keys [snippet] S14. So the number of recordings is a knob: 1 to 12 across the keyboard. Twelve recordings of 3 s take about 2.3 MB.
- **The piano** needs stiff-string partials, two or three strings per key slightly apart, two-stage decay and a hammer noise. Offline modal rendering is enough. **The hit** is a chord over five octaves from strings, brass, timpani and cymbal, all from our own models. The famous one was cut from a commercial recording [snippet] S37, so it must not be sampled or imitated note for note.
- **Macros.** Recording, Stretch, Start, Length, Grain, Brightness, Speed (-12 to +12, changes pitch and time together), Room.
- **Press.** Default: brightness. Others: loop a short piece (stutter), vibrato, swell. **Slide.** Default: start point. Others: speed, brightness.
- **Targets.** One recording for all keys: an octave up moves the spectral centre by 1.9 to 2.1. Twelve recordings: by less than 1.5. Grain 8 bit: error 42 to 50 dB down, nothing off the harmonics above -80 dB for looped tones. At most 5 % of a core for eight notes. Chosen recording ready in 0.5 s.
- **Picture.** A contact sheet: one frame per recording, stretched frames get visibly wider. The playing frame lights up and the line runs through its true waveform.

### 5.5 Sextet (extend, 31 → 52 parameters)

- Own length for each operator (6), as a multiple of Length. Strike: a fast first fall for all modulators, with amount and time (2). This is what makes plucked bass and tines.
- Wave for each operator (6 choices of 8), computed from formulas: sine, sine times its own size, half, half squared, double speed half, double speed half squared, rectified double, quarter pulses.
- Graph (1): "From voice", the eight four-operator graphs of 2.2, and about twelve six-operator ones. These are mathematical facts. Order and names are our own.
- Fixed pitch for operators 5 and 6 (4), 1 Hz to 8 kHz. Grain (1). Quick attack law (1): start 40 dB above the floor and rise straight.
- **Targets.** Clean stays at alias -88 dB. Console grain as in section 4. Decay times within 3 %. No click when Graph changes on held notes (5 ms fade). At most 15 % for eight notes.
- **Presets.** Electric piano with bell, plucked bass in octaves, hollow square bass with half-wave operators, console bass, tubular bell, log drum, breathy flute, glass pad.
- **Later, separate.** An offline command that turns a user's own patch file into a Sextet preset. A DX7 voice has more values than 64 parameters can hold, so this needs state outside the parameters. Not in the ranking.

### 5.6 Loom (extend, +4)

Jump (0 = smooth, 100 % = hard steps through 60 places; between, short fades). Grain. An envelope amount and time for the position alone. Four new tables with mirrored halves: opening reed, bells to formants, square with moving gaps, drawn sync. **Targets.** Grain 8 bit on a sine: 127th and 129th partial at -42.1 ±0.5 dB. Nothing off the harmonics above -80 dB at rest. Position 0 to 1 in 1 s gives 60 distinct waves. Load unchanged. **Picture.** The strip of waves turns into separate slats as Jump rises.

### 5.7 Pixel (extend, 28 → 36) and pixel_m

- Filter: Cutoff 30 Hz to 12 kHz, Resonance, Type (low, band, high, low + high), Dirt (bent cutoff and level-dependent distortion, own curve). Ring and Sync with a second counter: amount and interval. Voice gains "Two at once" (bitwise AND of pulse and stairs in 12-bit integers) and "Buzzer" (repeating 16-level envelope as the tone, slightly apart from the pulse, beating).
- **Targets.** Cutoff within 3 % of the setting with Dirt off. AND computed on integers at four times the rate, alias -60 dB is acceptable here and should be stated. Buzzer levels on a log curve within 0.5 dB of the chosen table. Fall option in six straight pieces.
- **pixel_m** for Push alone: pulse, stairs, noise, buzzer, one resonant filter, arpeggio from held keys, eight macros. Four voices in gen~.

### 5.8 Compass (extend, +5)

Grain. A time for each of the four path points in place of one common time. Loop from point 2 or 3. Eight more waves of 128 steps, half of them with inharmonic groups (several cycles in one loop). With Relay in the suite, do not add rows of waves here.

### 5.9 Bend (extend, +6)

Second shape (off or any of the eight) that takes turns every cycle. Window (none, saw, triangle, trapezoid, pulse, double saw) for any shape. Noise on the pitch of line two. Hold and second fall for the bend envelope. Keep the rule that the steep part never gets shorter than four samples of the base rate. **Target.** Saw and square at 90 %: partial at half pitch -18.7 ±2 dB, at three halves -14.4 ±2 dB. Alias unchanged.

### 5.10 Partials (extend, 40 → about 62)

Sixteen handles for a formant filter drawn over pitch, read at 128 semitone places. Shift, envelope to shift, loop on or off, wander. A third and fourth spectrum so that Morph can travel through a row in time. **Target.** Drawn formant within 1 dB at the handles. Moving it by an octave in 50 ms without steps above 1.2 times the running level. Load at most 15 %. **Picture.** The drawn line glides over the bars and dims what it covers. Parameter room is tight, so decide first whether the 16 bars can share handles with the filter through a layer switch.

### 5.11 Reed (extend, +4)

Throat: one or two resonances of the player's mouth **inside** the loop, so that the note bends towards them and breaks when they fight. Tube: pipe, cone, string. A reed or lips on a string is a sound that exists nowhere and was the point of the VL1. **Targets.** In tune within 5 cents with Throat at 50 %. With a string, a held note stays between -30 and -6 dBFS over the full breath range. **Press.** Stays Blow. Slide gains Throat.

### 5.12 Presets only

- **JD-800, Nord Lead, Virus, Waldorf Q.** Vesper with "Many saws" and Sync, Loom through Sluice for a comb and vowel filter, Rudiment for synthetic percussion. Two kits: a gated trance kit and a glassy 90s kit.
- **Paula and SNES.** Keepsake: 8 bits at 16.7 kHz with a 4.4 kHz low-pass at 6 dB, and a 32 kHz soft one with a short dark echo from Orchard.
- **JP-8000 feedback oscillator.** Two knobs, harmonics and amount, meant for guitar feedback [snippet] S39. Hollow, Thicket and Zither come close enough. No work.

### 5.13 FS1R: skip for now

Eight tuned and eight noise operators shaped as formants, played by stored formant tracks, 88 graphs [snippet] S40. Vowel already sings. It would take a speech track editor to be worth it. Revisit after Partials has its moving formant.

### 5.14 Nord Modular: skip

About 200 modules, 96 kHz audio, 24 kHz control [read] P1. Live has Max for Live for this. One idea is worth taking: one hand moving many settings at once. Movement and Live's rack macros do that.

### 5.15 Kyma: skip

A language with 4 to 28 processors for sound design [snippet] S41. Its best-loved results, spectral morphing and grain clouds, are the field of Graft, Mist and Places.

---

## 6. What I tested myself

Small NumPy script, one process, no repository code run. Nothing was judged by ear.

| Test | Result |
|---|---|
| Plain saw at 88.2 kHz, strongest tone off the harmonics up to 20 kHz, relative to the fundamental | -55.8 dB at 110 Hz, -44.2 at 441, -36.2 at 1,047, -29.5 at 2,094 |
| Same at 48 kHz | -48.0, -35.4, -28.4, -22.6 dB |
| Strongest foreign tone **below** the note at 88.2 kHz, without and with a second-order high-pass at the pitch | 1,047 Hz: -38.3 and -41.7 dB. 110 Hz: -58.7 and -64.5 dB |
| Two published detune tables against Szabo's ratios | 408/704 table agrees within 0.0004, 816/1408 does not |
| Mirrored half wave: phases of partials 1 to 8, constant part | all ±90 degrees, none |
| 8-bit rounding of a random mirrored wave | -46.1 dB |
| Held 128-sample sine, partials 127, 129, 255, 257 | -42.1, -42.2, -48.1, -48.2 dB |
| Nine-bit output with gap of -3/+4 on a sine at 0, -12, -24, -36 dB | third harmonic -44.7, -33.3, -22.9, -15.1 dB; level +0.15, +0.6, +2.1, +6.5 dB |
| Saw and square taking turns at bend 0, 50, 90 % | half-pitch partial: none, -23.7, -18.7 dB |

The high-pass gains only 2 to 6 dB on foreign tones below the note. Its larger effect is that it thins the bottom, which may be why a chord of these saws sits well in a mix. That last point is a guess.

---

## 7. Rights

| Subject | What I found | Advice |
|---|---|---|
| Basic FM, US 4,018,121 | expired 1995 [snippet] S42 | free |
| Feedback FM, US 4,249,447, published 1981 | register page shows it as not active [snippet] S43 | free; more than 40 years old |
| Phase distortion, US 4,658,691 and 4,479,411 | filed from 1981 on; one page says the former ended in 2005 [snippet] S44 | free by age |
| Synclavier partial timbre, US 4,554,855, 1985 | [snippet] S30 | free by age |
| Waveguide, US 4,984,276, January 1991, licensed to Yamaha in 1989 | [read] P2 | free by age (at the latest 17 years after issue [memory]) |
| Supersaw, 1997 | no patent found [snippet] S45 | any from that time would have ended by about 2018 |
| Nine-saw oscillator, 2005 | nothing found | could at most be ending about now |
| Vector and wave rows, 1986 and 1990 | none found; one article argues they cannot be patented [snippet] S46 | free by age |
| Separate lanes per value, 2020 | searched, not found, **not proved absent** | leave out until checked |
| Formant FM, 1998 | not searched beyond one query | not built |
| Names | "Super Saw", "HyperSaw", "Transwave", "Wave Sequencing", product names. A search on 28 December 2026 showed makers using these words but no register entry, so their status is open [snippet] | use only as description in the docs, never as a name. Rules in report 15, section 9 |
| Sound content | factory presets, ROM recordings, wave ROMs, chip instrument tables (for example the 15 preset instruments of the YM2413), panel art | not copied, not needed |

US patents run 20 years from filing [memory]. A person should look up the lanes and the names in a register before any release text claims freedom.

**Code studied.** Only files with a permissive licence, and nothing copied: music-synthesizer-for-android (Apache-2.0), ymfm (BSD-3), floooh/chips (zlib), pt2-clone (BSD-3), pandocs (CC0), Edisyn (Apache-2.0), ubersaw (MIT), KSynthLib (MIT), and single MAME files whose own header says BSD-3-Clause. MAME as a whole is GPL, so check the header of every file before opening more. If code or tables are taken over later, credit them in NOTICE.md. I left aside: MAME's NES (GPL), SNES (LGPL) and mb87126 (GPL) files, WvTable-logue (GPL-3) and a DX7 ROM disassembly without a licence. For these I saw the header or licence only. The MT-32 emulator munt is LGPL and was not opened.

---

## 8. Native integration and order

- **Time.** Relay and the new path times read song position, so a loop in Live always sounds the same. Test: render a clip twice and compare.
- **Push.** Row values of Relay come after the macros, in banks of eight: steps 1 to 8 Wave, 9 to 16 Wave, then Pitch, then Length. That puts one lane on the eight encoders at a time.
- **MPE.** Every brief says what pressure and slide do per note. Flint's bloom and Relay's hold are the two gestures to show in a demo.
- **Shared with other reports.** The small chorus of report 08 serves Flint. Separate outputs from report 10 would help Relay, not more.
- **Same words everywhere.** Grain, Spread, Blend, Air, Brightness, Space keep one meaning across the suite. Add them to the parameter naming section of the plugin guide.
- **Order.** 1) SuperSaw fix and Vesper, Loom, the "looking for" page. 2) `grain`, then Sextet and Compass. 3) `ct-bank` with Flint. 4) Relay, then Snapshot, on the same bank. 5) Pixel, pixel_m, Bend, Partials, Reed.

---

## 9. Sources

**Read**

- G1 music-synthesizer-for-android, wiki pages Dx7Hardware and Dx7Envelope: https://github.com/google/music-synthesizer-for-android
- Y1 ymfm, Yamaha FM cores: https://github.com/aaronsgiles/ymfm
- U1 ubersaw, docs/algorithm.md: https://github.com/house-of-houses/ubersaw (MIT, commit 89c557a)
- M1 https://github.com/mamedev/mame/blob/master/src/mame/roland/roland_d50.cpp
- M2 https://github.com/mamedev/mame/blob/master/src/mame/roland/roland_jd800.cpp
- M3 cmi01a.cpp and cmi.cpp, in https://github.com/mamedev/mame
- M4 https://github.com/mamedev/mame/blob/master/src/devices/sound/upd933.cpp and cz1.cpp
- M5 https://github.com/mamedev/mame/blob/master/src/mame/yamaha/ymvl1.cpp
- C1, C2 m6581.h and ay38910.h: https://github.com/floooh/chips
- D1 Pan Docs, audio details: https://github.com/gbdev/pandocs
- A1 pt2_paula.c: https://github.com/8bitbubsy/pt2-clone
- E1 Edisyn, notes for Wavestation, CZ, K5, D-110: https://github.com/eclab/edisyn
- K1 KSynthLib, K5000 classes: https://github.com/coniferprod/KSynthLib
- P1 Rogozinsky, Chesnokov, Cherny, "pch2csd", SMC 2017: https://arxiv.org/abs/1707.01653
- P2 Tablas de Paula et al., "Four Decades of Digital Waveguides", draft 2026: https://arxiv.org/abs/2604.12878

**Search results only**

- S1 https://atosynth.blogspot.com/2026/02/the-super-saw-code.html
- S2 https://www.perfectcircuit.com/signal/super-saw-history and https://producelikeapro.com/blog/supersaw-synth-explained/
- S3, S4 A. Szabo, "How to Emulate the Super Saw", 2010: https://www.adamszabo.com/internet/adam_szabo_how_to_emulate_the_super_saw.pdf
- S5 http://www.kkspielwiese.access-music.de/virusti/specs
- S6 https://www.soundonsound.com/reviews/access-virus-ti and https://media.sweetwater.com/store/media/access_virustisnow_reference.pdf
- S7 https://www.righto.com/2021/11/reverse-engineering-yamaha-dx7.html
- S8 http://www.righto.com/2022/02/yamaha-dx7-chip-reverse-engineering.html
- S9 https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1300626-yamaha-dx7-upgrades-amp-mk1-12-bit-converters.html
- S10 https://en.wikipedia.org/wiki/Linear_arithmetic_synthesis
- S11 https://en.wikipedia.org/wiki/Roland_D-50
- S12 https://www.vintagedigital.com.au/roland-d-50/
- S13 https://support.roland.com/hc/en-us/articles/201938439-JD-800-Technical-Specifications
- S14 https://www.guitarcenter.com/riffs/gear-tips/keyboards--midi/korg-m1-sounds-history
- S15 https://www.soundonsound.com/reviews/korg-m1-retrozone
- S16 https://en.wikipedia.org/wiki/Korg_Wavestation
- S17 https://www.soundonsound.com/techniques/synth-school-part-8
- S18 https://jacajack.github.io/music/2019/12/10/PPG-EPROM.html, https://wp.hermannseib.com/?p=308&lang=en and http://till-kopper.de/ppg-wave2_3_V8-3.html (one search, which did not say which page each sentence came from)
- S19 https://en.wikipedia.org/wiki/PPG_Wave
- S20 Music Technology, January 1990: https://www.muzines.co.uk/articles/waldorf-electronics-microwave/285
- S21 https://en.wikipedia.org/wiki/Prophet_VS and https://www.linkedin.com/pulse/story-prophet-vs-chris-meyer
- S22 https://electricdruid.net/wavetable-oscillators/
- S23 https://synthanatomy.com/2026/01/waldorf-protein-the-iconic-microwave-1-oscillators-in-a-compact-wavetable-synthesizer.html
- S24 https://gearspace.com/threads/aliasing-is-it-really-that-bad.820924/
- S25 https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/1273412-ppg-wave-doest-interpolate-between-single-cycles.html
- S26 https://en.wikipedia.org/wiki/MOS_Technology_6581
- S27 https://en.wikipedia.org/wiki/ReSID
- S28 https://www.nesdev.org/wiki/APU_Mixer and https://www.nesdev.org/wiki/APU_Noise
- S29 https://github.com/emu198x/sony-s-dsp and https://docs.rs/s-apu/latest/s_apu/
- S30 https://www.perfectcircuit.com/signal/synclavier-history
- S31 https://www.muzines.co.uk/articles/inside-the-synclavier/5607 and http://www.synclav.com/nedfaq.html
- S32 https://www.soundonsound.com/reviews/yamaha-vl1
- S33 https://www.patchmanmusic.com/VLProgrammingGuide.html
- S34 https://reverbmachine.com/blog/exploring-the-yamaha-dx7-pt2/ and https://futurecityrecords.com/yamaha-dx7/
- S35 https://en.wikipedia.org/wiki/Yamaha_TX81Z
- S36 https://sonicstate.com/news/2024/07/22/korg-m1-famous-songs-sounds/ and https://en.wikipedia.org/wiki/Show_Me_Love_(Robin_S._song)
- S37 R. Fink, "The Story of ORCH5": http://static1.squarespace.com/static/50e79ec7e4b07dba60068e4d/t/51570887e4b05239ba84f3c3/1364658311420/Fink.pdf
- S38 https://en.wikipedia.org/wiki/Yamaha_YM2612 and https://kassersynths.com/ym2612-vs-ym3438-ladder-effect/
- S39 https://www.soundonsound.com/reviews/roland-jp8000
- S40 https://www.soundonsound.com/reviews/yamaha-fs1r
- S41 https://archive.symbolicsound.com/press-AES98.html
- S42 https://ccrma.stanford.edu/~aj/archives/tech/FM.html and https://priceonomics.com/the-father-of-the-digital-synthesizer/
- S43 https://patents.google.com/patent/US4249447A/en
- S44 https://commons.wikimedia.org/wiki/File:Casio.CZ101.resonance.png and https://en.wikipedia.org/wiki/Phase_distortion_synthesis
- S45 https://www.kvraudio.com/forum/viewtopic.php?t=258924&start=120
- S46 https://midi.org/the-origins-of-wave-sequencing

---

## 10. What I could not find out

- **The network refused www.righto.com**, and this environment only allows package registries, GitHub and a few services. So service manuals, patents, magazine scans and nearly all websites were seen only as search summaries. I did not use another route to blocked pages.
- D-50: sample rate and bit depth of the recordings from any document, and the exact seven pairings. 32 kHz is a deduction from a clock.
- JP-8000: type and slope of the high-pass, and the exact knob curve. Ours will be tuned by ear.
- Prophet VS and Microwave: true reading rates, and whether the Microwave jumps or fades between waves. Sources disagree.
- PPG clock, Wavestation sample rate, Nord Lead 1 and 2 internals, Waldorf Q internals, Virus sample rate.
- VL1: how throat and growl are coupled in Yamaha's model.
- SID 6581: a permissive, measured model of the distorting filter. The best-known ones are GPL. Our "Dirt" has to be our own curve.
- Whether Korg holds a patent on independent lanes, and whether any of the names in section 7 are registered marks.
- How any of this sounds. All judgements of value are mine, from the evidence in 2.8.

---

## 11. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | Seven-saw spread and mix curves | ubersaw (MIT) |
| Holds, opened | YM2612 step at zero | ymfm (BSD-3) |
| Holds, opened | CZ rate of 40 kHz; Fairlight, D-50 and JD-800 clocks; Amiga playback | single MAME files (BSD-3), pt2-clone (BSD-3) |
| Holds, opened | DX7 rate of 49,096 Hz and its envelope steps | music-synthesizer-for-android (Apache-2.0) |
| Holds, opened | SID resonance values | floooh/chips (zlib) |
| Corrected | SID cutoff ends near 11.3 kHz, not 12 kHz | same table |
| Corrected | A new entry at the end of a choice list also moves automation in VST3 | clap-wrapper 0.18.0 |

**What to do about choice lists.** Settle every list before the first release. If a list may grow, give it spare entries now, or add a separate knob later. Report 15, section 4.1, has the rule.

**Still open:** whether Korg holds a patent on independent lanes. Another search found product pages only. Leave the lanes out of *Relay* until a person has looked in a register, or accept the risk knowingly. *Flint* and *Relay* also have name problems: see report 15, section 9.7.
