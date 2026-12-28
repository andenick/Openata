# Evaluation of all plugins

Written by `ct-evaluate summary` at 2026-12-28 08:12 UTC. Measured from 2026-12-28 06:21 to 2026-12-28 08:10 UTC, with the code of the plugins as it was built from 2026-12-28 06:18 to 2026-12-28 07:10 UTC. The plugins are being changed all the time, so each row of the table carries both times.

70 plugins, 2732 results with a target, 664 of them missed. What each number means, where its target comes from and what it cannot tell: [EVALUATION.md](../../Technical/docs/EVALUATION.md). Every result: `evaluation.csv`. One card per plugin with the table of its knobs: `cards/`.

These numbers can throw a sound out. They never say that a sound is good, and nobody has listened yet.

## Tests that fail most often

| Test | What | Target | Failed | Worst |
|---|---|---|---|---|
| C4d | Knobs that do nothing audible (under 3 steps) | at most 0 knobs | 50 of 70 | contour 18, plumb 8, compass 7, hush 7 |
| C2 | Presets within 3 LU of the plugin's median | at least 90 % | 44 of 70 | pixel 28.9, anvil 42.1, orbit 42.1, satchel 42.1 |
| C1 | Knob names used with another unit than in the dictionary | at most 0 names | 43 of 70 | hollow 3, hush 3, pump 3, sextet 3 |
| M3 | Loudest click when built-in steps jump a knob, glide 0 | at most -45 dB | 40 of 70 | skew -21.9, zither -22.1, bowl -22.6, ember -22.8 |
| C4l | Knobs that do over 35 % of their work in one twentieth of the way | at most 0 knobs | 39 of 70 | orchard 5, latch 4, palm 4, vowel 4 |
| U5c | Presets whose bass is unlike left and right | at most 0 % | 38 of 70 | drawbar 62.2, graft 62.1, hollow 55.3, whirl 46.4 |
| C4b | Knobs whose level or brightness turns back | at most 0 knobs | 34 of 70 | contour 6, cloudbank 4, skew 3, sluice 3 |
| Q3 | Loudest click when a knob jumps | at most -60 dB | 32 of 68 | skew -15.4, weather -21.8, ember -26, rosin -29.8 |
| C4p | Knobs with more than 40 % of dead travel | at most 0 knobs | 32 of 70 | berth 4, press 4, squeeze 4, contour 3 |
| C3 | Loudness between the entries of one choice | at most 2 LU | 26 of 45 | palm 12.3, sextet 8.9, graft 7.87, satchel 6.38 |
| Q6 | Constant offset of the worst preset | at most -60 dBFS | 22 of 70 | sympathy -34, thicket -42.7, mosaic -47.3, footing -48.1 |
| Q3c | Loudest click when a switch or choice changes | at most -45 dB | 20 of 69 | graft -15.2, keel -15.5, mosaic -17.5, chorale -19.3 |
| U5m | Presets that lose over 3 dB in mono | at most 0 % | 20 of 70 | orbit 36.8, tether 28.9, keel 8.7, weather 7.89 |
| U2c | Random settings that sound like another | at most 10 % | 19 of 52 | cloudbank 69.8, lantern 66.7, tide 65.6, spiral 42.2 |
| U1 | Presets that sound like another one of this plugin | at most 0 % | 18 of 52 | reel 51.6, shear 46.2, sway 45.2, ember 42.4 |
| U5 | Presets that a plain backing hides | at most 10 % | 18 of 26 | hollow 36.8, nettle 26.3, thicket 26.3, sextet 23.7 |
| C2m | Instrument: median loudness of its presets | -21 to -17 LUFS | 16 of 29 | palm -25.2, orbit -14, thud -14.2, loom -15.5 |
| Q8l | Loudness at 44.1, 96 and 192 kHz against 48 | at most 0.3 LU | 14 of 67 | zither 3.5, skew 2.25, places 1.69, hollow 1.11 |
| Q8b | Brightness at the other sample rates | at most 0.06 octaves | 14 of 68 | zither 0.39, anvil 0.33, keepsake 0.26, weather 0.25 |
| C5m | First eight knobs that do nothing audible | at most 0 knobs | 14 of 70 | plumb 6, yardstick 5, balm 4, hush 4 |
| C5 | Instrument: loudness of the default sound | -22 to -16 LUFS | 11 of 29 | palm -27, mosaic -11.6, thicket -13.4, orbit -13.5 |
| Q8d | Decay at the other sample rates | at most 5 % | 9 of 22 | bowl 31.7, skew 29.9, places 18.7, scatter 17.1 |
| Q4s | Click when a note is struck again or its voice is taken over | at most -60 dB | 8 of 18 | reed -43.8, vesper -48.5, bend -48.8, thicket -49.5 |
| U4s | What sliding changes | at least 4 steps | 7 of 29 | nettle 1.82, pixel 2.11, reed 2.21, hollow 2.55 |
| Q1 | False tones from digital fold-back, default sound, worst note | at most -60 dB | 6 of 66 | keepsake -15.2, whirl -37.5, backline -45.7, chorale -50.1 |
| Q4 | Click when a note is released | at most -60 dB | 6 of 25 | wand -40.2, nettle -45.8, loom -57.7, vesper -58.2 |
| U6 | Held pads that stand still for eight bars | at most 0 sounds | 6 of 26 | reed 2, wand 2, nettle 1, pixel 1 |
| C5e | Effect: louder than bypass as it opens | at most 1 LU | 5 of 41 | ceiling 5.93, shear 5.69, sympathy 3.98, scatter 1.31 |
| C5s | Effect: audible as it opens | at least 3 steps | 5 of 30 | chorale 1.39, twin 1.94, sway 2.01, clearing 2.54 |
| U2s | Random settings that are silent | at most 2 % | 5 of 70 | latch 9.38, loom 7.81, anvil 4.69, pixel 4.69 |
| M6n | Pressing one of two notes: change of the other | at most -80 dB | 5 of 15 | hollow -15.5, mist -16.5, drawbar -40, tine -45.2 |
| Q1x | The same with every drive knob at full | at most -48 dB | 4 of 18 | keepsake -18.1, reel -23.5, sluice -28.6, whirl -37.5 |
| Q9o | Blocks of 1, 100, 441: audible steps apart | at most 1 steps | 4 of 70 | palm 9.48, nettle 7.09, graft 1.47, partials 1.35 |
| M6 | Pitch bend, 7 and 19 half tones each way | at most 2 cents | 4 of 23 | weather 60.1, tether 8.35, orbit 4.13, anvil 2.81 |
| Q8p | Pitch at the other sample rates | at most 1 cents | 2 of 64 | weather 52.1, rudiment 15.6 |
| C6 | Knobs that move the sound the other way than their name says | at most 0 knobs | 2 of 60 | keepsake 1, reel 1 |
| U2l | Random settings above +6 dBFS | at most 0 % | 2 of 70 | plumb 25, contour 4.69 |
| U3k | Octaves with even level and right pitch | at least 4 octaves | 2 of 23 | hearth 2, tether 3.5 |
| Q2r | What is left after the last note or the tail | at most -90 dBFS A | 1 of 70 | reel -79.7 |
| Q5 | One note of the default sound, peak | -18 to -9 dBFS | 1 of 29 | thud -8.05 |
| U3v | Soft against hard touch, 1 = 6 dB or 0.15 octave | at least 1 times | 1 of 29 | drawbar 0.24 |
| U4p | What pressing changes | at least 4 steps | 1 of 29 | zither 3.54 |
| U4b | Pressing turns back on its way | at most 3 steps | 1 of 29 | zither 4.09 |
| M1s | LFO shape against its formula, away from edges | at most 1 % of depth | 1 of 1 | engine 2 |
| M3w | Notes on a grid line that get another step's value | at most 0 % | 1 of 1 | engine 19.8 |

