# Multi FX: twelve finished effect chains behind eight knobs

**Status: planned. As Racks beside wave 2, as the tool in wave 6, team Chains.** Short name `multi-fx`, effect, engine `fx-chains`. Its 24 controls and the 16 chain Racks (`chain_racks`) stand in [tools.json](../tools.json).
Marks: [measured] by script on 28 December 2026, from [report 31](../../../Inputs/research/31_film_sound_and_layered_effects.md) or, where it says so, from the second round; [read]; [memory]; [estimate] our own number. Nobody has listened to a chain.

**In one sentence.** Choose what shall happen to the sound, "Shimmer Halo" or "Big Hit", and play it with eight knobs that mean the same in every chain.

## Racks and tool: both, Racks first

| | Rack | Tool |
|---|---|---|
| When | wave 2, as soon as our writer gives macros to several devices | wave 6 |
| Good for | looking inside, changing a part, learning | one window, one picture, any music program |
| Cannot | change the chain under a note; land a rise on the beat; exist outside Live | be taken apart. "Open as a Rack" writes the Rack |
| Delay | 1.6 to 87 ms, differs per chain | 5.5 ms, always |

**The Racks and one rendered example each are the test.** A Rack cannot show Push over, Level match, a true Mix or the equal delay, so a chain is judged from both (see the end). If fewer than six chains pass, the tool is not built.

**Not a free container.** Live has Racks, and a container for effects was judged not worth it twice [read, reports 20 and 31].

## Signal path

```
in --> level measured ----------------------------------------------------------+
  +--> dry, delayed 266 samples ------------------------------------------+     |
  |                                                                       |     |
  +--> split at Keep below --> low part, delayed 266 samples -----------+ |     |
          |                                                             | |     |
          +--> step 1 -> step 2 -> ... -> step 8 -> Duck -> Width --> sum --> Mix -> Level match -> Output -> guard -> out
```

- A step is one of our engines, unchanged, with fixed settings, a range for each macro and an amount.
- **Delay: 266 samples (5.5 ms) for every chain**, padded. That is the longest, Big Hit. Held Chord is the exception inside: its bed comes 82 ms after the dry sound, on purpose; the reported delay stays 266.
- **Step n = 100 %:** as in the chain. 0 %: the step fades out over 20 ms and rests. Between: mixed at equal loudness.
- **Change of chain:** the new one starts behind the old one's tail; 30 ms crossfade, the old tail rings out for up to 10 s, at most two chains alive. Every chain keeps its own values, as in all tools with modes.
- Level match: after 400 ms, slowly, at most 6 dB, and never while Push moves. It is off at the start in Big Brass, Big Hit, Riser and Fall, which are meant to grow.
- Guard at -1 dBFS.
- **Dirt works on the whole input.** An effect gets one sum and cannot separate the notes. A drive on a chord of four makes tones that belong to no note: -25 dB below the sound with 3 dB of drive, -17 with 10, -10 with 20 [measured, second round]. Three bands, split at 220 and 1,400 Hz, gain only 4 to 6 dB. So in the three chains made for chords, **Shimmer Halo, Held Chord and Grain Cloud, Dirt starts at 12 %, which is 3 dB of drive**, instead of 20, 20 and 15 % in report 31. In the tool their drive works in three bands; in the Racks it cannot. The help line says: "On one note: warm. On a chord: rough." Fuzz Wall and Old Speaker are meant to be rough and say so. Who wants clean dirt on chords finds it inside Layer Synth, one drive per note.

## Controls: 24 in three pages

| Page | Contents |
|---|---|
| 1 | **Push, Tone, Dirt, Motion, Space, Length, Weight, Mix** |
| 2 | **Chain**, Output, Push over, Beat, Keep below, Duck, Width, Level match |
| 3 | Step 1 to Step 8 |

