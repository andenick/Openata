# 13. Legends: effects, studio machines and famous sounds

Written 28 December 2026. Two parts: (a) the machines (echo, reverb, modulation, compression, equalisers, distortion, dub desks) and (b) 102 famous sounds with a recipe for our own plugins. Builds on 02 and 04 and on the instrument reports 08, 09, 10 and 12, and does not repeat their briefs.

**Marks.** `[read]` I read the source or our own code. `[snippet]` I saw only a search result, not the page. `[memory]` my own knowledge, unchecked. `[calc]` my arithmetic. `[judgement]` my opinion. A code such as [S7] or [P2] points to section 7, where every source has its link and its mark: **S = seen only as a search result, P = paper read, R = our own earlier report or code.**

**Two warnings.** The network refused most sites that hold manuals and long articles (section 8), so most hardware figures here are `[snippet]`: good as design targets, not good enough for a claim in our documentation. And **nobody has listened to the recipes.** Every id, choice and range in them was checked by script against the plugins as they are today, but the values are starting points, not finished sounds.

---

## 1. Conclusions

1. **Most legends are already here. Players cannot find them.** Of 102 famous sounds, 90 play today: 69 have a preset that aims at them, 14 need only a preset, 7 need a rack of two or three plugins. Eight come close, three need a build, one belongs to Live. But of 60 everyday search words for these sounds, **21 find nothing** in all 2,276 presets: *909, hoover, neuro, synth brass, fm piano, phonk, talk box, french house, sub drop* and twelve more [counted]. The 587 "Essentials" in the plugins' code carry no search words at all [read, `ct-core/src/library.rs`]. **A "known sounds" index is the best value in this whole field.** Report 09 proposes the same page; section 4 below is its content.
2. **Build only one new effect: a dub desk.** Echo with several heads, a throw button, a motor you can slow down, a stepped high-pass, a spring, and feedback that sings without blowing up. Orchard cannot become this: it is designed and tested never to run away [R, orchard/NOTES.md], and dub needs the opposite.
3. **One small change in the shared code opens a whole class of sounds in all 29 note-playing plugins.** Let the built-in movement bend pitch. Today only eight of them have a `tune` control that movement can reach; Vesper, Loom, Mosaic and Bend do not. With it, sirens, hoover swoops, scoops into brass notes, alarm leads and pitch wobble work everywhere.
4. **The sampler gap is real, and one plugin should fill it.** Orchestra hit, rave stab, rave piano and stretched voices all come from a short recording that is read faster or slower. Report 09 already briefs such an instrument ("Snapshot"). This report adds what stabs need: a **chord printed into the recording**, and a **fixed-cycle stretch**. Do not build a second plugin for it.
5. **Three effects need new behaviour, not new siblings.** Orchard: pitch that climbs with each repeat. Squeeze: the rising ratio of valve limiters and the "all buttons in" plateau. Spiral: unequal stages moved by a slow lamp. Two smaller ones follow: a talk-box mode in Graft, and triggers plus audio-rate modulation in Sluice.
6. **No separate plugins for** gated reverb, plate, spring, Dimension-type chorus, optical or FET compressor, bus compressor, passive or console equaliser, valve distortion, tape machine, rotor or vocoder. Contour, Ember, Reel, Squeeze, Sway, Places, Clearing, Graft, Whirl and Drawbar have the technique. Of 20 chain settings for these machines, 11 exist and nine are missing (section 3.2).
7. **Two things we should not promise.** We have no convincing piano. And our pitch-up reverb, choirs and orchestra are synthetic: no preset text should suggest recordings.
8. **Rights are quiet here, with one trap.** Most of the machines are 35 to 85 years old and their patents have run out by age, though I could not open a register. The trap is the cinema sound that gathers thirty voices into a chord: that *sound* is a registered mark [S20]. Ours needs another chord, another curve and another name.

## 2. What to build, in order

Value is what a working musician would gain, effort is for this code base, both 1 to 10. My judgement. Rows marked * are briefed elsewhere and stand here only for their place in the order.

| # | Build | Kind | Serves | Value | Effort | Why in this place |
|---|---|---|---|---|---|---|
| 1 | **Known-sounds index**: search words on existing presets, the table in section 4 as data for the library and the agent | presets only | all 102 sounds | 9 | 2 | We own the sounds already; 21 of 60 plain search words find nothing |
| 2 | **Pitch as a target of movement** | framework | siren, hoover, scooped brass, alarms, pitch wobble, zaps | 9 | 2 | One place in the code, 29 plugins |
| 3 | **30 missing settings**: 14 presets, nine effect chains, seven racks | presets only | sections 3.2 and 4 | 8 | 2 | After 1 and 2, so that names, tags and pitch moves are right |
| 4 | **Vesper additions*** (chopped saw, pulse rate, chorus) and seven saws | extend | hoover, supersaw, gathering chord | 9 | 4 | Briefs in 08, 5.1 and 09, 5.1, plus 5.10 here. Until then Loom already plays seven-saw *chords* (No. 18): its table Daybreak ends in a full saw and Unison goes to 7 |
| 5 | **Climb in Orchard**: every repeat a step higher or lower | extend | Eventide-type echoes | 7 | 3 | The pitch shifter exists in `ct-dsp` |
| 6 | **Throw** (working name): the dub desk | new plugin | Space Echo, Echoplex, Echorec, King Tubby's and Lee Perry's rooms | 9 | 6 | The only effect legend we cannot play |
| 7 | **Laws in Squeeze**: valve and "all in", mid/side, two-speed release | extend | Fairchild, 1176, SSL | 7 | 4 | Fix the level-match fault first, or the new laws cannot be judged |
| 8 | **Snapshot*** with chord print and cycle stretch | new plugin | orchestra hit, rave stab, house piano, stretched voice | 9 | 7 | Largest gap in instruments. Brief in 09, section 5.4; additions in 5.6 here |
| 9 | **Lamp in Spiral**: unequal stages, slow lamp | extend | Uni-Vibe and its many copies | 6 | 3 | Two parameters |
| 10 | **Throw for Push alone**: throw, motor and low cut added to Ebb | Max for Live | dub on Push without a computer | 6 | 3 | Standalone Push runs no VST or AU [R1] |
| 11 | **Mouth in Graft**: talk-box mode | extend | talk box | 6 | 5 | Close enough with a vocoder until then |
| 12 | **Triggers in Sluice** | extend | Sherman type filter box | 5 | 5 | Do it together with the "howling pair" of 08, 5.3 |
| - | Anything for the machines in conclusion 6 | skip | - | - | - | Covered |

**Order inside the code.** Rows 1 to 3 change no plugin's sound. Do every new parameter before the first public release: a choice list stores its position for the host, so adding an entry later shifts old automation [R8], in VST3 even at the end of the list [CORRECTED 28 Dec 2026]. None of my briefs adds an entry to an existing list; they add new parameters only.

---

## 3. Part (a): the machines

### 3.1 What made each one loved, and where we stand

| Legend | Why people love it | Technique and numbers | What we have, what is missing | Do |
|---|---|---|---|---|
| **Roland RE-201 Space Echo** | Repeats that blur into rhythm, a spring behind them, feedback you play with your hand | Three play heads at equal distances: head 1 gives 69 to 177 ms, the others twice and three times that. Twelve switch positions: single heads, pairs, with or without spring, spring alone [S31]. Free-running loop in a chamber, so less wear and wow [S31]. Longest delay is claimed as about 600 ms, but three times 177 is 531 ms [calc] | Orchard: taps, tape colour, wobble, drive. **Missing:** heads as one switch, motor inertia, spring in the box, singing feedback | Throw |
| **Echoplex** | Thick repeats, a preamp people leave on without echo, sliding the head for swoops | The record head moves, the tape runs at about 8 inches per second. Delay wanders in a pattern from the capstan and the pinch wheel, plus noise [S32] | Orchard "Tape slide" glides. Preamp alone: Reel (3.2). **Missing:** two-part wobble | Throw |
| **Binson Echorec** | Clean, drum-like patterns that turn one note into a rhythm | Magnetic drum, four heads near 75, 150, 225 and 300 ms (another source: 74, 148, 222, 296), twelve combinations, three modes: echo, repeat, swell [S33] | Orchard plays the pattern exactly (3.2). "Swell" (feedback from several heads at once) is missing | preset; swell in Throw |
| **EMT 140 plate** | Dense at once, never sounds like a room, sits around a voice | Steel sheet of 1 by 2 m hung in a frame, driven at the middle, damping plate at a distance sets the decay. 1957, stereo from 1961 [S34]. Response is smooth and noise-like [P9]. Thickness 0.5 mm, decay 1 to 5 s [memory] | Places "Steel plate", also Clearing | preset |
| **Spring tanks** | Splash and drip | Two or three springs, first echo at 33, 37 and 41 ms, decay 1.75 to 4 s [S35]. Usable band about 100 Hz to 4 kHz [P10]. High and low parts arrive at different times, so an echo becomes a chirp [P9] | Places "Spring tank": two loops through 64 stretched allpasses [R, places/NOTES.md]. Works. No kick to the box (a hit on the spring itself) | preset; reuse in Throw |
| **Lexicon 224** | Big, soft, slightly moving halls that stay behind the music | 1978. 20 kHz sampling, 12-bit converters with gain ranging for about 16 bits of range, separate bass and mid decay (0.6 to 70 s) with crossover [S36] | Clearing: 32-line network, bass decay, motion. Band limit by its High cut. **Missing:** nothing a musician would name | preset |
| **Lexicon 480L** | Reverb that never settles into one tone | "Random" programs move the delays: Spin is the rate, Wander the amount. Shape and Spread draw how the energy builds up [S37] | Clearing Motion; Places Build. No separate rate | preset |
| **AMS RMX16 and gated drums** | A huge room that stops dead | Phil Collins's drums on "Intruder" at the Townhouse: room microphones through the desk's talkback compressor, then a gate [S30]. The echo is *not* exponential, so a normal feedback network cannot make it; cutting a noise-like response does it directly. 1,500 to 2,000 pulses per second already sound smooth, and density may fall to 500 [P2] | Places Cut-off and Build do exactly this. Presets "Gated cathedral toms", Rudiment "Eighties wide screen" | done |
| **Roland Dimension D** | Wide without wobble, four buttons, no thinking | Four modes from soft to strong [S38]. Two delay lines moved in opposite directions, crossed over inverted, with a noise reducer around them [memory] | Sway "Space": opposite sweeps, each side gets the other inverted at 70 % [R, sway/NOTES.md] | four presets named by strength |
| **EHX Small Stone** | One knob, deep and chewy | Four equal first-order stages. The Colour switch adds feedback, makes the sweep deeper **and** slower: 2.28, 0.625, 0.086 Hz become 1.4, 0.38, 0.056 Hz at the same knob positions [P4]. One extra sample of delay in the feedback is audible, so solve the loop [P4] | Spiral with 4 stages. Presets must lower Rate when they raise Feedback | preset |
| **Mu-Tron Bi-Phase** | Two phasers that talk to each other | Two units of six stages, in series or parallel, each with its own sweep [S39] | Two Spirals in a rack | rack |
| **Uni-Vibe** | A throb, not a sweep | Four stages with **very different** capacitors: 15 nF, 220 nF, 470 pF, 4.7 nF; a lamp surrounded by light cells, slow to respond [S29] | Spiral has equal stages only | Lamp in Spiral |
| **Eventide H910, H949** | Pitch and time come apart: spirals, thick snares, wide voices | Shift of up to an octave each way, delay, feedback through both. "Anti-feedback" wobbles the pitch by a few cents [S27] | Twin: up to 50 cents, no feedback. Skew climbs in hertz, so it leaves the scale. Cloudbank climbs in semitones (preset "Rising trail") but smears the attack | Climb in Orchard |
| **Teletronix LA-2A** | You turn one knob and it is right | Average attack 10 ms. Release in two stages: 60 ms, then 0.5 to 5 s, longer after heavy use [P7] | Squeeze at Character 50 %, Release auto | preset |
| **UREI 1176** | Grabs a voice and holds it in front; with all buttons in, a room explodes | Attack 20 to 800 µs, release 50 ms to 1.1 s, ratios 4, 8, 12, 20 [R4]. All buttons: ratio between 12 and 20, the bias point shifts, distortion climbs, effect depends on the source [S28] | Squeeze at Character 100 %. **Missing:** the plateau and bias shift of all buttons | Laws in Squeeze |
| **Fairchild 670** | Tight and round at once, for a whole mix | Ratio grows with depth, from about 2:1 to 30:1. Six time settings: 0.2 or 0.4 ms attack, release 0.3, 0.8, 2 and 5 s, and two that depend on the music (up to 10 s and more). Can work on middle and side [S40]; sources disagree on the attack of position 4 | Squeeze: fixed ratio, no middle and side | Laws in Squeeze |
| **SSL bus compressor** | Glue | Ratio 2, 4, 10; attack 0.1 to 30 ms; release 0.1 to 1.6 s or auto. The knee gets wider or narrower with threshold and ratio; a detector that switches between two time constants fits it best [P3]. Auto release is a fast and a slow capacitor in a row, so long peaks recover slowly [S41] | Squeeze, Character 0 %, Auto release. Whether ours has the slow second stage is not measured | preset; second stage with Laws |
| **Pultec EQP-1A** | Boost and cut the same low note: fuller and tighter | 20, 30, 60, 100 Hz; boost to 13.5 dB, cut to 17.5 dB. The two curves are not mirror images, so together they lift the bass and dip just above it [S42] | Contour draws that sum with two bands (3.2) | preset |
| **Neve 1073** | Drums and voices step forward with coarse settings | Low shelf 35, 60, 110, 220 Hz, ±16 dB; middle 360 Hz to 7.2 kHz, ±18 dB, fixed width; high shelf 12 kHz; high-pass 18 dB per octave. Second and third harmonic about equal [S43] | Contour (cuts are 12 or 24 dB) into Ember Iron | preset |
| **Culture Vulture** | From warmth to ruin on one knob | Bias of the second valve set by hand, a switch for even or odd harmonics; starved is thin, over-fed is fat [S44] | Ember Tube with Bias | preset |
| **Tape machines** | Round peaks, firm lows, small instability | Hysteresis, then a moving delay, then noise. At 7.5 inches per second the delay moves by only 0.25 to 1 ms, partly regular, partly random. Much of the distortion comes from the amplifiers, not the tape [P8]. [CORRECTED 28 Dec 2026, limits added: these figures are read off graphs of *one* home machine, an Akai 4000D. "1 to 50 Hz" is the width of the graph, set by 100 measurements a second, not a finding about where the wobble ends] | Reel. Its flutter rate (9 Hz) lies inside the measured range; its wow rate (0.7 Hz) lies just below it, so the paper neither supports nor contradicts it [CORRECTED 28 Dec 2026: was "both lie inside"] | preset |
| **Talk box** | A synth that sings with a real mouth | A driver pushes the sound through a tube into the mouth; a microphone picks it up. From 1939 with throat microphones, in its present form since about 1964 and 1971 to 1973 [S21] | Graft with 40 bands is close; it lacks the few strong, narrow mouth resonances | Mouth in Graft |
| **Sherman Filterbank** | Any loop becomes an animal | Two filters from series to parallel in one turn, modulated at audio rate by the input or another signal, ring modulation, envelopes that trigger from the input, eleven fixed harmonic ratios between the filters, pitch tracking [S45] | Sluice: two filters, drive, sidechain follower, LFO to 20 Hz. **Missing:** audio rate, triggered envelope, ratios, tracking | Triggers in Sluice |
| **Dub desks** | The mixer as an instrument | King Tubby's "big knob": a passive high-pass, 18 dB per octave, ten or eleven steps from 70 Hz to 7.5 kHz. Mutes, throws into tape echo and spring. Lee Perry: echo unit, spring, phaser, and tape bounced over and over; the echo unit also served as a plain preamp [S11] | Echo and spring as presets and as the kit "Echo yard". No throw, no stepped high-pass, no motor | Throw |

