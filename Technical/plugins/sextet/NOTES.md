# Sextet

Six-operator FM that is played, not programmed. Live's Operator has four operators and shows all of its machinery; Sextet starts from twelve complete voices and gives them eight knobs that say what you will hear. The machinery is in the picture for those who want it: drag an operator's circle for more or less of it, or override its ratio.

## Method

Phase modulation with six sine operators per voice (Chowning 1973; research notes 04_dsp section 22). A voice is a table of ratios, modulation indices, envelopes, velocity and keyboard scaling and routing (`recipes.rs`). All twelve tables are our own. No patch data or code from any instrument was used.

- **Brightness** scales every index. **Harmonics** leans the voice towards its own higher or lower ratios: modulators above the voice's average ratio gain up to 2.1 octaves of index, those below lose up to 0.7, and all rise a little, so that a voice with a single ratio gets glassier too. Carriers trade level among themselves at equal power. **Clang** stretches modulator ratios away from whole numbers while the carriers stay put, so there is always a pitch. **Fade** stretches modulator envelopes, **Length** the carriers'.
- **Aliasing.** The core runs at 4 times the sample rate (2 times above 60 kHz, 1 times above 120 kHz) and is brought down once for all voices by polyphase halfband filters (`down.rs`). The bandwidth of each stack is estimated after Carson; when it would fold back below 18 kHz, all indices of that voice are reduced. Most notes need far less: a voice whose band stays below 1.3 times the host's rate is computed at half the core's rate, on a bus of its own that is lined up with the other to a hundredth of a sample. When it needs more, it moves over and stays there until its next note.
- **Feedback** averages the operator's last two outputs. The loop is 23 to 26 us long, about one sample of the hardware that made this sound known, which lets several samples be computed at once. Near one radian so long a loop rings by itself near 20 kHz; an operator with that much feedback uses a loop of 13 us, and above 1.2 radians one of 8 us.
- Operators at whole-number ratios modulate each other into a constant offset, which sways as they beat. A high-pass at 16 Hz behind the voices takes it away.
- **Tune** moves all notes, also held ones, by up to two octaves.
- Nothing is computed while nothing sounds: filters and chorus stop once they have rung out.
- Each operator is computed for a whole chunk at a time with a branch-free polynomial sine, so release builds use vector instructions.
- Changing Voice under a held note fades that note out for 4 ms, swaps the table and fades it in again.
- Pressure acts per voice. On Brightness it raises the indices and also holds a decaying note up, so that keys can be sustained by leaning on them. The mod wheel adds vibrato.
- The wave in the picture is computed with the same level and ratio functions as the sound, with envelopes at their peak.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of all voices at three keys, carriers only | 1 cent | 0.00 cents |
| First and second side band against Bessel functions | 0.05, 0.1 dB | 0.000, 0.000 dB |
| Loudest alias below 16 kHz, 8 harmonic voices, C#5 to D#7, default settings, full velocity: after 0.25 s, more than 20 Hz from any harmonic; the five sustaining voices once settled | -90; -120 dB | -109; -146 dB |
| The same with Brightness and Feedback at 100 % and Harmonics at +50 % | -65; -100 dB | -73 (the skirt of a level that still rises); -120 dB |
| Harmonics at -100, 0, +100 %: centre of the spectrum, all voices | rises each time, by at least 5 and 8 % | rises by 8 to 96 % from left to middle and by 10 to 130 % from middle to right |
| Level change by Harmonics, all voices | within 3 dB | within 2.6 dB |
| Constant offset of a pressed chord, all voices | 24 dB under the sound | 50 dB |
| Voice at half the rate against the full rate, all voices | -30 dB | -44 to -78 dB |
| Tune by a movement on a held note, an octave | 0.5 ct, no step | 0.00 ct; largest step 1.00 times the sound's own |
| Swell preset without and with full pressure | above -45 dB RMS; 10 to 20 dB louder | -41.2, -25.5 dB |
| Velocity 0.2 to 1.0, tine keys, C2 | louder and brighter | +9 dB, spectral centre from harmonic 1.1 to 1.8 |
| Full pressure on one of two notes | other note unchanged | other note 0.00 dB, own upper harmonics rise by more than 12 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.5 times | 0.84 times |
| Per-note bend of 7 semitones | 1 cent | below 0.01 cents |
| Largest step when stealing 12 voices, when switching Voice | 1.8 times | 0.60, 0.69 times |
| Load at 48 kHz with all twelve voices, average of all presets, release build | 3 % of a core; worst block of 64 samples 8 % | misses the mean: 4.2 %; 6.9 % (heaviest preset, Modem in a blender: 9.8 %; 12.9 %); 0.2 % in silence |

## Limits

- No import of patches from hardware (SysEx): the plugin core cannot open files.
- Envelopes have one decay and one slow fade, not free breakpoints, and are not editable per operator.
- Changing side bands shift the phase of the fundamental; with modulation the measured pitch moves by up to 2 cents while a note decays. That is a property of the method.
- The down-sampling filters delay the sound by about 5 samples (0.1 ms). It is not reported to the host.
- Voices were tuned from measurements and theory. Nobody has compared them by ear with other instruments.

## Borrowed code

None.
