# Reed

Clarinet, saxophone, flute and brass from one tube, for one finger. Sampled winds answer pressure with volume and vibrato. Here more breath makes the reed beat, the jet lean and the brass blare, because the thing that vibrates is simulated.

## Method

- **One tube, four mouths.** A delay line carries what the mouth sends to the bell and back, with a low-pass reflection that keeps treble in or lets it out (Bell). It runs at 96 kHz whatever the host does and is read out by cubic interpolation.
- **Clarinet.** A spring-loaded reed shut by pressure and the square-root flow through its slit, solved exactly each step (P. Guillemain, J. Kergomard, T. Voinier, JASA 2005). The straight tube reflects upside down, which gives the odd harmonics.
- **Saxophone.** The same reed on a tube that answers in step at every harmonic and lets steady pressure out. This is a shortcut for a cone (A. Benade, Fundamentals of Musical Acoustics, ch. 21); a truncated cone in two pieces was tried first and jumped between registers.
- **Flute.** A jet that swings across an edge about half a period late (N. Fletcher, T. Rossing, The Physics of Musical Instruments, ch. 16). Lip moves the jet off centre, which brings in even harmonics.
- **Brass.** A heavier spring that breath pushes open, tuned by the player a little below the note (S. Adachi, M. Sato, JASA 1996, one dimension of it).
- **Blare.** Loud sound travels faster where pressure is high, so waves lean over on the way to the bell (R. Msallam and others, 1997). A delay that follows the signal does it.
- **The ear.** Such models drift by up to a semitone with breath and lip. A pitch follower on the output corrects the tube length with a time constant of 60 ms, as a player does.
- **Player.** The tongue starts the air column at the note so that soft notes speak at once. Notes bend up from slightly below, vibrato grows in and deepens with effort, breath and pitch wander. Up to three players per note.
- **Touch.** Blow, Growl (a hum a fifth below multiplies the breath), Vibrato, Swell. Slide moves the lip, a cup mute, air or vibrato.
- **Picture.** Each line is a slice of air, moved by the real wave in the tube a few hundred times slower than it sounds. It shows one period of the newest note.

Against the brief: Noise is called Air and Embouchure is called Lip. Room replaced Pressure as a macro; Breath is the resting effort and pressure lives under Touch.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, four pipes, 45 to 84, 44.1 to 192 kHz | 2 cents | within 1.5 cents after half a second |
| Share of the sound that is the played note, 144 settings of lip, breath and key | 85 % | 87 % or more (the rest is breath) |
| Slowest start of those | 120 ms | 40 ms |
| Loudness from velocity 0.2 to full pressure | 12 dB | about 9 dB (flute) to 14 dB |
| Full pressure on one of two notes | only that one | +7 dB, its upper harmonics +12 dB, the other note 0.00 dB |
| Sharpest corner while pressing, against the note held hard | 1.15 | 1.00 |
| Per-note bend of 3.5 semitones | 1 cent | below 0.5 cent |
| Swell, no pressure to full | 24 dB | 37 dB |
| Voice stealing, corner against the chord | 1.5 | 0.58 |
| Load, default patch, test build | 15 % | 1.8 % (one pipe; Solo is the default) |
| Load, eight notes of three brass players with mute | 100 % | 19 % |

## Limits

- Nobody has listened to it yet: all judgements come from spectra, levels and onset times.
- The tuning needs 50 to 100 ms to settle to a cent. Fast runs can be a few cents off, most on high flute notes.
- No real key noise, no register breaks, no multiphonics. Overblowing does not jump to the next register: that is deliberate, it would make the pads unreliable.
- Below C2 and above C6 the pipes still play, but they stop resembling the instruments they are named after.
- The mute is a resonant filter, not a model of a cup.

## Borrowed code

None.
