# Drone Synth, mode Feedback: a loop you can lean on

**Status: planned, wave 12, on trial. A third mode of the tool Drone Synth, not a new tool.** Nothing of it exists; the modes Drone and Chaos do (today the plugins `hollow` and `thicket`). Reports call it Sinew ([18](../../../Inputs/research/18_komplete_synths.md), 7.3).
Marks: [read] source opened, [snippet] search result only, [calc] a small model in report 18, [proposal] our own number. Nobody has listened.

**In one sentence.** Two sine waves that shake each other, sent through a tuned resonance and back into themselves, once for every finger: a light touch is a mallet, leaning in is a bow, full weight tears.

## Why people love the idea

A small loop is musical because it fights back. Players ask for touch per note and complain of a load near 30 % [snippet, report 18].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Our mode Drone | One loop for all notes. A chord becomes one animal. Here each note has its own |
| Our FM Synth | Clean, no resonance in the loop |
| Our Resonator, Layer Synth's strings | Strings that answer from outside, never inside an oscillator |
| Live's own devices | One operator with feedback, no tuned resonance in the loop [memory] |
| Free: [Six Sines](https://github.com/baconpaul/six-sines) (open), [Resonarium](https://www.gearnews.com/resonarium-loquest-hellsbass-free-plugins/) (open, touch per note), [MechanOdd](https://synthanatomy.com/2026/06/fx-mechanics-mechanodd-free-polyphonic-physical-modeling-synthesizer-plugin.html) (loop routing) [snippet; no code opened] | **Resonarium is close.** The team listens to it first. If it does this, we write a preset page that says so and stop |

## Signal path, per note, at twice the rate

```
A, B: two phase-modulated oscillators -> fold and lean -> tuned comb -> filter -> tanh, DC block -+-> out
  ^                                                                                               |
  +------------------------------------- Feedback, held by Leash ---------------------------------+
```

- **Phase, not frequency.** In a loop, a constant part detunes frequency modulation and only shifts phase modulation [read, report 18].
- **The comb must be in tune within 2 cents.** One per cent off (17 cents) and a quiet tone with an active loop falls apart: likeness of a cycle to a later one drops from 1.00 to 0.62 [calc].
- **Knob law.** The first 70 % of Feedback cover loop gains of 0 to 0.7, the last 30 % go to 2. More modulation lowers the gain.
- **Leash** measures how well the sound repeats after one period and holds the loop back when it does not. It keeps the note a note. This is our own idea and untested. The Chaos mode has a knob of the same name and purpose.
- **An octave below** appears by itself with the resonance an octave low and strong modulation.

## Why it can be a mode (rule 4.1a of REBUILD)

| Page 1 | Drone | Chaos | Feedback |
|---|---|---|---|
| Interval | interval | interval | interval of the resonance: unison, octave down, fifth, two free |
| Wildness | cross-modulation | edge | how far the two waves shake each other |
| Feedback | loop | bite (other meaning) | loop gain. **The defining control** |
| Tone | tone | tone | filter |
| Drift | drift | wind | slow change of the resonance |
| Attack, Release | the same | the same | mallet to bow; how long it rings |
| Space | space | space | space |

Eight of eight work, none changes its meaning. No delay. The tool uses 45 of 63 places, so 18 are free. The mode adds about nine: Fold, Lean, Ratio, Comb mix, Damping, Stiffness, Filter type, Strike, Bow. Leash exists already.

## Pressure and slide

Pressure goes to Feedback, slide to Tone together with the damping. Pressing one note of a chord leaves the others as they are.

## Picture

Two strands twisted into a tendon between two points. Twist is the modulation, tightness the loop. Frayed fibres show one minus the likeness that Leash really measures. When the drawing frays, the pitch frays.

## Targets

| What | Target |
|---|---|
| The modes Drone and Chaos | identical samples to before |
| Pitch C2 to C7, Feedback 70 %, Leash 100 % | within 5 cents, aim 2 (M6) |
| Likeness, same setting | above 0.98 |
| Level over the whole Feedback knob | within 4 dB |
| 10,000 random settings, 5 s each | below 0 dBFS, no invalid number (Q10) |
| False tones, Feedback 0 and 70 % | -80 and -60 dB |
| Pressing one of three notes | the others change by less than -80 dB (M6n) |
| Full press | at least 4 dB of change in some part of the sound, never quieter (U4p) |
| Load, eight notes | 10 % of a core |

## Presets: twelve

Mallet that wakes · Leaning bass · Octave under it · Slow bow · Tin choir · Growl in key · Breath at the edge · Struck pipe · Long tear · Soft pulse · Two notes, two animals · Let go.

## Rights

US 4,249,447 on feedback frequency modulation (granted 1981) has expired by age [read for the number, calc]. The code of a well-known hardware successor is GPL [memory]: **never open it.** No layout, no module names of a product.

## Needs first

The voice pool with a strip per voice (wave 1). The sweep of Drone Synth (wave 5c). Three tools of waves 6, 7 and 11 in use by people who did not build them (HYPERPLAN 4.11).

## Test first, and when to stop

1. One voice, rendered offline: pitch and likeness over the grid of report 18, with and without Leash. One day.
2. Leash fails to keep 0.98 without killing the sound: fixed limits instead, and the claim goes.
3. Three players press one note of a chord for ten minutes. Two must want to keep the sound.

## Name

"Feedback" is a plain word, and a mode carries no product name. Nothing to search.
