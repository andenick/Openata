# Balm

Balm listens for frequencies that stick out of their surroundings and turns down only those, for as long as they stick out. The picture is a curtain that hangs over the spectrum and falls where sound is being taken away; the line below it is as far as it may fall, and can be dragged. Delta lets you hear what is behind the curtain.

## Method

Short-time Fourier transform, 8x overlap, root-Hann windows on both sides, gains per bin with the phases untouched. FFT 1024, 2048 or 4096 at 44.1 and 48 kHz, longer at higher rates.

1. The power spectrum is read by 240 bands, 24 per octave, each with two "ears": one as wide as Sharpness says (a third of an octave down to a sixteenth) and one a third of that width. The wide ear notices a honk, the narrow one a whistle.
2. Each ear is compared with the octave on either side, itself left out, after a fixed 4.5 dB per octave tilt. The comparison is a fourth-power mean. It follows the tops of a row of overtones and not the gaps, which is what keeps ordinary harmonic sound out of the net.
3. What stands out by more than Selectivity, plus a margin for chance, is turned down 2 dB for each dB, bending until Depth is the most there is.
4. The reduction moves with an attack of an eighth of Recovery (4 ms at least) and a release of Recovery, and is smoothed over neighbouring bands.

The margin for chance is the answer to musical noise. An average of n independent bins of noise wanders by 4.3 dB / sqrt(n), so a threshold must lie above that or it will chase accidents. n is known from the ear's width and the smoothing time, so the margin is calculated and there is no knob for it.

Both channels always get the same gain, so the image does not move. Dry is delayed by the reported latency. Peaks are measured at all levels alike; nothing quieter than 50 dB under the loudest band is judged.

"Speed" from the brief is called Recovery, because it is a time and longer is slower.

## Measured

| What | Target | Got |
|---|---|---|
| Depth 0 or Mix 0 against the delayed input, all resolutions | -110 dBFS | -137 dBFS |
| Delta plus output against the input | -110 dBFS | -157 dBFS |
| 12 dB ring (Q 8) at 3 kHz in pink noise, defaults | 4 dB down | 6.1 dB down |
| The same, an octave to either side | 0.3 dB | 0.00 dB |
| Even overtones of 82 to 440 Hz | 0.2 dB | under 0.2 dB |
| Even overtones of 880 Hz | 1 dB | 2.1 dB: missed |
| One overtone raised by 12 dB | 4 dB down | 6.4 dB down at least |
| Musical noise, kurtosis ratio on plain noise (1 is none) | 0.95 to 1.05 | 1.00, level change -0.01 dB |
| The same in the ring while it is turned down 6 dB | 0.7 to 1.2 | 0.96 |
| The same with every knob at its extreme, turned down 10 dB | 0.7 to 1.2 | 0.71 (steadier than the source, not more restless) |
| Recovery at 100 and 600 ms | 25 %, 15 % | 109 and 598 ms |
| Latency | as reported | 1024, 2048, 4096 samples (21, 43, 85 ms at 48 kHz) |
| Processor time, 48 kHz (test build) | 15 % | 1.8 % |

The sung vowel used in the tests is synthetic. Balm has not been judged on recordings of real singers by ear.

## Limits

- It has latency and there is no zero-latency mode. A filter bank with 60 or so dynamic bells would do it at lower precision; it is not built.
- High solo notes with few overtones (above about 700 Hz) look like resonances, because each overtone does stand alone. Raise Selectivity for flutes, whistles and high synth leads.
- Below about 100 Hz Normal resolution cannot tell neighbours apart. Use Fine.
- With 2048 samples a gain change spreads over 43 ms, so a deep cut can soften the hit just before it. Fast halves that.

## Borrowed code

None. Kurtosis ratio as a measure of musical noise: Uemura et al., "Automatic optimization scheme of spectral subtraction based on musical noise assessment via higher-order statistics", IWAENC 2008.
