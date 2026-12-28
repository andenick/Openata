# Drive, character Draw: the curve you draw yourself

**Status: planned, wave 11, team Drive. An addition to the tool Drive, not a new tool.** Nothing of it exists; Drive (today the plugin `ember`) does. Reports call it Whittle ([20](../../../Inputs/research/20_creative_effects.md), 4.2).
Marks: [read] source opened, [snippet] search result only, [measured] by a small program of report 20, [judgement] or [proposal] our own number. Nobody has listened.

**In one sentence.** Beside the six ready-made characters stands a seventh, "Draw": you push the edge of a curve with a finger, and loudness moves the sound between two such curves.

## Why people love the idea

A drawn distortion can be anything from a trace of warmth to a sound nobody else has. Players still ask for the drawing that an earlier product had and its successor dropped [snippet, report 20].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Roar | Three stages, feedback, movement and ready curves [memory]. No curve of your own, no level that stays put. **It is the measure for the blind test** |
| Free: [Wolf Shaper](https://bedroomproducersblog.com/2023/05/13/wolf-shaper/) (drawn, up to 16 times oversampled), [Overdraw](https://unevens.github.io/overdraw.html) (splines, open source) [snippet; code not opened] | They draw one static curve. Ours moves between two while you play, keeps the loudness and adds a body. If that is not heard as useful, the free ones are enough |
| A separate tool | Drive, Tone, Bias, Dynamics, Focus, Output and Mix mean the same here. So it is a character, not a tool and not a mode. The report wanted a plugin of its own because Drive should stay simple: it does, since everything new lies on later pages and in the picture, and only shows when Draw is chosen |

## Signal path

```
Drive as today:  Focus -> drive -> CHARACTER -> DC block -> Tone -> Dynamics -> level match
Draw is:         bias -> curve between A and B -> body
                            ^ loudness moves the place between A and B
```

- **Two curves, A and B,** nine handles each, cubic pieces between them, flat beyond the ends. They are saved in the song's data block (wave 1), not as 18 knobs.
- **No false tones.** A cubic piece has exact first and second integrals, so second-order antiderivative antialiasing needs no table. Worst sum of false tones below 20 kHz [measured, ideal filters]: gentle curve at 4x -121 dB (1.2 kHz) and -112 dB (5 kHz); wild zigzag at 4x -94 and -71, at 8x -119 and -91. Drive already runs at 8x.
- **Body:** 8 to 24 resonances computed from size and material: tin, bottle, crate, pipe, horn, small speaker, sheet, jaw. No recordings.
- **Not in the first step:** bands, and the howling filter pair. They come only if the trial asks for them.

## Controls

Page 1 of Drive stays as it is. New, on the last two pages, nine controls; Drive has 52 places free:

| Control | Does |
|---|---|
| Shape | The place between A and B. At 0 only A |
| Touch | How far loudness moves Shape, both ways |
| Body, Size, Damping, Body mix | Which object, how large, how long it rings, how much |
| Mirror | The left half copies the right, or is drawn by itself |
| Fill | Adds the coloured part only where the sound is thin against its neighbours, for **every** character |
| Listen | Normal, or what was added |

**The list "Character" needs its free places in the first release** (wave 5a). An entry added later without one shifts recorded automation.

## Pressure and slide

Through the Max device Pad Pressure: pressure to Drive, slide to Shape. A bass growls on the pressed note only if the bass is alone on the track; the effect hears the sum. That is said in the tool.

## Picture

A block of wood from the side: its cut edge is the curve, and you push it. The sound enters thin and leaves thick. Below lie the shavings, the real difference between out and in: dust at gentle settings, long curls at hard ones. The question: *how much did I take?* On Push no curve can be drawn, so 16 pairs of curves come as presets and Shape and Touch are the knobs.

## Targets

| What | Target |
|---|---|
| Drive with the six old characters | identical samples to before |
| Straight curve, Body 0 | nothing above -120 dB beside the delayed input |
| False tones at 8x | -90 dB on the wild curve at 5 kHz (Q1 asks -60) |
| Loudness, Drive 0 to 36 dB, ten curves | within 1 LU (C5e) |
| Lopsided curve | constant offset below -60 dBFS (Q6) |
| Moving a handle while a tone sounds | no step above -60 dB (Q3) |
| Body resonances | within 5 cents of what the window shows |
| Curves after saving and opening, and through the agent | the same, bit for bit |
| Load | 8 % of a core; Drive today takes about 6 % in the test build |

## Presets: twelve

Almost nothing · Only when hit · One side only · Staircase · Clean low, torn top · Folded paper · Broken speaker · Tin can · Wooden box · Bottle radio · Bass that wakes up · Hard left hand.

## Rights

Our own curves. No list of curves, no body, no name from a product. The antialiasing method is published: Parker, Zavalishin and Le Bivic 2016, named in Drive's notes today, and its second-order form by Bilbao and others 2017 [snippet, report 04], which is added there. Patents on drawn curves: not searched.

## Needs first

Saved curves in the data block (wave 1). The drawn-curve antialiasing in `oa-dsp` and the curve editor in `oa-ui` (wave 9).

## Test first, and when to stop

1. One curve pair, Shape and Touch, no body. A blind test at equal loudness against Live's Roar on a bass, a drum loop and a voice, three listeners.
2. Preferred in fewer than 4 of 9 cases: ship **Fill** alone and leave the drawing to the free tools.

## Not settled

Whether nine handles are enough. Whether Body is missed once Resonator stands behind Drive.

## Name

"Draw" is the same word as in Volume Shaper: there too you draw. No new product name, so nothing to search.
