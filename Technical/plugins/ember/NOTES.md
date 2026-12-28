# Ember

A saturator with six characters whose loudness is measured before and after and held equal, so turning Drive changes colour and not level. Live's Saturator and Roar leave level matching to the user, which is why "more drive" nearly always sounds better than it is.

## Method

Input, optional clean bands taken out, tilt (Focus), drive, character at 8x oversampling, opposite tilt, DC block, Tone tilt, dynamics, level match. The clean part is never filtered: the plugin adds `coloured band - plain band` to the delayed input, so Mix 0 is exact and the reach filters cannot comb.

Characters, all with first-order antiderivative antialiasing (Parker, Zavalishin and Le Bivic, DAFx-16) inside the oversampler:

- **Smooth**: `x / sqrt(1 + x^2)`.
- **Tube**: tanh on top, `x / (1 + |x|)` below. The curvature jumps at rest, so the octave grows with level. A follower (4 ms up, 110 ms down) shifts the bias after loud passages, as grid conduction does.
- **Iron**: a leaky integral of the wave (the flux) closes the path as it grows, so lows distort first; a mild round clip follows.
- **Diode**: asinh between a 720 Hz shelf of -12 dB and its exact inverse, so the bass is driven less than the middle.
- **Fuzz**: two hot stages with treble loss between them, unequal rails, and a bias that sags under load.
- **Fold**: `sin(x)`. Drive is geared down to 0.62 of the dial.

These are original curves chosen for behaviour, not models of named units. Biased curves subtract their resting value, so silence stays silent.

**Level match.** Follow compares K-weighted energy (BS.1770 filters) of the band before and after with a one-second window. Both sides use the same window, so the ratio is right from the first note. A new character starts from a table of expected gains and then follows. Fixed uses only that table (decaying noise at -22 dBFS RMS). It is written down in `src/makeup.rs`; a test compares it with the curves as they are.

**Dynamics** compares fast envelopes (two 8 ms stages) before and after, relative to their slow averages, and multiplies by that ratio to the power of the knob. At +100 % the original envelope returns, at -100 % the flattening is doubled.

## Measured

At 48 kHz, on the test suite's one-bar music at -6 dBFS peak unless stated.

| What | Target | Got |
|---|---|---|
| Integrated loudness change, Drive 0 to 36 dB, every character (Follow) | 1 LU | worst +0.6 LU |
| The same at 6 to 30 dB with Fixed | none set | up to +3.5 LU (Iron), +2.3 or less for the others |
| Loudest alias, 5003 Hz at -6 dBFS, 20 dB drive | -75 dB | -92 (Fuzz) to -145 dB (Iron) |
| The same at 36 dB drive | -65 dB | -76 (Fuzz), -78 (Smooth, Tube), -82 (Diode), better for the rest |
| Mix 0 against delayed input | 1e-6 | passes, latency 82 samples |
| Swing between loud and quiet moments at 24 dB drive | dry value, 15.4 dB | 6.8 dB at Dynamics 0, 15.4 at +100 %, 4.2 at -100 % |
| Third harmonic of Iron, same level | 15 dB more at 50 Hz than at 2 kHz | 19 dB more |
| Largest step while switching character | 1.6 times steady | 1.0 times |
| Load (test build) | 5 % | about 6 % |

Load is over the simple-effect target because of 8x oversampling. At 4x it was 4 % but aliases of the 5 kHz tone rose to -57 dB at full drive.

## Limits

- Follow restores long-term level, so after a loud section a much quieter one is brought to its own original loudness over about a second. Use Fixed if that movement is audible.
- Presets and curves were tuned by measurement and have not had a listening panel.
- One band only. For separate treatment of lows and highs use two instances with Clean below and Clean above.

## Borrowed code

None.
