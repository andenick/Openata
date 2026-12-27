# Twin

One to eight copies of the sound, each a little late, a little out of tune and never quite steady,
placed around the untouched original. For vocals, guitars, leads and widening mono sources.

## Method

- Every copy has its own delay and its own short time-domain pitch shifter (`GrainShifter`, 20 ms
  window) whose splices are aligned to the waveform. Half the window is delay, and it is counted
  in Delay, which is why that knob starts at 10 ms.
- Copies differ in lateness (1 to 2 times Delay), in detuning (both directions, uneven shares) and
  in place. The uneven steps keep their combs from lining up.
- Drift is slow random wander (0.8 Hz) with a fixed seed per copy, 9 cents standard deviation at
  100 %.
- Copies on the left are made from the left input and copies on the right from the right one.
- Mono proof replaces the copies by the difference of their two sides, added to the left and
  taken from the right. In the mono sum they cancel and exactly the original is left.
- Mix keeps the original whole up to 50 % and is scaled so that loudness stays the same.

## Measured

| What | Target | Got |
|---|---|---|
| Null at Mix 0 | under 1e-6 | 0 |
| Pitch of the first copy at Detune 5, 12, 40 | within 0.3 cents | 4.97, 12.00, 40.00 |
| Lateness of the first copy at Delay 10, 16, 37, 60 ms | within 0.2 ms | 10.10, 16.00, 37.00, 60.00 |
| Level of a held chord at 9, 20 and 40 cents, copies only | moves under 3 dB | 0.1 to 0.4 dB |
| Mono loss at default Mix: two copies, eight copies, four with Mono proof | under 3.5 dB | 0.7, 0.4, 1.5 dB |
| Mono loss, meter against a separate sum | within 0.8 dB | 0.1 dB |
| Mono proof: anything but the original in the mono sum | below -90 dB | -95 dB |
| Weakest tone in the mono sum at the defaults, over 4 s | above -12 dB | -1.3 dB |
| Level at Mix 25 to 100 % and at 1 to 8 voices | within 3 dB | -0.3 to +0.2 dB |
| Second harmonic of a 3 kHz tone, copies only | below -50 dB | -185 dB |
| Largest step while turning four controls on a 220 Hz tone | under 3 times the tone's own | 2.0 times |
| Load at 48 kHz, defaults, on a busy shared machine | under 15 % | 5 to 9 % |

## Limits

- Copies alone (Mix 100 %) lose about 3.6 dB in mono, as any two unrelated sides do.
- With Mono proof on, the mono sum drops with the original's own gain (3 dB at Mix 50 %), because
  Mix makes room for the copies. The balance inside the sound does not change.
- Mono proof needs copies that differ between the sides. With one voice in the middle, or Width at
  0 % on a mono source with one voice, the copies vanish.
- Splices are aligned to one waveform at a time. The chord figure is level only: above about
  20 cents dense chords can still flutter slightly. The window holds two periods down to 100 Hz,
  which is why Keep below starts at 110 Hz.
- There is no pitch or formant correction and no timing that follows the player.

## Borrowed code

None.
