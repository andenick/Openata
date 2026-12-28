# 36 Large chords and load

Code study of the 29 instruments, `ct-dsp`, `ct-core` and `ct-plugin`, with own load measurements. 28 December 2026.
Task: chords "of any number and any magnitude", with pressure, slide and bend on every note, "and they should all perform well".

## Ten lines that matter most

1. No instrument breaks the time limit today, because extra notes are thrown away. 16 of the 29 have 8 voices, one has 6, three have one. A chord of 32 notes on Vowel sounds its last 8. [read, measured]
2. The largest cost that can be avoided is not the voices but the **cuts**. `Technical/crates/ct-core/src/engine.rs:440` cuts the block at every pressure, slide and bend event. 32 moving fingers make about 12 cuts per block of 64 samples. [measured]
3. With events moved to the start of the block, 32 moving fingers cost Partials 4.1 % of a core instead of 21.7 %, Orbit 5.9 instead of 16.5, Vowel 6.5 instead of 14.4. One function changes; no sound code changes. **Do this first.** [measured]
4. If only the voice counts were raised to 32, 32 moving notes would cost 20.7 % on average over the 23 chord instruments, Orbit 56 %, Vowel 44 %. Without the cuts it is 11.3 % on average. [estimate from measured values]
5. After that, 11 instruments play 32 moving notes below 10 % of a core with nothing but a larger pool. Five need 5 to 20 % less, seven need 1.4 to 2.4 times the speed: Vowel, Thicket, Orbit, Loom, Rosin, Anvil, Partials. [estimate from measured values]
6. Heavy settings are the real danger. Vowel with four singers and 32 moving notes would need about 80 % on average, so its worst block would pass the limit of 1.33 ms. Fewer singers per note in large chords (4 to 1) saves 70 % per voice. [measured per voice, estimate for 32]
7. The shared allocator takes the **oldest** note first, so a chord played from the bass up loses its bass. It does not know loudness, and the new note waits 3 ms for the old one to fade. [read]
8. Voice handling exists in at least 9 variants (`pool.rs`, `poly.rs` twice, `hands.rs` three times, `voices.rs`, two private `keys.rs`), and 14 instruments guard themselves against one fault of the allocator. One pool replaces them. [read]
9. Five instruments never rest: Satchel 1.3 %, Bowl 0.7, Weather 0.7, Loom 0.3, Hearth 0.2 in silence. That is 3.2 of the 4.1 % that all 29 cost together when nobody plays. [measured]
10. Target for the tests: **32 notes, each with pressure, slide and bend 100 times a second, below 10 % of one core on average and 15 % in the worst block** of 64 samples at 48 kHz, on the 2.1 GHz test machine.

Marks: [measured] own measurement, [read] read in our code or documents, [estimate] calculated or judged, [memory] known but not checked here. Nobody has listened to anything for this report.

---

## A. How it was measured

- Machine: Intel Xeon at 2.10 GHz, 4 cores, shared with other teams (load average 10 to 14). The code is compiled for plain x86-64, so SSE2 with four numbers at a time. [measured, read: `Cargo.toml:33-44` has no processor setting]
- Library: a copy of the build the performance team had made at 04:36 for its own check (profile `tools`: optimised, without link-time optimisation). Nothing was built for this report.
- A small Python host loads the CLAP library and sends note and note expression events in blocks of 64 samples. It reads the **processor time of its thread**, plays each script 4 times (heavy settings 3, tails 2) and keeps the quickest run of every block. The same events go to Keel, an effect that does almost nothing, and that cost is taken off.
- An earlier run of three instruments (Vesper, Vowel, Loom) differed by about 4 % on average values (Vowel, 32 notes: 14.96 and 14.41 %). Worst blocks vary by up to 20 %, some of Vesper's by more.
- All sounds are the default sounds, Movement off. Heavy settings are in section D.
- Three scripts: **still** (keys held), **grid** (every finger sends pressure, slide and bend 100 times a second, all events at the start of the block), **free** (the same events at their own sample). 100 per second is an assumption. [estimate]
- 1 % of a core is 13.3 microseconds per block of 64 samples, or 437 processor cycles per sample.
- The 4-note phrase of `Technical/crates/ct-suite/examples/perf.rs` gives values that agree with the performance team's raw runs to about 0.1. The team had no finished report at 04:55, and `Outputs/performance/load.csv` holds only the 41 effects. [read]

## B. All 29 instruments: voices, next note, tail, finger, rest

"Oldest" means the rule of `ct-dsp/src/synth.rs:473-496`: same key again, else a free voice, else the oldest released, else the **oldest held** one, with a fade of 3 ms before the new note starts. Tail is what `tail()` tells the host. "Silent after" is the first check (at 0.1, 0.5, 1, 2, 5 and 10 s) with a peak below -100 dBFS after an 8-note chord was let go.

