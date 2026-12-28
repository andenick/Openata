# Wavetable Synth: growl

**Status: planned, wave 10, team Wavetable. Twenty more controls in a tool we have, not a new tool.** Nothing of the additions exists; Wavetable Synth (today the plugin `loom`) does. From report [18](../../../Inputs/research/18_komplete_synths.md), 5.1.
Marks: [read] source opened, [snippet] search result only, [measured] by our tests, [memory] not checked, [proposal] our own number. Nobody has listened.

**In one sentence.** Hold a chord, press one finger, and that one note begins to growl while the others stay clean.

## Why people love the idea

The growl of modern bass music is a wavetable whose place moves as fast as a tone, then a vowel, then hard levelling [snippet, report 18].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Wavetable | Two oscillators, two filters, a matrix [memory]. "Two of everything" is no reason |
| Free: Vital and its descendants (GPL), touch per note [snippet; code never opened] | **A strong rival with a very large library.** Ours has one finger, one growl, without setting up anything, and a picture that shows why. If a blind test does not prefer it, we say so on the tool's page |
| Wavetable Synth today | Pressure walks through the table at the speed of a hand. The table never moves at the speed of a tone |

## What is added

| Part | Controls | Detail |
|---|---|---|
| Second wave | Table 2, Position 2, Level 2, Interval, Detune 2 (5) | Level 2 starts at 0 |
| **Pull** | Source (sine, wave 2, noise), Ratio, Amount, To (phase, position, ring) (4) | Phase, never frequency: a constant part would detune [read, report 18] |
| Second warp | Type, Amount (2) | Two different warps against each other make the talking |
| Second filter | Type (low, band, notch pair, tuned comb, vowel), Offset, Resonance, Order (4) | In a row, side by side, or one per wave |
| Loop | Amount, Tone (2) | Filter back into the phase of wave 1, through tanh and a DC block |
| Press down | Amount (1) | Three bands, quiet up, loud held. Code of the Compressor |
| Second envelope | Attack, Decay (2) | Goes to Pull |

37 places are used, 57 afterwards, 63 are allowed. **Your own tables** come through the shared file loader of wave 7: single-cycle rows of 256 to 2,048 samples, plain WAV. Every new list has spare places from the start.

**At 0 every addition is silent, and all old presets give identical samples.** Page 1 does not change.

## Pressure and slide

Preset choice "Growl" in Press to: Pull and vowel together. Slide moves both positions in opposite directions. Everything per note.

## Picture

The woven surface shows wave 2 as a second thread. Pull makes the thread swing, drawn slowed down, not as a blur. The pressed note's thread is the one that moves.

## Targets

| What | Target |
|---|---|
| All old presets | identical samples |
| False tones, A3, ratio 1, Pull full and half | -60 and -80 dB (Q1) |
| Pitch with Loop at 70 % | within 5 cents, aim 2 (M6) |
| Pressing one of three notes | the others change by less than -80 dB (M6n) |
| Constant offset of a held note | -40 dB under the sound or better, as today |
| Loudness while Pull goes from 0 to 100 % | within 3 dB |
| Load, eight notes, both waves, no unison | 15 % of a core. More oversampling only where the slope of the phase asks for it |
| Own table of 64 rows | loaded within 200 ms outside the sound thread; the song opens without the file and says which one is missing |

## Presets: twelve, named by what the hand does

Press to talk · Half-time growl · Opens slowly · Sub with teeth · Vowel stab · Metal cry · Falling · Broken radio · Choir to stone · Slapped · Slow beast · The clean one below.

## Rights

Our own tables. No table, curve or preset of a product, and none "in the style of" one by name. Tables a user loads are the user's.

## Needs first

Voice strip (wave 1), sweep of the tool (wave 5a), file loader (wave 7).

## Test first, and when to stop

1. Pull and the vowel alone, one week, four presets. **Blind against twelve finished growl sounds** the owner already owns, equal loudness. If nobody ever picks ours, stop after Pull and do not add the second wave.
2. Load above 15 %: the second filter goes first.

## Name

"Growl" is the common word for the sound. It is a group of presets and a choice in a list, not a product name. Nothing to search.
