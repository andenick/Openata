# Partials

Additive synthesis you can hold in your hand: up to 96 sine waves per note, shaped by seven knobs instead of 96 sliders, and sixteen bars to draw your own colour. What it does better than a filter synth is change single partials: they fade at their own speeds, drift, blur into bands of noise, stretch into bells.

## Method

- **Oscillators** (`bank.rs`). Each partial is a pointer rotated by a fixed angle per sample and set anew from its phase every 32 samples, so errors cannot build up. Levels ramp linearly within each block.
- **No aliasing.** Partials fade out between 17 and 19.5 kHz and are not computed above that. There is nothing to filter.
- **Spectrum.** Tilt is a straight line in dB per octave. Odd and even mutes one kind. Morph moves from that to the sixteen drawn heights. The sum is normalised, so that rich spectra are not much louder than thin ones.
- **Formant** is two bell curves at a fixed frequency, evaluated per partial. It does not move with the note.
- **Fade** makes the decay of partial k faster by k to the power 1.1 times Fade, and lowers what sustains. **Bloom** delays high partials.
- **Blur** moves pitch, level and place of every partial at random, 2 to 12 times a second, about 20 cents on average at full Blur. Phases then also start at random; with Blur at 0 they start aligned for a firm attack.
- Level replaces Count among the macros of the brief, because every instrument needs it at hand and Count changes little between 32 and 96. Drift is in the Spectrum group for the same reason; Fade took its place because it decides between plucked and held.
- The picture uses the same functions as the sound, and shows the levels published by the newest voice.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, C2 to C7 | 0.5 cents | 0.000 cents |
| Tilt line up to partial 32 | 0.1 dB | below 0.01 dB |
| Even partials with Odd and even at -100 % | -90 dB | -134 dB |
| Drawn heights with Morph at 100 % | 0.1 dB | below 0.01 dB |
| Loudest sound between the partials, 96 partials, no tilt, C#5 to D#8 | -90 dB | -119 dB |
| Decay of partials 1 and 8, Decay 4 s, Fade 50 % | 15.0 and 47.1 dB/s | 15.0 and 47.0 dB/s |
| Velocity 0.2 to 1.0, C2 | louder and brighter | +11.5 dB, spectral centre from harmonic 2.7 to 6.8 |
| Full pressure on one of two notes | other note unchanged | own twelfth partial +22 dB, other note 0.00 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.5 times | 0.87 times |
| Largest step when stealing, when jumping from shaped to drawn | 1.8 times | 0.65, 0.50 times |
| Peak of one note, velocity 0.8, C2 to C7 | -18 to -9 dBFS | -11.1 to -9.4 dBFS |
| Load at 48 kHz, test build | 15 % | 7.6 % |
| Worst block of 64 samples | 100 % | 6 % |

## Limits

- Ten notes. Partials above 96 are missing, so notes below about 150 Hz end before the top of hearing.
- Envelopes move in steps of 32 samples (0.7 ms) with straight lines between. The shortest attack is therefore about 1 ms.
- Heights are not taken from recordings. There is no resynthesis: the plugin core cannot open files.
- With Swell and Press depth at 100 % a note is silent until it is pressed. That is intended.
- Voices were set from measurements and theory. Nobody has judged them by ear yet.

## Borrowed code

None. `hands.rs` is shared by copy with Sextet, Bend and Drawbar.
