# How the plugins are judged

`ct-evaluate` measures every plugin for five things: quality, consistency, usefulness, accuracy of simulation and accuracy of modulation. The method, its sources and the trials behind it are in `Inputs/research/22_evaluation_method.md`; this page says what the numbers mean, what they should be, and what they cannot tell.

**These numbers can throw a sound out. They never say that a sound is good.** Only listening does, and for that there is a [listening kit](#listening).

What must be true of *every* plugin (no broken numbers, presets load, names fit, load under a limit) is tested elsewhere, by `ct_test::standard`. Nothing of that is repeated here.

## Using it

```
cargo run --profile tools -p ct-evaluate -- tine
```

One plugin takes about a minute of processor time. The answer is a card: failures first, then the rest, then a table of all knobs. The result also goes into the table.

| Command | Does |
|---|---|
| `ct-evaluate tine drawbar` | one or more plugins |
| `ct-evaluate tine --print` | the same without touching the table, while you work |
| `ct-evaluate engine` | the shared movers, note timing and glides |
| `ct-evaluate all` | everything; with `--missing` only what is not in the table yet |
| `ct-evaluate summary` | writes the summary again from the table |
| `ct-evaluate targets` | every test with target and source |
| `--thorough` | 256 random settings instead of 64, and knobs in 20 moves even if the plugin is heavy |

Results are in `Outputs/evaluation`: `evaluation.csv` (one line per plugin and test, each with the time it was measured and the time the program was built, so you can see whether a repair is already in it), `SUMMARY.md`, and `cards/`, one readable page per plugin.

Results say `pass`, `fail`, `info` (worth knowing, no limit) or `skip` (does not apply or could not be measured; the note says why). A skip is an open question, not a pass. Letters count failed tests per theme: A none, B one, C two or three, D more. There is no total, because perfect timing does not make up for silence.

A target is changed only in `src/limits.rs`, with a reason, and never to make a plugin pass. Most targets are our own proposals; the table says which.

## Audible steps

Many results are in *steps*. One step is about the smallest change a listener notices:

| Part | One step | Source |
|---|---|---|
| Loudness | 1 LU | report 22, 2.1 |
| Brightness (centre of the spectrum) | 0.064 octave, 4.5 % | report 22, 2.1 |
| Pitch | 5 cents | report 22, 2.1; between 3 at the top and 17 in the bass for plain tones |
| Decay, release | 25 % longer or shorter | report 22, 2.1 |
| Attack, from 20 to 3 dB under the top | 25 % and 5 ms | our proposal, no limit found |
| Width | 5 % more or less side | our proposal |
| Wobble | tremolo, swinging from side to side, or vibrato 20 % deeper and 0.5 dB, 1 dB or 3 cents (rms) more, in one of four ranges of speed from 2 to 40 Hz | our proposal |
| Timbre | 1 dB mean difference of a picture with ear-like bands | our trial, report 22, 2.2, repeated in `tests/measures.rs` |
| One band | 3 dB in one band for a fifth of a second, at equal level; 25 dB under the loudest band counts as hidden | our proposal. Without it one overtone that comes and goes reads as nothing, because the mean over all bands dilutes it |

The distance of two sounds is their **largest** part, not a sum, so that one plain change is not hidden by seven that stay the same. Slow differences in level are taken out of the timbre, because attack, decay and release count them.

Many sounds never come out twice the same: free oscillators, drift, noise. So each sound is first compared with itself, started a moment later. That difference is taken off everything else. For the travel of a knob it is what a tiny move of that knob changes, since both places are played at the very same moment. The price: in a sound that moves a lot by itself, such as an organ through a turning speaker, a small effect of a knob disappears. That is why twins must be alike in all, not only beyond their own movement.

## Quality

| Test | What it means | What it cannot tell |
|---|---|---|
| Q1, Q1x False tones | Digital sound folds back whatever is too high, as tones that belong to no note. The plugin is played at 48 and at 192 kHz; lines that exist only at 48 are false. A plugin that would miss the target is played again from other starts, and only lines count that stay in their place and are missing at 96 kHz too, so that the voices of a chorus or a turning speaker are not taken for faults. Eight keys, or three sines for effects. Q1x turns every drive to full | Lines within 5 cents of a true one, and all of them under a noisy sound. A plugin that makes another sound at 192 kHz is not judged by those tones; the note counts them (over 1 dB louder or softer). Smaller differences of that kind still read as false tones, so look at the frequency in the note. It cannot know that grit is wanted, as in a bit crusher or an old sampler |
| Q2, Q2r Noise | Hiss with nothing playing, and what is left after the last note or tail. If the plugin has a knob for hiss, crackle or hum, it is turned down first | Whether a hiss that is left is charming |
| Q3, Q3c, M3 Clicks from knobs | Loudest millisecond above 6 kHz while a knob jumps, against the peak of the sound. A 6 dB jump without any smoothing reads -27, our normal glide -83. M3 does the same with built-in steps | Thumps below 6 kHz. Under a bright sound it says "could not be judged" |
| Q4, Q4s Clicks from notes | The same when a key is let go, struck again after 5, 20 and 100 ms, or loses its voice | A short release is meant to be short: if it fails only "with Release at its shortest", listen first |
| Q4a Rise time | How quickly the default sound speaks | |
| Q5, Q5p, Q5h Level | One note, the loudest preset, and four pads pressed to the end | |
| Q6 Offset | Constant shift that eats headroom and clicks when a clip is cut | A very slow wobble looks like an offset |
| Q7, Q7m Delay | What the host is told against what is measured, at three sample rates and for every switch that changes it. Q7m: dry and wet apart, which combs | Not possible where the output is unlike the input, such as a pure reverb without Mix |
| Q8 Sample rates | Loudness, brightness and decay at 44.1, 96 and 192 kHz against 48, for the default sound and two presets. Pitch from the default sound without vibrato, drift and beating, for effects from a sine of 997 Hz | Sounds that vary by themselves are left out and counted in the note: the difference must be over twice as large as between four starts of the same sound |
| Q9, Q9o Block sizes | Blocks of 32, 64 and 512 must give the very same samples as 256. Odd sizes may differ by less than one step, because movers are worked out per block | |
| Q10 Broken numbers, load | Counted over everything played here. Load is the processor time of the quickest of several runs | Q10w is a single slowest block, on a machine that does other things too |

## Consistency

| Test | What it means | What it cannot tell |
|---|---|---|
| C1 Words | A knob name must mean the same quantity everywhere. The dictionary is `words.txt` in the crate: name, quantity, direction, meaning, and exceptions with a reason | Only names in the dictionary. It is a proposal made from what most plugins do today |
| C2, C2m Loudness of presets | Share within 3 LU of the plugin's own median, and the median itself for instruments. Each preset plays the phrase of its use: chords, a held chord, a bass line, a beat | For effects the loudness of the effect on one piece of test music |
| C3 Choices | Difference in loudness between the entries of one list; for correction tools information only. Lists of filters are left out, because a high-pass is not meant to be as loud as a low-pass | |
| C4 Knob travel | Each knob is moved from end to end in ten moves, and once more in the middle of the two where most happens (20 moves for plugins that cost next to nothing, or with `--thorough`). *Dead*: under 3 audible steps in all, at the default sound and in the two presets that use it most. *Dead travel*: more than 40 % of the way without one step. *Leap*: over 35 % of the change in a twentieth of the way. *Back*: level or brightness turns round by more than 3 steps. The card lists every knob | A knob that only works together with another one, and never in a preset, looks dead. So do knobs that need something nobody does here: switching a speaker's speed while a note sounds, another tempo, a camera, a scale that only matters while a hand slides, or a picture and not the sound, as in an analyser. Effects hear music, and where that shows nothing a held buzz; a kick plays into the sidechain; drums are tried with the whole kit |
| C5 First impression | Loudness, time until heard, and dead knobs among the first eight. Effects: not louder than bypass, and audible as they open | A correction tool may open neutral; that is reported and not failed |
| C6 Directions | Cutoff up is brighter, Decay up is longer, Width up is wider, and so on, as the dictionary says | |

## Usefulness

| Test | What it means | What it cannot tell |
|---|---|---|
| U1 Twins | Presets that differ from another one by under 3 steps at equal loudness, played with the same phrase; instruments also with pressure and slide. For correction tools (tone, dynamics, utility) it is information only, because their presets are meant for different material | Presets that differ only in movement slower than 2.5 s, at another tempo, on other material, or only after the first two seconds, such as a fill on every fourth bar. Pairs that only a camera, a wheel or (for effects) a played note tells apart are left out and counted. So are pairs of moving sounds that differ from themselves as much as from each other, because nothing here can decide them Nothing is compared between plugins yet |
| U2 Random settings | 64 settings spread over all knobs, output knobs left alone: silent, too loud, alike | Whether the rest is any good |
| U3 Keys and touch | Octaves with even level and right pitch; soft against hard | A sound can be meant for the bass only, and an organ is not meant to answer how hard a key is struck. A key whose pitch cannot be read neither counts nor breaks the run |
| U4 Hand | What full pressure and full slide change in the default sound, and whether pressing turns back half way. Slide is tried while the note is held and as it is struck, and the larger counts | Whether it feels right |
| U5 In a mix | The sound lies 6 LU under drums, bass and chords made of plain waves. If under a quarter of its own loud cells stick out, it is called hidden. Drums are left out, because the backing has its own. Also what is lost in mono, and whether the bass is the same left and right | One backing, one level. A pad may be meant to hide. Two channels that have nothing in common lose exactly 3 dB in mono, so a very wide sound sits right on that limit |
| U6 Life | Held pads must change over eight bars by two steps; drums are left out. U6r: how much eight equal notes differ, for information | |

## Accuracy of simulation

A model is right when its laws are right: where partials sit, how fast they fade, how that changes with key and force. A test exists only where a number exists **outside this project**. All others say `skip`, and their notes keep their own claims.

| Test | Plugins | Reference |
|---|---|---|
| S1 Bodies | Anvil, Bowl | Ideal membrane, 5 cents; tuned bar 1 : 4 : 10 and church bell, 1 %; bowls grow with the square of the wave number |
| S2 Strings | Zither, Anvil | n f0 √(1 + B n²) within 3 cents; the fifth partial missing when plucked at a fifth |
| S3 Voice | Vowel | Its own vowel table within 3 and 2 %, for a throat of 17.5 cm; the plugin gives low keys a longer one on purpose, and that is taken off. Proves that it hits its table, not that the table is "the" vowel; speakers differ by 7 to 16 % |
| S7 Organ | Drawbar | Published gears, 0.05 cent. The tooth counts are partly from memory |
| S8 Speaker | Whirl | Speeds within 5 %, run-up within 25 % |
| S9 Electric piano | Tine | Ratios 7.3, 20.3 and 4.5, and ring times, measured from openly licensed recordings in report 11 |
| S10 Kick | Thud, Rudiment | 49.4 Hz at rest; units differ by 10 % |
| S11 Rooms | Clearing, Places | Decay as shown on the knob, 5 % |
| S12 Tape | Reel | Speed error not below that of a studio machine; several lines, not one sine |
| S13 Compressor | Squeeze | Curve within 0.25 dB, attack within 10 %, release within 15 % |

It cannot tell whether a plugin sounds like the thing. No recording is compared yet: report 22, 6.2 and 6.3, says how and with which sets.

## Accuracy of modulation

The movers are shared, so they are measured once (`ct-evaluate engine`) on a test plugin whose output *is* its knob: speed, shape and lateness of LFOs, bar lines after ten minutes, notes on step boundaries, glides, depth, and how quickly knobs and pressure arrive. Per plugin: M4 where a note really starts, M6 bends of a fifth and an octave and a fifth, both ways, with vibrato, drift and beating turned off (skipped where the pitch of the same note wanders by more than the target), M6n whether pressing one note changes another (shared rooms and drives turned down; skipped where breath or strokes of the pressed voice cover the answer), M3 clicks from steps.

Not measured: tempo ramps, loops and jumps of the song position, and anything between the engine and the host, such as automation joined to groups of 16 samples. That needs a small host around the test plugin.

## Listening

```
ct-evaluate listen                       about a quarter of an hour
ct-evaluate listen --plugins tine,wand   only some
ct-evaluate score "Outputs/audio/listen 2027-01-05 123"
```

The folder it makes is left out of Git. It holds numbered sounds without names, all equally loud to 0.2 LU, and `START.html`, which works in any browser without internet: space plays, 1, 2 and 3 answer. At the end it saves `answers.csv`. The key to the numbers is in `sealed/`; do not open it before.

| Part | Question |
|---|---|
| Warm-up | set the volume, then leave it |
| 12 pairs | without or with pressure: "Which one is played by a person?" |
| 28 sounds | keep, maybe or drop. Six come twice, one or two are traps |
| 4 pairs in a song | the same bed with one or another preset |

`score` first says whether the answers of that day can be trusted: five of the six repeats must agree and the traps must be seen through. If not, that says nothing about the listener; do it another day. A pair question is decided at about 10 of 12 for one side. Below that it could be chance.

To compare before and after a change: `ct-evaluate render <folder>` now, and `ct-evaluate listen --old <folder>` later. A sound everybody kept serves as second trap with `--good "tine/Name of the preset"`.

## How we know that the measurements are right

Each is tried on a signal whose answer is known (`tests/measures.rs`): a sine of known loudness, a decay of 0.8 s, a tremolo, a swing from side to side and a vibrato of known depth, one overtone 10 dB up for 0.3 s, the same change hidden under a loud neighbour, one false line of known size, a wandering line that must not count, a delay of 9,999 samples, a stiff string calculated by hand, a slide through three resonances by a singer who evens out the level. The click table and the table of audible differences in report 22 are repeated with this code. Then the whole course runs over two small plugins that are sound and two twins with faults built in, among them no glide, a hidden delay, twin presets, a dead knob, a late note and pressure that leaks into other notes (`tests/broken.rs`). The sound ones must pass and the broken ones must fail. The listening kit is tried on answers made up in advance: a steady listener, a guessing one, and one who misses a trap (`tests/listening.rs`).

What this does not prove: a rule can be measured rightly and still be the wrong rule. When a card and your ears disagree, believe your ears and look for the reason, first in the evaluator.

## When plugins are renamed or merged

The exceptions in `words.txt` and the references in `src/reference.rs` are tied to the short name of the plugin. After a rename they must follow, or the simulation tests of that plugin silently say `skip`.

## Every test with its target

`ct-evaluate targets` prints this. "Proposal" means our own choice.

### Quality

| Test | What | Target | Source |
|---|---|---|---|
| Q1 | False tones from digital fold-back, default sound, worst note | at most -60 dB | Report 22, Q1: proposal |
| Q1x | The same with every drive knob at full | at most -48 dB | Report 22, Q1: proposal |
| Q2 | Noise with nothing playing | at most -100 dBFS A | Report 22, Q2: proposal; 16-bit audio lies near -98 |
| Q2r | What is left after the last note or the tail | at most -90 dBFS A | Report 22, Q2: proposal |
| Q3 | Loudest click when a knob jumps | at most -60 dB | Report 22, 3.1: measured there, about the edge of hearing |
| Q3c | Loudest click when a switch or choice changes | at most -45 dB | Report 22, Q3: proposal |
| Q4 | Click when a note is released | at most -60 dB | Report 22, 3.1 |
| Q4s | Click when a note is struck again or its voice is taken over | at most -60 dB | Report 22, 3.1 |
| Q4a | Rise time of the default sound | none | No published limit found |
| Q5 | One note of the default sound, peak | -18 to -9 dBFS | Plugin guide |
| Q5p | Loudest preset, true peak | at most 4 dBTP | Plugin guide; report 22, Q5 |
| Q5h | Four pads struck, pressed and slid to the end, loudest preset | at most 6 dBFS | Shared test battery |
| Q6 | Constant offset of the worst preset | at most -60 dBFS | Report 22, Q6: proposal |
| Q7 | Reported delay against the real one, worst case | at most 0 samples | Hosts shift by whole samples (CLAP headers, read in report 22) |
| Q7m | Dry and wet apart at Mix 50 % | at most 0.5 samples | Report 22, Q7: a shift is heard as a comb |
| Q8l | Loudness at 44.1, 96 and 192 kHz against 48 | at most 0.3 LU | One audible step, report 22, 2.1 |
| Q8b | Brightness at the other sample rates | at most 0.06 octaves | One audible step, report 22, 2.1 |
| Q8p | Pitch at the other sample rates | at most 1 cents | Report 22, 2.1 |
| Q8d | Decay at the other sample rates | at most 5 % | Report 22, Q8 |
| Q9 | Blocks of 32, 64, 512 against 256: difference | at most -120 dBFS | Report 22, Q9: proposal |
| Q9o | Blocks of 1, 100, 441: audible steps apart | at most 1 steps | Report 22, Q9: proposal |
| Q10 | Broken numbers in everything rendered here | at most 0 times | Shared test battery |
| Q10w | Slowest block of 64 samples, share of its time | at most 100 % | Shared test battery |
| Q10l | Mean load of one core | at most 15 % | Plugin guide |

### Consistency

| Test | What | Target | Source |
|---|---|---|---|
| C1 | Knob names used with another unit than in the dictionary | at most 0 names | Report 22, C1: proposal |
| C2 | Presets within 3 LU of the plugin's median | at least 90 % | Report 22, C2: proposal |
| C2m | Instrument: median loudness of its presets | -21 to -17 LUFS | Report 22, C2 and C5: proposal |
| C3 | Loudness between the entries of one choice | at most 2 LU | Report 22, C3: proposal |
| C4d | Knobs that do nothing audible (under 3 steps) | at most 0 knobs | Report 22, 4.3: proposal |
| C4p | Knobs with more than 40 % of dead travel | at most 0 knobs | Report 22, 4.3: proposal |
| C4l | Knobs that do over 35 % of their work in one twentieth of the way | at most 0 knobs | Report 22, 4.3: proposal |
| C4b | Knobs whose level or brightness turns back | at most 0 knobs | Report 22, 4.3: proposal |
| C5 | Instrument: loudness of the default sound | -22 to -16 LUFS | Report 22, C5: proposal |
| C5e | Effect: louder than bypass as it opens | at most 1 LU | Report 22, C5: proposal |
| C5s | Effect: audible as it opens | at least 3 steps | Report 22, C5: proposal; correction tools may start neutral |
| C5t | Time until the default sound is heard | at most 100 ms | Report 22, C5: proposal |
| C5m | First eight knobs that do nothing audible | at most 0 knobs | Report 22, C5: proposal |
| C6 | Knobs that move the sound the other way than their name says | at most 0 knobs | Report 22, C6: proposal |

### Usefulness

| Test | What | Target | Source |
|---|---|---|---|
| U1 | Presets that sound like another one of this plugin | at most 0 % | Report 22, U1: 3 steps beyond its own spread |
| U2s | Random settings that are silent | at most 2 % | Report 22, U2: proposal |
| U2l | Random settings above +6 dBFS | at most 0 % | Report 22, U2: proposal |
| U2c | Random settings that sound like another | at most 10 % | Report 22, U2: proposal |
| U3k | Octaves with even level and right pitch | at least 4 octaves | Report 22, U3: proposal |
| U3v | Soft against hard touch, 1 = 6 dB or 0.15 octave | at least 1 times | Report 22, U3: proposal |
| U4p | What pressing changes | at least 4 steps | Report 22, U4: proposal |
| U4s | What sliding changes | at least 4 steps | Report 22, U4: proposal |
| U4b | Pressing turns back on its way | at most 3 steps | Report 22, U4: proposal |
| U5 | Presets that a plain backing hides | at most 10 % | Report 22, U5: under a quarter of its own cells; no source found |
| U5m | Presets that lose over 3 dB in mono | at most 0 % | Report 22, U5: proposal |
| U5c | Presets whose bass is unlike left and right | at most 0 % | Report 22, U5: correlation above 0.9 below 120 Hz |
| U6 | Held pads that stand still for eight bars | at most 0 sounds | Report 22, U6: proposal, under 2 steps |
| U6r | Difference between eight equal notes | none | Report 22, U6 |

### Simulation

| Test | What | Target | Source |
|---|---|---|---|
| S | Against the reference named in the note | none | See the note |

### Modulation

| Test | What | Target | Source |
|---|---|---|---|
| M3 | Loudest click when built-in steps jump a knob, glide 0 | at most -45 dB | Report 22, M3: proposal |
| M4 | Note start against its place in the block | at most 0 samples | Our own design rule |
| M6 | Pitch bend, 7 and 19 half tones each way | at most 2 cents | Report 22, M6 |
| M6n | Pressing one of two notes: change of the other | at most -80 dB | Report 22, M6: proposal |
| M1r | LFO speed | at most 0.01 % off | Report 22, M1 |
| M1s | LFO shape against its formula, away from edges | at most 1 % of depth | Report 22, M1 |
| M1d | Movement arrives late by | at most 1 ms | Report 22, M2: 1 ms |
| M2 | Worst bar line after ten minutes in time | at most 1 ms | Report 22, M2: 6 ms is audible |
| M3w | Notes on a grid line that get another step's value | at most 0 % | Report 22, M3 |
| M3g | Glide between steps against what is shown | at most 5 % of a step | Report 22, M3 |
| M5t | A knob jump is 90 % there after | 26 to 30 ms | Report 22, M5: 12 ms time constant |
| M6p | Half of a pressure jump after | 4 to 8 ms | Report 22, M6: 8 ms time constant |
| M8 | Depth that arrives against depth as set | at most 2 % of travel | Report 22, M8: a change of 10 % is heard |

## What should move elsewhere later

- `Profile`, `Steps` and the mel picture to `ct-analysis`, so that agents can say "2 steps brighter" about any recording.
- `Splash` (clicks), `false_tones` and `delay` to `ct-dsp::measure`, next to the other readers. Several plugins have their own click test.
- The delay test (Q7) and block sizes (Q9) to `ct_test::standard`: they are quick and have clear answers.
- `words.txt` to `ct-core`, so that a new plugin is checked against it when it is written.
