# Sextet

Six-operator FM that is played, not programmed. Live's Operator has four operators and shows all of its machinery; Sextet starts from twelve complete voices and gives them eight knobs that say what you will hear. The machinery is in the picture for those who want it: drag an operator's circle for more or less of it, or override its ratio.

## Method

Phase modulation with six sine operators per voice (Chowning 1973; research notes 04_dsp section 22). A voice is a table of ratios, modulation indices, envelopes, velocity and keyboard scaling and routing (`recipes.rs`). All twelve tables are our own. No patch data or code from any instrument was used.

- **Brightness** scales every index. **Harmonics** weights modulators by their ratio. **Clang** stretches modulator ratios away from whole numbers while the carriers stay put, so there is always a pitch. **Fade** stretches modulator envelopes, **Length** the carriers'.
- **Aliasing.** The core runs at 4 times the sample rate (2 times above 60 kHz, 1 times above 120 kHz) and is brought down once for all voices by polyphase halfband filters. The bandwidth of each stack is estimated after Carson; when it would fold back below 18 kHz, all indices of that voice are reduced.
- Feedback averages the operator's last two outputs, which prevents hunting.
- Each operator is computed for a whole chunk at a time with a branch-free polynomial sine, so release builds use vector instructions.
- Changing Voice under a held note fades that note out for 4 ms, swaps the table and fades it in again.
- Pressure acts per voice. On Brightness it raises the indices and also holds a decaying note up, so that keys can be sustained by leaning on them. The mod wheel adds vibrato.
- The wave in the picture is computed with the same level and ratio functions as the sound, with envelopes at their peak.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of all voices at three keys, carriers only | 1 cent | 0.00 cents |
| First and second side band against Bessel functions | 0.05, 0.1 dB | 0.000, 0.000 dB |
| Loudest alias below 16 kHz, 8 harmonic voices, C#5 to D#7, default settings, full velocity | -80 dB | -88 dB |
| The same with Brightness and Feedback at 100 % | -60 dB | -76 dB |
| Velocity 0.2 to 1.0, tine keys, C2 | louder and brighter | +9 dB, spectral centre from harmonic 1.1 to 1.8 |
| Full pressure on one of two notes | other note unchanged | other note 0.00 dB, own upper harmonics rise by more than 12 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.5 times | 0.84 times |
| Per-note bend of 7 semitones | 1 cent | below 0.01 cents |
| Largest step when stealing 12 voices, when switching Voice | 1.8 times | 0.60, 0.69 times |
| Load at 48 kHz, test build | 15 % | 7.5 % |
| Worst block of 64 samples | 100 % | 7 % |

## Limits

- No import of patches from hardware (SysEx): the plugin core cannot open files.
- Envelopes have one decay and one slow fade, not free breakpoints, and are not editable per operator.
- Changing side bands shift the phase of the fundamental; with modulation the measured pitch moves by up to 2 cents while a note decays. That is a property of the method.
- The down-sampling filters delay the sound by about 5 samples (0.1 ms). It is not reported to the host.
- Voices were tuned from measurements and theory. Nobody has compared them by ear with other instruments.

## Borrowed code

None.
