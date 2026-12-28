# Vowel

A choir and a solo singer made from a throat. Live has no vocal instrument; sampled choirs hold one vowel and answer pressure with volume. Here the finger opens the mouth, firms the vocal folds and moves the tongue, so a held chord can go from a hum to a full ah and a lead can talk.

## Method

- **Folds.** One cycle of airflow slope after Liljencrants and Fant (STL-QPSR 1985), with the single shape number Rd of Fant (1995), in eight steps from 2.7 (breathy) to 0.38 (pressed). Each is a band-limited wavetable starting at the moment of closure, so Tension morphs between them without phase cancellation. Breath is noise that is loudest while the folds are open.
- **Throat.** Kelly and Lochbaum's scattering tube (1962), 28 pieces, with wall loss, loss at the folds and a low-pass reflection at the lips that depends on lip opening. The tube runs at its own rate (28 pieces x 35,000 cm/s / length, 47 to 90 kHz) and is read out by cubic interpolation. A longer throat is only a slower clock, so length is continuous and every host rate sounds the same.
- **Vowels.** Tongue and Mouth address a 5 x 5 table. Each entry holds three cosine terms of the logarithm of the tube's width, the terms that move the first three resonances almost independently (Schroeder, JASA 1967). They were solved by least squares on this very tube so that the resonances land on Peterson and Barney's averages (JASA 1952).
- **Ring** narrows the tube just above the folds (Sundberg, JASA 1974). **Nose** adds a branch of 15 pieces at the soft palate; past two thirds the lips close.
- **Consonants** close the tube at the place where tongue or lips do, with the nose open for M and N, a hiss for D, B and S, and breath for H.
- **Player.** Notes slide up from slightly below, vibrato grows in after a delay, pitch and strength wander. On high notes the mouth opens so that the first resonance stays above the note, and past that the throat shortens, as singers do (Sundberg 1977). Loudness is evened out by predicting the first six harmonics.
- **Pressure and level.** Opening the mouth and firming the folds reaches resonances and treble that were not there before, up to 15 dB of them. The power of the note with and without the finger is predicted from 24 harmonics through the same tube formula the picture uses, and the voice holds back by that ratio to the power -0.38. Nothing changes where no finger presses or slides.
- **Ceiling** (`guard.rs`, the same file in Partials, Vowel, Reed and Hearth). After Level, a peak follower without look-ahead or latency holds the output at or below -0.5 dBFS. It rises at once, waits 15 ms, lets go over 200 ms, and does nothing below -4.4 dBFS. It is the last resort for the hardest chords, not the sound: how far each case would go without it is in the table.
- **Voices.** Eight notes of up to four singers with their own throat length, tuning, timing and vibrato. Stolen voices fade over 3 ms.
- **Touch.** Sing out (mouth, tension, treble, some level and vibrato), Vibrato, Breath, Swell (Press depth sets how low a note starts). Slide moves the tongue, the throat length, the nose or vibrato.

The macros differ from the brief: Singers and Room replaced Nasal and Consonant, because a choir in a room is what most people want first. Tongue and Mouth are Vowel X and Y under names that say what moves.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, 45 to 84, 44.1 to 192 kHz | 1 cent | below 0.5 cent (resolution of the test) |
| First two resonances at six vowels | 5 % | within 1.9 % |
| Drawn curve against the sound, 40 harmonics to 4.4 kHz | 1.5 dB | 0.21 dB |
| Level spread over 6 keys and 4 vowels | 13 dB | 8.8 dB |
| Full pressure on one of two notes | only that one | +1.6 dB, its upper harmonics +7.0 dB, the other note 0.00 dB |
| Four keys struck at full velocity, then pressed to the bottom, without the ceiling | +6 dBFS | default +2.7, Sing out at 100 % +5.3 dBFS; the loudest preset +6.2 |
| Loudest sample at Level +6 dB, pressed | 0 dBFS | -0.54 dBFS |
| Sharpest corner while pressing, against the note held hard | 1.15 | 0.97 |
| Per-note bend of 3.5 semitones | 1 cent | below 0.5 cent |
| Swell, no pressure to full, Press depth 50, 80, 100 % | 24 dB at 100 % | 6, 13, 30 dB |
| Voice stealing, corner against the chord | 1.5 | 0.81 |
| Load, default patch in four-note chords, test build | 15 % | 5.2 % |
| Load, eight notes of four singers with the room, test build | 100 % | 16 % |
| The same, pressed, optimised build | 15 % | 9.6 % |
| Worst block of 64 samples | 100 % | 6 % |

## Limits

- Nobody has listened to it yet: all judgements come from spectra and levels.
- Eight notes of four singers is a heavy patch, see the table; two singers sound nearly as wide in a dense chord.
- The tube is one-dimensional. Above 5 kHz a real mouth has cross resonances that are missing.
- Consonants are gestures, not speech: D, B and S are recognisable rather than crisp, and there are no words.
- Hard chords with Sing out reach the ceiling, which takes up to 7 dB off the loudest presets. They may sound squeezed; Level is there for that.
- Resonance bandwidths are fixed. A real mouth damps the first resonance while the folds are open.

## Borrowed code

None. `guard.rs` is shared by copy with Partials, Reed and Hearth.
