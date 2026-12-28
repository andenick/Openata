# Weather

Wind and rain that follow the notes you play. Noise instruments in a DAW are usually a noise oscillator behind a filter; here the wind sings the chord, every drop is a separate event on a pitch you choose, and pressing a pad brings the storm.

## Method

**Wind.** Per note, white noise drives eight resonances: harmonics 1, 2, 3 and 5, left and right with noise of their own. Each resonance is two damped complex rotations in a row, so tuning and bandwidth are exact at any setting. Focus moves the bandwidth from 110 % of the frequency to 0.35 %. The gain is corrected for bandwidth, which keeps loudness the same from rush to whistle. Noise in a very narrow band fades in and out at random (Rayleigh statistics); above 45 % Focus the size of the rotating state is used as a level detector to even that out, so a whistle can carry a melody. A high-passed hiss is added at low Focus and high Colour.

**Gusts.** One irregular random walk per note moves loudness, overtones, the rate of the rain and, at low Focus, the pitch by a few per cent. It is part of the instrument because it differs per note.

**Rain.** Drops start at random with an exponential distribution of gaps (a Poisson process) and random sizes, many small and few large. Water uses the bubble model of K. van den Doel, "Physically based models for liquid sounds", ACM Transactions on Applied Perception 2(4), 2005: a decaying sine whose pitch rises, here by at most about two semitones so that the note survives. Glass uses the mode ratios of a wine glass, Tin those of a free bar, Wood those of a tuned bar, each with a short tap of noise. Leaves and Embers are mostly noise. Up to 96 drops sound at once; then the quietest gives way.

**One sky.** The winds of several notes share the air: their powers are added, and when the sum comes near a limit all step back together. Rain has a limit of its own. Because drops fall at random, many can land at once, so each new drop is made smaller by what still rings and by its own height. One soft note is hardly touched by either (its wind loses less than 0.1 dB). Every drop starts by moving the same way, which in a downpour adds up to a constant offset; a high-pass at a few hertz takes it out before the room.

The formulas for bubbles and mode ratios are from memory of the literature, not from an opened paper.

**Touch.** Pressure raises wind, overtones, gust speed and rain together (Storm), or brings a faint note in (Swell), or only adds drops, or closes Focus. Slide moves Colour, Focus, Ring or the balance.

The macros follow row 8 of the instrument brief (Density, Pitch Focus, Resonance, Colour, Spread, Motion, Grain, Gate) with these changes. Density is called Drops, Resonance is Ring, Motion is Gusts, and Spread is Width in the Air group. Grain and Gate gave way to the levels of Wind and Rain, because the balance between them is the first thing one wants to set, and Space took the place of Spread. Dust is covered by Leaves and Embers.

## Measured

| What | Target | Got |
|---|---|---|
| Level over the whole range of Focus | 4 dB | 1.0 dB |
| Energy within a semitone of the note at Focus 0, 50, 100 % | rising | -8.4, -1.0, 0.0 dB |
| Pitch of the whistle at Focus 100 % | 5 cents | 0.8 cents |
| Pitch of the first drop, four keys | 1 cent | 0.12 cents |
| Drops counted against drops asked (3, 12, 60 per second) | 20 % | 10, 1, 3 % |
| Four hard, fully pressed notes, six surfaces, 4 to 150 drops: loudest peak | +5 dBFS | +2.2 dBFS (before: +7.1 dBFS) |
| The same with a full gale instead of rain | +5 dBFS | -3.0 dBFS (before: +13.1 dBFS) |
| Swell: pressing one of two notes | only that one | +30.7 dB, the other -0.05 dB (it makes room in the shared sky) |
| Largest step during a pressure sweep, against the note held | 1.2 | 0.93 |
| Share of the wind above its third harmonic, velocity 0.3 to 1 | brighter | -22.0 to -15.5 dB |
| The same, pressing | brighter | -18.0 to -11.9 dB at +4.2 dB level |
| Largest step when a voice is taken, against the chord | 1.5 | 0.85 |
| Loudest preset; the same with a chord pressed hard | +4; +6 dBFS | +0.4; +3.0 dBFS |
| Bend of 5 semitones | 5 cents | 1.6 cents |
| One note at velocity 0.8, five keys | -18 to -9 dBFS | -17.0 to -13.8 dBFS |
| Load at 48 kHz, eight voices; worst block of 64 | 15 % | 2.9 %; 3.3 % |

## Limits

In a chord, pressing one pad to a full storm makes the other notes step back a little once the sky is full; that is the price of a storm that cannot run away. The wind is not a flow simulation: a gust does not jump between overtones as a real aeolian tone can. Thunder is missing. At high Drops with a long Ring the pool of 96 is used up and quiet tails are cut; that is masked by the rain itself but it is there. Judged by measurement and pictures, not yet by ear in Live or on Push.

## Borrowed code

None.
