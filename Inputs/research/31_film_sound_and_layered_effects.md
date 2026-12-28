# 31. How large film sounds are built, and what layered effects can learn from them

Research date 2026-12-28. How do composers of film, trailers, games and ambient music build large sounds? Which of our 70 engines can do it, and what is missing? Then: which effects belong together, in which order, and twelve finished chains. Builds on 13 (recipes 62 and 63, transitions 90 to 94), 18 (Corners), 19 (Throng, Landfall), 20 (effects), 30 (Layer Synth) and 32 (what makes a section). It does not repeat them.

## The ten lines that matter most

1. **Large means divided, not loud.** Every layer has one job and one band. In our test stack of five layers, taking three of them away changed the loudness by 0.0 to 0.2 LU, but their own band by 1.4 to 2.5 dB [measured]. Judge a layer by its band, never by the total.
2. **We have the engines, not the frame.** Of 21 techniques we can do 11 today, 8 in part, and 2 not at all: several layers under one hand, and rises that land on the beat [read, judged]. None of the 21 needs a new way of making sound except the endless rising tone.
3. **One hand does not move enough.** Full pressure adds 2 to 7 LU in our instruments, and between 0.1 and 1.4 octaves of brightness. Softest strike to hardest strike with pressure gives 15 to 30 LU [measured]. A film crescendo needs the second range from one finger or one knob.
4. **Four players make a section, eight are enough.** Two copies wobble by 7.7 dB. From four copies to 48 the wobble stays at 5.0 to 5.8 dB [measured, calculated model]. More players add level, 3 dB per doubling, not calm.
5. **Order matters where something distorts.** Fuzz *after* the reverb leaves a tail 12 dB louder one second after the last note than fuzz *before* it [measured]. Both orders are useful, so both must be easy.
6. **Parallel paths must be lined up.** A dry path beside our Saturation, 82 samples late, has holes 44 dB deep, the first at 293 Hz. With the delay corrected the error is 0.0 dB [measured].
7. **An intensity knob must be allowed to get louder.** Because our drives keep their loudness, the first version of "Big brass" got 1.9 LU *quieter* at full Push, and the rise 7.6 LU quieter [measured]. Rule: on big sounds Push adds 5 to 9 LU, every other macro stays within 2 of the start setting.
8. **Macros must be tested like code.** In my second draft, Dirt changed the sound by less than 2 dB in 7 of 12 chains while its number went from 0 to 100 %. After two corrections 74 of 84 macros are clearly visible to the measure, 10 are not [measured]. A script finds this in half an hour.
9. **The same eight names in the same eight places:** Push, Tone, Dirt, Motion, Space, Length, Weight, Mix. All twelve chains work with them, so a hand learns the encoders of Push once.
10. **Ship the twelve chains as Racks, not as a new effects container.** They need 9 to 17 % of one core and all but one delay the sound by 5.5 ms or less. The exception is the frozen chord, 87 ms, which is not for live playing [measured].

---

## 0. How to read this

| Mark | Meaning |
|---|---|
| [measured] | Rendered or calculated for this report. See below |
| [read] | I opened it: our own files, or a paper |
| [snippet] | Only the search engine's summary of the page. Open the page before you code a number from it |
| [memory] | Background knowledge, no source opened |
| [estimate] | My judgement or a small sum |

**How it was measured.** I wrote a small host in Python that loads our own built library (28 December 2026, 48 kHz, blocks of 256 samples), sets controls by the same text a user sees, plays notes with pressure, and runs effects one after another with their delay removed. Loudness is in LUFS with the usual weighting and gate. "Centre" is the centre of gravity of the spectrum. "Width" is the share of the side signal. The machine was busy, so the loads are thread time, not clock time. **Nobody has listened to any of this.** No Live, no Push.

**Limits of the evidence.** Most web pages were closed to us, so almost everything about other people's practice is [snippet]. The shared budget for web searches ran out before I had looked up trailer loudness, spectral freezes in film work and how one large synth arranges its controls. Those places say [memory].

**Names.** I use the plain tool and mode names of `tools.json`, with the old engine name in brackets where it helps. Product and artist names stand here for study only.

---

## 1. Layers and their jobs

### 1.1 Six jobs

The guides I saw on trailer hits and drones divide a sound in much the same way: something low, something in the middle, something that marks the start, something high, and something that moves [S1, S2, S3, S4, snippet].

| Job | Band | Typical values | Comes from | Our engine |
|---|---|---|---|---|
| **Sub** | 20 to 80 Hz [snippet, S5] | Sine, mono, no reverb, rings 0.8 s or more, short fade-in so that it does not click [snippet, S2] | Long kick, sine, tuned low tom | Kick (thud), Low end (footing) |
| **Body** | 80 to 500 Hz [snippet, S5] | Two or three sources in octaves or fifths, 5 to 20 cents apart | Low brass, saws, low strings | Winds & Brass (reed), Synth Analogue (vesper), Strings Bowed (rosin) |
| **Attack** | 1 to 5 kHz, first 5 to 80 ms [estimate] | 6 to 12 dB below the body. High-passed at 200 to 400 Hz | Struck metal, wood, piano strings, a snare | Bells & Mallets Struck (anvil), Drum Kit (rudiment) |
| **Air** | above 5 kHz | 12 to 20 dB below the body, wide | Breath, bow noise, cymbal, wind | Texture Synth Weather (weather), Granular (mist) |
| **Noise** | any band, moving | About 6 dB below the main layer in a rise [snippet, S9] | Filtered noise, tape hiss, rain | Weather, Lo-fi (keepsake) |
| **Movement** | on top of the body | One slow change (4 to 30 s) and one quick one (1/8 or 1/16) [estimate] | Wobble, steps, grains | Movement in every tool, Shaper (tracer) |

Report 30 gives the planned Layer Synth four fixed jobs: Ground, Body, Air, Motion. That is right and easy to learn. Two things follow from this table. **Ground must be able to be a pure sub:** mono, dry, own limit. **Attack must be a part of every layer,** not a fifth layer: a short start sound with its own level, as in the attack-and-body synths of 1987 [memory].

### 1.2 What each layer does in a low hit [measured]

Five of our instruments, one low hit of two seconds on D and A, pressure rising in the first 0.8 s:

| Layer | Set to | Total without it | Largest change in one band |
|---|---|---|---|
| Brass, three players per note | -14 LUFS | -4.5 LU | -5.8 dB at 120 to 250 Hz |
| Saws, four per note, an octave down | -17 LUFS | -1.8 LU | -2.8 dB at 60 to 120 Hz |
| Struck plate | -22 LUFS | 0.0 LU | -2.4 dB at 4 to 8 kHz |
| Sine sub, 36 Hz | -19 LUFS | -0.2 LU | -1.4 dB at 20 to 60 Hz |
| Wind | -30 LUFS | -0.1 LU | -2.5 dB above 8 kHz |

- **The sub was nearly wasted.** The saws already sat at 36 Hz, so the extra sub changed its band by 1.4 dB only. Two layers may not own the same octave below 100 Hz. Cut one of them there.
- **Loudness meters hardly see sub and air.** So a level knob per layer needs a picture of the bands beside it.
- **A test for presets:** a layer earns its place if its own band changes by at least 3 dB when it is muted. None of our three small layers passes that in this first draft.
- The stack peaked at +0.2 dBFS at -11.4 LUFS. Four or five layers need a guard at the end.

### 1.3 Rules found in more than one guide [S1 to S4, snippet]

- Cut every layer to its band *first*, then join them with one shared compressor, a little shared dirt and one shared room.
- The sub stays out of the reverb and in the middle.
- A little saturation on the sub, so that a telephone can play it.
- Build-up, hit and tail may come from three different sounds.

---

## 2. The techniques one by one

Each block says how it is made, with which values, what we have, and what is missing.

### 2.1 Doubling and detuning of ensembles

1. Copy the part 4 to 8 times. 2. Give each copy its own slowly wandering pitch. 3. Give each its own delay *and* its own start time. 4. Give each its own place and its own body colour. 5. Leave everything below about 110 Hz alone.

- **Values.** Pitch spread 5 to 14 cents within a string section, 20 to 26 in choirs [read, 32 §B1]. In one test (17 listeners) pitch and time together scored 3.0 of 5, pitch and colour 2.6, time and colour 2.3, all three 3.2 [read, P1]. Starts 24 to 50 ms apart [read, 32].
- **How many** [measured, model of one partial over 20 s, spread 5, 12 and 20 cents]:

| Copies | 1 | 2 | 4 | 8 | 16 | 32 | 48 |
|---|---|---|---|---|---|---|---|
| Level | 0 dB | +3 | +6 | +9 | +12 | +15 | +17 |
| Wobble (standard deviation) | 0 dB | 7.7 | 5.5 | 5.4 | 5.4 | 5.4 | 5.6 |

  The wobble is the slow rise and fall that makes two copies sound "phasey". It settles at four. This agrees with listeners, who say "ensemble" from four players on [read, 32 §B1].
