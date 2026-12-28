# Pleat: folds and a gate of light

**Status: planned, wave 4.** Nothing of it exists. Slug `pleat`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number.

**In one sentence.** A pure wave is folded until it is bright, then a gate that behaves like a slowly fading lamp lets the high tones die first.

## Why people love the original

After Buchla's complex oscillator, low-pass gate and Music Easel (study only, 08 §4.4). It is the opposite of a filter synth, and it sounds like wood, skin and bells. The Easel manual speaks of a "resonant percussive sound" [snippet](https://buchla.com/guides/Buchla_Music_Easel_Manual.pdf).

## Why this and not something else

| Instead of | The difference |
|---|---|
| **aPathetic Fold**, free, listed as public domain, Windows VST3, six voices, folder and gate [snippet](https://www.kvraudio.com/product/apathetic-fold-by-apathetic/details) | The nearest rival. Ours holds the gate open under the finger, note by note, remembers how long the light was on, and runs on three systems. We could not see whether theirs does any of this |
| Live's Collision and Tension | They model a struck object. Pleat starts from a synth tone and only behaves like one [memory] |
| Live's Wavetable, Operator, Drift | Folding exists in places, the gate does not [memory] |
| Our Shear, Anvil | Shear folds whatever comes in, with no notes. Anvil is an object |

## Signal path

```
second oscillator (sine, triangle, square, saw; ratio or free) -> pitch | level | clang of the first
first oscillator (sine) + offset (Lean) -> five-cell folder -> soft low-pass (Shade)
  -> light gate: Tone | Both | Level   <- strike (1 to 10 ms, by velocity) + hold (Hold, pressure) + pulser
  -> pan -> small reverb -> out.   Eight notes.
```

**The folder** [read](https://github.com/rgeissen/schwung-fivefold): `cell(V) = 0` up to `|V| = b/a`, above it `a*V - b*sign(V)`; `out = 5*V + sum of gain * cell(V)`, then a one-pole low-pass near 1.33 kHz.

| Cell | a | b | Gain |
|---|---|---|---|
| 1 | 0.8333 | 0.5000 | -12.000 |
| 2 | 0.3768 | 1.1281 | -27.777 |
| 3 | 0.2829 | 1.5446 | -21.428 |
| 4 | 0.5743 | 1.0338 | +17.647 |
| 5 | 0.2673 | 1.0907 | +36.363 |

It runs at twice the rate with two-step smoothing, four times above 1 kHz. Over the whole range its level changes by only 3.8 dB [calc, 08], so Fold is nearly a pure tone control.

**The gate** opens in 2 to 3 ms, falls fast at first and then slowly, and falls more slowly after it was open for long. That memory is the character.

**The pulser** strikes again by itself, 0.2 to 30 Hz, per note. No step sequencer: Movement has one.

## Parameters: 40 in five pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Fold, Lean, Cross, Ratio, Strike, Afterglow, Pulser, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Shade, Hold, Gate, Level |
| 3 Second | Second wave, Cross to, Free speed, Speed, Fine, Cross by strike, Second keys, Octave |
| 4 Shape | Fold by strike, Fold by key, Lean by strike, Strike length, Strike tone, Memory, Gate leak, Attack |
| 5 Voice | Pulser sync, Pulser length, Pulser chance, Glide, Drift, Width, Velocity, Voices |

Cross is how much the second oscillator bends the first; Cross to chooses Pitch, Level or Clang (three spare entries). Afterglow is how long the light fades. Gate has its three kinds and two spare entries.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Hold open**: tap for a pluck, lean for a held tone | Fold, Cross, Pulser speed |
| Slide | **Fold** | Lean, Ratio in whole steps, Afterglow |

**Floor.** A tap without pressure is a finished pluck at -30 LUFS or louder. This is the most natural use of pressure in the suite, so it must also feel right on a keyboard with a sustain pedal.

## Picture

One cycle of the real wave between five faint lines, the thresholds; every pleat over a line is shaded. Around it a shutter, open as far as the light is on. The question: *how folded, how open?*

## Targets

| What | Target |
|---|---|
| Harmonics at 55 Hz against the table in 08 §4.4 | 0.5 dB, down to -30 dB |
| Alias at full Fold | below -60 dB up to 2.5 kHz. The MIT project measured -47 dB there at twice the rate [read] |
| Level over the travel of Fold | within 3 dB |
| Gate | opens in 2 to 3 ms; shortest Afterglow falls by half in 15 to 40 ms |
| Colour of the tail | brightness falls at least one octave while loudness falls its first 12 dB |
| Memory | afterglow following a 2 s hold at least 1.5 times that following a tap |
| Pulser | on the grid within 1 ms when synced |
| Load, eight notes | 12 % of a core, 10 % is the aim |

## Presets: twelve to begin with

Wooden pluck · Skin and air · Folded bell · Vowel under the slide · Held by the finger · Slow lamp · Rain on tin (pulser, chance) · Bongo circle · Clang and leak · Bright bass · Two seconds later (memory) · Breathing drone.

## Rights

The circuits are from around 1970, long out of patent [memory]. The names Buchla and Music Easel are not used. The five-fold project is MIT: credit it in the file and in NOTES if its code is studied. aPathetic Fold is "public domain" only according to one listing: do not open its code before its licence text has been read.

## Needs first

Wave 1: shared voice allocator, 16 MIDI channels. Wave 2: five-cell folder and light gate in `ct-dsp`.

## Test first, and when to stop

1. **Two days:** gate and folder offline, eight notes at three velocities. If tapped notes do not sound struck rather than switched, work on the gate only. After three rounds without success, stop: the folder goes into Shear and nothing else is built.
2. On a Push: does leaning feel like holding a string? If not, pressure goes to Fold.

## Not settled

The light cell's curves: 08 §4.1 gives the range, not a measured unit. Tune by ear.

## Sources

08 §4.1 and §4.4 with their links. **Name:** no hit in two web searches on 28 December 2026; no register was opened.
