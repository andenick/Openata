# Zither

Plucked strings with fourteen more strings behind them that nobody touches, tuned to a scale. Notes of the scale leave a halo, others stay drier, so the instrument answers to the key of the song. Pressing a pad does what a koto player's left hand does: it pushes the string down behind its bridge and raises the note. Live's Tension models one string in depth; it has no sympathetic strings and no scale.

## Method

- **String.** An extended Karplus-Strong loop (D. Jaffe and J. O. Smith, CMJ 1983) with loss filter and gain solved for the decay time at the fundamental. The fraction of a sample is read by a sixth-order Lagrange polynomial whose position moves every sample, so bends are smooth and cost no highs. Each note has two strings, one a little darker and shorter.
- **Pick.** A squared-sine pulse, 1.8 to 0.07 ms with some noise in it, shorter for a harder pick and harder playing, followed by its inverted echo from the bridge, which gives the place of the pluck.
- **Sympathetic strings.** Fourteen loops fed by the played ones, one way only, so no feedback path can build up. The feed is scaled by each string's own loss and gives way when a string swings widely.
- **Buzz.** The string meets the bridge on one side of its swing. The part of the wave above half its present height is squared, high-passed and added; it follows the size of the swing, so it lasts as long as the note. This stands in for a sitar bridge and is not a collision model.
- **Swell.** A bow with a velocity-dependent friction curve, acting on the two travelling waves at the place of the pluck. The brief asked for noise; the bow holds a pitch better.
- **Bend.** Up to four semitones, pressure to the power 1.5, so that the weight of a resting finger does little.
- Six body resonances and a plate reverb. Their frequencies are plausible values, not taken from an instrument.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, C1 to C6, at 44.1 and 96 kHz | 3 cents | under 0.01 cents |
| Decay 500 ms, 3 s, 12 s | 8 % | 508 ms, 3.02 s, 12.04 s |
| Release 800 ms | 8 % | 811 ms |
| Halo one second after a short note, mean of notes in and outside C major | 10 dB apart | 10.8 dB (-18.8 and -29.6 dB) |
| Full press at 50 %: from a whole tone; the other note | 3 cents, 1 cent | under 0.01 cents both |
| 15 % pressure | 20 cents | 11.6 cents |
| Harmonics 1 to 15 after a second of wide vibrato, against none | -4 dB | within 0.2 dB |
| Velocity 0.2 to 1: highs against lows, level | +6 dB, +10 dB | +9.1 dB, +17.6 dB |
| Buzz: share of harmonics 10 to 30 after 2 s | +6 dB | +12.2 dB |
| Alias floor with full Buzz at C5 | -50 dB | -62 dB |
| Swell, C1, C3, C5: pitch, time to speak | 5 cents, 900 ms | 2.3 cents, 700, 400 and 225 ms |
| Loudest extreme setting, before the limiter | +18 dBFS | +10.0 dBFS |
| Load, 8 courses and 14 strings | 15 % | 3.6 %, worst 64-sample block 3 % |

## Limits

- The gap between notes inside and outside the scale is limited: overtones answer too. F sharp is the third harmonic of B and makes the B string ring.
- Low bowed notes speak slowly. Swell suits lines and chords above C2.
- The bend moves the pitch only. On a real koto the tension also changes the tone slightly.
- The sympathetic strings do not drive the played ones back.
- Tuned by measurement, not by ear against recordings.

## Borrowed code

None.