- **Ours.** Doubler (twin) with 1 to 8 copies, to 50 cents and 60 ms; Chorus, voice Ensemble (sway); players per note in Strings 4, Voice Synth 4, Winds & Brass 3; Synth Analogue "Solo x 12".
- **Measured on one solo cello-like note:** likeness of left and right falls from 0.56 to 0.35 with Doubler at its start values, to 0.33 with Doubler and Ensemble in a row, and is 0.39 with four real players in Strings. The loss in mono stays between 1.5 and 1.8 LU.
- **Missing.** Own *start* per copy in Doubler (it delays all alike for the whole note). A third to fourth player and separate bodies in brass (32 has the plan).

### 2.2 Dynamics by crossfading layers with one control

1. Take 3 to 5 versions of the sound, soft to loud. 2. One control blends neighbours with curves of equal power. 3. The same control opens the filter or adds upper partials. 4. A second control changes only the volume. 5. Smooth the control over 20 to 60 ms.

- **Values.** Sampled orchestras use 3 to 5 levels; controller 1 changes colour and level, controller 11 only the level [snippet, S10, S11]. Players of these libraries warn that using both at once doubles the change, and that with four levels only four of 127 positions are free of blending [snippet, S12]. In a game score one "combat intensity" adds layers, with a higher threshold on the way up than on the way down, so that nothing flickers [snippet, S13].
- **Ours, pressure from 0 to 1 at one strength of strike** [measured]:

| Instrument | Louder by | Brighter by |
|---|---|---|
| Struck, bowed (anvil) | 7.1 LU | 0.07 octaves |
| Voice Synth (vowel) | 6.6 | 0.88 |
| Winds & Brass (reed) | 6.2 | 0.48 |
| Strings (rosin) | 6.0 | 0.39 |
| Weather | 6.0 | 0.51, up and down |
| Granular (mist) | 4.5 | 0.28 |
| String Machine (hearth) | 3.8 | 0.67 |
| Drone (hollow) | 3.1 | 1.41 |
| Synth Analogue (vesper) | 2.1 | 0.62 |

  Softest strike without pressure to hardest strike with full pressure, Dynamics and Pressure at 100 %: brass 15 LU and 1.0 octave, voices 21 LU and 1.9, strings 30 LU and 0.6 [measured].
- **Missing.** One gesture that covers 15 to 20 LU *and* one octave after the note has started. Modelled sound has one advantage here: it needs no blend between recordings, so there is no phase trouble between layers of the same player. Use blends only to let *other* layers in.

### 2.3 Ostinato and pulse

1. Hold a chord. 2. Pick chord tones; keep the rhythm and change only the pitches when the chord changes [snippet, S14]. 3. Three rows: low in 1/4 or 1/8, middle in 1/16, high in 1/16 or in threes. 4. Accent every third or fourth step. 5. Let the accent open the filter and lengthen the note. 6. Grow by adding rows and octaves, then by opening the filter, last by volume.

- **Values** [memory, estimate]. 90 to 140 beats a minute; a 1/16 at 120 lasts 125 ms, the note 40 to 80 of them; accents 4 to 8 dB; a dotted 1/8 echo at -12 dB; volume duck of 3 to 6 dB per beat. A repeated low tone (pedal) under the row acts like a clock [snippet, S15].
- **Ours.** Shaper with 32 points in time with the song, Filter, Delay, Ducker: chain 9 below. Movement has 16 steps. Groovebox (satchel) has its own steps.
- **Missing.** Rows that follow a held chord inside the instrument, one per layer (30, gap 7; rhythm work in 29).

### 2.4 Risers

1. Noise or a chord into a low-pass or band-pass. 2. Open it from about 150 Hz to 10 kHz in 8 bars. 3. Raise resonance, reverb share and pitch with it. 4. Take the bass away. 5. Stop dead, up to half a beat before the hit. 6. Never use the same one twice.

- **Values.** Resonance 5 to 20 %, reverb size 30 to 70 %, noise 6 dB under the tone [snippet, S8, S9]. Taking the bass out in the build-up is the common advice for dance music [snippet, S16].
- **Ours.** Filter, Frequency shift, Phaser, Reverb and Level under *one* macro (chain 7) rose from 340 to 8,449 Hz in 8 bars and from -22.3 to -15.3 LUFS. In the two seconds after the cut it was 11 LU quieter. On the way it once fell back by 1.5 LU [measured].
- **Missing.** The length: our longest synced movement is 8 bars, film and dance rises are 16 or 32 [read]. The landing: no tool knows when the next bar begins and works backwards from it. Landfall (19 §7.5) is the plan; make it a mode of the Layer Synth.

### 2.5 Falls and drops

1. Slow the sound down like a tape that stops, 100 to 30 % within 1/2 to 2 bars. 2. Close a low-pass from 18 kHz to 300 Hz. 3. Let a delay and a reverb catch the last note. 4. Under it, a sine falling one octave in 0.5 to 2 s.

- **Ours.** Half-time (slowtime) with Stop from 1/16 to 2 bars, Tape, Filter, Delay. Chain 8 moved the centre from 257 to about 70 Hz in two bars at a steady loudness (-18.5 to -21.5 LUFS) [measured]. Kick makes the falling sine.
- **Missing.** Nothing important. Known fault: Half-time is not transparent after the return to 100 % [read, KNOWN_FAULTS].

### 2.6 Braams

1. Low brass or saws, one note or a fifth, 30 to 120 Hz fundamentals. 2. Attack 10 to 40 ms, slow blare over 0.3 to 1 s, 2 to 4 s long. 3. Pitch down by octaves, or bend down with the wheel. 4. Drive the band above 110 Hz, leave the sub clean. 5. Rough it: beat it at half or a third of its pitch. 6. Dark long hall behind it, sub outside. 7. A struck metal on the front.

- **Values.** Five layers in one published recipe: distorted kick, high struck sound, treated cymbal, sub, atmosphere [snippet, S1]. Sub 800 ms or longer [snippet, S2].
- **Ours.** The stack of 1.2, chain 5 as its effects. Preset "Brass furnace" exists.
- **Missing.** *Roughness that follows the note* (2.7), and all of it under one key.
- **History, for the tag texts:** the origin is disputed between several composers and sound designers [snippet, S6]. Name nobody.

### 2.7 Roughness

Sound that beats 30 to 150 times a second alarms people. Alarms and screams use this range, speech beats at 4 to 5 per second [snippet, S17]. It works on instruments too: multiplying a tone by a wave at a third of its pitch raised its rating for roughness by 0.38 points of 10, and by up to 0.49 at full strength; the effect grows evenly with the amount [read, P2]. It costs one multiplication and one filter.

- **Ours** [measured, beating between 30 and 150 Hz, as a share of the level]: brass with Growl 0, 25, 50, 100 %: 1, 3, 6, 10 %. Tremolo at its limit of 24 Hz: 1 %. Frequency shift, direction Ring, mix 50 %, at half the pitch of the note 30 %, at a third 9 %, at 40 Hz 17 %.
- **Missing.** Ring stays at a fixed frequency when the note changes. Two small steps: let Ring follow the input's pitch at 1/2 or 1/3, and give Synth, Strings and Voice Synth a "Rough" target for pressure.

### 2.8 Impacts and booms

1. Three layers: transient, body, sub [snippet, S3]. 2. Everything under 200 Hz from *one* sound [snippet, S4]. 3. Shorten the attack layer to 30 to 80 ms. 4. Stretch the tail: hall, plate, reversed or slowed cymbal, 2 to 6 s. 5. Glue: compress, drive, clip.

- **Ours.** Kick to 4 s length and 25 Hz, Struck, Drum Kit, Transient Shaper, Rooms, Low end, Clipper: chain 6. The new pack "Orchestral Percussion" (32) will add real skins and gongs.
- **Missing.** One key for all three layers. **A trap in our own tools:** Shimmer swallows hits. With Swell at its start value of 90 ms a noise hit of 50 ms comes out 20 dB weaker, and a click of 0.4 ms not at all [measured]. Drum presets need Swell 0.

### 2.9 Whooshes

1. Noise, or any long texture. 2. Band-pass that opens and closes again while the volume swells and fades. 3. Pitch up on the approach, down after it. 4. Move from one side to the other at the loudest point. 5. High-pass at 80 to 100 Hz.

- **Values.** 0.5 to 1 s, about 0.8 s for a quick one; 4 to 5 s for a pass-by with resonance of 50 % or more; 1 to 3 kHz makes it cut through; large things are lower and slower [snippet, S7].
- **Physics of a pass-by at 5 m** [calculated]:

| Speed | Whole bend | Time for the middle 60 % of it | Level one second before |
|---|---|---|---|
| 10 m/s | 100 cents | 0.73 s | -7 dB |
| 30 m/s | 303 cents | 0.25 s | -16 dB |
| 60 m/s | 612 cents | 0.13 s | -22 dB |

