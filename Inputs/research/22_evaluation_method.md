# 22. How to judge every plugin of this suite

The five questions are: quality, consistency, usefulness of the sound, accuracy of the simulation, accuracy of the modulation. This report turns each into tests with a number, a target and a source for the target. It adds a fifteen-minute blind listening test for what numbers cannot say.

**Marks.** [read] I opened the source. [snippet] I saw a search result only. [memory] not checked. [repo] read in our code or documents. [measured] measured by me today, on our source text or on small synthetic signals. [calc] my calculation. [proposal] my own choice, with no source: tune it on the first full run.

**Not done here.** No plugin was rendered or compiled for this report. Every number about our sounds comes from our own notes and faults list.

**Checked on 28 December 2026** by a second reader. All reference numbers marked [calc] in 6.1 were computed again independently and hold, and so do the test chances in 8.3 for the assumptions they state. Changes carry `CORRECTED:`: vowels (S3), the top octave of the organ (S7), the chance level for repeated sounds (8.3), two licences (6.3).

---

## 1. Conclusions

1. **We test that plugins do not break. We hardly test, across the suite, that they sound right.** The shared battery (`ct-test`) checks broken numbers, silence, overload, load and repeatability. The plugins have 786 test functions of their own, some of which only start that battery [measured]. But only 31 of 70 plugins contain any aliasing test [measured], and nothing suite-wide covers noise floor, clicks at a knob, latency, equal sound at other sample rates or block sizes, knob travel, or modulation [repo].
2. **Never judge a sound with one general "spectral distance".** I tried the three usual ones on a test tone. The multi-resolution spectral distance rated an *inaudible* change (another start phase) at 0.39 and a doubled filter cutoff at only 0.21 [measured, section 2.2]. Published tests say the same about pitch and level [read 1]. Measure the thing itself: pitch in cents, decay in seconds, gain in dB. Use a general distance for one job only, finding near-copies.
3. **Every distance needs the sound's own spread as its ruler.** The same noise with another random start gave 2.7 dB of "difference", more than a two-semitone filter move (1.1 dB) [measured]. So render each preset twice with other random starts, and call two sounds different only when their distance is at least twice that.
4. **The most valuable missing test is knob travel.** It would have found by itself the Rosin knob that does nothing to 60 % and then jumps, the Position that hardly acts, and the Mallet that does almost nothing [repo]. Those were found by hand, one at a time.
5. **The same word often means another thing.** 90 knob names are used in three or more places; 39 of them exist in more than one kind (percent, Hz, dB, time, or a list of choices). *Attack* at the middle of the knob is 45 ms in one instrument and 500 ms in another, *Decay* 245 ms to 3 s, *Release* 90 ms to 1.5 s [measured]. This is cheap to fix before the first public release and expensive afterwards.
6. **Movement can click where the knob cannot.** Knobs glide with a time constant of 12 ms; movement, steps and pressure are drawn over one block of 32 samples (0.67 ms) [repo]. For a full jump that leaves a splash above 6 kHz of -50 dB below the sound instead of -77 dB [measured]. Mostly fine, but it needs a test and perhaps a small "soft edge" for steps.
7. **Automation may be up to 15 samples early.** The host wrapper joins parameter changes closer than 16 samples to the previous cut [repo]. That is 0.31 ms, not audible as timing, but our documents should not say "sample accurate" for automation. Notes are exact.
8. **A preset is finished only after ears.** In a published test, a number that rewards variety preferred odd extreme pitches, while listeners preferred ranges chosen by hand [read 2]. Numbers may throw a sound out. Only people may call it good.
9. **Build order:** one small analysis module, then five scans that run over all plugins (dictionary, knob travel, clicks, loudness, near-copies). Those five touch every sound we have. Then the simulation tables, plugin by plugin, starting with those where report 11 and 12 found real differences.

---

## 2. Which measures to trust

### 2.1 What people can hear

These limits decide how strict a target must be. A target far below the limit wastes work, one above it lets faults through. Most limits come from simple tones in a quiet room; in music they are larger [read 3, snippet S1].

| Quantity | Just noticeable | Source | Our target |
|---|---|---|---|
| Level | 0.25 to 0.4 dB best case (1 to 4 kHz, above 60 dB), about 1 dB elsewhere | [read 3] | 0.2 LU when comparing, 1 dB in a sound |
| Pitch | 3 to 4 cents at 2 to 4 kHz, 6 to 7 at 500 Hz, 17 at 250 Hz, 45 at 125 Hz for pure tones; about 1 cent for complex tones | [read 3] | 1 cent for tuning |
| Brightness (centre of the spectrum) | 4.5 %, which is 0.064 octave | [snippet S2] | steps of 0.06 octave count as "one audible step" |
| Resonance of a vowel | 2.1 to 2.9 % near 500 Hz, 1.1 to 1.3 % in the second | [snippet S3] | 3 % and 2 % |
| Decay time of a plucked string | changes of 25 to 40 % go unnoticed | [snippet S4] | 25 % |
| Reverberation time | 5 % in the standard; other studies 10 to 25 %; for very short rooms a fixed 0.024 s | [snippet S5] | 10 %, middle bands 5 % |
| Timing of a note | the longer of 6 ms and 2.5 % of the gap; other studies 3 to 9 % | [read 3], [snippet S1] | 1 ms |
| Tempo | 4.5 to 8.8 %; another study about 2 % | [read 3], [snippet S1] | no drift at all when synced |
| Level wobble | about 5.6 % depth (-25 dB) is just heard, best near 4 Hz | [snippet S6] | false wobble below 1 % |
| Change of wobble depth | about 10 % of the depth | [snippet S7] | 5 % |
| Roughness | about 17 % change | [snippet S7] | report only |
| Playing delay | 10 ms good if steady; 20 ms, or 10 ms varying by 3 ms, felt worse | [snippet S8] | no added delay, variation below 1 ms |

I found **no** usable limit for attack time, vibrato depth or vibrato rate. For those the targets below are proposals.

### 2.2 A small trial of the usual distances

A 220 Hz saw through a filter, 10 ms attack, 0.5 s decay, equal loudness, against a changed copy [measured; my script, 48 kHz, 80 mel bands, 20 cepstral values, six window sizes from 64 to 2048].

| Change | Can you hear it? | Mel, dB | MFCC | Multi-resolution |
|---|---|---|---|---|
| Other start phase | no | 0.45 | 2.0 | **0.39** |
| 5 ms later | no, alone | 0.62 | 1.4 | 0.22 |
| Pitch +5 cents | hardly | 0.73 | 2.5 | 0.31 |
| Pitch +50 cents | **badly out of tune** | 5.5 | 15 | 0.52 |
| Cutoff +5 % | hardly | 0.45 | 2.8 | 0.02 |
| Cutoff +2 semitones | yes | 1.06 | 6.5 | 0.04 |
| Cutoff doubled | plainly | 6.1 | 36 | **0.21** |
| Attack 10 to 60 ms | **plainly** | 1.8 | 3.7 | 0.11 |
| Decay +30 % | hardly | 2.1 | 11 | 0.14 |
| 5 Hz wobble of 10 % | yes | 0.58 | 2.4 | 0.06 |
| Mostly noise, other random start | no | **2.7** | 15 | 0.53 |