### 3.2 Twenty settings for the machine room

Write the nine marked **no** as presets, or as racks where there are two plugins. The others are the plain textbook version beside a preset we have. Names must follow the preset guide: no maker, no model.

| Machine type | Set it like this | Do we have a preset? |
|---|---|---|
| Three-head tape echo, heads 1 and 3 | **Orchard** free on, free_time 120, steps 3, tap_1 1, tap_2 0, tap_3 0.8, character Tape, feedback 0.55, tone -0.25, wobble 0.35, drive 6, ping_pong 0, mix 0.35 → **Places** place_a Spring tank, mix 0.2, low_cut 200 | **no** |
| Drum echo, four even heads | **Orchard** free on, free_time 75, steps 4, tap_1 1, tap_2 0.8, tap_3 0.6, tap_4 0.7, character Tape, feedback 0.45, tone -0.1, wobble 0.15, ping_pong 0, mix 0.3 | **no** |
| Preamp only, no echo | **Reel** drive 9, speed 7.5 ips, tape Vintage, wow 0, flutter 0, bump 1.2 | **no** |
| Steel plate | **Places** place_a Steel plate, decay 1, size 1, pre_delay 10, low_cut 180, mix 0.25 | Places "Plate with a dark edge"; Clearing "Snare plate" |
| Combo spring | **Places** place_a Spring tank, decay 0.9, tone 0.1, low_cut 200, mix 0.3 | Places "Surf spring" |
| Early digital hall | **Clearing** decay 3.8, size 0.8, bass_decay 1.4, high_cut 9000, low_cut 60, motion 0.7, early 0.3, pre_delay 24, mix 0.35 → **Keepsake** noise 0, wobble 0, drive 0, bits 0.12, bits_style -1, space 0, age 0, mix 0.5 | **no** |
| Late-1980s random hall | **Clearing** decay 2.8, size 0.7, motion 0.85, damping 0.35, high_cut 15000, early 0.5, pre_delay 20, mix 0.3 | **no** |
| Non-linear reverb | **Places** place_a Concert hall, cut_off 260, build 40, decay 5, mix 0.4 | Places "Gated plate snare"; Places "Gated cathedral toms" |
| Wide chorus, buttons 1 to 4 | **Sway** voice Space, rate 0.25, depth 0.2, mix 0.35, keep_below 150 | Sway "Wide but still" |
| Four-stage phaser | **Spiral** motion Swing, stages 4, rate 0.4, depth 0.7, feedback 0, mix 0.5 | Spiral "Slow four" |
| Envelope filter funk | **Sluice** type_a Low-pass 12, type_b Band-pass, morph 0.5, cutoff 350, resonance 0.6, envelope 0.7, env_attack 6, env_release 180, lfo_depth 0, drive 3 | Sluice "Funk quack" |
| Micro-pitch double | **Twin** voices 2, detune 9, delay 14, drift 0.05, mix 0.35 | Twin "Wide lead vocal" |
| Optical leveller | **Squeeze** threshold -28, ratio 3.5, attack 10, release 300, character 0.5, auto_release on, detector Average, knee 12, colour 0.8 | Squeeze "Vocal in a dense mix" |
| FET limiter | **Squeeze** threshold -24, ratio 8, attack 0.3, release 80, character 1, colour 1.2 | Squeeze "Rap pinned to the front" |
| Console bus glue | **Squeeze** threshold -18, ratio 4, attack 10, release 100, auto_release on, character 0, knee 6, low_cut 60 | Squeeze "Mix glue" |
| Passive boost and cut | **Contour** low_type Low shelf, low_freq 60, low_gain 6, low_q 0.5, lowmid_type Bell, lowmid_freq 280, lowmid_gain -3.5, lowmid_q 0.6, high_type Bell, high_freq 9000, high_gain 4, high_q 0.5 → **Ember** character Tube, drive 3, bias 0.1 | **no** |
| British console channel | **Contour** low_type Low shelf, low_freq 110, low_gain 4, highmid_type Bell, highmid_freq 3200, highmid_gain 3, highmid_q 0.9, high_type High shelf, high_freq 12000, high_gain 3 → **Ember** character Iron, drive 5 | **no** |
| Valve distortion, even or odd | **Ember** character Tube, drive 18, bias 0.7 | **no** |
| Two-inch tape on drums | **Reel** drive 8, speed 15 ips, tape Studio, bump 1.2, wow 0, flutter 0 | Reel "Drum bus print" |
| Feeding filter box | **Sluice** type_a Low-pass 24, type_b High-pass 12, morph 0.35, offset 12, cutoff 600, resonance 0.75, drive 24, envelope 0.6, lfo_depth 0.2, lfo_rate 8, lfo_sync off | **no** |

"Wide but still" is one strength of four. For all four use depth 0.2, 0.35, 0.5, 0.7 and mix 0.35, 0.45, 0.5, 0.6 [judgement].

---

## 4. Part (b): 102 famous sounds and how to play them

**How to use the table.** "Set it like this" holds parameter ids and plain values as in `presets.json`: percentages are 0 to 1, times are ms, frequencies Hz. "Move" is the built-in movement: a source, the parameter, and the depth as a share of the knob's travel. An arrow means the next plugin in the chain. Every id, choice and range, and every preset name quoted, was checked by script against the repository on 28 December 2026 with no error left. The state column:

| State | Count | Meaning |
|---|---|---|
| Preset exists | 69 | The named preset aims at this sound, judging by its description. Add search words. Our recipe is the plain textbook version, for comparison |
| Plays now | 14 | Write a preset from the recipe. The first plugin carries the sound, any second one is finish |
| Plays now, as a rack | 7 | Two or three plugins, all needed |
| Nearly | 8 | Close, but someone who knows the sound will hear the difference named |
| Needs a build | 3 | Hoover, orchestra hit, gathering chord |
| Live has it | 1 | Leave it |


