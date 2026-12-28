# Bowl

Singing bowls and bowed glass under your fingers. A stroke rings, pressing rubs the rim until it sings, and letting go lets it ring on with the slow beating that real bowls have.

## Method

**Rim.** A note is six ways for the rim to bend, each a pair of damped rotations a little apart in frequency, because no bowl is perfectly round. One half of a pair bends along the angle where the other stands still. Beat is the distance of the lowest pair in Hz. Six materials differ in the ratios of their modes and in how fast the high ones die.

**Stroke.** The mallet pushes for a short half wave. Felt stays longer and wraps round short waves, so it is duller; velocity shortens and hardens it.

**Rubbing.** Friction depends on the slip between mallet and rim: it rises, peaks at 22 % of the mallet's speed and falls again. The falling part feeds the rim, so the tone grows from the noise of the contact by itself and settles where the rim moves as fast as the mallet. Pressure raises speed, grip and hardness. The jerks of sticking and slipping are mixed in as Edge. This follows the general idea of modal and banded-waveguide models of rubbed bowls (G. Essl and P. R. Cook; O. Inacio, L. Henrique and J. Antunes). The names and the typical mode ratios are from memory, not from an opened paper, and the ratios were not fitted to a recording.

**Three corrections were needed** and are worth knowing when changing the code:

- Strong friction pulls low notes flat, by up to 64 cents at first. It now eases off once the rim swings, and low bowls build no faster than 30 periods.
- Energy left behind by the turning mallet ran round the rim as a wave and made loudness depend on history, by up to 14.6 dB. While rubbing, swings that are not under the mallet are now damped.
- A turning pattern is heard as a Doppler shift of twice the Turn rate. It is computed and taken back.

**Touch.** Press goes to Rub, Swell, Mallet or Water; slide to Mallet, Water, Beat or Turn.

This instrument has no row in the brief, so the macros are its own. Rub is one of them so that keyboards without pressure can play it as well.

## Measured

| What | Target | Got |
|---|---|---|
| Ring asked 2, 6, 15 s (key 60) | 5 % | 2.01, 6.01, 15.03 s |
| Beat asked 0.8, 2, 6 Hz | 3 % | 0.80, 2.00, 6.00 Hz |
| Pitch while rubbed, six bowls, keys 40 to 88 | 6 cents | 1.6 cents |
| The same with Turn up to 1.5 Hz, gentle and firm | 6 cents | 2.9 cents |
| Loudness while rubbed, over keys, Turn, Beat and time | 3.5 dB | 1.9 dB |
| Time from first touch to half loudness, key 40 / 64 | short | 380 / 170 ms |
| Level 0.1 s after letting go | 3 dB | -0.4 dB |
| Share above 400 Hz, velocity 0.25 to 1 | brighter | -44.2 to -33.2 dB |
| Share above 400 Hz, rubbing gently to firmly | brighter | -41.7 to -18.2 dB at +13.1 dB level |
| Pressing one of two notes | only that one | +81 dB, the other 0.0 dB |
| Largest step in a pressure sweep, against the firm note | 1.5 | 1.02 |
| Alias under a 1.57 kHz note, rubbed as hard as possible | -40 dB | -66.8 dB |
| One note at velocity 0.8, six keys | -18 to -9 dBFS | -17.9 to -13.1 dBFS |
| Load at 48 kHz, eight voices (test build) | 15 % | 4.0 % |
| Worst block of 64 samples | 100 % | 4 % |

## Limits

Rubbing answers in 170 to 380 ms by design, so fast lines must come from strokes. While the rim is rubbed firmly it does not beat; the beating returns when you let go. The higher modes are struck but hardly ever sung, whereas a real bowl can be made to jump to its second tone. The tests take about 90 seconds on a machine shared by many builds, above the 30 seconds the guide asks for. Judged by measurement and pictures, not yet by ear in Live or on Push.

## Borrowed code

None.
