# Snippet: short recordings it makes of itself

**Status: planned, wave 5.** Nothing of it exists. Report 09 calls it Snapshot. Slug `snippet`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number.

**In one sentence.** It plays a few short recordings, made by our own models, across too many keys on purpose, because that is what early samplers sounded like.

## Why people love the original

After the M1 piano and organ, the Fairlight's hit and breath choir, the first 12-bit samplers and the tape keyboards (study only, 09 §5.4, 13 §5.6, 11 §4.4). The house piano is bright and odd because few recordings cover many keys [snippet](https://www.guitarcenter.com/riffs/gear-tips/keyboards--midi/korg-m1-sounds-history). A rave stab is one recorded chord moved by one finger, so high notes are shorter and brighter [snippet](https://musicradar.com/how-to/rave-chord-stab).

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Simpler and Sampler | Better for your own recordings. They come without a piano whose number of recordings is a knob, and without a chord that is printed into the recording [memory] |
| Free stab and hit players, for example [Drop The Rave 01](https://www.kvraudio.com/product/drop-the-rave-01-by-illements) with 100 stabs [snippet] | Fixed recordings. Here chord, spacing, converter and stretch are played |
| A free modelled concert piano, for example [Resonant Grand](https://www.synthtopia.com/content/2026/12/14/free-physically-modeled-concert-piano-resonant-grand-for-mac-windows/), new in December 2026 [snippet] | Those want to be a piano. This wants to be a piano on a 1990 record |
| Our Mosaic, Keepsake | Mosaic plays chords note by note. Keepsake colours what comes in |

**It takes over three refused ideas:** the tape keyboard, the plugin for old samplers, and the plain house piano. None of them becomes a plugin.

## Signal path

```
when loaded, in the background (ct-bank):
  model -> 1 to 12 recordings across the keys -> chord stacked in -> stored
when played:
  recording -> reader (speed makes pitch) -> cycle stretch -> converter -> low-pass that follows the octave
  -> envelope -> small reverb -> out.   Eight notes.
```

- **Recordings at release:** bright piano, organ with a hard click, orchestra hit, breath choir, bottle, string stab, brass stab, mallet, room snare, low drum. The list has 16 entries, six of them spare.
- **Chord:** one note, octaves, fifth, minor, major, minor 7, major 7, minor 9, sus 4, and three spare entries.
- **Hit:** four layers from our own models, strings over four octaves, brass an octave lower and 15 ms later, a drum near 60 Hz, a cymbal.
- **Cycle stretch:** repeats a fixed piece of 10 to 90 ms. The buzz is wanted.
- **Converter:** Clean, 12 bit, 8 bit, Console, and four spare entries. From `ct_dsp::converter`.
- **Tape keyboard:** One take per key plays the same recording every time from its beginning, and Tape end stops it after eight seconds.

## Parameters: 40 in five pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Recording, Spacing, Start, Length, Chord, Brightness, Speed, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Attack, Release, Converter, Level |
| 3 Print | Inversion, Chord spread, Chord strum, Stretch, Cycle, Loop, Loop length, Reverse |
| 4 Colour | Resonance, Filter env, Filter decay, Key follow, Converter rate, Converter drive, Image filter, Hiss |
| 5 Keys | One take per key, Tape end, Wobble, Glide, Voices, Drift, Width, Velocity |

Spacing is how many keys share one recording. Speed changes pitch and time together, -12 to +12.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Brightness** | Stutter (repeats the first 30 to 120 ms), Vibrato, Swell |
| Slide | **Start**: from the full hit to only its tail | Speed, Brightness |

**Floor.** Everything works without pressure. Start moved by slide applies to the next note and to the stutter, not to a note that has begun, or it would click.

## Picture

A contact sheet, one frame per recording. Stretched frames get visibly wider, a chord shows as several exposures in one frame, and the playing frame lights up with a line through its true wave. The question: *which piece am I hearing, and how far is it bent?*

## Targets

| What | Target |
|---|---|
| One recording for all keys | an octave up moves the brightness by a factor of 1.9 to 2.1 |
| Twelve recordings | by less than 1.5 |
| Length of a one-shot at +12 | half, within 0.1 % |
| Chord tuning at the root | within 1 cent |
| New chord or recording | ready in 0.5 s, never computed on the audio thread, 10 ms crossfade |
| Stretch 400 % | four times as long within one cycle, pitch within 2 cents |
| 8-bit converter | error 42 to 50 dB down |
| Memory | all recordings of one instance under 30 MB, shared between instances |
| Same seed, same recording | bit for bit, on all three systems, or a fixed file per release |
| Load, eight notes | 5 % of a core |

## Presets: fourteen to begin with

House piano, few recordings · The same, many recordings · One-finger minor nine · Rave stab · Hit from four layers · Breath choir · Bottle choir · Click organ bass · Stretched voice · Twelve-bit snare · Tape strings, eight seconds · Brass answer · Mallet through the console · Stutter under the finger.

## Rights

No factory recording of any product. The famous hit is a piece of a commercial record, lowered [snippet](https://en.wikipedia.org/wiki/Orchestra_hit): do not copy its notes, balance or pitch. Not Mellotron, Fairlight, M1 or the names of samplers.

## Needs first

`ct-bank` and its first ten recordings (wave 4, same engine as the coverage stream needs for its Attic). Wave 1: data block. Wave 2: converter. The piano is an offline render, so its cost does not matter.

## Test first, and when to stop

1. **Before the plugin:** the recordings team renders piano, hit and choir, three phrases each. Listeners choose keep, maybe or drop.
2. Piano dropped: launch without it and say so. **All three dropped: stop,** because then the models are the problem and not the sampler.
3. If a Rack with Simpler and three of our renders is just as good in ten blind pairs, ship the Rack.

## Not settled

Whether renders may differ in the last bit between systems. If they do, one fixed set of files made by our own models is shipped, and its size is stated.

## Sources

09 §2.3, §2.4, §5.4 and 13 §5.6 with their links; 11 §4.4. **Name:** no exact hit in two searches on 28 December 2026; an old, withdrawn synth was called [Snip](https://www.kvraudio.com/get/1091.html). No register was opened.