## Letters

A: no test fails, B: one, C: two or three, D: more, -: nothing to test. There is no total on purpose.

| Plugin | Kind | Quality | Consistency | Usefulness | Simulation | Modulation | Failed |
|---|---|---|---|---|---|---|---|
| [engine](cards/engine.txt) | engine | - | - | - | - | C | 2 |
| [backline](cards/backline.txt) | effect | C | D | B | - | B | 9 |
| [balm](cards/balm.txt) | effect | B | D | B | - | A | 8 |
| [berth](cards/berth.txt) | effect | B | D | A | - | A | 5 |
| [breadth](cards/breadth.txt) | effect | B | C | B | - | A | 4 |
| [ceiling](cards/ceiling.txt) | effect | C | D | A | - | B | 8 |
| [chorale](cards/chorale.txt) | effect | C | D | C | - | B | 12 |
| [clearing](cards/clearing.txt) | effect | C | C | D | A | B | 10 |
| [cloudbank](cards/cloudbank.txt) | effect | B | D | C | - | A | 7 |
| [contour](cards/contour.txt) | effect | B | D | B | - | A | 6 |
| [ember](cards/ember.txt) | effect | C | C | C | - | B | 7 |
| [footing](cards/footing.txt) | effect | C | D | A | - | A | 6 |
| [graft](cards/graft.txt) | effect | C | D | D | - | A | 13 |
| [hush](cards/hush.txt) | effect | A | C | A | - | A | 3 |
| [keel](cards/keel.txt) | effect | B | C | C | - | A | 5 |
| [keepsake](cards/keepsake.txt) | effect | D | C | B | - | B | 11 |
| [lantern](cards/lantern.txt) | effect | B | C | C | - | B | 8 |
| [latch](cards/latch.txt) | effect | A | D | B | - | A | 7 |
| [orchard](cards/orchard.txt) | effect | C | D | C | - | B | 11 |
| [places](cards/places.txt) | effect | C | D | C | A | A | 11 |
| [plumb](cards/plumb.txt) | effect | A | C | B | - | A | 4 |
| [press](cards/press.txt) | effect | A | C | A | - | B | 4 |
| [pump](cards/pump.txt) | effect | B | D | B | - | A | 8 |
| [reel](cards/reel.txt) | effect | C | D | C | B | B | 10 |
| [ride](cards/ride.txt) | effect | A | D | A | - | A | 5 |
| [scatter](cards/scatter.txt) | effect | C | D | C | - | A | 11 |
| [shear](cards/shear.txt) | effect | C | D | C | - | B | 10 |
| [sieve](cards/sieve.txt) | effect | C | D | B | - | A | 7 |
| [skew](cards/skew.txt) | effect | D | C | C | - | B | 11 |
| [slowtime](cards/slowtime.txt) | effect | C | D | C | - | B | 11 |
| [sluice](cards/sluice.txt) | effect | B | D | C | - | B | 9 |
| [snap](cards/snap.txt) | effect | B | D | A | - | B | 6 |
| [spiral](cards/spiral.txt) | effect | C | C | C | - | B | 9 |
| [squeeze](cards/squeeze.txt) | effect | A | C | A | A | A | 3 |
| [stillness](cards/stillness.txt) | effect | B | B | C | - | A | 5 |
| [sway](cards/sway.txt) | effect | C | D | D | - | B | 12 |
| [sympathy](cards/sympathy.txt) | effect | D | C | A | - | B | 7 |
| [tide](cards/tide.txt) | effect | A | C | C | - | A | 5 |
| [tracer](cards/tracer.txt) | effect | C | D | C | - | A | 12 |
| [twin](cards/twin.txt) | effect | C | C | C | - | A | 8 |
| [whirl](cards/whirl.txt) | effect | C | D | D | A | A | 10 |
| [yardstick](cards/yardstick.txt) | effect | B | C | A | - | A | 4 |
| [anvil](cards/anvil.txt) | instrument | C | C | C | B | C | 11 |
| [bend](cards/bend.txt) | instrument | C | D | C | - | B | 11 |
| [bowl](cards/bowl.txt) | instrument | D | D | B | B | B | 13 |
| [compass](cards/compass.txt) | instrument | C | D | B | - | B | 11 |
| [drawbar](cards/drawbar.txt) | instrument | B | D | D | B | B | 14 |
| [hearth](cards/hearth.txt) | instrument | B | D | C | - | C | 10 |
| [hollow](cards/hollow.txt) | instrument | C | D | D | - | C | 16 |
| [loom](cards/loom.txt) | instrument | C | D | C | - | B | 12 |
| [mist](cards/mist.txt) | instrument | C | D | C | - | B | 11 |
| [mosaic](cards/mosaic.txt) | instrument | D | D | C | - | B | 15 |
| [nettle](cards/nettle.txt) | instrument | D | C | C | - | B | 11 |
| [orbit](cards/orbit.txt) | instrument | B | D | C | - | C | 11 |
| [palm](cards/palm.txt) | instrument | C | D | B | - | B | 12 |
| [partials](cards/partials.txt) | instrument | C | D | A | - | A | 7 |
| [pixel](cards/pixel.txt) | instrument | C | D | D | - | B | 15 |
| [reed](cards/reed.txt) | instrument | D | D | C | - | A | 12 |
| [rosin](cards/rosin.txt) | instrument | B | D | B | - | A | 8 |
| [rudiment](cards/rudiment.txt) | instrument | C | D | A | A | B | 8 |
| [satchel](cards/satchel.txt) | instrument | A | D | C | - | A | 8 |
| [sextet](cards/sextet.txt) | instrument | A | D | C | - | A | 7 |
| [tether](cards/tether.txt) | instrument | C | D | D | - | C | 13 |
| [thicket](cards/thicket.txt) | instrument | C | D | C | - | B | 12 |
| [thud](cards/thud.txt) | instrument | C | D | B | A | B | 9 |
| [tine](cards/tine.txt) | instrument | C | D | C | D | C | 17 |
| [vesper](cards/vesper.txt) | instrument | D | D | C | - | B | 11 |
| [vowel](cards/vowel.txt) | instrument | B | D | B | B | B | 9 |
| [wand](cards/wand.txt) | instrument | D | D | B | - | B | 14 |
| [weather](cards/weather.txt) | instrument | D | D | D | - | C | 16 |
| [zither](cards/zither.txt) | instrument | D | D | C | B | B | 16 |

