# Orchard

A tempo delay whose rhythm you draw. Live's Delay has no tap pattern and no ducking, Echo has both spread over tabs. Here one picture holds the pattern, the repeats, their tone and the sound passing through them.

## Method

    in -> (reverser) -> + -> low cut -> tone -> character -> 10 s stereo line -> 8 taps -> diffuser -> make-up -> duck -> mix
                        ^------------- feedback <- diffuser <- end of pattern --------+

- **Pattern.** Steps of one note length, each with a level (the knob to the power 1.5). The loop is the whole pattern, so feedback repeats the rhythm.
- **Ping-pong.** The input enters on the left; every odd step and every odd-length loop swaps the sides, by the amount on the knob.
- **Character.** One filter, a saturator, another filter. Tape: head bump, tanh, 8.2 kHz. Analog: 4.6 kHz twice around a biased tanh, as the filters around a bucket-brigade chip are. Digital: 10 bits at 24 kHz between 9.5 kHz filters, rounding towards zero so repeats die instead of sticking at the last bit. Radio: 420 Hz to 3.4 kHz around a hard-driven biased tanh. Saturators use `Adaa1` (Parker et al., DAFx-16) in a 2x oversampler, and their delay is taken off the read position.
- **No runaway.** Every pass has gain 1 or less for quiet sound; the tape bump is paid for by turning the pass down 0.7 dB. Without that, 90 % feedback sang at 95 Hz for ever. Make-up for the saturation sits outside the loop.
- **Diffusion.** Allpass chains (25 ms at the taps, 58 ms in the loop) read that much earlier, so the echo's centre stays on the beat. The loop's chain is left out when the loop is shorter than about 90 ms.
- **Wobble.** 0.6 Hz sine, 5.7 Hz flutter and a random drift, shared by all taps and added again on every pass.
- **Time changes** crossfade two sets of heads over 30 ms, or glide with Tape slide.
- **Reverse** reads the last step backwards in front of the loop, locked to the beat while the song runs.
- **Duck** compares source and echoes, as in Clearing, in one band.
- **Macros.** As in the brief, except that Filter is a two-way Tone. The tap levels are edited in the picture and stay automatable.
- **Picture.** The input runs along the ground at the speed of time. Trees stand at the echo times; height is level, lean is side, the crown's upper and lower half are as deep as the band left after that many passes, rings are diffusion. The black fill is the input that is at that tree now, times its level and the duck gain.

## Measured

At 48 kHz unless noted.

| What | Target | Got |
|---|---|---|
| Echo time, Clean, at 44.1, 48 and 96 kHz, first and second echo | exact | 0 samples |
| Same for the other characters (peak of a filtered impulse) | 0.3 ms per pass | 0.06 to 0.19 ms late |
| Tap level at 40 %, repeat at 50 % feedback | 0.253, 0.5 | 0.253, 0.498 |
| Response drawn against response measured, one pass | 1.5 dB | 0.85 dB |
| Mix 0 | exact | exact |
| 110 % feedback for 20 s, all characters, Drive 12 dB | under 6 dBFS | peaks at -8.0 dBFS |
| 90 % feedback, all characters, Drive 24 dB, after 19 s | below -80 dBFS | below |
| Level over 24 dB of Drive: Tape, Analog, Radio | 4.5 dB | -2.6, -0.5, +1.1 dB |
| Alias of a 5 kHz sine at Drive 24 dB: Tape, Analog, Radio | -50 dB | -56, -78, -60 dB |
| Reverse: correlation with the mirrored input | 0.99 | 0.999 |
| Full diffusion: centre and width of a 250 ms echo | 8 ms, over 5 ms | 250.1 ms, 19.7 ms |
| Largest step when any control changes | 3 times steady | 2.2 times (Steps) |
| 12 dB duck while a tone plays, and in the gap | -12, 0 dB | -12.0, -0.1 dB |
| Load, CPU time | 15 % | 1.0 to 3.6 % |

## Limits

- Digital aliases on purpose; there is no figure for it.
- Patterns longer than 10 s (8 half notes below 96 bpm) lose their last steps.
- Clean bends above 0.7 of full scale so that feedback stays bounded.
- With long feedback at a level well above the source, Duck eases off: it stops when the source is 15 dB below the echoes.
- With Reverse on, diffusion starts up to 25 ms late, because the first echo has no time to spare.
- Judged by measurement only. Nobody has listened to it yet.

## Borrowed code

None.
