# Press FX: sixteen effects under sixteen pads

**Status: planned, wave 11, team Press FX, and only if the day with Live shows that notes reach an effect.** Nothing of it exists. Short name `press-fx`, effect. Reports call the idea Handful ([20](../../../Inputs/research/20_creative_effects.md), 4.1).
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number. Nobody has listened to anything.

**In one sentence.** Hold a pad and the sound changes for exactly as long as you hold it: pressure is how much, slide is which kind, and the order of your fingers is the order of the effects.

## Why people love the idea

Effects played from keys made whole build-ups possible without a menu. The complaints about the best-known ones: hard to learn, at most two bars, and one always counts from beat 1 instead of from the moment you press [snippet, report 20 rows 23 and 28].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Beat Repeat, or a Rack with macros | One knob per hand. Here each finger owns an effect with its own depth and kind |
| Our Stutter | It plays a drawn row of steps that repeats exactly. Press FX draws nothing and remembers nothing |
| **"Effect pads"**, the coming mode of our Max device Pad Pressure | That moves one knob of any tool per pad and needs Max. It cannot add an effect, change the order or catch a late press. **It comes first (wave 5a) and is the test for this tool** |
| Free: [Tape Fiasco](https://www.musicradar.com/music-tech/this-free-super-glitchy-multi-effects-plugin-is-designed-for-happy-accidents) (stretch, stutter, tape), [DeeMute](https://bedroomproducersblog.com/2022/08/05/deemute/) (stutters and mutes from notes), a free multi-effect of January 2026 with 16 effect buttons [snippet] | None was found that takes notes **and** pressure per pad. We searched once |

## Signal path

```
in -> ring buffer, 8 s -> slot 1 -> slot 2 -> ... slot 6 -> loudness hold -> out
                             a held pad owns a slot; slots stand in the order of pressing
```

- **Pads.** Sixteen **neighbouring** pads. The map follows the place on the grid, not a scale: with Push in a scale layout the notes 36 to 51 do not lie in a square. So either Push stands in the chromatic layout, or the Max device sends fixed numbers. Which of the two is decided with the Push in the hand.
- Row 1, time: Repeat, Reverse, Half, Stop. Row 2, filter: Low, High, Mouth, Comb. Row 3, dirt: Crush, Burn, Fold, Ring. Row 4, space: Echo, Hall, Freeze, Cut.
- **In and out** are crossfades of 3 ms, so other slots never restart.
- **Catch.** Grid off: the effect starts at once. Grid on: at the next line. If the pad comes up to 60 ms **after** a line, the buffer still holds the beat, and the effect behaves as if you had been on time.
- **Nothing held: the input goes through untouched, sample for sample, with no delay.** So no effect that needs a delay may be in the list; the pitch shifts and the clean drive use forms without look-ahead.
- **Start from the four punch-ins of Step Synth**, which already solve the resting finger and the hard strike [read, `plugins/satchel/NOTES.md`], and from the cores of Stutter, Filter, Lo-fi, Drive, Frequency Shifter, Delay and Freeze. The cores move to `oa-dsp` in wave 9. Do not write sixteen effects again.

## Controls: 40 in five pages

| Page | Contents |
|---|---|
| 1 | **Depth, Colour, Grid, Catch, Fade, Tail, Output, Mix** |
| 2 | Order (as pressed, fixed), Without pressure (Velocity, Full, Half), Slide, Curve, Low limit, High limit, Hold all off, Level match |
| 3, 4 | Hold 1 to Hold 16: switches for automation, MIDI maps and programs that send no notes. **Turning a switch with a knob is not playing.** They are the way to record, not the reason to exist |
| 5 | Repeat length, Stop time, Filter reach, Comb key, Echo time, Hall size, Freeze blur, Ring pitch |

Depth is the upper limit of all pressure. Colour moves the slide position of every held effect.

## Pressure and slide

| Pads | Pressure | Slide |
|---|---|---|
| Repeat | how much of the original is replaced | length, 1/4 to 1/64, in steps |
| Half, Stop | how far it slows | how fast it gets there |
| Low, High, Mouth, Comb | distance or amount | resonance, vowel, note of the scale |
| Crush, Burn, Fold, Ring | drive | rate, brightness, pitch |
| Echo, Hall, Freeze, Cut | send, or how deep the cut | time, size, blur, speed |

Each change of a repeat length happens at a slice border and stays constant inside the slice. **No stored curve ever runs over a repeated slice** (see Rights).

## Picture

The sound is a ribbon from left to right, drawn from the real signal. Each held pad is a fingertip pressed into it: its place is the order, its depth the pressure, its lean the slide. A thin line enters, a kneaded one leaves. The question: *which finger is doing what?*

## Targets

| What | Target |
|---|---|
| Nothing held | identical to the input, delay 0 samples |
| Grid 1/16, pad any time before the line | starts within 1 sample of the line |
| Repeat pressed 40 ms late, Catch on | the first repeated slice starts on the beat within 1 ms |
| Low then Fold against Fold then Low, saw at 110 Hz | at least 6 dB apart above 2 kHz |
| Every pad pressed and lifted on 100 Hz at -12 dBFS | nothing above -60 dBFS outside the effect's own sound (Q3, Q3c) |
| Each effect at Depth 50 % on three loops | within 2 LU of the dry loop |
| Resting finger, 25 % pressure | below -80 dB of change |
| Six dearest effects at once, blocks of 64 | 15 % of a core, worst block 25 % |
| Transport stop, all notes off, bypass | all slots empty within Fade; no note hangs after 1,000 random presses |
| Pad to sound on a Push, buffer 128 | under 10 ms |

## Presets: twelve to begin with

They are pad maps and ranges, named by use: Drum loop · Voice · Whole mix · Only filters · Only time · Gentle · Dub · Breakdown · Broken radio · Four big pads · Bass stays · Everything tuned.

## The Push without a computer

No plugin runs there. **Press FX Lite**, a Max device with eight of the sixteen, follows if the tool is liked. Same words, same pads.

## Rights

- US 8,145,496, "time varying processing of repeated digital audio samples in accordance with a user defined effect", is shown as active until 23 October 2030 [snippet]. Ours has no stored curve and no set length; the finger decides. **A person reads the claims before the release.** The same person looks at Stutter, whose joined steps come nearer to it.
- No layout, colour row or pad order of another product.

## Needs first

Notes into effects (question 13 of the live probe). If Live refuses, the tool has no reason to exist as a plugin. The note input must be there in the **first version of this tool that ships**. Shared cores and Brightness/Onset from wave 9.

## Test first, and when to stop

1. **Before any code:** the mode "Effect pads" on a Rack of Stutter, Filter and Delay. The owner plays one build-up.
2. If one finger more than that is not missed: **do not build it.** Improve the Rack.
3. If Live takes notes but no pressure per pad: build the Max version only.
4. After the first four pads (Repeat, Low, Crush, Echo) three players try them. Two must want the rest.

## Not settled

Which layout of the Push. Whether pressure per pad arrives through "MIDI To". Whether 60 ms of Catch feels helpful or late.

## Name

"Pad FX" was dropped: a [plugin](https://support.inmusicstore.com/en/support/solutions/articles/69000825017-2getheraudio-g8tor-s-pad-fx) and a [mode of a drum machine](https://www.akaipro.com/guides/mpc-sample/pad_fx.htm) are called so. "Finger FX" stands too near to a known product. "Press FX": no plugin found in two searches on 28 December 2026. No register was opened.
