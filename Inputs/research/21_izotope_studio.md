# 21. Mixing, mastering, metering and repair: what iZotope sells and what we should do

Research date 2026-12-28. Field: Ozone 12, Neutron 5, Nectar 5, RX 12, Insight 2, Tonal Balance Control 3, Relay, Audiolens, Dialogue Match, VEA. The creative products (Trash, Vinyl, Stutter Edit, FXEQ, Neoverb, Cascadia, VocalSynth) belong to the report on creative effects and are only named here.

**How to read the tags.** [read] = I opened the source. [snippet] = I saw only a search result. [memory] = from my own knowledge, not checked. [judgement] = my opinion. Numbers in square brackets point to the source list in section 9. The network refuses izotope.com, so **everything about iZotope's own manuals is [snippet]**. V = value to a musician, E = effort, both 1 to 10 and both [judgement].

**What we do and do not do.** We write our own versions of what a product does, from published techniques. We copy no code, presets, target curves, models, texts or layouts, and open no protected software. Product names stand here only for comparison. All new names are working names and are not trademark-checked.

**Checked on 28 December 2026** by a second reader: licences, model files and the bench at the source; patents only as search extracts, because the patent sites are refused here. Changes carry `CORRECTED:`. The largest are in section 7: two patents were missing and one was misread. What we may write and what must never appear: report 18, section 9.1.

---

## 1. Conclusions

