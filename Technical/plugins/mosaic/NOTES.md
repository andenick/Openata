# Mosaic

Twelve small sound engines behind three knobs that keep their meaning: Structure (what the sound is made of), Brightness (how much of the high end is heard) and Texture (how restless it is). The idea of a macro oscillator is well known; the engines, their ranges and their code were written for this plugin. The point is speed: pick a tile, drag a point, play. A held chord carries on while you change tiles.

## Method

| Engine | How it works | Structure, Brightness, Texture |
|---|---|---|
| Pair | saw and pulse (BLEP), low-pass | interval, filter, pulse width |
| Swarm | seven saws | spread (the far end sends some to other octaves), filter, wandering pitch |
| Fold | sine of a sine | symmetry, number of folds, growl at half the pitch |
| Ratio | two operators, phase modulation | ratio, modulation, feedback |
| Mouth | saw or breath through five formants | vowel, from closed to open: oo, ee, ih, eh, ae, ah; head size; breath |
| Chord | seven pulse waves: the root, and three notes for each ear | nine chords, filter, ensemble (detune and moving pulse width) |
| Partials | 16 sines | spacing, tilt, shimmer |
| Pluck | tuned string loop | pick place, pick hardness, scraping |
| Bars | 20 modes under a mallet pulse | string, bar, skin, bell; mallet; roll |
| Air | noise through three narrow filters per side | interval, upper filters, width of the filters |
| Dust | ten grains, each a two-operator ping | set of pitches, tone, density |
| Digital | sine restarted every cycle in a window | window, resonance, sample and bit reduction |

Structure rests on useful values (intervals, ratios) and glides quickly between them. In Mouth it glides evenly: ct-dsp's vowel filter follows the order in which phonetics lists vowels, which opens the mouth and closes it again, so that full pressure ended where it began. Mosaic has its own filter with the same formant tables, in an order that only opens, and brings the six vowels to one loudness; by the tables alone the open mouth is the quieter one. Phase modulation depth, folds, partials and modes are limited so that their highest component fits the band at the played pitch, which replaces oversampling.

Snap is an envelope on Brightness, Drift two slow sines per knob and note, Scatter a random offset per note. Colour lowers a filter as the envelope falls, as in a low-pass gate. Pluck and Bars ring by themselves, so Decay sets their ring and the envelope only releases them. Changing the engine dips the voice for 4 ms, swaps, and strikes the new engine softly. Pressure "digs in": 60 % to Brightness and 40 % to Texture. The waves in the picture are rendered by the engines themselves.

Against the brief: Harmonics, Timbre and Morph are called Structure, Brightness and Texture; Mod amount and Spread became Drift and Scatter.

## Measured

| What | Target | Got |
|---|---|---|
| Loudness of the engines, loudest 0.4 s, averaged over five settings each | within 1 LU | within 0.4 LU (before: 5.0 LU) |
| Level inside one engine over twelve settings | 11 dB | 10.6 dB at worst |
| Mouth, Structure 0 to 100 %: centre of the spectrum at 98 Hz | rises | 290 to 691 Hz, largest step back 3 % (before: up to 635 Hz and back to 435) |
| Loudness of its six vowels, over eight keys | within 1.5 LU | within 0.8 LU (before: 6.0) |
| Air, Brightness 10 to 95 %: change of level | 3 dB | 1 dB (before: up to +8.6 dB) |
| Tuning of ten engines, C2 to C7 | 3 cents | 0.00 cents; Swarm 2.8 |
| Alias floor at 1047 Hz, Brightness 80 %: Pair, Fold, Ratio, Chord, Partials | -80 dB | -88 dB at worst (Ratio) |
| The same for Digital | -80 dB | -50 dB, missed |
| Brightness from 10 to 45 to 80 %: gain in the centre of the spectrum, every engine, three Structures | 1.03 times | 1.05 times at worst (Bars) |
| Going through all engines under a held note: largest step against the largest in a still sound | 1.4 times | 0.64 times |
| Pressure on one of two notes: change of the other | -80 dB | none (-200 dB) |
| Centre of the spectrum, soft, hard, soft but pressed (G3, defaults) | +20 % each | 308, 397, 399 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -11.4; -2.9 dBFS |
| Load, defaults, 48 kHz (perf tool); worst block of 64 | 3 %; 8 % | 1.8 % (before: 2.4 %); 2.0 % |
| Load of eight held notes in the dearest engine, optimised | 15 % | 5.4 % (Chord) |

## Limits

- Bright waves of Digital with Texture up alias on purpose, as reduced sample rates do. Strong feedback in Ratio does too.
- Swarm is up to 2.8 cents off on average with Structure at zero, because its seven saws are free.
- Dust and Air are tuned by filters and grains, not by cycles, and were left out of the tuning test.
- Brightness changes the mallet of Bars, and so its first moments. Averaged over a second it does little, as the table shows: the upper modes die quickly.
- Loudness is matched as an average over the knobs. Peaks are not: struck and noisy engines stand higher or lower on a meter. Within one engine the knobs still move the level, most of all in struck sounds.
- Phases restart with every note except in Swarm, so repeated notes in Fold, Ratio and Digital differ only by Scatter and Drift.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None. Oscillators, string, modes, formant tables and reverb come from the shared library; the filters are its state-variable filter, written for two channels or five resonances at once.