#### Basses

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 1 | Reese, as first made (1988) | Two phase-distorted saws a few cents apart. The slow beating between them is the whole movement; no filter sweep [S1] | **Bend** shape_a Saw, shape_b Saw, blend 0.5, detune 16, distortion 0.8, resonance 0, sweep 0, chorus 0, width 0.15, sustain 1, release 90, mode Legato, glide 60 | **Plays now**. Play below C3. This is the true lineage: the first one came from a phase-distortion synth, not from analogue saws. |
| 2 | Reese, drum and bass type | Detuned saws, slow notch moving through them, then distortion, mono below 120 Hz [S1] | **Vesper** wave_1 Saw, wave_2 Saw, mix 0.5, detune 24, drift 0.5, cutoff 900, env 0, resonance 0.1, sustain 1, release 120, voices Solo, width 0, sub 0.35 → **Spiral** motion Swing, stages 6, rate 0.12, depth 0.7, feedback 0.3, centre 700, keep_below 120, mix 0.5 | **Plays now, as a rack**. Related: Sluice "Reese under ice"; Ember "Reese with teeth". Finish with the Ember preset. |
| 3 | Growl or neuro bass | Wavetable of a saw with moving notches, position and warp driven in opposite directions, then a vowel filter and heavy level control [judgement] | **Loom** table Tide, position 0.4, warp_type Ripple, warp 0.35, unison 3, detune 9, cutoff 2600, drive 14, sub 0.4, filter_env 0, sustain 1, spread 0.3, space 0 / Move: Triangle 1/4 dotted to `position` 0.4; Sine 1/8 to `warp` 0.25 → **Sluice** type_a Vowel, type_b Notch, morph 0.25, cutoff 900, resonance 0.45, drive 8, envelope 0, lfo_depth 0 | **Plays now, as a rack**. Related: Sluice "Growl above, clean below"; Loom "Root growl". |
| 4 | Acid line, saw | One saw, resonant low-pass, fast filter envelope, accents that add up, slides on tied notes, overdrive [R4] | **Nettle** wave 0, cutoff 300, resonance 0.82, env 42, decay 260, accent 0.85, slide_time 65, drive 14, sustain 0.4 | **Preset exists**. Nettle "Rubber line"; Nettle "Accents do the climbing". Notes from the Max device Acidline. |
| 5 | Acid line, square | The same with a square: hollow, rounder, sits lower [R4] | **Nettle** wave 1, cutoff 380, resonance 0.78, env 36, decay 320, accent 0.8, drive 9 | **Preset exists**. Nettle "Hollow square"; Nettle "Square and sour". |
| 6 | Solid FM bass (house and pop, 1987 on) | Operators at 1:1 and 1:0.5, one of them feeding itself for the snap, very short modulation envelope, no filter [S2] | **Sextet** voice Round bass, mode Mono, brightness 0.6, feedback 0.65, fade 0.5, length 0.6, dynamics 0.5, width 0, chorus 0 | **Preset exists**. Mosaic "Solid operator bass"; Sextet "Rubber line". |
| 7 | House organ bass | Percussive drawbar organ, sub octave and fifth, short release, no rotor [S3] | **Drawbar** bar_16 8, bar_5_1_3 6, bar_8 8, bar_4 0, bar_2_2_3 0, bar_2 0, bar_1_3_5 0, bar_1_1_3 0, bar_1 0, percussion 1, perc_tone Third, perc_decay 140, click 0.6, rotor Brake, vibrato Off, drive 6 | **Preset exists**. Drawbar "Two-step organ bass"; Sextet "House organ stab bass". |
| 8 | Slap and pop FM bass | High-ratio pluck over a round body, bright only for the first 30 ms [S2] | **Sextet** voice Wire pluck, mode Mono, brightness 0.75, harmonics 0.2, fade 0.4, length 0.7, dynamics 0.8, width 0, chorus 0 | **Preset exists**. Sextet "Slap and pop". |
| 9 | Fat three-oscillator funk bass | Two or three oscillators near unison, 24 dB ladder, medium-fast filter decay, short glide [memory] | **Vesper** wave_1 Saw, wave_2 Pulse, pitch_2 0, detune 7, mix 0.45, sub 0.5, cutoff 260, resonance 0.25, env 0.5, filter_attack 2, filter_decay 280, filter_sustain 0.12, drive 11, voices Solo, glide 55, release 90 | **Preset exists**. Vesper "Round bottom bass". |
| 10 | 808 sub, long | Sine with a small pitch drop at the start, 1 to 3 s decay, light saturation so small speakers hear it [R4] | **Thud** tune 32.703, key_follow 1, punch 9, sweep 18, decay 1900, click 0.15, drive 10, tone 3000, gate off | **Preset exists**. Thud "808 bass"; Thud "808 heard on phones". |
| 11 | Drill slide 808 | Mono, overlapping notes glide without a new attack, 60 to 120 ms or longer [S4] | **Thud** tune 32.703, key_follow 1, punch 8, sweep 30, decay 3000, glide 110, gate on, drive 9 | **Preset exists**. Thud "Drill slide"; Thud "Slow portamento". |
| 12 | Amapiano log drum | Low sine carrier, fast modulation burst, 1 to 5 ms pitch drop, glide between notes, clipping [S5] | **Sextet** voice Round bass, mode Legato, glide 45, brightness 0.5, harmonics -0.3, fade 0.35, length 0.5, feedback 0.25, dynamics 0.8, width 0, chorus 0 → **Ember** character Tube, drive 12, clean_below 60 | **Preset exists**. Satchel "Log drum lane". 110 to 115 bpm. |
| 13 | Wobble (dubstep) | Mono square or saw, low-pass moved by a tempo LFO that changes division [S6] | **Vesper** voices Solo x 4, wave_1 Saw, wave_2 Pulse, pitch_2 -12, detune 12, cutoff 320, resonance 0.35, env 0, sustain 1, drive 12, sub 0.4, width 0.2 / Move: Sine 1/4 triplet to `cutoff` 0.24 | **Preset exists**. Vesper "Wobble in threes"; Tracer "Wobble bass". Give each bar its own division with the step row. |
| 14 | Talking bass | Saw or pulse through two moving formants, mouth shape on an LFO or on pressure [judgement] | **Mosaic** engine Mouth, structure 0.2, brightness 0.55, texture 0.05, sub 0.6, voices Mono, sustain 1, snap 0, release 80, press_to Structure, press 0.8 / Move: Sine 1/8 to `structure` 0.35 | **Preset exists**. Loom "Yawning bass"; Sluice "Talking bass". |
| 15 | Donk (bounce, hard house) | Short hollow FM knock on the off-beat: pure carrier, one modulator, both gone in 150 ms [memory] | **Sextet** voice Wood mallet, mode Mono, brightness 0.8, harmonics -0.4, feedback 0, fade 0.3, length 0.25, width 0, chorus 0, release 0.3 | **Nearly**. No source found for how the first ones were made. |
| 16 | Two-step sub | Sine, 5 ms attack, no movement, gap left for the kick [memory] | **Thud** tune 32.703, key_follow 1, punch 0, sweep 4, decay 4000, click 0, drive 3, gate on, glide 30 | **Preset exists**. Thud "Plain sub line"; Nettle "Sub under everything". |
| 17 | Italo or synthwave octave bass | Saw and pulse, sixteenths jumping an octave, tight filter decay [memory] | **Vesper** voices Solo, wave_1 Saw, wave_2 Pulse, detune 6, cutoff 420, env 0.42, filter_decay 160, filter_sustain 0, sustain 0.4, decay 220, release 60, drive 6 | **Preset exists**. Satchel "Night drive octaves"; Pixel "Jumping octave bass". |

#### Leads

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 18 | Supersaw lead | Seven free-running saws, centre one in tune, six at fixed uneven distances, high-pass on the sum [S7] | **Loom** table Daybreak, position 0.95, unison 7, detune 19, spread 1, cutoff 14000, filter_env 0, motion 0, env_position 0, sub 0, sustain 0.8, space 0.25 | **Preset exists**. Loom "Seven strands"; Mosaic "Swarm wall". Contour high-pass at 120 Hz after it. The measured seven-saw spacing sits unused in ct-dsp::SuperSaw. |
| 19 | Hoover (1991 rave) | Saw with pulse-width gaps cut into it, fast width LFO, copies an octave apart, chorus, and a pitch fall or rise on every note [S8] | **Vesper** voices Solo x 4, wave_1 Saw + pulse, wave_2 Saw + pulse, pitch_2 -12, detune 26, pulse_width 0.5, pulse_motion 0.5, cutoff 9000, env 0, sustain 1, glide 90, sub 0.3, width 0.9 / Move: Triangle 5.2 Hz to `pulse_width` 0.32 → **Sway** voice Chorus, rate 0.8, depth 0.8, mix 0.5 | **Needs a build**. Everything but the pitch swoop is there. Needs pitch as a movement target (5.1); the chopped saw of report 08 makes it exact. |
| 20 | Dub siren | One square or triangle whose pitch is moved by a slow second oscillator, straight into the echo [S9] | **Nettle** wave 1, cutoff 3000, resonance 0.1, env 0, accent 0, sustain 1, drive 6, release 40 / Move: Square 3.2 Hz to `tune` 0.13; wheel to `tune` 0.25 → **Orchard** time 1/8D, character Tape, feedback 0.8, tone -0.3, mix 0.5 | **Plays now**. Depth .13 is about 6 semitones each way. Change the LFO to Sine or Saw down for the other two classic sirens. |
| 21 | West-coast whistle | One saw or sine, mono, legato, about 100 ms glide, vibrato, high register [S10] | **Vesper** voices Solo, wave_1 Saw, mix 0, filter_type Band 12 dB, cutoff 1046.5, key_follow 1, resonance 0.96, env 0, glide 110, sustain 1 | **Preset exists**. Vesper "West side whistle". |
| 22 | Sync lead | Second oscillator forced to restart by the first while its pitch falls [R4] | **Vesper** voices Solo x 4, sync on, mix 0.85, pitch_2 7, pitch_sweep 0.6, filter_decay 700, filter_sustain 0.1, cutoff 7000, env 0.2, detune 8, drive 9 | **Preset exists**. Vesper "Tearing sync lead"; Loom "Hard edge". |
| 23 | Glide lead with a voice in it (theremin) | Near-sine, continuous pitch, vibrato and volume by hand [memory] | **Wand** tone 0.15, voice 0.2, vibrato 45, glide 180, press_to Volume, press 0.9 | **Preset exists**. Wand "Old theremin". |
| 24 | Crying ladder solo | Two or three saws, slow glide, resonance near singing, key-followed [memory] | **Vesper** voices Solo, wave_1 Saw, wave_2 Saw, detune 6, cutoff 1400, resonance 0.45, env 0.3, filter_attack 20, filter_decay 900, filter_sustain 0.5, key_follow 0.7, glide 120, drive 10, press_to Vibrato, press 0.6 | **Preset exists**. Vesper "Crying solo line". |
| 25 | Screech (hard dance) | Saw through a very resonant filter, distortion after it, a second filter after that [judgement] | **Nettle** wave 0.15, cutoff 900, resonance 0.95, env 30, decay 500, drive 30, sustain 0.9 / Move: envelope 5/220 ms to `tune` 0.25 → **Ember** character Fuzz, drive 18, focus 0.3 | **Plays now**. Related: Nettle "Warehouse". The envelope bends the pitch 12 semitones down into the note. |
| 26 | Big-room lead | Supersaw plus sine an octave down, short attack, large hall, all of it ducked by the kick [judgement] | **Vesper** voices Solo x 12, wave_1 Saw, wave_2 Saw, detune 24, cutoff 11000, env 0, sustain 0.9, sub 0.25, width 1 → **Clearing** decay 3.2, size 0.7, pre_delay 25, mix 0.3, duck 9 → **Pump** amount 0.7, length 0.8 | **Plays now, as a rack**. Related: Vesper "Solo of twelve"; Orchard "Big room lead". |
| 27 | Chip pulse lead | Pulse wave at 12.5 or 25 % width, 60 Hz steps, delayed vibrato [memory] | **Pixel** voice Pulse, shape 0.12, stepped on, vibrato 0.3, vibrato_speed 6.5, sustain 0.8, echo 0.3, echo_time 1/8D | **Preset exists**. Pixel "Hero theme"; Pixel "Needle lead". |
| 28 | Chip arpeggio chord | One voice runs through a chord 30 to 60 times a second [memory] | **Pixel** voice Pulse, shape 0.5, arp Minor, arp_speed 60 Hz, sustain 0.7 | **Preset exists**. Pixel "One-finger chords". |
| 29 | Rave alarm lead | Two notes an octave or fifth apart alternating in eighths, saw, wide open [judgement] | **Nettle** wave 0.2, cutoff 6000, resonance 0.2, env 0, accent 0, sustain 1, drive 12 / Move: steps [0, 1] at 1/8 to `tune` 0.25 → **Sway** voice Chorus, rate 0.6, depth 0.7, mix 0.5 | **Plays now**. Depth .25 is an octave, .146 a fifth. Wider versions on Vesper or Loom need 5.1. |

