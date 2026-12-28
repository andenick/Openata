# Keel

Gain, width, balance, rotation, polarity and mono bass in one place, with a picture of the stereo field. For the first or last slot of a track.

## Method

The signal is split into middle and sides. Two one-pole high-passes in a row on the sides centre everything below Mono below; at 20 Hz they are out of the path. Width scales the sides, Rotate turns left and right as a plane, then Gain and Balance follow. Balance only turns one side down. Listen comes last.

The correlation meter averages over 150 ms.

## Measured (tests/keel.rs)

| What | Limit in the test |
|---|---|
| Default settings, music | differs from the input by less than 1e-6 |
| Gain at +12 dB | within 0.01 dB |
| Mono below 200 Hz, 40 Hz out of phase | at least 24 dB down at the sides |
| Same, 2 kHz out of phase | loses at most 0.5 dB |
| Width 0 % | left equals right within 1e-6 |

Latency 0.

## Limits

- The slope below Mono below is gentle (12 dB per octave), so the edge is not a hard line.
- Width above 100 % can push peaks up; Keel has no limiter.
- Not compared with other utility plugins, and not judged by ear.
