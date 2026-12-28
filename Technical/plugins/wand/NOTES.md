# Wand

A lead with no frets. Keys, a sliding finger and a hand in the air all move the same line; pressure is the volume and Snap decides how much the scale has to say. It is the instrument the camera plays, and it works just as well under one finger on a pad.

## Method

- **Who decides the pitch.** A key, while one is held or still ringing. Otherwise the hand: Hand is the pitch, Lift the volume, both ordinary parameters that camera, recorded movement, a macro or the mouse can drive. The instrument reports a tail longer than any set, so that it is not put to sleep: a hand sends no notes that would wake it.
- **Snap.** The distance between two neighbouring notes of the scale is bent by a power curve, `(2t)^(1/(1-snap))` up to the middle and mirrored after it: a ramp at 0, steps at 100. A held key counts as a note of the scale, so accidentals stay where they are. From 80 up the border has some give, so that a trembling hand does not flicker between two notes. Quick small movements of a finger pass through, or strong Snap would swallow its vibrato.
- **Tune** shifts what sounds by up to two octaves, after Snap and vibrato. The scale stays where it is, so a hand or a movement on Tune bends like the arm of a guitar, all harmony parts with it.
- **Slides.** A new key keeps the sounding pitch as a remainder that runs out along a smooth curve in exactly the Glide time. Hand and bend go around this and are only smoothed.
- **Vibrato** waits until the pitch has stood still for an eighth of a second, as players of fretless instruments do.
- **Tone.** Five wavetable frames with aligned phases: sine, valve theremin, soft saw, bowed string, narrow pulse. Louder is further along. The throat is five parallel resonances from Peterson and Barney's vowels (JASA 1952); the mouth opens before the note passes its first resonance (J. Sundberg 1977). Its level follows the tone without it, so Voice changes colour and not loudness.
- **Harmony** moves by steps of the scale, also between notes, so parts slide in parallel and land together.
- **Scales** include Rast, with its quarter tones, and five equal steps, because this instrument can sing them. The step sizes are the usual textbook roundings.
- **Touch.** Volume, Vowel, Vibrato, Swell. Under Swell the unpressed note keeps a share of its level that Press depth decides. Slide moves vowel, tone, vibrato or air.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of keys, 45 to 84, 44.1 to 192 kHz, any Snap | 0.5 cent | below 0.5 cent (resolution of the test) |
| Bend of 3.4 semitones, Snap 0 and Snap 100 in a scale with 3 | 0.01 semitones | 3.400 and 3.000 |
| Bend, time to 90 % | 16 ms | 6 ms |
| Jump of the hand, time to 90 % | 80 ms | 50 ms, on purpose: cameras send 30 pictures a second |
| Lift from 0 to 80 %, time to a third of the level | 60 ms | 15 ms |
| Octave slide with Glide at 200 ms | 200 ms, no overshoot | 190 ms between the first and last 2 cents, none |
| Trembling hand on a border, Snap 100 | 1 change | 0 in 400 |
| Full pressure on the sounding key | brighter, not only louder | fundamental +7 dB, seventh harmonic +18 dB |
| Pressure on another key | nothing | bit for bit the same |
| Sharpest corner while pressing, against the note held hard | 1.15 | 1.00 |
| Swell, no pressure to full, at Press depth 80 and 100 % | 10 and 24 dB | 18 and 39 dB |
| The same, unpressed note against Volume | above -16 dB at 80 % | -10 and -30 dB |
| Tune by 5.4 semitones while a note is held: own pitch, harmony part | 0.5 cent | 0.0, 0.0 cents |
| An LFO at depth 25 % on Tune | 24 semitones in all, no steps | 45.0 to 69.0, at most 0.15 semitones in 2 ms |
| Load, optimised build | 15 % | 1.6 %, worst block of 64 samples 2 % |

## Limits

- Nobody has listened to it yet, and nobody has played it with a real camera: Hand and Lift were tested as parameters only.
- One line. Chords are not possible; Harmony adds up to two parts that follow it.
- From standstill to 90 % a hand needs 50 ms here, plus whatever the camera and its own smoothing add. It is a gliding instrument, not a percussive one.
- The throat is five fixed-width resonances. For a more lifelike singer use Vowel.
- Hosts see a tail of hours (the shell's limit: 12 hours at 48 kHz, 3 at 192 kHz). Some may render longer than necessary because of it; not tried in a host.

## Borrowed code

None.