- **Ours.** Weather, Filter, Tremolo with pan, Shaper drawing volume, filter and pan together. Rotary (whirl) has real Doppler, but only in a circle.
- **Missing.** A pass-by: one gesture that moves delay, level, tone and place together. It needs 75 to 510 ms of delay line for the speeds above. One mode in Modulation, or a "path" in the Rotary engine.

### 2.10 Drones

1. Two to six oscillators, or a slowed recording, in octaves and fifths, 3 to 10 cents apart. 2. Low-pass at 200 to 2,000 Hz. 3. Slow changes that never line up: 7, 11 and 17 s rather than 8 and 16. 4. Long delay of 1.5 s or more in stereo, so that moments return [snippet, S18]. 5. Pair a dark layer with an airy one, a mono one with a wide one [snippet, S18]. 6. A quiet reverb, because the drone already fills the gaps [snippet, S19].

- **Ours.** Drone (hollow), Weather, Granular, String Machine, Bowls, Wavetable; Movement "Drift". This is our strongest field.
- **Missing.** Drone has 6 voices and its loudness at 44.1 kHz differs by 2.2 LU from 48 kHz [read, evaluation cards]. Slow movement ends at 8 bars.

### 2.11 Bowed metal

1. A bank of 20 to 60 resonances that are *not* in a harmonic row. 2. Feed it with friction or soft noise instead of a hit. 3. Let it grow over 1 to 4 s. 4. Ring 5 to 30 s. 5. Pitch it down one or two octaves, or play it half as fast. 6. Two copies a few hertz apart, so that it beats.

- **What people use.** Waterphone, bowed cymbals, crotales and vibraphone; a rubber ball drawn over metal [snippet, S20].
- **Ours.** Struck: Bow, Scrape, Rise to 4 s, Decay to 30 s, Stretch, shape from string to bell; Bowls: rub, water, beat; Resonator on any sound (chain 10).
- **Missing.** Struck gets 7 LU louder under the bow but only 0.07 octaves brighter [measured]. A real plate gets much brighter [memory]. Let bow pressure raise Bright.

### 2.12 Prepared and processed acoustic sounds

1. Record something small and close. 2. Pitch it down 12 to 24 semitones by playing it slower. 3. Freeze or grain it. 4. Resonate it in the key of the piece. 5. Give it a large room. 6. Lay it under the real instrument at -12 to -20 dB, so that nobody hears it as an extra sound [estimate].

- **Evidence.** A composer's bass waterphone became "endless samples", reworked into the score [snippet, S20]. Electric motors and boats were recorded and tuned to the tempo of the music for two well-known scores [snippet, S21]. Razor blades on strings gave one film villain his tone: two notes, one held, one sliding [snippet, S22].
- **Ours.** Every effect in the list. Struck has "string" and "box" for prepared strings.
- **Missing.** The door: no tool of ours loads a recording yet. Sampler Slices and Keys are planned [read, REBUILD]. Until then Live's own Simpler in front of our chains does the job.

### 2.13 Grain clouds

- **Made by** cutting the sound into short windows and scattering them in time, pitch and place.
- **Values.** Grains of 10 to 100 ms; 0.1 to 20 per second make a rhythm, hundreds a cloud; very short grains turn into noise; length times density is the overlap [snippet, S23]. For pads 100 to 400 ms with an overlap of 4 to 10 [estimate].
- **Ours.** Granular FX (cloudbank) 10 to 1,500 ms, 1 to 200 per second; Granular (mist) as an instrument. Chain 4.
- **Missing.** Grains below 40 ms buzz [read, KNOWN_FAULTS]. Texture is a hidden volume knob: it changes the level by 6.3 LU and the centre by 0.02 octaves [measured]. Level it.

### 2.14 Spectral freezes

- **Made by** a transform over long windows, holding the strengths of the partials and giving them random phases. Very long windows (0.25 s and more, up to seconds) give the well-known "stretched" sound [snippet, S24].
- **Values.** Window 85 to 340 ms for held chords; fade in 60 to 400 ms; two frozen layers a few cents apart.
- **Ours.** Freeze (stillness): Blur to 30 s, Hold, Smear, Tilt. Chain 3. Hold in Smooth and Shimmer works without the 85 ms delay.
- **Missing.** Tilt moves the loudness by 14.3 LU from end to end [measured]. Level it. Nothing can yet play a frozen sound from the pads.

### 2.15 Long reverbs in series

- **Made by** a short dense room (0.7 to 2.5 s) into a long one (5 to 15 s). Guides use it to spread echoes that are too clear, and advise about 0.7, 1.2 and 5 s for a set of three [snippet, S25].
- **What it really does** [measured with a click]:

| Chain, all wet | Loudest after | -20 dB after | -60 dB after |
|---|---|---|---|
| 2.5 s alone | under 50 ms | 0.4 s | 1.7 s |
| 10 s alone | 100 ms | 1.2 s | 6.1 s |
| 2.5 s into 10 s | 150 ms | 1.4 s | 6.5 s |
| 10 s into 10 s | 200 ms | 2.1 s | 8.1 s |
| 2.5 s into Shimmer 12 s | 550 ms | 4.2 s | 12.2 s |

  Two in a row do **not** add their lengths. They soften the start. So use the second one for *swell*, not for length.
- **Ours.** Everything is there. Chain 2.
- **Missing.** Only words: a preset group "Into another reverb" with Pre-delay 0 and Early 0.

### 2.16 Parallel dirt

- **Made by** a copy of the sound, driven hard, cut below 100 to 200 Hz and above 6 to 10 kHz, and mixed under the clean one. Parallel compression sits 12 to 18 dB under the dry drums; for distortion the only advice found was "very low, just grit" [snippet, S26].
- **Ours.** Mix in Saturation, Tape, Amp and Clipper is lined up inside [measured for Saturation: 0.0 dB error]. "Clean below" keeps the low end.
- **Traps** [measured]: the dry path in a Rack beside our Drive without correction is 1.7 ms early, with holes of 44 dB. And Mix in the Amp tool dips: at 50 % the sound is 3.0 LU quieter with the small speaker, 1.3 LU with the large one.
- **Missing.** A Mix that keeps the loudness where the wet sound is unrelated to the dry one.

### 2.17 Tape and speaker, the sound played again in a room

1. Play the finished sound through a loudspeaker in a real room. 2. Record it with one near and one far microphone. 3. Turn the speaker or walk with the microphone. 4. Blend with the clean sound, as much as the picture needs. In film this is called *worldizing*; one famous case turned the speaker through 180 degrees while the microphone moved at random [snippet, S27]. A film mixer does the same with synths so that they sit beside an orchestra [snippet, S28].

- **Values.** Speaker band 150 Hz to 4 kHz for a small one, room 0.3 to 0.8 s, 20 to 50 % [estimate]. Tape: 1 to 3 cents of wobble for warmth, 15 to 45 for a memory [estimate].
- **Ours.** Tape (reel), Lo-fi (keepsake), Amp with the cabinet "Pocket", Rooms: chain 12.
- **Missing.** Rooms loads no recorded spaces. The microphone does not move. In the Amp tool the Mic knob changes the small speaker by 0.1 octaves only [measured].

### 2.18 Endlessly rising tones

1. Eight to ten sines, one octave apart. 2. All rise together. 3. A fixed bell curve over the pitch range fades each one in at the bottom and out at the top. 4. When the top one is silent it starts again at the bottom.

- **Values.** One octave in 8 to 30 s. Works best with fairly pure sounds [snippet, S21]. In music it can be done with three octaves of the same rising part, the top one fading out and the bottom one in [snippet, S29].
- **Calculated for this report:** with octaves from 30 Hz up and a raised-cosine curve over 6, 8 or 10 octaves, the loudness varies by 0.02 LU and the centre not at all over a full cycle. With fifths instead of octaves 0.09 LU and 0.03 octaves. The method is safe. A window of 8 octaves is enough.
- **Ours.** The Phaser's Rise and Fall has no seam, but moves notches, not tones. Frequency shift with feedback gives an "endless" colour.
- **Missing.** The tone itself. It is the only new sound source in this list, and it is small: a mode in Additive (partials), or the climbing tone of Landfall with "never arrive". Price: 8 sines per note [estimate].

### 2.19 Movement in space

- **Left and right:** level and up to 1 ms of delay. **Near and far:** minus 6 dB per doubling of the distance, duller, more room. **Around:** filters like those of the ear. **Growing:** width from 0 to 100 % over the rise, back to mono at the hit.
- **Ours.** Tremolo with pan, Rotary, Width in three bands, spread in most tools; Movement can turn all of them.
- **Missing.** One control for distance (level, tone and room together); the pass-by of 2.9. More than two channels: not now.

### 2.20 The table in one view

| | Techniques |
|---|---|
| **Can do today (11)** | Doubling, falls, impacts as a stack, sub booms, drones, bowed metal, grain clouds, freezes, reverbs in series, parallel dirt, tape |
| **In part (8)** | One-hand dynamics (too small), pulse (no rows), braams (not under one key, roughness fixed), whooshes (no pass-by), own recordings (Sampler planned), speaker in a room (does not move), endless rise (colour, no tone), space (no distance) |
| **Missing (2)** | Several layers under one key and one hand; rises that land |