## Accuracy of simulation

| Plugin | What | Measured | Target | Result | Reference |
|---|---|---|---|---|---|
| anvil | Skin: worst overtone against the ideal membrane | 0 cents | at most 5 cents | pass | Measured 1 1.593 2.295 2.653 2.917; 1 not heard with this stroke. Zeros of the Bessel functions (report 22, S1) |
| anvil | Bar: overtones against an undercut bar, 1 : 4 : 10 | 111 cents | at most 17 cents | fail | Measured 1 4.000 9.380. Report 12 for tuned bars, 1 % allowed. Real wooden marimbas lie elsewhere, 2.4 to 3.0 and 4.6 to 5.5 |
| anvil | Bell: overtones against hum 0.5, tierce 1.2, quint 1.5, nominal 2 | 0 cents | at most 17 cents | pass | Measured 1 0.500 1.200 1.500 2.000. Church bells (report 22, S1), 1 % allowed. One real bell: 0.500 1.183 1.506 2.000 |
| anvil | String: partials against the law of a stiff string | 0 cents | at most 3 cents | pass | n f0 sqrt(1 + B n2), 20 partials found, B = 0.000060 |
| bowl | Bowl: frequencies grow with the number of waves round the rim to the power | 2.21  | 1.6 to 2.2 | fail | Default bowl, measured 1 : 2.76 : 5.14 : 8.05 : 11.43. About 2 for thin bowls (arXiv 1106.6348, report 12); our own range around it |
| clearing | Room: ring time at Decay 1 s | 0.98 s | 0.95 to 1.05 s | pass | Middle of the octaves at 500, 1000 and 2000 Hz, T30 (ISO 3382-1); 5 % from report 22, S11 |
| clearing | Room: ring time at Decay 3 s | 3.02 s | 2.85 to 3.15 s | pass | Middle of the octaves at 500, 1000 and 2000 Hz, T30 (ISO 3382-1); 5 % from report 22, S11 |
| drawbar | Tonewheels: worst key against the published gears | 0.26 cents | at most 0.05 cents | fail | Keys 60 to 71 with one bar; worst 64. Tooth counts of the classic generator, partly from memory (report 22, S7); for E the list says 103 to 100 |
| places | Room: Decay 200 % against 100 % | 1.97 times | 1.9 to 2.1 times | pass | Place A as it opens, 2.15 and 4.23 s; the time by itself has no reference outside |
| reel | Tape: speed error at 15 ips as it opens | 0.12 % rms | at least 0.05 % rms | pass | Studio machines stay below this, unweighted (report 22, S12). The default should lie at or above it, since the wobble is what is wanted |
| reel | Tape: speed error at 7.5 ips as it opens | 0.12 % rms | at least 0.08 % rms | pass | Studio machines stay below this, unweighted (report 22, S12). The default should lie at or above it, since the wobble is what is wanted |
| reel | Tape: share of the wobble in its strongest line | 83.1 % | at most 80 % | fail | At 0.7 Hz. Real transports show several lines and noise from 1 to 50 Hz (report 22, S12); 80 % is our own limit |
| rudiment | Kick: resting pitch | 47 Hz | 44.5 to 54.3 Hz | pass | 49.4 Hz with the 10 % by which real units differ (report 10). The plugin draws its own kick and does not claim to be that one |
| squeeze | Compressor: static curve against threshold and ratio | 0.02 dB | at most 0.25 dB | pass | Six levels, 4:1, no knee; worst at 0 dBFS (report 22, S13) |
| squeeze | Compressor: 63 % of the reduction after, Attack 10 ms | 10.5 ms | 9 to 11 ms | pass | Report 22, S13 asks for 5 %; 10 % here, because it is read in steps of a millisecond |
| squeeze | Compressor: 63 % of the return after, Release 100 ms | 110 ms | 85 to 115 ms | pass | Report 22, S13 |
| thud | Kick: resting pitch | 49 Hz | 48.9 to 49.9 Hz | pass | 49.4 Hz is the classic long kick (report 10). Default Tune, Decay long |
| tine | Tine: second mode against the note | 6.27 times | 7.15 to 7.45 times | fail | key 50 6.27, key 59 6.27, key 65 6.27, key 71 6.27; real instruments measured in report 11 |
| tine | Tine: third mode against the note | 17.5 times | 19.8 to 20.8 times | fail | key 38 17.55, key 47 17.55, key 50 17.55; real instruments measured in report 11 |
| tine | Reed: second mode against the note | 5.4 times | 4.3 to 4.7 times | fail | key 56 5.40, key 61 5.40, key 66 5.40, key 68 5.40; real instruments measured in report 11 |
| tine | Tine: ring time of the note, soft | 7.7 s | 17.5 to 32.5 s | fail | Key 50, at the default Decay; real instruments measured in report 11, single values uncertain by 30 % |
| tine | Tine: ring time of the note, soft | 4.9 s | 9.8 to 18.2 s | fail | Key 71, at the default Decay; real instruments measured in report 11, single values uncertain by 30 % |
| vowel | Voice, "ee": worse of two resonances against the plugin's own table | 0.7 limits | at most 1 limits | pass | Measured 264 and 2295 Hz for a throat of 17.5 cm, table 270 and 2280. 1 = 3 % off in the first or 2 % in the second. Means of 33 men in 1952: 267 and 2294; speakers differ by 7 to 16 % |
| vowel | Voice, "ah": worse of two resonances against the plugin's own table | 0.77 limits | at most 1 limits | pass | Measured 726 and 1063 Hz for a throat of 17.5 cm, table 720 and 1080. 1 = 3 % off in the first or 2 % in the second. Means of 33 men in 1952: 718 and 1091; speakers differ by 7 to 16 % |
| vowel | Voice, "oo": worse of two resonances against the plugin's own table | 1.09 limits | at most 1 limits | fail | Measured 302 and 763 Hz for a throat of 17.5 cm, table 310 and 780. 1 = 3 % off in the first or 2 % in the second. Means of 33 men in 1952: 307 and 876; speakers differ by 7 to 16 % |
| whirl | Speaker: horn speed, slow | 48 rpm | 45.6 to 50.4 rpm | pass | Owners' measurements and the current maker's figures (report 11; report 22, S8) |
| whirl | Speaker: horn speed, fast | 405 rpm | 380 to 420 rpm | pass | Owners' measurements and the current maker's figures (report 11; report 22, S8) |
| whirl | Speaker: horn from slow to 95 % of fast | 0.99 s | 0.75 to 2.5 s | pass | Reference 1 to 2 s for the horn, 5 to 7 s for the drum, with 25 % allowed (report 22, S8) |
| whirl | Speaker: drum speed, slow | 40 rpm | 38 to 42 rpm | pass | Owners' measurements and the current maker's figures (report 11; report 22, S8) |
| whirl | Speaker: drum speed, fast | 342 rpm | 325 to 359 rpm | pass | Owners' measurements and the current maker's figures (report 11; report 22, S8) |
| whirl | Speaker: drum from slow to 95 % of fast | 5.68 s | 3.75 to 8.75 s | pass | Reference 1 to 2 s for the horn, 5 to 7 s for the drum, with 25 % allowed (report 22, S8) |
| zither | String: partials against the law of a stiff string | 0 cents | at most 3 cents | pass | n f0 sqrt(1 + B n2), 20 partials found, B = 0.000000. A real wound string has some stiffness, a thin plucked one very little |
| zither | String plucked at one fifth: fifth partial below its neighbours | 9.94 dB | at least 20 dB | fail | Textbook law (report 22, S2, from memory there) |

