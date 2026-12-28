# FM Bass & Drums: one hard sound from four sine waves

**Status: planned, wave 6, team FM, with a stop after twelve sounds.** Nothing of it exists. Short name `fm-bass-drums`, instrument, engine `fm-bass-drums`. Its 32 controls stand in [tools.json](../tools.json).
Marks: [measured], [read], [snippet] search result only, [estimate] our own number, to be tuned. Nobody has listened to anything.

**In one sentence.** One finger decides how hard a low sound growls or how a struck one breaks: bass, kick, snare, metal and zap with the same eight knobs.

## Why this and not something else

| Instead of | The difference |
|---|---|
| Our FM Synth | Chords and finished voices. At the low E its depth reaches only 0.6 kHz [report 33, by formula]. This one goes five times deeper, with a filter, a vowel and drive behind it |
| Our Kick, Drum Kit | Kick is one drum in detail. Drum Kit is a finished set. This is the raw kind: metal, zaps, electric toms, basses that begin like a drum |
| Our Bass Synth | Saw and filter. No bells, no growl from inside the wave |
| FM Synth with Drive behind it | **The open question.** See "When to stop" |

What people use for it today: a large FM synth for growls, named again and again in bass music lessons, and small machines with one FM drum per track [snippet, report 33].

## Signal path

```
note -> pitch: Glide, Sweep (0 to 60 semitones, falls in Sweep time)
        |
   mod 2 --(depth x 0.6)--> mod 1 --(depth)--> carrier --+-> Filter (24 dB) -> Vowel -> Drive -+-> Level -> guard
     ^  |                                                |                                     |
     +--+ Feedback          Noise, Click ----------------+        Body: clean sine, an octave  |
                                                                  choice, round all of it -----+
depth = Bite x its own fall (Fade) x velocity x finger x Wobble
```

| Part | Number |
|---|---|
| Operators | 4: two modulators in a stack with feedback on the outer one, one carrier, one clean sine (Body) |
| Depth | 0 to 60 radians on the carrier, curved: 50 % = 12 |
| Ratios | mod 1 = Ratio. mod 2 = Ratio x a fixed number of the type (1, 1.41, 2, 3.5) |
| Oversampling | 4 times from modulators to drive, 2 times above 60 kHz host rate. Depth is held back where the band (after Carson) would fold below 16 kHz |
| Filter | 24 dB low-pass; from half resonance on it sings in tune |
| Vowel | three resonances between oo and ah to ee, 0 = off |
| Body | leaves out filter, vowel and drive, mono, so the low end stays firm |
| Start | phase 0 at every strike; a new strike fades the old one in 3 ms |
| Notes | 1 with glide, or up to 6 |
| Delay | 0 samples to report beyond the filters of the oversampling, below 0.1 ms |

**Type** chooses a start point and what the envelopes are allowed to do. It is not a mode: all knobs keep their meaning.

| Type | mod 2 against Ratio | Noise colour | What a strike does |
|---|---|---|---|
| Bass | 1 | - | Held as long as the key; Length = fall |
| Kick | 1 | short | Sweep from above, Body 80 % |
| Snare | 1.41 | wide, high | Noise falls by itself |
| Hat | 3.5 | high only | High-pass at 4 kHz, closed or open by Length |
| Metal | 1.41, slightly apart left and right | - | Long ring, no Body |
| Zap | 2 | - | Sweep 48, short |

## Controls: 32 in four pages

| Page | Contents |
|---|---|
| 1 | **Ratio, Bite, Feedback, Body, Fade, Sweep, Length, Drive** |
| 2 | Type, Filter, Resonance, Vowel, Noise, Wobble rate, Wobble depth, Level |
| 3 Touch | Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers |
| 4 Play | Play, Glide, Velocity, Attack, Sweep time, Click, Tune, Width |

| Control | Range | Start (Bass) | In a bass | In a drum |
|---|---|---|---|---|
| Ratio | 0.25 to 16; stops at 24 named places, free with Shift | 1 | hollow, reedy, metallic | wood, skin, metal |
| Bite | 0 to 100 % | 35 % | how far the wave is bent | hardness |
| Feedback | 0 to 100 % | 20 % | saw, rasp, noise | rattle |
| Body | 0 to 100 % | 50 % | the sub | shell of the drum |
| Fade | 2 to 4,000 ms | 350 ms | how fast the bite goes | click or ring |
| Sweep | 0 to 60 semitones | 0 | drop at the start | kick, tom, zap |
| Length | 10 to 8,000 ms, then Hold | Hold | length | length |
| Drive | 0 to 36 dB, level matched | 6 dB | dirt | punch |
| Filter, Resonance | 30 Hz to 20 kHz; 0 to 100 % | 20 kHz, 0 | | |
| Vowel, Noise | 0 to 100 % | 0 | | |
| Wobble rate | 0.05 to 30 Hz, or 4 bars to 1/32 | 1/8 | moves Bite, Filter and Vowel together | roll of the tone |
| Wobble depth | 0 to 100 % | 0 | | |
| Play | One line, Up to six, 2 spare | One line | | |
| Glide | 0 to 1,000 ms | 40 ms, only when keys overlap | | |
| Velocity, Attack | 0 to 100 %; 0 to 500 ms | 60 %, 0 | | |
| Sweep time, Click | 2 to 800 ms; 0 to 100 % | 60 ms, 0 | | |
| Tune, Width | -24 to 24 semitones; 0 to 100 %, above 150 Hz only | 0, 0 | | |
| Level | -36 to 12 dB | -6 dB | | |

