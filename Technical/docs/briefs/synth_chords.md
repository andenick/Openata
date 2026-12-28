# Chords: voices, chord controls, load

**Status: planned, waves 1 and 2.** It is shared work for all 26 instruments, not one tool. Synth Lite, the Max device, plays chords already.
Marks: [measured] here on 28 December 2026 on a shared machine at 2.1 GHz, [read] in our code or a report, [estimate] our own number. Nobody has listened to anything, nobody has tried a Push.

**The promise.** Chords as large as two hands and the pedal can hold: 16 notes and more in most tools, 32 and more in seven of them from the start, and the number of each tool stands in its window and its manual. Every finger moves its own note. No click when a note has to go, and the one that goes is the one you do not hear.

**What we do not promise.** "Any number": the chord controls add notes up to 32 in all, and four tools start with 8 or 12 (Drone Synth, Vector Synth in Terrain, Voice Synth, Bass Synth). On a Push, left-right and up-down exist for 15 fingers. From the 16th held note on, two notes share a channel, and the older one stands still [read, report 34]. The help line says so.

## What is wrong today

| Fault | Effect | Where |
|---|---|---|
| Every message of a finger cuts the block of sound | A chord of 32 moving notes costs up to 5 times what a still one does: Partials 21.7 instead of 4.1 % of a core [measured] | `crates/ct-core/src/engine.rs:521-545` (`while pos < total`) |
| An instrument hands out one sum of all notes | Nobody behind it can reach one note: no level, filter or drive per finger from outside | `engine.rs:153` (`trait Processor`, `process`) |
| Most instruments stop at 8 to 12 notes | A chord with both hands or the pedal loses notes | `VOICES` in 16 plugins |
| The oldest note is thrown out first | In a rolled chord that is the bass | `crates/ct-dsp/src/synth.rs:488-512` (`poly_on`) |
| A stolen note fades 3 ms before the new one starts | The new note is late | `synth.rs:598` (`tick`) |
| The same voice code lives in about 15 copies | Each repair has to be made 15 times | `hands.rs`, `poly.rs`, `pool.rs`, `voices.rs`, `guard.rs` in the plugins |
| No instrument ever rests | 28 silent instruments still cost up to 1.3 % each [measured before the last round of repairs] | `engine.rs:597` (`rest`) |

## 1. Voices

**One pool** in shared code, `ct-dsp/src/pool.rs`. It works per chunk of 32 samples. A voice belongs to a **finger**, not to a key. Rules:

1. A few more places than notes: 4 up to 16 notes, 8 above. A stolen note fades in its own place over 5 ms, the new one starts at once in a spare one.
2. **Who goes**, first group that is not empty, in it the quietest: released and 60 dB below the sum; released and 40 dB below; released; held only by the pedal; held by a finger, but **never the lowest, the highest, the newest (50 ms) or one that moved in the last 200 ms**; a note with its octave below it first.
3. A released note that stays 60 dB below the sum for 100 ms ends.
4. A stolen key that is still down comes back when a place is free, in 30 ms. Only for sounds that last: organ, strings, pads, winds, voices.
5. The same key on two pads is two notes.
6. "All notes off" fades in 5 ms and never raises a level.
7. **When places are short,** the notes that a chord control added go before the notes a finger struck: doubled octaves first, then doubled fifths.
8. **The strip.** The pool calls one function per voice and chunk with the finished stereo sound of that voice, before it is added. Empty in most tools: then the samples are identical. Layer Synth puts level, tone and dirt of each note there ([film_instrument.md](film_instrument.md)). Needed in Tine, Vesper, Hearth (wave 1) and Rosin, Reed, Vowel, Mosaic, Tether (wave 2).

**How many**, from report 36, by new names. "First" is reached with the grid and the pool alone and costs below about 10 % with moving notes; "Goal" needs the ladder or faster engines [estimate from 1 and 8 notes].

