# Berth

Berth goes on the track that should make room and listens to the track that needs it. It has 240 small compressors side by side, one for every half semitone. Where the sidechain is loud, that part of the sound steps back, and the rest does not move. In the picture the sidechain is the tinted shape, the sound is the line, and the solid ink between them is what has just been given up.

## Method

Short-time Fourier transform of sound and sidechain with the same frames, 8x overlap, root-Hann windows, real gains per bin.

1. The sidechain's power is read by 240 bands, 24 per octave, each as wide as Precision says (an octave down to a sixteenth), after a fixed 4.5 dB per octave tilt.
2. Each band compresses according to its own level, with no reduction under the threshold, all of Depth 12 dB above it and a parabola between. The threshold counts from the loudest sidechain band between Low and High (three seconds of memory), or from 0 dBFS.
3. Attack and Release move the reduction in dB; the labelled time is when nine tenths of the way are done.
4. The gains are applied to middle and sides, scaled by Mid/Side.

The sidechain is analysed in the same frame as the sound, so the reduction is in place when a hit arrives and is not late.

### What it does not do, and why

Patents US 10,763,812 and US 11,469,731 concern identifying and remediating sound masking. Berth keeps clear of that idea by construction: it never compares the two signals, computes no masking or collision measure, and suggests no settings. Every band is driven only by the level of the sidechain at its own frequency, as in an ordinary sidechain-keyed multiband compressor, with many bands. The sound's own spectrum is measured for the picture and the loss meter and has no path to the gain (`Bands::listen` sees the sidechain alone). This is an engineering choice and no legal opinion. The project's own research asks for a review before release, and that review has not been done.

## Measured

| What | Target | Got |
|---|---|---|
| Silent or missing sidechain against the delayed input | -110 dBFS | -141 dBFS |
| Result plus Taken against the input | -110 dBFS | -175 dBFS |
| Depth 12 dB, 1 kHz tone in the sidechain: at the tone | 12 dB, 0.5 dB off | 12.0 dB |
| The same, below 600 Hz and above 1.7 kHz | 0.2 dB | 0.03 dB |
| Kick in the sidechain: change above 600 Hz | 0.2 dB | 0.01 dB |
| Depth 10 dB, sidechain 6 dB over the threshold | 7.5 dB, 0.6 dB off | 7.4 dB |
| Width of the slot at half depth, Precision 0 / 50 / 100 % | 1 / 0.3 / 0.1 octaves | 1.04 / 0.30 / 0.10 |
| Attack 150 ms, release 400 ms, to nine tenths | 25 ms, 45 ms off | 149 ms, 416 ms |
| Mid/Side at an end: the part that must stay | 0.1 dB | 0.0 dB |
| Musical noise with hiss in the sidechain, kurtosis ratio (1 is none) | 1.1 | 1.00; 1.06 with everything deep, fast and fine |
| Latency | as reported | 1024, 2048, 4096 samples (21, 43, 85 ms at 48 kHz) |
| Processor time with a sidechain, 48 kHz (test build) | 15 % | 1.9 % |

## Limits

- 21 ms is the least delay. It is fine in a mix and too much for playing live through it.
- Below about 100 Hz Normal cannot open a slot narrower than an octave or so. Fine halves that.
- With a frame of 43 ms, a very fast attack starts up to half a frame before the hit. On bass under a kick that sounds like a small dip; Fast makes it shorter.
- "Loudest" takes up to three seconds to follow when a sidechain gets much quieter.
- It ducks where the sidechain is loud even if the sound has little there. That is harmless, and it is the price of not comparing them.

## Borrowed code

None. Kurtosis ratio as a measure of musical noise: Uemura et al., IWAENC 2008.