| Instrument (new tool) | Voices | The next note | Tail / silent after | Finger per voice | Common part rests? |
|---|---|---|---|---|---|
| Anvil (Bells & Mallets) | 8, `lib.rs:48` | oldest, `poly.rs` | 10 s / 2 s | yes; movement retunes 32 modes | yes |
| Bend (Digital Synth) | 10, `line.rs:11` | oldest, `hands.rs` | 5 / 0.5 | yes | yes |
| Bowl (Bells & Mallets) | 8, `lib.rs:46` | own `voices.rs:76`, 4 ms | 40 / 10 | yes | **no**, 0.71 % |
| Compass (Digital Synth) | 8, `pool.rs:6` | oldest, `pool.rs` | 10 / 5 | yes | yes, after 2 times the plate |
| Drawbar (Organ) | 24 keys, `wheels.rs:11` | oldest, `hands.rs` | 4.5 / 0.5 | per key; hardest finger moves amp and rotor | yes |
| Hearth (String Machine) | 32 keys, `tones.rs:138` | quietest released, else oldest, `machine.rs:122-133` | 8 / 5 | yes | partly, 0.20 % |
| Hollow (Texture Synth) | 6 nodes for all keys, `net.rs:5` | last 6 of 16 held keys sound, `keys.rs` | 20 / 10 | per node; hardest finger moves tone | yes |
| Loom (Digital Synth) | 8, `synth.rs:12` | oldest | 8 / 5 | yes | partly, 0.34 % |
| Mist (Texture Synth) | 8 and 128 grains, `lib.rs:46` | own `voices.rs:76` | 20 / 10 | yes, new grains follow | yes, after 1 s |
| Mosaic (Digital Synth) | 8, `pool.rs:6` | oldest | 10 / 5 | yes | yes |
| Nettle (Synth) | 1 | last key | 1.5 / 0.1 | one | yes |
| Orbit (Texture Synth) | 8, `pool.rs:6` | oldest | 10 / 5 | yes | yes |
| Palm (Hand Drums) | 10 heads, `lib.rs:45` | quietest head, `lib.rs:112` | 5 / 0.5 | per head | yes |
| Partials (Digital Synth) | 10, `bank.rs:10` | oldest, `hands.rs` | 8 / 2 | yes | nearly, 0.12 % |
| Pixel (Digital Synth) | 8, `lib.rs:79` | oldest | 5 / 5 | yes | yes, 0.06 % |
| Reed (Winds & Brass) | 8 with up to 3 players, `lib.rs:47` | oldest; default is one line | 5 / 2 | yes | yes |
| Rosin (Strings) | 8 with up to 4 players, `lib.rs:45` | oldest | 5 / 5 | yes | yes, 0.08 % |
| Rudiment (Drum Kit) | 11 slots, `lib.rs:80` | same pad, silent slot, oldest, `lib.rs:138-143` | 4 / 5 | per slot | yes |
| Satchel (Step Synth) | 8, `studio.rs:14` | oldest; sequencer keeps 6 keys | 6 / 10 | hardest finger for all | **no**, 1.3 % |
| Sextet (FM Synth) | 12, `fm.rs:11` | oldest, `hands.rs` | 8 / 0.5 | yes | yes |
| Tether (Texture Synth) | 8, `lib.rs:48` | oldest, `poly.rs` | 8 / 5 | yes | yes |
| Thicket (Texture Synth) | 8, `pool.rs:6` | oldest | 10 / 5 | yes | yes |
| Thud (Kick) | 1 | restarts | 5 / 0.1 | one | yes, 0.1 % |
| Tine (Electric Piano) | 16, `lib.rs:44` | oldest, `poly.rs` | 4 / 2 | yes | yes, after 3 s |
| Vesper (Synth) | 12, or 6 pairs, or 3 fours, `keys.rs:6` | oldest released, then pedal, then any; no fade, `keys.rs:80` | 10 / 1 | per voice | yes |
| Vowel (Voice Synth) | 8 with up to 4 singers, `lib.rs:44` | oldest | 6 / 5 | yes | yes |
| Wand (Voice Synth) | 1, plus up to 2 harmony lines | last key | endless / 5 | one | yes |
| Weather (Texture Synth) | 8 and 96 drops, `lib.rs:47` | own `voices.rs:76`; quietest drop | 20 / 10 | yes, drops follow bend | **no**, 0.67 % |
| Zither (Strings) | 8 with 2 strings each, `lib.rs:45` | oldest, `poly.rs` | 15 / 10 | yes | yes |

[read: voices, rules, tail, finger; measured: silent after, rest]

How a finger is held. `ct-core/src/touch.rs` keeps bend, pressure and slide for 128 keys and again for 16 MIDI channels. Every voice has a `Finger` that follows its key: bend in 3 ms, pressure and slide in 8 ms, once per chunk of at most 32 samples (`touch.rs:99`). After release, pressure and slide freeze. This is right and can stay. Limits: [read]

- MIDI with a channel per note gives 15 notes their own bend. Notes 16 and up share a channel, so they share a bend. Pressure by key works for all 128. In hosts with note expression there is no such limit.
- The same key on two channels uses one place: the later channel wins for both notes.
- Satchel, Drawbar and Hollow let the hardest finger move shared parts. That is musical (one rotor, one network), but the window must say so.

What happens with 32 notes at once on 8 voices: notes 1 to 8 start, notes 9 to 16 wait behind them, notes 17 to 32 overwrite the waiting ones (`synth.rs:488-496`). 16 notes are never heard, 8 are heard for 3 ms. [read]

Two more faults in the allocator: [read]

- `all_notes_off` sets the gain of a voice that is just fading back to 1 (`synth.rs:553-567`). That is a step in the sound.
- `voice_finished` frees a voice that already belongs to a new note (`synth.rs:568`). It is in KNOWN_FAULTS; 14 instruments work around it.

## C. Cost of one voice and of the common part

