# Target EQ: an equaliser that keeps a sound near a line

**Status: planned, wave 11, team Target.** Nothing of it exists. Short name `target-eq`, effect. Reports call it Hedge ([21](../../../Inputs/research/21_izotope_studio.md), 5.2).
Marks: [read] source opened, [snippet] search result only, [measured] by us, [calc] worked out, [proposal] our own number.

**In one sentence.** You draw or load the balance you want, it moves the sound towards it, gently, and a sound that is already there is left alone.

## Why people love the idea

A mix stays even without automation. The complaint: one hears the taste of whatever the target was trained on, and nobody says what that was [snippet, report 21].

## Why this and not something else

| Instead of | The difference |
|---|---|
| Our EQ, stage Resonances | It compares each frequency with its **neighbours** and only cuts. This one compares with a **line** and may fill. They share one engine, not one window. The tool EQ has two free controls left, so it cannot take this in |
| Our Meter, Reference | It shows the difference and changes nothing |
| Free: [Polarity MEQ](https://bedroomproducersblog.com/2026/10/03/polarity-meq-dynamic/) (matches a reference), [SpectrumMatch](https://www.kvraudio.com/product/spectrum-match-by-zazz) (follows pink noise, GPL, code not opened) [snippet] | Ours: never fills silence with noise, holds still during hits, has a mode without delay, says where the target comes from. **If a listener cannot hear these four, do not build it** |
| Paid ones | Their targets come from large collections of released music. Ours come from you |

## Signal path

```
in -> spectrum in 240 bands -> difference to the target, minus its own mean -> smoothing -> guards
   -> Fine: gains on the spectrum   or   Now: 32 bells and shelves   -> loudness trim -> out
```

- **Targets.** Slope (dB per octave), Itself (its own average of 3 to 60 s, so only changes are evened out), Captured (from Meter or any of our tools), Record (a file or folder of your own, once the shared file loader exists).
- **Guards.** No filling where a band lies 30 dB or more under its neighbours: that is noise. Fill and Trim have limits of their own. Nothing below the lowest or above the highest band that carries sound. Held during hits.
- **Fine** works like Resonances today: 43 or 85 ms delay. **Now** has none and is for playing.
- **Now is 32 ordinary recursive bell and shelf filters whose gains move. Never a minimum-phase impulse response made from the smoothed spectrum with a Hilbert transform.** See Rights.

## Controls: 22 in three pages

| Page | Contents |
|---|---|
| 1 | **Amount, Slope, Detail, Speed, Fill, Trim, Hold hits, Mix** |
| 2 | Target, Quality (Now, Fine), Capture, Low limit, High limit, Middle and side, Listen, Output |
| 3 | Low, Middle, High (how much each area may move), Range, Level match, Freeze |

Fill starts at 3 dB, Trim at 6. Up to four captured curves of 240 values lie in the song (data block, wave 1).

## Pressure and slide

Pressure leans on Amount, slide tilts the line. On a voice or a pad that is a tone control one can play and that never gets harsh.

## Picture

A hedge from the side: its top is the sound, a gardener's string is the target, and you drag its two ends. Clippings fall where it cuts, pale leaves grow where it fills. The line says in words where it comes from: "Slope -4.5" or "your record, 28 December". The question: *how far am I from what I want?*

## Targets

| What | Target |
|---|---|
| **A sound already on the line** | changed by at most 0.2 dB |
| Noise tilted by 6 dB per octave, Amount 100 % | on the line within 1 dB after 3 s, 40 Hz to 16 kHz |
| Loudness | within 0.3 LU |
| Musical noise of what was removed | kurtosis at most 1.05 (Resonances today: 1.00 [measured]) |
| Drum attack, Hold hits 100 % | changed by under 0.5 dB, no early echo in Now |
| Silence between words, Fill 12 dB | noise raised by at most 1 dB |
| Now | 0 samples of delay (Q7); Mix 50 % flat within 0.1 dB |
| Load | 2.5 % of a core |
| Any first-page knob end to end in 1 s | no step above -60 dB (Q3) |
| Captured curve after saving and opening | the same values, bit for bit |

## Presets: ten

Even out a voice · Keep a pad soft · Drum bus, darker · Bass that stays · Whole mix, gentle · Whole mix, brighter · Like itself, 10 s · Only the top · Only the mud · Lean on it.

**No factory curve pretends to be a style.** We ship slopes. Ranges from recordings only if we measured them ourselves from music whose licence allows it, with the number of pieces beside the curve.

## Rights

| Patent, as a search extract only | What we do |
|---|---|
| US 10,587,238 (to about 2037): spectrum, smooth outline, Hilbert transform, minimum-phase response, convolution | Plain recursive filters in Now, gains on the transform in Fine |
| US 12,682,914: looking for resonances in sub-bands at a lower rate | One plain transform, never lower-rate bands. Write it into the code notes |
| iZotope's masking family (to 24 May 2038) | No comparison of two sounds for masking |
| US 9,031,243: a recognised label picks the settings | You choose the target. Nothing is recognised |

Not legal advice. A person reads the first two before the release.

## Needs first

The spectral engine of Resonances in `oa-dsp` with identical samples (wave 9); saved curves (wave 1); saved references in Meter (wave 5c).

## Test first, and when to stop

1. A script version of Slope on ten finished pieces and ten rough mixes. Three listeners, equal loudness. If fewer than two of three prefer it on the rough mixes, or anyone hears damage on the finished ones: stop.
2. If Now needs more than 32 filters to reach 1.5 dB, ship Fine alone and say so.

## Not settled

Whether 32 filters are enough. Whether Itself is the target people use most, as we guess.

## Name

No plugin called "Target EQ" was found in one search on 28 December 2026. A [mixing plugin](https://www.masteringthemix.com/products/mixroom) calls its curve "Target EQ Curve" [snippet]. No register was opened.