#### Chords and stabs

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 30 | Reggae and dub stab | Short organ or pulse chord on the off-beat, high-passed, then thrown into a dark echo and a spring [S11] | **Drawbar** bar_16 0, bar_5_1_3 0, bar_8 8, bar_4 6, bar_2_2_3 0, bar_2 0, bar_1_3_5 0, bar_1_1_3 0, bar_1 0, percussion 0.6, release 20, rotor Slow → **Orchard** time 1/8D, character Tape, tone -0.4, low_cut 300, feedback 0.6, mix 0.3 → **Places** place_a Spring tank, mix 0.25, low_cut 300 | **Preset exists**. Drawbar "Offbeat bubble"; Drawbar "Dub chop"; Orchard "Dub chamber". Kit Echo yard. |
| 31 | Dub techno chord | One key, minor chord in parallel, low-pass that opens late, long dotted echo that gets darker [S12] | **Mosaic** engine Chord, structure 0.375, brightness 0.3, texture 0.3, snap 0.45, snap_time 260, attack 4, decay 420, sustain 0, release 300, space 0.2 / Move: Drift 4 bars to `brightness` 0.18 → **Orchard** time 1/8D, steps 1, character Tape, feedback 0.78, tone -0.35, wobble 0.3, mix 0.45 → **Clearing** decay 5, damping 0.6, mix 0.25 | **Preset exists**. Mosaic "One-finger dusk chord"; Sluice "Dub chord stab". |
| 32 | Rave stab (sampled minor chord) | One recorded chord moved in parallel over the keys: higher notes are shorter and brighter, 12-bit edge, filter open [S13] | **Mosaic** engine Chord, structure 0.375, brightness 0.85, texture 0.6, snap 0.1, attack 1, sustain 1, release 30, voices Mono, width 0.3 → **Keepsake** noise 0, wobble 0, drive 0.35, bits 0.4, smooth off, space 0.25, age 0 | **Nearly**. Related: Drawbar "Rave chord". Pitch, chord and grit are right; time does not shrink with pitch. Snapshot (5.6) does it. |
| 33 | Orchestra hit | Full chord over four octaves, brass and strings, timpani and cymbal, cut to 0.4 s and sampled low [S14] | **Rosin** play Chords, players 4, bite 0.8, attack 4, release 120, speed 0.9, force 0.7, room 0.5 → **Reed** instrument Brass, play Chords, players 3, blare 0.9, attack 6, release 90, breath 0.9 → **Rudiment** tune -4, length 1.4, punch 0.9, room 0.5 | **Needs a build**. Playable today as an Instrument Rack, but it does not sound like one object. Snapshot (5.6). |
| 34 | Minor-seventh parallel chord (Detroit, deep house) | 0 3 7 10 held as one key, soft saw or string tone, slow phaser [judgement] | **Mosaic** engine Chord, structure 0.625, brightness 0.45, texture 0.4, snap 0.2, attack 6, decay 1200, sustain 0.4, release 250 → **Spiral** motion Swing, stages 4, rate 0.15, feedback 0.35, mix 0.5 | **Plays now**. Related: Mosaic "Chord changes its mind". Or the Max device One Key before any synth, which keeps to the scale instead. |
| 35 | Trance pluck | One to three saws, closed filter, 150 ms filter envelope, no sustain, dotted-eighth delay [S15] | **Vesper** wave_1 Saw, wave_2 Saw, detune 14, cutoff 420, env 0.62, filter_decay 170, filter_sustain 0, decay 380, sustain 0, release 200, resonance 0.2, voices 6 pairs → **Orchard** time 1/8D, steps 1, feedback 0.45, ping_pong 1, mix 0.35 | **Preset exists**. Mosaic "Neon pluck"; Orchard "Dotted lead". |
| 36 | Future-bass chords | Seven-voice saw chords, filter or volume wobbling in triplets, notes sliding into place [judgement] | **Loom** table Daybreak, position 0.9, unison 7, detune 22, spread 1, cutoff 2600, filter_env 0, sustain 1, glide 60 / Move: Sine 1/8 triplet to `cutoff` 0.22 → **Pump** amount 0.8, length 0.9 | **Plays now**. The pitch wobble of the style needs 5.1. |
| 37 | Big synth-brass stab (1984) | Two saws, 30 ms filter attack, second oscillator scooping up for a moment, 12 dB filter [S16] | **Vesper** wave_1 Saw, wave_2 Saw, detune 10, filter_type Low 12 dB, cutoff 1100, env 0.4, filter_attack 28, filter_decay 420, filter_sustain 0.45, attack 6, sustain 0.9, release 180, voices 6 pairs | **Preset exists**. Vesper "Evening brass"; Vesper "Short horn stab". Leave Pitch sweep at 0: it follows the filter envelope, so a held chord would stay sharp. The scoop of the original needs 5.1. |
| 38 | Garage organ stab | Drawbar chord, percussion on, 120 ms long, slight rotor [S3] | **Drawbar** bar_16 4, bar_5_1_3 0, bar_8 8, bar_4 6, bar_2_2_3 4, bar_2 0, bar_1_3_5 0, bar_1_1_3 0, bar_1 0, percussion 0.8, click 0.5, release 8, rotor Brake | **Preset exists**. Drawbar "House stab". |

#### Keys

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 39 | Rave and house piano | Bright sampled upright or synth piano, hard left hand octaves, compressed, high-passed at 150 Hz [S3] | **Zither** pick 0.75, place 0.12, decay 3500, tone 0.85, sympathy 0.2, box 0.5, course 9, twang 0.2, room 0.15, release 120 → **Squeeze** threshold -26, ratio 6, attack 12, release 90 | **Nearly**. Related: Partials "Small upright". The suite has no convincing piano. Sound designers should not promise one. |
| 40 | FM electric piano (1983) | Three pairs: detuned 1:1 bodies plus a short 14:1 tine, stronger with velocity, chorus after it [S17] | **Sextet** voice Tine keys, brightness 0.55, dynamics 0.8, chorus 0.6, width 0.8 | **Preset exists**. Sextet "Ballad keys"; Sextet "Bark on the backbeat". |
| 41 | Tine electric piano with tremolo | Tine near a pickup, bark from the pickup offset, stereo tremolo at 4 to 6 Hz [R4] | **Tine** type Tine, hardness 0.5, offset 0.75, tremolo 0.5, rate 5, stereo 1, drive 8 | **Preset exists**. Tine "Suitcase ballad". |
| 42 | Phased electric piano (1970s) | The same into four allpass stages, 0.3 Hz [P4] | **Tine** type Tine, hardness 0.35, tremolo 0, drive 4 → **Spiral** motion Swing, stages 4, rate 0.32, feedback 0, centre 700, lean 0.6, mix 0.5 | **Plays now, as a rack**. Related: Spiral "Slow four". |
| 43 | Clavinet funk | Struck string with hammer noise, two pickups out of phase, auto-wah [memory] | **Sextet** voice Wire pluck, brightness 0.7, length 0.4, dynamics 0.8, chorus 0 → **Sluice** type_a Band-pass, type_b Low-pass 12, morph 0.3, cutoff 500, resonance 0.55, envelope 0.6, lfo_depth 0, env_release 140 | **Preset exists**. Sextet "Clipped wire keys"; Sluice "Funk quack". |
| 44 | Rock and gospel organ with rotor | Nine drawbars, third-harmonic percussion, valve drive, rotor speeding up [R4] | **Drawbar** bar_16 8, bar_5_1_3 8, bar_8 8, bar_4 0, bar_2_2_3 0, bar_2 0, bar_1_3_5 0, bar_1_1_3 0, bar_1 0, percussion 0.6, drive 18, rotor Slow, press_to Rotor, press 1 | **Preset exists**. Drawbar "Broken valve"; Drawbar "Sunday shout". |
| 45 | Glassy digital bells | Carrier with a modulator at a non-integer ratio near 3.5, long decay, modulation dying first [R4] | **Sextet** voice Glass bell, brightness 0.5, fade 1.3, length 1.6, chorus 0.5, width 0.9 → **Clearing** decay 4.5, mix 0.3 | **Preset exists**. Sextet "Glass tower". |
| 46 | Tropical marimba lead | Wood bar, round, short, dry with a bright hall behind [memory] | **Sextet** voice Wood mallet, brightness 0.45, length 0.8, width 0.4 → **Clearing** decay 2.2, pre_delay 30, mix 0.25, duck 9 | **Preset exists**. Anvil "Rosewood"; Sextet "Marimba at dusk". |
| 47 | Kalimba and koto plucks | Bar clamped at one end; string plucked near the bridge with bend by pressure [memory] | **Zither** scale Hirajoshi, place 0.09, pick 0.7, decay 2600, press_to Bend, press 0.6 | **Preset exists**. Zither "Silk koto"; Sextet "Kitchen kalimba". |
| 48 | Toy and music-box bells | High bar partials, uneven tuning, close room [memory] | **Anvil** shape 0.3, hardness 0.8, bright 0.7, decay 900, stretch 0.1, box 0.5 | **Preset exists**. Tine "Music box"; Anvil "Tiny glockenspiel". |

#### Pads and strings

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 49 | String machine | Divide-down saws, slow attack, three-phase ensemble at 0.6 and 6 Hz, phaser optional [R4] | **Hearth** low 0.3, middle 0.8, high 0.6, attack 180, release 1100, ensemble 0.85, phaser 0.35 | **Preset exists**. Hearth "Disco answer line"; Sway "String machine". |
| 50 | Pulse-width strings | Two pulses, each width swaying at its own rate, slow filter, chorus [memory] | **Vesper** wave_1 Pulse, wave_2 Pulse, pulse_width 0.45, pulse_motion 0.85, detune 9, cutoff 1500, env 0.15, attack 350, release 1400, voices 6 pairs, width 1 → **Sway** voice Chorus, rate 0.5, mix 0.5 | **Preset exists**. Vesper "Wide open strings". |
| 51 | Sci-fi brass swell (1982) | Two saw layers, slow filter attack opened by finger pressure, ribbon falls, long digital hall [S18] | **Vesper** wave_1 Saw, wave_2 Pulse, pulse_width 0.4, pulse_motion 0.4, detune 12, cutoff 450, resonance 0.15, env 0.35, filter_attack 700, filter_decay 2500, filter_sustain 0.6, attack 120, release 1800, voices 6 pairs, press_to Brightness, press 0.85, slide_to Vibrato, slide 0.5 → **Clearing** decay 6.5, size 0.85, pre_delay 30, motion 0.5, high_cut 9000, mix 0.4 | **Preset exists**. Vesper "Lean on the brass"; Compass "Film brass at dawn". |
| 52 | Tape-choir pad | Voices recorded one note at a time: 8 s limit, flutter per key, top gone above 8 kHz [memory] | **Vowel** singers 4, breath 0.35, tongue 0.3, mouth 0.6, attack 90, looseness 0.6, vibrato 15 → **Reel** speed 7.5 ips, tape Vintage, wow 18, flutter 14, age 0.4, drive 6 | **Plays now, as a rack**. Related: Keepsake "Choir on old film"; Mist "Choir on a string". |
| 53 | Vocoder-ensemble choir | String and voice formants through a three-line ensemble [S19] | **Vowel** singers 4, tongue 0.15, mouth 0.7, breath 0.15, attack 60, release 700 → **Sway** voice Ensemble, depth 0.7, mix 0.7 | **Plays now, as a rack**. Related: Vowel "Evening choir". |
| 54 | Wavetable sweep pad | Slow scan through a table, voices detuned, filter barely used [R4] | **Loom** table Moss, position 0.3, unison 5, detune 14, spread 1, cutoff 5000, attack 900, release 2500, sustain 0.9, space 0.45 / Move: Triangle 8 bars to `position` 0.35 | **Preset exists**. Loom "Wide tide"; Loom "Under the ice". |
| 55 | Vector pad | Four waves on a cross, the balance following a drawn path [R4] | **Compass** waves Dawn, path 0.8, path_time 6000, wander 0.2, attack 500, release 1800, cutoff 5000 | **Preset exists**. Compass "Slow weather"; Compass "Joystick in every pad". |
| 56 | Breath-attack digital pad (1987) | Short sampled breath or bell in front of a slow analogue-style pad, chorus and hall built in [judgement] | **Sextet** voice Glass bell, length 0.3, fade 0.4, level -14, chorus 0.7 → **Hearth** attack 500, release 1600, ensemble 0.6, tone 0.6, space 0.4 → **Mosaic** engine Air, structure 0.4, brightness 0.6, decay 250, sustain 0, level -12 | **Plays now, as a rack**. Three plugins in one Instrument Rack. |
| 57 | Shimmer guitar pad | Reverb tail raised an octave and fed back, volume swell in front [R4] | **Lantern** decay 9, interval Octave up, amount 0.6, climb 0.6, swell 500, mix 0.5 | **Preset exists**. Lantern "Guitar halo". |
| 58 | Sidechained pad | Any held chord, volume cut on each beat and returning late [memory] | **Pump** amount 0.85, length 0.9, shape 0.2, rate 1/4, trigger Beat | **Preset exists**. Pump "House pump"; Squeeze "Pump without a kick". |
| 59 | Trance gate pad | Sixteenth pattern cutting a held chord, 5 ms edges, rhythm not straight [memory] | **Tracer** shape Trance gate, length 1 bar, volume 1, filter 0.2, smooth 0.06 | **Preset exists**. Tracer "Trance gate"; Latch "Sixteenth trance gate". |
| 60 | Gathering chord (cinema) | Thirty voices drifting between 200 and 400 Hz, then each gliding to its place in a chord over three octaves [S20] | **Vesper** voices 3 fours, wave_1 Saw, wave_2 Saw, drift 1, detune 30, cutoff 1600, env 0.2, filter_attack 5000, glide 3000, attack 400, release 2500, width 1 | **Needs a build**. Needs a random start for each voice and a longer glide (5.10). Use another chord and name: the original is a registered sound mark. |
| 61 | Resonant sweep pad (1970s) | Held low fifth, resonance high, filter falling over 8 bars, phaser [memory] | **Vesper** wave_1 Saw, wave_2 Pulse, pitch_2 7, cutoff 700, resonance 0.6, env 0, sustain 1, attack 300, release 3000 / Move: Saw down 8 bars to `cutoff` 0.35 → **Spiral** motion Swing, stages 6, rate 0.08, mix 0.5 | **Preset exists**. Bend "Plastic sunset". |

