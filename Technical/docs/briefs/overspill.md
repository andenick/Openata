# Overspill: the dub desk

**Status: planned, wave 5, only if step 3 of Gate A works.** Nothing of it exists. Report 13 calls it Throw. Slug `overspill`, effect, family Space.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [judgement] or [proposal] our own number.

**In one sentence.** You decide which hits fall into the echo, and then you play what happens to them.

## Why people love the original

After three-head tape echoes and the desks of the Jamaican studios (study only, 13 §3.1 and §5.2). The engineer opened a send for one snare, let it repeat into itself, and cut its bass away in steps while the tape was still turning [snippet](https://bassculture.substack.com/p/the-heart-of-dub-filter-sweeps-and).

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Echo and Delay | Good echoes. The throw is a send you must automate, and the stepped low cut inside the loop, the motor and a spring that shakes with the repeats are missing [memory] |
| Our Orchard | Stands still and shows a rhythm. This one is played. **Everything without the throw is an extension of Orchard, not a plugin** |
| Our Max device Ebb | Lighter, for a Push without a computer. It gets the throw in wave 3 if the owner plays that way |
| Free tape echoes | Not searched for this brief. The team does that first |

**The sound alone does not justify a new plugin.** The gesture does. So the gesture is proved first.

## Signal path

```
in -> throw -+-> preamp -> tape, 3 heads -> head switch -> low cut -> tone -> limiter -+-> out
             |      ^                                                                  |
             |      +------------------- feedback, 0 to 140 % -------------------------+
             +-> spring (fed by the throw, by the echoes, or both) --------------------> out
```

- **Throw:** off, nothing enters. Held, the input enters through a 3 ms ramp. The echoes already running go on by themselves.
- **Heads** at 1 : 2 : 3, the first from 69 to 177 ms [snippet, 13 S31], the knob goes on to 350 ms. In sync, the farthest active head meets the chosen note length.
- **Motor** with inertia, 0.05 to 1.5 s. Stop lets it run down, Nudge pushes it by 5 %.
- **Low cut:** 18 dB per octave in ten steps from 70 Hz to 7.5 kHz [snippet](https://www.soundonsound.com/news/audio-merge-ktbk-passive-filter), inside the loop.
- **Spring:** a live one. The spring in Places is a stored response and cannot be kicked or fed back.

## Parameters: 32 in four pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Throw, Feedback, Low cut, Heads, Spring, Wear, Time, Mix |
| 2 Throw, Motor | Throw by, Only above, Sync, Note length, Motor, Stop, Nudge, Level |
| 3 Tape, Spring | Tone, Low cut place, Spring feed, Spring tone, Spring length, Wobble, Drive, Treble loss |
| 4 Heads, Pads | Head 1 level, Head 2 level, Head 3 level, Spread, Pad throws, Pad pressure, Pad slide, Pad time |

Heads holds 1, 2, 3, 1+2, 2+3, 1+3, all, and one spare entry. Throw by holds Hand, Latch, Loud hits and three spare entries. Wear is drive, wobble and loss of treble on one knob.

## Playing it

Effects receive no notes today, so there are three ways. **Step 3 of Gate A chooses one.**

| Way | How | Needs |
|---|---|---|
| A | A pad holds Throw through a small Max device (Lens or Dig) | nothing new, but Suite with Max |
| B | A MIDI track plays Overspill directly: a pad throws while held, pressure sends louder, slide moves the low cut, the note chooses the echo time | notes into effects (wave 1), and proof that Live routes them |
| C | A button or encoder on Push, or Live's own mapping | nothing. It works for one hand and no pressure |

What the web said about mapping Push 3 pads was unclear [snippet](https://help.ableton.com/hc/en-us/articles/209071249), so only a try will tell. Without pads the page "Pads" is hidden and the numbers stay reserved.

**Floor.** With Throw by set to Loud hits it works with no hands at all.

## Picture

The loop of tape from above, one closed dark band past a record point and three play points. The sound is printed on it as its real outline: you see your hit travel, get read three times and come round again thinner. The band slows down when the motor does. Below it the spring, one long zigzag line that shakes with its own output. The question: *what did I throw in, and what has become of it?*

## Targets

| What | Target |
|---|---|
| Head times | 1 : 2 : 3 within 0.1 %; the synced head within 1 sample with Wobble at 0 |
| Throw released | dry input into the loop below -90 dB within 5 ms; running echoes unchanged, difference below -80 dB |
| Feedback 100 %, 1 kHz at -20 dBFS, low cut off | steady within 1 dB over 20 repeats |
| Feedback 130 % from a hit at -60 dBFS | then stays between -9 and -3 dBFS for 60 s |
| Peak at any setting and input | never above -1 dBFS |
| Low cut | corner within 5 % of each step, 17 to 19 dB per octave, no click above -60 dBFS |
| Motor from full to half speed | echoes fall exactly one octave, within 1 % after 4.6 time constants |
| Mix 0 | identical to the input |
| From pad to echo | under 10 ms on a Push, at a buffer of 128 samples |
| Load | under 6 % of a core |

## Presets: ten to begin with

One snare into the dark · Siren desk (with Wand) · Spring kicked · Motor runs down · Only loud hits · Head 1 and 3, dotted · Thin repeats · Singing at the edge · Slow tape, long room · Whole mix thrown for one beat.

## Rights

Tape echo, passive filters and springs are decades past any patent term [judgement, 13 §5.2]. No words Space Echo, Echoplex or Echorec, no green panel with a red window, no twelve-position dial.

## Needs first

Wave 1: notes into effects (way B). Wave 2: live spring. Wave 3: the Climb team has worked on Orchard's feedback loop, so ask it for the loop limiter.

## Test first, and when to stop

1. **Two evenings, before any code of the plugin:** Orchard on a return track, its input opened by a pad through way A, B and C. The owner plays one dub break.
2. Not one of the three feels immediate: **do not build it.** Orchard gets the head switch and the stepped low cut, Places keeps its spring.
3. It works, but Orchard with a pad is already enough: ship that as a Rack and stop.

## Not settled

Which of the three ways Live allows; how strongly a real spring answers its own echo.

## Sources

13 §3.1, §5.2, S11, S31, S32 and P8 ([tape recorders](https://arxiv.org/abs/2305.16862)). **Name:** no hit in two searches on 28 December 2026; [Overflow](https://www.kvraudio.com/product/overflow_by_sound_consulting) is near. No register was opened.
