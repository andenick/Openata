# Satchel

A pocket studio for one finger: hold a key and a drawn sixteen-step pattern plays in time with the song, moved to that key. Eight small engines share the same four knobs, and pressing the pad harder punches in stutters, filter dives and tape tricks. Live has arpeggiators and beat repeats as separate devices, but none that puts the drawing, the sound and the punch-in under one pad.

## Method

**Sequencer.** Steps are read from the song position, not counted, so the pattern is always in phase with the bar, also after a jump. The first key sounds at once even between two steps; from then on it follows the grid. Swing delays every second step. Drawn pitches move to the nearest note of the scale above the played key. Gates of 97 % and more tie into the next step. The sustain pedal latches.

**Engines.** All run at twice the host rate, eight voices, no sample content.

- Squelch: a cosine restarted every cycle under a falling window (resonant phase distortion, a method published and patented in the 1980s, long expired), with a band-limited saw behind it.
- Swarm: three band-limited saws into a state-variable filter that sways over two bars.
- Twang: extended Karplus-Strong string (Jaffe and Smith 1983) from ct-dsp.
- Chip: pulse with a triangle an octave below.
- Bell: two-operator phase modulation with seven ratios.
- Voice: saws and breath through a bank of vowel formants.
- Fold: sine and sub through a sine folder. High notes fold less, which is what keeps them clean.
- Kit: twelve drums made of a swept sine and filtered noise, one per note name.

**Punch-ins.** A tape of the last seconds always records. Stutter replays a part of it that starts on an eighth note, in lengths from 1/8 down to 1/64 as pressure grows, with short crossfades at each seam. Half speed reads the tape at half rate. Dive is a resonant filter, Crush a bit and rate reducer. The sequencer runs on underneath, so letting go lands back in the pattern exactly where it would have been. Punch-ins work on everything that sounds and take the hardest finger: they are the one place in the suite where pressure is not per note, by design. The fifth destination, Swell, is per note.

**Space.** A dotted-eighth echo from side to side and the ct-dsp plate. Peaks above half scale are rounded.

## Measured

At 48 kHz and 120 bpm. All by `tests/satchel.rs`.

| What | Target | Got |
|---|---|---|
| Steps against the grid, swing 0 and 66 % | 40 samples | 2 and 3 samples |
| First sound after a key between two steps | 48 samples | 2 samples |
| Tuning of the seven pitched engines | 3 ct | within 0.1 ct, Swarm -1.3 ct (its spread) |
| Alias at 523 and 2093 Hz with Tone and Shape full: Squelch / Fold | -45 dB | -94 and -59 / -131 and -132 dB |
| Peak of one note across the engines | -19 to -8 dBFS | -13.7 (Fold) to -9.2 (Kit) dBFS |
| Stutter loop against itself two rounds later | -60 dB | -151 dB |
| Output 80 ms after letting go, against never having pressed | -80 dB | identical |
| Half speed against an octave down | 3 ct | 0.0 ct |
| Largest sample step during a pressure sweep, against the plain sound | 8 times | Stutter 2.4, Swell 1.2, Dive 1.1, Half speed 1.0 |
| Swell on one of two notes | +20 dB, other 6 dB | +33.7 dB, other -1.1 dB |
| Bend of two semitones | 1 ct | 0.01 ct |
| Latency | 16 samples | 4 samples |
| Load, two chords a second | 15 % | 2 % of a core; worst block of 64 samples 4 % |

## Limits

There is one pattern per preset and no pattern chain. Accent is the only per-step sound value; steps cannot change the engine. In Kit the drum depends on the key as well as on the drawing, so it should be played from a C. Bell's non-integer ratios make the timbre inharmonic by intention. Stutter can only repeat what has already sounded, so a press within the first eighth note repeats partly silence. Crush aliases on purpose. It has been judged by measurement and pictures, not yet by ear on monitors.

## Borrowed code

None.