#### Film

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 62 | Trailer horn blast | Low brass section and detuned saws in unison, slow blare, distortion, long hall [judgement] | **Reed** instrument Brass, play Chords, players 3, blare 1, growl 0.3, breath 1, attack 40, release 500, room 0.5 → **Ember** character Tube, drive 16, clean_below 70 → **Clearing** decay 6, size 1, mix 0.35, bass_decay 1.4 | **Preset exists**. Reed "Brass furnace". |
| 63 | Solo reed over a city | Saxophone-like lead, slow scoops, vibrato after the attack, plate [memory] | **Reed** instrument Saxophone, play Solo, breath 0.5, vibrato 30, vibrato_after 500, glide 60, air 0.35, room 0.3 | **Preset exists**. Reed "Late sax". |

#### Voices

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 64 | Vocoder robot | 16 to 24 bands, saw chord as carrier, noise for the consonants [R4] | **Graft** bands 20, carrier Chord, chord Minor 7, detune 0.35, attack 2, release 40, noise 0.7, contrast 0.3 | **Preset exists**. Graft "Talking machine"; Graft "Words on open chords"; Graft "Put it on the synth". For played chords put Graft on a synth track, Input is = Carrier, voice as sidechain. |
| 65 | Talk box | A saw lead sent through a real mouth: three narrow formants, legato, no noise, mid heavy [S21] | **Vesper** voices Solo, wave_1 Saw, wave_2 Pulse, detune 5, cutoff 5000, env 0, sustain 1, glide 70, drive 10 → **Graft** input_is Carrier, carrier Sidechain, bands 40, contrast 0.6, noise 0, attack 8, release 60 | **Nearly**. Related: Graft "Put it on the synth". Sounds like a fine vocoder, not like a tube. Mouth (5.7). |
| 66 | Hard-tuned voice | Pitch snapped to the scale with no glide [memory] | - | **Live has it**. Live's own Auto Shift does it. We have no plugin and do not need one now. |
| 67 | Chopped vocal lead | Vowel fragments re-pitched in sixteenths, formants moving with the pitch [judgement] | **Vowel** play Solo, singers 2, consonant Varied, consonant_time 45, attack 3, release 40, glide 30, vibrato 0 / Move: steps [-1, 0.4, -0.2, 1, -0.6, 0.1, 0.8, -0.3] at 1/16 to `tongue` 0.5; steps [-1, 0.4, -0.2, 1, -0.6, 0.1, 0.8, -0.3] at 1/16 to `mouth` 0.25 | **Plays now**. Related: Vowel "Choir cut in sixteenths". |
| 68 | Choir stab | Choir on one short syllable, all in the attack, big room [memory] | **Vowel** singers 4, consonant D, consonant_time 60, tongue 0.1, mouth 0.8, attack 5, release 160, room 0.6 | **Preset exists**. Vowel "Choir stabs on da". |
| 69 | Wide micro-pitch vocal | Two copies 6 to 12 cents up and down, 12 and 20 ms late, left and right [memory] | **Twin** voices 2, detune 9, delay 12, drift 0.1, width 1, mix 0.35 | **Preset exists**. Twin "Wide lead vocal". |
| 70 | Reversed reverb before a word | Reverb recorded backwards so that it leads into the word [memory] | **Places** place_a Concert hall, reverse on, cut_off 700, mix 0.5 | **Preset exists**. Places "Inhale"; Places "Backwards through stone". In real time the swell comes after the word; for a true lead-in, freeze and nudge the clip. |

#### Drums

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 71 | 808 kick | Decaying sine, pitch settling within 10 ms, soft click [R4] | **Thud** tune 49, punch 14, sweep 10, decay 900, click 0.2, click_tone 2200, drive 3, tone 5000 | **Preset exists**. Rudiment "Round machine". |
| 72 | 909 kick | Sine with a long pitch fall, click and noise in front, driven [R4] | **Thud** tune 52, punch 36, sweep 45, curve 0.65, decay 320, hold 25, click 0.45, click_noise 0.5, drive 9 | **Preset exists**. Thud "Club kick"; Thud "Festival snap". |
| 73 | Gabber kick | 909 type kick clipped so hard that its tail becomes a buzzing bass note [S22] | **Thud** tune 55, punch 50, sweep 190, curve 0.8, decay 420, hold 170, click 0.8, drive 30 | **Preset exists**. Thud "Hardcore brick". |
| 74 | Rumble kick (techno) | Kick into a dark short hall, low-passed at 120 Hz, distorted, ducked by the kick [judgement] | **Thud** tune 46, punch 30, sweep 30, decay 300, drive 8 → **Clearing** decay 1.4, size 0.3, high_cut 1000, low_cut 20, duck 12, mix 0.5 → **Ember** character Iron, drive 12 | **Preset exists**. Clearing "Rumble under the kick"; Ember "Rumble generator". |
| 75 | 808 cowbell | Two square waves near 540 and 800 Hz, band-pass, sharp then long decay [P1] | **Rudiment** metal 0.8, ping 0.7, length 1.1, drive 6 | **Plays now**. Related: Satchel "Cowbell emergency". Note 56. Rudiment holds the 1.48 ratio; the Satchel lane has a single tone. |
| 76 | Cowbell melody (phonk) | The same bell played as a tune, distorted, slow glide [judgement] | **Vesper** voices Solo, wave_1 Pulse, wave_2 Pulse, pulse_width 0.5, pulse_motion 0, pitch_2 7, detune 0, mix 0.5, filter_type Band 12 dB, cutoff 533, key_follow 1, resonance 0.3, env 0, attack 1, decay 330, sustain 0, release 200, glide 0, drive 14 → **Ember** character Fuzz, drive 14 | **Plays now**. 7 semitones is a ratio of 1.498 against 1.481, so 0.2 semitone wide. The band sits one octave above the lower square, as on the original (report 10). |
| 77 | 808 clap | Three noise bursts 10 ms apart, then a longer one, band-pass near 1 kHz [R4] | **Rudiment** hands 0.7, room 0.3, length 1.1 | **Preset exists**. Rudiment "Round machine". Note 39. |
| 78 | 909 snare and roll | Two tuned bodies with a short fall plus filtered noise; rolls get louder [R4] | **Rudiment** snap 0.7, wires 0.8, tone 0.2, press_to Roll, roll 1/16 | **Plays now**. Related: Rudiment "Warehouse four". |
| 79 | Gated snare (1981 on) | Loud room, squashed hard, then cut dead after 150 to 400 ms [P2, S30] | **Rudiment** punch 0.8, wires 0.7, tune -2 → **Squeeze** threshold -34, ratio 20, attack 0.2, release 60, character 1 → **Places** place_a Tiled room, cut_off 260, size 1.6, decay 2, mix 0.45, width 1 | **Preset exists**. Places "Gated plate snare"; Latch "Cut-off room"; Rudiment "Eighties wide screen". |
| 80 | Hexagon-pad tom (1981) | Triangle or sine with a long downward bend plus noise and a click [S23] | **Thud** tune 65.406, key_follow 1, punch 22, sweep 170, curve 0.3, decay 620, click 0.5, click_noise 0.9, click_length 14, drive 4 | **Preset exists**. Thud "Zap tom". Key C1 plays C2; put four keys on four pads. |
| 81 | Laser zap and disco drum | Pitch falling three to five octaves in 100 to 300 ms [memory] | **Thud** tune 70, punch 60, sweep 240, curve 0.2, decay 380, click 0, drive 0, tone 16000 | **Preset exists**. Pixel "Coin and laser"; Thud "Zap tom". |
| 82 | Trap hat rolls | Closed hats at 1/32 and triplets, pitch climbing through the roll [memory] | **Rudiment** length 0.5, press_to Roll, press 1, roll 1/32, slide_to Pitch, slide 0.6 | **Preset exists**. Rudiment "Triplet hat trills"; Rudiment "Thirty-second swarm". |
| 83 | Chopped break (jungle) | A break cut in eighths, slices repeated, reversed and pitched up [memory] | **Scatter** chance 0.8, step_size 1/8, pitch 0, mutate 0.3, variation 4 cycles | **Preset exists**. Scatter "Jungle chop"; Satchel "Break for the runners". |
| 84 | Minimal blips and ticks | 1 to 20 ms of filtered noise or sine, dry, panned, never repeating exactly [memory] | **Rudiment** length 0.25, material 0.7, room 0.05, human 0.6 | **Preset exists**. Rudiment "Minimal house ticks"; Scatter "Minimal clicks". |
| 85 | Industrial metal hit | Plate or bar struck hard, tuned low, distorted, short room [memory] | **Anvil** shape 0.8, hardness 0.9, bright 0.7, decay 700, grit 0.6, stretch 0.4, tune -7 | **Preset exists**. Anvil "Struck sheet"; Rudiment "Oil drums in a yard". |

#### Sampler and lo-fi

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 86 | 12-bit chopped chord | 26 kHz, 12 bits, pitched down without a filter, then a warm low-pass [S24] | **Keepsake** noise 0.1, wobble 0.1, drive 0.4, bits 0.45, smooth off, space 0, age 0.15 → **Sluice** type_a Low-pass 24, cutoff 5200, resonance 0.1, morph 0, envelope 0, lfo_depth 0, drive 6 | **Preset exists**. Keepsake "Toy sampler"; Keepsake "Early sampler strings". |
| 87 | Stretched voice or break (1990s sampler) | A fixed cycle of 20 to 60 ms repeated, so the pitch stays and the loop buzzes [S25] | **Cloudbank** size 55, density 18, spray 0, scatter 0, texture 0, spread 0, envelope 0, haze 0, position 900, mix 1 / Move: Saw up 1 bar to `position` 0.2 | **Nearly**. The read point moves only within what was just played. Snapshot (5.6) has a real one. |
| 88 | Lo-fi piano loop | Dull upright, wow, vinyl, 10-bit edge, side-chained by the kick [memory] | **Keepsake** noise 0.35, wobble 0.45, drive 0.35, bits 0.2, space 0.25, age 0.45 | **Preset exists**. Keepsake "Dusty loop"; Keepsake "Upright in the attic". |
| 89 | French filter loop | Disco loop, resonant low-pass opening over 8 bars, phaser, pumped by the kick [memory] | **Sluice** type_a Low-pass 24, cutoff 500, resonance 0.5, morph 0, envelope 0, lfo_depth 0, drive 8 / Move: Triangle 8 bars to `cutoff` 0.3 → **Squeeze** threshold -30, ratio 8, attack 5, release 180, key Sidechain | **Plays now**. Related: Sluice "Eight-bar sunrise". |

