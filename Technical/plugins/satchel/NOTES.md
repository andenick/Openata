# Satchel

A pocket studio for one finger: hold a key and a drawn sixteen-step pattern plays in time with the song, moved to that key. Eight small engines share the same four knobs, and pressing the pad harder punches in stutters, filter dives and tape tricks. Live has arpeggiators and beat repeats as separate devices, but none that puts the drawing, the sound and the punch-in under one pad.

## Method

**Sequencer.** Steps are read from the song position, not counted, so the pattern is always in phase with the bar, also after a jump. The first key sounds at once even between two steps; from then on it follows the grid. While the song is stopped there is no bar to be in phase with, so a pattern begins at its first step when the first key goes down. Swing delays every second step. Drawn pitches move to the nearest note of the scale above the played key. Gates of 97 % and more tie into the next step. The sustain pedal latches. With Latch on, the same pad starts and stops its pattern, and turning Latch off stops what no finger holds.

**Engines.** All run at twice the host rate, eight voices, no sample content.

- Squelch: a cosine restarted every cycle under a falling window (resonant phase distortion, a method published and patented in the 1980s, long expired), with a band-limited saw behind it.
- Swarm: three band-limited saws into a state-variable filter that sways over two bars.
- Twang: extended Karplus-Strong string (Jaffe and Smith 1983) from ct-dsp.
- Chip: pulse with a triangle an octave below.
- Bell: two-operator phase modulation with seven ratios.
- Voice: saws and breath through a bank of vowel formants.
- Fold: sine and sub through a sine folder. High notes fold less, which is what keeps them clean.
- Kit: twelve drums made of a swept sine and filtered noise. In a pattern the drawing alone picks the drum, so the beat is the same from every pad; the pad tunes it, from 5 semitones down to 6 up. The newest pad plays, because a chord would only stack the same kit. Scale has no effect. With the sequencer off the drums lie on C to B.

The waves of Squelch and Fold lean to one side. Their mean is known, so it is taken away at the source; left in, every note would switch an offset on and off, which a resonant filter (Dive) turned into more offset than sound. When a voice changes its engine while it still sounds, the old sound runs out over 8 ms.

**Punch-ins.** A Push pad reports pressure as soon as a finger rests on it, and a hard strike overshoots before it settles. So the lowest 30 % of the range does nothing, and for the first tenth of a second after a strike the force of the strike does not count. The bar in the picture shows the finger's weight and the mark where the effect starts. A tape of the last seconds always records. Stutter replays a part of it that starts on an eighth note, in lengths from 1/8 down to 1/64 as pressure grows, with short crossfades at each seam. A 1/64 loop can hold only part of a low note's wave, so its mean is taken away. Half speed reads the tape at half rate. Dive is a resonant filter, Crush a bit and rate reducer. The sequencer runs on underneath, so letting go lands back in the pattern exactly where it would have been. Punch-ins work on everything that sounds and take the hardest finger: they are the one place in the suite where pressure is not per note, by design. The fifth destination, Swell, is per note; each new step starts at the pressure the finger has at that moment, so that steps keep their attack.

**Picture and pads.** The picture shows the drawn steps, the step that sounds, and, when movement works on a step, the moved value as well. Its middle line carries the name of the held note, or the kick in Kit. What it shows and what is heard are compared in the tests for all eight engines.

**Space.** A dotted-eighth echo from side to side and the ct-dsp plate. Peaks above half scale are rounded.

## Measured

At 48 kHz and 120 bpm. All by `tests/satchel.rs`.

| What | Target | Got |
|---|---|---|
| Steps against the grid, swing 0 and 66 % | 40 samples | 2 and 3 samples |
| First sound after a key between two steps | 48 samples | 2 samples |
| Drawn steps that sound, and rests that stay silent, all eight engines; steps shown against steps played | all | all; 32 of 32 |
| Pads from which a kit pattern sounds as drawn | 24 of 24 | 24 (before: 8) |
| A resting finger (25 %) or a hard strike that settles: change of the sound | below -80 dB | none, all four punch-ins (before: full effect) |
| Song stopped: first step a key plays | 1 | 1 (before: wherever the free clock stood) |
| Latched pattern after the pad's second tap | silent | -200 dBFS (before: went on) |
| Left one second after everything is let go | -80 dBFS | -200 dBFS (before: -26) |
| First 4 ms of a swelled step against its body; the same without pressure | within 1 dB | 3.3; 3.3 dB (before: -6.9; 3.4) |
| Constant offset with Stutter, Dive or Swell pressed down, Squelch and Fold | -26 dB | -38 dB or lower (before: -4 dB in a Dive) |
| Half speed held until the tape is used up: largest step against the plain sound | 1.1 | 0.62 (before: 69) |
| Engine changed under a ringing note: largest step against the plain sounds | 1.15 | 1.0 (before: 1.3) |
| Tuning of the seven pitched engines | 3 ct | within 0.1 ct, Swarm -1.3 ct (its spread) |
| Alias at 523 and 2093 Hz with Tone and Shape full: Squelch / Fold | -45 dB | -94 and -59 / -131 and -132 dB |
| Peak of one note across the engines | -19 to -8 dBFS | -13.9 (Fold) to -9.7 (Twang) dBFS |
| Stutter loop against itself two rounds later | -60 dB | -167 dB |
| Output 80 ms after letting go, against never having pressed | -80 dB | identical |
| Half speed against an octave down | 3 ct | 0.0 ct |
| Largest sample step during a pressure sweep, against the plain sound | 8 times | Stutter 1.5, Swell 1.2, Dive 1.2, Half speed 1.0 |
| Swell on one of two notes | +20 dB, other 6 dB | +33.7 dB, other -1.1 dB |
| Bend of two semitones | 1 ct | 0.01 ct |
| Latency | 16 samples | 4 samples |
| Load, two chords a second | 15 % | 2 % of a core; worst block of 64 samples 4 % |

## Limits

There is one pattern per preset and no pattern chain. Accent is the only per-step sound value; steps cannot change the engine. Half speed falls ever farther behind the pattern; after about 43 seconds of an unbroken press the tape is used up, and it fades to the present within 5 ms and starts anew. Bell's non-integer ratios make the timbre inharmonic by intention. Stutter can only repeat what has already sounded, so a press within the first eighth note repeats partly silence. Crush aliases on purpose. It has been judged by measurement and pictures, not yet by ear on monitors.

## Borrowed code

None.