"Can you hear it" follows the limits in 2.1 where they exist and is my judgement elsewhere. Read across the rows: attack and wobble, which players notice at once, hardly show. Noise, phase and decay show too much.

### 2.3 Verdict on each measure

| Measure | Use it for | Do not use it for | Evidence |
|---|---|---|---|
| Pitch, decay, level, rate, gain in their own units | everything that has a unit | - | The best measure depends on what is being changed [read 4] |
| Mel distance in dB, quiet parts cut off 50 dB below the loudest | near-copies, reference renders | tuning, level, attack | [measured]; mel got pitch direction right in only 48 % of trials at 30 cents, that is, no better than guessing [read 1] |
| Bark or gammatone distance | same job; in one study with expert listeners the gammatone version was the only such measure that helped | same limits | [read 5] |
| MFCC (cepstral values) | timbre likeness after matching pitch and level. On 21 sets of listening ratings it stayed competitive with trained models | pitch, level, noise | [read 6] |
| Multi-resolution spectral distance | training of models; compare a code change with itself | judging likeness. It was among the weakest on those 21 sets. CORRECTED (omission): for the *pitch of plain sines* it was the best of the simple ones, right in 90.5 % of trials at 30 cents and 97.8 % at 600 [read 1]; on real sounds pitch in cents is still the better tool | [read 6], [read 1], [measured] |
| Trained embeddings (CLAP, MERT and others) | not now: large, some models have closed or noncommercial terms, and their verdict cannot be explained | - | best scores [read 6], but we would have to check each licence |
| Fréchet distance and "maximum mean discrepancy" | never for quality. They compare crowds of sounds and give no reason | a single sound | One ranked a random synthesiser nearer to real life than a famous factory bank and was called perceptually incoherent [read 2]; limited meaning [read 7] |
| Sharpness (acum) | warning of harsh presets; compare like with like | beauty | standard DIN 45692 [memory] |
| Roughness (asper) | warning of beating or buzz where the text says "smooth" | music in general: the meaning of single values is often unclear, and music uses roughness on purpose | [snippet S7] |
| Loudness, BS.1770 | matching before every comparison | sounds under 0.4 s and very low basses: check the peak as well | windows of 0.4 s are part of the method [memory] |
| Null test (subtract two renders) | same code, same machine | anything with drift, noise or another processor | report 15, section 4.1 |

### 2.4 The profile we should use

One function, `profile(sound)`, returns twelve plain numbers: loudness, peak, pitch and its spread, brightness over time, level over time, attack (10 to 90 %), decay to -20 and -60 dB, share of noise, width, share below 120 Hz, wobble rate and depth, and the mel picture. A second, `difference(a, b)`, gives each in **audible steps**, by dividing by the limit in 2.1. The report then says "2 steps brighter, 6 steps longer", which a person can check by ear.

Rules for every comparison [proposal, from 2.2]:
- match loudness within 0.2 LU, but report the level difference as its own number;
- line up the starts within 1 ms;
- render each sound with two random starts; that distance is the ruler;
- compare over 1 to 2 notes of at least 2 s, and with movement over at least one full cycle. Six seconds is too short for movement of 4 to 8 bars [repo, KNOWN_FAULTS].

---

## 3. Quality

"Today" says what exists. `ct-test` is the shared battery, `measure` the tools in `ct-dsp`.

| Test | How | Target | Where the target comes from | Today |
|---|---|---|---|---|
| **Q1 Alias map** | Instruments: 8 notes from C2 to C8 on every waveform and engine at full drive. Effects: sine at 997, 4999 and 9001 Hz, 0 dBFS, at full drive. Sum everything that is not a harmonic below 20 kHz, A-weighted, against the harmonics | Plain oscillators -80 dB. Drive, FM and folding -60 dB at normal drive, -48 dB at the extreme. Report the worst note in the notes table | -80: report 04. A-weighted noise to mask is the measure proposed after listening tests [snippet S9]; its thresholds I could not get. Rest [proposal]; Reel measures -48 at 24 dB drive [repo] | `alias_floor_db` exists; 31 of 70 plugins use it, each with its own notes and limits |
| **Q2 Noise and rest** | Silence in for 5 s; sound in, then silence; last 1 s after the tail | Clean plugins: -100 dBFS A-weighted. Colour with hiss: as the knob says, and a true "off". Instruments 10 s after the last release: below -90 dBFS | 16-bit audio has a floor near -98 dBFS [calc]. Rest [proposal] | Reset silence is checked (0.001, which is only -60 dBFS). Slowtime leaves -26 to -6 dB [repo] |
| **Q3 Click scan** | Steady sound (sine 220 Hz and a saw chord). Jump each knob, switch and choice through 0, 25, 50, 75, 100 %. Click score = loudest 1 ms above 6 kHz, relative to the peak of the sound, minus the same score without a jump | Below -60 dB for knobs, -45 dB for choices of engine. Listed exceptions only | Calibrated in 3.1. A 1 ms burst 60 dB under a loud sound is near the edge of hearing [calc, judgement] | nothing. "Smoothed" is assumed. Orbit jumps reached +33 dBFS [repo] |
| **Q4 Note edges** | Start, release, repeat after 5, 20 and 100 ms, take over a voice, all at the worst phase; attack and release at zero | Release and voice change below -60 dB. Start: an attack line of at least 1 ms unless the text says "click" | Table 3.1: 1 ms gives -55, 2 ms -62 dB [measured] | nothing |
| **Q5 True peak** | 8 times oversampled peak of every preset with the hard phrase and the pressed chord | One note at velocity 0.8: -18 to -9 dBFS. Preset +4, pressed +6 at most. Limiter: ceiling +0.05 dB | our guide and battery [repo]; report 04. Meters by standard may err by 0.3 dB [snippet S10], and 4 times oversampling reads up to 0.47 dB low at 20 kHz (report 04) | sample peak only, in the battery; `ct-analysis` has true peak |
| **Q6 Constant offset** | Mean over 3 s, every preset, and any 0.45 s block | Preset below -60 dBFS; random settings as today, 20 dB under the sound | [proposal]; Loom, Mist and Hollow had it [repo] | limit 0.1, 20 dB under the sound |
| **Q7 Latency** | Click and noise through a neutral setting; cross-correlate; compare with the reported number, at three sample rates and after each choice that changes it. Then set Mix to 50 % on neutral | Exact to the sample. Mix at 50 % flat within 0.1 dB from 20 Hz to 18 kHz: a wrong delay shows as a comb | The host shifts by whole samples, latency is stated in samples and may change only at a restart [read 8] | latency is printed, never compared |
| **Q8 Sample rates** | Every default and five presets at 44.1, 48, 96, 192 kHz | Loudness 0.3 LU, brightness 0.06 octave (below 16 kHz), pitch 1 cent, decay 5 % | each is at or below one audible step (2.1) | only checked for broken numbers |
| **Q9 Block sizes** | Notes on multiples of 512 samples; blocks 32, 64, 512 against 100, 441 and 1 | 32, 64, 512: difference below -120 dBFS. Others: below -60 dB, or equal profile for random sounds | Our 32-sample grid starts with each host block [repo], so odd sizes move it; exact equality (report 04) is not possible there | random sizes, only for broken numbers |
| **Q10 Safety and load** | 60 random rounds, bad input, reset, no memory requests, load | as today. Add: at most +6 dBFS after 1 s for 95 % of random rounds | battery [repo]; addition [proposal] | **covered** |