#### Transitions

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 90 | Noise riser | Band-passed noise whose centre climbs three octaves in 8 bars, getting wider [memory] | **Mosaic** engine Air, structure 0.4, brightness 0.5, attack 2000, sustain 1, width 0.8, space 0.5 / Move: Saw up 8 bars to `brightness` 0.45; Saw up 8 bars to `structure` 0.3 | **Plays now**. Related: Spiral "Riser that winds itself up". |
| 91 | Downlifter | The same falling, with an echo that keeps going [memory] | **Mosaic** engine Air, structure 0.4, brightness 0.5, attack 2, sustain 1, release 3000 / Move: Saw down 4 bars to `brightness` 0.45 | **Plays now**. |
| 92 | Sub drop | Sine falling two octaves in 2 s [memory] | **Thud** tune 30, punch 24, sweep 400, curve 0.1, decay 4000, click 0, drive 6 | **Plays now**. Related: Thud "Trapdoor". |
| 93 | Endless riser | Stacked bands climbing for ever [R4] | **Spiral** motion Rise, stages 12, rate 0.2, feedback 0.7, mix 0.5 | **Preset exists**. Spiral "Endless ascent"; Skew "Endless rise". |
| 94 | Tape stop | Speed falling to zero in one beat [memory] | **Slowtime** stop on, stop_time 1/4, start_time Instant | **Preset exists**. Slowtime "Phrase end tape stop". |

#### Sounds made by an effect

| No. | Sound | What makes it | Set it like this | State and notes |
|---|---|---|---|---|
| 95 | Dub echo throw | One hit sent to the echo, feedback pushed over the edge, filter swept, motor slowed [S11] | **Orchard** time 1/8D, steps 1, character Tape, feedback 1.02, tone -0.35, wobble 0.4, drive 9, low_cut 200, duck 0, mix 0.5 | **Preset exists**. Orchard "Dub chamber"; Orchard "Louder throws further". It holds but never screams, and the hit cannot be sent by a button. Throw (5.2). |
| 96 | Slapback | One repeat at 80 to 140 ms, tape-dull, no feedback [memory] | **Orchard** free on, free_time 115, steps 1, character Tape, feedback 0.08, ping_pong 0, duck 0, mix 0.3 | **Preset exists**. Orchard "Slapback". |
| 97 | Pitch-spiral snare | Echo whose every repeat is lower or higher than the last [S27] | **Cloudbank** position 120, size 80, density 40, spray 0, scatter 0, texture 0, pitch -1, notes Free, feedback 0.7, mix 0.35 | **Nearly**. Related: Cloudbank "Rising trail"; Skew "Falling echo". Cloudbank climbs in semitones but its grains smear the hit; Skew climbs in hertz and leaves the scale. Climb (5.3) keeps both hit and scale. |
| 98 | Jet flanger on drums | Two copies crossing through zero delay [P5] | **Sway** voice Flanger, rate 0.08, depth 0.9, feedback 0.5, mix 0.5 | **Preset exists**. Sway "Jet over four bars"; Sway "Through zero". |
| 99 | Swirling guitar (lamp and light cells) | Four allpass stages tuned far apart, a lamp that heats fast and cools slowly [S29] | **Spiral** motion Swing, stages 4, rate 1.1, depth 0.7, feedback 0, centre 600, lean 0.6, mix 0.5 | **Nearly**. Related: Spiral "Slow four". Equal stages throb less. Lamp (5.5). |
| 100 | Crushed parallel drums (all ratio buttons in) | Very fast attack, distortion on the front, then a plateau that sucks the room up [S28] | **Squeeze** threshold -36, ratio 20, attack 0.1, release 50, character 1, colour 1.6, mix 0.35 | **Nearly**. Related: Squeeze "Room smash". The plateau after the hit is missing. All in (5.4). |
| 101 | Glued drum bus | Ratio 2 or 4, 10 to 30 ms attack, two-speed release, 2 to 4 dB [P3] | **Squeeze** threshold -18, ratio 4, attack 10, release 100, auto_release on, character 0, low_cut 60 | **Preset exists**. Squeeze "Mix glue". |
| 102 | Wide clean chorus on everything (four buttons) | Two delay lines moved opposite ways, crossed and inverted: wide, hardly any wobble [memory] | **Sway** voice Space, rate 0.25, depth 0.35, mix 0.5 | **Preset exists**. Sway "Wide but still". Four presets named by strength. |

### 4.1 Search words to add

Names of presets stay as they are. Add these words to `tags`, two to five per preset as the guide says, and give the Essentials tags too. The 21 words that find nothing today are in bold. They name styles and techniques, not products: supersaw, reese, **hoover**, **neuro**, solid bass, organ bass, slap, 808, **909**, drill, log drum, **donk**, wobble, screech, whistle, sync lead, siren, chip, dub techno, **rave stab**, **orchestra hit**, **detroit**, **trance pluck**, **future bass**, **synth brass**, **fm piano**, clav, bell, kalimba, string machine, **pwm**, **vector**, shimmer, sidechain, trance gate, **braam**, vocoder, **talk box**, robot, gated, cowbell, **phonk**, zap, jungle, **12-bit**, **time-stretch**, lo-fi, **french house**, riser, **downlifter**, **sub drop**, tape stop, throw, slapback, flanger, glue, gabber, theremin.

A second field, `known_as`, is better than tags if the library can carry it: tags describe, `known_as` answers a search ("electric piano of 1983"). Report 09 wants the same data for the agent interface.

---

## 5. Briefs

### 5.1 Pitch as a target of movement (framework)

- **Why here.** All 29 plugins that play notes, Rudiment included, read bends through one shared place, `Touch::bend` in `Technical/crates/ct-core/src/touch.rs` [read]. It already adds the note's own bend, its channel's and the master's. A fourth term is enough.
- **Path.** New route target for plugins that have notes, id `note_pitch` (Cloudbank and Scatter already own `pitch`). Depth 100 % = 24 semitones. The movement code writes the sum of all pitch routes into the shared Touch once per chunk of 32 samples; `Finger::follow` smooths it over 3 ms as it does for a player's bend.
- **What it does not do.** The movement envelope is one per plugin and restarts with each note, so in a chord all notes swoop together. That is right for hoovers, stabs and sirens. A separate envelope per voice stays the job of Vesper's own extension (08, 5.1).
- **Targets.** Depth 50 % and a held step of +1: +12 semitones within 1 cent. No route: output identical to today, bit for bit. Sine of 6 Hz: peak deviation within 1 % of the set depth. Ring-out after release keeps its pitch as it does for a player's bend. Presets that route `note_pitch` in an effect are refused with a clear message.
- **In the window.** "Pitch" at the top of the target list, shown in semitones.
- **Also depends on** the MIDI channel fault in report 14, section 3.1, for bends by the player. Movement does not.

### 5.2 Throw (working name): the dub desk

A performance echo. One idea: **you decide which hits fall in, and then you play what happens to them.** Names are not checked for trademarks.

- **Signal path.**

      in -> throw -+-> preamp -+-> tape, 3 heads -> head switch -> low cut -> tone -> limiter -+-> out
                   |           |                                                               |
                   |           +<------------------- feedback, 0 to 140 % --------------------+
                   |
                   +-> spring (also fed by the echoes, if wanted) ----------------------------> out

  - **Throw.** Off: nothing enters. Held: the input enters through a 3 ms ramp. Latched: always on. Also "Only loud hits" (threshold), so that a snare throws itself.
  - **Tape.** One write point, three read points at 1 : 2 : 3. Free: head 1 from 69 to 177 ms [S31]; let the knob go on to 350 ms. Synced: the farthest active head lands on the chosen note length. The delay is the integral of tape speed, so a change of speed bends everything already on the tape.
  - **Motor.** Speed follows its target with inertia: time constant 0.05 to 1.5 s [judgement]. "Stop" lets it run down, "Kick" gives it a push of 5 %.
  - **Wobble.** Three parts: a regular one at the capstan's rate, a slower regular one from the pinch wheel, and slow noise [S32]. Total 0.25 to 1 ms peak at half travel [P8].
  - **Low cut.** 18 dB per octave in ten steps from 70 Hz to 7.5 kHz [S11], **inside** the loop, 5 ms crossfade between steps. A second switch puts it on the return only.
  - **Spring.** The tank from Places, moved to `ct-dsp` and shared. Fed by the dry throw, by the echoes, or both.
  - **Drive.** Preamp and tape as in Orchard's tape colour.
- **Eight macros.** Throw, Time, Feedback, Low cut, Heads (1, 2, 3, 1+2, 2+3, 1+3, all), Spring, Wear (drive, wobble and loss of treble on one knob), Mix.
- **Pressure and slide.** Effects have no note input in our framework today (`Kind::Effect => 0` in `ct-plugin/src/main_thread.rs`) [read]. So: *now*, Throw and Low cut are played by hand from Live's MIDI map (a pad and an encoder) or with the Max device Lens, which moves parameters of the Set. *Later*, if effects accept notes: a pad throws while it is held, harder pressure sends louder, slide moves the low cut, and the pad's note sets the echo time to a scale of note lengths.
- **Measurable targets.**

| What | Target |
|---|---|
| Head times | 1 : 2 : 3 within 0.1 %; synced head within 1 sample when Wobble is 0 |
| Throw released | Dry input into the loop below -90 dB within 5 ms; running echoes unchanged against a run where the input simply stops (difference below -80 dB) |
| Feedback 100 %, 1 kHz at -20 dBFS, low cut off | Level steady within 1 dB over 20 repeats |
| Feedback 130 % (2.3 dB per pass) from a hit at -60 dBFS | Reaches its ceiling after about 24 repeats [calc] and then stays between -9 and -3 dBFS for 60 s |
| Peak at any setting, any input | Never above -1 dBFS |
| Low cut | Corner within 5 % of each step, slope 17 to 19 dB per octave, no step click above -60 dBFS |
| Motor from full to half speed | Echoes fall exactly one octave; within 1 % after 4.6 time constants [calc] |
| Mix 0 | Identical to the input |
| Load | Under 6 % of one core at 48 kHz |

- **Picture.** The loop of tape seen from above, as one closed dark band running past a record point and three play points. The sound is printed on the band as its real outline: you see your hit travel, get read three times, come round again rougher and thinner. The band visibly slows when the motor does. The low cut eats the outline from below. Under it the spring is one long zigzag line that shakes with its own output. Orchard stands still and shows a rhythm; this one runs.
- **Rights.** Tape echo, passive filters and springs are decades past any patent term. Do not use the words Space Echo, Echoplex or Echorec, nor green panels with a red window, nor a twelve-position dial.

### 5.3 Climb in Orchard (25 → 27 parameters)

- **Path.** In the feedback path, after the diffuser: `GrainShifter` from `ct_dsp::pitch` [read: exists, used by Twin]. It is read early by its own latency, as the diffuser already is, so the beat does not move.
- **Parameters.** `climb`: -12 to +12 semitones per repeat, 0 = bypassed. `climb_fine`: ±50 cents, for thick doublings.
- **Targets.** After n repeats the pitch is n times the step within 3 cents, n up to 8. Repeat times within 1 ms of today's. After three passes a click still rises within 6 ms. Feedback 110 % for 20 s stays under -8 dBFS, as now. Climb 0: identical to today.
- **Detail worth having.** A slow pitch wander of ±4 cents inside the loop keeps long feedback from ringing, which is what the original's "anti-feedback" did [S27].
- **Picture.** The trees already stand at the echo times. Let each later round stand higher or lower on a slope by its pitch.
- **Presets.** Falling snare (-1, 1/16, feedback 70 %), staircase in fifths (+7, 1/8D, 45 %), thick double (free 28 ms, fine 9 cents, 35 %), octave ladder for plucks (+12, 1/8, 50 %).