Percent of one core, 48 kHz, blocks of 64. **Common** and **voice** come from 1 and 8 held notes. **Moving** is a voice whose finger moves (grid). **Start** is what one more note adds to the block in which it starts. **Cut** is the time one additional cut costs with 8 voices sounding. The last columns say what 10, 16, 24 and 32 moving notes would cost if all of them sounded: with cuts as today, and without them (grid). [measured to 8 notes; beyond the voice limit: estimate]

| Instrument | Common | Voice | Moving | Start | Cut, us | Today's cuts: 10 / 16 / 24 / 32 | No cuts: 10 / 16 / 24 / 32 |
|---|---|---|---|---|---|---|---|
| Vowel, 2 singers | 0.76 | 0.55 | 0.68 | 0.75 | 7.4 | 10.1 / 17.6 / 29.7 / **44.0** | 7.5 / 11.6 / 17.0 / 22.4 |
| Thicket | 0.83 | 0.59 | 0.63 | 0.72 | 1.9 | 7.9 / 12.8 / 20.2 / 28.4 | 7.1 / 10.9 / 15.9 / 20.9 |
| Orbit | 0.82 | 0.62 | 0.62 | 0.68 | 11.0 | 11.0 / 20.3 / 36.3 / **56.0** | 7.0 / 10.8 / 15.7 / 20.7 |
| Loom, unison 3 | 1.14 | 0.52 | 0.57 | 0.74 | 3.3 | 8.1 / 13.3 / 21.6 / 31.2 | 6.8 / 10.2 / 14.8 / 19.3 |
| Rosin, 2 players | 0.91 | 0.43 | 0.44 | 0.69 | 4.9 | 7.1 / 12.4 / 21.3 / 32.0 | 5.3 / 8.0 / 11.5 / 15.1 |
| Anvil | 0.98 | 0.15 | 0.44 | 0.33 | 0 | 5.4 / 8.0 / 11.5 / 15.1 | 5.4 / 8.0 / 11.5 / 15.1 |
| Partials, 64 partials | 0.14 | 0.42 | 0.43 | 0.52 | 18.1 | 9.7 / 15.3 / 22.6 / 29.7 | 4.4 / 6.9 / 10.3 / 13.7 |
| Tether | 0.83 | 0.32 | 0.35 | 0.70 | 1.1 | 4.7 / 7.4 / 11.2 / 15.4 | 4.3 / 6.5 / 9.3 / 12.1 |
| Sextet | 0.44 | 0.35 | 0.36 | 0.39 | 3.1 | 5.0 / 8.3 / 13.3 / 18.8 | 4.0 / 6.2 / 9.1 / 11.9 |
| Reed, chords, 1 player | 1.24 | 0.31 | 0.32 | - | 2.3 | 5.1 / 7.7 / 11.5 / 15.5 | 4.4 / 6.3 / 8.9 / 11.4 |
| Weather | 0.60 | 0.25 | 0.32 | 0.14 | 4.4 | 5.8 / 10.7 / 19.1 / 29.6 | 3.8 / 5.7 / 8.3 / 10.8 |
| Bend | 0.43 | 0.31 | 0.31 | 0.35 | 1.5 | 4.2 / 6.9 / 11.2 / 16.1 | 3.6 / 5.4 / 7.9 / 10.4 |
| Bowl | 0.71 | 0.28 | 0.28 | 0.37 | 2.5 | 4.4 / 7.3 / 11.9 / 17.4 | 3.5 / 5.3 / 7.5 / 9.8 |
| Compass | 0.82 | 0.27 | 0.27 | 0.86 | 2.5 | 4.4 / 7.4 / 12.3 / 18.1 | 3.5 / 5.1 / 7.2 / 9.4 |
| Zither | 1.31 | 0.14 | 0.23 | 0.39 | 1.5 | 4.2 / 6.0 / 8.7 / 11.6 | 3.7 / 5.1 / 6.9 / 8.8 |
| Mosaic | 0.78 | 0.22 | 0.23 | 0.23 | 2.3 | 3.9 / 6.5 / 10.8 / 16.0 | 3.0 / 4.4 / 6.2 / 8.1 |
| Mist | 0.68 | 0.18 | 0.22 | 0.26 | 2.8 | 4.0 / 7.1 / 12.4 / 18.8 | 2.9 / 4.2 / 5.9 / 7.6 |
| Satchel | 1.54 | 0.18 | 0.19 | 0.31 | 1.5 | 3.9 / 5.8 / 8.7 / 12.1 | 3.4 / 4.5 / 6.0 / 7.5 |
| Vesper | 0.34 | 0.22 | 0.22 | 0.29 | 1.0 | 2.9 / 4.9 / 7.9 / 11.3 | 2.5 / 3.8 / 5.5 / 7.3 |
| Drawbar | 2.18 | 0.10 | 0.13 | 0.13 | 2.3 | 4.0 / 5.5 / 7.6 / 10.0 | 3.3 / 4.1 / 5.1 / 6.1 |
| Tine | 2.13 | 0.08 | 0.09 | 0.17 | 1.8 | 3.7 / 5.2 / 7.8 / 11.0 | 3.1 / 3.6 / 4.3 / 5.0 |
| Hearth | 2.10 | 0.07 | 0.07 | 0.08 | 2.1 | 3.5 / 5.1 / 7.8 / 11.3 | 2.8 / 3.2 / 3.7 / 4.3 |
| Pixel | 0.12 | 0.07 | 0.08 | 0.09 | 1.1 | 1.3 / 2.3 / 4.0 / 6.0 | 0.9 / 1.4 / 2.0 / 2.7 |