### 3.1 What a click measures

Loudest millisecond above 6 kHz, against the peak of the sound, worst of 16 phases, sine of 220 Hz [measured]. Sines of 55 and 1000 Hz give nearly the same:

| Change | Sudden | One block of 32 samples | Our 12 ms glide | Straight 5 ms |
|---|---|---|---|---|
| 0.5 dB | -46 | -75 | -102 | -95 |
| 3 dB | -32 | -61 | -88 | -80 |
| 6 dB | -27 | -56 | -83 | -76 |
| to silence | -21 | -50 | -77 | -70 |

Start of a note at the worst phase: no attack line -21 dB, 0.3 ms -41, 1 ms -55, 2 ms -62, 5 ms -70.

So -60 dB separates the good cases from the bad ones, and a gain knob without any glide fails even for half a decibel. The score must be taken on a sound that is dark itself; on noise or cymbals it says nothing.

---

## 4. Consistency

### 4.1 What the source says today [measured]

1446 parameters in 70 plugins, 695 different names, read out of the source by a script; report 15 counts 637 by another rule. 529 names occur once.

| Name | Plugins | Ranges | What the middle of the knob gives |
|---|---|---|---|
| Attack (instruments) | 19 | mixed curves: 12 bent, 7 logarithmic | 45 to 500 ms, median 120 |
| Decay (instruments) | 15 | 10 bent, 5 logarithmic | 245 ms to 3 s, median 900 ms |
| Release (instruments) | 23 | 13 bent, 10 logarithmic | 90 ms to 1.5 s, median 600 ms |
| Glide | 16 | all bent | 60 to 600 ms, median 150 |
| Level | 34 | 7 ranges (-36 to +6 in 13, -36 to +12 in 12) | -15 to 0 dB |
| Drive | 16 | 4 ranges in dB, two plugins in % | 6 to 18 dB |
| Tone | 19 | 13 in %, 6 in Hz | - |
| Spread, Sustain, Tune, Ring, Depth, Position | 5 to 15 each | two or three kinds of unit | - |
| Low cut, Press to, Mix | 6, 29, 30 | one range each | good: the model to follow |

A longer time range can be right for a drone and wrong for a drum. So the rule is not "one range". It is **one curve and one unit per word, and a short list of allowed ranges**.

### 4.2 Tests

| Test | How | Target | Where the target comes from | Today |
|---|---|---|---|---|
| **C1 Dictionary** | A file `words.yaml`: word, meaning, unit, curve, allowed ranges (for Attack: short, normal, long). A test reads all definitions. It also checks the macro order of report 15 (main handle first, then signal flow, effects 7 main time or tone and 8 Mix, instruments 7 motion and 8 Space) | Every name used in three or more plugins is in the file; no name with two units; exceptions carry a reason | [proposal]; report 15, 4.2 | names, lengths and groups are checked per plugin, never across plugins |
| **C2 Preset loudness** | Loudness of the set phrase per use (bass, pad, drum...), and for effects the change against bypass | 90 % of a plugin's sounds within 3 LU of its median; medians of all instruments within 2 LU. Effects at default within 1 LU of bypass | guide: within about 6 dB [repo]; about 1 dB is audible [read 3] | `presets` prints loudness; nobody checks the spread. Hearth ran from -29 to -6 LUFS, five "Swell" sounds at -43 to -56 [repo] |
| **C3 Engine loudness** | Same knobs, each entry of every choice list | within 2 LU of the first entry, unless listed | [proposal]; Places differ by 10 LU, Pixel jumps 7 dB [repo] | nothing |
| **C4 Knob travel** | See 4.3 | See 4.3 | See 4.3 | nothing; only pressure is checked |
| **C5 Defaults** | Load without a preset: play C3 and the phrase, or pass music through | Instrument sounds within 0.1 s, -22 to -16 LUFS, no knob at its end except where that is neutral. Effect: audible (at least 3 steps) but no more than 1 LU louder. Changing any macro from its default is heard | [proposal]; `ct-test` already demands a non-silent default | partly: silence only |
| **C6 Words tell the truth** | Each knob text names a direction ("brighter", "longer", "wider"). Store it as a small tag; the scan checks sign and size. Same for the picture: the drawn curve against the measured one | 100 % of tags have the right sign and at least 3 steps; drawn curve within 0.5 dB, drawn time within 5 % | [proposal]. Found by hand: Skew Tone does nothing at feedback 0; Vesper Slide has no effect without a pulse; Reed Air adds less than its text says [repo] | texts are checked for length only; several plugins, such as Contour, Sluice, Orchard and Skew, compare drawn and heard response |

### 4.3 Knob travel, the test to build first

**Method.** For the default and two presets that differ most from it, move one knob through 21 even steps. A recent study used 101 steps, equal loudness and five simple descriptors, and found that rankings depend on the starting sound and do not carry over [read 9]. So one starting point is not enough. Between neighbours compute `difference` from section 2.4 in audible steps, and level separately. Take the largest of the parts, not their sum, so that one strong part is not hidden.

**Numbers per knob** [proposal; the idea of a straight, even path is from read 10]

| Number | Meaning | Good | Fault |
|---|---|---|---|
| Reach | audible steps from one end to the other | 5 or more | under 3 on all three starting sounds: the knob does nothing |
| Dead part | share of the travel in which less than one step happens | under 25 % | over 40 %: Rosin's knob had 60 % |
| Largest leap | biggest share of the reach in one 5 % move | under 20 % | over 35 %: jump |
| Way back | how often the direction turns | 0 for level and brightness | Mosaic's Mouth ends where it began [repo] |
| Ends | loudness in the first and last step | not silent, not +6 dB | silence at one end can fake a high score [read 9] |

**Exceptions** live in one list with a reason: "acts only when Feedback is above 0", and the window should then show the knob as resting.

**Cost** [calc]. 1446 knobs, 21 steps, 3 starts, 2 s each is 50 hours of sound. At 5 % of one core that is 2.5 hours, or 40 minutes on four cores. Run it by night and for changed plugins only on each change. The study's code is MIT [read 9] and may be studied.

---

## 5. Usefulness

These tests throw out bad sounds and point to weak ones. They never prove a good one.