Counted by me from the control lists of the 70 engines [read, judged].

---

## 3. Several effects at once

### 3.1 Which orders are used

No statistics exist that I could find. Even a paper of 2026 on automatic effect chains uses random chains and gives no numbers of use. It does show how much the choice matters: with the right effects in the right order, listeners gave 60.6 points, with a fixed "universal" chain between 19.9 and 30.6, untreated 54.9, the real mix 96.6 [read, P3]. **In that test one fixed chain for everything was worse than none.** So: many small chains with a purpose, not one big one.

The usual order in guitar guides, which most multi-effects follow: compressor, filter or EQ or pitch, drive, modulation, delay, reverb [snippet, S30]. When order matters: with distortion and with effects that change over time, such as chorus. Chorus after distortion and distortion after chorus are different sounds. For the others the order can hardly be heard back out of the result: a trained model names the effects with 0.99 accuracy, their order with 0.76 [read, P4].

| Pair | Usual order | Turned round | Which when |
|---|---|---|---|
| Drive, reverb | Drive first: clear tail | Tail distorts, grows together into a wall | Wall, ambient guitar, trailer tails |
| Drive, chorus | Drive first: wide and clean | Chorus beats inside the distortion: thick, rough | Shoegaze, big leads |
| Drive, filter | Filter first: drive reacts to the filter | Filter last: tames the drive | First for bass, last for a rise |
| Compressor, reverb | Compressor first: even input | Reverb pumps with the hits | Second for a drum room |
| Reverb, gate or shaper | Reverb first, then cut: the 1980s drum | Shaper first: rhythm with a normal room | First for hits and pulses |
| Delay, reverb | Delay first: echoes move back | Nearly the same | Either |
| Pitch, reverb | Pitch *inside* the reverb: Shimmer | Pitch before it: one harmony | Inside for halos |
| Freeze, anything | Freeze early, move it afterwards | Freeze last: everything stands still | Early |
| EQ, drive | Cut lows before the drive | Shape after it | Both, small steps |
| Width, bass in mono, limiter | Always last, in this order | no | |

Marks: orders [snippet S30, memory], what they sound like [estimate], except this [measured], one chord phrase, reverb of 5 s at 50 %:

| Chain | Tail 1 s after the last note | Tail 3 s after | Loudness |
|---|---|---|---|
| Reverb alone | -17.9 dB | -42.6 | -17.7 LUFS |
| Fuzz 24 dB, then reverb | -16.1 | -41.6 | -17.8 |
| Reverb, then fuzz 24 dB | **-4.4** | **-25.7** | -18.6 |
| Tube 24 dB, then reverb | -16.5 | -42.3 | -17.6 |
| Reverb, then tube 24 dB | -10.7 | -35.0 | -18.5 |

### 3.2 How others steer much with little

| Product | What you touch | What it moves | What to learn |
|---|---|---|---|
| Three effects by one maker [S31, snippet] | A square, one macro per direction, plus Mix | Any controls, by dragging; one of them up to 152 controls, with a range for each | Square plus ranges. Advanced view behind it |
| Transition effect [S32, snippet] | One knob | Seven slots out of 18 effects, by hand or in time | One gesture is enough for a transition. Critics missed equal loudness along the way and an output meter: our rule 7 |
| Shaper family, "all effects at once" plugins [S33, snippet] | Drawn curves; one "dictator" control over eight effects | Volume, filter, time, drive | A drawn curve is a control for rhythm |
| Studio pedal [S34, snippet] | Three knobs at a time out of six chosen ones; one knob that moves several | Two effects in a row or side by side | Two good effects with six chosen controls beat ten with sixty |
| Large film synth [S35, snippet] | One set of common controls over four layers | Filters, envelopes, effects of all layers | Common controls first, each layer behind them |
| Our own Corners (18 §4.1), not built | A square with four settings | Everything | Fits every tool; on Push two encoders or one pad with slide |

**Common to all:** one gesture for "how much", one for "which way", one Mix. The rest is behind a button.

### 3.3 Eight places, always the same

| Encoder | Name | It means | Loudness from end to end |
|---|---|---|---|
| 1 | **Push** | More of what this chain is for | 5 to 9 LU on big sounds, else under 4 |
| 2 | **Tone** | Dark to bright, half an octave or more | within 2 of the start |
| 3 | **Dirt** | Clean to broken | within 2 of the start |
| 4 | **Motion** | Still to restless | within 2 of the start |
| 5 | **Space** | Near to far | within 2 of the start |
| 6 | **Length** | Short to long | within 2 of the start |
| 7 | **Weight** | Thin to heavy, below 200 Hz | free, it is a bass control |
| 8 | **Mix** | Untouched to all | under 3, a goal, not measured |

This keeps the "first eight" habit of our tools and works for a hand without looking. Put pressure on Push and slide on Tone as soon as effects can hear notes (20). Report 33 found that fixed names fail in some *tools*, because the engines differ. Here they hold, because a chain is built around them.

---

## 4. Twelve chains

**How to read them.** Tools from left to right. In brackets what stays fixed; everything not named stays at its start value. The macro table gives the start position, what the macro moves and how far. Values are the plugin's own text. Then what a script measured: loudness with the macro at 0 and at 100 % against the start setting, and *change*, the mean difference of the two ends over all twelfths of an octave above 80 Hz, frame by frame, loudness taken out. Two runs of the same setting differ by the number after "repeats differ". A macro whose change is not clearly above that does little that this measure can see. It does not see width, sound below 80 Hz, or slow wobbles.

**Mix** (macro 8) is not in the tables: a Rack with two chains, "Dry" (empty) and "Effect", the macro on both volumes. Live must line the two up [memory, test on the first day]. Mix was not measured.

**Input for the measurement:** our own instruments at -20 LUFS, 8 seconds, 120 beats a minute. *Load* is the mean share of one core, first in my run, then the sum of our load table at blocks of 64. *Delay* is the sum the host has to correct. The settings are drafts for the ear: nobody has heard them.

### 4.1 Section

One solo string or voice becomes a group. For leads and thin samples.

**Drive, Saturation** (Character Tube, Clean below 100 Hz) → **Pitch, Doubler** (Voices 8, Delay 24 ms, Width 100 %, Keep below 110 Hz) → **Modulation, Chorus** (Voice Ensemble, Keep below 120 Hz) → **Reverb, Rooms** (Place A Concert hall, Place B Cathedral, Pre-delay 25 ms, Low cut 120 Hz) → **EQ, Bands** (Low freq 160 Hz) → **Utility, Level** (Gain 1 dB)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 60 % | Doubler: Mix 10 % to 75 %, Detune 6 ct to 18 ct; Chorus: Mix 10 % to 50 % | +0.9 / -0.6 LU | 3.5 dB |
| Tone | 50 % | Saturation: Tone -60 % to 60 %; Doubler: Tone 3 kHz to 16 kHz; Rooms: Tone -50 % to 40 % | +1.1 / -0.2 LU | 4.8 dB |
| Dirt | 20 % | Saturation: Drive 0 dB to 34 dB | -0.1 / +0.1 LU | 3.5 dB |
| Motion | 40 % | Doubler: Drift 5 % to 80 %; Chorus: Depth 5 % to 85 %, Rate 0.1 Hz to 1.2 Hz | +0.1 / +0.6 LU | 2.4 dB |
| Space | 45 % | Rooms: Mix 0 % to 55 % | +0.1 / -0.9 LU | 3.2 dB |
| Length | 35 % | Rooms: Decay 60 % to 220 % | -0.1 / -0.1 LU | 2.9 dB |
| Weight | 50 % | Bands: Low gain -9 dB to 6 dB | -0.4 / +0.2 LU | 2.5 dB |

Measured: -20.1 LUFS, peak -9.1 dBFS, centre 978 to 1160 Hz, width 31 to 43 %, in mono -1.8 LU. Load 8.6 % (6 % in the table). Delay 82 samples, 1.7 ms. Repeats differ by 1.5 dB. Six random positions: -0.8 to +1.8 LU, highest peak -6.7 dBFS.

### 4.2 Halo

A pad above and behind any chord, with an octave and a fifth that climb.

