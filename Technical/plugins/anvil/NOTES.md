# Anvil

Strikes, scrapes or bows an object that glides without steps from a string over a wooden bar, a drum skin and a metal plate to a bell. Live's Collision has separate models with their own controls; here one Shape knob moves between them while the note stays in tune, and pressure on a held pad turns the struck note into a bowed one.

## Method

Signal flow: mallet, noise and bow excite a tuned string and a bank of 32 modes per voice (8 voices), then a resonating box, a plate reverb and a soft limiter.

- **Modes.** Damped complex rotations, r = exp(-6.91 / (T60 sr)) (`Inputs/research/04_dsp.md` section 21). Ratios: stiff string f_k = k f0 sqrt(1 + B k²) with B = 0.00006; free bar undercut to 1 : 4 : 9.2 and then the Euler-Bernoulli series; zeros of the Bessel functions for the skin; a simply supported plate with sides 1 : 1.3; a minor-third bell. Shape interpolates the logarithms of the ratios. Mode 0 always is the played note; the bell's hum note sits an octave below it as a higher-numbered mode.
- **Mallet.** A squared-sine force pulse of 7 ms to 0.1 ms. Velocity shortens it, as a compressing felt does, so loud notes are also bright. Higher keys have smaller mallets.
- **String.** The shared Karplus-Strong loop, excited through a comb for the strike position. It is heard and also drives the modes, one way only, so the pair cannot run away.
- **Bow.** A friction force that grows with slip and lets go beyond a limit. The force is bounded and the modes are passive, so the loop is stable whatever the settings. Two choices keep it in tune. The bow listens mostly to the lowest mode (with all modes counted a bell was up to 14 cents off), and its grip is limited in proportion to the pitch, because a stronger one makes a relaxation oscillator that sags (40 cents at C2 in an early version). It also slips off a body that already swings much faster than the bow; without that, extreme settings reached +25 dBFS before the limiter.
- **Output** is the velocity of the modes. Displacement had a steady offset under the bow.

Eight macros: Scrape, Bow and String replace the brief's Exciter, Coupling and Body, because three levels that can be mixed say more than one selector.

## Measured

48 kHz, optimised test build on a shared machine.

| What | Target | Got |
|---|---|---|
| Tuning, C1 to C6, six shapes, struck | 3 cents | under 0.01 cents |
| The same, bowed | 3 cents | 1.03 cents |
| String alone, C1 to C6 | 3 cents | 0.24 cents |
| Decay 500 / 2000 / 8000 ms at C2 | 5 % | 500 / 2008 / 8103 ms |
| Release 600 ms | 5 % | 600 ms |
| Velocity 0.2 to 1: level, and highs relative to the whole | +10 dB, +6 dB | +17.5 dB, +8.0 dB |
| Pressure on one of two notes: that note, the other | +20 dB, 0.5 dB | +33.8 dB, 0.03 dB |
| Bowed level after 2 s and 8 s | 1.5 dB apart | under 0.1 dB |
| Bowed note within 6 dB of full level | 700 ms | 250 to 400 ms at Bow 50 % |
| Per-note bend of a fifth | 3 cents | 0.13 cents |
| Loudest of 75 extreme corners, before the limiter | +18 dBFS | +13.9 dBFS (a full strike on a bare string at C-1) |
| Load, 8 voices | 15 % | 3 %, worst 64-sample block 3 % |

## Limits

- The bow is memoryless and has one contact point. It speaks slowly on low notes and has no scratch or harmonics at the wrong pressure. Rosin is the better bowed string.
- Modes of all shapes are weighted by strike position as if they were those of a string. For a skin or a bell this is a likeness, not geometry.
- Decay is exact at C2 (key 48). It is scaled with pitch to the power -0.35 elsewhere.
- The string's highest partials are those of an ideal string. Stiffness is in the modes only.
- The output limiter rounds peaks above -3 dBFS without oversampling. It is reached only with loud, thick chords.
- Tuned by measurement, not by ear. No comparison with recordings was made.

## Borrowed code

None.