## Shared engine

Measured once, on a test plugin whose output is one knob.

| Test | What | Measured | Target | Result | Note |
|---|---|---|---|---|---|
| M1r | LFO speed | 0 % off | at most 0.01 % off | pass | 0.5, 2, 7.3 and 30 Hz over 100 cycles; worst at 7.3 Hz |
| M1s | LFO shape against its formula, away from edges | 2 % of depth | at most 1 % of depth | fail | Worst: Triangle at 30 Hz, once its delay is taken off. Random and Drift have no formula. False lines at 30 Hz: -68 dB |
| M1d | Movement arrives late by | 0.04 ms | at most 1 ms | pass | -2 samples (below zero: early), worst at 5 Hz. Between points 32 samples apart the value goes in a straight line |
| M2 | Worst bar line after ten minutes in time | 0.98 ms | at most 1 ms | pass | 120, 87.3 and 174 bpm, middle of the edge; worst at 120 bpm. The tempo stays the same: ramps, loops and jumps were not tried |
| M3w | Notes on a grid line that get another step's value | 19.8 % | at most 0 % | fail | 202 of 1020 notes, each on the first sample of its step, at four tempos and glide 0 |
| M3g | Glide between steps against what is shown | 0.13 % of a step | at most 5 % of a step | pass | Half way at glide 25, 50 and 100 %; worst at 100 % |
| M4 | Note start against its place in the block | 0 samples | at most 0 samples | pass | 1000 notes at random places, blocks of 32 to 1024. Measured in the engine, not through the host wrapper |
| M5t | A knob jump is 90 % there after | 27.6 ms | 26 to 30 ms | pass | Half after 8.3 ms, 99 % after 55 ms |
| M6p | Half of a pressure jump after | 5.33 ms | 4 to 8 ms | pass | One voice's view of the finger, as instruments use it |
| M8 | Depth that arrives against depth as set | 0 % of travel | at most 2 % of travel | pass | Worst: knob at 100 %, depth 100 %. Depth is a share of the knob's travel and is cut off at its ends |
