# Sync Synth: hard edges made of sine waves

**Status: planned, wave 12, last in the line, undecided.** Nothing of it exists. Short name `sync-synth`, instrument. Reports call it Splinter ([18](../../../Inputs/research/18_komplete_synths.md), 7.2).
Marks: [read] source opened, [snippet] search result only, [calc] worked out in report 18, [proposal] our own number. Nobody has listened.

**In one sentence.** A bass and lead synth in which every overtone is its own sine wave, so an edge can be cut that no filter has, and the ringing end of a note bends with your finger.

## Why people love the idea

Hard cuts, dissonance that stays in control, tails that follow a bend. The best-known one needs a large host program [snippet, report 18].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Our Additive Synth | Soft: drawn colours, blur, bells, 96 partials. **Tried as a mode and rejected:** Cut and Rip, which define this sound, have no place on its first page (rule 4.1a) |
| Our Wavetable Synth with growl | Comes first (wave 10) and covers much of the use. **If people are happy with it, this is not built** |
| Live's Operator and Wavetable | Sync and filters, no cut per overtone [memory] |
| Free: Overtonium (open additive synth, 32 partials), Vital (wavetables) [snippet; no code opened] | No sync without false tones made from partials was seen. Searched once |

## Signal path, per note, every 32 samples

```
source A, B (level and phase of each partial): saw | pulse | sync | stretched | clusters | noise bands
 -> Splinter: partials drift apart -> Cut A -> Cut B (low, high, band, notch, teeth, vowel; 6 dB per octave to a wall)
 -> Bite: a resonance that catches the nearest partial -> Hold: lifts the quiet ones
 -> Width -> Tail: each partial falls at its own speed, at the note's PRESENT pitch -> sine bank
```

- **Sync without false tones** from a published formula (Roth and others, 2026, CC BY 4.0) [read]: the synced spectrum is a sum over the old partials. We checked it against a direct calculation: error -147 to -159 dB [calc]. The authors warn of artefacts when the ratio moves fast, so amplitudes glide and never jump. Ratios from 1 to 8.
- **Low notes step.** Between overtones 2 and 3 lie 702 cents. A wall swept through a low note is heard as single overtones. That is the charm; "Smooth" widens the slope to one partial.
- **A shared budget of 1,400 partials** for all notes. One or two notes always get at least 400 if the note is low enough to have them. When it runs out, the quietest partials of the tails go first.
- The sine bank is the one of Additive Synth, moved to `oa-dsp` in wave 9.

## Controls: about 52

Page 1: **Cut, Edge, Bite, Rip, Splinter, Hold, Width, Tail.** Rip is the sync, Edge the steepness, Hold the lift of quiet partials.

## Pressure and slide

Pressure opens Rip and Cut together ("Tear"). Slide moves the notch or the vowel. A slow release keeps the tail longer than a fast one.

## Picture

A plank from the side with one splinter per partial. Cut is a blade you drag, Bite shows which splinter it caught, and in the tail they fall one by one at their true speed.

## Targets

| What | Target |
|---|---|
| Loudest sound between partials, C5 and up | -110 dB |
| First partial beyond a wall | -100 dB |
| Bite while Cut sweeps through 40 partials | constant within 1.5 dB, no step above -60 dB (Q3) |
| Synced spectrum against direct calculation | within 0.1 dB |
| Tail bent by 12 semitones | every partial within 2 cents (M6) |
| Tail time | within 5 % (Q8d) |
| 1,400 partials | 12 % of a core. **Measure this before anything else** |

## Presets: sixteen to begin with

Wall bass · Torn lead · Teeth · Glass stab · Falling tail · One overtone at a time · Vowel cut · Hollow fifth · Hard pluck · Slow blade · Dissonant bell · Rolling sines · Reversed comb · Quiet ones up · Wide top, narrow low · Almost a saw.

## Rights

The formula is credited in `NOTICE.md` (CC BY 4.0). The authors' example code carries no licence that we saw: not opened. No list of source types from a product. Patents: not searched. That happens before the first line of code.

## Needs first

The shared sine bank (wave 9). Wavetable growl judged by people (wave 10). Three tools of waves 6, 7 and 11 in use (HYPERPLAN 4.11).

## Test first, and when to stop

1. The load of 1,400 partials on the owner's computer. Above 15 %: stop.
2. Three rendered notes against the best patch of Wavetable Synth, blind, three listeners. Not told apart, or not preferred: stop.

## Name

"Edge Synth", "Overtone Synth" and "Spectral Synth" were dropped: products with these or nearly these names exist. "Sync Synth": no product found in one search on 28 December 2026. Nearest: [SyncSawSynth](https://ryukau.github.io/VSTPlugins/manual/SyncSawSynth/SyncSawSynth_en.html), a free open one [snippet]. No register was opened.