| Test | How | Target | Where the target comes from | Today |
|---|---|---|---|---|
| **U1 Nearest neighbour** | Profile of every sound with the same phrase. For each, the nearest other one in its plugin and in the whole suite | Distance above twice its own spread (2.4) and above 3 audible steps. List all pairs below it; a person drops one or writes why both stay | [measured, proposal]. Numbers of this kind find copies well but judge variety badly [read 2] | "same" means knobs within 0.02 and same movement; `presets` compares results in part |
| **U2 Dead regions** | 256 evenly scattered settings per plugin, 2 s, one note and one chord | Silent (under -60 LUFS): at most 2 %. Louder than +6 dBFS: none. Copies of another point: at most 10 %. Harsh (sharpness above the harshest preset): report | [proposal]. Even random settings of a good synthesiser give many silent or repeated sounds [read 2], so our ranges are part of the instrument | 60 random rounds look for broken numbers only |
| **U3 Keys and velocities** | Every sound at keys 24 to 96 in sixths, velocities 0.1, 0.4, 0.7, 1.0 | Tuned sounds: at least 4 octaves with level within 12 dB and pitch within 5 cents. Velocity: at least 6 dB or 0.15 octave from soft to hard | [proposal]. In a collection of 31,000 patches 8,000 had one single sound over all velocities [read 2] | one phrase; range not measured |
| **U4 Answer to the hand** | Hold a note, raise pressure and slide in a 2 s line and in one jump; both directions; six stages in between | Change of at least 4 audible steps (0.25 octave, 3 dB or 20 cents), no turning back, half of the change within 15 ms, peak under +6 dBFS. Release brings the old sound back within one step | steps from 2.1; pressure glide is 8 ms [repo]; delays from 20 ms are felt [snippet S8] | pressure must change the sound by -30 dB, far below "useful"; `presets` prints dB and octaves |
| **U5 Place in a mix** | Four beds made with our own plugins (house, hip-hop, ambient, band). Add the sound at the loudness of its role. Count, per ear band and 20 ms, where it is louder than the bed | Audible in at least 25 % of its own cells; adds under 1 dB below 120 Hz unless it is a bass; mono loses less than 3 dB; correlation below 120 Hz above 0.9 | [proposal], no source found | width and correlation measured, no bed |
| **U6 Life over time** | Hold 16 bars; brightness and level in 100 ms steps after removing the decay; repeat the note eight times | Pads: at least 2 audible steps in 8 bars, in all sounds that promise motion. Eight repeated acoustic notes: small differences, more than their noise and less than 3 steps | [proposal]. `presets` counts the decay as motion [repo] | "moves", 6 s only |

---

## 6. Accuracy of the simulation

**Principle.** A modelled instrument is right when its *laws* are right: where partials sit, how fast each fades, how both change with key, force and place. It is not right because one spectrum looks alike. A new harpsichord model, for example, was tuned string by string on decay times of up to 80 partials and on energy where no partial should be, and its author warns that a few cents of numerical error in high partials already sounds synthetic [read 11]. Three levels, to be written in each NOTES table:

| Level | Means | Example |
|---|---|---|
| Law | follows the equation within the limits below | FM side bands, tonewheel ratios |
| Table | follows measurements of one real thing within its natural spread | electric piano ratios, drum circuit |
| Character | behaves alike, not claimed equal | valve amp, crowd of singers |

### 6.1 Reference numbers