| Control | Range | Start | Does |
|---|---|---|---|
| **Push** | 0 to 100 % | per chain | More of what the chain is for |
| **Tone** | -100 to 100 % | 0 | Dark to bright, 0.5 to 2.7 octaves [measured] |
| **Dirt** | 0 to 100 % | per chain | Harmonics, level held |
| **Motion** | 0 to 100 % | per chain | How much moves by itself |
| **Space** | 0 to 100 % | per chain | Room or echo |
| **Length** | 0 to 100 % | per chain | Tail, decay, repeats |
| **Weight** | 0 to 100 % | per chain | Low end |
| **Mix** | 0 to 100 % | 100 % (Many Players 70, Held Chord 50) | Dry to effect |
| Chain | 12, room for 16 | Many Players | Control 990. Movement cannot turn it |
| Output | -24 to 12 dB | 0 | |
| **Push over** | By hand, 1/2, 1, 2, 4, 8, 16 bars, one free | By hand | Turning Push above 5 % starts a way from there to 100 % that arrives **on the beat**, within 1 ms; then Push falls back in 1/8. Straight for Fall, curved (power 2) for the others. If the song stops, it stops |
| Beat | 1/32 to 4 bars, with dotted and triplet | per chain | Speed of echoes and patterns |
| Keep below | Off, 40 to 400 Hz | Off | Low end goes round everything |
| Duck | 0 to 100 % | 0 | The effect steps back by up to 12 dB while the input plays |
| Width | 0 to 150 % | 100 % | Above 120 Hz |
| Level match | off, on | on, except the four above | |

**Window only:** pre-delay, low and high cut per chain, "Open as a Rack", locks for Surprise.

**The first eight are the same eight as in Layer Synth and in all sixteen chain Racks**, except that in Layer Synth knob 1 is called Dynamics and knob 8 Attack.

## The twelve

Fixed settings, start and range of every macro: report 31, sections 4.1 to 4.12, 84 rows. They are the start point for the ear. Below: order, and what changes against the report.

| Chain | For | Steps (engine of) | Load today | Change |
|---|---|---|---:|---|
| **Many Players** | one string, one voice | Drive, Doubler, Chorus, Rooms, EQ, Utility | 8.6 % | Motion is weak: Drift to 100 %, Chorus rate to 2 Hz |
| **Shimmer Halo** | chords | Drive, Chorus, **Rooms**, Shimmer, Utility | **16.9** | Rooms instead of Smooth: about 14 |
| **Held Chord** | anything held | Freeze, Drive, Chorus, Smooth, Utility | 10.5 | 87 ms late as a Rack; 82 ms behind the dry sound in the tool |
| **Grain Cloud** | plucks, keys, voices | Granular FX, Drive, Delay, Smooth, Utility | 14.6 | |
| **Big Brass** | low chord, saw | Drive, Doubler, Multiband, EQ, Tremolo, Rooms, Low end, Level | 10.6 | Tremolo depth to 80 % for Motion; Weight adds the shelf of the EQ |
| **Big Hit** | drums, any strike | Transient Shaper, Drive, Rooms, Low end, EQ, Clipper | 11.4 | |
| **Riser** | noise, a chord | Filter, Frequency Shifter, Phaser, Smooth, EQ, Level | 12.3 | Dirt before the filter as well. Push over 4 bars at the start |
| **Fall** | the whole track | Half-time, Tape, Filter, Delay, **Rooms**, EQ, Level | **15.4** | Rooms instead of Smooth: about 12.5. Motion: Wow too |
| **Pulse** | held chord | Volume Shaper, Filter, Delay, Smooth, Ducker, Level | 12.1 | |
| **Metal** | drums, noise | Resonator, Frequency Shifter, Drive, Rooms, Utility | 14.0 | Motion: Resonator detune too |
| **Fuzz Wall** | plucked notes, guitar | Smooth, Drive, Chorus, EQ, Rooms, Utility | 11.8 | |
| **Old Speaker** | anything | Lo-fi, Amp and cabinet, EQ, Rooms, Utility | 14.6 | The amp costs 9.6 alone and stays only here |

New loads are sums of measured parts [calculated]. In 74 of 84 rows a macro does enough to be heard by the measure; the ten weak ones are Motion in five chains, Weight in two, Length in two, Dirt in one [measured].

**Four Racks for every day**, not in the tool: Vocal Chain (EQ, Compressor, De-Esser, Drive, Rooms), Drum Bus (Drive, Compressor, Transient Shaper, EQ, Clipper), Bass Bus (EQ, Compressor, Drive, Utility), Track Finish (EQ, Compressor, Utility, Limiter, Meter). Same eight macros where they make sense; a macro without a job is left out, not filled.

## The hand

An effect hears no notes. So:

