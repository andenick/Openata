# Drawbar

A tonewheel organ with the parts that make one feel alive: wheels that are locked to each other, contacts that close one by one, percussion that asks for a clear keyboard, a valve amp and a rotating speaker with weight. Pressure can open the high drawbars of a single note, which no real organ can do.

## Method

- **Generator** (`wheels.rs`). 91 sine wheels on one shaft. Their angles follow from the shaft's angle and the gear ratios, so they are locked by construction. The upper wheels are set up to 3 dB weaker, to balance horn and drum. The tooth counts are the published figures for the classic generator; they give its slightly unequal tuning. Bars that run off either end of the generator repeat the nearest octave. Several keys on one wheel add up, but by a little less than their number, as with a loaded pickup.
- **Contacts.** Each key has nine, closing over about 1 ms after a hard touch and up to 12 ms after a soft one if Velocity is up. Each makes a short burst of filtered noise in proportion to its drawbar: the key click.
- **Percussion** is one shared envelope that restarts only when no other key is down. It uses the wheel of the 4 foot or the 2 2/3 foot bar.
- **Bend.** A bent note leaves the common shaft at its current angle and turns on its own from there, so other notes stay put.
- **Vibrato** is a delay swept by up to 1.1 ms at 6.9 Hz, between a triangle and a sine. The scanned line loses its top along the way, from 13 to 4.3 kHz (one pole), as the original line of coils does, so the top also pulses. The two corner frequencies are set by the result, not taken from a circuit.
- **Amp.** An asymmetric valve curve with antiderivative antialiasing at 4 times the sample rate. Make-up gain is computed from an organ chord so that Drive changes tone more than loudness.
- **Speaker** (`rotor.rs`). Two rotors behind an 800 Hz crossover, with Doppler shift, a directional beam and cabinet reflections, heard by two microphones. Horn 48 and 405, drum 40 and 342 turns per minute, each with its own inertia. Pressure, slide and the mod wheel can speed it up steplessly. The place of a rotor is worked out every eighth sample; delays and gains move in straight lines in between (error in the table).

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of an octave against equal temperament | 0.3 to 0.8 cents off, as geared | 0.71 cents at most |
| Drawbar steps from 8 to 1 | 3 dB each, within 0.35 dB in all | 3.0 dB, 0.05 dB off in all |
| Second key on a shared wheel, struck at three moments | +6.0 dB, within 1 dB | 0.04 dB off |
| Percussion on a tied note against a first note | 40 dB less | 130 dB less |
| Horn and drum from slow to 95 % of fast | about 1 and 5 s | 1.0 and 5.6 s |
| Full pressure on one of two notes, Open bars | own 2 foot louder, other note unchanged | +8.8 dB, other note 0.02 dB |
| Largest sample step during a pressure sweep, against the sound held | 1.3 times | 0.82 times |
| Per-note bend of 7 semitones: pitch, largest step | 1 cent, 1.2 times | below 0.01 cents, 1.00 times |
| Velocity 0.2 to 1.0 with Velocity at 80 % | click grows more than the tone | tone +2.9 dB, click +16.8 dB |
| Loudness of a chord from 0 to 36 dB of Drive | 3 dB | 1.5 dB quieter at 36 |
| Loudest alias of a high note at 30 dB of Drive | -70 dB | -147 dB |
| Peak of one note, velocity 0.8, C2 to C6 | -18 to -9 dBFS | -12.2 to -9.4 dBFS |
| Vibrato 3 on a pure tone: swing of 5.9 kHz, of 262 Hz | 1.5 to 5 dB, below 0.8 dB | 3.3, 0.2 dB |
| Speaker at full speed against one worked out for every sample, 0.3 to 8 kHz | -60 dB | -70 dB or better |
| Chapel pad, Whisper to shout: two notes unpressed, under full pressure | above -36 dB, 8 to 18 dB more | -31 to -18 dB, -27 to -17 dB |
| Load, 24 keys held and pressed (optimised build, shared machine) | 15 % | 3.5 %, worst block of 64 samples 4.5 %; 0.1 % when silent |

## Limits

- One manual, no pedals. Two instances on two tracks make two manuals, but then each has its own speaker.
- The scanner is a swept delay that darkens along its way, not a model of the coils one by one: no reflections at the end of the line and no steps between its taps.
- Drawbar level does not drop when percussion is on, as it does on some originals.
- The speaker and amp delay the sound by about 33 samples (0.7 ms). It is not reported to the host, so that playing live costs no extra compensation. With Cabinet between 0 and 100 % the dry part is delayed to match.
- Drive still loses a little loudness at the top; see the table.
- Not compared by ear with a real organ or with other instruments.

## Borrowed code

`rotor.rs` and the valve curve in `amp.rs` are adapted from Whirl in this suite (same project, same licence). `hands.rs` is shared by copy with Sextet, Bend and Partials. Nothing from outside.
