# Rosin

Solo violin to double bass, and small sections of up to four, from a string that is really bowed. Sampled strings play back a fixed swell; here the finger leans the bow, so a note can be woken, pushed until it is gritty, and drawn towards the bridge while it lasts.

## Method

- **String.** Two delay lines, nut side and bridge side, meet under the bow (M. McIntyre, J. Woodhouse, Acustica 1979). Friction falls with sliding speed; the crossing with the string's own line is solved exactly each step, with the memory that makes real strings grip and let go. The string runs at 96 kHz at every host rate.
- **The bow stays inside the wedge.** Too little force and a string whistles an octave up, too much and it croaks (J. Schelleng, JASA 1973). The edges were mapped on this very string over 4 force values, 6 bow positions, 9 keys and 2 speeds; Bow force moves between them, so no setting or finger can lose the note.
- **Speaking at once.** A bowed string needs many periods to settle. A new note starts with the string already moving in Helmholtz's corner motion at 60 % of its size, and Bite adds the scratch back on purpose.
- **Position.** Where the bow touches hardly changes what reaches the bridge of an ideal string: it is a saw wherever one bows. The knob used to do just that, which is nearly nothing. A player hears more: near the bridge the corner is so sharp and the ground so weak that only glass is left; over the fingerboard partials with a node under the bow drop out. Both are made from two waves the string has anyway, the one at the bridge and the string's motion under the bow. Subtracting the second from the first leaves short pulses (thin); adding it makes a comb with the bow's place in it (hollow), and a gentle low-pass follows. 50 % is the plain string. The level is kept by a formula that follows from the two saws.
- **Rosin.** The dust is noise that enters the string while it slides under the hair, so it hisses once per period and rings with the string, and its share does not depend on how fast the bow is. Roughness in the grip itself, which made the knob do nothing to 60 % and then break the note, now belongs to Bite alone.
- **Players** start at random places in their stroke, spread by Looseness. Before, four of them started in step and were 6 dB louder together than later.
- **Slow strokes.** Friction hardly varies when the bow crawls, and the corner washes out. The bow therefore moves faster than it sounds at low levels, and the level is corrected.
- **Weight is treble.** A heavier bow makes the corner sharper (L. Cremer, 1984); here it moves the string's loss at the bridge.
- **Box.** Fourteen resonances per ear: air, first wood modes, and the hill near 2.5 kHz where the bridge rocks (N. Fletcher and T. Rossing; J. Woodhouse 2014). They were placed by hand from those descriptions, not measured on an instrument. The box follows the key by 0.6 semitones per semitone, from violin to bass.
- **The ear.** Friction flattens notes by a few cents; a pitch follower corrects the string length in about 60 ms.
- **Player.** Down and up bows alternate, fingers land a little flat, vibrato rolls further back than forward, and arms and tuning differ between players.
- **Touch.** Lean (speed, weight, towards the bridge), Vibrato, Tremolo, Swell. Slide moves the bow, vibrato, tremolo or weight. Press depth says how much of a Swell waits for the finger: at 80 % a keyboard without pressure still plays, 14 dB down.
- **Output.** The start of a stroke pushes the string to one side for a moment; a filter at 18 Hz keeps that out. A guard rides the level of heavy chords down and rounds what gets past it, without delay, so nothing leaves above full scale.
- **Picture.** The wave at the bridge over one period, laid out along the string and slowed down. The corner is not drawn, it is there.

Against the brief: Attack became Bite, and Room took the place of Rosin among the macros; Rosin is under Tone.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, 36 to 84, 44.1 to 192 kHz, lightest to heaviest bow | 2 cents | below 0.5 cent (resolution of the test) |
| Clean corner motion over 150 settings of position, force, speed and key | 90 % | 147 of 150; the others are the lightest bow at the very bridge on keys 74 and 86 |
| Full pressure on one of two notes | only that one | +6.7 dB, its treble above 5 kHz +9.4 dB, the other note 0.00 dB |
| Position 0 to 100 %, middle of the spectrum | twice | 1420 to 644 Hz on key 50, 2768 to 1299 Hz on key 69 (before: 997 to 840), level within 3 dB |
| Rosin 10, 30, 50, 70, 90 %, noise under the note, key 62 | more with every step | -34, -23, -17, -13, -11 dB (before, key 50: -35, -27, -18, -14, -2) |
| Heavy chord of four pads, pressed and slid, loudest preset | +6 dBFS | -0.4 dBFS (before +9.9) |
| Constant offset in it | -20 dB | below -35 dB (before -2 to -18 dB in every preset) |
| Four players against one | 2.5 dB | -2.1 dB (before +3.0) |
| Sharpest corner while pressing, against the note held hard | 1.15 | 0.99 |
| Per-note bend of 3.5 semitones | 1 cent | below 0.5 cent |
| Swell at 100 %, no pressure to full | 24 dB | 33 dB |
| Swell at 80 % | 10 to 20 dB | 13 dB |
| Voice stealing, corner against the chord | 1.5 | 0.98 |
| Load, eight pressed notes of four players, mean and worst block of 64 | | 7.3 and 8.4 % (before 13.9 and 15.2) |
| Load, the 32 samples in which those eight notes start | | 15 % (before 40 %) |

The load fell because the string is read in stretches instead of one interpolated value at a time, the box runs four resonances at once in 32 bits, the pitch follower turns an oscillator instead of asking for sines, and a new note writes only as much string as it needs.

## Limits

- Nobody has listened to it yet: all judgements come from spectra, levels and the motion of the string.
- No plucking, no harmonics on demand, no double stops on one bow, no string crossings.
- The box is a handful of resonances. Single notes can be 5 dB apart, and the very lowest notes have less body than a real bass.
- Above C6 the bow has only a few steps between itself and the bridge; Position still works there through the output, not through the string.
- Position is a model of what a listener hears, not of the bow's width or of the real sound radiation near a bridge.
- Three and four players cost what they cost: 32 strings are about 7 % of a core.
- The string has no stiffness and does not twist, so Glass is cleaner than the real thing.

## Borrowed code

None.
