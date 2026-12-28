# Reed

Clarinet, saxophone, flute and brass from one tube, for one finger. Sampled winds answer pressure with volume and vibrato. Here more breath makes the reed beat, the jet lean and the brass blare, because the thing that vibrates is simulated.

## Method

- **One tube, four mouths.** A delay line carries what the mouth sends to the bell and back, with a low-pass reflection that keeps treble in or lets it out (Bell). It runs at 96 kHz whatever the host does and is read out by cubic interpolation. Pipes of one kind run in step, four side by side (`run` in `bore.rs`); a pipe alone takes the same code with a width of one.
- **Clarinet.** A spring-loaded reed shut by pressure and the square-root flow through its slit, solved exactly each step (P. Guillemain, J. Kergomard, T. Voinier, JASA 2005). The straight tube reflects upside down, which gives the odd harmonics.
- **Saxophone.** The same reed on a tube that answers in step at every harmonic and lets steady pressure out. This is a shortcut for a cone (A. Benade, Fundamentals of Musical Acoustics, ch. 21); a truncated cone in two pieces was tried first and jumped between registers.
- **Flute.** A jet that swings across an edge about half a period late (N. Fletcher, T. Rossing, The Physics of Musical Instruments, ch. 16). Lip moves the jet off centre, which brings in even harmonics.
- **Brass.** A heavier spring that breath pushes open, tuned by the player a little below the note (S. Adachi, M. Sato, JASA 1996, one dimension of it).
- **Blare.** Loud sound travels faster where pressure is high, so waves lean over on the way to the bell (R. Msallam and others, 1997). A delay that follows the signal does it.
- **The ear.** Such models drift by up to a semitone with breath and lip. A pitch follower on the output corrects the tube length with a time constant of 60 ms, as a player does.
- **Player.** The tongue starts the air column at the note so that soft notes speak at once. Notes bend up from slightly below, vibrato grows in and deepens with effort, breath and pitch wander. Up to three players per note.
- **The clarinet keeps to its note.** Its tube answers the reed at the twelfth almost as readily as at the note. At medium lip and breath some keys (G#3 to A#3 and G#4 at the default lip, many between A3 and D#5 with a bright bell) slipped there while they were held. A loss of 1.5 dB per trip at three times the note prevents it. It darkens the upper harmonics by about 2 dB. A dark bell gets more breath, so that high soft notes speak, and the player's ear may correct a quarter of an octave instead of an eighth, because a loose reed drags soft high notes down by more than that.
- **Air.** What stirs a pipe that sounds is mostly hidden by it: noise in the breath alone never passed 4 % of the sound. So breath between 400 Hz and 4.5 kHz is added beside the pipe, up to twice the power of the note, with the sum as loud as the note was.
- **Mute.** A resonant low-pass. Its output is levelled against its input, because the resonance alone made a muted horn 5 to 9 dB louder than an open one.
- **Holding back.** Every pipe gets louder nearly in proportion to a tenth plus the breath. Where a finger adds the breath, a third of that growth in decibels is held back; velocity and the Breath knob are untouched.
- **Ceiling** (`guard.rs`, the same file in Partials, Vowel, Reed and Hearth). After Level, a peak follower without look-ahead or latency holds the output at or below -0.5 dBFS. It rises at once, waits 15 ms, lets go over 200 ms, and does nothing below -4.4 dBFS. It is the last resort for the hardest chords, not the sound: how far each case would go without it is in the table.
- **Touch.** Blow, Growl (a hum a fifth below multiplies the breath), Vibrato, Swell (Press depth sets how low a note starts). Slide moves the lip, a cup mute, air or vibrato.
- **Picture.** Each line is a slice of air, moved by the real wave in the tube a few hundred times slower than it sounds. It shows one period of the newest note.

Against the brief: Noise is called Air and Embouchure is called Lip. Room replaced Pressure as a macro; Breath is the resting effort and pressure lives under Touch.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, four pipes, 45 to 84, 44.1 to 192 kHz | 2 cents | within 1.5 cents after half a second |
| Share of the sound that is the played note, 144 settings of lip, breath and key | 85 % | 88 % or more |
| The clarinet on its note, 140 settings of lip, bell, breath and key | note within 25 dB of the whole, never silent | within 1 dB; softest -34 dBFS |
| Slowest start of those | 120 ms | 40 ms |
| Loudness from velocity 0.2 to full pressure | 8 dB | 8 dB (flute) to 13 dB (brass) |
| Full pressure on one of two notes | only that one | +5 dB, its upper harmonics +10 dB, the other note -0.01 dB |
| Four keys struck at full velocity, then pressed to the bottom, without the ceiling | +6 dBFS | -3.1 (flute) to +2.2 dBFS; the loudest preset +3.6 |
| Loudest sample at Level +6 dB, pressed | 0 dBFS | -0.54 dBFS |
| Breath in the sound at Air 0, 22 and 100 %, four pipes | 0, a little, more than half | 0.0, 0.3 to 0.5, 65 % |
| Level change from open to closed Mute | 4 dB | 0.4 dB |
| Sharpest corner while pressing, against the note held hard | 1.15 | 1.00 |
| Per-note bend of 3.5 semitones | 1 cent | below 0.5 cent |
| Swell, no pressure to full, Press depth 50, 80, 100 % | 24 dB at 100 % | 7, 19, 37 dB |
| Voice stealing, corner against the chord | 1.5 | 0.38 |
| Load, default patch, test build | 15 % | 1.9 % (one pipe; Solo is the default) |
| Load, eight notes of three brass players with mute, pressed, optimised build | 15 % | 10.2 %, worst block of 64 samples 16 % while all 24 start at once |

## Limits

- Nobody has listened to it yet: all judgements come from spectra, levels and onset times.
- The tuning needs 50 to 100 ms to settle to a cent. Fast runs can be a few cents off, most on high flute notes.
- No real key noise, no register breaks, no multiphonics. Overblowing does not jump to the next register: that is deliberate, it would make the pads unreliable. It is measured on the settings in the table, not proven for every one.
- Below C2 and above C6 the pipes still play, but they stop resembling the instruments they are named after.
- The mute is a resonant filter, not a model of a cup.

## Borrowed code

None. `guard.rs` is shared by copy with Partials, Vowel and Hearth.
