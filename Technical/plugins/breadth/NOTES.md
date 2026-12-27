# Breadth

Stereo width per range. It always shows how much quieter the sound gets in mono.

## Method

- Left and right become centre (half the sum) and side (half the difference). Only the side is
  changed: the change is added to the left and taken from the right, so the mono sum stays the same
  sound at every setting and neutral settings are bit-exact.
- The side is split with three one-pole filters in a row at each edge. The three parts are what each
  cut takes away, so equal gains give back the input exactly, without phase shift or delay.
- **Spread** runs the centre through four short all-pass delays (1.3 to 5.3 ms), cuts it under
  180 Hz and adds it to the side.
- **Lost in mono** is `10 log10(1 + side power / centre power)`: average power of both speakers
  against the power of the mono sum, over 300 ms. The three ranges are read with fourth-order
  crossovers. The picture uses twelve band-pass filters from 40 Hz to 18 kHz.
- **Guard** compares side and centre power per range over 120 ms and lowers the side until the loss
  fits Most lost.

## Measured

Run `Technical/scripts/ct.sh ct-breadth -- --nocapture`.

| What | Target | Got |
|---|---|---|
| Mono sum, three extreme settings, difference from input | under -120 dBFS | -151 dBFS |
| Neutral settings | bit-exact | bit-exact |
| Published loss against loss measured on the audio, six signals | within 0.3 dB | within 0.05 dB |
| Two unrelated noises, 100 % / 200 % | 3.0 / 7.0 dB (theory) | 3.03 / 7.03 dB |
| Guard at 1 / 2 / 3 dB, noise that would lose 7 dB | within 0.3 dB | 1.00 / 2.00 / 3.00 dB |
| Low 0 % at 180 Hz: sides at 45 / 90 Hz | under -20 / -10 dB | -30.5 / -15.7 dB |
| High 200 % at 4 kHz: sides at 16 kHz / 900 Hz | +6 / under +2.5 dB | +6.0 / +1.9 dB |
| Spread 100 % on mono noise: correlation | under 0.2 | 0.00 |
| same, left against right | within 1 dB | 0.75 dB |
| Load, one core at 48 kHz, release build | 5 % | 2.2 % |
| Load printed by the tests (built without vectorising) | 5 % | 7.5 to 8 % on a busy shared machine (missed) |
| Latency | 0 | 0 |

## Limits

- The ranges overlap by about two octaves. A steeper split would need delay or phase shift in the
  side. That is why High at 200 % still lifts the sides by 1.9 dB two octaves below its edge.
- Spread combs each speaker on its own, as every all-pass widener does. Expect some colour on dry
  drums. This was measured only, not judged by ear.
- Spread on noise leans 0.75 dB to one side.
- Guard reacts over about 0.1 s, so single hits can pass wider than the limit. A single range read
  0.44 dB over at worst (Low, 3 dB) while the whole stayed on the limit.
- With sound that is only a difference between the sides, Guard nearly silences it: in mono there
  would be nothing left either.
- "Lost in mono" is power, not loudness: bass counts more than the ear would say. Read the ranges.
- The load includes the readings for the picture, which run whether the window is open or not.

## Borrowed code

None. Filters, crossovers and the all-pass chain come from `ct-dsp`.