| Tool | Today | First (load) | Goal |
|---|---:|---:|---:|
| Electric Piano | 16 | 32 (5.0 %) | 48 |
| Organ | 24 | 48 (8.1) | 61 |
| String Machine | 32 | 61 (6.2) | 61 |
| Synth, Analogue / Phase | 12 / 10 | 32 (7.3) / 24 (7.9) | 32 |
| FM Synth | 12 | 24 (9.1) | 32 |
| Vector Synth, Corners / Terrain | 8 | 32 (9.4) / 12 (8.3) | 32 |
| Wavetable Synth | 8 | 16 (10.2) | 32 |
| Additive Synth | 10 | 20 (8.6) | 32 |
| Chip Synth | 8 | 32 (2.7) | 32 |
| Granular Synth | 8 | 24 (5.9) | 32 |
| Drone Synth, Drone / Chaos | 6 / 8 | 8 / 12 (8.4) | 16 / 24 |
| Wind & Rain | 8 | 16 (5.7) | 32 |
| Strings | 8 | 16 (8.0) | 32 |
| Plucked Strings | 8 | 32 (8.8) | 32 |
| Winds & Brass | 8 | 24 (8.9) | 32 |
| Voice Synth | 8 | 12 (8.9) | 32 |
| Bells & Mallets, Struck / Bowls | 8 | 20 (9.8) / 24 (7.5) | 32 |
| Layer Synth | new | 16, with Voice Synth as Body 12 (12 to 14) | 32 with Quality on Light |
| Sampler | new | 64 | 64 |
| Step Synth | 8 | 16 (4.5) | 16 |
| Drum Kit, Hand Drums | 11, 10 | 24, 16 | same |
| Bass Synth | 1 | 1, and "Chords" with 8 | same |
| FM Bass & Drums | new | 1, and "Up to six" | same |
| Lead Synth, Kick | 1 | 1 | 1. The window says "one note at a time" |

Two chords of four from two pads fill Drone Synth, three fill Voice Synth. Both keep the chord controls: one pad with a chord is what a drone is for.

**Bass Synth, "Chords":** eight copies of the voice, each with its own glide and accent. It is measured first. If eight notes cost more than 10 % mean, four.

## 2. The ladder: what a large chord may lose

Automatic is the start value; Best and Light are the other two words. In the window only.

| From | What happens |
|---|---|
| 9 notes | at most 3 players, singers or readers per note |
| 11 notes | at most 2 |
| 17 notes | 1. Thirty-two notes with one singer each are a choir by themselves |
| 25 notes | the quietest voices do their slow work every 64 samples and lose their highest partials |

- A **new** note takes the step that fits the chord. A sounding one changes only after release, 40 dB below the sum, or over 20 ms.
- The ladder does not start earlier for Voice Synth and Strings: the notes that already sound keep their players, so one player from the 9th note on would save only about 1 % of a core at ten notes [calculated]. Their limit is set per tool instead, section 5.
- Loudness stays: gain times the root of the ratio.
- The steps depend on the number of notes, so an export sounds like the performance. A second rule, load above 50 % of the block for 100 ms, is a safety net and is off in an export.
- Saving per voice: Voice Synth 4 singers to 1: 70 %, Strings 66 %, Winds & Brass 3 to 1: 67 %, Wavetable Synth 7 to 3 threads: 39 % [measured].

### Players who are people

New in the second round, wave 2, team Voices B, in Strings, Voice Synth and Winds & Brass. All our players start almost together, and that is what sounds most like a machine in our strings, brass and choir. [Report 32](../../../Inputs/research/32_orchestra_by_synthesis_or_free_recordings.md) (section C2) says how to change it; no list of work had taken it up.

| # | Change | Number |
|---:|---|---|
| 1 | **Late starts.** Each player starts a little later than the first, by a fixed row of numbers | 5 to 60 ms with a fast attack, 30 to 90 ms with a slow one. Today about 8 |
| 2 | **Players stop apart** | 10 to 60 ms |
| 3 | **Four chairs**: each player has a place left to right and an own body, slightly larger or smaller | four seats, four bodies |
| 4 | **Players follow the chord** as in the ladder above | 32 at most: up to 8 notes four each, 9 and 10 three, 11 to 16 two, then one |
| 5 | **A fourth brass player** | today three |
| 6 | **A wider choir** | likeness of left and right below 0.6 |
| 7 | **A plucked section**: Strings with a short pluck | one word more in Bite's list, if it fits; else a preset group |

Why four: 35 % of listeners say "ensemble" with three players, 78 % with four [read, report 32]. Order: starts and stops first, because they cost little; Strings, then Voice Synth, then Winds & Brass. New file `ct-dsp/src/section.rs`, owned by that team. The tests are those of report 32, a to g. **It happens before the reference recordings**, because it changes every held sound with more than one player. If the wave runs late, starts and stops alone stay in it.

## 3. The four chord controls

In 19 tools: all instruments except Bass Synth, Lead Synth, FM Bass & Drums, Drum Kit, Kick, Hand Drums and Step Synth. Page 4, always **Play, Glide, Chord, Voicing, Chord spread, Strum**; a tool without Glide moves up. One pad, one finger, one channel: the finger moves **all** notes of its chord.

```
keys -> Chord (adds notes) -> Voicing (moves them by octaves) -> Chord spread -> Strum (delays) -> voice pool
```

New file `ct-core/src/chord.rs`. It turns note lists into note lists and knows nothing of sound, so everything in it is tested without audio.