1. **Three quarters of this catalogue is already covered or is a small extension.** Section 2 has 65 rows. 17 of them lead to something new, and those 17 share only five designs. The other 48 are: covered, extend a plugin, write presets, or leave it.
2. **The biggest gain is not a plugin. It is an assistant that shows its work.** The closed assistants listen, set modules and leave you with a result. Ours can already measure, try four versions at equal loudness on your own recording, give a reason and take each step back (nine agent tools exist today). What is missing: a written plan with evidence, a readable rule book, and instances that can see each other. Section 4 and brief 5.1.
3. **One engine replaces seven of their modules.** Stabilizer, Clarity, Spectral Shaper, Sculptor, Vocal Stabilizer, Match EQ and the "Shape" of VEA all do the same: compare the sound's spectrum with a target many times a second and correct the difference. Balm already has the hard half (240 bands, 1.8 % CPU, no musical noise) but only cuts and has no target. Brief 5.2.
4. **Repair is our real gap.** We have nothing for clicks, crackle, clipping or tracked hum. The methods are from 1986 to 2021, published and small. An MIT-licensed project reports beating RX 12 with them on its own test bench, for example 31.4 dB against 14.8 dB of click error removed [1, read; the maker's own bench, not independent]. Brief 5.3.
5. **For speech a learned model with a clear licence exists; for music separation none has both a permissive licence and known clean training data.** CORRECTED: said "none does". Separators whose weights carry an MIT label do exist (Open-Unmix `umxhq`, SCNet), but they learned from MUSDB18-HQ. And "clean" was too strong for speech: see 3.1. DeepFilterNet (MIT or Apache-2.0, written in Rust, 8 MB) and DPDFNet (Apache-2.0, 10 MB) can be shipped. Every public music separator I checked rests on MUSDB18, whose terms say educational use only, or has non-commercial weights. **Refuse** learned Stem EQ, Stem Focus, Music Rebalance and Unlimiter for now. Live 12.3 already separates stems offline (report 02).
6. **A small framework change unlocks a lot:** let a plugin save a few curves with the Set. Today only knobs and movement are saved, so Sieve cannot learn a noise print and Yardstick forgets its references. Movement is already stored as extra JSON, so the place for it exists. V 9, E 3. Do this first.
7. **Fix before adding.** Three known faults make us lose any comparison in this field: the level match in Squeeze and Press restarts on every change, Berth hardly ducks when keyed by a whole drum bus, and the shared true-peak detector is too short.
8. **Patents: mostly free ground, with seven fences** until about 2031 to 2038 (CORRECTED: said five; the two new ones are smoothing a spectrum and turning it into a minimum-phase filter, which bears on Hedge, and removing noise and room together, which bears on Booth): masking measured as "loudness loss", choosing limiter envelopes by a masking score, matching level histograms, choosing settings from an audio classifier's label, and automatic mixing by rules across several tracks. The last two bear directly on an assistant. Our design avoids them on purpose (section 7), but **a patent lawyer should read this before the assistant sets anything across tracks by itself.**
9. **Two of the products are gone:** Dialogue Match (maintenance ended 24 September 2026) and Audiolens (ends 18 March 2027). Boris FX bought iZotope in July 2026 [2, 3, 4, snippet].

### What to do, in order

| No. | What | Kind | V | E | Why here |
|---|---|---|---|---|---|
| 1 | **Saved curves** in the session (noise print, reference, learned slope) | framework | 9 | 3 | Four other items need it |
| 2 | **Repair the level match** in Squeeze and Press; Berth with a full drum bus | extend plugin | 8 | 3 | Known faults; every comparison depends on them |
| 3 | **Walkthrough**: plan with evidence, rule book, link between instances | framework | 10 | 6 | Best thing we can have and they cannot easily copy |
| 4 | **Yardstick: saved references and open target ranges** | extend plugin | 8 | 3 | Gives item 5 its target |
| 5 | **Hedge**: equaliser that follows a target, cuts and fills | new plugin | 9 | 5 | One engine for seven of their modules |
| 6 | **Mend**: clicks, crackle, clipping, hum; also as a command for files | new plugin | 8 | 7 | Real gap, published methods |
| 7 | **Booth**: voice, room and noise as three faders | new plugin | 8 | 6 | The one big learned function with clean rights |
| 8 | **Footing: low-end contrast** and a held/struck balance below 300 Hz | extend plugin | 7 | 4 | Low End Focus and Bass Control in one place |
| 9 | **Ceiling: four-band stage and a low-latency mode** | extend plugin | 7 | 5 | Their headline limiter feature |
| 10 | **Sieve: learned noise print** | extend plugin | 7 | 3 | After 1 |
| 11 | **Snap: life per band** (Impact) and "Lift" for squashed music | extend plugin | 6 | 4 | After its Clip fault is fixed |
| 12 | **Ride: fast breath finder; Hush: pops and mouth clicks** | extend plugin | 6 | 4 | Finishes the vocal chain |
| 13 | **Chains as kits**: master, vocal, drum bus, bass, podcast | presets only | 8 | 2 | Makes the suite feel complete |
| 14 | **Shares**: struck, held and air as faders | new plugin | 6 | 5 | Last; the weakest of the five new things |
| 15 | **Plumb: history strip and file check for streaming** | extend plugin | 5 | 3 | Insight for music, not for film |

**If only three things are done: 1, 3 and 5.**

---

## 2. Every product and module

Near-identical modules stand in one row and are all named. "Loved / complained" with a tag comes from a source; without a tag it is my [judgement] from what the module promises; "no opinion found" means exactly that. "Technique" is [judgement] too: the makers do not publish their methods, so it names the published method that gives this result. "What we have" is [read] in our own notes.

### 2.1 Ozone 12 (Elements $55, Standard $219, Advanced $499) [5, 6, 7, snippet]

| Module | What it does | Loved / complained | Technique | What we have | Do | What ours does better | V | E |
|---|---|---|---|---|---|---|---|---|
| **Master Assistant** | Guesses the genre, matches tone, dynamics, width, vocal balance and loudness to targets; own reference possible; "Custom" flow lets you choose modules, strength and loudness [8, snippet] | Loved: fast start, and since 12 adjustable. Complained: a forum user called one result overhyped, plasticky and lacking warmth; others say it turns a track into what the model was trained on [9, snippet] | Long-term spectrum, crest, width, loudness, classifier, target curves | Agent tools, Yardstick, Ceiling's drive helper | framework: Walkthrough | Shows each number, each reason and each target's origin; "nothing needed" is an answer; one undo per step | 10 | 6 |
| **Stabilizer** | Adaptive EQ towards a genre target. Shape boosts and cuts, Cut only cuts; Speed, Smoothing, Sensitivity, Tame Transients, three ranges split at 100 Hz and 5.6 kHz [10, snippet] | Loved: evens a master without automation. No specific complaint found | Banded spectrum, smoothed difference, time constants, loudness-neutral gain | Balm: 240 bands, cut only, no target | new plugin: Hedge | Targets with stated origin; a mode without latency; never fills silence with noise | 9 | 5 |
| **Clarity** | Same idea without genre: aims at a sloped noise spectrum (0 = pink), at most 6 dB [11, snippet] | Loved: "hundreds of bands", simple | As above, target = straight slope | As above | in Hedge: Slope | One plugin instead of two | - | - |
| **Spectral Shaper** | Compresses single bins or bands above the average; Amount, Tone, Attack, Release [12, snippet] | Loved for harsh cymbals and voices | Per-band compression against a smoothed spectrum | **Balm does this** | covered | Calculated chance margin: no musical noise measured | - | - |
| **Match EQ** | Copies the average tone of a reference | No opinion found | Ratio of two long-term spectra, smoothed | Yardstick shows the difference, nobody applies it | in Hedge: reference "Captured" | Limits and confidence per band | - | - |
| **Low End Focus** | 20 to 300 Hz: raises or lowers the contrast between loud and quiet parts; Punchy or Smooth [13, snippet] | Loved: tightens a boomy mix with one knob | Per-band expansion or compression against a running mean | Footing (Tighten), Keel | extend Footing | Shows which note rings; works with kick and bass aligned | 7 | 4 |
| **Bass Control** | Balance, Punch, Sustain, Power, Peak Control for the low end, with a scope [14, snippet] | No opinion found yet | Low band split into hit and tail | Footing, Snap (hit and body) | extend Footing | As above, one plugin for the whole low end | - | - |
| **Impact** | Changes micro-dynamics in bands, with one envelope speed | Loved: life in flat mixes | Fast against slow envelope per band | Snap: hit and body in 3 bands | extend Snap | Linked to the beat; states the peak it adds | 6 | 3 |
| **Unlimiter** | A learned model puts transients back into limited music, up to 200 % [15, snippet] | Loved: new idea. Complained: heavy together with Stem EQ and IRC 5 [16, snippet] | Learned gain inversion. A paper reports SI-SDR 20.4 to 24.0 dB and crest factor 3.66 to 6.48 dB (original 6.73), non-causal [17, read] | Snap raises hits, does not know about limiting | refuse the learned one; extend Snap with "Lift" | Honest: lifts only onsets it can find, says how many dB | 5 | 3 |
| **Maximizer** | Loudness limiter. IRC LL (low latency) to IRC 5 (four bands, own envelopes); upward compression, soft clip [18, snippet] | Loved: loud and clean. Complained: CPU "from 28% to 90%" with IRC 5 on one user's machine [16, snippet] | Look-ahead gain, several envelopes, psychoacoustic choice (**patented**, section 7) | Ceiling: four stages, no overshoot measured, wideband, 486 samples | extend Ceiling | Published overshoot; load stated for each mode | 7 | 5 |
| **Stem EQ, Stem Focus, Master Rebalance** | Work on vocals, drums, bass or the rest inside a stereo file | Loved: rescue without the mix. Complained: artefacts, load | Learned separation | None. Live 12.3 separates offline | refuse the learned one; new plugin: Shares (partial) | No model, no rights question, honest about not being stems | 6 | 5 |
| **EQ, Dynamic EQ** | Mastering equaliser | Loved: clear, mid/side | Biquads, linear phase | Contour: 8 dynamic bands, no latency | covered; add a linear-phase mode | Level match; agent can read it | 4 | 4 |
| **Dynamics, Vintage Compressor, Vintage Limiter** | Multiband and coloured compression | Loved for glue | Feed-back and feed-forward detectors, optical and valve laws | Press, Squeeze; report 13 plans valve and "all in" laws | presets only, after report 13's item 7 | Level match that does not flatter | 5 | 2 |
| **Vintage EQ, Vintage Tape, Exciter** | Coloured tone | Loved for warmth | Wide passive curves; hysteresis; multiband saturation | Contour, Reel, Ember (6 characters) | presets only | Published aliasing floor | 4 | 2 |
| **Imager** | Width per band, stereo from mono | Loved: also free | Mid/side per band, decorrelation | Breadth shows the loss in mono | covered | | - | - |
| **Codec preview, dither, reference tracks** [memory for Ozone 12] | Checks and export | | | Yardstick for references; Live dithers on export | leave out codec and dither | | 2 | 5 |

### 2.2 Neutron 5 [19, 20, snippet]

| Module | What it does | Loved / complained | Technique | What we have | Do | What ours does better | V | E |
|---|---|---|---|---|---|---|---|---|
| **Mix Assistant, Visual Mixer** | Names the instrument, sets a chain, sets levels of all tracks from a sketch | Loved: quick first draft. Complained: listens to only a few seconds, can misjudge the track; tests preferred the human mix [21, 22, snippet] | Audio classifier, instrument targets, inter-plugin link | Agent tools for one plugin at a time; Bridge reads the Set | framework: Walkthrough | You say what the track is; no guessing; listens as long as you like | (10) | (6) |
| **Unmask, masking meter** | Ducks the bands of one track that hide another; Amount, Sensitivity, Attack, Release [23, snippet] | Loved: room for a voice without automation. Complained: Neutron is CPU-hungry on many tracks (4 to 6 % per instance measured by one reviewer on an M2) [22, snippet] | Loudness model of both signals (**patented**) | Berth: 240 bands, keyed by the sidechain level alone; 1.9 % CPU | extend Berth: fix the drum bus fault | Free of the patented measure; far lighter | 8 | 3 |
| **Sculptor** | Pulls a track towards an instrument curve | Mixed: "what is the deal with it" [24, snippet] | As Stabilizer | Balm | in Hedge | Curve is visible and editable | - | - |
| **Density** | Upward compressor | New in 5; no opinion found | Upward gain below a threshold | Press goes up and down | covered; 4 presets | | 4 | 1 |
| **Clipper** | Hard to soft clip with bands | New in 5 | Oversampled wave shaper | Shear, with a published alias floor | covered; fix its overshoot | | 5 | 2 |
| **Phase** | Rotates phase, aligns | New in 5 | All-pass, delay search | Footing aligns kick and bass | extend Footing: align any two tracks | Shows the gain in dB before you accept | 5 | 3 |
| **Transient Shaper, Compressor, Gate, EQ, Exciter** | Channel strip | Solid | Standard | Snap, Squeeze, Latch, Contour, Ember | covered | | - | - |
| **Transient/sustain and mid/side mode, Delta in every module** | Any effect on hits only, tails only, middle or sides | Loved: turns ten modules into forty | Split, process, sum | Snap splits; delta in Balm and others | framework: "Work on" choice (all, hits, tails, middle, sides) | Same choice in every effect | 7 | 5 |

### 2.3 Nectar 5 ($249; Elements $55) [25, 26, 27, snippet]

| Module | What it does | Loved / complained | Technique | What we have | Do | What ours does better | V | E |
|---|---|---|---|---|---|---|---|---|
| **Vocal Assistant** | Chain for a voice from its tone and dynamics, or from a reference voice | Loved: beginners reach a finished sound | As above | Agent tools | Walkthrough with a vocal rule book | As above | - | - |
| **Moments** | Transcribes the words; seven effects on words you choose (ARA) | Loved: time saver, but those are shop reviews. Sources disagree whether it runs in Live [28, snippet] | Speech recognition, word times, automation | Nothing; ARA is not in our framework | refuse; an agent with Bridge could write the automation later | | 4 | 9 |
| **Serial Compressor** | Up to three compressors in a row, four modes, limiter, soft clip | Too new | Chain | Squeeze twice, then Ceiling | presets only (kit "Voice, three steps") | Level match at each step | 6 | 1 |
| **Vocal Stabilizer** | As Stabilizer with vocal targets | Too new | | | in Hedge | | - | - |
| **Auto-Level** | Rides the level | Loved | Slow gain towards a target | Ride | covered | | - | - |
| **Breath Control** (also RX) | Lowers breaths | RX's was rebuilt with a learned model in 2026 | Rules (Ruinskiy and Lavner 2007) or a learned detector | Ride has a breath control, but it reacts in 100 ms and gets 1.3 dB over a whole breath | extend Ride | Never pushes a breath under the room noise | 6 | 3 |
| **De-ess** (also RX) | Lowers sibilants | | Relative band detector | Hush: 3 ms | covered | | - | - |
| **Vocal Unmask** | As Unmask | | | Berth | covered after the fix | | - | - |
| **Voices, Backer** | Harmonies; a second singer made from the first | Loved for ideas | Pitch shift with formants; a learned voice for Backer | Chorale | covered; refuse a learned singer | No borrowed voice | 3 | 9 |
| **Pitch, bundled Melodyne essential** | Tuning | | Pitch detection and shift | Chorale can hold a key; Live 13 has ARA and Melodyne in Suite (report 01) | leave out | | 3 | 6 |
| **Dimension** | Chorus, flanger, phaser, small pitch shift | | Delay modulation | Sway, Spiral, Twin | covered | | - | - |
| **EQ, Gate, Delay, Reverb, Saturation** | Channel strip | | | Contour, Latch, Orchard, Clearing and Places, Ember | covered | | - | - |

### 2.4 RX 12 (Elements, Standard, Advanced) [29, 30, 31, snippet]

RX is loved because it saves recordings that would otherwise be lost. Users complain about upgrade prices and wait for sales [32, snippet]; one review finds its separation not clean enough for release and its load higher [33, snippet]. "MIT bench" numbers are from [1, read]: first the open project, then RX 12 Advanced, as measured by the open project's own maker.

| Module | What it does | Technique and MIT bench | What we have | Do | V | E |
|---|---|---|---|---|---|---|
| **Repair Assistant** | Finds faults, proposes a chain | Speech PESQ 2.96 against 2.56. CORRECTED (omission): RX's own analysis could not be run on that bench; its modules were switched by hand from the known fault. RX leads on clean music | Nothing | Walkthrough with a repair rule book, on Mend, Booth, Sieve | 8 | in 5.1 |
| **De-click, Mouth De-click, De-crackle** | Removes clicks and ticks | Linear prediction. 31.4 against 14.8 dB (clicks); 18.1 against 16.7 (mouth); 32.8 against 21.0 dB SDR (crackle) | Nothing | new plugin: Mend | 8 | 7 |
| **De-clip** | Rebuilds cut peaks | Prediction or sparse rebuild. SDR +16.7 against +9.7 dB | Nothing | in Mend | - | - |
| **De-hum** | Removes mains hum, static or tracking | Tracked sines. SDR 34.9 against 25.4 dB | Contour by hand | in Mend | - | - |
| **Dialogue Isolate, Voice De-noise** | Voice, room and noise as three gains; "real-time" and "offline" quality | DeepFilterNet3 PESQ 2.90 against 2.73. RX is ahead with a loud music bed and with room plus noise. Classical method 2.36 against 2.37. CORRECTED (omission): with RX's settings tuned its noise remover reaches 2.50 against 2.47 | Sieve for steady hiss only | new plugin: Booth | 8 | 6 |
| **De-reverb** | Less room | Learned model 2.65 against 1.45, but with **GPL weights we cannot use**. Classical 1.53, about 6 dB off the late tail. CORRECTED (omission): RX's better road is Dialogue Isolate with its reverb fader down: 1.79 and 8.3 dB off the tail, at the price of 3.2 dB of voice. That beats the open classical method | Nothing | in Booth, classical part | - | - |
| **Spectral De-noise** | Learned noise print | Spectral subtraction. SDR 20.9 against 20.2 dB | Sieve: hiss 13.7 dB down, no learning | extend Sieve | 7 | 3 |
| **De-ess, De-plosive** | Sibilants and pops | 12.5 against 12.1 dB; 22.5 against 21.9 dB | Hush; no pop remover | extend Hush: Pops | 5 | 2 |
| **De-bleed** | Removes another microphone. New: learned, without reference | With reference: SI-SDR 7.8 to 37.1 against 1.1 to 35.3 dB. CORRECTED (omission): not like for like. Ours-to-be hears the other microphone; RX was given one microphone alone | Berth ducks, does not subtract | later: "Subtract" in Berth (adaptive filter from the sidechain) | 6 | 5 |
| **Breath Control** | see Nectar | 92 % of breaths found and 0.76 % of speech touched, against 88 % and 1.96 % | | extend Ride | - | - |
| **Guitar De-noise** (squeak, amp hiss, amp buzz) | Cleans guitar | 12.8 against 13.5 dB on squeaks | Mend, Sieve | presets only | 4 | 1 |
| **De-wind, De-rustle** | Outdoor sound | PESQ 1.21 to 2.13 (rustle) | | leave to Booth; film work | 2 | 4 |
| **Music Rebalance, Scene Rebalance, Stems View, Center Extract** | Separation into stems, or dialogue, music, effects | Median SDR 10.75 (voice) against 10.89 with a MUSDB-trained model | Live separates stems | refuse the learned ones; centre in Shares | 5 | - |
| **Deconstruct** | Tones, noise and transients as faders | Median filtering; parts add up to 3e-8 | Snap in part | in Shares | - | - |
| **Spectral Repair** (attenuate, replace, pattern), **Find Similar, Markers** | Paint out a cough in a picture of the sound | Interpolation from the surroundings; the CEDAR patent has run out | Nothing. A live effect cannot do it: it needs a file editor | leave out; in Live 13 use an ARA editor | 5 | 9 |
| **Spectral Recovery** | Rebuilds lost treble | Band copying or learned | Ember adds harmonics | leave out | 3 | 6 |
| **Wow & Flutter, Azimuth** | Straightens tape | 12.2 to 2.1 cents | Reel makes it, does not remove it | later: in the file command of Mend | 3 | 5 |
| **Ambience Match, EQ Match, Dialogue Contour, Variable Pitch/Time, Time & Pitch** | Film editing | | Hedge matches tone; Live warps | leave out | 2 | 6 |
| **Leveler, Loudness Control, Normalize, Streaming Preview** | Delivery | | Ride, Plumb, Ceiling | extend Plumb: file check | 4 | 2 |
| **Trim Silence, Phase, Mixing, Gain, Fade, Resample, Dither, Signal Generator, Spectrum** | Editor tools | | Live has them | leave out | 1 | - |

### 2.5 Meters, references, links and single products

| Product | What it does | Loved / complained | What we have | Do | What ours does better | V | E |
|---|---|---|---|---|---|---|---|
| **Insight 2** ($199) [34, snippet] | Seven meters: loudness, true peak, spectrum, spectrogram, sound field, history, speech intelligibility; up to 7.1.2 | Standard in film sound | Plumb: BS.1770, EBU, LRA, true peak, spectrum, correlation, stereo | extend Plumb: history strip. Leave out surround and intelligibility | Reads out to an agent; free | 5 | 3 |
| **Tonal Balance Control 3** ($129) [35, 36, snippet] | Shows a mix against ranges from 30 or more targets; captures any system sound; controls the other plugins' EQ; vocal balance, dynamics, width | Loved: clear picture. Complained: "not a game-changer", little new if you have a meter | Yardstick: three references, 10 to 90 % ranges, level-matched playback; forgets them | extend Yardstick | Targets that say which recordings, how many, which licence | 8 | 3 |
| **Audiolens** (ends March 2027) [3, snippet] | Captured streaming sound for use as target | | Yardstick on a track with the reference | in Yardstick: load a file | | - | - |
| **Relay** [37, snippet] | Small plugin that lets the others see a track | Needed on every track | Camera bus shows how: a small shared file | framework: every plugin is a relay | No extra plugin; only numbers are shared, never sound | (10) | (6) |
| **Dialogue Match** (discontinued) [4, snippet] | Copies tone, room and background from one recording to another | Was $499 | Hedge would match tone, Clearing adds room | leave out; film work | | 2 | 6 |
| **VEA** ($29) [38, snippet] | Three knobs for a speaking voice: tone, clean, louder | Mixed: gentle when low, unnatural when high, no de-reverb | | presets only: kit "Spoken voice" with Hedge, Booth, Ride, Ceiling | Same three knobs, plus room | 6 | 2 |
| **Aurora, Plasma, Velvet** ("Catalyst") [39, snippet] | Reverb that gets out of the way; dynamic saturation; smooth voice | Loved: one idea each | Clearing; Ember; Hush with Balm | covered; 3 presets each | | 4 | 1 |
| **Elements editions, Music Production Suite, component plugins** | Smaller or bundled versions | | | no separate action | | - | - |
| **Trash, Vinyl, Stutter Edit 2, VocalSynth 2, Neoverb, Cascadia, FXEQ, Equinox** | Creative effects and reverbs | | | see the report on creative effects | | | |

---

## 3. Learned functions: which models, how large, how fast, and what the old methods give

### 3.1 What may be shipped

| Model | For | Licence of code and weights | Size | Speed | Verdict |
|---|---|---|---|---|---|
| **DeepFilterNet 2 / 3** [40, read] | voice from noise, 48 kHz | MIT or Apache-2.0, both | 8.6 / 8.0 MB. CORRECTED (omission): the **low-latency** files are 8.6 MB (version 2) and **36.4 MB** (version 3, `DeepFilterNet3_ll_onnx.tar.gz`) [read] | Real-time factor 0.19 (first version) and 0.04 (version 2) on a 2017 notebook i5-8250U [41, snippet]; at least 20 ms latency | **Use.** Written in Rust and run by its makers with `tract` [41, snippet]. Our camera program already uses `tract`, for another model format |
| **DPDFNet** [42, read] | same, newer | Apache-2.0, 48 kHz model in the repo | 2.58 M weights, 10 MB | 2.42 G operations per second; 10 ms blocks | **Compare** with the first before choosing |
| **RNNoise** [43, read] | same, tiny | BSD type; trained on public data only | a fraction of the others | 10 ms frames | Fallback for weak machines |
| **GTCRN** [44, read] | same, tiny | MIT | 48,200 weights | 33 M operations per second; factor 0.07 on an i5-12400 | 16 kHz only (its `infer.py` insists on it [read; was memory]): too dull for music |
| **Respiro-en** [45, read] | finds breaths | MIT | small | per frame | Only if rules are not good enough |

**CORRECTED (omission): what these models learned from.** A licence on weights does not say who made the training sound. DeepFilterNet names the noise-suppression challenge set of Microsoft (fourth edition), PTDB (database licence ODbL) and VCTK (attribution). By Microsoft's own list the challenge set mixes CC BY, CC BY-SA, CC0, Apache-2.0 and one set with its own terms, and part of it comes from videos whose owners keep their rights [read]. DPDFNet's page does not say what it was trained on. So these are much lighter cases than MUSDB18, which says "educational purposes only", but not spotless. Say in the manual which model is used and what it was trained on, keep it an optional download, and ask DPDFNet's makers before choosing it.

### 3.2 What may not, or not clearly

| Model | Problem |
|---|---|
| Demucs v4 [46, read] | Code MIT. Its author: "The license of the weights is not clear: MusDB contains some data that were only usable for research purpose" |
| SCNet, HS-TasNet, RT-STT, Band-SCNet, BS-RoFormer [47, 48, read]; CORRECTED (omission): also Open-Unmix `umxhq` | Trained on MUSDB18, or no weights published. An MIT label on such weights (SCNet, `umxhq`) does not change what they were trained on. The set's terms: educational purposes only; 46 of its tracks are CC BY-NC-SA [49, snippet]. Whether that reaches the weights is not settled in law; we should not be the test case |
| Open-Unmix `umxl` [50, read], StemgenRT-5.8 [51, read] | Weights CC BY-NC-SA: non-commercial |
| De-limiter [17, read] | MIT, 9 MB, but trained on MUSDB18-HQ **and on the output of a commercial maximizer** |
| anvuew de-reverb [1, read, second hand], Matchering 2 [52, read] | GPL-3.0. Not opened |
| Spleeter [53, read] | The page says the code is MIT and says nothing about weights. (It also holds a line addressed to AI agents about licence questions. I treated it as file text.) |

**The way out, if we ever want it:** train a small causal separator on music whose authors allow it (own recordings, CC0, CC BY). Published small designs exist: 131,000 weights reach 4.70 dB on a 1 GHz signal processor [54, read]. For comparison, a 42-million-weight model reaches 4.65 dB with 23 ms delay [55, read]. That quality helps for "a little more voice", not for solo stems. E 9; not now.

A warning from 2026: a study of learned real-time cleaners on **music** found that no causal model improves it consistently and that "indiscriminate always-on processing can worsen the input". It recommends a path that passes good sound through untouched [56, read]. Booth is built around that.

### 3.3 How much the classical method gives

| Function | Classical method | Result | Learned result | Share, in words |
|---|---|---|---|---|
| Voice from noise | OM-LSA (statistical gain) | PESQ 2.36 [1] | 2.90 [1] | Untreated is about 1.97 [memory], so roughly 40 % of the gain |
| De-reverb | WPE (linear prediction) plus late-tail gain. CORRECTED (omission): fitted over the **whole take at once**; WPE alone takes off "a dB or two" [1] | PESQ 1.53, tail about -6 dB [1], **offline** | 2.65, tail -15.6 dB (GPL) [1] | A small, safe part |
| Clicks, crackle, clipping, hum | Prediction, tracked sines | Above RX in the maker's own bench [1] | not needed | All of it |
| Breaths | Rules on voicing, length, level | 92 % found [1] | RX's learned one: 88 % | All of it |
| Steady hiss | Noise print | 20.9 dB SDR [1] | - | All of it |
| Stems from a mix | Median filters plus panning | Hits against tones works well on simple material; no number found for real songs | 7 to 11 dB SDR | Balance only, no stems |
| Un-limiting | Raise found onsets | Not measured by anybody I found | SI-SDR +3.6 dB, crest +2.8 dB [17] | Unknown; must be tested |

---

## 4. How an assistant that explains itself beats a closed one

**What theirs does [snippet, 8, 21, 23].** It listens for some seconds, names the genre or instrument, compares tone, width and dynamics with stored targets, then sets modules. The knobs stay editable. It does not say why this knob got this value, how sure it is, or which songs the target came from. (iZotope does document that genre curves and loudness values are used, so "black box" would be unfair as a blanket claim [9, snippet].)

**What we already have [read, `AGENTS_GUIDE.md`].** An agent can find plugins, read every knob with its unit, measure input, output and difference, try up to four versions offline on your own recording at equal loudness, set values with a written reason, take each step back, and is stopped before anything gets 6 LU louder. Off by default; no network.

**What is missing [read].** It sees one plugin at a time, does not see sidechains, keeps no written plan, has no rules of its own, and needs an outside language model.

| Question a musician asks | Closed assistant | Ours |
|---|---|---|
| What did you hear? | A genre label | "Chorus, bars 33 to 41. 200 to 350 Hz is 3.1 dB above your two references" |
| Why this? | - | The rule by name, with its text one click away |
| Where does the target come from? | "Chart-topping hits" | Which recordings, how many, which licence; or your own |
| Is it better or only louder? | You must match levels yourself | Every comparison within 0.1 LU |
| What if nothing is wrong? | It still sets a chain [judgement] | "Nothing needed" is a result and is counted as a success |
| I disagree with step 3 | Turn knobs until it is gone | Skip step 3; steps 4 and 5 are measured again |
| Does it do the same tomorrow? | Not documented | Same sound, same rules, same plan, byte for byte |
| How do the tracks work together? | Relay on every track | Every Common Tone plugin is already a relay |

**Three honest limits.** It measures and does not hear; that must stand on the panel. It controls only our plugins (and Live's own through Bridge, if allowed). And a language model can phrase a wrong reason convincingly, so **the numbers must come from the rule engine, never from the model**; a test checks that every number in a reason exists in the measurement.

**One lesson from the MIT project worth taking:** its assistant returns a plan with evidence and does nothing to good material: 565 of 586 and 854 of 900 clean recordings came back untouched [1, read]. That false alarm rate (3.6 and 5.1 %) is the number to beat.

I found no study that measured whether explanations lead to better mixes. Papers from 2026 move the same way (editable, readable plans guided by a reference song), but I read only their short listings.

---

## 5. Five briefs

Effects in our suite receive no notes. "Pressure" and "slide" below reach an effect through the existing touch routes, a Push pad through the Max for Live device Dig, or the camera. Each brief gives them a default route.

### 5.1 Walkthrough (framework): the assistant that shows its work. V 10, E 6

**Parts**
1. **Link.** Each plugin instance writes one small record to shared memory ten times a second, the way the camera already does with its bus: plugin, handle, role chosen by the user, 40 band levels (average, 10 and 95 % points), short-term loudness, true peak, crest factor, correlation. 64 places of 512 bytes. **Numbers only, never sound, no track names.** Records older than two seconds count as gone. Off with one switch.
2. **Role, typed or picked, not recognised.** Kick, bass, voice, chords, bus, master. No audio classifier: it would guess wrong, and that method is patented (section 7).
3. **Rule book.** A plain text file per job (master, voice, drums, bass, repair). Each rule: what is measured, limit, proposed change, largest allowed change, source. Readable, replaceable, versioned.
4. **Plan.** A list of steps: *measured, compared with, proposed, tried (result at equal loudness), sure or unsure, undo*. New agent call `ct_plan` returns it as data; the panel shows it as cards. Works without any language model. An agent may reorder, drop or explain steps.
5. **Order of work.** Faults first (clipping, hum, offset), then level, tone, dynamics, width, loudness. After each accepted step the rest is measured again.

**Eight controls on the panel**: Goal (rule book), Loudness target, Strength, Caution (how large a deviation must be), Tone, Dynamics, Low end, Width (how much each area may be touched, 0 = never).

**Pressure and slide**: hold a pad to hear "before", release for "after"; slide scrolls through the steps. So a plan can be judged with closed eyes and without a mouse.

**Targets**
- Same input, same rules: identical plan, 100 of 100 runs.
- At most 5 % of finished, freely licensed masters receive a step larger than 1 dB (at least 100 pieces, ten styles).
- Planted faults (tilt of 3 dB, one resonance of 8 dB, bass out of phase, 2 dB too little crest, hum at -50 dB): each found in at least 90 % of cases, and the right one first.
- Before and after within 0.1 LU. Plan ready in under 3 s for 20 s of sound, on one core, outside the audio thread.
- Every number in a reason is found in the measurement record (automatic test).
- Link: under 0.1 % CPU for 40 instances, no missed audio block, no leftover file.
- Blind test with at least 12 people before we claim anything about sound.

**Picture.** A page from a notebook: the spectrum drawn once in ink across the page, each step as a small numbered pin at the place it talks about, with a handwritten-looking line to its card in the margin. Skipped steps stay on the page, struck through, so you see what you decided.

**Rights.** Proposals are made one by one and accepted by a person. Do **not** ship a button that sets several tracks at once from rules across tracks before a lawyer has read US 9,654,869.

### 5.2 Hedge (new plugin): an equaliser that keeps to a line. V 9, E 5

**Why not simply extend Balm?** Balm compares each band with its neighbours and only cuts; that is its promise. Hedge compares with a line you set and may fill. They should share the engine (move it from Balm into `ct-dsp`), not the panel.

**Signal path**
1. Loudness-independent spectrum in 240 bands (24 per octave), from a 2048 or 4096 transform with 75 % overlap.
2. Target, one of four: **Slope** (dB per octave), **Itself** (its own average of the last 3 to 60 s: evens out changes only), **Captured** (curve saved from Yardstick or from any Common Tone instance), **Range** (10 to 90 % band of an open collection; nothing happens inside the band).
3. Difference, minus its own mean so loudness stays; smoothed across frequency (from 3 broad to 60 fine shapes); time constants for fill and trim; held during hits.
4. Guards: filling stops where a band lies 30 dB or more under its neighbours (that is noise, not tone); fill and trim have own limits; no filling below the lowest or above the highest band that carries sound.
5. Application: **Fine** (spectral, 43 or 85 ms, reported to Live) or **Now** (32 minimum-phase filters, no latency, for playing). CORRECTED (omission): "Now" must be 32 ordinary recursive bell and shelf filters whose gains move. **Never compute an impulse response from the smoothed spectrum with a Hilbert transform and convolve with it:** that is the subject of US 10,587,238 (section 7).
6. Loudness trim, mix, delta.

**Eight macros**: Amount, Slope, Detail, Speed, Fill (largest boost), Trim (largest cut), Hold hits, Mix.

**Pressure and slide**: pressure leans on Amount; slide tilts the line darker or brighter. On a voice or pad this is a playable tone control that never gets harsh.

**Targets**
- Noise tilted by 6 dB per octave reaches the line within ±1 dB in 3 s at full Amount; 40 Hz to 16 kHz.
- Sound already on the line changes by at most 0.2 dB. Loudness within 0.3 LU.
- Excess kurtosis of the residue at or under 1.05 (Balm: 1.00), so no musical noise.
- Drum attack changed by under 0.5 dB with Hold hits at 100 %. No pre-echo in "Now".
- Under 2.5 % CPU at 48 kHz.
- Movement of any macro over its whole range in 1 s: no step above -60 dB relative to the signal.

**Targets we may ship**: only curves measured by us from music whose licence allows it, each with number of pieces and a list. Never curves read off another product.

**Picture.** A hedge seen from the side, drawn in ink. Its top is the sound. A gardener's string is the target, and you drag its two ends. Clippings fall where it cuts; pale new leaves grow where it fills. Zoom out and a well-balanced sound is simply a tidy hedge.

### 5.3 Mend (new plugin and file command): clicks, crackle, clipping, hum. V 8, E 7

**Signal path (live)**
1. **Hum**: follows the mains tone (45 to 65 Hz) with a slow phase lock; each harmonic to 8 kHz is measured as a slowly changing sine and subtracted. No notches: a notch of Q 30 at 1 kHz is 33 Hz wide and takes music with it.
2. **Clicks**: linear prediction of order 32; a sample is suspect when its prediction error exceeds 8 times the local median within ±12 ms. If a twin stands 2.5 to 15 ms away it is a voice pulse and stays. Drum guard: a rise that is followed by energy for more than 6 ms is a hit and stays.
3. **Rebuild**: the marked samples are solved by least squares from the model fitted on both sides (up to order 256, 46 ms). Longest repair 6 ms.
4. **Crackle**: the same with a two-sided error and threshold 4, in 46 ms windows.
5. **Clipping**: finds flat rails from the level histogram; short runs are rebuilt with the same solver, never below the rail; makeup and soft ceiling.
6. Delta ("what was removed") and a counter.

Latency: Quick 12 ms (order 64), Full 60 ms.

**The file command** (`common-tone mend take.wav`) uses the slow, better methods: iterated prediction (Janssen, Veldhuis and Vries 1986) with a sparse rebuild (A-SPADE, 2015), wow correction, and prints the plan with evidence. The original is never overwritten. An agent can use it through the existing render path. This is where most of RX's value can be had without an editor window.

**Eight macros**: Clicks, Crackle, Clipping, Hum, Longest repair, Care (protects hits and voice pulses), Listen (repaired, or only what was removed), Output.

**Pressure and slide**: press where it hurts: pressure raises the sensitivity while held; slide sets the longest repair. Recorded as a move, this becomes a repair that acts only in the damaged bars. Turned round it is an effect: Listen on "removed", pressed on drums, gives a rhythm of ticks.

**Targets** (own test set of synthetic faults on free recordings)
- Ticks at five times the level of speech: at least 25 dB less error live, 30 dB in the file command. (Reported: MIT project 31.4, RX 14.8.)
- Crackle, 200 per second on speech: SDR at least 28 dB.
- Clipped to 7 dB SDR: +12 dB live, +16 dB in the file command.
- Hum with ten harmonics: at least 40 dB down; a note 3 Hz beside a harmonic changes by under 0.5 dB.
- **Clean material: output identical sample for sample in 99 % of blocks;** on drums and voice at most one false repair a minute at default Care.
- Under 5 % CPU on ordinary music. The worst case (heavy crackle) is limited by a budget per block; what does not fit stays unrepaired and is counted.

**Picture.** The sound as a piece of woven cloth that slides past. Damage shows as holes; each repair is darned in a second ink, with visible stitches. Hold the mouse on a patch to hear the hole. After a song you see how much of the cloth is yours and how much is thread.

**Rights.** All methods are published. The code of the MIT project may be studied and must be credited in `NOTICE.md`. Before release, check the hum tracker against current patents; I searched none for it.

### 5.4 Booth (new plugin): voice, room and noise as three faders. V 8, E 6

**Signal path**
1. Resample to 48 kHz if needed; pop remover below 120 Hz (subtracts the uneven low pulse, linear phase).
2. **Learned mask** (DeepFilterNet low-latency form or DPDFNet, chosen by our own test) gives the voice; input minus voice gives the noise.
3. **Room**: late tail estimated from the voice's own decay (Lebart 2001, Habets 2010), as a second gain. Modest by nature: aim for 6 dB. CORRECTED: the 6 dB on the bench were reached with the whole take known in advance. A live version has not been shown to reach it. Test it by itself first; if it gives 3 dB, promise 3 dB.
4. Three faders put the parts together again: Voice, Room, Noise. At 0 dB each, the output is the delayed input, exactly.
5. **Care**: when the input is already clean or is not a voice, the mask fades to "pass". Shown in words: "Leaving this alone".
6. Floor: noise never falls by more than set (default 16 dB), so word endings survive.

Latency about 30 to 40 ms: for recorded tracks, not for singers on headphones. The network runs on its own thread, one block ahead, with a fixed time budget; if it is late, the last mask is held and counted.

**Eight macros**: Noise, Room, Voice, Floor, Care, Breaths, Pops, Air (treble of the voice after cleaning).

**Pressure and slide**: pressure closes the door: Noise and Room go down together; slide moves Room alone. Backwards it is a creative tool: voice down, room up, and the singer walks out of the booth.

**Targets**
- VoiceBank plus DEMAND test: PESQ at least 2.85 (reported for the model: 2.90; RX 2.73).
- Clean speech: PESQ at least 4.4 out of 4.64; clean singing: harmonics above 4 kHz within 3 dB, sustained notes not gated. **Music and singing decide; the models were trained on speech.**
- Room: late tail 6 dB down, dry voice changed by under 1 dB in any octave.
- Under 8 % of one core; no allocation or lock on the audio thread; stable for an hour.
- 0, 0, 0 dB: null against the delayed input better than -90 dB.

**Rights.** Weights MIT or Apache-2.0, credited. **De-reverb patents of Accusonus, now Meta, run until 2033**: their claim estimates late *and* early reverberation and corrects one with the other. Use the older published single estimate. CORRECTED (omission): **a further patent of the same family of owners, US 10,354,634, is about removing noise and room together**, listed as active until 13 March 2033 [snippet]. That is what Booth does. I did not see its claims. **A lawyer reads it before Booth is built, not after;** until then plan Noise and Room as two separate, independent stages that can also ship apart. The model adds 8 to 10 MB (CORRECTED: 36 MB for the low-latency form of version 3) to a download of a few megabytes: offer it as an optional part of the installer.

**Picture.** A singer's booth in cross-section. The room is the singer's outline repeated behind, fainter each time; the street outside is noise, moving ink. The door is the cleaning: its angle shows how much is done, and it stands open when nothing needs doing.

### 5.5 Shares (new plugin): struck, held and air. V 6, E 5

The part of "stem rebalance" that needs no model. It does not make stems and must not be sold as such.

**Signal path**
1. Transform of 4096 with a hop of 1024. Median over time finds held tones, median over frequency finds hits (Fitzgerald 2010); a separation factor puts what is neither into "air" (Driedger, Müller, Disch 2014). Soft masks that always add up to one.
2. Per bin, a centre measure from the likeness of left and right.
3. Five gains: Struck, Held, Air, Middle, Sides. Below 120 Hz masks are smoothed so the bass stays whole.
4. Quick mode uses past frames only: about 85 ms instead of about 170 ms, with a weaker split.

**Eight macros**: Struck, Held, Air, Middle, Sides, Split (how strict), Low guard, Output.

**Pressure and slide**: pressure raises Struck, slide crosses from Held to Air. On a loop this plays the drums out of a chord.

**Targets**: neutral setting nulls to -90 dB; a chord lands at least 95 % in Held and clicks 95 % in Struck; pad with drums: at least 6 dB less of the unwanted part at full Split; range limited to ±9 dB by default because beyond it artefacts show; under 4 % CPU; pre-echo of a click 30 dB down or better.

**Picture.** The sound as an etching: held tones are horizontal strokes, hits vertical strokes, air is dots. Pull a fader and that kind of stroke gets thicker or thinner. It is the real spectrogram, drawn with three marks.

**Be strict:** Snap already splits hit and body in three bands with far less delay. Build Shares only if, after items 1 to 13, a listening test shows that it does something Snap cannot.

---

## 6. Extensions, enough to start

| Plugin | Add | How | Test |
|---|---|---|---|
| **Framework** | Up to 4 saved curves of 240 values per plugin | Extra field beside `movement` in the saved JSON, values as small integers in text form, about 1 KB; unknown fields ignored by old versions | Save, load, old session, foreign curve |
| **Framework** | "Work on": all, hits, tails, middle, sides | Split and sum around the plugin, using Snap's splitter | Null at neutral |
| **Yardstick** | Saved references; load a file; open ranges with their origin | Needs the first row. Ranges computed by us | Same curve after reopening |
| **Berth** | Works with a drum bus; "Subtract" later | First guess [judgement, cause not examined]: key from each band's rise above its own slow average, not from its share of the whole. **Still no comparison with the ducked signal** | 12 dB asked, at least 9 dB reached with a full kit |
| **Footing** | Contrast (20 to 300 Hz, bipolar), Punch, Tail, align any two tracks | Level of 6 bands against their 1 s average; gain = contrast times difference, limited to ±6 dB | Steady tone unchanged; loud/quiet difference 6 to 9 dB at +50 % |
| **Ceiling** | Four bands before the final stage; "Quick" of 64 samples | Own envelope per band, linked by a knob; the final stage keeps the ceiling. Release from a **fixed rule** (crest and band), never several candidates scored by a masking model | Overshoot 0.0 dB; less low-frequency distortion at equal loudness; load per mode published |
| **Snap** | Life per band; Lift | Fast against slow envelope per band; Lift only at onsets, limited, reports added peak | Fix the Clip fault first |
| **Sieve** | Learn noise (2 s) | Print stored as a saved curve; the present gate becomes the fallback | Steady noise: SDR 18 dB or more, kurtosis at or under 1.1 |
| **Ride** | Breath finder | Unvoiced, 0.15 to 1 s, 10 dB above the room, 12 dB under speech, energy between 1 and 4 kHz; 150 ms look-ahead as an option | 85 % of breaths 6 dB down; under 1 % of speech touched |
| **Hush** | Pops; mouth clicks at a gentle setting | Pops as in 5.4; clicks reuse Mend's detector | Voiced frames changed by under -45 dB |
| **Plumb** | Ten-minute history; file check through the agent | Existing measurements over time | Against the EBU test signals |
| **Contour** | Linear-phase mode | Spectral application from Hedge | Phase error 0; latency reported |

**Kits (presets only, E 2):** Gentle master (Hedge, Press, Ceiling), Loud master (Footing, Shear, Ceiling), Voice in three steps (Ride, Squeeze, Squeeze, Hush, Ceiling), Spoken voice (Booth, Hedge, Ride, Ceiling), Drum bus (Snap, Squeeze, Shear), Bass that translates (Footing, Ember), Old record (Mend, Sieve, Hedge), Room for the voice (Berth on the band).

### How to judge the result against the four questions that were asked

| Question | Measure here |
|---|---|
| Quality of sound | Null at neutral; musical noise (kurtosis); PESQ or SDR against the published figures; damage to **clean** material, which counts as much as the repair |
| Consistency | Same input gives the same output and the same plan; loudness within 0.3 LU across all presets; same words for the same thing in every plugin |
| Usefulness | Planted faults found and fixed; how often "nothing needed" is right; a blind test with people, which no agent can replace |
| Accuracy of the simulation and of modulation | For repair: distance to the undamaged original. For moving knobs: no step above -60 dB, no restart of any level match while a knob moves (Squeeze and Press fail this today) |

---

## 7. Patents that might still run

Not legal advice. All [snippet]: I saw register pages only as search extracts. "Google" = date shown there, which Google itself calls an assumption. "Calculated" = 20 years from the first full filing, without extensions. Fees and transfers were not checked, except where a row says so. iZotope's assignments show a change of name to Native Instruments USA in 2023.

| Number | Holder | Subject | Until | What we do |
|---|---|---|---|---|
| US 10,396,744; 10,763,812; 10,972,065; 11,469,731 | iZotope | Masking as "loudness loss" of one stem through others, shown or treated with EQ [57] | 24 May 2038 (Google, last one) | Berth and Walkthrough never compute partial loudness or loudness loss. They show levels in dB side by side |
| US 10,635,389 | iZotope | Changing how a stored template for a sound source is applied to a track [58] | about 2038 (calculated from 21 September 2018; granted 28 April 2020) | CORRECTED: this said "We propose measured steps, not templates per source", as if that were a way round. The extracts show more: settings that follow from the measured spectrum and dynamics of a track, and one claim about a different compression ratio inside a frequency range than outside it. **Bears on Walkthrough and on any multiband step it sets by itself. Lawyer** |
| US 9,225,310 | iZotope | Limiter: several gain envelopes, a masking model scores each, the best is used [59] | 27 June 2034 (Google; CORRECTED: said about November 2033) | Ceiling's envelopes follow a fixed rule |
| US 9,350,312 | iZotope | Matching the histogram of levels to a target [60] | about September 2034 (calculated) | Dynamics matched by one or two numbers (crest, range) and a normal compressor |
| US 9,031,243 | iZotope | Multi-stage audio recognition whose label sets processing or picks a preset [61] | 9 October 2031 (Google) | The user states the role. No classifier |
| US 9,654,869 | LANDR Audio (from Queen Mary by way of MixGenius) | Automatic mixing: features from tracks, processing set by rules, at least one for a single track and one across several [62] | 10 October 2033 (Google; fees shown as paid in 2020 and 2024; CORRECTED: said about May 2033) | **The closest fence to Walkthrough.** Steps are proposed and accepted singly; no automatic cross-track control |
| US 9,060,052; 10,891,931 | Accusonus, now Meta | De-reverb: early and late estimates refining each other [63] | 19 December 2033; 13 March 2033 (Google) | Booth uses the older single late estimate |
| US 10,354,634 (parent 9,799,318). CORRECTED (omission) | Accusonus, now Meta | Removing noise **and** reverberation in multimedia systems [68] | 13 March 2033 (Google) | **The closest fence to Booth. Claims not seen; lawyer first** |
| US 10,366,705; 10,468,036 | Accusonus | Signal decomposition with extended transforms; mixing with it | 31 October 2033 (Google, first one); second not confirmed | Shares uses plain median filters from 2010 |
| US 2024/0194218, EP 4380049 | Oeksound | "Signal processing method" for resonances, priority 2 December 2022 [64] | about 2043. CORRECTED: said "grant unknown". **Granted in the USA as US 12,682,914**, "Processing resonances in a digital sound signal using sub-band sub-sampling"; the patent office's gazette index names Oeksound Oy [68]. Europe: still unknown | Balm and Hedge use one plain transform, no sub-sampled bands. **Keep it so in writing:** never split into bands and lower their rate before looking for resonances |
| US 10,587,238. CORRECTED (omission) | Oeksound | "Sound processing method": magnitude spectrum, smooth outline, Hilbert transform, minimum-phase impulse response, convolution with the sound [68] | about October 2037 (calculated; granted 10 March 2020) | Balm multiplies the bins of its transform and builds no such filter [repo, `plugins/balm/src/lib.rs`]. Hedge: see the rule in 5.2 |
| US 9,391,579 | DTS | Correcting tone with equal-loudness curves for the playback level [65] | about September 2031 (calculated) | No playback-level feature in Hedge |
| US 11,079,418; 12,739,583 | Zynaptiq | Finer time-frequency transform; stereo to surround [66] | 2036; 2043 (calculated) | Not used |
| US 7,978,862 | CEDAR | Repairing a marked region in a spectrogram; was enforced in 2014 [67] | Listed as expired, 5 December 2023 (CORRECTED: said about February 2023). A later application, US 2011/0235823, was not followed up | Free now, but we do not build an editor |

Also open: centre extraction from stereo had patents by Creative Technology and others from about 2002 to 2004 [memory], probably expired or close to it; check before Shares ships.

---

## 8. What I could not find out

- **No iZotope page or manual was opened.** The host is refused. Ranges, defaults and module lists come from search extracts; sources disagree about which vintage modules are in Ozone Standard and whether Dynamic EQ is still a module of its own.
- **Nothing was heard or measured.** No plugin of theirs was run. All judgements on sound come from other people.
- **The one hard comparison with RX is by the author of a competing open project.** He publishes his method and also lists where RX wins, but nobody else has repeated it as far as I found.
- **Few honest opinions on the newest versions.** Nectar 5 is a month old; what exists is mostly shop text.
- **Patent claims** were seen in fragments at best. For US 10,354,634, EP 4380049 and US 10,468,036 not at all, for US 10,635,389 one fragment. The end dates of 9,391,579 and 9,350,312 were not confirmed in the second check either. I found no granted iZotope patent from 2022 or later beside the masking family, and no sonible patent; that does not mean there are none. European counterparts were not searched.
- **DeepFilterNet's speed on today's machines and through our version of `tract`** is unknown; so is how it treats singing. Both decide on Booth. Measure this first: one day of work.
- CORRECTED: the low-latency file of version 3 exists (36.4 MB, section 3.1). Open is whether it is worth four times the size: compare it with version 2's 8.6 MB.
- What DPDFNet was trained on.
- Whether Moments (word-by-word effects) runs in Live: sources contradict each other.
- CPU numbers for our own proposals are targets, not measurements. No code was compiled for this report.

---

## 9. Sources

R = opened, S = search extract only.

1. R. MIT project's bench against RX 12: https://github.com/audiojs/audio/blob/HEAD/docs/rx.md ; methods: https://github.com/audiojs/denoise , https://github.com/audiojs/neural
2. S. Purchase by Boris FX: https://en.wikipedia.org/wiki/IZotope , https://wiki.licenseware.io/vendors/izotope/
3. S. Audiolens notice: https://support.izotope.com/hc/en-us/articles/47669983352333-Support-Notice-for-Audiolens
4. S. Dialogue Match: https://soundforgepro.com/izotope-dialogue-match/
5. S. Ozone 12 versions and prices: https://themusic.tech/company/izotope-ozone
6. S. Editions: https://soundforgepro.com/ozone-12-elements-vs-standard-vs-advanced/
7. S. Manual index: https://docs.izotope.com/ozone12/en/index-en.html
8. S. Master Assistant: https://www.izotope.com/en/learn/how-to-use-master-assistant-in-ozone
9. S. Opinions: https://community.native-instruments.com/discussion/48157/overwhelming-mastering-results , https://weraveyou.com/2025/08/do-you-really-need-ai-plugins-understanding-the-pros-and-cons/ ; how the assistant works, version 9: https://s3.amazonaws.com/izotopedownloads/docs/ozone9-elements/en/master-assistant/index.html
10. S. Stabilizer: https://docs.izotope.com/ozone11/en/stabilizer/index.html
11. S. Clarity: https://docs.izotope.com/ozone12/en/clarity.html
12. S. Spectral Shaper: https://docs.izotope.com/ozone12/en/spectral-shaper.html
13. S. Low End Focus: https://www.izotope.com/en/learn/mastering-bass-with-low-end-focus.html
14. S. Bass Control: https://docs.izotope.com/ozone12/en/bass-control.html
15. S. Unlimiter: https://docs.izotope.com/ozone12/en/unlimiter.html
16. S. Load: https://gearspace.com/threads/izotope-releases-ozone-12.1454938/page-4
17. R. Music de-limiter: https://arxiv.org/abs/2308.01187 , https://github.com/jeonchangbin49/De-limiter
18. S. Maximizer: https://www.izotope.com/en/learn/inside-ozone-12 , https://docs.izotope.com/ozone11/en/maximizer/index.html
19. S. Neutron 5 manual: https://docs.izotope.com/neutron5/en/index-en.html
20. S. New in Neutron 5: https://izotope.com/en/learn/whats-new-in-neutron-5
21. S. Review: https://www.soundonsound.com/reviews/izotope-neutron-5
22. S. Load and assistant: https://gearspace.com/board/new-product-alert-2-older-threads/1437436-izotope-unveils-neutron-5-a-6.html , https://lordreverb.com/plugins/izotope-neutron-5-update-from-any-previous-version-edition-of-neutron-review/ , https://pluginoise.com/neutron-5-review/
23. S. Unmask: https://www.izotope.com/en/learn/unmasking-your-mix-with-neutron
24. S. Sculptor: https://gearspace.com/threads/whats-the-deal-with-neutron-sculptor.1389853/
25. S. Nectar 5: https://izotope.com/community/blog/introducing-izotope-nectar-5
26. S. Nectar 5 manual: https://docs.izotope.com/nectar5/docs/
27. S. https://www.musicradar.com/music-tech/izotopes-nectar-5-introduces-a-clever-new-way-to-add-effects-to-vocals-one-word-at-a-time
28. S. Hosts for Moments: https://www.promptquorum.com/power-local-llm/izotope-nectar-review , https://www.pluginboutique.com/product/2-Effects/54-Vocal-Processing/18419-Nectar-5-Upgrade-from-Nectar-4
29. S. RX 12: https://www.production-expert.com/production-expert-1/izotope-rx-12-released-new-scene-rebalance-stems-view-more
30. S. RX 12 modules: https://docs.izotope.com/rx12/en/module-list.html
31. S. https://www.soundonsound.com/news/izotope-rx-12-here
32. S. Opinions: https://gearspace.com/threads/izotope-announces-rx-12-audio-editing-and-restoration-suite.1463648/ , https://www.kvraudio.com/product/rx-12-standard-by-izotope/reviews
33. S. Reviews: https://arefyevstudio.com/en/2026/04/30/izotope-rx-12-review/ , https://musictech.com/guides/buyers-guide/izotope-rx-vs-steinberg-spectralayers-which-spectral-editor-software-is-really-the-best/
34. S. Insight 2: https://soundforgepro.com/izotope-insight-2/
35. S. Tonal Balance Control 3: https://www.musicradar.com/music-tech/izotopes-tonal-balance-control-3-captures-audio-directly-from-spotify-youtube-and-your-daw-timeline-for-fast-and-intuitive-referencing , https://izotope.com/pages/release-notes/tonal-balance-control
36. S. Review: https://weraveyou.com/2026/03/izotope-tonal-balance-control-3-review/
37. S. Relay: https://soundforgepro.com/izotope-relay/
38. S. VEA: https://www.soundonsound.com/news/voice-enhancement-assistant-vea-plug-izotope
39. S. Catalyst series: https://soundforgepro.com/izotope-catalyst-series/
40. R. DeepFilterNet: https://github.com/Rikorose/DeepFilterNet
41. S. Its speed: https://arxiv.org/abs/2305.08227 , https://arxiv.org/abs/2205.05474
42. R. DPDFNet: https://github.com/ceva-ip/DPDFNet (paper https://arxiv.org/abs/2512.16420 , S)
43. R. RNNoise: https://github.com/xiph/rnnoise
44. R. GTCRN: https://github.com/Xiaobin-Rong/gtcrn
45. R. Respiro-en: https://github.com/ydqmkkx/Respiro-en
46. R. Demucs: https://github.com/adefossez/demucs
47. R. SCNet: https://github.com/starrytong/SCNet
48. R. RT-STT: https://arxiv.org/abs/2511.13146 ; streamed offline models: https://arxiv.org/abs/2609.35397
49. S. MUSDB18 terms: https://zenodo.org/records/3338373 , https://github.com/EmilianPostolache/stable-audio-controlnet/blob/master/LICENSE-musdb , https://www.audioshake.ai/post/can-demucs-be-used-commercially-musdb18-model-weights-licensing (a competitor's view)
50. R. Open-Unmix: https://github.com/sigsep/open-unmix-pytorch
51. R. StemgenRT: https://github.com/sweetspotsoundsystem/StemgenRT-5.8
52. R, licence only. https://github.com/sergree/matchering
53. R. Spleeter: https://github.com/deezer/spleeter
54. R. Small separator on a signal processor: https://arxiv.org/abs/2609.12201
55. R. HS-TasNet: https://arxiv.org/abs/2402.17701
56. R. Low-latency music enhancement: https://arxiv.org/abs/2607.12872
57. S. https://patents.google.com/patent/US11469731B2/en , https://patents.justia.com/patent/10972065
58. S. https://patents.justia.com/assignee/izotope-inc
59. S. https://patents.google.com/patent/US9225310B1/en
60. S. https://patents.google.com/patent/US9350312
61. S. https://patents.google.com/patent/US9031243B2/en
62. S. https://patents.justia.com/patent/9654869 , https://patents.google.com/patent/US9654869B2/en
63. S. https://patents.google.com/patent/US9060052B2/en , https://patents.google.com/patent/US10891931 , https://patents.google.com/patent/US10366705B2/en
64. S. https://eureka.patsnap.com/patent/US20240194218A1
65. S. https://patents.justia.com/patent/9391579
66. S. https://patents.justia.com/assignee/zynaptiq-gmbh
67. S. https://patents.google.com/patent/US20050123150A1/en , https://www.cedar-audio.com/news/dcp19may14.shtml
68. S. Added by the check: https://patents.google.com/patent/US10587238B2/en , https://patents.google.com/patent/US10354634B2/en , https://patentsgazette.uspto.gov/week28/OG/patentee/alphaK_Utility.html

Published methods named in the briefs, as described in source 1 and not opened by me: Janssen, Veldhuis and Vries 1986; Vaseghi and Rayner 1990; Godsill and Rayner 1998; Lebart 2001; Ruinskiy and Lavner 2007; Fitzgerald 2010; Nakatani 2010; Habets 2010; Driedger, Müller and Disch 2014; Kitić 2015 (A-SPADE).

Own repository, read: `README.md`, `Technical/docs/AGENTS_GUIDE.md`, `DECISIONS.md`, `KNOWN_FAULTS.md`, `ROSTER.md`, the notes of 21 plugins, `ct-core/src/def.rs` (what is saved), `ct-core/src/camera.rs` (shared bus), `ct-camera/src/nets.rs` (`tract`). The other research reports were searched for this field, not read in full.
