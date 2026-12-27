# Tide

Tremolo and auto-pan. Live's Auto Pan-Tremolo covers the plain cases. Tide adds a steady-loudness pan, a harmonic mode whose split can be moved, depth that follows playing, a wave you can draw, and a picture that shows left and right separately.

## Method

**Wave.** Trough to top to trough as a raised cosine, with the top at Peak. Shape to the right passes it through a normalised tanh (up to a near-square with 0.7 ms edges), to the left raises it to a power (up to 6) for short pulses. A drawn wave is sixteen points joined by monotone cubics (Fritsch and Carlson, 1980). The top of a shaped wave and the first point of a drawn one land on the beat.

**One wave, four readers.** Gain is 1 - depth (1 - wave). Right reads the wave up to half a swing after left (Pan), highs up to half a swing after lows (Harmonic). The bands come from a one-pole split that sums back to the input exactly, as in the 6 dB per octave networks of early harmonic tremolos. As Pan rises, gains move from linear to their square root, so that two sides half a swing apart always add up to the same power.

**Time.** With a note length the position comes from the host's beat for every sample. Free runs on its own clock; Drift bends its speed by up to about a third of an octave (one standard deviation), wandering at 0.7 Hz.

**Keep loudness** divides by the RMS of the gain over one swing, computed from the wave itself, limited to +6 dB. Tops therefore rise when it is on: up to 4.3 dB for a sine at full depth, up to 6 dB for pulses.

**Controls.** No Mix: Depth already is one. Mixing a harmonic tremolo with its input would do the same thing as lowering Depth.

## Measured

At 48 kHz, from `tests/tide.rs`.

| What | Target | Got |
|---|---|---|
| Null at Depth 0 with Pan and Harmonic up | 1e-6 | 0 |
| Trough at 50 % depth | -6.02 dB | -6.02 dB |
| Tops against the eighths | 2 ms | 0.71 ms late (the anti-click smoothing) |
| Bar 1 against bar 201, and against bar 2 | -90 dB | identical |
| Total power during a full pan | 0.2 dB | under 0.01 dB, sides up to 30 dB apart |
| Harmonic at 80 % depth: 110 Hz and 4.4 kHz | 10 dB, opposite ways | +11.6 and -11.9 dB |
| Same, a 700 Hz tone at the split | under 40 % of plain | 1.6 dB against 14.0 dB |
| Keep loudness over five settings | 0.5 dB | 0.12 dB or better |
| Largest step at the hardest chop, 110 Hz tone | 2.5 times the tone | 1.00 times |
| Load (test build) | 5 % | about 2 % |

## Limits

- In mono, a full auto-pan turns into a shallow tremolo at twice the speed (3 dB deep for a centred source).
- Keep loudness assumes a steady sound. On material shorter than a swing the result depends on where the notes fall.
- Changing Beat while playing jumps to the new place in the swing; the gain glides there in 0.7 ms.
- It does not model an optical or bias circuit; only the shape and the harmonic split are offered.

## Borrowed code

None.
