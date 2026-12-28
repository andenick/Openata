# Audio Repair: clicks, crackle, clipping and hum

**Status: planned, wave 11, team Repair.** Nothing of it exists. Short name `audio-repair`, effect, and a command for files. Reports call it Mend ([21](../../../Inputs/research/21_izotope_studio.md), 5.3).
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [proposal] our own number.

**In one sentence.** It takes four kinds of damage out of a recording, shows what it took, and leaves a clean sound alone.

## Why people love the idea

Repair tools save takes that would otherwise be lost. People complain about upgrade prices [snippet, report 21].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's own devices | None removes clicks or rebuilds clipped peaks [memory] |
| Free: [DeCrackle](https://www.airwindows.com/decrackle/) (MIT, its author calls it hard to balance), [UnClip](https://bedroomproducersblog.com/2026/09/29/leit-audio-unclip/) (clipping only) [snippet] | Each does one job. Ours does four in the right order, shows the removed part and counts what it changed |
| Paid suites, one listed at 69 dollars, the large ones at several hundred [snippet] | They are ahead, above all with speech and noise. **We do not try to match them** |
| Our Max clip tool Note Repair | That repairs notes, this repairs sound |

**If UnClip and DeCrackle in a Rack are already enough for the owner's own damaged files, build only the hum part and the file command.**

## Signal path

```
in -> hum -> clicks -> crackle -> clipping -> soft ceiling -> out
       each stage hands what it took away to "Listen: removed"
```

1. **Hum.** A slow phase lock follows the mains tone, 45 to 65 Hz. Each harmonic up to 8 kHz is measured as a slowly changing sine and subtracted. No notches: one of Q 30 at 1 kHz is 33 Hz wide and takes music with it.
2. **Clicks.** Linear prediction, order 32. A sample is suspect when its error is over 8 times the local median within 12 ms either way. **Two guards:** a twin 2.5 to 15 ms away is the pulse of a voice and stays; a rise that is followed by energy for more than 6 ms is a hit and stays.
3. **Rebuild.** The marked samples are solved by least squares from the sound on both sides. Longest repair 6 ms.
4. **Crackle.** The same with a two-sided error and a lower threshold, in windows of 46 ms.
5. **Clipping.** Flat tops are found from the histogram of levels and rebuilt with the same solver, never below the cut.

Delay: Quick 12 ms, Full 60 ms, told to the program.

**The file command** (`openata repair take.wav`) uses slower, better methods: repeated prediction after Janssen and others (1986) and a sparse rebuild (A-SPADE, 2015). It prints a plan with the numbers it found, writes a new file beside the old one and **never overwrites**. Agents use it through the existing render path.

## Controls: 16 in two pages

| Page | Contents |
|---|---|
| 1 | **Clicks, Crackle, Clipping, Hum, Longest repair, Care, Listen, Output** |
| 2 | Quality (Quick, Full), Hum pitch (Follow, 50, 60), Hum overtones, Click size, Clip level (Find, by hand), Ceiling, Low limit, High limit |

Care protects hits and voice pulses. Listen: Repaired, Removed. All four amounts start at 0, except in the presets.

## Pressure and slide

Through the Max device Pad Pressure: press where it hurts, and sensitivity rises while you hold. Recorded as a move it repairs only the damaged bars. Slide sets the longest repair. Turned round it is an effect: Listen on Removed with drums gives a rhythm of ticks.

## Picture

The sound is a piece of cloth that slides past. Damage is a hole, a repair is a darn in a second colour. A counter says how many per minute and how much of the song was touched. The question: *what did it change?*

## Targets

**The first line decides everything.**

| What | Target |
|---|---|
| **Clean music at the default of every preset**: 60 pieces of free recordings, drums, synths, voices, guitars | identical in 99 % of blocks; at most one false repair a minute; residue below -60 dB of the sound |
| Clicks at five times the level of speech | error at least 25 dB lower live, 30 dB in the file command |
| Crackle, 200 a second, on speech and on a held piano chord | 28 dB SDR |
| Clipped down to 7 dB SDR | 12 dB better live, 16 dB in the file command |
| Hum with ten harmonics | 40 dB lower; a note 3 Hz beside a harmonic changes by under 0.5 dB |
| All amounts 0 | identical to the delayed input |
| Load | 5 % of a core on ordinary music, 25 % worst block. What does not fit into the budget stays unrepaired **and is counted** |

Numbers from a public comparison (31.4 dB for clicks, 32.8 for crackle, 16.7 for clipping, by the author of an open project) are goals, not a like-for-like race: he set the competing product by hand [read, report 21]. Leave out his speech scores, which belong to noise removal.

**The test set** is made by us from free recordings with damage added by script, so the true answer is known. It lies in `Inputs`, with a licence per file, and is not shipped.

## Presets: eight

Old record, light · Old record, worn · Guitar with hum · One bad cable · Clipped voice · Clipped drums · Mouth clicks · Only show me.

## Rights

Methods are published. An MIT-licensed project exists; its code may be studied and is then credited in `NOTICE.md`. No patent was searched for the hum follower: look before the release. No trained model.

## Needs first

The solver and the evaluator's test "damage to clean sound" (wave 9).

## Test first, and when to stop

1. The detector alone, two days, over the 60 clean pieces. If the guards cannot reach one false repair a minute, ship Hum and Clipping and leave the clicks to the file command.
2. The owner's own damaged files, three or more. If none exist, this tool waits.

## Later

Straightening old tape. Noise and room are another matter: see the bench in [HYPERPLAN.md](../HYPERPLAN.md), 4.12.

## Name

"Audio Repair" is what shops call the whole group. No single product with this name was found in two searches on 28 December 2026. No register was opened.