31 host places stay free.

## Fingers

| Gesture | Start for Bass | Start for drums | Choices |
|---|---|---|---|
| **Press** | **Growl**: Bite and Feedback together, 60 % | **Longer**: a pressed drum rings on | Growl, Longer, Swell, Pitch, Wobble depth, Roll, Off |
| **Slide** | Vowel | Ratio | Vowel, Ratio, Filter, Wobble rate, Noise, Off |
| **Side** | Pitch | **Off**, until the day with Live has shown that left-right reaches a plugin on a drum pad ([PUSH_GESTURES.md](../PUSH_GESTURES.md), section 3) | Pitch, Vibrato, Tone, Pan, Wobble depth, Off |
| Strip, Wheel | Pitch 2 semitones, Wobble depth | same | |
| Velocity | Bite and level | same | |

One line: the newest key plays, the strongest finger presses. Up to six: every finger its own growl, for stabs. Drive sits behind the sum, so stabs of three or more notes get rough on purpose; the clean Body goes round it. Roll only from 35 % pressure and after 120 ms, so that a firm hit does not roll by accident.

**On a Push** a kit is a Drum Rack with one copy per pad ("FM Drums Rack"). The display then shows the eight knobs of the pad you hit [read; not tried with our plugins].

## Picture

One cycle of the wave, large, drawn as it leaves the filter, with the clean sine of Body as a calm line through it. Harder Bite folds the wave visibly. Below it a short time line: Sweep as a falling curve, Fade as an area, Length as the end. The question: *how broken is the wave now, and for how long?*

## Numbers to pass

| Test | Pass |
|---|---|
| Aliases below 16 kHz, notes E1 to E3, Bite to 70 % | -70 dB or lower; at 100 % -50 dB, and the manual says so |
| Low E, Bite 100 % | partials up to at least 5 kHz above -40 dB |
| Body alone, every Drive and Filter setting | level within 0.5 dB, left and right the same |
| Sweep | arrives in Sweep time ±3 %, ends within 1 cent |
| Wobble in time | first turn at the strike, 1 ms at 40 to 200 beats a minute |
| Vowel oo, ah, ee | three peaks within 5 % of the table |
| Drive from 0 to 36 dB | loudness within 2 LU |
| Full pressure on a bass | at least 6 dB more above 1 kHz, loudness within 4 LU |
| Load, one copy, one note | 1 % mean, 2 % worst block; 16 copies in a Drum Rack 16 %, a silent copy below 0.1 % |
| Restart of the same drum | largest step 1.8 times the steady one |
| Peak | -1 dBFS at any setting |

## Presets: 48 and 4 Drum Racks

| Group | Count | | Group | Count |
|---|---:|---|---|---:|
| Plucked bass | 5 | | Kicks | 6 |
| Growl | 5 | | Snares & claps | 6 |
| Wobble | 4 | | Hats & metal | 6 |
| Sub | 3 | | Toms & percussion | 6 |
| Stabs | 3 | | Zaps | 4 |

Uses for the search: Bass 17, Plucks 3 (the stabs), Drums 18, Percussion 6, Hits & Risers 4. The four Racks: dry and small, long and low, metal, broken. No "808", no artist, no other maker's machine in a name.

**The first twelve**, for the stop below: 2 growls, 2 plucked basses, 1 wobble, 1 sub with a hard start, 1 stab, 1 kick, 1 snare, 1 closed hat, 1 metal, 1 zap.

## When to stop

Build the engine and the twelve. Then **somebody outside team FM** makes the same twelve as well as possible with FM Synth and Drive, or Kick and Drum Kit with Drive, with the same time for each.

Five listeners hear 15 pairs, blind, in a random order, at equal loudness: the 12, and 3 hidden pairs in which both sides are the same sound. A pair goes to the side that more listeners prefer. **The tool stays if ours wins at least 9 of the 12.** With no real difference that happens in 7 % of cases [calculated]; the old rule, 6 of 12, would have been passed by chance in 61 %. Being told apart is no longer asked: any two sounds can be told apart. A listener who has a clear preference in 2 of the 3 equal pairs is not counted, and another one is asked.

If it fails, the tool is dropped and the sounds become Racks. Nothing else depends on it. **Its name, identifier and control numbers are frozen only when it ships**, not with the other tools.

## Needs first

Voice pool and Touch page (wave 1). The drive curves and the vowel table exist in Ember and Vowel [read]. Drum Rack writer (team Racks).

## Rights

FM of sine waves, filters and drive are decades old [memory]. Own tables, own type names. No console chip is copied by name.

## Not settled

Whether the folding of a low bass at 100 % is wanted as dirt. Whether six types are enough. Whether each pad of a Drum Rack brings its own eight knobs to the display with our plugins.

## Sources

[Report 33](../../../Inputs/research/33_organisation_intuitive_use_and_fm.md), sections 4 and 5; designers 1 to 3 agreed on this tool and on its stop ([DESIGN_ROUND.md](../DESIGN_ROUND.md)).