The other six do not grow with the chord: Hollow 2.0 %, Nettle 2.3, Wand 1.3 to 1.6, Palm 1.5 to 2.0, Rudiment 1.1 to 2.9, Thud 0.2 (still, 1 to 32 notes). [measured]

**Check of the calculation.** Hearth has 32 keys, so its 32-note value could be measured: 4.4 % without cuts (calculated 4.3) and 9.5 % with cuts (calculated 11.3). Drawbar with 24 keys: 5.0 (5.1) and 8.5 (7.6). Tine with 16: 3.6 (3.6) and 5.0 (5.2). So the values without cuts are good to about 7 %, those with cuts to about 20 %.

**What was measured with the voice limits of today**, 32 fingers moving, events at their own sample, mean / worst block: Partials 21.7 / 29.8, Orbit 16.5 / 22.7, Vowel 14.4 / 18.4, Drawbar 9.8 / 12.3, Hearth 9.5 / 12.5, Loom 9.2 / 11.5, Rosin 9.1 / 11.2, Sextet 8.7 / 10.8, Thicket 7.7 / 8.8, Weather 7.5 / 10.6, Tine 6.4 / 7.9. These figures are paid for 8 to 32 sounding notes; events of notes that were thrown away cost as much as the others.

## D. Where the time limit breaks

The limit is 1.333 ms per block of 64 at 48 kHz. Our goals are 3 % mean and 8 % worst block (`Technical/docs/KNOWN_FAULTS.md`); the plugin guide allows eight-voice instruments 15 % (`PLUGIN_GUIDE.md:44`). [read]

**Default sounds, all notes sounding, moving, cuts as today.** First chord size with a worst block above 8 %: Orbit 6, Partials 6, Vowel 7, Loom 8, Thicket 9, Rosin 10, Weather 10, Reed 12, Anvil 13, Sextet 13, Bend 14, Mist 14, Bowl 15, Compass 15, Tether 15, Satchel 15, Mosaic 16, Zither 19, Drawbar 20, Hearth 20, Tine 21, Vesper 22, Pixel 32. First size with a **mean** above 15 %: Orbit 13, Vowel 15, Partials 16, Loom 18, Rosin 19, Thicket 19, Weather 21. [estimate from section C]

So: at 10 notes 7 instruments are at or over the goal for the worst block. At 16 notes 17 are. At 24 all but Pixel are, and with 32 notes Orbit and Vowel take about half a core.

**Heavy settings** [measured to 8 notes, estimate for 32]:

| Setting | One voice | 8 notes, cuts | 32 notes, cuts as today | 32 notes, no cuts |
|---|---|---|---|---|
| Vowel, 4 singers | 1.08 | 12.8 / worst 16.0 | **80** | 38 |
| Vowel, 1 singer | 0.33 | 6.0 / 7.6 | 36 | 14 |
| Rosin, 4 players | 0.77 | 9.3 / 11.5 | 57 | 27 |
| Rosin, 1 player | 0.26 | 3.7 / 4.5 | 20 | 10 |
| Loom, unison 7 | 0.85 | 10.0 / 12.7 | 50 | 31 |
| Loom, unison 1 | 0.37 | 4.9 / 6.1 | 23 | 14 |
| Reed, 3 players | 0.95 | 10.1 / 12.0 | 47 | 32 |
| Partials, 96 partials | 0.57 | 9.7 / 13.9 | 44 | 18 |

The worst block is about 1.3 times the mean at 32 notes. Vowel with 4 singers would therefore reach the limit alone, before anything else in the Set runs. The heaviest presets with ten keys (KNOWN_FAULTS) are 1.4 to 2.3 times as dear as the default sounds, so no gate may be set on default sounds alone. [read, estimate]

**A chord that starts in one block.** 32 starts in one block of 64 would cost Compass 29 %, Loom 26, Vowel 25, Rosin, Tether and Thicket 24, Orbit 23. That does not break the limit, but it is the worst block of the piece. [estimate from the "start" column]

**After release.** Released voices cost as much as held ones until they are silent. Thicket still takes 6.0 % half a second after an 8-note chord, Compass 3.0, Orbit 3.6, Zither 2.3 after a full second. In a run with the pedal down the tails, not the fingers, fill the pool. [measured]

## E. Why cuts are so dear

`engine.rs:434-441`: the next chunk ends at the next event, whatever it is. `ct-plugin/src/audio.rs:13` already forbids this for knobs ("so a block is never cut into slivers", at least 16 samples), but not for notes and expression. [read]

32 fingers, 3 values, 100 per second are 9,600 events a second, about 8,700 different samples. Normal work is 1,500 chunks a second. So the control code runs up to 6.8 times as often as planned. [estimate]

- **Partials**: 18 us per cut with 1 voice and with 8. The table for all partials depends on the chunk length and is rebuilt whenever the length changes: `partials/src/bank.rs:253` (`made != Some((key, n))`). [measured, read]
- **Sextet** has the same pattern: `sextet/src/fm.rs:377` (`rates.key != (recipe, to - from)`). [read]
- **Orbit**: 1.2 us per voice and cut. `orbit/src/lib.rs:366-375` reads the terrain at 24 places, for two sides, in every chunk. [measured, read]
- **Vowel** 0.73 us, **Weather** 0.68, **Rosin** 0.61, **Loom** 0.43, **Mist** 0.40 per voice and cut. [measured]