**Drive, Saturation** (Character Tube, Clean below 150 Hz) → **Modulation, Chorus** (Voice Space, Rate 0.4 Hz, Keep below 150 Hz) → **Reverb, Smooth** (Size 30 %, Pre-delay 12 ms, Low cut 150 Hz, Duck 0 dB) → **Reverb, Shimmer** (Interval Octave up, Second Fifth up, Blend 25 %, Swell 250 ms, Duck 3 dB) → **Utility, Level** (Mono below 100 Hz)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 50 % | Shimmer: Mix 15 % to 75 %, Amount 15 % to 65 %; Level: Gain 0 dB to 4 dB | +0.1 / +1.1 LU | 9.8 dB |
| Tone | 50 % | Saturation: Tone -70 % to 60 %; Shimmer: Damping 80 % to 15 % | +0.8 / -0.8 LU | 6.3 dB |
| Dirt | 20 % | Saturation: Drive 0 dB to 24 dB | +0.0 / +0.1 LU | 3.7 dB |
| Motion | 40 % | Chorus: Mix 0 % to 60 %, Depth 20 % to 80 %; Shimmer: Motion 10 % to 80 % | -0.1 / +0.6 LU | 3.2 dB |
| Space | 40 % | Smooth: Mix 0 % to 60 %, Decay 0.8 s to 3 s | -0.3 / -0.3 LU | 3.1 dB |
| Length | 60 % | Shimmer: Decay 2 s to 25 s | +0.5 / -0.1 LU | 7.0 dB |
| Weight | 50 % | Shimmer: Low cut 600 Hz to 70 Hz | -0.2 / +0.0 LU | 4.1 dB |

Measured: -20.2 LUFS, peak -9.3 dBFS, centre 323 to 376 Hz, width 20 to 33 %, in mono -0.8 LU. Load 16.9 % (14 % in the table). Delay 82 samples, 1.7 ms. Repeats differ by 1.8 dB. Six random positions: -0.4 to +2.1 LU, highest peak -7.2 dBFS.

### 4.3 Held chord

Every chord melts into a bed that never ends. 87 ms late: for held sounds and returns, not for playing.

**Reverb, Freeze** (Mix 100 %, Fade in 400 ms) → **Drive, Saturation** (Character Smooth, Clean below 120 Hz) → **Modulation, Chorus** (Voice Ensemble, Rate 0.12 Hz, Keep below 150 Hz) → **Reverb, Smooth** (Size 100 %, Pre-delay 40 ms, Low cut 90 Hz, Duck 0 dB) → **Utility, Level** (Gain -3 dB, Mono below 100 Hz)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 60 % | Freeze: Blur 0.3 s to 20 s | -1.9 / +1.0 LU | 5.8 dB |
| Tone | 50 % | Freeze: High 900 Hz to 18 kHz; Saturation: Tone -80 % to 70 % | +1.0 / -1.0 LU | 4.7 dB |
| Dirt | 20 % | Saturation: Drive 0 dB to 24 dB | -0.1 / -0.1 LU | 4.8 dB |
| Motion | 40 % | Freeze: Drift 0 % to 90 %; Chorus: Mix 0 % to 50 % | +0.4 / -0.9 LU | 3.7 dB |
| Space | 50 % | Smooth: Mix 0 % to 70 %, Decay 3 s to 15 s | -0.8 / -0.2 LU | 4.8 dB |
| Length | 20 % | Freeze: Smear 0 % to 70 % | +0.0 / -1.0 LU | 7.4 dB |
| Weight | 60 % | Freeze: Low 400 Hz to 40 Hz | -1.5 / -0.1 LU | 4.5 dB |

Measured: -21.1 LUFS, peak -10.3 dBFS, centre 323 to 293 Hz, width 20 to 28 %, in mono -0.5 LU. Load 10.5 % (10 % in the table). Delay 4178 samples, 87.0 ms. Repeats differ by 2.4 dB. Six random positions: -2.5 to -0.2 LU, highest peak -9.9 dBFS.

### 4.4 Grain cloud

Plucks, keys or voices become a cloud of pieces with echoes.

**Granular FX** (Mix 100 %, Notes Octaves, Position 400 ms, Spread 90 %) → **Drive, Saturation** (Character Diode, Clean below 150 Hz) → **Delay** (Time 1/8D, Character Tape, Diffuse 70 %, Ping-pong 100 %, Duck 0 dB) → **Reverb, Smooth** (Size 90 %, Decay 7 s, Duck 0 dB, Low cut 150 Hz) → **Utility, Level** (Gain 2.5 dB, Mono below 100 Hz)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 40 % | Granular FX: Density 6 to 90, Scatter 0 % to 45 % | -0.6 / -0.3 LU | 7.4 dB |
| Tone | 40 % | Saturation: Tone -80 % to 70 % | +0.7 / -1.4 LU | 5.6 dB |
| Dirt | 15 % | Saturation: Drive 0 dB to 24 dB | +0.2 / +0.0 LU | 3.9 dB |
| Motion | 40 % | Granular FX: Backwards 0 % to 70 %, Spray 50 ms to 1.6 s; Delay: Wobble 5 % to 60 % | +0.4 / +0.3 LU | 7.6 dB |
| Space | 50 % | Granular FX: Haze 0 % to 60 %; Delay: Mix 0 % to 40 %; Smooth: Mix 0 % to 60 % | +0.3 / -1.1 LU | 7.7 dB |
| Length | 50 % | Granular FX: Size 60 ms to 900 ms; Delay: Feedback 15 % to 75 % | -0.9 / -0.3 LU | 6.8 dB |
| Weight | 60 % | Granular FX: Low cut 400 Hz to 40 Hz | -1.1 / +0.0 LU | 4.5 dB |

Measured: -20.2 LUFS, peak -6.9 dBFS, centre 912 to 847 Hz, width 6 to 34 %, in mono -1.0 LU. Load 14.6 % (12 % in the table). Delay 82 samples, 1.7 ms. Repeats differ by 2.9 dB. Six random positions: -0.8 to +0.5 LU, highest peak -6.1 dBFS.

### 4.5 Big brass

Low brass or saws become a trailer blast. Hold one low chord and turn Push.

**Drive, Saturation** (Character Fuzz, Clean below 70 Hz) → **Pitch, Doubler** (Voices 6, Delay 18 ms, Keep below 130 Hz) → **Compressor, Multiband** (Low split 110 Hz, Push up 60 %, Push down 60 %) → **EQ, Bands** (High mid freq 1.4 kHz, High mid Q 0.6) → **Modulation, Tremolo** (Beat Free, Rate 5 Hz, Pan 0 %, Harmonic 40 %, Drift 30 %) → **Reverb, Rooms** (Place A Cathedral, Place B Steel plate, Morph 30 %, Low cut 140 Hz, Pre-delay 30 ms) → **Utility, Low end** (Mono below 110 Hz, Low band 110 Hz) → **Utility, Level**

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 50 % | Doubler: Mix 10 % to 50 %; Multiband: Depth 5 % to 55 %; Bands: High mid gain -3 dB to 6 dB; Level: Gain -1 dB to 6 dB | -3.1 / +4.0 LU | 4.6 dB |
| Tone | 50 % | Saturation: Tone -60 % to 60 % | +0.0 / +0.4 LU | 4.1 dB |
| Dirt | 30 % | Saturation: Drive 0 dB to 34 dB | -1.2 / +1.5 LU | 4.1 dB |
| Motion | 35 % | Doubler: Detune 4 ct to 35 ct, Drift 5 % to 70 %; Tremolo: Depth 0 % to 55 % | -0.3 / +0.3 LU | 1.7 dB |
| Space | 40 % | Rooms: Mix 0 % to 40 %; Level: Width 110 % to 150 % | +0.5 / -1.6 LU | 8.5 dB |
| Length | 40 % | Rooms: Decay 60 % to 300 % | +0.2 / +0.1 LU | 5.1 dB |
| Weight | 35 % | Low end: Sub 0 % to 60 %, Harmonics 0 % to 45 % | +0.0 / +0.4 LU | 1.1 dB |

Measured: -19.9 LUFS, peak -7.1 dBFS, centre 124 to 171 Hz, width 9 to 22 %, in mono -0.3 LU. Load 10.6 % (8 % in the table). Delay 82 samples, 1.7 ms. Repeats differ by 0.9 dB. Six random positions: -1.6 to +4.6 LU, highest peak -2.0 dBFS.

### 4.6 Big hit

Any drum or struck sound becomes an impact with a long tail.

**Transient Shaper** (Hit length 30 ms, Tail time 900 ms) → **Drive, Saturation** (Character Fuzz, Clean below 90 Hz) → **Reverb, Rooms** (Place A Cathedral, Place B Steel plate, Low cut 120 Hz, Pre-delay 10 ms, Size 160 %) → **Utility, Low end** (Mono below 120 Hz, Low band 100 Hz, Sub below 45 Hz) → **EQ, Bands** (Low freq 90 Hz) → **Drive, Clipper** (Ceiling -1 dB)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 50 % | Transient Shaper: Attack 1 dB to 9 dB; Rooms: Morph 0 % to 70 %; Clipper: Drive 0 dB to 4 dB | -4.9 / +4.1 LU | 3.8 dB |
| Tone | 50 % | Saturation: Tone -100 % to 100 % | +0.1 / +0.0 LU | 4.1 dB |
| Dirt | 35 % | Saturation: Drive 0 dB to 34 dB | -1.7 / +1.0 LU | 4.4 dB |
| Motion | 10 % | Rooms: Build-up 0 ms to 1.5 s | +0.0 / -2.0 LU | 4.3 dB |
| Space | 50 % | Rooms: Mix 8 % to 45 % | +1.8 / -0.7 LU | 5.8 dB |
| Length | 50 % | Transient Shaper: Sustain -9 dB to 12 dB; Rooms: Decay 50 % to 350 % | +1.1 / +0.2 LU | 7.4 dB |
| Weight | 40 % | Low end: Sub 0 % to 100 %, Harmonics 0 % to 60 %; Bands: Low gain -9 dB to 3 dB | -0.7 / +1.1 LU | 0.9 dB |

