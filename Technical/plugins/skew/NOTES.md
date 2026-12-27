# Skew

A frequency shifter: it adds the same number of Hz to every partial instead of multiplying them. That one operation is a flanger that never turns back (below 3 Hz), roughness and beating (3 to 30 Hz), or bells and robots (above). A loop with a delay repeats the shift, so echoes climb or sink in even steps.

## Method

**Single sideband.** Two chains of allpass filters give copies of the input 90 degrees apart. Multiplied by cosine and sine and subtracted, they leave only the wanted sideband (`FreqShifter::quadrature`). Leaving out the sine half gives both sidebands, which is Ring; Direction cross-fades between them. The carrier is computed once per sample and turned by the step in between.

**Twice the sample rate.** Shifting up can push partials past the top, where they would fold back. The shifter runs at 2x, so they are filtered out. This costs 4 samples of latency and passes everything to 18 kHz unchanged.

**The loop.** Shifted sound goes through the DC blocker, Tone and the delay, and back into the shifter. Delay times are whole samples, so nothing dulls per round except by Tone. Instead of clipping, the loop turns its own feedback down when it passes -3 dBFS: at 100 % it sustains without distorting.

**Mix** uses a law halfway between equal gain and equal power, because the shifted copy is only partly related to the original.

**Picture.** Two views, since two different things are heard. Below 3 Hz the plugin draws its momentary frequency response, worked out from the impulse response of the real filters and the carrier's position. Above, it finds the clearest partials of the input and follows each through the rounds of the loop until they fall below 6 %. The spectrum below it is the real output.

**Macros.** The brief asked for Shift, Fine, Feedback, Delay, Direction, LFO, Tone, Mix. Shift has a curve that gives 0 to 3 Hz a good part of its travel, so Fine became Width. LFO became Motion.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| Unwanted sideband, five pitches from 60 Hz to 12 kHz | -70 dB | -96 dB or lower |
| Original leaking through at Mix 100 % | -70 dB | -156 dB or lower |
| Flatness at 0 Hz shift, 30 Hz to 18 kHz | 0.05 dB | 0.000 dB |
| 21.5 kHz shifted up by 5 kHz: what folds back | -60 dB | -95 dB |
| Ring: difference between the sidebands; loudness | 0.1; 0.2 dB | 0.00; 0.00 dB |
| Echoes 1 to 4: steps of 50 Hz, 6.02 dB apart | 0.3 dB | 0.00 dB |
| Drawn comb against the measured one, 40 Hz to 6 kHz | 1 dB | 0.17 dB |
| Peak at 100 % feedback on loud music | bounded | +0.9 dBFS at worst |
| Random jumps of every knob on a 220 Hz sine, above 6 kHz | -38 dB | -43 dB |
| Residual at Mix 0 | -120 dBFS | -151 dBFS |
| Load (test build, processor time) | 5 % | 2.2 % |

## Limits

- The two 90-degree copies are matched to each other, not to the original, so at 0 Hz shift and 50 % Mix the sound is coloured like a phaser standing still. That is where the swirl comes from.
- Low bypass fades between a split and an unsplit signal; its first few Hz of travel sound like a switch. A 50 Hz tone under a 200 Hz split still leaves a shifted copy at -48 dB.
- At 100 % feedback the loop does not die away until you turn it down.
- With Width up and a slow shift, the sides differ in phase: in mono that becomes slow tremolo.
- Changing Delay bends the pitch of what is in the loop, like tape.
- The partial view takes at most eight partials and does not show Tone or level per round exactly.

## Borrowed code

None.