The same figures show how much of a voice is control work at the normal rate: Weather 40 %, Tine 41, Mist 34, Orbit 30, Rosin 21, Vowel 20, Mosaic 19, Compass 17, Loom 12, Vesper 10, Thicket 7. [estimate from measured values]

DECISIONS.md line 24 says that cutting at notes costs "about 1 %". That is right for notes. It is wrong for expression.

## F. Work done per voice that could be done once

| Place | What is repeated | Once per |
|---|---|---|
| `ct-core/src/touch.rs:99-106` | two `exp` per voice for the times 3 ms and 8 ms | chunk |
| `orbit/src/lib.rs:344`, `thicket/src/lib.rs:274`, `mosaic/src/lib.rs:222`, `pixel/src/lib.rs:253`, `tether/src/voice.rs:202,215` | `Adsr::set` with the same four times, three `exp` each. Compass does it right: only when a time changed (`compass/src/lib.rs:326`) | change of a knob |
| `loom/src/synth.rs:191-197`, `loom/src/voice.rs:355-356` | `log2` of the cutoff, drive and resonance for each voice; a `tan` and an `exp2` every 8 samples per voice | chunk; four voices at a time |
| `mist/src/lib.rs` | `exp` for 20 ms, cloud settings for size, density and shape | chunk, if the finger does not move them |
| `weather/src/wind.rs` | the share of each harmonic and its sum, `exp` of the hiss filter | chunk, if colour is not moved |
| `hearth/src/tones.rs:253, 266, 277-283` | the corner at 900 Hz and three rates per key; `power()` twice per key | chunk; only when a register or finger moved |
| `rosin/src/voice.rs`, `vowel/src/voice.rs`, `reed/src/voice.rs` | `2f32.powf` for each player; loops that call `env.tick()` 32 times to use the last value | `fast_exp2` in lanes; a jump over n samples in `Adsr` |
| `vesper/src/synth.rs:231-237` | slow wander of all 12 voices, also of silent ones | sounding voices |
| `anvil/src/voice.rs:161-188` | pressure or slide retunes all 32 modes in every chunk: a moving voice costs 0.44 instead of 0.15 % | change above 1 cent, half of the modes per chunk |
| `partials/src/bank.rs:253`, `sextet/src/fm.rs:377` | tables that depend on the chunk length | chunk length 32; short chunks use a power of the same table |
| `ct-dsp/src/synth.rs:577-597` | glide and fade of all N voices for **every sample**, also when nothing glides | chunk |

The shared constants are worth about 0.1 to 0.3 % at 32 voices, not more. They are worth doing because the pool will do them anyway. The large items are Anvil, Orbit, Partials and Loom. [estimate]

## G. Vector instructions today

- No use of processor-specific instructions, no detection at run time, no `mul_add`. Everything relies on plain arrays that the compiler turns into SSE2 or, on Apple computers, NEON. Both have four numbers per register. [read, memory for NEON]
- **Across voices** only: Vesper's filters (four voices, `vesper/src/synth.rs:292`), Reed's tubes (`reed/src/bore.rs:256`, `run::<4>`), Hollow's network (8 lanes, 6 used).
- **Inside a voice**: Partials (8 partials at a time), Anvil and Rosin (modes in fours), Bowl (12), Palm (16), Mosaic, Weather (8 lanes of wind), Thicket (3 systems in 4 lanes), Vowel (28 pieces of the throat).
- **One number at a time**: Orbit's path and terrain, Loom's filter (f64), Tether, Zither, Tine's pickup, all envelopes, most output stages.
- How good can it get: Partials needs 184 cycles per sample for a voice of up to 64 partials, about 3 cycles per partial. That is what well-filled lanes reach. Orbit needs 271 cycles for two readers. [measured, derived]
- **A warning from Reed.** Four tubes together cost 1.30 %, one tube alone about 0.40 %. Working in fours gains only about 1.2 times. [measured, derived] The likely reason: the reads from the delay lines and the output stage of each player (`reed/src/voice.rs`, `add`) stay scalar. So lanes pay only if the **whole** voice goes through them. [estimate]
- Vesper gives free voices out in rotation (`keys.rs:80-95`), so notes that overlap scatter over the groups of four, and one voice in a group costs the filter work of four. [read]

---

# What follows for us

## 1. Expression waits for the next chunk, notes do not

`Technical/crates/ct-core/src/engine.rs:434-446`:

- A chunk ends at the next **note on, note off, pedal or all-off**, not at pressure, slide, bend or wheel.
- Chunks lie on a fixed grid of 32 samples, counted from the start of the block. After a note in the middle, the next chunk ends at the grid line again. Tables that depend on the length are then built once.
- All expression events that fall inside a chunk are handed over at its start, in their order. Because a chunk ends at each note, no value can slip past its note.
- Of several values for the same key and kind in one chunk, only the last is kept.

A value then comes at most 31 samples early, 0.65 ms. The `Finger` smooths over 3 and 8 ms, so this cannot be heard. [estimate]

Gain at 32 moving notes: section C, last two columns. Today's voice counts gain at once: Partials 21.7 to 4.1 %, Orbit 16.5 to 5.9, Vowel 14.4 to 6.5, Drawbar 9.8 to 5.0, Hearth 9.5 to 4.4, Loom 9.2 to 5.8. [measured]