Measured: -19.7 LUFS, peak -1.0 dBFS, centre 93 to 295 Hz, width 5 to 20 %, in mono -0.1 LU. Load 11.4 % (9 % in the table). Delay 266 samples, 5.5 ms. Repeats differ by 0.0 dB. Six random positions: -2.7 to +3.6 LU, highest peak -0.9 dBFS.

### 4.7 Rise

Noise or a chord climbs into the next part. Start Push at 0, turn it to 100 % over the bars before the hit, then cut.

**Filter** (Filter A Band-pass, Filter B High-pass 12, LFO depth 0 %, Envelope 0 %, Keep bass 0 %) → **Pitch, Frequency shift** (Direction Up, Feedback 70 %, Delay 120 ms, Low bypass 20 Hz, Width 60 %) → **Modulation, Phaser** (Motion Rise, Stages 12, Feedback 50 %, Centre 1.2 kHz, Spread 80 %) → **Reverb, Smooth** (Duck 0 dB, Low cut 250 Hz, Pre-delay 0 ms, Size 80 %) → **EQ, Bands** (Low type Low cut 24, Low gain 0 dB) → **Utility, Level**

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 0 % (measured from 50 %) | Filter: Cutoff 180 Hz to 7 kHz, Resonance 12 % to 38 %; Frequency shift: Mix 0 % to 45 %; Phaser: Rate 0.08 Hz to 0.9 Hz; Level: Gain 3 dB to 18 dB | -2.9 / +6.1 LU | 13.5 dB |
| Tone | 20 % | Filter: Morph 0 % to 60 % | +0.9 / +1.2 LU | 4.9 dB |
| Dirt | 30 % | Filter: Drive 0 dB to 24 dB, Output 1 dB to -1.5 dB | +0.7 / +0.6 LU | 1.5 dB |
| Motion | 50 % | Frequency shift: Shift 0.5 Hz to 40 Hz; Phaser: Mix 0 % to 60 % | +1.0 / -1.0 LU | 5.4 dB |
| Space | 60 % | Smooth: Mix 0 % to 60 % | -0.4 / +0.4 LU | 3.3 dB |
| Length | 50 % | Smooth: Decay 0.8 s to 10 s | +0.1 / -0.3 LU | 3.8 dB |
| Weight | 50 % | Bands: Low freq 220 Hz to 30 Hz | -0.1 / +0.0 LU | 3.1 dB |

Measured: -19.9 LUFS, peak -10.0 dBFS, centre 1180 to 1177 Hz, width 28 to 39 %, in mono -1.5 LU. Load 12.3 % (12 % in the table). Delay 75 samples, 1.6 ms. Repeats differ by 0.1 dB. Six random positions: -0.8 to +4.4 LU, highest peak -8.1 dBFS.

### 4.8 Fall

The music sinks like a stopping tape and leaves its echo. Push from 0 to 100 % within one or two bars.

**Stutter, Half-time** (Window 1/4, Snap speed Free, Glide 250 ms, Crossfade 25 ms) → **Drive, Tape** (Speed 7.5 ips, Hiss -90 dB) → **Filter** (Filter A Low-pass 24, Morph 0 %, LFO depth 0 %, Envelope 0 %, Drive 0 dB, Resonance 15 %) → **Delay** (Time 1/4, Character Tape, Diffuse 40 %, Duck 3 dB) → **Reverb, Smooth** (Size 90 %, Duck 0 dB, Low cut 120 Hz) → **EQ, Bands** (High freq 600 Hz) → **Utility, Level** (Gain 4 dB)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 0 % (measured from 50 %) | Half-time: Speed 100 % to 30 %; Tape: Wow 0 ct to 45 ct; Filter: Cutoff 18 kHz to 350 Hz | -0.5 / -1.1 LU | 15.4 dB |
| Tone | 60 % | Bands: High gain -12 dB to 6 dB | -0.5 / +0.6 LU | 5.2 dB |
| Dirt | 40 % | Tape: Drive -6 dB to 24 dB | -0.3 / +0.7 LU | 3.9 dB |
| Motion | 10 % | Tape: Flutter 0 ct to 35 ct | +0.0 / +0.0 LU | 1.5 dB |
| Space | 40 % | Delay: Mix 0 % to 45 %; Smooth: Mix 0 % to 45 % | +0.1 / -1.6 LU | 6.9 dB |
| Length | 40 % | Delay: Feedback 10 % to 80 %; Smooth: Decay 1.5 s to 12 s | +0.1 / -0.3 LU | 2.4 dB |
| Weight | 50 % | Filter: Keep bass 30 % to 100 % | -1.5 / +1.3 LU | 1.3 dB |

Measured: -18.7 LUFS, peak -7.9 dBFS, centre 323 to 163 Hz, width 20 to 23 %, in mono -0.3 LU. Load 15.4 % (16 % in the table). Delay 245 samples, 5.1 ms. Repeats differ by 0.1 dB. Six random positions: -1.9 to +1.9 LU, highest peak -4.6 dBFS.

### 4.9 Pulse

A held chord becomes a pattern in 1/16 with echoes, ducked by the beat.

**Modulation, Shaper** (Shape Trance gate, Length 1 bar, Filter 0 %, Run Beat) → **Filter** (Filter A Low-pass 24, Morph 0 %, LFO depth 0 %, Keep bass 60 %, Release 90 ms) → **Delay** (Time 1/8D, Character Analog, Ping-pong 100 %, Duck 6 dB, Low cut 250 Hz) → **Reverb, Smooth** (Decay 2.2 s, Size 45 %, Low cut 250 Hz, Duck 0 dB) → **Ducker, Volume** (Rate 1/4, Length 70 %, Split 180 Hz) → **Utility, Level** (Gain 5 dB)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 50 % | Shaper: Volume 55 % to 100 %; Filter: Cutoff 300 Hz to 4 kHz | +0.2 / -0.5 LU | 8.6 dB |
| Tone | 30 % | Filter: Resonance 5 % to 60 % | +0.7 / -0.2 LU | 3.9 dB |
| Dirt | 30 % | Filter: Drive 0 dB to 30 dB, Output 1 dB to -2 dB | +0.7 / +1.7 LU | 5.0 dB |
| Motion | 50 % | Filter: Envelope 0 % to 70 %; Delay: Mix 0 % to 45 % | +0.6 / -1.8 LU | 8.7 dB |
| Space | 40 % | Delay: Diffuse 0 % to 70 %; Smooth: Mix 0 % to 55 % | +0.4 / -1.2 LU | 2.5 dB |
| Length | 60 % | Shaper: Smooth 70 % to 2 % | -0.8 / +0.3 LU | 5.1 dB |
| Weight | 40 % | Volume: Amount 0 % to 85 % | +0.9 / -1.2 LU | 3.4 dB |

Measured: -20.8 LUFS, peak -8.6 dBFS, centre 332 to 376 Hz, width 22 to 24 %, in mono -0.1 LU. Load 12.1 % (13 % in the table). Delay 153 samples, 3.2 ms. Repeats differ by 0.0 dB. Six random positions: -2.3 to +3.4 LU, highest peak -6.0 dBFS.

### 4.10 Metal

Drums or noise sound like bowed and struck sheets.

**Resonator** (Scale Chromatic, Voices 24, Octave 3, Detune 14 ct, Struck at 9 %) → **Pitch, Frequency shift** (Direction Ring, Feedback 0 %, Delay 0.5 ms, LFO shape Wander, LFO rate 0.15 Hz, Width 40 %) → **Drive, Saturation** (Character Fuzz, Clean below 120 Hz) → **Reverb, Rooms** (Place A Thin foil, Place B Glass bells, Morph 35 %, Low cut 150 Hz) → **Utility, Level** (Gain -2 dB, Mono below 100 Hz)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 55 % | Resonator: Mix 30 % to 90 %; Frequency shift: Mix 0 % to 45 % | -0.1 / -2.0 LU | 2.5 dB |
| Tone | 50 % | Resonator: Brightness 15 % to 90 % | -1.4 / +1.7 LU | 7.1 dB |
| Dirt | 20 % | Saturation: Drive 0 dB to 30 dB | -0.1 / -0.1 LU | 5.0 dB |
| Motion | 35 % | Frequency shift: Shift 17 Hz to 400 Hz, Motion 0 % to 80 % | +0.2 / +0.1 LU | 1.4 dB |
| Space | 45 % | Rooms: Mix 0 % to 60 % | -0.9 / +1.7 LU | 5.0 dB |
| Length | 45 % | Resonator: Decay 0.4 s to 14 s; Rooms: Decay 60 % to 250 % | +0.2 / -2.3 LU | 10.7 dB |
| Weight | 50 % | Resonator: Low cut 500 Hz to 60 Hz | -1.4 / +0.1 LU | 4.0 dB |

