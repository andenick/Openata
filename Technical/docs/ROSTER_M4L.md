# Max for Live roster

47 devices: 8 transformations and 7 generators for Live's clip view, 11 MIDI effects, 11 audio effects, 9 instruments and Bridge.

**All of them build, pass the validator and pass their tests in our own simulator. None has been opened in Max, in Live or on a Push.** What a person must check is in `../m4l/LIVE_TEST_CHECKLIST.md`, riskiest first.

"N n" is row n of section 7 in `Inputs/research/03_instruments_and_midi.md`, "E n" row n of section 5 in `02_effects.md`, "I n" row n of section 6 in `03`. Devices marked **Push** use only gen~, JavaScript and objects that come with Max, and have all controls in the parameter banks, so they are meant to work on Push 3 standalone. That is a design goal, not a result. MIDI Tools run in Live 12's clip view and not on Push standalone (01).

Devices ending in `_m` are smaller relatives of a plugin and carry its name with an M ("Clearing M"). Three MIDI effects have a name that differs from the slug: patternarp is Rungs, echoes is Ripple, strum is Rake.

## MIDI Tools (Live 12 clip view)

| Slug | Name | Kind | Brief | One line |
|---|---|---|---|---|
| pocket | Pocket | transformation | N4 | Humanise with pocket, swing and seeded variation |
| spokes | Spokes | generator | N7 | Euclidean lanes with independent lengths |
| doctor | Doctor | transformation | N2 | Finds and repairs overlaps, stuck notes, wide spans and off-scale notes |
| voicelead | Voicelead | transformation | N6 | Re-voices chords for the least movement |
| mutate | Mutation | transformation | N8 | Controlled variation around an anchor |
| motif | Motif | transformation | N9 | Invert, reverse, stretch and sequence by scale step |
| remap | Remap | transformation | N10 | Moves notes between scales, keeping their degree |
| ghost | Ghost | transformation | new | Adds drum ghost notes, flams and rolls where they fit |
| learner | Learner | transformation | N5 | Learns from the selected clip and writes more like it |
| progress | Progress | generator | N3 | Chord progressions with functional harmony |
| hook | Hook | generator | new | Melodies with question and answer phrases over the scale |
| acidline | Acidline | generator | N15 | 16th-note lines with slides and accents |
| automaton | Automaton | generator | N12 | Patterns from cellular automata |
| beatmap | Beatmap | generator | N17 | Drum patterns from an X/Y map of original rules |
| walker | Walker | generator | new | Walking bass that connects chord roots |

## MIDI effects (real time, **Push**)

| Slug | Name | Kind | Brief | One line |
|---|---|---|---|---|
| deja | Deja | effect | N1 | Random melody that can lock into a loop |
| condition | Condition | effect | N11 | Per-note chance, every-N and ratchets |
| patternarp | Rungs | effect | N13 | Arpeggiator with an editable pattern and polymeter |
| strum | Rake | effect | N18 | Strums chords with speed, curve and direction |
| hocket | Hocket | effect | N16 | Deals notes out by order, pitch or chance |
| onekey | One Key | effect | new | Plays in-scale chords from single notes, with voice leading |
| roots | Roots | effect | new | Holds and latches chords, adds bass and drones |
| echoes | Ripple | effect | new | MIDI echo with pitch steps, chance and velocity shape |
| dig | Dig | effect | new | Pad pressure plays repeats, swells, held notes or any controller |
| gridwork | Gridwork | effect | new | Step sequencer you play in, each step remembers its pressure; can use the Push pads |
| lens | Lens | effect | new | Hands in front of a webcam move eight parameters of the Set and play notes; needs Common Tone Camera |

Lens needs a computer: the camera program does not run on Push standalone. Whether Gridwork may take over the pads of a Push standalone is not known; its other functions do not need that.

## Audio effects (**Push**)

| Slug | Name | Kind | Brief | One line |
|---|---|---|---|---|
| ebb | Ebb | audio effect | E18 | Character delay with ducking |
| clearing_m | Clearing M | audio effect | E12 | Reverb with ducking and freeze |
| pump_m | Pump M | audio effect | E11 | Ducks on the beat or from the track itself, can leave the treble alone |
| ember_m | Ember M | audio effect | E16 | Saturator, level matched |
| cloud_m | Cloud M | audio effect | E14 | Granular freeze |
| keepsake_m | Keepsake M | audio effect | E6 | Lo-fi |
| steps_m | Steps M | audio effect | E1 | 16-step volume, filter and pan |
| spiral_m | Spiral M | audio effect | E26 | Phaser and barber-pole |
| sympathy_m | Sympathy M | audio effect | E27 | Resonating strings in a key and scale set on the device (it does not follow the Set's scale yet) |
| snap_m | Snap M | audio effect | E8 | Transient shaper |
| skew_m | Skew M | audio effect | E31 | Echo whose repeats keep shifting in hertz |

## Instruments (**Push**)

| Slug | Name | Kind | Brief | One line |
|---|---|---|---|---|
| hearth_m | Hearth M | instrument | I1 | String machine with a three-phase ensemble |
| nettle_m | Nettle M | instrument | I2 | Acid bass |
| tine_m | Electric Piano Lite | instrument | I19 | Electric piano: struck tine or reed with a movable pickup, pressure and slide per note |
| rudiment_m | Drum Kit Lite | instrument | new | Drum kit of eleven drums, or one drum for a pad of a Drum Rack |
| thud_m | Thud M | instrument | new | Kick and 808 |
| anvil_m | Anvil M | instrument | I4 | Struck strings and bars |
| hollow_m | Hollow M | instrument | I6 | Drone |
| bend_m | Bend M | instrument | I13 | Phase distortion |
| weather_m | Weather M | instrument | I8 | Weather textures |

## Utility

| Slug | Name | Kind | One line |
|---|---|---|---|
| bridge | Bridge | audio effect | Lets an agent read the Live Set and, if allowed, change it. Off by default, and off again each time a Set opens |

Bridge does not go through the `common-tone` program. Agents reach it through its own small program, `Outputs/max_for_live/agent/common-tone-live-mcp.js`, which needs Node.js on the computer. It does not run on Push standalone. Why it exists: `DECISIONS.md`, Agents.
