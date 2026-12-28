# Mosaic

Twelve small sound engines behind three knobs that keep their meaning: Structure (what the sound is made of), Brightness (how much of the high end is heard) and Texture (how restless it is). The idea of a macro oscillator is well known; the engines, their ranges and their code were written for this plugin. The point is speed: pick a tile, drag a point, play. A held chord carries on while you change tiles.

## Method

| Engine | How it works | Structure, Brightness, Texture |
|---|---|---|
| Pair | saw and pulse (BLEP), low-pass | interval, filter, pulse width |
| Swarm | seven saws | spread (the far end sends some to other octaves), filter, wandering pitch |
| Fold | sine of a sine | symmetry, number of folds, growl at half the pitch |
| Ratio | two operators, phase modulation | ratio, modulation, feedback |
| Mouth | saw or breath through five formants | vowel, head size, breath |
| Chord | seven pulse waves: the root, and three notes for each ear | nine chords, filter, ensemble (detune and moving pulse width) |
| Partials | 16 sines | spacing, tilt, shimmer |
| Pluck | tuned string loop | pick place, pick hardness, scraping |
| Bars | 20 modes under a mallet pulse | string, bar, skin, bell; mallet; roll |
| Air | noise through three narrow filters per side | interval, upper filters, width of the filters |
| Dust | ten grains, each a two-operator ping | set of pitches, tone, density |
| Digital | sine restarted every cycle in a window | window, resonance, sample and bit reduction |

Structure rests on useful values (intervals, ratios) and glides quickly between them. Phase modulation depth, folds, partials and modes are limited so that their highest component fits the band at the played pitch, which replaces oversampling.

Snap is an envelope on Brightness, Drift two slow sines per knob and note, Scatter a random offset per note. Colour lowers a filter as the envelope falls, as in a low-pass gate. Pluck and Bars ring by themselves, so Decay sets their ring and the envelope only releases them. Changing the engine dips the voice for 4 ms, swaps, and strikes the new engine softly. Pressure "digs in": 60 % to Brightness and 40 % to Texture. The waves in the picture are rendered by the engines themselves.

Against the brief: Harmonics, Timbre and Morph are called Structure, Brightness and Texture; Mod amount and Spread became Drift and Scatter.

## Measured

| What | Target | Got |
|---|---|---|
| Loudness of the engines, averaged over twelve settings each | within 3 dB | within 0.7 dB |
| Loudness inside one engine over the same settings | 14 dB | 10.6 dB at worst |
| Tuning of ten engines, C2 to C7 | 3 cents | 0.00 cents; Swarm 2.8 |
| Alias floor at 1047 Hz, Brightness 80 %: Pair, Fold, Ratio, Chord, Partials | -80 dB | -88 dB at worst (Ratio) |
| The same for Digital | -80 dB | -50 dB, missed |
| Brightness from 10 to 45 to 80 %: gain in the centre of the spectrum, every engine, three Structures | 1.03 times | 1.05 times at worst (Bars) |
| Going through all engines under a held note: largest step against the largest in a still sound | 1.4 times | 0.64 times |
| Pressure on one of two notes: change of the other | -80 dB | none (-200 dB) |
| Centre of the spectrum, soft, hard, soft but pressed (G3, defaults) | +20 % each | 518, 757, 751 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -13.7; -5.8 dBFS |
| Load, eight voices, 48 kHz (test build), defaults; worst block of 64 | 15 % | 3.2 %; 3 % |
| Load of eight held notes in the dearest engine | 15 % | 11.4 % (Dust) |

## Limits

- Bright waves of Digital with Texture up alias on purpose, as reduced sample rates do. Strong feedback in Ratio does too.
- Swarm is up to 2.8 cents off on average with Structure at zero, because its seven saws are free.
- Dust and Air are tuned by filters and grains, not by cycles, and were left out of the tuning test.
- Brightness changes the mallet of Bars, and so its first moments. Averaged over a second it does little, as the table shows: the upper modes die quickly.
- Levels are matched as averages over the knobs. Within one engine the knobs still move the level, most of all in struck sounds.
- Phases restart with every note except in Swarm, so repeated notes in Fold, Ratio and Digital differ only by Scatter and Drift.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None. Oscillators, string, modes, formants, filters and reverb come from the shared library.