### 5.4 Laws in Squeeze (18 → 21 parameters)

First repair the known fault that level match restarts at every parameter change [R, KNOWN_FAULTS.md].

- **`law`: Fixed, Rising, All in.**
  - *Rising* (valve): the ratio grows with depth. Start: `ratio = 2 · 15^(min(over, 20) / 20)`, so 2:1 at the threshold and 30:1 at 20 dB over. The end values are from [S40], the curve between them is mine. The Ratio knob then sets how fast it rises. Attack no faster than 0.2 ms.
  - *All in*: the static curve sits between 12:1 and 20:1, attack is delayed so the front of each hit passes and distorts, and the bias shift adds second harmonic that grows with gain reduction [S28]. The "plateau" is described everywhere and measured nowhere that I could read: tune by ear and against recordings, and do not claim a match.
- **`release_slow`: 0 to 25 s.** A second release in parallel; the slower one wins once gain reduction has lasted. This gives the valve positions 5 and 6 [S40], the optical tail (0.06 s, then 0.5 to 5 s [P7]) and the bus compressor's auto [S41].
- **`sides`: Left and right, Middle and side.** Needs `link` to act on whichever pair is chosen.
- **Targets.** *Rising*: input 1, 10 and 20 dB over threshold gives output within 0.5 dB of the integral of the law. Slow release: a 50 ms burst recovers 63 % in under 0.3 s, a 5 s burst needs more than five times as long. *All in*: at 10 dB of gain reduction, 100 Hz, total distortion at least 10 dB above the same setting at Fixed 20:1. Middle and side with Link 0 and a mono input: side stays at zero.
- **Picture.** The transfer curve already drawn bends as the law demands; the dot rides on it.
- **Presets.** Six valve time settings; drums in parallel with all in; middle held, sides free.

### 5.5 Lamp in Spiral (14 → 16 parameters)

- **`spacing`, 0 to 100 %.** 0: equal stages as today. 100 %: the four corner frequencies follow the capacitors in [S29]. With 25 kΩ in every stage they lie at 424 Hz, 29 Hz, 13.5 kHz and 1.35 kHz, so in the ratio 1 : 0.068 : 32 : 3.2 [calc]. For more than four stages repeat the pattern.
- **`lamp`, 0 to 100 %.** The LFO passes through a lamp that heats faster than it cools, then a light cell. Start with 20 ms up and 70 ms down at 100 % [judgement; the measured curves are in the DAFx-19 paper that I could not open, S29].
- **Why it throbs.** Two notches in both cases, but with equal stages they lie a factor of 5.8 apart and with these capacitors a factor of 53. So one notch works in the bass and one in the treble while the middle only turns its phase [calc, ideal stages with equal resistance, dry and wet mixed 1:1].
- **Targets.** Notch ratio 5.83 at 0 % and 53 at 100 %, within 3 %. Lamp: with these two times a sine of 5 Hz spends 39 % of its cycle rising and keeps 59 % of its travel; at 1 Hz it is 45 % and nearly all of it [calc]. Match both within three points. Spacing 0 and Lamp 0: identical to today. Solve the feedback loop without an extra sample [P4].
- **Picture.** The notch line as today; the stage corners as small ticks that spread as Spacing rises, and one filled disc whose size is the lamp's real brightness.

### 5.6 Additions to Snapshot (brief in 09, 5.4)

The instrument there makes its own short recordings at load and reads them at varying speed. For stabs, hits and stretched voices it also needs:

- **Print a chord.** Before the recording is made, stack it: one note, octaves, fifth, minor, major, minor 7, major 7, minor 9, sus 4, with inversion and spread. Rendered in the background, swapped with a 10 ms crossfade. The chord is *in* the recording, so one key plays it in parallel, and high notes are shorter and brighter. That is the whole secret of the rave stab [S13], and it is what our Chord engine in Mosaic cannot do.
- **Hit recipe.** Orchestra hit as four layers from our own models: bowed strings over four octaves, brass one octave lower and 15 ms later, a drum near 60 Hz, a cymbal. Cut to 0.3 to 0.6 s, read three to six semitones low, 8 to 12 bits. The famous one is a sampled record lowered by about six semitones [S14]: do not copy its notes or its balance.
- **Cycle stretch.** Length without pitch, by repeating a fixed cycle of 10 to 90 ms with short crossfades, the cycle *not* following the pitch [S25]. The buzz at 1 / cycle is wanted: 11 to 100 Hz [calc].
- **Knobs.** Chord joins the macros in place of Grain, which moves next to Speed in the second row. If 09's eight are kept, Chord belongs in the picture as a row of clickable stacks.
- **Pressure and slide.** Default for stabs: pressure opens the filter, slide moves the start point. Option: pressure repeats the first 30 to 120 ms.
- **Targets.** Length of a one-shot at +12 is half, within 0.1 %. Chord tuning within 1 cent of equal temperament at the root. New print ready within 0.5 s and never calculated in the audio thread. Stretch 400 %: length four times within one cycle, pitch within 2 cents.
- **Picture.** On 09's contact sheet the chord shows as the number of exposures stacked in one frame.

### 5.7 Mouth in Graft (15 → 17 parameters)

- **`mouth`: 0 to 100 %.** Blends from the band filters to a model of the voice's own resonances: linear prediction of order 10 to 12 at 12 kHz, frames of 20 ms every 5 ms, coefficients smoothed as reflection values over 15 ms, and the all-pole filter put on the carrier. Tube and speaker: high-pass 250 Hz, gentle low-pass 4 kHz, light saturation in front [judgement].
- **`unvoiced`: how much of s, t and k passes.** A talk box lets them through only as much as the mouth microphone picks them up, so the default is 20 %.
- **Targets.** For a sung a, e, i, o, u each of the first three resonances within 8 % of the input's. No gain jump above 3 dB between frames. Silence in, silence out.
- **Trap.** Do not add an entry to `carrier` or `input_is`; both are choice lists. Freeze silence and mono carrier are known faults of Graft: fix them in the same visit.
- **Patent.** Linear prediction is from around 1970 [memory]; nothing to fear.

### 5.8 Triggers in Sluice (22 → 28 parameters)

- `env_mode` (Follow, Hit), `env_hold`, `hit_level`: an envelope that starts at each hit instead of following loudness. `fm`: input or sidechain moves the cutoff at audio rate, up to 4 octaves. `ring`: the same signal multiplies the output. `ratio_lock`: Offset jumps between eleven harmonic distances from 1:1 to 1:8.
- **Targets.** 95 % of hits 12 dB above the floor start the envelope within 3 ms, no double starts within 30 ms. Audio-rate modulation of a sine by a sine: sidebands within 1 dB of the calculated ones, foreign tones below -60 dB at full depth.
- Add this together with the howling pair from 08, 5.3, and test Drive after both.

### 5.9 Ebb, for Push alone

Ebb is the character delay among our Max devices. Add **Throw** (a button that a pad can be mapped to), **Motor** (the delay glides instead of jumping) and a **stepped low cut**. No spring and no heads. Test the CPU on a Push before promising anything.

### 5.10 Gather, for Vesper's extension

One parameter to add to the list in 08, 5.1, not a plugin. `gather`, 0 to 100 %: each voice starts at its own random pitch, up to two octaves from its note, wanders there, and then glides home; Glide sets the time, extended to 10 s when Gather is above zero. With "3 fours" three keys give 24 oscillators. Target: at the end every voice within 2 cents of its note, whatever the start. This plays the cinema chord as a technique (rights: section 6), and at 5 % it is the loose start of an old brass section.

---

## 6. Rights

