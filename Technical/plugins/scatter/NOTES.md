# Scatter

Sixteen steps, ten effects, one bar. Live's Beat Repeat rolls dice you cannot see or repeat. Scatter shows what each step will do as a drawing of what happens to the sound, and gives the same result every time the song passes the same place.

## Method

**Nothing is remembered.** Song position, settings and seed fully decide what sounds: `pattern.rs` maps a beat to a *segment* (one read head doing one thing) and both the audio code and the picture call it. Random choices are a hash (SplitMix64 finaliser) of seed, cycle, step and purpose, so Chance only ever adds steps as it rises, and looping, jumping and offline rendering agree.

**Steps join.** Neighbours with the same effect become one gesture. A roll keeps repeating the slice from its first step, and because every step keeps its own Amount, a rising row of Amounts makes a roll that speeds up. Equal Amounts share one count, so triplet repeats run across step borders. Jump never joins: each step picks its own source. Join can be turned off.

**Cuts land on the beat with their attack.** The next head starts before the boundary, reading the few milliseconds that lead up to its slice, and is at full level when the beat arrives (Smooth, 3 ms by default). Where a head changes speed (Reverse, Slow) the corner is rounded over 1 ms to either side.

| Effect | What it does | Amount |
|---|---|---|
| Repeat | Loops the first slice of the block | Rate from a quarter to four times the Repeat knob |
| Reverse | Plays back from the start of the block | Speed 0.5 to 2 |
| Slow | Stretches from the start of the block | Speed 0.75 to 0.25 |
| Stop | Linear tape brake | Length of the brake, whole block to a quarter of it |
| Jump | Replays an earlier step picked by the seed | How far back it may reach, 1 to 15 steps |
| Gate | Rhythmic chopping | Rate, as Repeat |
| Crush | Bits and sample rate | 11 bits at 14 kHz to 3 bits at 1.3 kHz |
| Sweep | Resonant low-pass closing over the block | End point, 3 kHz to 90 Hz |
| Mute | Silence | none |

Reads use a 32-tap Kaiser-windowed sinc with narrower kernels above normal speed, which needs 16 samples of look-ahead, reported as latency. Repeats raised in pitch use up their slice sooner, as a sampler would; when they catch up with the present they fade out.

**Macros.** The brief had Effect, Length, Repeat, Pitch, Chance, Steps, Seed, Mix. Effect is painted in the picture instead, and Steps moved to a group, to make room for Fade and for Mutate, which together with Seed writes whole patterns from two knobs. That matters on Push, where the drawing is out of reach.

## Measured

At 48 kHz, 120 bpm.

| What | Target | Got |
|---|---|---|
| Residual at Mix 0 and at Chance 0 | -120 dBFS | -144 dBFS or lower |
| Each repeat against the slice it repeats | -90 dBFS | -151 dBFS |
| Bar 3 against bar 4, same input, four presets | -80 dBFS | -144 dBFS or lower |
| Four-cycle variation: bar 6 against bar 2 | -80 dBFS | identical |
| Host blocks of 37 against 256 samples | -60 dBFS | -147 dBFS |
| One bar looped by the host against playing on | -70 dBFS | -78 dBFS or lower |
| Steps fired at Chance 25, 50, 75 % over 99 seeds | within 4 % | 24.4, 49.6, 74.7 % |
| Different patterns from 99 seeds at full Mutate | 99 | 99 |
| Pitch of climbing repeats, 7 semitones each | 1 cent | 0.00 cents |
| Reverse against a true reversal; Jump against its source | -80 dBFS | -151; -144 dBFS |
| Energy above 6 kHz at cuts on a 220 Hz sine | -38 dB | -49 dB or lower, Sweep -41 dB; -49 dB while painting steps at random |
| Load (test build) | 5 % | 3 to 4 %, up to 7 % seen while other builds ran |

## Limits

- Crush aliases on purpose.
- Repeats faster than about 10 ms with a short Length are a buzz; the picture shows them as fine lines but cannot count them for you.
- The Amount lane shows your own values. A step replaced by Mutate (marked with a dot) uses an amount of its own, visible only in its drawing.
- Swing moves the sound but the tiles stay evenly spaced.
- Reverse needs sound from before the block, so in the first bar after a start it plays silence.
- No note input: patterns cannot be switched from a keyboard. Automate Seed or Chance instead.

## Borrowed code

None.
