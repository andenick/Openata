# Sway

Moving copies of the sound, in four voices: a chorus, a three-line string ensemble, a widener that
barely wobbles, and a flanger that passes through zero. For guitars, keys, pads, synths and buses.

## Method

- Chorus, Ensemble and Space run through a bucket-brigade delay model (Holters and Parker, DAFx-18).
  The filters before and after the chain are split into first-order modes that are evaluated at the
  exact instant of each clock tick, so the clock slides freely without oversampling. The clock is
  modulated, not the delay time. Charge moves once per tick; both filters scale together with Tone.
- Grit is a soft limit on every charge entering the chain, inside the clocked part. Hiss is noise
  added at the same place, so it is filtered and moves with the sweep.
- Chorus: one rounded triangle, right side a quarter turn after the left. Opposite sweeps sound a
  little wider but stand still in mono (measured: 12.7 dB hole at 150 Hz), so they are not used.
- Ensemble: three lines a third of a turn apart, each with a slow and a nine times faster sine, and
  resting at 0.7, 1 and 1.4 times Delay for the same reason (15.5 dB hole with equal delays).
- Space: opposite sweeps, each side getting the other's copy inverted at 70 %.
- Flanger: clean cubic-interpolated lines. The original waits 5 ms so the copy can get ahead of it;
  that wait is reported as latency. The sweep slows down around zero.
- Depth is reduced as Rate rises, so that the pitch wobble does not grow without limit.
- Delay changes glide; changing Voice dips the output for 8 ms.

## Measured

| What | Target | Got |
|---|---|---|
| Null at Mix 0, all voices | under 1e-6 | 3e-8 |
| Delay against the knob (2, 6.3, 15 ms), filter delay removed | 0.05 ms | 0.014 ms |
| Level at the Tone frequency (3, 5.4, 9 kHz) | -3 dB, within 0.8 | -3.1 to -3.2 dB |
| Pitch wobble, meter against the pitch heard | within 12 % | 12.0 against 12.1 cents |
| Flipped flanger at the crossing | below -35 dB | -73 dB |
| Mono loss at Depth 70 %, Mix 50 % (Chorus, Ensemble, Space, Flanger) | under 3.5 dB | 0.9, 0.8, 2.1, 0.4 dB |
| Mono loss, meter against a separate sum | within 0.8 dB | 0.1 dB |
| Weakest tone in the mono sum over whole swings (Chorus, Ensemble, Space) | above -12 dB | -9.0, -10.9, -5.9 dB |
| Movement of a 45 Hz note, Keep below off and at 200 Hz | under 1.5 dB | 10.8 dB and 0.7 dB |
| Largest step while changing Voice and Delay on a 220 Hz tone | under 3 times the tone's own | 1.8 times |
| Loudest inharmonic partial below 16 kHz, copies only, Grit 0 to 100 % (1, 3, 5 kHz) | below -60 dB | -61 to -69 dB |
| Peak at 92 % feedback from -6 dBFS material | bounded | -6.5 dBFS |
| Bar 1 against bar 201 when locked, all voices | below -60 dB | -160 dB or better |
| Load at 48 kHz, defaults, on a busy shared machine | under 15 % | 4 to 14 % |

## Limits

- Mono loss is measured against the input's own mono balance and averaged over 300 ms. It counts
  only what summing removes; comb colour that is already present in each side is not in it.
- Space costs the most in mono by design: its copies cancel, and what remains is the original.
- Tones near the first notch (about 100 to 200 Hz at default Delay) lose the most. Keep below at
  200 Hz removes that.
- The flanger adds 5 ms of latency, so changing to or from it makes the host realign.
- Copies carry clock images about 61 to 69 dB under a tone, with or without Grit. They come from the
  modelled input filter, which lets a little through near the clock frequency.
- The filter values stand for one typical chorus circuit. No particular unit is modelled, and there
  is no compander, so Hiss does not pump with the signal.

## Borrowed code

No code. The poles and residues of the two filters in `src/bucket.rs` are numbers published in
jpcima/bbd-delay-experimental (Boost Software License 1.0), taken from our own research notes.
