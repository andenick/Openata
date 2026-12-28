# Reel

A tape machine: record equaliser, magnetic hysteresis, playback head, moving transport, hiss and wear. Its picture shows the tape itself riding sharp and flat with the sound printed on it. Live has no tape device; the usual substitutes add a tanh curve and a chorus. Here speed changes treble, bass, noise and where saturation starts, all together, as it does on a machine.

## Method

Input, record emphasis (high shelf at 3.5 kHz, 3 to 14 dB depending on speed), bias trim, Jiles-Atherton hysteresis at 4x oversampling (from `ct-dsp`, after Chowdhury, DAFx 2019), wear noise and drop-outs, exact inverse of the emphasis, head bump, hiss, playback loss, moving read point.

- **Speed.** Playback loss follows `exp(-k d) sin(kg/2)/(kg/2)`, `k = 2 pi f / v`, with 4 um gap and 0.5 um spacing (`Inputs/research/04_dsp.md` section 17). It assumes a machine whose equaliser already corrects thickness loss. It runs as a linear-phase filter designed from that formula, and the picture plots the same function. Slow speeds use more emphasis, so treble saturates first.
- **Head bump** frequencies (98, 60, 45, 38, 34 Hz) and the 3 dB height are chosen by judgement. I looked for published measurements by speed and found none I could cite.
- **Wow and flutter** are defined as pitch in cents and integrated into a delay, so the depth does not change with the rate. Wow is a sine plus random drift, flutter three sines plus noise. A 0.05 Hz leak keeps the read point centred.
- **Level** is matched by a table of K-weighted loudness over drive and loop width, made from decaying noise. It is written down in `src/makeup.rs`; a test compares it with the tape as it is.
- **Bias** changes loop width and the treble reaching the tape. There is no bias oscillator.
- **Age** increases head spacing to 9.5 um, adds noise that follows the signal, and drop-outs of up to 24 dB.

Changing speed or tape glides all filters over about 20 ms.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| 10 kHz against 1 kHz at 30 / 15 / 7.5 / 3.75 ips | formula, 1 dB | -0.4 / -0.8 / -1.9 / -5.2 dB, equal to the formula within 0.1 |
| Peak pitch error at Wow 10 and 40, Flutter 10 | near the setting | 10.3, 41.4 and 8.7 ct |
| Mean pitch at Wow 30 | 0.5 ct | -0.4 ct |
| Loudness over Drive -12 to 24 dB | 2 LU | spans 1.0 LU, always 0 to 1 LU below the input |
| Third harmonic of 300 Hz at -12 / 0 / 12 / 24 dB | rises | -45 / -34 / -20 / -12 dB |
| Compression over 20 dB of level at 3.75 ips | highs more than lows | 5.6 dB at 6 kHz, none at 400 Hz |
| Hiss set to -50 dB | 1.5 dB | -49.8 dBFS RMS |
| Arrival of an impulse | reported 158 samples | 158 |
| Loudest alias, 5003 Hz at -6 dBFS, Drive 4 / 12 / 24 dB | -60 dB at the default | -74 / -74 / **-48 dB** |
| Largest step when speed and tape change | 1.6 times steady | 1.25 times |
| Processor time (test build) | 15 % for heavy effects | 11 to 15 % |

The alias floor at full drive is poor for a loud 5 kHz sine. 8x oversampling would fix it and double an already high load.

## Limits

- Wow deeper than about 5 ct at the default rate needs more delay than the reported latency covers. The sound then arrives later on average; the `lag_ms` meter shows by how much (15 ms at 30 ct and 0.4 Hz or so). Host compensation cannot follow this without restarting.
- No print-through, crosstalk, tape-stop or reverse.
- Tape names describe behaviour, not products.

## Borrowed code

None.
