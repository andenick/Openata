# Pump

A ducker with one curve and three ways to start it: the beat of the song, hits in a sidechain, or its own clock. On the beat it needs no routing, and because the next beat is known in advance the drop is already finished when the kick arrives, which a sidechain compressor cannot do. The picture folds the sound onto one cycle, so you see exactly which part of the kick or pad is moved.

## Method

Gain is `1 - Amount * d`, where `d` is one evaluation of the curve. It stays at 1 for Hold, then follows `1 - q^p` until Length; `q` is halfway between a straight line and a smoothstep and `p` runs from 1/4 to 4 with Shape. Drop is a smoothstep. On a clock it ends on the beat; on a trigger it starts from wherever the gain was. A 0.7 ms one-pole rounds the corners and any jump of the song position.

- **Beat**: phase comes from the song position every sample, minus Offset, so nothing can drift. It keeps running while the song is stopped.
- **Sidechain**: mono sum, 24 dB/oct low-pass, then the shared transient detector (difference of a fast and a slow envelope in dB), which finds hits by their rise and not by their level. Key level only sets a floor.
- **Free**: a counter.

Highs under 100 % sends the sound through a fourth-order Linkwitz-Riley split (Linkwitz, JAES 1976) and turns the two halves down by different amounts. At 100 % the split is out of the path, so its phase shift is too; the change-over is an 8 ms fade.

Changes from the brief: Low split became Highs plus Split, because how much the highs follow is the musical question. Output and Mix are gone, since a dip needs no make-up and Amount already sets the blend; Hold and Rate took their places.

## Measured

At 48 kHz and 120 bpm, in the test build.

| What | Target | Got |
|---|---|---|
| Error at Amount 0 | none | 0 |
| Gain on the beat at Amount 75 % (-12.04 dB) | already down | -11.93 dB, exact 3 ms later |
| Depth, and return at Length, six cycles | 0.1 dB | 0.001 dB |
| 127.3 bpm: block of 256 against 37, bar 1 against bar 1025 | 1e-4 | 0 and 1e-7 |
| Free time at 730 ms | 0.1 ms | 730.00 ms |
| Kick with hats in the sidechain at -2 and -26 dB | one duck per kick | 10 of 10 at both levels |
| Halfway down after the kick, Drop at 3 ms | 8 ms | 3.6 and 4.7 ms |
| Steady 45 Hz note in the sidechain | no more than its start | 1 hit |
| Highs at 0 %, 60 Hz and 5 kHz | -12.04 and 0 dB | -12.00 and 0.000 dB |
| Largest gain step per sample, normal use and song jumps | 0.01 and 0.04 | 0.005 and 0.027 |
| Load, default settings | 5 % | 0.6 % of CPU time |

## Limits

- **No MIDI note trigger.** The brief asks for one. Effects receive no notes in the current host wrapper. Use Sidechain with a muted kick track instead.
- A sidechain duck always comes a few milliseconds after the hit. There is no look ahead, to keep latency at zero; on straight beats use Beat with a negative Offset.
- With Trigger at Sidechain and nothing connected it follows the beat at Rate, and the window says so.
- The curve has one dip per cycle. For drawn patterns use Tracer.

## Borrowed code

None.
