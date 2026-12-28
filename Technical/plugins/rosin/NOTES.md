# Rosin

Solo violin to double bass, and small sections of up to four, from a string that is really bowed. Sampled strings play back a fixed swell; here the finger leans the bow, so a note can be woken, pushed until it is gritty, and drawn towards the bridge while it lasts.

## Method

- **String.** Two delay lines, nut side and bridge side, meet under the bow (M. McIntyre, J. Woodhouse, Acustica 1979). Friction falls with sliding speed; the crossing with the string's own line is solved exactly each step, with the memory that makes real strings grip and let go. The string runs at 96 kHz at every host rate.
- **The bow stays inside the wedge.** Too little force and a string whistles an octave up, too much and it croaks (J. Schelleng, JASA 1973). The edges were mapped on this very string over 4 force values, 6 bow positions, 9 keys and 2 speeds; Bow force moves between them, so no setting or finger can lose the note.
- **Speaking at once.** A bowed string needs many periods to settle. A new note starts with the string already moving in Helmholtz's corner motion at 60 % of its size, and Bite adds the scratch back on purpose.
- **Slow strokes.** Friction hardly varies when the bow crawls, and the corner washes out. The bow therefore moves faster than it sounds at low levels, and the level is corrected.
- **Weight is treble.** A heavier bow makes the corner sharper (L. Cremer, 1984); here it moves the string's loss at the bridge.
- **Box.** Fourteen resonances per ear: air, first wood modes, and the hill near 2.5 kHz where the bridge rocks (N. Fletcher and T. Rossing; J. Woodhouse 2014). They were placed by hand from those descriptions, not measured on an instrument. The box follows the key by 0.6 semitones per semitone, from violin to bass.
- **The ear.** Friction flattens notes by a few cents; a pitch follower corrects the string length in about 60 ms.
- **Player.** Down and up bows alternate, fingers land a little flat, vibrato rolls further back than forward, and arms and tuning differ between players.
- **Touch.** Lean (speed, weight, towards the bridge), Vibrato, Tremolo, Swell. Slide moves the bow, vibrato, tremolo or weight.
- **Picture.** The wave at the bridge over one period, laid out along the string and slowed down. The corner is not drawn, it is there.

Against the brief: Attack became Bite, and Room took the place of Rosin among the macros; Rosin is under Tone.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, 36 to 84, 44.1 to 192 kHz, lightest to heaviest bow | 2 cents | below 0.5 cent (resolution of the test) |
| Clean corner motion over 150 settings of position, force, speed and key | 90 % | 148 of 150; the two others are the lightest and the heaviest bow on keys 74 and 86 |
| Full pressure on one of two notes | only that one | +6 dB, its treble above 5 kHz +9 dB, the other note 0.01 dB. A bigger change of colour was wanted (+4 dB over the note, got +3.4) |
| Sharpest corner while pressing, against the note held hard | 1.15 | 1.00 |
| Per-note bend of 3.5 semitones | 1 cent | below 0.5 cent |
| Swell, no pressure to full | 24 dB | 36 dB |
| Voice stealing, corner against the chord | 1.5 | 0.69 |
| Load, four-note chords of two players, test build | 15 % | 6.1 % |
| Load, eight notes of four players | 100 % | 20 % |

## Limits

- Nobody has listened to it yet: all judgements come from spectra, levels and the motion of the string.
- No plucking, no harmonics on demand, no double stops on one bow, no string crossings.
- The box is a handful of resonances. Single notes can be 5 dB apart, and the very lowest notes have less body than a real bass.
- Above C6 the bow has only a few steps between itself and the bridge, so the far positions sound alike.
- The string has no stiffness and does not twist, so Glass is cleaner than the real thing.

## Borrowed code

None.
