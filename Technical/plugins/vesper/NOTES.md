# Vesper

A twelve-voice polysynth in the tradition of large American instruments of the early 1980s: two oscillators per voice, a saturating 12 or 24 dB filter, and voices that are deliberately not identical. Live's own synths can detune and drift, but they do not let you see and set how twelve separate voices sit between the speakers, and they do not slide each voice from its own last note.

## Method

**Voices.** Twelve voices are used in rotation, so a repeated note lands on a different voice each time. Each voice has fixed deviations of its own (tuning of both oscillators, cutoff, envelope time, pulse width, vibrato and glide rate, level), drawn once from a seeded generator and scaled by Drift, plus a slow random wander of 0.2 to 0.35 Hz. Voices can be stacked in pairs, fours or all twelve on a note. Every second stack is detuned the other way round, so that neither speaker is always the flat one. When all voices are busy, the oldest released one is taken over without a fade: its oscillators and filter run on and its envelopes rise from where they are, so there is neither a click nor a wait.

**Oscillators.** Saw, pulse, triangle and sub-octave square come from one phase and share one band-limited step buffer (E. Brandt, "Hard Sync Without Aliasing", ICMC 2001; 32-point Kaiser-windowed kernel). Voices run at twice the host rate. The kernel stops at 26 kHz rather than at the new Nyquist, because the saturating filter behind it folds anything higher back into the audible range: with the shared kernel, which stops at 43 kHz, a 3951 Hz saw measured -64 dB of alias; with this one it measures -101 dB. Sync restarts oscillator 2 with a step and a corner at the exact time. Cross modulation is linear FM of oscillator 2 by the triangle of oscillator 1.

**Filter.** 24 dB: four trapezoidal one-pole stages in a loop, solved without delay for the linear part, with one saturator (a rational tanh, slightly off centre for even harmonics) at the summing point (methods in `Inputs/research/04_dsp.md`, section 4). A single memoryless saturator limits the loop without moving the pitch at which it sings. 12 dB: a trapezoidal state-variable filter whose damping grows with the square of the band signal. Cutoff moves every host sample through a table of tan, resonance too. The output amplifier saturates as well, together with Filter drive; both are level-matched by a fitted curve.

**Envelopes.** Attack charges towards 1.3 and turns at 1, falls are exponential, all at the full host rate.

**Touch.** Pressure opens the filter by up to 1.8 octaves at the default depth, or adds vibrato, detune, or raises the note from a whisper (Swell). Slide moves resonance, pulse width, cross modulation or vibrato. Everything acts on one note alone.

## Measured

At 48 kHz. All by `tests/vesper.rs`.

| What | Target | Got |
|---|---|---|
| Tuning of twelve voices, Drift 0 | 0.05 ct | 0.00 ct |
| Standard deviation of tuning, Drift 35 % / 100 % | 1.5 to 5 / 6 to 14 ct | 2.8 / 8.0 ct (extremes -13 and +18) |
| Slope of the 24 dB filter, 4 to 8 kHz with cutoff 500 Hz | 23 to 25 dB/oct | 24.5 |
| Slope of the 12 dB filter, same | 11 to 13 dB/oct | 12.3 |
| Self-oscillation against the cutoff, 55 Hz to 7 kHz | 3 ct | -0.5 ct at both slopes |
| Alias of a 3951 Hz saw through the whole instrument | -80 dB | -101 dB (-98 dB at 44.1 kHz) |
| Per-note bend | 0.5 ct | 0.00 ct, neighbour unmoved |
| Pressure on one of two notes, fifth harmonic | +6 dB, neighbour 0.3 dB | +19.5 dB, neighbour 0.00 dB |
| Largest sample step during a pressure sweep, against the held sound | 1.15 times | 1.00 times |
| Largest step when a voice is stolen | 1.3 times | 1.10 times |
| Level at 0, 9 and 24 dB of Filter drive | within 3 dB | -22.1, -20.9, -22.0 dB RMS |
| Latency | 16 samples | 4 samples |
| Load, two chords a second | 15 % | 3 % of a core; worst block of 64 samples 3 % |

## Limits

The filter's loop is solved for its linear part only, so at very high cutoff and full drive its saturation lags by a fraction of a sample. There are no built-in effects: chorus and space are left to other plugins. Pulse motion has a fixed rate near 0.4 Hz. Above 80 kHz the voices run at the host rate. The deviations of the voices are the same in every instance. It has been judged by measurement and by its pictures, not yet by ear on monitors.

## Borrowed code

None.