| Test, and our plugins | Reference | Limit | Source | Today |
|---|---|---|---|---|
| **S1 Struck bodies** (Anvil, Bowl, Palm, Rudiment, Sympathy) | Free bar 1 : 2.757 : 5.404 : 8.933. Clamped rod 1 : 6.267 : 17.55 : 34.39. Ideal skin 1 : 1.593 : 2.136 : 2.295 : 2.653 : 2.917 | 5 cents | [calc] from the standard equations | Anvil and Bowl test some ratios |
| | Undercut marimba and vibraphone 1 : 4 : 10. Real wooden marimbas 2.4 to 3.0 and 4.6 to 5.5 | 1 % | report 12 | missing until its table lands |
| | Kettledrum about 1 : 1.5 : 2 : 2.44 : 2.89 over the strongest tone | 3 % | [snippet S11] | none |
| | Church bell: hum 0.5, prime 1, tierce 1.2, quint 1.5, nominal 2. One real bell 0.500, 1, 1.183, 1.506, 2.000. Hum rings longest, quint fades early | 1 %; order of decay right | [snippet S12] | none |
| | Bowl: frequencies grow about with n²; water lowers by up to 4.5 semitones | 5 % | report 12 | Bowl measures pairs and beats |
| | Higher partials of one body must not outlast lower ones, except where measured | - | [judgement] | Anvil |
| **S2 Strings** (Zither, Rosin, Tether, Anvil, Sympathy; later a piano) | f(n) = n f0 √(1 + B n²). Partial 10 is sharp by 8.6 cents at B = 0.0001, 26 at 0.0003, 82 at 0.001 | 3 cents to partial 20 | [calc] | tuning and decay tested, B in some |
| | Piano B by MIDI note m: e^(-0.1193 m - 6.012) + e^(0.0926 m - 13.64), so 0.00021 at A0, 0.00031 at C4, 0.026 at C8 | 30 % | report 11, [calc] | - |
| | Plucked at 1/p: every p-th partial missing, at least 20 dB down. Early and late decay | 25 % for decays | [memory], [snippet S4] | Zither place |
| **S3 Voice** (Vowel, Chorale, Graft) | Men, spoken, means of 33 speakers: "ee" **267, 2294, 2937** Hz; "ah" **718, 1091, 2442**; "oo" **307, 876, 2239**. CORRECTED: said 270, 2290, 3010; 730, 1090, 2440; 300, 870, 2240 from memory. The third resonance of "ee" was 2.5 % too high, the first of "oo" 2.3 % too low | 3 % first, 2 % second **against our own chosen table** | [read]: data set `pb52` in the R package phonTools, BSD 2-Clause; means are my [calc]. Speakers scatter by 7 to 16 % in the first resonance, and men recorded in 1995 (`h95`, same package) say "ee" at 343, "ah" at 756, "oo" at 380 Hz. So the limit proves that Vowel hits its table, never that the table is "the" vowel | Vowel is within 1.9 % of its own table [repo] |
| | Singer's peak near 2.7 to 3 kHz. Vibrato 5 to 7 Hz; mean 6.4 Hz, ±112 cents in song, ±138 in opera | inside the range | [snippet S14] | rate and depth are knobs |
| **S4 Filters** (Vesper, Nettle, Sluice, Hearth, Loom) | Four equal poles with feedback k: level at low frequencies falls by 6.0, 9.5, 12.0, 13.8 dB for k = 1, 2, 3, 3.9, with the peak at 0.62, 0.82, 0.93, 0.99 of the cutoff; 23.3 dB between 4 and 8 times the cutoff; sings at k = 4 | 0.5 dB, 1 % in frequency, own pitch 5 cents over 5 octaves | [calc] | building block and Nettle: 0.12 dB against the circuit [repo] |
| | Diode version: four poles, not three; resonance path loses bass | shape as above | [snippet S15], report 08 | Nettle |
| | Overload: compare harmonics at three drive levels with the table in report 08 | 2 dB | report 08 | partly |
| **S5 Envelopes** (Vesper, Hearth, Nettle, Sextet, Tine) | A capacitor attack aims above its goal: with 1.3 times, the time to full is 1.47 time constants and half the time gives 68 % of the level; with 1.58 times, 1.00 and 62 %. Decay and release are straight lines in dB | 5 % in time, 3 % in level | [calc]; the two aims from report 08 | times yes, curve no |
| **S6 FM** (Sextet, Mosaic, Bend) | Side bands J0 to J5. Index 1: .7652 .4401 .1149 .0196 .0025 .0002. Index 2: .2239 .5767 .3528 .1289 .0340 .0070. Index 5: -.1776 -.3276 .0466 .3648 .3912 .2611 | 0.05 dB for bands above -60 dB | [calc], report 04 | **covered**: 0.000 dB [repo] |
| **S7 Tonewheel organ** (Drawbar) | Gears 85/104, 71/82, 67/73, 105/108, 103/100, 84/77, 74/64, 98/80, 96/74, 88/64, 67/46, 108/70 at 1200 turns. Cents from equal tuning, C to B: -0.58 -0.68 +0.20 -0.09 -0.14 -0.68 +0.03 +0.02 -0.71 0.00 -0.29 -0.59 | 0.05 cent. CORRECTED (omission): **this list is for the lower wheels only.** The top seven wheels have 192 teeth and borrow gears from a fifth below; from C to F sharp they lie at **+1.27 +1.98 +1.98 +1.25 +1.96 +1.67 +1.36 cents** [calc]. A test that expects the first list everywhere would fail a correct organ. Our `wheels.rs` already has both rules | ratios partly [snippet S16], rest [memory]; the results agree with the published range of -0.7 to +0.2, which leaves the top wheels out | **covered** in the main; report 11 lists vibrato line and percussion |
| **S8 Rotating speaker** (Whirl, Drawbar) | Horn 48 and about 400 turns a minute, drum 40 and 342; current maker's figures 44, 402, 42, 372. Rise: horn about 1 to 2 s, drum 5 to 7 s | 5 % speed, 25 % rise | report 11, [snippet S17] | **covered**, times differ from the current maker's |
| **S9 Electric piano** (Tine) | Tine second mode 7.3 ± 0.12, third 20.3 ± 0.4; reed 4.5 ± 0.17; decay from 35 s in the bass to 1.7 s at C7 | 1 % ratios, 15 % decays | measured in report 11 | ours uses the bare rod, 6.27: **known to be off** |
| **S10 Drum machines** (Rudiment, Thud, Satchel) | Kick rest 49.4 Hz, first 4 to 6 ms near 130 Hz, time constant 15 to 544 ms; full table of all voices | 0.5 Hz; units differ by about 10 % in pitch and 50 % in ring time, so do not chase more | report 10 | Thud measures its own curve |
| | Later kick: about 280 Hz falling to 42 to 75 Hz, decay 0.15 to 1.1 s | low trust | report 10 | - |
| **S11 Rooms, springs, plates** (Places, Clearing, Lantern) | Rooms: decay per octave as shown on the knob; smooth echo density | 10 %, 5 % at 500 to 2000 Hz | [snippet S5] | Places and Clearing measure decay |
| | Springs: first echoes at 33, 37, 41 ms; decay 1.2 to 2, 1.75 to 3 or 2.75 to 4 s; low part arrives as a chirp up to an edge near 4 kHz | 1 ms, inside the range, edge 3.5 to 4.5 kHz | [snippet S18, S19] | Places has it; chirp not measured |
| | Plates: waves travel at a speed that grows with the root of frequency, so **high tones arrive first** (the reverse of a spring). Mode count even over frequency | slope of the chirp within 10 % | plate theory [memory]; [snippet S20] | none |
| **S12 Tape** (Reel, Keepsake, Orchard) | Loss of highs from spacing, thickness and gap: formulas in report 04. Speed error below 0.05 % unweighted at 15 inches a second and 0.08 % at 7.5 | 0.5 dB; default at or above these figures, since we sell the flaw | report 04, [snippet S21] | Reel measures head loss and wobble |
| | One consumer machine: delay between heads of about 160.5 ms wandering by a few tenths of a millisecond, with clear lines in its spectrum between 1 and 50 Hz, not one sine | several lines plus noise | [read 12], read off a figure | wobble spectrum not checked |
| | Low bump: size and frequency depend on head and speed; no trustworthy table found | character | [snippet S21] | drawn curve equals measured |
| **S13 Compressors** (Squeeze, Press, Ceiling) | Measure on the **gain curve in dB**, not on the sound: distances on the sound rated models alike that the gain curve separated clearly [read 13] | static curve 0.25 dB, 5 % attack, 15 % release for clean modes | [read 13], report 04 | building blocks yes |
| | FET type: attack 0.02 to 0.8 ms, release 50 ms to 1.1 s. Optical: attack about 10 ms, half the release in 60 ms, the rest in 0.5 to 5 s (older text 1 to 15 s), longer after heavy use. Bus type: 0.1 to 30 ms; 0.1 to 1.2 s and auto | inside the range; two-part release visible | [snippet S22], [read 13] | Squeeze Auto release: second stage not measured (report 13) |
| | With feedback the real attack is much faster than the part values say | state what the knob means: time to 63 % of the gain change | [read 13] | not stated |

### 6.2 How to compare with a recording (S14)

1. Use an open recording from section 6.3. Keep it outside the repository.
2. Analyse the recording with our own tools: pitch, B, partial frequencies, early and late decay per partial, attack, noise share. Write the *numbers* into a table with source and licence. Numbers measured by us are facts and need no licence, but credit the source anyway.
3. Render our plugin at the same key and three forces. Fit nothing by hand first.
4. Report three figures: median error of partial frequency in cents, median error of decay in %, and share of our energy that lies where the original has none.
5. Compare **trends** over keys and force before single notes: one recorded instrument is one sample. Report 11 found single decay values uncertain by 30 %.
6. End with listening (section 8), ours and the recording at equal loudness.

### 6.3 Openly licensed recordings

Report 11, section 7, lists keyboard sets. New or confirmed here:

| Set | Holds | Licence | Use | Evidence |
|---|---|---|---|---|
| [VCSL](https://github.com/sgossner/VCSL) | bars, bells, skins, plucked and keyed strings, winds, by family | CC0 1.0 | S1, S2, organs | [read] |
| [VSCO 2 CE](https://github.com/sgossner/VSCO-2-CE) | orchestra: strings, winds, brass, percussion, keys | CC0 1.0 | Reed, Rosin, S1 | [read] |
| [TinySOL](https://zenodo.org/records/3685331) | 2,913 single notes, orchestral instruments, 44.1 kHz | CC BY 4.0 | Reed, Rosin | [snippet] |
| [SignalTrain](https://zenodo.org/records/3824876) | optical compressor, input and output, about 21 GB; contains other people's CC clips | CC BY 4.0 by its mirror; read the record first | S13 | [snippet] |
| [Bus compressor set](https://doi.org/10.60593/ur.d.31892026) of read 13 | 219 clips at 90 settings, test signals | paper CC BY 4.0; licence of the data **not stated where I looked**. CORRECTED (omission): about 270 GB, and its music is excerpts of other people's multitracks, which the paper's licence cannot free. Take only the calibration signals (ramp, bursts, noise) | S13 after checking | [read 13] |
| [808 variations](https://archive.org/details/808_variations) | drum machine | CC BY 4.0 as listed | S10 | [snippet] |
| [Tape data](http://research.spa.aalto.fi/publications/papers/dafx23-neural-tape/) of read 12 | wobble paths and hiss of one machine | paper CC BY 4.0; data licence not seen. Its music inputs come from SignalTrain, so other people's clips again; the wobble paths and hiss are the authors' own | S12 after checking | [read 12] |
| Peterson and Barney, Hillenbrand formants | tables, not sound | both in the R package phonTools, whole package **BSD 2-Clause** (CORRECTED: said only one part was so marked). Credit the package and both studies | S3 | [read](https://github.com/cran/phonTools) |

**Do not use:** University of Iowa samples in any package (one quoted text forbids passing them on as they are; free use is stated but there is no formal licence; fine for measuring) [snippet S23]. OpenAIR rooms vary file by file. Sets marked noncommercial. "Free sample packs" of magazines: free of charge is not a licence. The package with the 21 rating sets [read 16]: its page shows no licence.

---

## 7. Accuracy of the modulation

### 7.1 What the engine does today [repo, measured]

| Fact | Number |
|---|---|
| Movement is computed once per block of up to 32 samples | 1500 times a second at 48 kHz |
| It is drawn as straight lines between those points | false lines near 1500 Hz: -127 dB at 1 Hz, -99 at 5 Hz, -87 at 10 Hz, **-68 at 30 Hz**, the fastest rate. Without the lines it would be -34 |
| Edges of Square, Saw and steps | fall on the block grid: up to 0.67 ms late, and take 0.67 ms |
| Knobs and automation glide | time constant 12 ms: half after 8 ms, 90 % after 28 ms, 99 % after 55 ms. A gate drawn by automation at 1/32 (62 ms at 120 bpm) just gets there |
| Movement and pressure do not pass that glide | sharp, see conclusion 6 |
| Free LFO phase | added up in double precision: error after 10 min about 0.000000002 of a cycle. In single precision it would be 1.5 cycles |
| Synced LFO | phase comes from the song position, so it cannot drift |
| A push past the end of a knob | is cut off, so the shown depth is not always reached |
| Known fault | with glide 0, a note exactly on the grid sometimes gets the step before |

### 7.2 Tests

Drive a plugin whose level follows one knob exactly (a test plugin inside `ct-test`, not a product), and read the modulation back from a steady tone. Then repeat with five real plugins.

| Test | How | Target | Where the target comes from | Today |
|---|---|---|---|---|
| **M1 Rate and shape** | All 7 shapes at 0.01, 0.1, 1, 10, 30 Hz and all 16 lengths. Rate from zero crossings over 100 cycles; shape against the formula | 0.01 % in rate; shape within 1 % of full depth, except 0.7 ms at edges; false lines below -60 dB | far below any limit in 2.1; engine figures above | shapes and sync tested in the core, not at the sound output |
| **M2 Ten minutes in time** | 120, 87.3 and 174 bpm, 10 min; also with a tempo ramp, a loop, a jump and a stop | edge within 1 ms of the song position at every bar | 6 ms is audible [read 3], variation of 1 ms is the usual rule [snippet S8] | sync by design; not proven through the host wrapper |
| **M3 Steps and glide** | 16 steps, glide 0, 25, 50, 100 %; a note on every grid line | Value at the note is that of its own step in 100 %; time to 90 % as shown; click score below -45 dB at glide 0, below -60 from 10 % | [measured] 3.1; fault list | known fault open |
| **M4 Note timing** | Notes at random offsets, block sizes 32 to 1024 | 0 samples of error, plus reported latency | design [repo] | blocks are cut at notes; tested in the core |
| **M5 Automation timing** | Steps at random offsets, then dense lines (every sample) and a 1/32 gate | Cut early by at most 15 samples; 90 % after 28 ms ± 2; a straight line arrives as a straight line, late by 12 ms ± 1 | [repo]; hosts send exact sample times [read 8]. How finely Live sends them I could not find | nothing on timing |
| **M6 Pressure, slide, bend** | Line and jump from 0 to 1 and back; per note, on two notes at once; bend of ±48 half tones | Pitch within 2 cents over ±48; half of a jump after 6 ms, no step larger than one audible step in a 1 s line of 7-bit values; other note unchanged below -80 dB; after release the note keeps its value | bend range is the MPE default [snippet S24]; glides are 3 and 8 ms [repo] | pressure effect is tested, curve and separation are not |
| **M7 Audio-rate modulation** | FM, ring, sync, filter FM: side bands against theory at 5 indices and 5 ratios; alias as in Q1 | 0.1 dB; alias -60 | [calc], section 6 S6 | Sextet yes; Skew and Shear partly; Vesper cross modulation and Nettle not |
| **M8 Depth as shown** | For 0.1, 0.5 and 1.0 of depth at knob positions 0, 50, 100 %: measured swing in the unit of the knob | What the window says is what arrives, within 2 %. Where the end cuts it, the ring shows the cut | a change of 10 % in depth is heard [snippet S7] | depth is a share of the travel. The window should add the unit: "Cutoff 620 Hz, moves 210 to 1,800 Hz" |

**Two findings to act on.** Give steps and square waves a default soft edge of 2 ms: at 2 ms the same jump falls from about -50 to about -62 dB [measured on a note start], and the step still sounds hard. And write in the plugin guide that a knob glides 12 ms while movement does not, because plugin authors rely on it.

---

## 8. The quarter-hour listening test

**Purpose.** The owner decides what stays. No knowledge needed, no graphs, nothing to install. It builds on report 15, section 4.13, and adds a check whether the answers can be trusted.

### 8.1 What the listener gets

One folder, or one page that opens in a browser without internet. Both come from the same tool.

```
Listen 2027-01-05/
  START.html          the page; or use the files below with any player
  answers.csv         one line per question, to be filled in
  part 1 warm-up/     01.wav 02.wav
  part 2 pairs/       03 A.wav 03 B.wav ... 14 A.wav 14 B.wav
  part 3 sounds/      15.wav ... 42.wav
  part 4 in a song/   43 A.wav 43 B.wav ... 46 A.wav 46 B.wav
  sealed/key.txt      which is which; opened by the script afterwards
```

Files carry numbers only: no plugin, no preset, no date inside the file. All are matched within 0.2 LU and share one peak limit. The page shows one large play button, the keys 1, 2, 3 and space, and a counter. It never shows a wave or a name.

### 8.2 The course

| Part | Minutes | Task | Content |
|---|---|---|---|
| 1 Warm-up | 1 | "Set a comfortable volume. Do not change it again." | 2 sounds, not counted |
| 2 Pairs | 4 | "Which one would you rather use? 1, 2, or 3 for no difference." | 12 pairs of 2 x 7 s. **One** question per session: old against new, or ours against an open recording, or two ways to build it |
| 3 Sounds | 7 | "Keep, maybe or drop?" and, if you like, one word | 28 plays of 8 s with 6 s to answer: 20 new sounds, 6 of them played twice, 2 traps (a sound known to be broken, and one everybody kept) |
| 4 In a song | 2 | "Which version of the song?" | 4 pairs: the same 7 s bed with sound A or B |
| 5 End | 1 | "Which three do you still remember?" | free text. Memory is the best cheap sign of character [judgement] |

Every second session replaces part 2 with "hand" pairs: the same phrase without and with pressure, and the question "which one is played by a person?"

### 8.3 Reading the answers

| Check | Rule | Chance of passing by luck [calc] |
|---|---|---|
| Can we trust today's ears? | At least 5 of the 6 repeated sounds got the same answer | 1.8 % for random answers. CORRECTED (omission): only if all three answers are equally likely. Somebody who says "keep" to half the sounds and splits the rest passes about 3 % of the time, at 70 % "keep" about 15 %, and with two answers used equally 11 %. So compare with the chance worked out from that day's own answers, and look at the two traps as well |
| Traps | Broken one dropped, known good one not dropped | otherwise repeat another day; do not blame the listener |
| Pairs, one question | 10 of 12 for one side (two-sided). "No difference" is left out and counted by itself; below ten clear answers there is no verdict | 3.9 % |
| Keep rate | 15 keeps of 20 fit a true rate anywhere from 53 to 89 % | so never print one session as a percentage |
| Is there any difference at all? | Separate test: 16 trials, 12 right | 3.8 %; a listener who is right 80 % of the time passes in 8 of 10 tests |

**What happens with it.** *Drop* twice: the sound leaves. *Maybe*: the word given becomes the task ("thin", "too long"). *Keep*: counts once towards Gold in report 15, which needs five musicians. The owner's own keep is enough for a private build, not for a public claim. For public claims about small differences use the methods BS.1116 or BS.1534 with trained people [snippet S25].

**Fair play.** Headphones or the usual speakers, the same each time. Not after loud work. No more than two sessions a day. The person or agent who made the sounds does not pick the order. Random order comes from a number written into the sealed file, so that a session can be repeated.

### 8.4 The tool

`ct-suite/examples/listen.rs`: takes a list of sounds, renders the phrase that fits each use, matches loudness, draws the order, writes folder, page and sealed key. A second command reads `answers.csv` and prints three lines per sound. The page is one HTML file of our own, about 200 lines. The well-known browser tool for such tests has its own licence with a remark on patents, not an open standard one [read S26, `LICENSE.txt`], so we do not copy it. Effort: about two days.

---

## 9. Score card

One file per plugin, `quality.json`, written by the tests, with the raw numbers and the date. The catalogue in report 15 shows it.

| Theme | Machine part | For Bronze | For Silver | For Gold |
|---|---|---|---|---|
| Quality | Q1 to Q10 | Q3, Q5, Q6, Q7, Q10 pass | all pass or a reason is given | same |
| Consistency | C1 to C6 | C1, C2, C5 | C3, C4, C6 | same |
| Usefulness | U1 to U6 | U1, U4 | U2, U3 | keep votes of five musicians |
| Simulation | S rows that apply | table filled, level named (law, table, character) | limits met | compared with a recording by ear |
| Modulation | M1 to M8 on the test plugin | M4, M5 | M3, M6, M8 on the plugin itself | same |

**No single total.** Five letters, one per theme, never an average: a silent plugin with perfect timing is not a good plugin.

**Against gaming the test** [proposal]. Limits live in one file and change only with a written reason. A failing plugin may carry an exception with a date. When a new fault is found by ear, first write the test that would have caught it, then fix it. Test the tests: each one must fail on a deliberately broken example (a knob without glide, a wrong latency, two equal presets).

---

## 10. What to build, in order

| Step | Work | Where | Value | Effort |
|---|---|---|---|---|
| 1 | `profile`, `difference`, own spread, audible steps; mel picture; attack, decay, wobble | `ct-analysis` | 10 | 4 |
| 2 | Dictionary file and its test | `ct-core` words, one test in `ct-suite` | 9 | 3 |
| 3 | `scan` tool: knob travel, clicks, engine loudness, dead regions | `ct-suite/examples/scan.rs` | 10 | 5 |
| 4 | Loudness spread and nearest neighbour over all sounds; replace the "moves" figure | extend `presets.rs` | 9 | 3 |
| 5 | Latency, Mix at 50 %, block sizes, sample rates, noise, note edges | `ct-test`, runs for every plugin | 8 | 4 |
| 6 | Test plugin and M1 to M8 through the host wrapper; soft edge for steps | `ct-test`, `ct-plugin` | 8 | 4 |
| 7 | `listen` tool and page | `ct-suite`, one HTML file | 9 | 3 |
| 8 | Simulation tables: Tine first (known to be off), then Anvil, Zither, Places springs, Squeeze release, Vowel | plugin tests | 8 | 6 |
| 9 | Mix beds, keys and velocities, life over time | `scan` | 7 | 4 |
| 10 | `quality.json` into catalogue and website | `ct-suite` | 7 | 3 |

**Running time.** On each change: only the changed plugin, target under 3 minutes. By night: everything. The numbers go to `Outputs/quality/`, no audio into the repository.

**Expect many failures on the first run.** Do not fix them all at once. Sort by number of sounds touched, then fix faults of the shared code before those of single plugins.

---

## 11. Rights

- All methods here are published procedures or simple arithmetic. I found no patent that touches measuring our own plugins, but I did not search for patents.
- Code that may be studied: MoSQITo, sound quality measures, Apache-2.0 [read 15]; the sensitivity ranking of read 9, MIT. The front page of MoSQITo does not list its measures: check its manual. Do not open: the package behind read 6 (no licence shown) [read 16].
- The numbers behind BS.1770 and the ear scales are free to use; the standards' texts are not ours to copy.
- Recordings: section 6.3. Nothing from them goes into the repository, a preset or a wavetable.
- Our documents may say "side bands within 0.05 dB of theory" or "decay within 15 % of one instrument we measured". They should not say "sounds like" a named product without a listening test behind it.

---

## 12. Sources

**Read**

1. Turian, Henry, *I'm Sorry for Your Loss: Spectrally-Based Audio Distances Are Bad at Pitch*, 2020. https://arxiv.org/abs/2012.04572
2. Turian and others, *One Billion Audio Sounds from GPU-enabled Modular Synthesis*, 2021. https://arxiv.org/abs/2104.12922
3. Kunchur, *The Human Auditory System and Audio*, Applied Acoustics 2023 (review with tables). https://arxiv.org/abs/2307.00084
4. Salimi and others, *Evaluating Loss Functions in Differentiable Out-of-Domain Sound-Matching*, 2026. https://arxiv.org/abs/2608.27698
5. Liu and others, *Interpretable Destination-Aware Synthesizer Modulation Recovery*, 2026 (12 expert listeners). https://arxiv.org/abs/2610.00642
6. Tian, Lattner, Saitis, *Assessing the Alignment of Audio Representations with Timbre Similarity Ratings*, 2025. https://arxiv.org/abs/2507.07764
7. Chasle Cauchy and others, *Predicting Timbre Traits for Interpretable Assessment of Musical Sound Synthesizers*, 2026. https://arxiv.org/abs/2606.30369
8. CLAP headers, events and latency. https://github.com/free-audio/clap/tree/main/include/clap
9. Kibar, Özcan, *Automated Parameter Sensitivity Ranking in Audio Synthesis*, 2026. https://arxiv.org/abs/2610.38740 ; code, MIT: https://github.com/ogulcankibar/APSR
10. Chasle Cauchy and others, *Sobolev Norms in Neural Embeddings Measure Audio Morphing Regularity*, 2026. https://arxiv.org/abs/2610.08295
11. Ducceschi, *A modal model of the 1547 Alessandro Trasuntino harpsichord*, 2026. https://arxiv.org/abs/2612.14918
12. Mikkonen and others, *Neural Modeling of Magnetic Tape Recorders*, 2023, CC BY 4.0. https://arxiv.org/abs/2305.16862
13. Thompson, Heilemann, *Evaluating Dynamic Range Compressor Models Using Control-Voltage Measurements*, 2026. https://arxiv.org/abs/2606.18573
14. Course repository whose front page names the licence of its Hillenbrand table. https://github.com/chenchenzi/hg4052-materials
15. MoSQITo. https://github.com/Eomys/MoSQITo
16. timbremetrics. https://github.com/tiianhk/timbremetrics

Our own reports 04, 08, 10, 11, 12, 13, 15 and the documents in `Technical/docs`.

**Seen as search results only**

- S1 Timing limits, several studies: https://typeset.io/pdf/time-discrimination-in-a-monotonic-isochronous-sequence-ynslrz5yhj.pdf , https://www.frontiersin.org/articles/10.3389/fpsyg.2017.01709
- S2 Allen and Oxenham 2014, quoted in https://pmc.ncbi.nlm.nih.gov/articles/5296797
- S3 Kewley-Port and Watson 1994, quoted in https://pmc.ncbi.nlm.nih.gov/articles/PMC2736738 and https://pmc.ncbi.nlm.nih.gov/articles/PMC5640449
- S4 Tolonen and Järveläinen 2000: https://research.aalto.fi/en/publications/perceptual-study-of-decay-parameters-in-plucked-string-synthesis/
- S5 Reverberation: https://salford-repository.worktribe.com/OutputFile/1491017 , https://www.ioa.org.uk/system/files/proceedings/tj_ninounakis_wj_davies_the_perception_of_small_changes_in_reverberation_time_within_recording_studio_rooms.pdf
- S6 Wobble detection: https://pmc.ncbi.nlm.nih.gov/articles/PMC2572864 , https://pmc.ncbi.nlm.nih.gov/articles/PMC2981107
- S7 Roughness and change of modulation: https://dael.euracoustics.org/confs/fa2026/data/articles/000235.pdf , https://eprints.whiterose.ac.uk/id/eprint/109939/
- S8 Playing delay: https://qmro.qmul.ac.uk/xmlui/bitstream/handle/123456789/44614/Jack%20Action-sound%20Latency%202018%20Accepted.pdf , https://arxiv.org/pdf/2503.11562
- S9 Lehtonen, Pekonen, Välimäki 2012: https://www.pubmed.gov/23039464/
- S10 EBU R 128: https://tech.ebu.ch/docs/r/r128v4_0.pdf , https://tech.ebu.ch/docs/r/r128s1.pdf
- S11 Kettledrum: https://theorie.ikp.physik.tu-darmstadt.de/qcd/moore/ph224/notes/lecture26.pdf , https://hyperphysics.gsu.edu/hbase/Music/timpani.html (the two do not agree in every mode)
- S12 Bells: https://en.wikipedia.org/wiki/Strike_tone , https://www.hibberts.co.uk/the-musical-sound-quality-of-church-bells/ , https://help.chimemaster.com/p/Bell_Harmonic_Partials
- S13 Formant tables: https://www.fon.hum.uva.nl/praat/manual/Create_formant_table__Peterson___Barney_1952_.html , https://search.r-project.org/CRAN/refmans/phonTools/html/pb52.html
- S14 Singing: https://bel-canto-rediscovered.sydney.edu.au/wp-content/uploads/2024/06/Johnson-Read_Chmiel_Schubert_Wolfe_2015_Performing-Lieder-JVoice.pdf , https://pmc.ncbi.nlm.nih.gov/articles/PMC8995401
- S15 Diode ladder: https://github.com/a1k0n/303 and https://reverb.com/news/a-guide-to-synth-filter-types-ladders-steiner-parkers-and-more (I read only the search extracts, no code)
- S16 Tonewheels: https://bikexprt.com/tunings/tunings2.htm , https://electricdruid.net/?p=316 , https://goodeveca.net/RotorOrgan/ToneWheelSpec.html
- S17 Rotor speeds: https://groups.google.com/g/alt.music.hammond-organ/c/eTiqh_4QsvE
- S18 Spring tanks: https://www.amplifiedparts.com/tech_corner/accutronics_products_and_specifications
- S19 Spring edge near 4 kHz: https://www.uaudio.com/webzine/2006/april/text/content2.html , https://www.pure.ed.ac.uk/ws/portalfiles/portal/12456049/Spring_Reverbation_A_Physical_Perspective.pdf
- S20 Plates: https://www2.ph.ed.ac.uk/~sbilbao/platerevpage.htm
- S21 Tape: https://iasa-web.org/node/484 , https://www.ap.com/news/aligning-analog-tape-decks-apx
- S22 Compressors: https://help.uaudio.com/hc/en-us/articles/4419447352980 , https://www.sweetwater.com/insync/how-do-compressors-work/ (makers and sellers)
- S23 Iowa samples: https://theremin.music.uiowa.edu/MIS.html , https://os.zynthian.org/factory_sfz/Other/VPO3-perf/Documentation/license.htm
- S24 MPE: https://midi.org/midi-polyphonic-expression-mpe , https://midimpe.neocities.org/rp53spec.pdf
- S25 Listening methods: https://en.wikipedia.org/wiki/MUSHRA , https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1534-3-201510-I!!PDF-E.pdf
- S26 Browser test tool: https://github.com/audiolabs/webMUSHRA

---

## 13. What I could not find out

1. **Blocked.** The network refused itu.int and ableton.com, and the journal search service refused access. So limits from classic studies come from a review [read 3] or from search extracts. To check them, those hosts and a journal library would have to be allowed.
2. **Limits for attack time, vibrato depth and rate, and audible steps of a gain knob.** Several searches, no usable number.
3. **Thresholds for audible aliasing.** The study exists; its values were not in the extract. Our -80, -60 and -48 dB are working limits.
4. **Head bump of studio tape machines, and decay times of bell and marimba partials in seconds.** No trustworthy table. For these, measure CC0 recordings (VCSL) ourselves, as report 11 did for keys.
5. **Formant means.** CORRECTED: answered, see S3. The other vowels are in the same table (`pb52`).
6. **How finely Live sends automation to plugins.** Not in the search extracts of its manual. Measure it once in Live with M5.
7. **A tested measure for "sits in a mix".** I found none; U5 is my own proposal and the first one I would drop if it disagrees with ears.
8. **My trial used one tone and small scripts.** The table in 2.2 shows that the distances mislead, not how much they do so on our sounds. The first real run will move many of the proposed limits.