| Way | When |
|---|---|
| **Eight knobs on the Push**, page 1. Page 2: Chain, Push over | first day |
| **"Effect pads", the new mode of the Max device Pad Pressure:** Press = Push of this chain, Slide = Tone, double tap = stays, lifting = back in a time you choose | wave 5a |
| Loudness of the input as a hand: Movement source Follow on Push. Play harder, get more | exists in all tools |
| Pressure of a clip or of another track through Pad Pressure | exists as Dig |
| **A note input of its own.** Press on any key = Push, Slide = Tone, highest key plays the chord of Halo and Metal | open. Programs fix the inputs of a plugin when they load it, and some may take an effect with notes for an instrument [memory]. So it is declared in the first version of the tool **or never**, and only if the probe shows that Live takes it. The probe `Technical/checks/live-probe` does not ask that yet; the question is on the list in [REBUILD.md](../REBUILD.md), 8.4. Until then we promise nothing |

**In Layer Synth and other instruments** the same ideas sit inside the sound, where each finger reaches its own note. No instrument gets a second effect slot.

## Picture

A row of up to eight stones, each as large as its step is loud and coloured by what it does (dirt, movement, space, level). Light runs through them from left to right in time with the input. Turn a macro, and the stones it moves light up. With Push over: a line that climbs to the next bar, with the beats on it.

## Numbers to pass

| Test | Pass |
|---|---|
| Each macro, end to end | 3 dB per twelfth of an octave, or 0.3 octaves, or 8 points of width; for Motion also: envelope or side level moves by 1 dB in windows of 50 ms |
| Loudness | only Push and Weight move it by more than 2 LU; Mix 50 % within 1 LU |
| Mix 50 % | no hole deeper than 3 dB below 5 kHz, so dry and effect are in time |
| Random positions, 72 per chain | peak at most -1 dBFS, 9 of 10 within 3 LU |
| Push over | end within 1 ms of the bar, 40 to 200 beats a minute, also with a change of tempo on the way |
| Change of chain under a held chord | no 1 ms window above 8 kHz more than 6 dB over its neighbours; no gap |
| Every chain in mono | at most 2 LU lost |
| Load, 48 kHz, blocks of 64 | 15 % mean per chain, 25 % worst block; at rest 0.1 % |
| Delay | 266 samples in every chain, measured with a click |
| Each step against its own engine | identical samples at 100 % |

## Presets: 48, four per chain

| Of each chain | |
|---|---|
| 1 | the start: has the name of the chain |
| 2 | **quiet**: under a mix, does not call attention |
| 3 | **strong**: for one moment |
| 4 | **made for** drums, voice, bass or the whole mix, whatever the chain does not expect |

Folder Special; Riser, Fall and Big Hit also under Hits & Risers. Names say what happens: "Choir from one voice", "Tape runs out, 2 bars".

## Racks first: what they need

| Need | Where | State |
|---|---|---|
| Macros for every device of a chain, several targets per macro with their own ranges | `ct-loader/src/rack.rs:161` gives them only to the first | wave 1, Host |
| Two chains side by side (Dry and Effect) for Mix | `rack.rs:268` allows one | only after the day with Live has shown that Live lines them up. We found no official word on it, only opinions in forums [snippet]. **Until then no Rack of ours has a dry branch**, and Mix is the Mix of the wet steps |
| One Rack with macros saved by Live as a pattern | | day with Live |

## When to stop

1. **After the twelve Racks:** five people. For each chain they get the Rack on three sounds, **and one example rendered by script** in which Push rises over two bars onto the beat, at matched loudness, with a true Mix. A chain passes when **4 of 5** would use it: by chance alone that happens in 19 % of cases, with 3 of 5 in 50 % [calculated]. **Held Chord does not count**, because as a Rack it is 87 ms late; it is built if the tool is built. **Fewer than six of the other eleven: no tool, and the Racks stay.** Only the good ones are built.
2. If a chain cannot get below 15 % with lighter steps, it stays a Rack.
3. If Push over is not used by anybody in ten minutes, it stays but loses its place on page 2 to pre-delay.

## Later

Two chains at once with a crossfade. Own chains: "Save this Rack as a chain" needs a list of engines and ranges in a file; not before the first release. A Distance knob and a passing-by movement (report 31, 10).

## Rights

All engines are ours. The order of effects is a craft, not a work; no preset, no name and no picture of another maker is used. The endless rising tone is old and free [memory].

## Not settled

Whether Rooms carries Halo as well as Smooth does. Whether 82 ms behind the dry sound feels like a bed or like a mistake. Whether a rise by power 2 is right for the ear. Whether three bands of drive are enough for chords, or whether Halo is better without any.

## Sources

[Report 31](../../../Inputs/research/31_film_sound_and_layered_effects.md) (chains, macros, measurements), [report 20](../../../Inputs/research/20_creative_effects.md) on containers, [DESIGN_ROUND.md](../DESIGN_ROUND.md).
