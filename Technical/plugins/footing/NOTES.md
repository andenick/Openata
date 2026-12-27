# Footing

Lines up a bass with a kick and shapes the octave that carries both. Kick and bass often cancel although each sounds right alone, and nothing in Live shows it: you nudge a track, flip a switch and hope. Footing listens to both, draws the two low waves and their sum from the moment of the hit, measures which delay and polarity add up best, and applies them with one click.

## Method

Input, then phase, polarity and delay, mono below, Tighten, added Sub and Harmonics, Output.

- **Phase** is a first-order allpass whose corner is placed so that the turn at Phase at is exactly the angle shown.
- **Delay** rests on whole samples, so highs are untouched, and glides through Hermite interpolation while it moves.
- **Alignment search.** This track (before delay and flip, after phase) and the sidechain are low-passed at Low band (24 dB per octave), decimated to 4 kHz and cross-correlated at 81 lags from 0 to 20 ms with a 3 s average. The highest magnitude wins, with a small bias toward short delays and no flip, and is refined with a parabola. `fit` is the power of the sum over the sum of the powers.
- **Phase tracker.** A state-variable filter gives lowpass and bandpass outputs that are 90 degrees apart at every frequency; slow level followers even out their amplitudes. The result is the level and phase of the lowest partial without the delay of a Hilbert filter.
- **Sub** is the cosine of half that phase times the level, choosing at each sample the square root that continues the last one. It is made from the mono signal between 32 Hz and twice Sub below.
- **Harmonics** are Chebyshev polynomials of the cosine, times the level. They cannot alias (the source stops at 250 Hz) and their balance does not depend on level.
- **Tighten** drives a low shelf. For every dB the low level has fallen since its last peak (after 1.5 dB) it takes up to two more. A rise of 4 dB after a dip counts as a new note. The remembered peak sinks to a held level within about a second.

Changes to the brief: Sub freq moved out of the macros and Harmonics took its place, because bass that small speakers cannot play is the more common problem.

## Measured

| What | Target | Got |
|---|---|---|
| Defaults | bit-identical | bit-identical |
| Delay 7.5 ms with Flip | 360 samples | 360 samples, error under 1e-6 |
| Phase at 30, 90, 150 degrees | 0.5 degrees | 30.00, 90.00, 150.00 |
| Kick 5 ms late and upside down | 5.0 ms, flip | 4.88 ms, flip, confidence 0.99 |
| Fit before and after using it | promised +2.83 dB | -0.07 to +2.82 dB |
| Unrelated notes (83 Hz against 50 Hz) | no advice | confidence 0.00, fit -0.03 dB |
| Sub from 55, 70, 90 Hz, relative to the note | an octave down, clean | -1.3, -2.2, -4.9 dB; distortion -39, -44, -50 dB |
| Harmonics of 50 Hz at 100 % | same at -6 and -46 dBFS | -6.9, -6.6, -10.8 dB at both |
| Tighten 100 %: fall of a tail in 100 ms | over twice as fast | 22.3 dB instead of 8.7 dB |
| Tighten 100 %: hit, held note | 0.7 dB, 0.1 dB | **-0.87 dB**, 0.00 dB |
| Largest bend while any control moves, against holding still | 4 times | 2.6 times (Listen) |
| Load at 48 kHz (test build, busy machine) | 5 % | **5.1 %** |

The hit loses 0.9 dB at full Tighten because the shelf needs a few milliseconds to open again after a silence. Below 50 % it is less.

## Limits

- The track can only be moved later. If the bass must come earlier, put Footing on the kick and the bass on the sidechain.
- Bass and kick on different pitches cannot be aligned by any delay; the plugin says so through `confidence` and offers nothing.
- The found delay is about 0.1 ms short for decaying notes that rise at different speeds.
- Sub and Harmonics follow one partial. Chords below Low band give a rougher tone, not two clean ones.
- Sidechain levels are taken as they arrive. If the kick's fader comes after the sidechain tap, the sum drawn is not the sum in the mix; the best delay is still right.
- No automatic correction: the user or an agent applies the advice, so nothing moves by itself during a song.

## Borrowed code

None.