Measured: -19.8 LUFS, peak -8.6 dBFS, centre 345 to 605 Hz, width 2 to 37 %, in mono -1.4 LU. Load 14.0 % (9 % in the table). Delay 86 samples, 1.8 ms. Repeats differ by 0.8 dB. Six random positions: -3.5 to +2.5 LU, highest peak -5.0 dBFS.

### 4.11 Wall

Reverb first, fuzz after it: plucked notes become one loud sheet.

**Reverb, Smooth** (Size 85 %, Pre-delay 0 ms, Low cut 180 Hz, Duck 0 dB, Motion 60 %) → **Drive, Saturation** (Character Fuzz, Clean below 100 Hz, Clean above 9 kHz) → **Modulation, Chorus** (Voice Ensemble, Rate 0.35 Hz, Keep below 120 Hz) → **EQ, Bands** (Low freq 180 Hz, Low mid freq 320 Hz, Low mid gain -4 dB, High mid freq 2.8 kHz, High mid gain -2 dB) → **Reverb, Rooms** (Place A Concert hall, Low cut 150 Hz, Pre-delay 40 ms) → **Utility, Level** (Mono below 100 Hz)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 50 % | Smooth: Mix 15 % to 65 %; Saturation: Drive 6 dB to 24 dB; Level: Gain -1 dB to 2 dB | -2.7 / +2.4 LU | 6.5 dB |
| Tone | 40 % | Saturation: Tone -70 % to 40 % | -0.1 / +0.0 LU | 4.3 dB |
| Dirt | 80 % | Saturation: Mix 30 % to 100 % | -0.1 / +0.3 LU | 4.1 dB |
| Motion | 50 % | Chorus: Mix 0 % to 60 %, Depth 20 % to 90 % | +0.5 / -0.2 LU | 2.4 dB |
| Space | 40 % | Rooms: Mix 0 % to 60 % | +0.3 / -0.9 LU | 2.7 dB |
| Length | 50 % | Smooth: Decay 1.5 s to 12 s | +0.3 / -0.3 LU | 6.1 dB |
| Weight | 50 % | Bands: Low gain -9 dB to 6 dB | -0.1 / +0.2 LU | 3.2 dB |

Measured: -20.1 LUFS, peak -12.0 dBFS, centre 912 to 1023 Hz, width 6 to 39 %, in mono -1.5 LU. Load 11.8 % (10 % in the table). Delay 82 samples, 1.7 ms. Repeats differ by 0.7 dB. Six random positions: -2.4 to +0.7 LU, highest peak -9.3 dBFS.

### 4.12 Old speaker

The sound comes from a small old machine in another room.

**Drive, Lo-fi** (Noise type Tape, Wobble type Drift, Space 0 %) → **Guitar FX, Amp and cabinet** (Amp Clean, Cabinet Pocket, Room 0 %) → **EQ, Bands** (Low type Low cut 12, High type High cut 12) → **Reverb, Rooms** (Place A Wooden room, Place B Tiled room, Size 70 %, Low cut 90 Hz) → **Utility, Level** (Gain -3 dB)

| Macro | Start | Moves | Loudness at 0 / 100 % | Change |
|---|---|---|---|---|
| Push | 60 % | Lo-fi: Age 0 % to 90 %, Noise 0 % to 35 %; Bands: High freq 14 kHz to 2.8 kHz | -1.5 / +2.0 LU | 4.8 dB |
| Tone | 50 % | Lo-fi: Tone -60 % to 60 % | +1.0 / +0.7 LU | 5.2 dB |
| Dirt | 30 % | Amp and cabinet: Gain 1 to 9 | +0.8 / -2.2 LU | 3.2 dB |
| Motion | 25 % | Lo-fi: Wobble 0 % to 80 %, Rate 0.4 Hz to 2.5 Hz | +0.3 / -0.9 LU | 2.7 dB |
| Space | 40 % | Rooms: Mix 0 % to 65 % | -0.1 / -0.5 LU | 2.6 dB |
| Length | 30 % | Rooms: Decay 50 % to 300 %, Morph 0 % to 100 % | -0.1 / +0.8 LU | 3.5 dB |
| Weight | 50 % | Bands: Low freq 500 Hz to 40 Hz | -2.4 / +0.2 LU | 4.3 dB |

Measured: -20.5 LUFS, peak -7.7 dBFS, centre 323 to 665 Hz, width 20 to 27 %, in mono -0.6 LU. Load 14.6 % (13 % in the table). Delay 206 samples, 4.3 ms. Repeats differ by 0.4 dB. Six random positions: -3.7 to +1.4 LU, highest peak -4.7 dBFS.

### 4.13 What the twelve show

- **Loudness.** In the first draft 5 of the 60 macros other than Push and Weight moved the loudness by more than 2 LU from the start setting, the worst by 7.6. Now 2 do, by 2.2 and 2.3. The cures were a Level tool at the end of the chain, moved by the same macro, and another choice of control: in "Held chord" Tilt was replaced by the tone control of a levelled drive [measured].
- **Push.** From end to end it adds 7.1 LU in Big brass, 9.0 in Big hit, 9.0 in Rise and 5.1 in Wall. In the other eight chains it stays between -1.9 and +3.5 LU [measured].
- **Tone** moves the centre by 0.5 to 2.7 octaves, by more than one octave in 6 of 12 chains [measured].
- **Still weak:** 10 of 84. Motion in Section, Big brass, Fall, Metal and Wall, and Weight in Section and Big brass, where the measure is nearly blind (wobble inside a frame of 170 ms, sound below 80 Hz). For Length in Section and Fall, and Dirt in Rise, the ear must decide. Weak means: under 3 dB of change, under 0.3 octaves, under 8 points of width and under 2 LU.
- **Surprise is safe.** 72 random positions: no broken sound, highest peak -0.9 dBFS, 64 of 72 within 3 LU of the start setting [measured]. A button that sets all macros at random can ship with these chains.
- **Mono.** The loss is 0.1 to 1.8 LU [measured].
- **Where the load goes.** Amp 9.6 % of a core, Shimmer 7.3, Resonator 5.9, Smooth 4.5, Saturation, Filter and Tape 3.9 each, Rooms 1.5, everything else below 3.6 [measured]. Smooth stands in 7 chains. Where a chain needs only a room, take Rooms: a third of the price.
- **The pattern.** Something that makes partials (drive, resonator, shift), something that moves, something that carries it away (delay, reverb), a level at the end. Only Wall turns drive and reverb round.

---

## 5. What follows for us

In this order. Effort from 1 to 10 [estimate].

1. **Ship the twelve chains as Racks** in `Openata/Start here/Big sounds/` with these eight macros (effort 3). Our loader writes Racks already. First listening test on the owner's computer.
2. **Test macros by script, for Racks and for tools** (2). Three rules: from end to end at least 3 dB of change, or 0.3 octaves, or 8 points of width; loudness as in 3.3; random positions never above 0 dBFS. Add a measure for wobble, which this one does not see. Put it beside the evaluation cards.
3. **Layer Synth** (8, planned in 30). From this report: four jobs, Ground with a pure mono sub up to 80 Hz that never enters the room; an attack sound with its own level inside every layer; a mute test for every preset (own band at least 3 dB); one **Dynamics** control that covers 15 to 20 LU *and* about one octave; layers enter at 0, 25, 50 and 75 % with 5 points of hysteresis and a smoothing of 20 to 60 ms; a guard at the end.
4. **Rises that land** as a mode of it (6). 1 to 32 bars, end within 1 ms of the bar, loudness +5 to +8 LU, bass out, gap 0 to half a beat. Take the endless tone into it: eight sines an octave apart under one fixed curve.
5. **More reach under the finger** in the tools we have (3): pressure from 0 to 1 should give 10 LU or more and half an octave in Strings, Winds & Brass, Voice Synth, Struck and Synth. Today only the brightness of Voice Synth, Drone, String Machine, Weather and Synth reaches that, and no loudness does.
6. **Movement up to 32 bars, "once" as well as "again and again"** (2). Rises, drones and slow film cues need it.
7. **Rough** (2): beating at half or a third of the played pitch as a pressure target in Synth, Strings, Voice Synth and brass; Frequency shift, Ring, that follows the pitch of its input.
8. **An Output knob in every effect** (2, already in KNOWN_FAULTS), and level what is not level: Granular FX Texture 6.3 LU, Freeze Tilt 14.3 LU, Rooms Tone 11.5 LU, Amp Mix -3 LU in the middle.
9. **Rooms: load a recording, and a moving microphone** (5). Two positions of the same room with a slow blend are enough for the first version.
10. **Pass-by** in Modulation (4): delay line of 500 ms, level, tone and place from one path. And a **Distance** control: level -6 dB per doubling, duller, more room.
11. **Preset texts to correct** (1): "Swell 0 for drums" in Shimmer; "not for live playing, 85 ms" for Freeze; "Pre-delay 0" for a second reverb.
12. **Not worth doing:** a container for effects (20 says the same), more than two channels, a braam plugin of its own, a statistic of effect orders.

