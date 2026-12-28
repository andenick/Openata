# Tine

An electric piano from hammer to speaker. Live's Electric covers the same ground with many small controls; here the picture is the instrument. The pickup is dragged against the tine, both in millimetres, and the wave of a soft and a hard key is drawn beside it. On pads, pressure moves the pickup closer, so a held chord can be pushed into a growl.

## Method

16 voices at twice the host rate.

- **Hammer.** A squared-sine force pulse, 5.5 ms to 0.3 ms, shorter for higher keys, harder tips and harder playing.
- **Tine or reed.** Four damped rotations: the note, the tone bar tuned to it (which gives the two-stage decay), and two overtones at the clamped-bar ratios 6.267 and 17.55 (Euler-Bernoulli). For the reed, 5.4 and 14.2, a guess at the effect of the solder weight.
- **Tine pickup.** Flux from a point pole seen from height y at distance w, (1 + (y/w)²)^-1.5; the voltage is its time derivative, computed exactly from position and speed. Centred, it doubles the frequency; off centre the fundamental returns. That is where the growl comes from: there is no waveshaper standing in for it.
- **Reed pickup.** Capacitance of a plate that the reed swings past, 1 / sqrt(u² + 0.04), so each cycle has one steep side.
- **Preamp and speaker.** Tanh with first-order antiderivative antialiasing at twice the rate, scaled so that the level stays put; then a tilt, a cabinet of four filters, chorus and a small plate.
- **Touch.** Growl shrinks the pickup distance and feeds back lost energy. Hold and Swell drive the tine towards a chosen swing by scaling its state, which adds no phase error, so the pitch stays exact. Under Swell the hammer keeps a share of its force: Press depth decides how much, 22 % at a depth of 80 %, 3 % at 100 %.
- **Wear.** Every key has its own pickup distance and offset, overtone strength, ring time and level, drawn once from its key number, so that a key keeps its voice for ever. Wear scales the differences; at 0 all keys follow one curve. The pitch is never touched. How large they are on a real instrument was not measured; the default of 35 % was set by the spread in the table.

Swing in mm, tip hardness and pickup widths are plausible values set by measurement of the result, not taken from an instrument.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, C1 to C6, both types | 3 cents | 0.18 cents |
| Fall in the time shown by Decay (tine, C2) | 60 dB | 58.6 dB |
| Harmonics 3 to 12 against the first, velocity 0.2 and 1, tine | 15 dB apart | -26 and +1 dB |
| The same, reed | 15 dB apart | -36 and -7 dB |
| Second harmonic, pickup centred and at 1.2 mm | above 20, below 0 dB | +119 and -18 dB |
| Alias floor, 0.4 mm, 30 dB of drive, keys 60 to 91 | -60 dB | -94 dB or better |
| Growl on one of two notes: its 4th harmonic, the other note | +6 dB, 0.5 dB | +46 dB, 0.12 dB |
| Hold: level after 2 s and 9 s | 0.5 dB apart | under 0.1 dB |
| Per-note bend | 3 cents | 0.27 cents |
| Swell, depth 50, 80 and 100 %: unpressed note against a full strike | about -11 dB at 80 % | -4, -11, -28 dB |
| The two Swell presets on a keyboard without pressure, peak of one note | above -30 dBFS | -28 and -22 dBFS |
| Second harmonic of a key against the middle of its neighbours, Wear 0, 35, 100 % | none, 0.5 to 3 dB, below 9 dB | 0.01, 1.5, 7.0 dB |
| Offset left by four reeds under full pressure | -26 dB | -29 dB |
| Load, chords; and 16 voices held and pressed (optimised build, shared machine) | 15 % | 3 %; 4.0 %, worst 64-sample block 5.8 % |
| Latency | | 4 samples |

## Limits

- The tine does not feel the pickup or the hammer after the strike. Repeated strikes add up regardless of the phase of the swing.
- No sympathetic ringing between keys. The differences between keys are drawn at random, not taken from an instrument.
- All keys share one tremolo, but its depth can differ per note under pressure. It sits before the preamp, so a heavily driven sound pulses in tone more than in level.
- Tuned by measurement, not by ear against recordings.

## Borrowed code

None.
