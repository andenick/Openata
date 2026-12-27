# Max for Live roster

"N n" is row n of section 7 in `Inputs/research/03_instruments_and_midi.md`, "E n" row n of section 5 in `02_effects.md`, "I n" row n of section 6 in `03`. Devices marked **Push** must work on Push 3 standalone: no externals, no files, gen~ and JavaScript only, all controls as banked parameters. MIDI Tools run in Live 12's clip view and not on Push standalone (01).

Devices ending in `_m` are smaller relatives of a plugin and carry its name with an M ("Clearing M").

## MIDI Tools (Live 12 clip view)

| Slug | Kind | Brief | One line |
|---|---|---|---|
| pocket | transformation | done (N4) | Humanise with pocket, swing and seeded variation |
| spokes | generator | done (N7) | Euclidean lanes with independent lengths |
| doctor | transformation | N2 | Finds and repairs overlaps, stuck notes, wide spans and off-scale notes |
| voicelead | transformation | N6 | Re-voices chords for the least movement |
| mutate | transformation | N8 | Controlled variation around an anchor |
| motif | transformation | N9 | Invert, reverse, stretch and sequence by scale step |
| remap | transformation | N10 | Moves notes between scales, keeping their degree |
| ghost | transformation | new | Adds drum ghost notes, flams and rolls where they fit |
| learner | transformation | N5 | Learns from the selected clip and writes more like it |
| progress | generator | N3 | Chord progressions with functional harmony |
| hook | generator | new | Melodies with question and answer phrases over the scale |
| acidline | generator | N15 | 16th-note lines with slides and accents |
| automaton | generator | N12 | Patterns from cellular automata |
| beatmap | generator | N17 | Drum patterns from an X/Y map of original rules |
| walker | generator | new | Walking bass that connects chord roots |

## MIDI effects (real time, **Push**)

| Slug | Brief | One line |
|---|---|---|
| deja | N1 | Random melody that can lock into a loop |
| condition | N11 | Per-note chance, every-N and ratchets |
| patternarp | N13 | Arpeggiator with an editable pattern and polymeter |
| strum | N18 | Strums chords with speed, curve and direction |
| hocket | N16 | Deals notes out by order, pitch or chance |
| onekey | new | Plays in-scale chords from single notes, with voice leading |
| roots | new | Holds and latches chords, adds bass and drones |
| echoes | new | MIDI echo with pitch steps, chance and velocity shape |

## Audio effects (**Push**)

| Slug | Brief | One line |
|---|---|---|
| ebb | done (E18) | Character delay with ducking |
| clearing_m | E12 | Reverb with ducking and freeze |
| pump_m | E11 | One-knob ducker on the beat or from the track itself |
| ember_m | E16 | Saturator, level matched |
| cloud_m | E14 | Granular freeze |
| keepsake_m | E6 | Lo-fi |
| steps_m | E1 | 16-step volume, filter and pan |
| spiral_m | E26 | Phaser and barber-pole |
| sympathy_m | E27 | Resonators in the Set's scale |
| snap_m | E8 | Transient shaper |
| skew_m | E31 | Frequency shifter in a loop |

## Instruments (**Push**)

| Slug | Brief | One line |
|---|---|---|
| hearth_m | I1 | String machine |
| nettle_m | I2 | Acid bass |
| thud_m | new | Kick and 808 |
| anvil_m | I4 | Struck strings and bars |
| hollow_m | I6 | Drone |
| bend_m | I13 | Phase distortion |
| weather_m | I8 | Weather textures |

## Utility

| Slug | Kind | One line |
|---|---|---|
| bridge | audio effect | Lets an agent read the Live Set (tracks, clips, scale, devices) through `common-tone`, only while switched on |