| Control | Choices | Start |
|---|---|---|
| **Chord** | Off, Octave, Fifth, Power, Major, Minor, Sus 2, Sus 4, Dim, Aug, Major 6, Minor 6, Major 7, Minor 7, Seventh, Major 9, Minor 9, Ninth, **Last held, In key 3, In key 4**, 3 spare | Off |
| **Voicing** | As played, Nearest, Open, Low root, 4 spare | As played |
| **Chord spread** | 0 to 100 % | 0 |
| **Strum** | -200 to 200 ms, from the first note to the last. Right: from below | 0 |

The value text of Chord names the key where one counts: "In key 3, C major".

- **The list is the one of the Max devices** (`m4l/builder/play.py`, `CHORDS`), same order, same notes. The Max module calls its third control Spread with Close, Open, Wide: 0, 50 and 100 % here.
- **Last held:** hold any chord for 0.3 s with this entry chosen; from then on one key plays it from the key you press. It is stored in the song.
- **In key 3, In key 4:** three or four notes stacked in thirds inside the scale. Key and scale stand in the window, one setting for all Openata tools of a session, C major at first. A plugin cannot read Live's scale [read, report 14]; the planned Max device Song Key could pass it on [memory, to be tried].
- **In key, and a finger that moves sideways.** A chord like Major or Minor 7 moves in parallel: all notes by the same way. In key 3 and In key 4 do not, because C-E-G pushed up two semitones would be D-F sharp-A, out of the key. There **every note goes along its own step of the scale**: C to D, E to F, G to A, in proportion to the finger. A quarter of the way to the next step is a quarter of the way for each note. The strip bends all chords in parallel, as on every instrument.
- **Nearest:** every note goes to the octave closest to the last chord; the sum of the ways is the smallest possible. Ties go down. The bass note stays the lowest.
- **Open:** the second note from below goes up an octave. **Low root:** the root again an octave lower.
- **Chord spread** lifts every second note, then every third, by an octave; at 100 % over three octaves. Never above key 115.
- **Strum:** harder strikes are quicker, down to half the time. Each gap differs by up to 10 %, repeatable per song place. Let go early and the rest is not played; with the pedal it is.
- **At most 8 notes from one pad, 32 in all.** The same key asked for by two pads sounds twice as two voices only if there is room; else once, and it ends with the second finger.
- **Play on One line:** the chord controls rest, and their value text says "One line".
- Later, not now: pressure adds notes. Its place is one of the spare entries of Press to.

**Why inside the instrument, when the Max devices Chords and Strummer exist?** Because the finger reaches all notes of its chord at once, because it works in every program, and because ten pads with four notes need only ten channels. The devices stay: they write real notes into the clip and play other makers' instruments.

**For large chords of any kind**

| What | Rule |
|---|---|
| Pressure as loudness | **Each finger has its full 6 dB**, in a chord of any size. The sum may rise by what one full finger brings, but by at least 3 dB: 6 dB with one note, 4 with two, 3 with three or more. Only what goes beyond is taken off, from all notes alike, in 35 ms. One finger of ten lifts the sum by 1.1 dB, so nothing is taken and the others stand still; ten full fingers get 3 dB each. Brightness and growl are never divided. **Swell stands outside this rule**: it is the way from silence, 13 to 14 dB in the engines today |
| Headroom | From the fifth note on, all notes get quieter together: gain (number of notes / 4) to the power of -0.35, that is -2.8 dB at 10, -4.2 at 16, -6.3 at 32 [estimate]. Up to four notes nothing changes. It lies before the guard and moves over 30 ms, so that the guard has little to do. Without it the ceilings take up to 11 dB off the largest Additive sounds and 7 off Voice Synth (KNOWN_FAULTS.md), and then one pressed finger ducks the other nine |
| Side | as pitch no dead way of ours, because Push has one. As anything else 0.15 semitones, and 0.3 with three or more notes held [estimate, for the day with Live] |
| Uneven fingers | The start of Fingers is Each. Layer Synth and String Machine start on **Hand**: each note takes the larger of its own finger and 60 % of the strongest, so that a weak little finger does not leave its note thin ([PUSH_GESTURES.md](../PUSH_GESTURES.md), section 4) |
| Start values | chosen for chords. Plucked Strings starts with Press to: Shimmer, not Bend, so that leaning on a chord does not put it out of tune |
| Low end | the lowest note stays in the middle |
| Movement | "Each its own": every note starts its wave at its own place, so that ten notes are not one machine ([PUSH_GESTURES.md](../PUSH_GESTURES.md), section 5) |
| Guard | the shared one, behind every pool, before the numbers go up. Nine instruments reach +2 to +6 dBFS with ten hard keys today [measured] |

## 4. Order of work

