# Thicket

An instrument whose notes are chaotic systems, kept in step with the key. Chaos in synthesisers usually means effects and drones, because the pitch goes with the order. Here the pitch stays, and one knob, Edge, goes from a steady purr through a growl an octave down to a storm in which no turn is like the last. The intended way to play is to set Edge just short of the first split and push single notes over it with pressure.

## Method

Each voice integrates three Roessler systems (x' = -y - z, y' = x + 0.2 y, z' = 0.2 + z (x - c)): one per ear and one, Branch, at an interval. The step is fourth-order Runge-Kutta, with more substeps for high notes and high c. Only the equations were taken from the literature.

This system turns round its middle at an almost even pace even when the size of its turns is chaotic. So the angle between the system and the note's own phase is measured every sample and the speed of the system's time is changed by its sine. That does not bend the path in any way: the figure stays exactly what the free system draws, only its clock follows the key. Leash is the strength of that pull. Above c = 8.5 the path begins to miss the middle, turns get lost and the pitch slips, so Edge ends at 7.8.

The sound is x, levelled for every c, folded by a sine whose depth is Bite, plus the rounded spikes of z. Folding makes turns that reach farther brighter, so chaos is heard as changing colour and not only as changing level. The two ears start a little apart. In a purr they fall together; in a storm they part by themselves, which is the stereo image, and Herd couples them again. Graft lets Branch shake c.

The picture is computed from the same code: 64 turns for each of 230 settings of Edge. The clear gaps in the storm (near 76 % and 89 %) are real: there the note settles into a repeating pattern of three or four turns. Wind carries notes through them.

The macros differ from the brief: Leash and Flare have places in the first row because they decide how the instrument behaves under the hands.

## Measured

| What | Target | Got |
|---|---|---|
@@
## Limits

- Edge is not a smooth ramp of roughness. It has gaps of order in the storm, and small moves near them change the sound a lot. This is the nature of the system.
- Chaos is seeded alike in every note, but any difference in touch, wind or timing leads elsewhere: two takes of the same part will not null if one knob moved.
- High keys turn chaos into hiss. Calm highs takes Edge back there; at zero nothing protects you.
- With Leash low the pitch strays by design, up to a semitone or more at full Edge.
- Only one family of chaos is used. It has one basic voice, a reed or throat; Bite, Cutoff and Branch vary it but do not turn it into something else.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None.
