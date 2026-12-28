# FM Synth: six sine waves for ten fingers

**Status: exists as the plugin Sextet, becomes its own tool in wave 5a.** The additions below are planned. Short name `fm-synth`, instrument, engine `fm`. Its 42 controls stand in [tools.json](../tools.json). The second FM tool: [fm_bass_drums.md](fm_bass_drums.md).
Marks: [measured] here, [read] in our code or a report, [snippet] search result only, [estimate] our own number. Nobody has listened to anything.

**In one sentence.** Keys, bells, plucks, choirs and pads from six sine waves, in chords of any size, with one finger that makes one note of the chord bark.

## Why two FM tools

The owner's condition was: other knobs, other purpose, other presets. The physics gives the same answer.

| | **FM Synth** | **FM Bass & Drums** |
|---|---|---|
| Plays | chords, up to 32 notes | one line or one hit, at most 6 notes |
| Brightness | about 13 radians of depth reach 3.8 kHz at middle C, but only 0.6 kHz at the low E of a bass [report 33, by formula] | so depth up to 60, a clean sine below, filter and drive behind it |
| First eight knobs | Voice, Brightness, Harmonics, Dynamics, Fade, Length, Release, Chorus | Ratio, Bite, Feedback, Body, Fade, Sweep, Length, Drive |
| Shared | Fade and Length by name, depth by idea (Brightness, Bite). Five of eight are different | |
| Starts from | twelve finished sounds | one of six types, then the hand |

What other makers show: one of them ships several FM machines on the same engine, split by use, and reviews say the way of working is the difference [snippet, report 33].

**Not planned:** a third FM tool, a matrix of operators as the first page, a filter in this tool. Sounds with a filter are the job of Synth and Wavetable Synth. Feedback FM may later become a mode of Drone Synth, if it passes the rule of [REBUILD.md](../REBUILD.md), section 4.1a.

## What exists and what is added

| Part | Today [read] | Added |
|---|---|---|
| Engine | 6 operators, 12 voice tables, 4 times oversampling, half rate for dull notes, aliases at -109 dB or lower [measured] | Length for each operator, Strike, Grain, eight waves per operator |
| Notes | 12 | 24, then 32 ([synth_chords.md](synth_chords.md)) |
| Load | 4.2 % mean over all presets with 12 voices, worst preset 9.8 % mean and 12.9 % worst block | lighter notes above 12 |
| Presets | 38 (30 and 8 built in); only 12 stand under a use | 48, sorted by use |

## Signal path

```
notes -> chord -> fingers
per note:  [6 sine operators, 12 wirings in the voice table]
             each: ratio, level, own length, wave;  Strike pushes all modulators for the first 5 to 80 ms
           -> Grain (coarse steps of depth and level) -> own pan (Width)
sum -> high-pass 16 Hz -> 4x to 1x -> Chorus -> Level -> guard -> out
```

No delay to report. Everything is at rest when nothing sounds. Growl and Strike act inside each note, so a chord stays clean: nothing here drives the sum.

## Controls: 42 in six pages

| Page | Contents |
|---|---|
| 1 | **Voice, Brightness, Harmonics, Dynamics, Fade, Length, Release, Chorus** |
| 2 | Attack, Strike, Feedback, Clang, Grain, Width, Tune, Level |
| 3 Touch | Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers |
| 4 Play | Play, Glide, Chord, Voicing, Chord spread, Strum, Ratio 1, Operator 1 |
| 5, 6 | Ratio and Operator 2 to 6, always side by side |

| Control | Range | Start | Does |
|---|---|---|---|
| Voice | 12 of today, then 4 more, 16 places | Tine keys | A complete sound. The other knobs reshape it |
| Brightness | 0 to 100 % | 50 % | Depth of all modulators |
| Harmonics | -100 to 100 % | 0 | Leans to low, warm or to high, glassy partials |
| Dynamics | 0 to 100 % | 60 % | How much harder playing brightens |
| Fade | 0.1 to 10 times | 1 | How long the bright part lasts |
| Length | 0.1 to 10 times | 1 | How long struck sounds ring |
| Release | 0.1 to 10 times | 1 | After the finger has left |
| Chorus | 0 to 100 % | 35 % | |
| Attack | 0 to 3,000 ms extra | 0 | Turns keys and bells into pads |
| **Strike** (new) | 0 to 100 % | 0 | A fast first fall: all modulators start up to 3 times deeper and fall within 5 ms (0 %) to 80 ms (100 %). It makes tines and plucks |
| Feedback | 0 to 100 % | 50 % | Edge like a saw, then rasp |
| Clang | 0 to 100 % | 0 | Pulls the partials off their places |
| **Grain** (new) | 0 to 100 % | 0 | The coarse steps of old digital hardware: level in 10 bits down to 6, and the gap around zero of old console chips from 50 % on, which makes quiet tails buzz |
| Width, Tune, Level | 0 to 100 %, -24 to 24 semitones, -36 to 6 dB | 60 %, 0, -7 dB | as today |
| Ratio n | Voice, 0.5, 0.71, 1, 1.41, 2, 2.76, 3, 3.5, 4, 5, 6, 7, 9, 11, 14 | Voice | "Voice" keeps the ratio of the chosen voice. As today |
| Operator n | 0 to 200 % | 100 % | Level of one sine against the voice's own. As today |