| # | Work | Team, wave | Size | Rule |
|---:|---|---|---|---|
| 1 | Expression waits for the next chunk of 32, notes do not | Fingers, 1 | S | first of all: it changes sounds by a hair and gives up to 5 times |
| 2 | Test for chords with moving fingers in `perf.rs` | Fingers, 1 | S | before anything else is claimed |
| 3 | Finger list and pool; rest when silent | Fingers, 1 | L | with the same number of voices first: difference to today below -60 dB for a phrase that steals nothing |
| 4 | Electric Piano, Synth, String Machine, Organ, FM Synth | Fingers, 1 | M | the first pack for the owner |
| 5 | Values that are saved but not shown to the host (state format 2) | Host, **first job of 1** | M | without it chords, Side and Curve have no place to be saved |
| 6 | `chord.rs` and its panel in the window | Fingers and Host, 1 | M | first as such values; the four controls get host numbers in wave 5 |
| 7 | Pressure as loudness, headroom, Hand, the strip | Fingers, 1 | M | in shared code, once |
| 8 | The other 24; the ladder in Voice Synth, Strings, Winds & Brass, Wavetable Synth; the strip in five engines | two teams, 2 | M each group | |
| 9 | Players who are people (section 2) | Voices B, 2 | M | before the reference |
| 10 | Reference recordings of all 2,277 presets | coordinator, end of 2 | S | nothing above changes after this |
| 11 | Faster engines: Struck, Terrain, Additive, Chaos, Wavetable, Voice, Strings | with their tool, 5 | M each | to reach the goal; each gets a new checksum and a reason, after its null test |

## 5. Numbers to pass

48 kHz, blocks of 64, release build, the quickest of 5 runs, start sound **and** heaviest preset. Every note moves in pressure, slide and side 100 times a second at free places.

| Test | Pass |
|---|---|
| 1, 4, 10, 16, 24, 32 notes | none missing up to the number in the table; lowest and highest always there |
| Load, start sound: **must** | 10 moving notes at most 8 % mean; the number under "First" at most 10.5 %; worst block at most 1.6 times the mean |
| Load, start sound: **goal** | 10 / 16 / 24 / 32 notes at 5 / 7 / 9 / 10 % mean. Report 36 expects these to miss it at first: Voice Synth 7.5, Chaos 7.1, Terrain 7.0, Wavetable Synth 6.8, Struck 5.4, Strings 5.3 at ten notes; Wavetable 10.2, Struck and Strings 8.0 at sixteen; FM Synth 9.1 at twenty-four. The faster engines of wave 5 are for them |
| Load, heaviest preset (1.4 to 2.3 times the start sound) | 15 % mean, 25 % worst at the number under "First". What stays above gets **fewer voices for this preset**, and the window says how many |
| 32 notes in one block | that block at most 30 % |
| New note over a full pool | first sound within 32 samples |
| Stealing | no 1 ms window above 8 kHz more than 6 dB over its neighbours; lowest and highest note within 1 dB |
| One finger of ten presses, slides, moves sideways, at velocity 0.7 **and 1** | its note changes by at least 3 dB in its own band; the other nine by less than -60 dB. The report says how much the guard took; more than 3 dB is a fault |
| Let go, then a new note on the same channel bends an octave | the tail moves by less than 1 cent |
| Same key on two pads, one lifted | the note goes on |
| Free places against the grid | load within 10 %, sound below -40 dB |
| 60 s after the last note | exactly silent, 0.02 % |
| 32 keys at full velocity and full pressure | peak at most 0 dBFS |
| **Chords:** all 20 entries, 12 keys, 4 voicings | note lists equal to a table; note-offs match in 10,000 random runs with pedal, no note hangs |
| **Nearest** | the same as trying all octaves, for 1,000 random pairs; the sum of the ways never larger than As played |
| **Strum** | within 1 sample of the calculated time; from -200 to 200 ms; stops when the key goes |
| One pad, Minor 9, full pressure, half a semitone sideways | all five notes move by the same, within 1 cent |
| One pad, In key 3 on C, two semitones to the right | C-E-G becomes D-F-A within 1 cent; so do the triads on all seven steps in all scales |
| Ten fingers pressed fully, Press on loudness | the sum rises by 3 dB ±0.5; one finger of ten: its note by 6 dB ±0.5 |
| A neutral strip | every sample identical |

**If a tool misses the load:** first fewer players per note, then a lighter engine at high note counts, then fewer voices for that tool. Never fewer without a word in the window. Layer Synth has limits of its own, in [its brief](film_instrument.md).

## Not settled

All loads above today's note counts are straight lines from 1 and 8 notes. How many messages a second a Push sends. Whether twice the dead way in chords feels right. Whether In key belongs here or only in the Max devices, once Live's scale can be read. What late starts and four bodies cost: the load table is made again at the end of wave 2. Whether 60 % is right for Hand.

## Sources

[Report 36](../../../Inputs/research/36_large_chords_and_load.md), [report 34](../../../Inputs/research/34_push_gestures.md), `Technical/m4l/DEVICE_GUIDE.md` ("Notes and fingers"), `Technical/docs/KNOWN_FAULTS.md`.
