# Shear

A peak clipper for making things louder without hearing it. Live 13 has a clipper in Suite only; this one works everywhere, passes everything under the knee bit for bit, turns loud bass down instead of buzzing it, and prints how much false tone (aliasing) to expect at the current setting.

## Method

The clip curve is a straight line, a quadratic knee and a flat top. It is computed as the *difference* between output and input, so the main signal never goes through a filter. Only that difference is oversampled (2, 4 or 8 times) and shaped with second-order antiderivative antialiasing (Bilbao, Esqueda, Parker, Välimäki, IEEE SPL 24(7), 2017), then added back in step with the delayed signal. The shaper's delay is one sample at the high rate; it is padded to a whole sample at the host rate.

When filtering brings a peak back above the ceiling, a stereo gain stage catches it after downsampling. The gain holds across nearby peaks for 5 ms and releases over 40 ms. Strict ceiling applies a hard sample limit instead.

Low guard takes the lows (input minus a second-order high-pass, which stays in phase with the bass), holds their peaks and turns them down smoothly towards 4.4 dB under the ceiling. At 100 % all of the excess goes this way, at 0 % none.

Differences from the brief: Shape was dropped because Knee already runs from hard to round, and Listen took its place.

## Measured

Strongest false tone under 20 kHz, 5003.3 Hz sine, hardest knee, 48 kHz, in dB against the sine. The plugin shows the rounded-up version of this table.

| Into the ceiling | 3 dB | 6 dB | 12 dB | 18 dB | 24 dB |
|---|---|---|---|---|---|
| Live (2x, minimum latency) | -83.4 | -83.2 | -80.1 | -80.4 | -70.9 |
| High (4x) | -112.9 | -107.0 | -104.1 | -86.8 | -83.5 |
| Best (8x) | -126.0 | -122.9 | -129.8 | -128.0 | -103.8 |

| What | Target | Got |
|---|---|---|
| Below the knee, and at Mix 0 | null | bit-exact at all three qualities |
| Peaks over the ceiling, music 8 dB in, sample / true peak | 1 dB | Live +0.23 / +1.20, High +0.20 / +0.76, Best +0.19 / +0.65 dB |
| Same, 5 kHz sine 11 dB in | none set | Live +0.28 / +1.50, High +0.25 / +1.09, Best +0.24 / +1.09 dB |
| Strict ceiling, sample peak | 0 dB | 0.000 dB over (true peak still up to +1.7 dB) |
| Harmonics of a 50 Hz note 8 dB in | 20 dB better with Low guard | -11.8 dB without, -112 dB with |
| Loudness with Match level, Drive 0 to 12 dB | 1.5 LU | within 1.3 LU |
| Output plus Shaved off, minus driven input | -100 dBFS | -138 dBFS |
| Largest step while switching quality, match and guard | 1.5 times | 1.0 times |
| Latency at 48 kHz | | 83 samples in High and Best, 5 to 6 in Live |
| Load (test build, shared machine) | 5 % | about 7 % |

## Limits

- The soft ceiling allows up to 0.30 dB of sample overshoot on the wet signal before Match level, Mix and Output. True peaks can be higher. Use Strict ceiling for sample peaks and a true-peak limiter after it for masters.
- Strict ceiling clips without oversampling, so the alias table does not apply while it is on.
- The alias table was measured with one frequency. Higher notes alias more, lower ones less.
- Low guard needs about 2 ms to react, so the first half-wave of a kick is still clipped.
- Load is over 5 % in the lightly optimised test build because the oversampling filters run all the time.

## Borrowed code

None.
