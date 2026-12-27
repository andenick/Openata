# Spiral

A phaser with two characters: the classic swing, and notches that climb or fall without ever
turning round. For pads, guitars, keys, hats, drum loops and slow builds.

## Method

- Swing: 2 to 24 equal first-order allpass stages (trapezoidal), mixed with their input, corner
  swept in log frequency. N stages give N/2 notches.
- Rise and Fall: N/2 second-order notches in a row, evenly spaced in log frequency, all moving at
  the same speed. Each fades in at one end of the range and out at the other, like the voices of a
  Shepard tone. After one turn every notch stands exactly where its neighbour stood, so the pattern
  repeats with no seam and can lock to the beat. A frequency shifter in a feedback loop, the other
  known way, neither locks nor keeps its notches complete. Notch width is a fixed share of the gap.
- Feedback in both is solved within the sample: every stage is linear in its input, so the whole
  chain is `gain * x + state` and the loop has a closed solution. The output is taken from behind
  the feedback sum, which keeps the notches complete at any feedback.
- Mix follows one law in both: at 50 % the notches are complete, at 100 % only the phase is left.
- Env follows peaks from -48 to -6 dBFS and moves everything by up to three octaves.
- A fixed make-up of up to 2 dB follows Mix, because complete notches cost about that much.
- Changing Motion or Stages fades to the original and back over 10 ms.

## Measured

| What | Target | Got |
|---|---|---|
| Notches, 4 stages at 1 kHz, feedback 0 and +-70 % | 414.7 and 2397.8 Hz, 1 % | 414.7 and 2397.8 Hz |
| Depth of those notches | over 40 dB | 82 to 110 dB |
| Climb and fall: one turn against the next | below -60 dB | -100 and -89 dB |
| Climb: largest step in any 10 ms of noise against the usual one | under 1.4 times | 1.11 times |
| Bar 1 against bar 201 when locked | below -60 dB | -176 dB |
| Null at Mix 0, Keep below on, 90 % feedback | under 1e-6 | 3e-8 |
| Loudness over the Feedback range, climbing | within 6 dB | -0.6 to +0.8 dB, -4.8 dB at 95 % |
| Loudness over the Feedback range, swinging | within 6 dB | -0.5 to -2.6 dB, -4.2 dB at 95 % |
| 95 % feedback, 8 Hz sweep over six octaves, Env full | finite, peak under 4 | 1.58 from 0.50 |
| Largest step while changing Motion and Stages on a 220 Hz tone | under 2.2 times | 1.3 times |
| Lift at -40, -20 and -6 dBFS with Env full | rises, 2.5 octaves or more | 0.5, 2.0, 3.0 octaves |
| Load at 48 kHz, defaults, on a busy shared machine | under 15 % | 3 to 7 % |

## Limits

- Loudness depends on where the ridges fall in the material. The figures are for one test mix; a
  single note can swell or dip by more as a ridge passes it.
- Notches fade out above 0.44 times the sample rate, so at 44.1 kHz the top octave has none.
- The sweep is clean: the stages do not react to the audio as the transistors in old pedals do, and
  there is no drive.
- With 2 stages Rise has a single notch, and the moment it starts over can be heard as a pause.

## Borrowed code

None.