**On Push.** The twelve Racks show their eight macros on the eight encoders at once. The owner wants fingers to steer the sound inside chords. In effects this is not possible today, because they receive no notes [read, 20]. In the Layer Synth it is: strike sets the attack, pressure the Dynamics of that one note, slide its Tone, left and right its vibrato.

---

## 6. Rights

- The rising glide of about thirty voices into one wide chord, known from cinemas, is a registered sound mark [read, 13 §6]. Our endless rise and any gathering chord must differ in chord, curve and name.
- "Braam" is a common word with a disputed origin [S6]. Use it as a search word only, never with a film or a composer.
- Free by age and common use [estimate]: layers, velocity and controller blends, octave-spaced rising tones (1964), frequency shifters, tape, re-amping, granular clouds, convolution, XY control.
- Product names above stay in this document.

## 7. What I assumed, and what I am unsure about

- **Nobody has listened.** All twelve chains may be technically clean and dull. The change figure proves that a macro does something, not that it is nice.
- **Macros in Live.** I moved each control linearly between its ends, as I remember Live doing it. Ranges with a curve may feel different.
- **Delay inside Racks.** I assume that Live lines up parallel chains. If not, Mix in our Racks makes holes, and the dry path needs a delay of its own.
- **The loads** come from a busy machine and blocks of 256. The second figure, from our load table, was made at blocks of 64 with other settings.
- **The library** I measured was the build of 28 December. Other teams change engines at this moment.
- **The model of 48 copies** is sines with fixed errors. Real players differ in colour and start, and a crowd may still sound calmer for that reason. Listeners do not count beyond four to six [read, 32], but that test used one instrument at a time.
- **The values for composition** (accent size, note length, distance under the real instrument) are mostly [memory] or [estimate].
- **Dynamics of 15 to 20 LU** is my target, not a measured figure for an orchestra.
- **Not found:** how loud trailers are delivered; how film people use spectral freezes; statistics of real effect chains; a tested value for the best roughness in music. The paper "Reverse Engineering of Music Mixing Graphs" (arXiv 2509.15948) may hold statistics of processors in real mixes. I have not read it.

## 8. Sources

**Our own files** [read]: `README.md`, `Technical/docs/DECISIONS.md`, `REBUILD.md`, `tools.json`, `KNOWN_FAULTS.md`, `Technical/docs/evidence/rebuild/params.json`, `Outputs/performance/load.csv`, reports 13, 18, 19, 20, 30, 32, 33, 36.

**Papers** [read]
- P1 Chandna, Cuesta, Gómez 2020, analysis and synthesis of unison singing, arXiv 2009.09875. Also Cuesta, Gómez, Chandna 2019, arXiv 1904.05086
- P2 Liuni and others 2020, roughness by amplitude modulation, arXiv 2008.11241
- P3 Cheng and others 2026, choosing effects and their order for single tracks, arXiv 2607.15634
- P4 Wada and others 2025, order of effects, arXiv 2507.20624

**Web** [snippet unless marked]
- S1 Ableton, high-impact sounds for films and trailers: https://www.ableton.com/en/blog/learn-how-to-make-high-impact-sounds-for-movies-and-trailers/
- S2 Violet Recording, sound design for trailers: https://violetrecording.com/sound-design-for-trailers/
- S3 Violet Recording, impact sounds: https://violetrecording.com/how-to-make-impact-sounds/ ; Boom Library: https://www.boomlibrary.com/?p=263157
- S4 Native Instruments, trailer impacts: https://blog.native-instruments.com/5-quick-tips-for-epic-movie-trailer-impacts/ ; Source Audio: https://sourceaudio.com/?p=5135
- S5 Pixflow, layering sound effects: https://pixflow.net/blog/?p=92769
- S6 History of the braam: https://en.wikipedia.org/wiki/BRAAAM ; https://sites.northwestern.edu/hundredthmile/the-origins-of-braaam
- S7 Whooshes: https://violetrecording.com/how-to-make-whoosh-sounds/ ; https://support.uvi.net/hc/en-us/articles/360001692797-Whoosh-Designer-Tips ; https://www.krotosaudio.com/?p=1006981
- S8 Risers: https://violetrecording.com/how-to-make-risers-and-sweeps/ ; https://unison.audio/how-to-create-risers/
- S9 MusicRadar, synth sweeps: https://www.musicradar.com/how-to/synth-sweep-fx
- S10 Spitfire Audio, dynamics and expression: https://support.spitfireaudio.com/en/articles/11816091-what-is-the-difference-between-dynamics-vibrato-and-expression
- S11 Sound On Sound, a sampled orchestra: https://www.soundonsound.com/reviews/best-service-orchestra-sonuscore
- S12 VI-Control, fader philosophy: https://vi-control.net/community/threads/fader-philosophy-and-mistakes-and-pacific-as-an-example.134906/
- S13 Audiokinetic, layers by combat intensity: https://blog.audiokinetic.com/en/the-music-of-age-of-empires-iv/ ; https://bugnet.io/blog/adaptive-music-a-beginners-guide
- S14 MusicRadar, theory of cinematic music: https://www.musicradar.com/how-to/a-quick-guide-to-the-music-theory-of-cinematic-music
- S15 Magnetic Magazine, the pedal tone as a clock: https://magneticmag.com/?p=44915
- S16 EDMProd, build-ups: https://www.edmprod.com/ultimate-guide-build-ups/ . Research on build-up and drop: Solberg and Dibben 2019, https://eprints.whiterose.ac.uk/145911/1/Solberg%26Dibben2019.pdf
- S17 Arnal and others 2015, roughness and alarm: https://pmc.ncbi.nlm.nih.gov/articles/PMC4562283 . Blumstein and others 2010, film scores: https://pmc.ncbi.nlm.nih.gov/articles/PMC3001365
- S18 A track from one note: https://rosetta.to/u/venustheory/the-secrets-to-making-a-track-from-only-one-note
- S19 MusicRadar, ambient drone: https://musicradar.com/how-to/create-ambient-drone-dune-3 ; found sounds: https://musicradar.com/how-to/how-to-turn-found-sounds-into-atmospheric-drone-textures
- S20 Waterphone and bowed metal: https://www.Wikipedia.com/wiki/Waterphone ; https://www.screenhub.com.au/?p=1381721 ; https://www.native-instruments.com/products/bowed-metals
- S21 Endless rise and machines in two scores: https://www.mixonline.com/sfp/batman-rides-again-dark-knight-369207 ; https://www.sfcv.org/article/inside-the-making-of-dunkirks-landmark-soundtrack
- S22 The two-note theme: https://en.wikipedia.org/wiki/The_Dark_Knight_(soundtrack) ; https://thequietus.com/?p=29187
- S23 Grains: https://www.sfu.ca/~truax/gran.html
- S24 Extreme stretching: https://csound.com/docs/manual/paulstretch.html ; https://www.audacityteam.org/manual/effects/pitch-and-tempo/paulstretch
- S25 Several reverbs: https://musicradar.com/how-to/3-reverb-approach ; https://www.waves.com/craigs-mix-tips-doubling-up-your-reverbs ; https://www.soundonsound.com/techniques/logic-pro-creative-reverb-effects
- S26 Parallel dirt: https://www.attackmagazine.com/technique/tutorials/advanced-parallel-buss-processing/ ; https://blog.imseankim.com/?p=5802
- S27 Worldizing: https://filmsound.org/terminology/worldizing.htm ; https://designingsound.org/2009/10/07/walter-murch-special-the-concept-of-worldizing/
- S28 A score mixer: https://puremix.com/blog/alan-meyerson-worldizing
- S29 Rising tones in music: https://splice.com/blog/how-shepard-tone-works ; https://www.cbc.ca/radio/q/blog/hans-zimmer-explains-the-audio-trickery-that-made-dunkirk-audiences-nauseous-1.4311684
- S30 Order of pedals: https://articles.boss.info/is-there-a-perfect-pedal-order/ ; https://stringjoy.com/guitar-pedal-order/ ; https://musicradar.com/how-to/guitar-pedal-order-how-to-organise-your-pedalboard
- S31 Output Thermal, Portal, Movement: https://www.soundonsound.com/reviews/output-thermal ; https://musicradar.com/reviews/output-portal ; https://www.pro-tools-expert.com/video-reviews/2016/5/31/review-movement-by-output
- S32 Baby Audio Transit: https://www.soundonsound.com/reviews/baby-audio-transit
- S33 Cableguys ShaperBox 3: https://www.soundonsound.com/reviews/cableguys-shaperbox-3 ; overview with Turnado and Infiltrator: https://blog.dubspot.com/plugins/best/multi-fx
- S34 Eventide H90: https://www.soundonsound.com/reviews/eventide-h90-harmonizer
- S35 Omnisphere, layers and patches: https://support.spectrasonics.net/manual/Omnisphere2/concepts/arch_hierarchy/page01.html