Order: this changes sounds with moving fingers by a hair, so it is not "every sample identical". It has to be done **before** the reference recordings of the rebuild are frozen (`REBUILD.md:204` and `:415`), or wait until wave 5. Recommendation: before.

## 2. One voice pool

New file `Technical/crates/ct-dsp/src/pool.rs` (later `oa-dsp`). It replaces `synth.rs:315-613`, the four `pool.rs`, the four `poly.rs`, the four `hands.rs`, the three `voices.rs` and the self-made guards. It works per chunk, not per sample.

What it holds for each voice: key, channel, note id, state (held, pedal, released, leaving), age, `Finger`, pitch with glide, gain at start and end of the chunk, and **loudness** (mean square over 20 ms, handed back by the instrument after each chunk).

Rules:

1. **Spare voices.** The pool has a few more places than notes: 4 for up to 16 notes, 8 for 32. A stolen note fades in its own place, and the new one starts at once in a spare one. No more 3 ms wait. The fade takes 5 ms, shaped like half a cosine. If no spare place is left, the quietest leaving voice ends in one chunk.
2. **Who goes.** Take the first group that is not empty, and in it the quietest voice, not the oldest:
   a. released and more than 60 dB below the whole sound;
   b. released, more than 40 dB below the whole sound;
   c. released, quietest;
   d. held by the pedal only, quietest;
   e. held keys, but never the lowest, the highest, one that is pressed or moved in the last 200 ms, or one younger than 50 ms. Among the rest a note that has an octave below it goes first, because that note covers it.
   f. Only if nothing is left: the quietest of all except the lowest.
3. **Silent tails leave early.** A released voice that stays 60 dB below the sum for 100 ms ends with a 5 ms fade. This keeps the pool free in a run with the pedal down and saves the cost shown in section D.
4. **A stolen key that is still down comes back** when a place is free, with a rise of 30 ms at the level it would have now. For sounds that sustain (organ, strings, pads, winds, voices), never for struck or plucked ones.
5. **Full groups first.** New notes fill groups of four that are already partly busy. This is the opposite of Vesper's rotation. Vesper's idea, that each voice has its own character, stays: the character belongs to a counter, not to the place.
6. **Two notes on one key** are two notes when channel or note id differ.
7. **Handing over is the pool's business.** "Voice finished" carries the number of the note. A late message for an old note does nothing. The 14 guards go.
8. **All notes off** fades 5 ms and never raises a gain.

The levels -60, -40 dB and the times are starting values. They must be checked by ear and by the tests in section 7. [estimate]

**Loud chords.** Ten hard keys already reach +2 to +6 dBFS on nine instruments without a ceiling (KNOWN_FAULTS). 32 notes add about 5 dB to 10 notes. The shared `guard.rs` has to stand behind every pool before the counts go up. [read, estimate]

## 3. How many voices

"Now" needs only steps 1 to 4 of section 6 and stays below about 10 % without cuts. "Goal" needs the lanes or the ladder. Load for moving notes, default sound. [estimate from section C]

| Instrument | Today | Now (load) | Goal | What the goal needs |
|---|---|---|---|---|
| Hearth | 32 | 61 (6.2 %) | 61 | all keys of a string machine |
| Drawbar | 24 | 48 (8.1) | 61 | an organ has no voice limit |
| Tine | 16 | 32 (5.0) | 48 | tails under the pedal |
| Vesper | 12 | 32; 16 pairs; 8 fours (7.3) | 32 | - |
| Compass, Mosaic | 8 | 32 (9.4, 8.1) | 32 | - |
| Zither | 8 | 32 (8.8) | 32 | - |
| Pixel | 8 | 32 (2.7) | 32 | - |
| Bowl | 8 | 24 (7.5) | 32 | tails of 10 s |
| Mist | 8 | 24 (5.9), 256 grains | 32 | grains shared by loudness |
| Satchel | 8 | 16 (4.5) | 16 | the sequencer needs 6 |
| Bend, Sextet, Tether | 10, 12, 8 | 24 (7.9, 9.1, 9.3) | 32 | 5 to 20 % less per voice |
| Reed | 8 | 24, one player (8.9) | 32 | players from the ladder |
| Weather | 8 | 16 (5.7) | 32 | 96 drops stay shared |
| Partials | 10 | 20 (8.6) | 32 | 1.4 times the speed |
| Anvil | 8 | 20 (9.8) | 32 | retune only when needed |
| Rosin | 8 | 16 (8.0) | 32 | one player per note in large chords |
| Loom | 8 | 16 (10.2; 2 readers above 8 notes) | 32 | 2 times |
| Orbit | 8 | 12 (8.3) | 32 | 2.2 times |
| Thicket | 8 | 12 (8.4) | 24 | 1.6 times; 32 would need 2.2 |
| Vowel | 8 | 12 (8.9) | 32 | 2.4 times, most of it from the ladder |
| Hollow | 6 nodes | 8 nodes: two lanes rest today, so nearly free | 16 nodes | a second group of 8 |
| Palm, Rudiment | 10, 11 | 16, 24 | same | rolls and flams on many pads |
| Nettle, Thud, Wand | 1 | 1 | 1 | one line by nature; chords come from Synth Lite, Vowel |

