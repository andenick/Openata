# Jackdaw: keyed strings, struck and plucked

**Status: planned, wave 4.** Nothing of it exists. Report 11 calls it Quill. Slug `jackdaw`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [measured] from CC0 recordings in report 11, [proposal] our own number.

**In one sentence.** A key strikes a string and holds it, and letting go is as much a part of the sound as pressing.

**Two phases.** First the struck kind (clavinet, clavichord). The plucked kind (harpsichord) follows only when the first is accepted.

## Why people love the original

The Clavinet is funk rhythm: short, bright, percussive, and it answers to damping (study only, 11 §4.2). The harpsichord gives a period in one note and cuts through any mix.

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Tension | A general string. It has no tangent that ends the string, no two pickups that cancel, no wool, no drop in pitch on release [memory] |
| Live's Electric | Struck metal, not strings [memory] |
| Ticky Clav 2, free, modelled [snippet](https://musicradar.com/news/feel-the-funk-all-over-again-with-ticky-clav-2-a-remastered-version-of-the-free-clavinet-plugin) | The nearest free rival. We could not see its formats. Ours adds a slide along the string and bend by pressure |
| Rhodes Clav Pro, Arturia Clavinet V | Paid [snippet] |
| Our Zither, Thicket | Plucked strings without keys, tangent or pickups |

## Signal path

```
struck:   key speed -> short soft blow that also becomes the end of the string
          -> string (delay, stiffness, loss) -> two pickups, each a comb by its place
          -> pickup choice -> four tone switches -> preamp -> wah -> small reverb -> out
          key up: the far part joins in, pitch falls, wool stops it
plucked:  key speed (hardly any effect) -> up to three sets of strings -> soundboard, 30 to 60 modes
(phase 2) key up: the quill brushes the string again, felt, a wooden click
```

- **Letting go:** pitch falls about three semitones over the whole keyboard [snippet](https://asp-eurasipjournals.springeropen.com/articles/10.1186/1687-6180-2013-103).
- **Stiffness** jumps between keys 23 and 24, near 150 Hz [snippet, same paper].
- **Pickups:** two, in four combinations. Out of phase they cancel, which is the thin sound everybody knows.
- **First job of the team: read that paper.** We saw only its digest, and its numbers replace ours.

## Parameters: 40 in five pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Place, Pickup, Brightness, Mute, Decay, Click, Wah, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Hardness, Drive, Width, Level |
| 3 Struck | Tone bass, Tone mid, Tone treble, Tone thin, Release drop, Drop time, Wool, Stiffness |
| 4 Plucked | Mechanism, Main set, Nasal set, High set, Set spread, Quill noise, Soundboard, Velocity range |
| 5 Character | Wah centre, Wah range, Wah by velocity, Press bend, Unevenness, Drift, Tuning, Octave |

In phase 1 only 32 are shown: page 4 stays out, and Mechanism has a fixed value. Its eight numbers are reserved in `ids.lock`. Mechanism holds Struck, Plucked, Both and three spare entries from the first release, because a choice list cannot grow later.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Bend**: up to 60 cents sharp, beginning above 20 % so that normal playing stays in tune | Mute, Wah, Second set (phase 2) |
| Slide | **Place**: moves the pickup along the string, a sweep no original can do | Mute, Wah |

**Floor.** Everything works without pressure. The bend must not start by accident: ten fast sixteenths on a Push stay within 5 cents.

## Picture

A view along the strings. The tip rises and pins the string, the sounding part swings, the wool lies over the far part, two small bars show the pickups and can be dragged. The question: *where is the string held, and where do I listen to it?*

## Targets

| What | Target |
|---|---|
| Drop on release | 2.5 to 3.5 semitones within 15 to 60 ms |
| Silence after release | 120 ms with Wool on, longer with it off |
| Attack from key to 90 % | under 3 ms |
| Pickup phase | notches where the calculation puts them, within 3 % |
| Phase 2: starts of three sets | spread over 5 to 25 ms by key speed |
| Phase 2: stiffness | within 30 % of the measured table in 11 §4.2 |
| Phase 2: release noise | 25 to 40 dB below the note |
| Phase 2: velocity | 2 dB as delivered, up to 20 dB with Velocity range |
| Load, eight notes | under 6 % of a core |

## Presets: ten to begin with

Funk rhythm · Octave bass line · Muted sixteenths · Wah under the finger · Phased ballad (Rack with Spiral) · Thin and out of phase · Bedroom clavichord · Sliding pickup · Dub skank · Wool off. Phase 2: French two sets, nasal lute stop, small sparkle, struck and plucked together.

## Rights

The approach is published [snippet]. No search of patent registers was possible. The names Clavinet and Hohner are not used. The harpsichord recordings in 11 are CC0 and serve for measuring only; none is shipped.

## Needs first

Wave 1: 16 MIDI channels (bend by pressure works without it, bend by the player does not), shared voice allocator. String code: `KarplusString` in `ct-dsp`, extended by a movable end. Check with Tine's team that the wah is not built twice.

## Test first, and when to stop

1. **Three days:** one struck string offline, with release. Play a sixteenth pattern through it. If the release does not make it groove, nothing else will help.
2. A listener names the instrument without being told in 3 of 4 phrases. After three rounds without that, ship it as a new string and do not mention the clavinet.
3. **Phase 2 only if** phase 1 has reached Bronze and somebody asked for a harpsichord.

## Not settled

Pickup places, the exact decay of the wool and the tone switches wait for the paper.

## Sources

11 §4.2, S10 and S11 there. [Pickup model](https://www.researchgate.net/publication/235410033_A_pickup_model_for_the_Clavinet) [snippet]. **Name:** no hit for Jackdaw on 28 December 2026. [Quill](https://midi.org/?p=7294) is a prototype that may become a plugin. No register was opened.
