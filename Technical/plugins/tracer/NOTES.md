# Tracer

One line, drawn in the picture or picked from fourteen shapes, moves volume, filter, pan and drive together. Live's Auto Pan-Tremolo has fixed waveforms and one target, and Shaper is a separate modulator that has to be mapped. Here the line, the sound going in and the sound coming out share one time axis, so you draw what you want to hear.

## Method

**Line.** Up to 32 points, joined as steps, straight lines or monotone cubics (Fritsch and Carlson, 1980, no overshoot). Every cell is a polynomial, so the average over any window has a closed form. Smooth is exactly that: a centred average over 0 to 50 % of the loop. It has no memory, so passes are identical and nothing lags. The window is never shorter than 1 ms, which keeps a hard gate from ticking. "Lines" keeps a jump of half the height or more as a clean edge; "Round" never does.

**Time.** In Beat mode the position is computed from the host's beat for every sample, not accumulated. Free runs on its own clock. The two hits modes compare a quick envelope with a lazy one. When a setting or the song position jumps, the difference in height is faded out over about 1.5 ms.

**Sound.** Optional Linkwitz-Riley split (Keep below), then saturator, filter, volume, pan. The saturator is x / sqrt(1 + x^2) with first-order antiderivative antialiasing (Parker et al., DAFx-16) at eight times the rate with linear-phase filters. Its output is matched to the running level of the input. Low-pass and high-pass are two state variable filters in series (24 dB per octave), band-pass is one plus a wide one. Pan is constant power, 0 dB in the middle and +3 dB on one side at the ends. The line is delayed with the audio so that it meets the sound in time.

**Controls.** The brief had Lane, Pattern, Rate, Depth, Smooth, Swing, Trigger, Mix. A lane selector hides three quarters of the sound, so each target got its own amount instead, and Swing and Trigger moved to the detail rows.

## Measured

At 48 kHz, from `tests/tracer.rs`.

| What | Target | Got |
|---|---|---|
| Null at Mix 0, and with all four amounts at 0 | 1e-6 | 0, 3e-8 |
| Bar 1 against bar 101, everything moving | -80 dB | -150 dB or better |
| Volume against the drawn line | 0.002 | 0.00001 |
| Hard gate edge with Smooth at 0 | about 1 ms | 0.81 ms (10 to 90 %) |
| Power while panning end to end | 0.1 dB | under 0.01 dB |
| Loudness at 7, 15 and 30 dB of drive | 3 LU | -0.4, -0.8, -0.1 LU |
| Alias floor, 5 kHz at 30 dB of drive | -80 dB | -94 dB |
| Largest step while shape, length and offset are changed every 20 ms | 3 times the steady sound | 1.2 times |
| Side hits: hits found, time to 90 % open | 8 of 8, 6 ms | 8 of 8, 3.6 ms |
| Keep below 150 Hz, gate shut: 40 Hz, 1.5 kHz | 0.5 dB, -60 dB | -0.04 dB, -80 dB |
| Load (test build) at defaults, with everything on | 5 %, 15 % | 1.5 to 2.2 %, 5 to 10 % |

## Limits

- One line for all four targets. Two different movements need two instances.
- No MIDI trigger: the wrapper gives effects no note input. A drum track into the sidechain with Run at Side hits does the same job.
- Latency is 82 samples even when Drive is off, so that turning Drive up never makes the host restart the audio.
- Smooth is centred, so a softened drop begins slightly before the beat.
- With Keep below on, the split turns the phase around its frequency, so Mix 0 is flat in level but no longer a bit-exact null.
- Heavy drive is matched to the average level: quiet tails still come up, as with any clipper.

## Borrowed code

None.
