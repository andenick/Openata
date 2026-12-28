# Sympathy

Up to 24 strings tuned to a root and a scale, set in motion by whatever plays: drums answer in key, a piano sounds as if its pedal were down, noise turns into a drone. The picture shows each string moving with the partials it really has.

## Method

- **Strings.** Each is a pair of the library's `KarplusString` (tuned delay loop with calibrated decay), one fed from the left input and one from the right, Detune apart.
- **Tuner.** Root, Scale, Octave and Voices give a list of notes. A string whose note stays keeps ringing; one whose note is gone gets a decay of at most 0.8 s and fades; a new note takes the quietest free string of a pool of 48. Automating Root therefore neither clicks nor smears. Notes above 5 kHz are left out. While a knob moves, 4 strings follow it per 32 samples, in turn.
- **Decay** is the time at middle C. Others follow (261.6 / f) to the power 0.3, roughly as on real instruments.
- **Drive.** The input passes Low cut, then a gate. Attack is the ratio of a fast to a slow envelope. At Exciter 0 sustained sound drives with 32 % and attacks with 100 %; at 100 % sustained sound does not drive at all.
- **Struck at** subtracts the input delayed by that share of the period, which removes the partials that have a node there.
- **Brake.** A string that matches a held note exactly would gain 30 dB and more. The drive of each string, and of all together, falls steeply as the level nears a limit relative to the input (half the input's peak per string, 0.7 for the sum). It grips in 2 ms and lets go in half a second. It acts on the drive only, so there is no distortion and decays stay exact.
- **Picture.** Amplitudes of six partials per string are measured over its last period, one string every 2.7 ms. The motion is slowed down, the shapes are real. Size is compressed so that quiet strings show.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning E1 to G7 at 44.1, 48, 96 kHz (brief K1) | 1 cent | 0.15 cents worst |
| Decay 0.5 s and 3 s at middle C (brief K2) | 5 % | 0.500 s, 3.000 s |
| Overtones 3 and 5 against the bars drawn | 8 % | 2.36 s and 1.66 s, both as drawn |
| Held note exactly on a string, Decay 20 s: peak over the input | 3 dB | **3.7 dB** in the first 200 ms, below 0 dB after |
| Note between the strings of the chord | 12 dB below | -12.2 dB, 16 dB below |
| Exciter 0 to 100 %: held note, clicks | -15 dB, louder | -37.7 dB, +3.6 dB |
| Chord change: shared note, dropped note after 1.5 s | rings, gone | -9 dB (its own decay), -98 dB |
| 3 kHz through 24 strings: anything not harmonic | -60 dB | -74 dB |
| Sharpest bend while a control moves, against holding still | 8 times | 3.0 times (Octave) |
| Latency | 0 | 0 |
| CPU time at 48 kHz, test build: 12 and 24 strings | 15 % | 3.6 %, 7.0 % |

The 3.7 dB come from a loud entry hitting six strings at once before the brake has seen them.
The battery's own load figure was 11 to 20 % for the default 12 strings, measured in wall time while the machine ran seventeen times more work than it has cores. The CPU times above come from a separate run and are the fair number.

## Limits

- **No MIDI.** The brief asks for incoming notes as an option. Effects in this framework have no note input, so the strings follow Root and Scale only. Automate those.
- Live's own scale setting is not available to a plugin; set Root and Scale by hand.
- The scale is equal-tempered.
- Strings do not excite each other; only the input drives them.
- With 24 strings and Brightness near 100 % the sum is dense and metallic. That is what a comb per note does.
- Voices counts up from the root, so a low Octave with a full scale leaves the upper register empty. Chords and Octaves reach further.

## Borrowed code

None.
