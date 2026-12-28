# Pixel

The channels of early sound chips as an eight-voice instrument: pulse, stepped triangle to saw, short stored waves, and shift-register noise. Live can imitate this with a wavetable and a bit crusher, but then the steps alias or blur, and the fast arpeggio, stepped volume and tuned noise loops are missing. Here they are the instrument, and the picture shows the wave and the note in the same pixels the sound is made of.

## Method

- **Every wave is a staircase** (`src/chip.rs`). The time of each step is known exactly, so each one is replaced by a band-limited step from the shared library. Coarse levels stay, aliases do not. Waves are 32 steps long; Bits sets how many levels they have.
- **Pulse** has its mean removed, so that a narrow pulse does not push the speaker to one side.
- **Wave** reads eight waves computed here from eight harmonics each, not taken from any game or chip.
- **Equal level.** Stairs and Wave are rounded to the levels Bits allows and then brought to the same strength without their mean, so neither Bits nor Shape is a hidden volume knob. Pulse keeps its natural level: a narrow pulse is thinner.
- **Noise** is a linear feedback shift register of 15, 9, 7, 5 or 4 bits (loops of 32767, 511, 127, 31, 15). Clocks are chosen so that the loops repeat in tune with the key; the two shortest are pitched.
- **Arp** jumps once per 1/16 to 1/64, or 15, 30 or 60 times a second. Held keys sorts the keys you hold and plays one voice.
- **Volume** moves in the steps set by Bits when Stepped is on. At one bit it still has four steps.
- **Velocity** sets level, opens the low-pass and pushes Shape (Hit to shape).
- **Touch.** Per note: pressure to vibrato, shape, an octave trill or volume; slide to shape, fewer bits or pitch.
- **Echo** repeats left and right in turn on the song's grid.

Pitch, shape and volume are computed once per block of at most 32 samples. Pitch and loudness are drawn smoothly between them unless the arp or the steps ask for a jump.

## Measured

| What | Target | Got |
|---|---|---|
| Aliases up to 18 kHz, three pitched voices at 262, 1047, 2794 Hz | -70 dB | -118 dB or lower |
| Tuning of the same | 1 cent | 0.00 cents |
| Levels at 1, 2, 4 bits | 2, 4, 16 | 2, 4, 16 |
| Loudness over all of Shape: Stairs; Wave | 3 dB | 0.1; 0.3 dB (before: 0.6; 5.8 dB) |
| Loudness from 1 to 8 bits: Stairs; Wave | 3 dB | 2.2; 2.2 dB (before, Stairs: 9.7 dB) |
| Noise loops of 31 and 15 steps | 2 cents | 0.00 cents |
| Arp steps at 15 Hz and held keys at 1/16 | right note, 12 cents | all right, 0.0 cents |
| Sweep of 24 semitones, half way in time | 6 semitones left | 6.1 |
| Hard against soft hit (velocity 1.0, 0.3) | louder and brighter | +7.5 dB, highs a further +5.7 dB |
| Pressing one of two held notes | other unchanged | 0.00 dB on the other |
| Largest step while pressing | 1.1 times the held notes | 1.03 times |
| Bend of 7 semitones | 1 cent | 0.00 cents |
| Dotted eighth echo at 120 bpm | 18,000 samples | 18,000 |
| Load at 48 kHz, worst block of 64 | 15 % | 0.3 %, 0.6 % |

## Limits

- One waveform per instance: a whole tune in the old style needs one Pixel per channel.
- The low-pass is 6 dB/octave and there is no resonant filter. That is the style, but it means less variety than a wavetable synth.
- An arp step that falls inside a block is played at the start of the next one, at most 0.7 ms late.
- It follows the principles of such chips. It does not copy the mixing, tuning tables or faults of a particular one, and it cannot play their song files.
- Latency 16 samples, from the band-limited steps.
- Judged by measurements only; nobody has listened to it in this build.

## Borrowed code

None.
