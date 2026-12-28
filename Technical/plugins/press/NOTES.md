# Press

A three-band compressor that pushes loud parts down and quiet parts up, for the dense, detailed sound that made this treatment popular. The usual complaints are that it only does the extreme version, turns harsh, lifts noise and is judged by its extra volume. Here Depth scales every gain evenly from nothing to flat, High tame and Noise guard deal with harshness and hiss, and Level match removes the volume change.

## Method

A fourth-order Linkwitz-Riley crossover (Linkwitz, JAES 1976) with allpass compensation splits the input into three bands whose sum is flat. Each band has a window: a ceiling and a floor. The band's level, a stereo-linked peak hold a little longer than half a cycle of its lowest note, is compared with the window through a 6 dB knee. Push down and Push up are slopes: 0 % leaves the level alone, 50 % is 2:1, 100 % holds it at the plate. Depth multiplies both slopes, so it scales the gain in dB. Lift is limited to 36 dB.

The gain is smoothed in dB. Attack is 30, 15 and 8 ms and release 260, 180 and 120 ms for low, mid and high, all multiplied by Time. Lift lets go eight times faster than the attack, so that a hit after a quiet passage does not meet full lift for long.

High tame compares the pressed high band with the pressed mid band. When the highs come closer than 4 dB (at 0 %) to 14 dB (at 100 %) they are held back, by 18 dB at most.

Noise guard fades the lift out over the 12 dB below its level.

Level match compares K-weighted energy before and after, over a window that starts short and grows. The window shortens once the controls have settled for 150 ms. Movement and camera routes leave it running, so the match follows average loudness over the cycle.

The split bends phase, so the dry part of Mix is the split signal put back together. At exactly 0 % the plugin crossfades to the untouched input in 20 ms.

Changes from the brief: the splits moved from the macros to draggable handles, which made room for Noise guard and Output. The six plate positions are dragged in the picture and have no knobs; they are automatable and visible to agents.

## Measured

At 48 kHz, in the test build.

| What | Target | Got |
|---|---|---|
| Sum of the bands at Depth 0, splits 120/2800 and 500/1000 Hz | 0.02 dB | under 0.0001 dB |
| Error at Mix 0 | none | 3e-8 |
| Band level at full push against its plate, nine cases | 0.5 dB | 0.45 dB |
| The same, measured on the whole output | 0.5 dB | **5.1 dB at worst** (9 kHz at -6 dBFS), see Limits |
| Lift of a -55 dB tone at Depth 25, 50, 100 % | 3.75, 7.5, 15 dB | 3.75, 7.51, 15.05 dB |
| A -80 dB tone at full lift, guard at -66 dB | 0.1 dB | 0.00 dB (35.9 dB with the guard at -90 dB) |
| High tame at 100 % on crowded highs | highs only | highs -16.8 dB, mids -0.4 dB |
| Loudness change over Depth 0 to 100 % | 1 LU | 0.05 LU (6.9 LU without Level match) |
| Hit after a quiet passage at full lift | short | 7.4 dB over in the first cycle, under 3 dB after 3.3 ms |
| Roughness while a control jumps, against a still tone | 8 times | 3.9 times (High split) |
| Load, default settings | 5 % | 1.2 % of CPU time (the battery reads up to 7 % by the clock on a busy machine) |

## Limits

- 24 dB/oct splits leak. At full push the leak into a neighbouring band is lifted too, and a single tone can come out up to 5 dB above its plate. Music hides this; a test tone does not. Steeper splits would need a new shared crossover.
- No look ahead, so the first milliseconds of a hit after silence pass with some lift.
- No sidechain input.

## Borrowed code

None.
