# Squeeze

A compressor that explains itself. The level history runs straight into the transfer curve on one dB scale, so you see what was taken away, why, and how far the gain lags behind the curve. Level match keeps the loudness constant while you turn knobs. Over an ordinary compressor it adds make-up by measurement and one control that runs from clean to coloured.

## Method

Detector (input or sidechain, 12 dB/oct low cut, peak or 10 ms average) feeds three gain computers with soft knees (Giannoulis, Massberg and Reiss, "Digital Dynamic Range Compressor Design", JAES 60(6), 2012). All three behaviours always run and Character blends their gain in dB, so moving it never switches anything.

- **Clean**: smooth decoupled detector, a peak hold with release followed by a one-pole attack. Auto release adds an envelope that charges in 250 ms and lets go ten times slower.
- **Optical** (50 %): knee 12 dB wider. Half of the reduction releases at 0.4 times Release, half at 3 to 30 times Release (6 s at most), longer the more the last 2.5 s were compressed. Second harmonic.
- **FET** (100 %): half the knee. A feedback compressor with ratio R behaves like a feed-forward one with time constants divided by R while its output is above the threshold. That closed form is used instead of a loop with a delay in it. Third harmonic.

These describe published behaviour. They are not circuit models.

Colour runs 4 times oversampled, and only the harmonics it adds pass through the oversampler (5 samples of latency). The compressed signal itself takes a plain delay, so the clean end is untouched. The shaping is scaled to the threshold, so a quiet track gets the same colour as a loud one.

Level match compares K-weighted energy of the input and the compressed signal. After a change it listens over a short window that grows to 10 s, ignores passages 10 dB below the mean and the first 100 ms of a phrase, and cannot exceed what the curve could remove at 0 dBFS.

The window shortens once the controls have settled for 150 ms. Movement and camera routes leave it running, so the match follows average loudness over the cycle.

Changes from the brief: Makeup became Output, since Level match does the make-up.

## Measured

At 48 kHz, in the test build.

| What | Target | Got |
|---|---|---|
| Static curve, five points, 4:1, 6 dB knee | 0.1 dB | 0.001 dB |
| Attack at 10 ms | 5 % | 9.98 ms |
| Release at 100 ms | 15 % | 110.5 ms (the attack stage adds to it, as the method predicts) |
| FET attack at 10 ms and 4:1 | 2.5 ms | 2.48 ms |
| Optical release to 90 %, Release 100 ms | at least twice as long after long compression | 0.8 s after 0.2 s, 2.8 s after 8 s |
| Loudness change, Threshold -10 to -55 dB at 6:1, three characters | 1 LU | 0.15 LU |
| Distortion of 1 kHz at 10 dB reduction | rising with Character | clean -135 dB, optical 1.5 %, FET 2.4 % |
| Alias floor, 5 kHz at 0 dBFS, FET | -80 dB | -135 dB |
| Error at Mix 0, look ahead 0, 1.3 and 10 ms | none | 0 |
| Roughness while a control jumps, against a still tone | 8 times | 1.1 times |
| Load, default settings | 5 % | 2.7 % of CPU time (the battery reads up to 8.5 % by the clock on a busy machine) |

## Limits

- Level match is a running measurement. Two passes over the same bar can differ by a fraction of a dB while it settles. Switch it off and set Output by hand when a print must repeat exactly.
- Attack under 1 ms on bass bends the waveform, as in any compressor. Gain changes are not oversampled; use Look ahead.
- With Listens to at Sidechain and nothing connected, the input is used and the window says so. A connected but silent sidechain gives no compression.

## Borrowed code

None.
