# Partials

Additive synthesis you can hold in your hand: up to 96 sine waves per note, shaped by seven knobs instead of 96 sliders, and sixteen bars to draw your own colour. What it does better than a filter synth is change single partials: they fade at their own speeds, drift, blur into bands of noise, stretch into bells.

## Method

- **Oscillators** (`bank.rs`). Each partial is a pointer rotated by a fixed angle per sample and set anew from its phase every 32 samples, so errors cannot build up. Levels ramp linearly within each block. Eight partials are turned side by side, and those nobody hears are left out.
- **No aliasing.** Partials fade out between 17 and 19.5 kHz and are not computed above that. There is nothing to filter.
- **Spectrum.** Tilt is a straight line in dB per octave. Odd and even mutes one kind. Morph moves from that to the sixteen drawn heights. The sum is normalised, so that rich spectra are not much louder than thin ones.
- **Pressure and level.** Brightness, Formant and Stretch under a finger add power to partials that were not there before. Each voice is levelled a second time by what was added: its power against that of the same note at rest, to the power -0.4, so that 10 dB more partials are heard as 2 dB more level.
- **Ceiling** (`guard.rs`, the same file in Partials, Vowel, Reed and Hearth). After Level, a peak follower without look-ahead or latency holds the output at or below -0.5 dBFS. It rises at once, waits 15 ms, lets go over 200 ms, and does nothing below -4.4 dBFS. It is the last resort for the hardest chords, not the sound: how far each case would go without it is in the table.
- **Formant** is two bell curves at a fixed frequency, evaluated per partial. It does not move with the note.
- **Fade** makes the decay of partial k faster by k to the power 1.1 times Fade, and lowers what sustains. **Bloom** delays high partials.
- **Blur** moves pitch, level and place of every partial at random, 2 to 12 times a second, about 20 cents on average at full Blur. Phases then also start at random; with Blur at 0 they start aligned for a firm attack.
- Level replaces Count among the macros of the brief, because every instrument needs it at hand and Count changes little between 32 and 96. Drift is in the Spectrum group for the same reason; Fade took its place because it decides between plucked and held.
- The picture uses the same functions as the sound, and shows the levels published by the newest voice.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, C2 to C7 | 0.5 cents | 0.000 cents |
| Tilt line up to partial 32 | 0.1 dB | below 0.01 dB |
| Even partials with Odd and even at -100 % | -90 dB | -134 dB |
| Drawn heights with Morph at 100 % | 0.1 dB | below 0.01 dB |
| Loudest sound between the partials, 96 partials, no tilt, C#5 to D#8 | -90 dB | -119 dB |
| Decay of partials 1 and 8, Decay 4 s, Fade 50 % | 15.0 and 47.1 dB/s | 15.0 and 47.0 dB/s |
| Velocity 0.2 to 1.0, C2 | louder and brighter | +11.5 dB, spectral centre from harmonic 2.7 to 6.8 |
| Full pressure on one of two notes | other note unchanged | own twelfth partial +17.5 dB, other note 0.00 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.5 times | 0.84 times |
| Largest step when stealing, when jumping from shaped to drawn | 1.8 times | 0.65, 0.50 times |
| Peak of one note, velocity 0.8, C2 to C7 | -18 to -9 dBFS | -16.2 to -12.4 dBFS |
| Four keys struck at full velocity, then pressed to the bottom, without the ceiling | +6 dBFS | default +1.6, Brightness at 100 % +3.5, with a formant of 30 dB +10.8 dBFS |
| Loudest sample at Level +6 dB, pressed | 0 dBFS | -0.54 dBFS |
| Load at 48 kHz, test build | 15 % | 6.4 % |
| Load, ten notes pressed, optimised build | 15 % | 4.7 % (21.0 % before partials were turned eight at a time) |
| Worst block of 64 samples | 100 % | 5 % |

## Limits

- Ten notes. Partials above 96 are missing, so notes below about 150 Hz end before the top of hearing.
- Envelopes move in steps of 32 samples (0.7 ms) with straight lines between. The shortest attack is therefore about 1 ms.
- Heights are not taken from recordings. There is no resynthesis: the plugin core cannot open files.
- With Swell and Press depth at 100 % a note is silent until it is pressed. At 80 % it can be played from a keyboard without pressure.
- Many partials without tilt, blur or drift start in step and make a narrow peak. Such a chord would go about 11 dB over 0 dBFS; the ceiling holds it, but works hard enough to be heard. Turn Level down there.
- Voices were set from measurements and theory. Nobody has judged them by ear yet.

## Borrowed code

None. `hands.rs` is shared by copy with Sextet, Bend and Drawbar, `guard.rs` with Vowel, Reed and Hearth.
