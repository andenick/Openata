# Stoke: a mono that you overload

**Status: planned, wave 4, on trial.** Nothing of it exists. The trial at the end can cancel it. Slug `stoke`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number.

**In one sentence.** Three oscillators run into a mixer that is too small for them, and its output is fed back into its input until it growls.

## Why people love the original

After the Minimoog, with the Taurus, Odyssey, Pro-One and SH-101 in reach (study only, 08 §4.1 and §4.3). One finger fills the low end. Players run the output back into the external input: first it adds a low bump, then it distorts, and the best spot is just where the overload lamp blinks [snippet](https://www.sweetwater.com/insync/feedback-loop-trick-for-minimoogs/).

## Why this and not something else

| Instead of | The difference |
|---|---|
| **CA-72**, new in October 2026: free, open source, modelled from the circuit, with a feedback knob, for three systems [snippet](https://musictech.com/news/gear/minimoog-model-d-plugin-model-ca-72-free/) | **The hard question.** We cannot win on likeness. Ours must win under the finger: growl by pressure, sync sweep by slide, both inside the sound. Whether CA-72 answers to pressure we could not find out |
| Live's Analog and Drift | No feedback through the mixer, no third oscillator at audio rate into the cutoff [memory] |
| Our Vesper and Nettle | Vesper saturates at one point, Nettle is a two-knob bass. When pushed, a ladder that saturates in every stage is fuller in the middle harmonics (table in 08 §4.1, measured) |

## Signal path

```
osc 1 (+ sub) + osc 2 (sync to 1) + osc 3 (keys on or off, down to 0.1 Hz) + noise + clang 1 x 2
  -> mixer that clips softly, driven by Push  <---- Feedback: the output, one sample late, through a 20 Hz high-pass
  -> low cut -> filter: Ladder | Two-pole | Howling pair | Dull ladder, and four spare entries
  -> amplifier that saturates off centre -> 15 Hz high-pass -> small reverb -> out
osc 3 and noise -> pitch, pulse width, cutoff, all at audio rate
```

- Ladder: the four equations of 08 §4.1 (from [this paper](https://www.alphaxiv.org/abs/2104.04376) [read]). Its proof of stability covers no input and still knobs only, so fast movement needs its own test.
- Oscillators start at 0, -1.5 and -3 dB against each other, so that beating never cancels the note [proposal, after a Taurus detail].
- One voice. **No six-note mode:** Vesper does chords.

## Parameters: 56 in seven pages of eight

| Page | Contents |
|---|---|
| 1 Macros | Push, Feedback, Cutoff, Resonance, Filter env, Decay, Glide, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Detune, Attack, Sustain, Level |
| 3 Oscillators | Wave 1, Wave 2, Wave 3, Pitch 2, Pitch 3, Level 1, Level 2, Level 3 |
| 4 Mixer | Sub, Sub octave, Noise, Clang, Sync, Osc 3 keys, Osc 3 slow, Octave |
| 5 Cross | Osc 3 to pitch, Osc 3 to width, Osc 3 to cutoff, Env to osc 3, Noise to cutoff, Noise to pitch, Pulse width, Osc 3 speed |
| 6 Filter | Filter type, Low cut, Keep bass, Key follow, Filter attack, Filter decay, Filter sustain, Decay on release |
| 7 Character | Drift, Amp drive, Note order, Legato, Glide mode, Low bump, Velocity, Width |

Decay moves the loudness and the filter together; Filter decay is a multiple of it.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Growl**: oscillator 3 onto the cutoff at audio rate, plus half an octave of cutoff | Open, Feedback, Vibrato, Sync sweep |
| Slide | **Sync sweep**: oscillator 2 up by as much as 24 semitones while it stays synced | Resonance, Pulse width, Osc 3 level |

**Floor.** Without pressure every preset is a finished sound at -30 LUFS or louder.

## Picture

One cycle of the mixer's real wave in a box whose lid is the clipping level, the clipped tops filled in. A return pipe from end to start is as thick as the feedback is loud. The question: *how hard am I pushing it?*

## Targets

| What | Target |
|---|---|
| Self-oscillation against the cutoff, 55 Hz to 7 kHz | 3 cents |
| Harmonics against 08 §4.1, column "every stage" | within 1 dB |
| Bass lost to resonance at loop gain 3.8 | 13.6 dB with Keep bass at 0, under 4 dB at 100 % |
| Feedback 40 % on a 55 Hz saw | fundamental +2 to +4 dB, third harmonic changes under 3 dB |
| Feedback 100 %, any setting, 60 s of noise and notes, cutoff moved fast | peak under -3 dBFS, every value finite |
| Block size 32, 64, 512 | same output |
| Three oscillators beating in unison | dips no deeper than 14 dB |
| Alias, sync sweep at 2 kHz with Push at full | below -70 dB |
| Attack of 1 ms | no click above the note's own largest step |
| Load | 5 % of a core |

## Presets: ten to begin with

Furnace bass · Low bump (feedback just before it breaks) · Growl under the finger · Two saws, slowly beating · Whistle lead · Synced shout · Pedal tones · Flute and breath · Snap bass · Howling pair.

## Rights

The ladder patent, US 3,475,623, was issued in 1969 [snippet](https://till.com/articles/moog/patents.html) and is long expired [memory]. The names Moog, Minimoog and Taurus are not used. CA-72's licence was not read: do not open its code before someone has.

## Needs first

Wave 1: 16 MIDI channels, permanent numbers. Wave 2: per-stage ladder and howling pair in `ct-dsp`.

## Test first, and when to stop

**The trial, three days, before any window is drawn.** Offline renders of three phrases: a bass with feedback, a growl by pressure, a sync sweep by slide. The same phrases on our best chain of Vesper or Nettle with Ember or Shear. Blind, at equal loudness.

- A listener chooses Stoke in 10 of 12 pairs: build it.
- Otherwise: **do not build it.** Vesper gets "Growl" as a pressure choice, and the ladder goes into its filter list.
- Not steady at 100 % feedback after three rounds: limit the knob, say so in NOTES, go on.

## Not settled

Key priority and glide law of the original are from memory. The feedback path of 08 is our reading of players' descriptions, not of a measured unit.

## Sources

08 §4.1 and §4.3 with their links. [CA-72 at Dubspot](https://blog.dubspot.com/ca-72-idle-foundry-2026) [snippet]. **Name:** no exact hit on 28 December 2026; [Strokes](https://www.pluginboutique.com/products/11892-Strokes) and [Stoq](https://www.kvraudio.com/product/stoq-by-xoxos/details) are near. No register was opened.
