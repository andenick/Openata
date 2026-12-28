# Handover: one chord, a row of sounds

**Status: planned, wave 5, last of the seven.** Nothing of it exists. Report 09 calls it Relay. Slug `handover`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number.

**In one sentence.** You hold a chord, and twelve different sounds pass it from one to the next in time with the song.

## Why people love the original

After the Korg Wavestation (study only, 09 §5.3). One held chord becomes a rhythm made of sounds instead of notes: a choir turns into a pluck, a pluck into breath. The original had up to 255 steps, each with its own wave, pitch, level, length and crossfade [snippet](https://en.wikipedia.org/wiki/Korg_Wavestation).

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Wavetable, Meld | They move through a table smoothly. They do not change to an unlike sound on the beat [memory] |
| An arpeggiator | Changes the note. This changes the sound |
| Our Compass and Loom | Compass moves between four fixed corners, Loom through one table |
| Our Movement steps on any plugin | Move a knob. They cannot cross-fade into another sound. **If a Rack can (see the trial), we do not need this plugin** |
| Free Vital and Surge XT | Can be programmed towards it, without a row you can see and play [memory] |

## Signal path

```
row of 12 steps, each with Sound, Pitch, Length
  -> two readers per note fade from step to step (Blend) -> low-pass -> width -> small reverb -> out
time from the song position, or restarted by each note.   Eight notes.
```

- **Sound** has 64 entries: 32 waves, 12 attacks and hits from `ct-bank`, noise, rest, and 18 spare entries.
- **Pitch** -24 to +24 semitones. **Length** 1/32 to 1 bar, with dotted and triplet, and spare entries.
- **Order:** loop, there and back, once, by chance with a fixed seed, and two spare entries.
- **Stagger:** each further note of a chord begins one step later.

## Parameters: 56 in seven pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Steps used, Blend, Brightness, Stagger, Release, Width, Speed, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Attack, Order, Start, Level |
| 3 Sounds | Sound 1, Sound 2, Sound 3, Sound 4, Sound 5, Sound 6, Sound 7, Sound 8 |
| 4 Pitches | Pitch 1, Pitch 2, Pitch 3, Pitch 4, Pitch 5, Pitch 6, Pitch 7, Pitch 8 |
| 5 Lengths | Length 1, Length 2, Length 3, Length 4, Length 5, Length 6, Length 7, Length 8 |
| 6 Steps 9 to 12 | Sound 9, Sound 10, Sound 11, Sound 12, Pitch 9, Pitch 10, Pitch 11, Pitch 12 |
| 7 Steps, Voice | Length 9, Length 10, Length 11, Length 12, Fade shape, Detune, Drift, Velocity |

One page is one value for eight steps, so on a Push eight encoders draw a row.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Stay**: hold this step while pressed, go on when released | Brightness, Double speed, Swell |
| Slide | **Blend**: from a cut to an endless fade | Brightness, Jump to a step |

**Floor.** Works without pressure. After Stay the row joins again at the place where the song is, not where it was left.

## Picture

Twelve cards on a track, as wide as their length, each with its true wave. A light moves along and leans into the next card during a fade. Cards can be dragged up for pitch and wider for length. The question: *which sound has the chord now, and which comes next?*

## Targets

| What | Target |
|---|---|
| Start of a step | within 1 sample of the beat over 64 bars and after a change of tempo |
| Power in a fade between unlike waves | within ±1 dB |
| A cut (Blend 0) | 1 ms ramp, no step above 1.3 times the running level |
| Two runs from the same song position | identical |
| Alias | below -80 dB |
| All 46 sounds | within 2 LU of each other |
| Load, eight notes | 10 % of a core |

## Presets: twelve to begin with

Half of them slow (one or two bars per round), half rhythmic. Choir into glass · Four sounds, four beats · Three against four · Broken tape · Breath and wood · Rest is a sound · Slow weather · Staggered chord · One bar, twelve lengths · Bass that changes its mind · Held by the finger · Chance with a seed.

## Rights

**One row in which each step carries all its values,** as in 1990. Separate lanes with separate loop points, as in products from 2020 on, may be patented: a search found nothing, and that proves nothing (09 §5.3). Do not build them, and do not add them "as an option", before a person has looked in the registers. No names Wavestation, Wavestate or wave sequencing as a title.

## Needs first

`ct-bank` with the attacks (wave 4). Waves come from formulas as in Loom and Compass. Wave 1: permanent numbers and spare entries.

## Test first, and when to stop

**One day, a Rack:** four instances of our plugins in one Rack, Movement steps opening one after the other. Play a held chord.

- Listeners find it as good as the brief promises: ship the Rack, **do not build the plugin**.
- It is good but clumsy, loads too much, or cannot fade: build it.
- Nobody cares for the result: refuse it and write that here.

## Not settled

Whether twelve steps are enough. Sixteen would need 64 parameters, and one of them belongs to the host wrapper.

## Sources

09 §2.3, §5.3 with their links, [Synth School part 8](https://www.soundonsound.com/techniques/synth-school-part-8) [snippet]. **Name:** no hit in two searches on 28 December 2026; no register was opened.
