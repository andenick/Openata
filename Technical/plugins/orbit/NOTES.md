# Orbit

A wave-terrain synthesiser: a point circles over a drawn landscape once per cycle of the note, and the height under it is the sound. Live has no instrument of this kind. What Orbit adds to the textbook method is touch: the size of the orbit is the main brightness control, every note has its own orbit, and pressing a pad throws that one orbit wider.

## Method

Eight landscapes are computed at start from sums of waves, bumps and folds, seeded, on a 64 by 64 periodic grid. They are read as a cubic B-spline surface, so slope and curvature have no steps. Each exists in five copies, every one worn down twice as far as the last. Erosion moves through these copies, and so does pitch: the speed of the point and the finest detail of the land give the highest frequency the path can make, and the land is worn until that fits the band. This replaces oversampling.

The orbit is a circle plus a second circle turning the other way, which folds it into 2 to 8 petals. Roundness, Angle and Spin are a matrix. Before every chunk of up to 32 samples, 24 points along the path give the mean height, the deviation and the share of the played note. The mean is taken away (or hills would thump), the deviation sets the gain (or flat land would be silent), and Body adds a sine in step with the land's own fundamental, so the two never cancel. The path, its level and its wear glide from chunk to chunk.

The gain needs care. On flat ground it can be 250 times that on a hill, and a finger, a knob or a movement can throw an orbit from one to the other within a chunk. So the gain is not glided itself. The deviation is: it rises at once and falls over 2 ms, it counts the distance that the gliding mean still has to go, and the sound is divided by it. What is then still beyond four deviations is a cliff crossed within a chunk and is rounded off below six. Before this, such a jump reached +30 dBFS with one note. 

Width gives each ear its own orbit, a little apart and up to 4.5 cents off.

Pressure widens the orbit by up to 3.2 octaves at full depth and sharpens the land under it. The finger's position moves the note east. Velocity does both, in smaller measure, and Fall starts every note on a wider orbit. High notes take smaller orbits (0.3 octaves of size per octave).

Against the brief: Radius is called Orbit size, and Shape became Loops, Petals and Roundness. Drift became Travel, a figure of eight over the land in a set time.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning on 8 terrains, G1 to G6, also after a per-note bend | 0.5 cents | 0.013 cents |
| Weakest share of the played note in the whole, Body at its default | above -14 dB | -12.1 dB |
| Alias floor, widest and most folded orbits, B4 to B6 | -60 dB | -126 dB at 494 Hz, -64 dB at 1976 Hz |
| Level over all terrains, three sizes and places | 4 dB | 3.2 dB: 0.4 dB everywhere but on the flattest spot of Peaks, where the gain ends and a small orbit is 3 dB quieter |
| One note thrown between flat ground and hills, against the same note held | 4 dB; below -4 dBFS | +2.6 dB; -5.5 dBFS (before: +12.5 dB; +30.4 dBFS) |
| Four hard notes under random pressure, slide and knob jumps, all terrains | below +5 dBFS | +3.8 dBFS (before: +15.3 dBFS) |
| Pressure on one of two notes: centre of its spectrum; change of the other | +30 %; -90 dB | 211 to 377 Hz; -145 dB |
| Largest step while a knob jumps end to end, against the brightest still sound | 1.6 times | 0.99 times |
| Centre of the spectrum, soft, hard, soft but pressed (G3, defaults) | +20 % each | 276, 383, 534 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -12.0; -1.6 dBFS |
| Load, eight voices, 48 kHz; worst block of 64 | 15 % | 3.5 %; 3.8 % (before: 5.3 %; 5.7 %). The plate is 0.8 % of it |

## Limits

- The land is worn down on high notes, so terrains sound alike above about C7.
- The five copies of the land are one octave apart and blended between. In the middle of a blend the sharper copy still contributes a little, which is what the alias floor on the highest key shows.
- A change of Petals closes the loops for 12 ms first and is heard as a short blink. A change of terrain crossfades over 30 ms.
- With Body at zero some places have a weak fundamental and are heard an octave or more higher. That is part of the method.
- The orbit is drawn in perspective of height only: a circle seen on the flat map looks wide and low.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None. The plate reverb and the envelopes come from the shared library.