**Clang and Level left the first page**: Clang is set by 3 of 30 presets. Level is set by 24, but only to make them equally loud. Dynamics (11 of 30) and Release (19 of 30) came forward [counted].

**Window only, shared code:** length of each operator (6), wave of each operator (6 lists of 8), ladder, key and scale. 21 host places are free; they stay free until people ask for the operator lengths on a knob.

**The four new voices** (places 13 to 16, own tables): *Log drum*, *Reed organ*, *Tubular bell*, *Breath flute*.

## Fingers

| Gesture | Start | Choices |
|---|---|---|
| **Press** | Brightness of this note, 50 % as today; also holds a ringing note up, so keys can be sustained by leaning | Brightness, Swell, Vibrato, Pitch, Growl, Clang, Off |
| **Slide** | Harmonics of this note, 40 % as today, from where the finger landed | Harmonics, Brightness, Vibrato, Level, Strike, Off |
| **Side** | Pitch of this note | Pitch, Vibrato, Tone (Brightness), Pan, Detune, Off |
| Strip, Wheel | Pitch 2 semitones, vibrato 50 cents | |
| Lift | Fast lift: half the release. Slow: double | |

A chord from one pad: all its notes follow that finger. In a chord of ten one pressed finger must raise its own note's upper partials by at least 6 dB, the others change by less than -60 dB, at velocity 0.7 and at 1. Fingers starts on Each, because one voice that leans out of the chord is what FM does best.

## Picture

Stays: six circles, wired as the voice is, their size is their depth now. New: a small trace per held note runs through the circles, so you see which note of the chord is pressed.

## Numbers to pass

| Test | Pass |
|---|---|
| The 38 old presets after the move | every sample identical, Strike and Grain at 0 |
| Side bands against theory | within 0.1 dB, as today |
| Aliases below 16 kHz, 12 voices, default | -88 dB or lower |
| Grain at 100 % on a sine at -36 dB | third partial at -15 dB ±2 |
| Strike 100 % on Tine keys | spectral centre in the first 10 ms at least 1 octave above that at 100 ms, no click above 1.8 times the steady step |
| Operator lengths | within 3 % of the set time |
| Ten moving notes, blocks of 64 | must: 8 % mean; goal: 5 % |
| 24 moving notes, Automatic, start sound | must: 10.5 % mean, worst block 1.6 times the mean; goal: 9 %. Report 36 expects 9.1 % |
| 32 moving notes, after the lighter notes are built (wave 5) | 10 % mean, 15 % worst block |
| Heaviest preset with 24 notes | 15 % mean, 25 % worst; above that it gets fewer voices and the window says how many |
| Preset loudness | -18 LUFS ±2 for a chord of four at velocity 0.7 |

**How 32 notes fit:** above 12 notes a new note starts at half the inner rate when its band stays below 9 kHz (exists today for dull notes, `fm.rs`, `full`); above 16 the operators below -50 dB are left out; the table for level curves is shared by all notes [estimate: 5 to 20 % less per voice, report 36].

## Presets: 48, in eight groups by use

| Group | Count | Today | To write | Examples of what is missing |
|---|---:|---:|---:|---|
| Keys | 10 | 6 | 4 | clear stage keys, dark suitcase keys, toy keys, bell keys |
| Bells & Mallets | 8 | 7 | 1 | tubular bell |
| Pads | 8 | 5 | 3 | glass choir, slow metal, warm floor |
| Plucks | 6 | 5 | 1 | muted wire |
| Voices & Strings | 4 | 4 | 0 | |
| Winds & Brass | 4 | 3 | 1 | breath flute |
| Bass | 4 | 4 | 0 | the rest moves to the other tool as an idea, not as a file |
| Leads | 4 | 4 | 0 | |

The column "Today" is a first sorting by name and description [estimate]; it is checked by ear. Each preset has one use, up to three marks from the list of 67, and one line that says where it fits in a song. At least 12 show a finger; at least 8 work with chords from one pad.

## Rights

- The method is from 1973; the patent has expired long ago [memory].
- All voice tables are our own. **No patch files of any maker, no famous patch names, no product numbers** in names, tags or search words. That holds for "Tine keys" too: the word says what vibrates.
- A person may later turn a patch file that belongs to them into a preset, on their own computer. Not in the first release.

## Test first, and when to stop

1. The tool ships without any new control if the wave runs late: Strike and Grain keep their numbers and say "planned".
2. Strike first, on Tine keys and Wire pluck: if three listeners cannot tell it from a higher Dynamics, it goes and its place stays free.

## Not settled

Whether half the inner rate can be heard in bright chords. Whether Grain belongs before or after the chorus. Real load of 32 notes: today's numbers end at 12.

## Sources

Reports [09](../../../Inputs/research/09_legends_digital.md) (section 5.5), [33](../../../Inputs/research/33_organisation_intuitive_use_and_fm.md) (section 4 and 5), [36](../../../Inputs/research/36_large_chords_and_load.md); `Technical/plugins/sextet/NOTES.md`.
