# Nettle

A monophonic bass synth in the tradition of small silver bass sequencers: one oscillator, a diode ladder, one envelope, and the two behaviours that make a line out of notes, slides and accents. Live has no instrument whose accents build up over a run or whose overlapping notes slide without a new attack out of the box, and none that shows where rest, hit and accent put the filter.

## Method

- **Oscillator.** A saw with 2-point polynomial BLEP (`ct_dsp::osc::poly_blep`) at four times the sample rate. Wave subtracts a copy of the saw 47 % of a turn later, so the knob runs from saw to a slightly narrow square without a crossfade of two sounds. Sub is a square an octave down. Two one-pole low-passes at 24 kHz round the edges before the ladder: without them the ladder's own tanh aliased at -46 dB on a high note, with them, and with less level into the ladder, at -82 dB or better.
- **Diode ladder** (`src/diode.rs`), written from the circuit equations given in the file: four capacitors, the first of half size, joined by diode pairs with tanh currents, and feedback through a 110 Hz high-pass that keeps the low end full. For small signals this is 1 / (s^4/2 + 4s^3 + 10s^2 + 8s + 1), which would sing at a feedback of 17. Trapezoidal integration; the four coupled equations and the feedback are solved together (tridiagonal elimination with one extra column), twice per sample, with tanh(v)/v taken from the previous pass. Those five quotients are found together in single precision, which changes nothing above -130 dB; when no note sounds the filters rest. Zero-delay ladder theory: V. Zavalishin, The Art of VA Filter Design; the shared `Ladder` is a transistor ladder and has a different slope and squelch.
- **Accent.** Velocity above Accent from (full strength a little above it) makes the note louder, closes the filter in at most 180 ms and charges a slow store that pushes the cutoff. The store empties with 210 ms, so accents a sixteenth apart climb.
- **Slides.** Overlapping notes move the pitch along an RC curve and leave both envelopes alone. Letting go of the upper note slides back. One departure from the old hardware: a hard hit during a slide still charges the accent store, so that it is heard on pads.
- **Touch.** Pressure opens the filter (up to four octaves), adds growl, vibrato or is the volume; the finger's position moves resonance, decay, wave or cutoff.
- **Drive.** tanh with first-order antiderivative antialiasing and a small bias, at four times the rate, after the volume envelope so that accents distort more.
- The voice allocator is the shared one in legato mode; the glide is local because the shared one is linear.

## Measured

| What | Target | Got |
|---|---|---|
| Ladder against the circuit equation, 60 Hz to 8 kHz, four settings | 0.3 dB | 0.12 dB |
| Pitch it sings at above the edge: 1, 4, 12 kHz | 150 cents | +103, -13, -39 cents |
| Arrival of a slide, fall back to a held note | 2 cents | 0.10, 0.06 cents |
| Fourth accent in a row against the first | 2 to 14 semitones further open | 12.1 |
| Hard against soft hit (velocity 1.0, 0.4) | 5 dB louder, 2 dB brighter | 6.0, 2.9 dB |
| Level change over 30 dB of Drive | 4 dB | +3.7 dB |
| Aliases at 262, 784, 1568 Hz, 24 dB of drive, up to 16 kHz | -60 dB | -100, -86, -82 dB |
| Largest step while pressure sweeps, against the open note held still | 1.6 times | 1.0 times |
| Swell preset without and with full pressure | above -36 dB RMS; 9 to 20 dB louder | -24.1, -12.1 dB |
| Output after the last note | exactly zero within 2.5 s | 0.4 s |
| Load at 48 kHz, worst block of 64, average of all presets, release build | 3 %, 8 % of a core | 2.7 %; 2.9 % (heaviest preset: 2.8 %; 3.0 %); 0.1 % in silence |

## Limits

- The high-pass in the loop moves the resonance upward at low cutoffs: about a semitone at 1 kHz and more below. It is part of the sound; use the ear, not the number, for whistling filters.
- It never quite sings by itself below about 1 kHz, even with Resonance at 100 %.
- Drive is level matched on loudness, so peaks get lower as it rises.
- One oscillator, no unison, no sequencer of its own: Live's clips and Push's sequencer make the line. Tie steps for slides.
- Not compared with a hardware unit. Judged by measurements only; nobody has listened to it in this build.

## Borrowed code

None.
