# Thicket

An instrument whose notes are chaotic systems, kept in step with the key. Chaos in synthesisers usually means effects and drones, because the pitch goes with the order. Here the pitch stays, and one knob, Edge, goes from a steady purr through a growl an octave down to a storm in which no turn is like the last. The intended way to play is to set Edge just short of the first split and push single notes over it with pressure.

## Method

Each voice integrates three Roessler systems (x' = -y - z, y' = x + 0.2 y, z' = 0.2 + z (x - c)): one per ear and one, Branch, at an interval. The step is fourth-order Runge-Kutta, with more substeps for high notes and high c. Only the equations were taken from the literature.

This system turns round its middle at an almost even pace even when the size of its turns is chaotic. So the angle between the system and the note's own phase is measured every sample and the speed of the system's time is changed by its sine. That does not bend the path in any way: the figure stays exactly what the free system draws, only its clock follows the key. Leash is the strength of that pull; as it falls, large turns also begin to hurry and small ones to drag, so that a loose note cracks and does not merely drift. Above c = 8.5 the path begins to miss the middle, turns get lost and the pitch slips, so Edge ends at 7.8.

The sound is x, levelled for every c, folded by a sine whose depth is Bite, plus the rounded spikes of z. Folding makes turns that reach farther brighter, so chaos is heard as changing colour and not only as changing level. The two ears start a little apart. In a purr they fall together; in a storm they part by themselves, which is the stereo image, and Herd couples them again. Graft lets Branch shake c.

The picture is computed from the same code: 64 turns for each of 230 settings of Edge. The clear gaps in the storm (near 76 % and 89 %) are real: there the note settles into a repeating pattern of three or four turns. Wind carries notes through them.

The macros differ from the brief: Leash and Flare have places in the first row because they decide how the instrument behaves under the hands.

## Measured

| What | Target | Got |
|---|---|---|
| Pitch from purr to full storm, E1 to A6, also after a per-note bend of a fifth | 5 cents | 0.04 cents |
| Pitch of any quarter second of a storm, Leash at 85, 40 and 0 % | 15 cents; -; free | 0.1; 0.6; 165 cents |
| Likeness of a cycle to the next and the one after: purr, growl, storm | 1, 1; below 0.97, 1; below 0.93 | 1.00, 1.00; 0.87, 1.00; 0.45, 0.52 |
| Likeness of left and right: purr, storm, storm with Herd at 100 % | above 0.99, below 0.95, above 0.99 | 1.00, 0.53, 1.00 |
| Alias floor in a purr with full Bite, C5 to C7 | -60 dB | -102 dB at C5, -74 dB at C7 |
| Level over all of Edge and Bite | 5 dB | 3.5 dB |
| Five knobs and the interval jumping end to end, two notes: peak; largest step against a still sound | below 0 dBFS; 1.6 times | -4.5 dBFS; 1.3 times |
| Pressure on one of two notes: change of the other | -80 dB | none (-200 dB) |
| Centre of the spectrum, soft, hard, soft but pressed (G3, defaults) | +20 % each | 223, 308, 345 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -13.6; -3.0 dBFS |
| Load, eight voices, 48 kHz (test build); worst block of 64 | 15 % | 5.9 %; 5 % |
| Load of the dearest case: eight high notes (C5 to E7) in full storm, Branch two octaves up | 40 % | 13.4 % |

## Limits

- Edge is not a smooth ramp of roughness. It has gaps of order in the storm, and small moves near them change the sound a lot. This is the nature of the system.
- Every note starts from the same point, but the smallest difference in touch, wind or timing leads elsewhere, so two takes of a stormy part will not null.
- High keys turn chaos into hiss. Calm highs takes Edge back there; at zero nothing protects you.
- With Leash below about 20 % the pitch strays by design. The change is sudden: at 40 % a storm is still exact, at zero it is up to 1.6 semitones off.
- Only one family of chaos is used. It has one basic voice, a reed or throat; Bite, Cutoff and Branch vary it but do not turn it into something else.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None.
