# Bend

Phase distortion: a cosine that is read at an uneven speed. It is the simplest way to get from a pure sine to a bright saw or a singing resonance without a filter, and it has a sound of its own: hollow, plastic, clean at the bottom. Two lines with eight shapes each are blended, detuned or multiplied.

## Method

- **Shapes** (`line.rs`, function `read`) are straight-line maps from phase to phase, as described in the public literature on phase distortion (research notes 04_dsp section 23). `Double` is our own variant. Every map is continuous in phase and in distortion, so nothing clicks while a knob moves.
- **Comb shapes** multiply a fast cosine by a window that is zero where the cycle restarts. The fast cosine climbs from harmonic 1 to 16 with Distortion, which sounds like a resonant filter opening. The ratio is not rounded to whole numbers, so the sweep is smooth.
- **Resonance** adds the same whistle to the other shapes and sets its strength in the comb shapes.
- **Aliasing.** The core runs at 4 times the sample rate. The steepest part of a shape may not pass 11 kHz, so high notes are bent less. The whistle fades out as it climbs from 9 to 15 kHz.
- **Mixing** (function `mix`). Mean and power of every shape are measured once over distortion and resonance. The mean is taken away before the envelope, or it would thump with every move of the bend. A shape that gets thin as it opens, above all the pulse, is lifted by two fifths of what it loses in decibels. Ring crosses from the two lines to their product at equal power, and the product is brought to the level of the lines; its own offset, which appears when both lines have nearly the same pitch, is removed by a 20 Hz high-pass in each voice.
- Tune moves all notes, also held ones, by up to two octaves.
- Sweep moves Distortion with its own envelope, separate from loudness; Sweep rise lets the sound open before it closes.
- Velocity opens the bend and lengthens the sweep's reach. Pressure and slide act per note.
- The picture uses the same `read` and `wave` functions as the sound, with the distortion published by the newest voice.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of all shapes at three keys | 1 cent | 0.00 cents |
| Peak of one note, velocity 0.8, all shapes | -19 to -8 dBFS | -17.5 to -9.0 dBFS |
| Level from Ring 0 to 100 %, six pairs of shapes | within 2.5 dB | within 1.5 dB (it fell by 7 to 8 dB) |
| Constant offset of a pressed chord, eight shapes with and without Ring | 23 dB under the sound | 48 dB or more |
| Full pressure on Distortion, change of the RMS level, all shapes | -4 to +6 dB | -4.0 to +2.8 dB; only Pulse loses level |
| Tune by a movement on a held note, an octave | 0.5 ct, no step | 0.00 ct; largest step 1.00 times the sound's own |
| Swell preset without and with full pressure | above -42 dB RMS; 10 to 20 dB louder | -33.8, -18.8 dB |
| Harmonics with Distortion at 0 | -90 dB | -141 dB |
| Harmonics above the eighth with Distortion at 100 %, each non-comb shape | -30 dB | -32 to 0 dB; Double misses at -32 dB, the others are -21 dB or higher |
| Loudest alias below 16 kHz, all shapes, C#5 to D#7, default settings, full velocity | -80 dB | -85 dB |
| The same with Distortion and Resonance at 100 % | -60 dB | -76 dB |
| Velocity 0.2 to 1.0, C2 | louder and brighter | +10 dB, spectral centre from harmonic 1.7 to 3.2 |
| Full pressure on one of two notes | own centre 1.3 times higher, other note unchanged | 1.85 times, other note 0.00 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.5 times | 0.99 times |
| Per-note bend of 7 semitones | 1 cent | below 0.01 cents |
| Largest step when stealing, when switching shapes | 1.8 times | 0.95, 0.97 times |
| Load at 48 kHz with all ten voices, average of all presets, release build | 3 % of a core; worst block of 64 samples 8 % | 2.6 %; 3.6 % (heaviest preset, Robot argument: 4.4 %; 5.9 %); 0.1 % in silence |

## Limits

- 10 voices. Width puts line A left and line B right, so with Blend at either end the sound leans to that side; turn Width down for a single line.
- High notes cannot be made as bright as low ones, because of the 11 kHz limit.
- The down-sampling filters delay the sound by about 5 samples (0.1 ms), not reported to the host.
- The narrowest pulses are almost all peak: they lose level as they open, by about 3 dB at full pressure, and two of them multiplied are quieter than their lines.
- Shapes and presets were set from measurements and theory. Nobody has judged them by ear yet.

## Borrowed code

None.
