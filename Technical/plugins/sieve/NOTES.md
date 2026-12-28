# Sieve

A gate for every frequency on its own. What is loud enough falls through as dark ink, the rest is held back. With mild settings it cleans steady noise, with hard ones it thins a chord to its strongest partials, and with Scramble it breaks sound into tiles that trade places in time with the song. The picture is the last two seconds as a spectrogram, and beside it the present moment turned on its side, with the threshold to take hold of.

## Method

Short-time Fourier transform, 8x overlap, root-Hann windows, real gains per bin.

1. Level of a bin: power averaged over its neighbours and its recent past, both set by Smooth. Then a tilt around 1 kHz, because music falls towards the top and one flat line would cut only the treble.
2. Threshold: under the loudest partial (fast up, two seconds down), or fixed in dBFS.
3. Under the line the gain falls by 0.5 to 60 dB for each dB, set by Contrast, and never by more than Range.
4. Attack and Release move the gain; the labelled time is when nine tenths of the way are done.
5. Keep Quiet uses one minus the gain, so the two halves add up to the input.
6. Scramble moves whole pieces, a fifth of an octave wide, by whole bins. A shift of d bins gets an extra phase turn of d/8 circle per frame, without which a moved tone would flutter. The order is a hash of the position in the song, so a loop repeats. Below 100 Hz the gated bass stays in place, with the shuffle fading in between 100 and 200 Hz.

Musical noise, the twitter of single bins opening by chance, is kept down in the cleaning preset by averaging before the decision (Smooth), by a modest Range and by a soft Contrast. Hard settings make plenty of it on purpose.

Latency is one FFT frame and is reported; the dry path is delayed by the same amount.

## Measured

| What | Target | Got |
|---|---|---|
| Mix 0 % against the delayed input | null | exact |
| Open gate against the delayed input | -75 dBFS | -108 dBFS |
| Keep Loud plus Keep Quiet against the input | -110 dBFS | -141 dBFS |
| "Clean steady hiss", pink hiss -40 dBFS under a tone at -20 dBFS: hiss | 12 dB down | 13.7 dB down |
| The tone in the same test | 0.5 dB | 0.00 dB |
| Musical noise of the remaining hiss, kurtosis ratio (1 is none) | below 1.3 | 1.19 |
| The same with no Smooth, 60 dB Range, hardest Contrast | none, it is an effect | 45 |
| Attack 200 ms, release 500 ms, to nine tenths | 10 % | 200 ms, 507 ms |
| Change outside Low and High, with Scramble at 100 % | 0.2 dB | 0.04 dB |
| Level of a scrambled steady tone over 1.5 s | 0.5 dB | 0.02 dB |
| Latency | as reported | 1024, 2048, 4096, 8192 samples at 48 kHz |
| Processor time, 48 kHz (test build) | 15 % | 1.9 %, 3.0 % with Scramble and unlinked sides |

## Limits

- There is no "learn the noise" button: the framework stores parameters only, so a learned profile would be lost with the project. Threshold with Tilt fits noise that is a straight slope; hum and whine need an equaliser.
- Attack and Release shorter than a frame (5 ms at Short, 43 ms at Extra long) are limited by it, and hits smear by up to the frame length. Use Short for drums.
- A scrambled piece lands wherever its bins land and not on a scale. It is a texture and will clash with a melody.
- Where a piece moves into a wider place, the rest of that place stays empty.

## Borrowed code

None.
