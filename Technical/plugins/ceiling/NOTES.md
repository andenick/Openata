# Ceiling

A true-peak limiter with a loudness reading and a target to aim at.

## Method

Drive, then four stages in a row, all in one fixed delay:

1. **Clip share.** Peaks over the ceiling keep `1 - share` of their height in dB. Only the
   difference from the input is shaped, at 4x with first-order antiderivative anti-aliasing, so
   anything under the ceiling passes untouched.
2. **Smooth.** A slow gain rider (12 ms attack, programme-dependent release) works from 1 dB under
   the ceiling. Smooth sets how much of its gain is used.
3. **Main limiter**, 5 ms look-ahead, with the Release control. Peaks are found between samples
   with 32 taps at 8 points per sample and a parabola between them.
4. **Last limiter**, 1.5 ms look-ahead, 25 ms release. It catches the new peaks that the earlier
   gain changes make. Peaks are found with 96 taps at 8 points per sample and a parabola between.

Both limiters aim 0.05 dB under Ceiling. Each side hears itself in full and the other scaled by
Link, so neither side is ever turned down less than it needs.

The loudness reading is integrated loudness to ITU-R BS.1770 / EBU R 128. It restarts when playback
starts and 0.1 s after a control that changes loudness stops moving, unless Keep reading is on. "Drive to target" is target
minus reading; the button in the picture adds it to Drive.

## Measured

Run `Technical/scripts/ct.sh ct-ceiling -- --nocapture`. Overshoot is read with a separate meter in
the test file (96 taps, 23 points per sample), after 18 dB of Drive.

| What | Target | Got |
|---|---|---|
| Worst true-peak overshoot, 7 signals x 3 settings, 48 kHz | under +0.05 dB | -0.017 dB (none) |
| Clipped noise at 44.1 / 96 kHz | under +0.05 dB | -0.058 / -0.080 dB (none) |
| Under the ceiling, Drive 0 | bit-exact, delayed | bit-exact |
| Quiet side while the other limits 12 dB, Link 0 / 100 % | 0 / -12 dB | 0.00 / -12.1 dB |
| 50 Hz tone, 7 dB into limiting, distortion: default | under -20 dB | -33 dB |
| same, Release 200 ms, Smooth 100 %, no clipping | under -50 dB | -66 dB |
| same, Release 5 ms, no clipping | none set | -41 dB |
| same, Clip share 100 % | none set | -12 dB |
| Following the target helper from Drive 0, third reading | within 0.5 LU | 0.31 LU |
| Load, one core at 48 kHz, release build | 15 % | 4.7 to 18.7 % in six runs on a busy shared machine, five of them under 12 % |
| Load printed by the tests (built without vectorising) | 15 % | 16 to 46 % (missed) |
| Latency | none set | 486 samples (10.1 ms) at 48 kHz |

## Limits

- An earlier version used the peak finder in `ct-dsp` for both stages. It let clipped noise through
  up to 1.3 dB over, because 32 taps read energy just below half the sample rate too low.
- "None" above means none of these signals. A meter or converter with another filter can read a
  few hundredths of a dB differently, and lossy encoding adds its own peaks.
- Most of the load is the long peak finder, which only rests when the sound stays well under the
  ceiling.
- The latency is fine for mixing and mastering, too long for playing live through it.
- Clip share is not included in the "Turned down" number.
- The drive helper assumes 1 dB of Drive gives 1 dB of loudness. Under heavy limiting it gives less,
  so it takes two or three rounds. A target the material cannot reach stays out of reach.

## Borrowed code

None. Loudness and true-peak definitions follow ITU-R BS.1770-4 and EBU R 128.