| Topic | Position |
|---|---|
| Names | Space Echo, Echoplex, Echorec, Dimension D, Harmonizer, Uni-Vibe, Mu-Tron, Pultec, Leslie and the rest appear here for study only. Several are live trademarks [memory]. None may appear in a plugin, preset, tag, picture or file that we ship. An index of "known as" entries should say "electric piano of 1983", not the model. [CORRECTED 28 Dec 2026, settled with report 09: one page in the documentation may use the real names as plain description, nothing else may. See report 15, section 9.] |
| Pictures | Do not echo panel layouts: twelve-way dial, four square buttons, twin blue knobs, green window |
| Patents on the hardware | Nearly all designs here appeared between 1939 and 1990; the valve distortion unit and the Sherman filter box came in the 1990s [memory]. A patent lasts about 20 years from filing, so all have ended [inference from age, no register opened]. Report 09 found none for the seven-saw oscillator and puts any possible end near 2018 |
| Newer methods | Dark velvet noise for gated reverb (2024 paper, P2): I did not check for a patent. We do not need it, Places already does the job. Neural models of compressors and tape are not proposed |
| Pitch correction, masking | See 02, section 2.3. Nothing here touches them |
| Gathering chord | Registered as a *sound* mark, D chord over three octaves from voices that start between 200 and 400 Hz [S20]. US registration 1,872,866 of 10 January 1995, for thirty voices that start narrow and spread over three octaves [snippet, added 28 Dec 2026; https://trademarks.justia.com/743/09/n-74309951.html]. Use a minor or stacked-fifth chord, other registers, about 5 s, and a plain name |
| Orchestra hit, breaks, tape choirs, workstation pianos | All famous examples are recordings somebody owns. We render our own from models and never compare by ear against a ripped sample inside the repository |
| Code | JP-8000 emulator sources that appeared in 2026 are GPL and were **not** opened. No third-party code was read for this report |

---

## 7. Sources

### 7.1 Read

- **P1** 808 cowbell: report 10, section 2.1, which read an Apache-2.0 document with component values (squares 540 and 800 Hz, two-slope decay, band-pass near 1.1 kHz, Q 2.8). See also Werner, Abel and Smith, AES 2014, https://aes2.org/publications/elibrary-page/?id=17530 `[snippet]` and https://hackaday.com/2022/05/12/how-the-roland-808-cowbell-worked `[snippet]`. Our Rudiment has partials at 556 and 823 Hz for note 56 [read in code]
- **P2** Fagerström, Schlecht, Välimäki, non-exponential reverberation with dark velvet noise, https://arxiv.org/abs/2403.20090
- **P3** Solid State Bus-Comp, DAFx25, https://arxiv.org/abs/2504.04589
- **P4** Carson et al., Small Stone phaser, DAFx23, https://arxiv.org/abs/2306.01332
- **P5** Carson, Wright, Bilbao, modulation effects (BF-2 flanger: 1 to 13 ms, period 0.1 to 16 s), https://arxiv.org/abs/2601.04867
- **P7** Simionato, Fasciani, optical compressors, https://arxiv.org/abs/2408.12549
- **P8** Mikkonen et al., magnetic tape recorders, DAFx23, https://arxiv.org/abs/2305.16862
- **P9** Martínez Ramírez et al., plate and spring reverb, https://arxiv.org/abs/1910.10105
- **P10** Papaleo, Lizarraga-Seijas, Font, spring reverb, DAFx24, https://arxiv.org/abs/2409.04953
- **R1** `01_platform.md`, section 9. **R4** `04_dsp.md` and the instrument reports 08, 09 and 10. **R8** `08_legends_analogue.md`, conclusion 7. **R, file** the named file under `Technical/`

(P6 is not used.)

### 7.2 Seen only as search results `[snippet]`

- **S1** Reese: https://www.musicradar.com/news/tech/kevin-saunderson-on-the-reese-bass-synths-software-and-a-life-in-techno-586401, https://www.attackmagazine.com/technique/deconstructed/reese-just-want-another-chance/, https://www.avid.com/resource-center/how-to-make-a-reese-bass. The exact model (CZ-5000, 1000 or 2000) is disputed
- **S2** Solid FM bass: https://www.musictech.net/tutorials/learn-advanced-fm-synthesis-with-dexed/, https://yamahasynth.com/?p=1661
- **S3** Workstation organ and piano: https://www.musicradar.com/tuition/tech/how-to-create-a-korg-m1-style-organ-bass-sound-642650, https://www.attackmagazine.com/?p=6993, https://gijs.substack.com/p/the-legendary-korg-m1-organ-2-preset
- **S4** 808 slides: https://violetrecording.com/how-to-make-808-slides/
- **S5** Log drum: https://musicproductionwiki.com/articles/how-to-recreate-the-amapiano-log-drum, https://www.kvraudio.com/forum/viewtopic.php?p=7983521
- **S6** Wobble: https://www.musicradar.com/how-to/lfo-wobble-bass
- **S7** Supersaw: https://www.wikipedia.org/wiki/Supersaw, https://www.kvraudio.com/forum/viewtopic.php?p=8572590, https://synthanatomy.com/2026/01/je-8086-roland-dsp-emulator-insights-and-the-supersaw-is-no-longer-a-mystery.html, https://www.perfectcircuit.com/signal/super-saw-history. Our `SuperSaw` follows Szabo 2010 [read in code]
- **S8** Hoover: https://en.wikipedia.org/wiki/Hoover_sound, https://www.gearnews.com/roland-alpha-juno-synth/, https://www.musicradar.com/how-to/how-to-design-a-dominator-style-hoover-sound-with-audiorealisms-redominator
- **S9** Dub siren: https://www.hackster.io/news/this-diy-dub-siren-uses-a-pair-of-555-timers-to-produce-novel-beats-789fedf9610e
- **S10** West-coast lead: https://flypaper.soundfly.com/discovery/how-to-create-the-iconic-synth-sound-in-gin-and-juice/, https://www.syntorial.com/preset-recipe/dr-dre-nuthin-but-a-g-thang-lead/
- **S11** Dub desks: https://www.soundonsound.com/news/audio-merge-ktbk-passive-filter, https://bassculture.substack.com/p/the-heart-of-dub-filter-sweeps-and, https://mopop.emuseum.com/objects/95703/mci-mixing-console-formerly-owned-and-operated-by-king-tubby, https://www.musicradar.com/news/pioneers-lee-scratch-perry, https://www.soundonsound.com/people/lee-scratch-perry-daniel-boyle-recording-back-controls
- **S12** Dub techno chord: https://www.attackmagazine.com/technique/synth-secrets/dub-techno-synth-chords/, https://www.ableton.com/en/blog/make-dub-techno-chords-operator-and-lives-effects/
- **S13** Rave stab: https://musicradar.com/how-to/rave-chord-stab, https://www.musicradar.com/how-to/how-to-create-90s-rave-style-sampled-chords
- **S14** Orchestra hit: https://en.wikipedia.org/wiki/Orchestra_hit, https://blog.scienceandmediamuseum.org.uk/fairlight-cmi-playlist/
- **S15** Trance pluck: https://www.avid.com/resource-center/how-to-make-trance-plucks
- **S16** Synth brass: https://www.soundonsound.com/reviews/oberheim-obx-obxa-ob8
- **S17** FM electric piano: https://www.muzines.co.uk/articles/yamaha-dx7/4733, https://yamahasynth.com/learn/synth-programming/fm-101-part-five-expanding-your-sound/. The 14:1 tine is `[memory]`
- **S18** Sci-fi brass: https://musicradar.com/news/blade-runner-best-synth-sound, https://www.syntorial.com/preset-recipe/vangelis-blade-runner-brass/
- **S19** Vocoder ensemble: https://www.soundonsound.com/reviews/roland-vp330-vocoder-plus, https://en.wikipedia.org/wiki/Roland_VP-330
- **S20** Gathering chord: https://en.wikipedia.org/wiki/Deep_Note
- **S21** Talk box: https://en.wikipedia.org/wiki/Talk_box, https://www.perfectcircuit.com/signal/talkbox-history
- **S22** Gabber kick: https://forum.renoise.com/t/old-school-gabber-kicks-production-method/43338, https://musicradar.com/how-to/how-to-recreate-classic-analogue-drum-sounds-in-your-daw-and-with-hardware
- **S23** Hexagon pads: https://en.wikipedia.org/wiki/Simmons_SDS-V
- **S24** 12-bit sampler: https://en.wikipedia.org/wiki/E-mu_SP-1200
- **S25** Cyclic stretch: https://www.manualslib.com/manual/1181831/Akai-S2000.html?page=165, https://www.muzines.co.uk/articles/making-the-most-of-your-akai-s1000-sampler/5604
- **S27** Pitch-shift echo: https://manualmachine.com/eventide/harmonizerh910/21511455-instruction-manual, https://www.eventideaudio.com/blog/aagnello/50th-flashback-42-h910-harmonizer-product, https://mixdownmag.com.au/features/gear-icons-eventide-h910-harmonizer/
- **S28** All buttons: https://help.uaudio.com/hc/en-us/articles/34530260482324-1176-Classic-FET-Compressor-Manual, https://www.uaudio.com/blogs/ua/1176-collection-tips, and a study in the Huddersfield repository, item 27391: https://eprints.hud.ac.uk/id/eprint/27391/
- **S29** Uni-Vibe: https://www.openvmshobbyist.com/~patj/univibe.txt, https://www.diystompboxes.com/smfforum/index.php?msg=121579, https://en.wikipedia.org/wiki/Uni-Vibe, and Darabundit, Wedelich, Bischoff, DAFx-19, https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf
- **S30** Gated drums: https://reverb.com/news/how-the-ams-rmx16-defined-a-generation-of-drum-sounds, https://en.wikipedia.org/wiki/Gated_reverb, https://www.soundonsound.com/reviews/ams-rmx16
- **S31** RE-201: https://help.uaudio.com/hc/en-us/articles/33538271334164-Roland-RE-201-Space-Echo-Manual, https://static.roland.com/manuals/gx-100_parameter_v200/en-US/9126964396005771.html, https://soundgas.com/blogs/resources/whats-the-maximum-delay-time-of-a-roland-space-echo, https://en.wikipedia.org/wiki/Roland_Space_Echo, and a measured model: https://hajim.rochester.edu/ece/sites/zduan/teaching/ece472/projects/2016/Downing_Terjesen_paper.pdf
- **S32** Echoplex: Arnardottir, Abel, Smith, AES 125, https://www.aes.org/e-lib/browse.cfm?elib=14800, https://www.strymon.net/?p=1315
- **S33** Echorec: https://musicradar.com/reviews/pulsar-echorec, https://abbeyroadinstitute.nl/blog/say-pink-floyd-say-binson-echorec/, https://www.soundonsound.com/reviews/catalinbread-echorec
- **S34** Plate: https://www.mixonline.com/technology/1957-emt-model-140-plate-reverb-383592, https://www.musicradar.com/news/emt-140-guide, https://www.uaudio.com/blogs/ua/emt-reverb-history
- **S35** Springs: https://www.amplifiedparts.com/tech_corner/spring_reverb_tanks_explained_and_compared, https://uaudio.com/webzine/2006/april/text/content2.html
- **S36** Lexicon 224: https://gearspace.com/gear/lexicon-224.30424/, https://vintagedigital.com.au/?p=143805, https://help.uaudio.com/hc/en-us/articles/4419497193492-Lexicon-224-Digital-Reverb-Manual, https://www.mixonline.com/technology/1978-lexicon-224-digital-reverb-383667
- **S37** Lexicon 480L: https://help.uaudio.com/hc/en-us/articles/33194625601044-Lexicon-480L-Digital-Reverb-and-Effects-Manual, https://www.manualslib.com/manual/381897/Lexicon-960l.html?page=64
- **S38** Dimension D: https://manuals.online/roland/recording-equipment/dimension-d-sdd-320/user-manual/ofyw
- **S39** Bi-Phase: https://www.muzines.co.uk/articles/modifying-the-mu-tron-bi-phase/12300, https://modulargrid.net/p/modules/view/19769
- **S40** Fairchild 670: https://www.thomann.de/be/fairchild_670.htm, https://www.soundonsound.com/node/4929851, https://vintageking.com/fairchild-670-stereo-compressor-limiter-323-vintage. Middle and side mode is `[memory]`
- **S41** Auto release: https://www.soundonsound.com/sound-advice/q-what-does-compressors-auto-release-control-do, https://groupdiy.com/goto/post?id=1043681, https://help.uaudio.com/hc/en-us/articles/30847649785748-SSL-4000-G-Bus-Compressor-Manual
- **S42** Pultec: https://www.musicradar.com/news/producers-guide-pultec-eqp-1a, https://www.sweetwater.com/insync/boost-and-attenuate-on-pultec-eqs/, https://www.soundonsound.com/reviews/pulse-techniques-eqp-1a
- **S43** Neve 1073: https://www.soundonsound.com/reviews/neve-1073lb-1073lb-eq, https://ams-neve.com/1073lbeq/
- **S44** Culture Vulture: https://manuals.online/thermionic-culture/music-pedal/the-ultra-vulture/user-manual/10l8b
- **S45** Filterbank: https://thomann.de/be/sherman_filterbank_2_rack.htm, https://www.effectsdatabase.com/model/sherman/filterbank2, https://www.soundonsound.com/reviews/sher-delight

(S26 is not used.)

---

## 8. What I could not find out

- **Refused by the network:** hajim.rochester.edu, tuaminen.github.io, help.uaudio.com, static.roland.com and abbeyroadinstitute.nl when I tried to open them; the tool then advised against trying more hosts, so I stopped. Other reports list more. Scholar Gateway denied access. Nothing was worked around.
- **No service manual, schematic or patent was opened.** Patent positions follow from age only.
- **Not confirmed:** plate thickness and decay range; the 112.5 ms delay often quoted for the first Eventide unit; bandwidth of the RMX16; delay times and circuit of the Dimension D; the attack of position 4 on the Fairchild; the size of the 1176's plateau; the lamp and light-cell time constants of the Uni-Vibe; the exact boost-plus-cut curves of the Pultec (we have the ranges, not the curves).
- **No source found** for how the first donk basses were made, and none for the pitch of the classic dub sirens in hertz.
- **Dark spots in our own plugins:** whether Squeeze's Auto release has a slow second stage; how close Reel comes to a real machine; how any of these recipes sound. The suite's notes say that its echo was judged by measurement only and never heard [R, orchard/NOTES.md].
- **Preset counts and search results** come from the files as they were on 28 December 2026 (1,689 presets in `presets.json` files, 587 in code). Other people are editing them. The match of preset to sound rests on reading its description, not on hearing it.
- **Not covered:** guitar amplifiers and fuzz boxes, wah pedals, ring modulators, exciters, stereo wideners after 1990, mastering limiters, and sample libraries.

---

## 9. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | Phaser rates that fall and deepen when colour is on | arXiv 2306.01332 |
| Holds, opened | Two-stage release of the light-cell leveller: 60 ms, then 0.5 to 5 s | arXiv 2408.12549 |
| Holds, opened | Velvet noise: smooth from 1,500 to 2,000 pulses a second; gating by cutting off | arXiv 2403.20090 |
| Holds, recalculated | Four corner frequencies of the lamp phaser; 130 % feedback is 2.28 dB per pass | from the values printed here |
| Holds, opened | `Touch::bend` is shared; exactly eight note plugins have a `tune` control | this repository |
| Corrected | Tape wobble: one home machine, read off graphs. Reel's 0.7 Hz lies *below* the measured range | arXiv 2305.16862 |
| Added, searched | The gathering chord is US registration 1,872,866 | Justia digest |

*Throw* has a near neighbour: a delay plugin called ThrowDelide. See report 15, section 9.7.

**Still open:** no hardware manual was opened, so every compressor and Echorec figure marked [snippet] is still a snippet.
