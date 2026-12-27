# Latch

A gate and expander. Its picture reads from top to bottom as cause, decision and effect: the key level against its two thresholds, a strip that is inked while the gate is open, and the wave before and after. Over an ordinary gate it adds an expander ratio, steep key filters, and a measurement of where the bleed and the hits are. That lets a person or an agent place the threshold by number.

## Method

The key is the input or the sidechain, through 24 dB/oct Butterworth low and high cuts, stereo linked by the louder side. Its level is the highest peak of the last 6 to 12 ms, so steady low notes do not flicker.

The gate opens at Threshold and may close at Threshold minus Hysteresis, once Hold has run out. Opening follows a smoothstep in amplitude that lasts exactly Attack, whatever the starting gain. Closing is a straight line in dB that reaches Range after exactly Release. Below 100:1 the closed gate follows an expander curve, `(ratio - 1)` dB down for every dB under the threshold, limited by Range.

The meters `quiet_level` and `loud_level` are running 15th and 90th percentiles of the key level.

Threshold at its lowest position is off, so a fresh instance changes nothing but the 1 ms of look ahead.

## Measured

At 48 kHz, in the test build.

| What | Target | Got |
|---|---|---|
| Error at default settings, look ahead 0, 1 and 10 ms | none | 0 |
| Opens at -30 dB, closes 6 dB lower | 0.1 and 0.2 dB | -30.00 and -36.03 dB |
| Attack at 5 ms | 0.2 ms | 4.96 ms |
| Release at 200 ms, Range at 30 dB | 2 ms, 0.01 dB | 199.6 ms, 30.00 dB |
| Hold at 100 ms | 100 to 112 ms | 110.3 ms (the detector's look back adds up to 12 ms) |
| Note wobbling 3 dB around the threshold for 3 s | one opening | 1 with 4 dB hysteresis, 15 without |
| First 3 ms of a hit, 2 ms attack | under 0.1 dB lost | 0.00 dB with 2 ms look ahead, 2.5 dB without |
| 7 kHz into a key cut at 150 Hz | shut | -60.0 dB, while 60 Hz passes at 0.00 dB |
| Expander at 2:1, three levels | 0.1 dB | under 0.01 dB |
| quiet_level and loud_level, true -45 and -8 dB | 3 and 4 dB | -45.1 and -9.6 dB |
| Roughness while a control jumps, against a still tone | 8 times | 2.4 times |
| Load, default settings | 5 % | 0.2 % of CPU time |

## Limits

- Hold cannot be shorter than the 6 to 12 ms look back.
- Attack at 0.05 ms on a bass note is audible as a click. That is what the setting means.
- With Listens to at Sidechain and nothing connected, the input is the key and the window says so. A connected but silent sidechain keeps the gate shut.
- No MIDI trigger: effects receive no notes in the current host wrapper.
- No frequency-dependent gating: cymbal ring under an open snare gate stays.

## Borrowed code

None.