32 is enough: ten fingers, a pedal, and tails. Notes beyond 32 are the quietest of a full sound. The rule for "any number" is therefore: **no note is dropped without a word; the note nobody hears leaves.** The window shows the number of sounding notes.

## 4. Quality ladder

Steps from dear to cheap. Each instrument lists its own; the pool decides which step a voice is on.

| Step | What changes | Measured saving per voice |
|---|---|---|
| 0 | everything | - |
| 1 | voices 40 dB below the sum: control work every 64 samples | half of the control share: Orbit 15 %, Weather 20, Vowel 10, Loom 6 [estimate] |
| 2 | fewer players per note: at most 16 singers, players or groups of readers in all, at least one per note | Vowel 4 to 1: 70 %, 2 to 1: 40 %. Rosin 4 to 1: 66 %, 2 to 1: 40 %. Reed 3 to 1: 67 %. Loom 7 to 3: 39 %, 3 to 1: 29 % [measured] |
| 3 | fewer partials or modes: the upper ones of the quietest voices. Partials 96 to 64 | 26 % [measured] |
| 4 | half the inner rate for middle voices. Sextet does this today for dull notes (`fm.rs:238`, `full`) | Sextet up to 50 % of the oscillator part [estimate] |
| 5 | one shared room of the small kind instead of the large one | 0.5 to 0.8 % once, not per voice [estimate] |

Large chords lose nothing by step 2: 32 notes with one singer each are a choir by themselves.

Rules against clicks and surprises:

- **When.** By number of sounding notes first: above 8, above 16, above 24. This is the same in every run, so an export sounds like the performance. Load comes second, as a safety net: if the plugin needs more than 50 % of the block time over 100 ms, go one step down. Go back after 2 s below 25 %.
- **Only at safe moments.** A new note takes the step that is right for its chord size. A sounding note changes only (a) after release, (b) when it is 40 dB below the sum, or (c) with a crossfade of 20 ms in which both forms run. At most two voices crossfade at a time, so the change never costs more than two voices.
- **Equal loudness.** Power per note stays the same when players leave: gain times the root of the ratio.
- **Never in an export.** With the host in offline mode the load rule is off and step 0 holds everywhere, or the note rule holds if the user wants the same sound. CLAP and VST3 both tell the plugin about offline rendering. [memory] No code reads this today. [read]
- **Visible.** Three choices in the menu: "Best", "Automatic" (default), "Light".

## 5. Voices in groups of four or eight

