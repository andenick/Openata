# Rudiment

A synthesised drum kit for sixteen pads: kick, rim, snare, clap, toms, closed and open hat, cymbals. No samples. Live has single drum devices and sample kits; this is one device in which the whole kit can be made rounder, tighter, more skin-like or more metallic with one knob each, every pad answers pressure, and the picture shows where each drum sits in pitch and time.

## Method

- **One machine, eight recipes** (`src/recipe.rs`). Up to four decaying sines whose pitch falls on two exponentials, a saturated sum, a noise band (12 dB/octave on both sides) with a slow and a fast envelope, and a cluster of six band-limited squares for the hats. The picture reads the same recipes, so what is drawn is what is played.
- **Material** fades in the overtones of an ideal membrane (1, 1.593, 2.136, 2.653; textbook ratios) up to 50 %, then phase modulation at an inharmonic ratio of 1.71 up to 100 %.
- **Hats.** Six squares at the ratios used by the Plaits hi-hat (MIT, E. Gillet; numbers only, no code) from 414 Hz, free running, so no two hits are alike. Tune and Closed tune move the cluster.
- **Cymbals** (`src/bronze.rs`). Sixty-four damped rotations spread unevenly over five and a half octaves, for the crash, the ride and the bell. A hit feeds the low ones at once and the high ones over up to 24 ms, a stand-in for the way a thin sheet passes its energy upwards; high ones die first. A hit never restarts them: it adds to what rings. The place of the stick decides, by chance, which partials it finds. Ride and bell add four fixed sines for the ping; a little noise stands for the stick.
- **Clap.** Three bursts, spaced 5 to 18 ms, then the tail.
- **Velocity** changes level, pitch fall, attack, noise, brightness and length together; Velocity turns down only the level part.
- **Touch.** Every held pad keeps its own finger. Roll repeats the drum on the song's grid from the next step; Pitch and Damp act while it rings. Place moves the hit from the middle to the edge: less fundamental, more overtones, and it opens the closed hat.
- **Bus.** Tilt, a small room (image-source reflections, a diffuser and an 8-line feedback delay network), then tanh with antiderivative antialiasing at twice the rate, level matched.
- **Pads.** General MIDI from C1 (36): 36 kick, 37 rim, 38 and 40 snares, 39 clap, 41 43 45 47 48 50 toms, 42 closed, 44 pedal, 46 open, 49 57 crash, 51 59 ride, 53 bell, 56 cowbell. Three toms and two cymbals can sound together; other octaves repeat the sixteen pads.

## Measured

| What | Target | Got |
|---|---|---|
| Kick rest pitch | 5 cents | 0.0 cents from 47 Hz |
| Kick rings (60 dB) at length 40, 100, 200 % | rising | 202, 495, 1020 ms |
| Hard against soft hit (velocity 1.0, 0.25), eight pads | over 8 dB louder, and brighter | 9.4 to 17.5 dB louder; highs rise a further 1.1 dB (hats) to 14 dB (snare) |
| Open hat 40 ms after a closed or pedal hat, against Choke off | 25 dB down | 60 dB down |
| Roll of one pressed pad while two are held | on nine sixteenths, one drum only | yes; 22 dB between light and full pressure |
| Full pressure on Pitch at depth 100 % | 12 semitones | +12.00; largest step 1.42 times the steady tone |
| Pressure on another pad | no change | no difference |
| Damp under full pressure | 20 dB | -43 dB |
| Closed hat, middle to edge | 3 times longer | 60 to 600 ms |
| Largest step at a second hit | 3 times the first | 1.44 times |
| Level change over 24 dB of Drive | 4 dB | -1.5 dB |
| Room against the drum at 16 % and 100 % | -24 to -8, -6 to 8 dB | -16, 0 dB |
| Aliases of a 1570 Hz tone, 24 dB of drive, up to 16 kHz | -50 dB | below -100 dB |
| Every pad at velocity 0.8 against the snare, loudest 400 ms (BS.1770) | the ranges in the test | kick +3.0, rim -4.3, clap -0.8, toms +0.6 to +1.7, closed hat -8.8, pedal -10.8, open -4.0, crash +1.0, ride -3.8, bell -3.3, cowbell -2.4 dB |
| Crash: time to fall 20 dB at 1.5 and 9 kHz | highs die first | 1000 and 360 ms |
| Crash: partials that stand 6 dB out, 1 to 8 kHz; arrival of the top | 24; 5 to 60 ms | 82; 25 to 45 ms |
| A soft hit on a crash that rings | -2 to +6 dB | +1.6 dB |
| Hats after Closed tune was turned in silence | same as when struck at once | same |
| Offset left by the slowest kit, pressed | -22 dB | -31 dB |
| Load, eleven pads held and rolling, worst block of 64 | 15 % | 4.3 %, 5.7 % (optimised build, shared machine); 0.1 % when silent |

## Limits

- One stereo output: the framework has no separate outputs yet.
- The Tune, Length and level per drum are shared by its variations (both snares, all toms, crash and ride).
- Closed tune shifts the squares for the open hat too, because they share them.
- The partials of the cymbals are placed by a formula, not measured on bronze, and the build-up is a curve, not the nonlinear exchange of a real sheet: a very hard hit is brighter, but does not break up into chaos.
- Judged by measurements only; nobody has listened to it in this build.

## Borrowed code

None.
