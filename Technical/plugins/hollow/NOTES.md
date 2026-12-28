# Hollow

A drone instrument with one shared network instead of separate voices. Six oscillators bend each other's phase inside a loop of delays; the keys you hold decide which notes they take, and a new chord slides them there.

## Method

**Network.** Every oscillator is a sine, optionally squared off by its own octave (Shape), whose phase is pushed by its neighbours' output (Cross). Wiring decides who the neighbours are; inputs are divided by the square root of their number, so Web is not simply stronger than Ring. Oscillators hear each other through a 2.6 kHz low-pass, and high notes are bent less, or they would turn shrill. This part and Grit run at twice the sample rate.

**What bent sines lean to.** Oscillators of the same pitch, or an octave apart, that bend each other spend more time on one side of zero than on the other. A sine keeps its total energy however its phase is bent, so what goes into this constant part is missing from the sound: with Cross up the offset grew louder than the tone, and the tone was up to 3 dB quieter than it is now. Each oscillator's mean is now followed (4 Hz), taken out before Grit, and what is left is raised to the energy it would have had, by at most 7 dB. The oscillators still hear each other as they are, so the timbre of the network has not changed. Behind Grit the mean is taken out once more (3 Hz).

**Loop.** Four delays between 0.42 and 1 times Loop length feed each other through half of a 4 by 4 Hadamard matrix, which keeps energy, and a soft limit. Above about 75 % Feedback the gain exceeds one and the loop sings by itself, held in place by the limit. It also pushes the oscillators' phase. When nothing is held the gain falls below one. After one second of silence loop and room stop computing.

**Keys.** With one key, the oscillators take the intervals of Voicing. With several, they are shared out first, in the order the keys were played. Keys released within 80 ms of each other count as one release, so that lifting a chord does not smear it.

**Touch.** Push drives the oscillators of the pressed key into their neighbours, opens the filter and adds feedback. Swell fades that key's oscillators in; at full depth they are all but silent without pressure, so the presets stay near 80 %. Because the network is shared, a pressed key changes the timbre of its neighbours as soon as Cross is up. That is the point of the instrument, but it is less separate than in the others.

The macros follow row 6 of the instrument brief, with these changes: Voices moved to the Network group under the name Oscillators, and Voicing took its place, because the choice of intervals decides more. Cross-mod is called Cross and Filter is called Tone.

## Measured

| What | Target | Got |
|---|---|---|
| Pitch, nine cases up to six oscillators at 60 % Cross | 2 cents | 0.04 cents |
| Pitch after a glide | 5 cents | 0.1 cents |
| Cross 0 to 90 %: change of level between 20 Hz and 12 kHz | 4 dB | -0.5 dB |
| Constant offset, three voicings, four wirings, Cross at 30, 60 and 100 % | -20 dB under the sound | -28 dB at worst (before: -1 dB) |
| Loss of level by Cross, the same cases; Pairs alone | -3 dB; -2 dB | -2.0 dB; -1.4 dB at worst (before: -2.5 dB, both) |
| Cross 0 to 90 %: share above 500 Hz | brighter | -43.0 to -0.7 dB |
| Grit 0 to 24 dB on a pure tone: change of level | 4 dB | +1.7 dB |
| Alias under a 1.3 kHz note, Cross 60 %, Grit 12 dB | -50 dB | -103 dB |
| Full Feedback, pressed hard: peak | 0 dBFS | -3.3 dBFS |
| The same, 7 seconds after release | silent | -142 dB |
| Share above 400 Hz, velocity 0.3 to 1 | brighter | -20.0 to -4.0 dB |
| Share above 400 Hz, pressing | brighter | -12.4 to -1.6 dB at +0.2 dB level |
| Swell with Cross at zero: pressing one of two notes | only that one | +30.6 dB, the other -0.2 dB |
| One note at velocity 0.8, five keys | -18 to -9 dBFS | -15.1 to -10.2 dBFS |
| Load at 48 kHz (perf tool, blocks of 64) | 3 % | 3.2 % (before: 4.3 %), more than half of it the room from ct-dsp |
| Worst block of 64 samples | 8 % | 3.4 % |

The test of Grit first ran with Cross at its default. It failed there: Grit added only 0.6 dB above 500 Hz, because bending already makes more overtones than it can add, and it was 4.1 dB louder. The gain was corrected and the test now uses a pure tone. At the default Cross, Grit is a subtle control.

## Limits

Not a polyphonic synth: one envelope serves all keys, so a note added to a held chord slides in and has no attack of its own. The alias figure is for Cross at 60 %; full Cross on high notes was not measured. Judged by measurement and pictures, not yet by ear in Live or on Push.

## Borrowed code

None.