- New file `ct-dsp/src/lanes.rs`: `F4` and `F8` as plain arrays with `#[inline(always)]` operations, masks instead of branches, `exp2`, `tan`, `sine` in lanes. SSE2 and NEON compile `F8` into two registers. No outside library is needed.
- **AVX2 when the processor has it.** The same generic function is compiled a second time with `target_feature(enable = "avx2")`, chosen once in `prepare` and called through a function pointer per chunk. All results stay the same to the last bit as long as fused multiply-add is **not** used. So no FMA: the sample-identical tests of the rebuild must pass on every machine.
- Expected gain: 1.3 to 1.6 times on loops that already work in eights (Partials, Bowl, Palm, Mosaic, Weather, Vowel's throat). Nothing on Apple computers. [estimate]
- **Layout.** Values of four voices side by side: `phase: F4` instead of `[Voice; 4]`. One envelope of the pool (attack, decay, sustain, release, fade, gain) for four voices at once, once per 8 samples with straight lines between.
- **Whole voices only.** After Reed's 1.2 times: first oscillators, filter, envelope and output stage together, or not at all.

By instrument:

| Instrument | What to do | Goal per moving voice |
|---|---|---|
| Vowel | tubes of different length step at different moments, so singers cannot share lanes. Use 8 lanes along the 28 pieces, plus ladder step 2 | 0.68 to 0.30 |
| Orbit | look at the ground every fourth chunk, voices in turn (`lib.rs:366`); then four voices with two sides each in eights. Terrain reads stay scalar | 0.62 to 0.30 |
| Thicket | the fourth lane is empty (`chaos.rs:131`). Two voices with the same number of small steps in eights; filters in fours | 0.63 to 0.40 |
| Loom | filter in f32 and fours as in Vesper, `tan` in lanes; two readers above 8 notes | 0.57 to 0.30 |
| Rosin | ladder step 2 alone reaches it | 0.44 to 0.27 |
| Anvil | retune by need | 0.44 to 0.25 |
| Partials | control work of the partials every 64 samples; 48 partials above 16 notes | 0.43 to 0.30 |

10 % for 32 notes allows about 0.28 % per voice with 1 % for the common part. Thicket misses it, so it stops at 24 notes. All goals: [estimate]

No threads of our own: they would compete with the host's threads for the same cores, and VST3 offers no shared ones. [memory]

## 6. Order of work

| # | Work | Files | Expected gain |
|---|---|---|---|
| 1 | Expression on the chunk grid | `ct-core/src/engine.rs:434-446` | 32 moving notes: 20.7 to 11.3 % on average of 23 instruments if all sound; today's counts: up to five times less |
| 2 | Rest when silent | `satchel/src/studio.rs:337`, `bowl/src/lib.rs:119`, `weather/src/lib.rs:275`, `loom/src/synth.rs:225`, `hearth/src/machine.rs:257`; pattern: `mist/src/lib.rs:497-504`. Then let `engine.rs:498` rest instruments too | silence: 4.1 to below 0.9 % for all 29 |
| 3 | Load test for chords | `ct-suite/examples/perf.rs` | makes the rest provable |
| 4 | Pool with loudness, spare voices, one guard; same voice counts as today | `ct-dsp/src/pool.rs`, 23 instruments | no lost bass, no 3 ms wait, tails end early: 1 to 3 % less after large chords [estimate] |
| 5 | Raise the counts of the 11 light ones, then to the "Now" column | constants in section B | 24 to 61 notes |
| 6 | Players by chord size (ladder 2) for Vowel, Rosin, Reed, Loom | their `voice.rs` | 29 to 70 % per voice |
| 7 | Anvil retune, Orbit survey, Partials and Sextet tables, constants of section F | see section F | Anvil 40 %, Orbit 22 %, Partials 10 % per moving voice |
| 8 | Lanes: Loom, Thicket, Orbit, then envelopes of the pool | `ct-dsp/src/lanes.rs` | 1.5 to 1.8 times |
| 9 | AVX2 as a second copy | `ct-dsp/src/lanes.rs` | 1.3 to 1.6 times on the lane parts |
| 10 | Ladder steps 1, 3, 4 and the load rule | pool | safety net |

Steps 1 to 3 belong before the freeze. Steps 4 to 10 fit wave 5, team Parts (`REBUILD.md`, rows 6 and 16). Step 5 changes no single note, so old presets stay identical up to their old voice count.

## 7. Tests with numbers

Machine for the limits: 2.1 GHz, SSE2 path, 48 kHz, blocks of 64, release build, quickest of 5 runs, thread time. Each on the default sound **and** on the dearest preset of the instrument.

| Test | Passes when |
|---|---|
| `chord_load`, 10 / 16 / 24 / 32 notes, each with pressure, slide and bend 100 times a second at free samples | mean at most 5 / 7 / 9 / **10 %**, worst block at most 8 / 10 / 13 / **15 %** of one core. All notes sound (or the count of section 3) |
| `chord_load_heavy`, dearest preset, 32 notes, ladder on "Automatic" | mean at most 15 %, worst block at most 25 % |
| `events_free_or_grid`: the same movement at free samples and at the start of the block | load differs by less than 10 %; sound differs by less than -40 dB below the note |
| `chord_start`: 32 notes on in one block | that block at most 30 % |
| `steal_silent`: full pool of released tails, new note; compared with a pool twice as large | difference at most -40 dB below the sum; no 1 ms window above 8 kHz more than 6 dB over its neighbours |
| `steal_keeps_edges`: a chord of N, then N/2 more notes one by one | level of the lowest and the highest key at their own pitch stays within 1 dB |
| `steal_at_once`: note on over a full pool | first sound in the same chunk, at most 32 samples later. Today at least 144 |
| `held_note_returns` | a stolen held key of a sustaining sound is back within 50 ms after a place is free |
| `one_finger_one_note`: 32 notes, press, slide or bend one | the other 31 change by less than -60 dB |
| `chord_isolated_16`: 16 notes on 15 channels | the shared bend is the only shared thing, and the guide says so |
| `ladder_no_click`: every step, up and down, during a held chord | no 1 ms window above 8 kHz more than 6 dB over its neighbours; loudness within 0.5 dB |
| `ladder_repeatable`: two runs of the same notes, and an export | every sample identical with the load rule off |
| `silence_is_free`: 60 s after the last note | at most 0.02 % for each of the 29; output exactly zero |
| `all_off_no_step` during a steal | no gain rises |
| `lanes_identical`: SSE2 against AVX2 | every sample identical |
| `block_size`: 32, 64, 128, 1024 | difference at most -100 dB |
| `loud_chord`: 32 keys at full velocity | peak at most 0 dBFS |

What the first test would say if only the counts were raised today: with 32 notes Pixel and Hearth would pass, Drawbar would just miss, the other 20 would fail. After step 1 it would pass on 11, and on 16 after savings of 5 to 20 % per voice. [estimate; Hearth measured]

## 8. Assumptions and open points

- 100 values per second, finger and direction are assumed. If Push sends fewer, or Live thins them out, cuts cost less today. The grid makes the answer unimportant.
- How Live hands pressure, slide and bend to a VST3 plugin inside a block (true sample position or start of block) can only be seen in Live. Add it to the test plan for the day with Live.
- The path through the VST3 wrapper was not measured, only CLAP.
- Everything above the present voice limits is a straight line drawn from 1 and 8 notes. More voices also need more cache memory, which could make them dearer.
- The machine was busy. Thread time and the quickest of several runs take most of that away, not all.
- "Nobody hears it" is a claim about ears. The numbers in section 2 are starting points until somebody has listened.

## Sources

Own code, read on 28 December 2026: `Technical/crates/ct-core/src/engine.rs`, `touch.rs`; `Technical/crates/ct-dsp/src/synth.rs`; `Technical/crates/ct-plugin/src/audio.rs`; `Technical/crates/ct-suite/examples/perf.rs`; the sources of the 29 instruments in `Technical/plugins`; `Technical/docs/PLUGIN_GUIDE.md`, `KNOWN_FAULTS.md`, `DECISIONS.md`, `REBUILD.md`, `tools.json`; `Technical/docs/evidence/vst3_per_note_*.txt`; `Technical/docs/evidence/rebuild/2_instruments.md`. Own measurements on the same day, described in section A. No web pages were used.
