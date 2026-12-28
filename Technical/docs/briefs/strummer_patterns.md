# Strummer: a hand and a grid

**Status: planned, wave 9, team Max. An addition to the Max for Live device Strummer.** Nothing of the addition exists. Strummer (today `rake`, folder `m4l/devices/strum`) does: it strums a chord once, from keys, or in an even rhythm of up to eight strokes. Reports call the idea Accomplice ([19](../../../Inputs/research/19_komplete_sampled.md), 7.1).
Marks: [read] source opened, [snippet] search result only, [calc] worked out, [proposal] our own number. Nobody has listened, and Strummer has never been opened in Live.

**In one sentence.** You hold a chord, and a hand with six strings plays your pattern on it: only shapes a hand can reach, in the metre you need, and it stops when you stop.

## Why people love the idea

A chord becomes a part. The complaints are plain: not enough patterns, no 6/8, no way to change a stroke, "how do you stop it?" [snippet, report 19].

## What it is not

**It is a player, not a guitar.** We have no strummed steel guitar and make none by calculation. It drives any guitar you own, recorded or not, and our Plucked Strings. This sentence stands in the device's help.

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Strum tool and the Expressive Chords pack | Notes are rewritten in the clip or spread once [snippet]. Here a held chord is played on |
| [Strum](https://cdm.link/2021/01/strum-is-a-mesmerizing-new-take-on-arpeggiators-and-performance-max-for-live/) (Max for Live, 10 dollars), a free guitar device of 2017 [snippet] | Not known to have a hand that knows frets, or a stop you choose. Look at both first |
| Strummer today, Play on "Pattern" | Even strokes, one rate, no metre but the bar's, no single string |
| Paid guitars with a player inside | They have the sound. We never claim that |

## Signal path, notes only

```
held notes -> chord reader (15 ms) -> hand: strings, frets, fingers -> grid -> feel -> notes out
                                                                        ^ drawn, or one of ours; can be written to a clip
```

- **Play gets a fourth choice, "Grid",** beside Once, Pattern and Keys.
- **Hand.** Six strings, frets 0 to 15. At most four choices per string make 4,096 shapes [calc]; all are tried. Rules: four frets of stretch, four fingers, one barre, bass note lowest. Cost: movement from the last shape, missing notes, muddy low thirds. Hands: **guitar, then bass, then ukulele.** Hand drums belong to the rhythm work ([29](../../../Inputs/research/29_rhythm_theory_and_tools.md), part C) and are not here.
- **Grid.** Strings by steps, 2 to 15 beats, straight or triplet per beat. A cell holds up or down, strength, length, mute, chance. It says "third string" or "root", never a fixed pitch.
- **Feel.** Spread of a stroke 5 to 60 ms; small differences that follow the bar.
- **Stop is part of the pattern:** at the next stroke, ring out, or damp.

## Controls

New first eight when Play is on Grid: **Busy, Swing, Sweep, Strength, Position, Damp, Loose, Fill.** Sweep, Swing and Loose are the knobs of today. Grid and hand are saved with the Set.

## Pressure and slide

Pressure is how hard the hand plays: stronger strokes first, then ghost strokes. Slide goes from damped to open strings. Both come from the finger that holds the chord and work on Push without a computer, if the script engine runs there: to be tested.

## Picture

The hand itself: lines for the strings, a warm shadow where the fingers lie, and each stroke crosses them at the speed you hear. You draw on the same lines.

## Targets

| What | Target |
|---|---|
| 5,000 random chords | every shape obeys the finger rules |
| 1,000 chord changes, stops and bypasses | no hanging note |
| A new chord | heard at the next step, a sixteenth later at most |
| 3/4, 4/4, 5/4, 6/8, 7/8, 12/8 and one mixed bar | our own patterns for each |
| Timing in Live | within 2 ms of the grid. Unknown until measured |
| Written to a clip | the same notes, one by one |
| Three musicians | stop it, change the metre and change one stroke within a minute, without help |

## Presets: sixteen patterns, all written by us

Four in 4/4, three in 6/8, two in 3/4, one each in 5/4, 7/8 and 12/8, two bass lines, one of muted strings, one that only marks the changes. **Never transcribed from a product or a recording.** Patterns with a tradition behind them come from the rhythm work, with their sources.

## Needs first

The day with Live: how Max behaves on Push alone, and whether a channel per string arrives. The swing law of wave 9, so all devices swing alike.

## Test first, and when to stop

1. Chord reader and guitar hand, twelve patterns, **driving a guitar the owner already has.** If a borrowed guitar does not come alive, no hand of ours will help: stop.
2. The bass hand only after the guitar hand is used for a week.

## Name

It keeps the name Strummer. "Grid" is a choice in a list.
