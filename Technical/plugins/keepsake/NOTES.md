# Keepsake

Lo-fi on one screen: noise, wobble, drive, bits, space and age, one knob each, each fully off at the left. With Live's own devices this takes Vinyl Distortion, Redux, a chorus, a saturator, a reverb and a filter, and each of them changes the level.

## Method

Input, drive (4x oversampled, first-order antiderivative curves), converter, moving read point, noise added, narrowing and band limits, drop-outs, space, tilt, mix against the delayed input.

- **Drive**: Warm is an offset `x / sqrt(1 + x^2)`, Crunch an offset asinh, Torn unequal hard rails between a 190 Hz high-pass and a resonant 3.6 kHz low-pass. A loudness table made from decaying noise holds the level.
- **Bits**: logarithmic squeeze (mu 30), rounding, sample-and-hold, unsqueeze. The squeeze keeps quiet notes audible at low word lengths. Word length falls from 13 to 3 bits and the rate from 44.1 to 2.4 kHz. Smooth is a two-pole filter at 0.42 of the rate.
- **Wobble** is defined in cents (70 at full, squared taper) and integrated into a delay. Four shapes: sine, random walk, fast sines, and jumps that slide home.
- **Noise** is all synthesised with fixed seeds: random impulses through moving band-passes for crackle and rain, filtered noise, mains harmonics, and fading band-passed noise with a whistle. Default Follow makes it stop when the input stops.
- **Space**: feedback delay network, Dattorro plate, or a spring made of 48 stretched allpasses inside two feedback loops.
- **Age**: 12 dB/octave limits closing to 280 Hz and 3 kHz, a 1.1 kHz resonance, 75 % narrower image, slow flicker, random drop-outs.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| All six knobs at 0, and Mix at 0, against the input | 2e-6 | exact, latency 127 samples |
| Loudness change of any knob at 25, 50, 100 %, all drive and space types | 3 LU | worst +2.0 LU (Spring at 100 %), Age at 100 % -1.7 LU |
| Loudness of the five noises at 50 % | within 6 LU | within 2 LU |
| Noise 3 s after the music stops (default) | below -80 dBFS | silent |
| Wobble shown as 17.5 ct | 10 to 23 | Warp 17.7, Drift 15.1, Flutter 12.3, Slip 22.6 |
| Mirror tone of 1 kHz at a 5790 Hz rate | 4790 Hz | 4790 Hz, -14 dB raw, -26 dB with Smooth |
| Full Age: 70 Hz and 12 kHz against 1.1 kHz | -22 dB | -30 and -34 dB |
| Loudest alias from Drive at 70 %, 5 kHz sine | -50 dB | -93 / -84 / -80 dB by type |
| Processor time (test build) | 15 % for heavy effects | 5 to 6 % |

## Limits

- Deep Wobble at slow rates runs later than the reported latency; the `lag_ms` meter shows by how much, 45 ms at most. Beyond that the depth is held back.
- Bits aliases on purpose. The hold works on whole host samples, so its rate jitters by one sample period.
- Changing the space type clears the old tail after a 15 ms fade.
- Hum is 50 Hz only.
- Noise is synthesised, so there is no imported recording.

## Borrowed code

None.
