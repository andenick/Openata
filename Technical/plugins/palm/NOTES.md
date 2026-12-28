# Palm

Two hand drums, one large and one small, in the spirit of conga, djembe, frame drum and tabla. The hand decides what happens: how hard and where it lands picks the stroke, and leaning on the skin bends and damps what still rings. Sample libraries answer a hit with a recording; here the skin goes on living under the hand, a mute stops the open tone before it, and every key can be a drum in tune.

## Method

- **The skin** (`src/skin.rs`) is fifteen modes of an ideal round membrane: the lowest twelve, and three that live in a narrow band along the rim (12, 17 and 23 nodal diameters). Their shapes are Bessel functions, computed at start. A hit moves each mode by its height where the hand lands, less for a wide hand. Each mode is a decaying rotation, so pitch and damping can move without a click.
- **Overtones** slides the modes from the plain skin (1, 1.593, 2.136, 2.296 ...) to whole numbers, as the paste in the middle of an Indian drum does (Raman 1934).
- **The hit** is a raised-cosine push. A hard hand and a hard hit touch for less time and so start more overtones.
- **Strokes.** Bass: wide and near the centre. Open: fingers at Place. Slap: at the rim, very short and narrow, so that it finds the three rim modes; they ring for 30 to 60 ms with a short puff of filtered noise in front and little ring underneath. Mute: the hand stays. They blend over 8 % of velocity around each border, so a border has no jump.
- **Body** is one resonance an octave below the skin. **Give** starts hard hits sharp. **Buzz** is noise that rattles while the skin moves far enough.
- **Layout.** Notes: every key is a drum at its own pitch, ten at once. Pads: two drums on sixteen pads from C1 (36), low on the left two columns, high on the right two; rows from below by touch, bass, mute, slap. Pads of one drum share its skin.
- **Touch.** Palm bends up to 7 semitones and damps the overtones most. Rub feeds the skin with noise for as long as you press. Roll repeats in time from the next step. Slide moves from the open tone to the bass at the centre when a hit lands; moving it later damps.
- **Bus.** Tilt, small room, level-matched tanh with antiderivative antialiasing at twice the rate.

## Measured

| What | Target | Got |
|---|---|---|
| Modes 1, 2, 3, 5 at Overtones 0 and 100 % | 6 cents | 0.0 cents |
| Mute, open, slap (velocity 0.15, 0.6, 1.0 on C2) ring to -60 dB | mute and slap shorter than open | 105, 765, 180 ms |
| Centre of the first 0.2 s: bass, open, slap | bass below, slap far above | 78, 187, 842 Hz |
| Share of the first 30 ms above 1 kHz: open, slap | slap 10 dB more | -34, -3 dB |
| Rim modes of a slap above what lies between them, 5 to 47 ms after the hit | 6 dB | 22, 34, 44 dB |
| Offset left by a roll in thirty-seconds, by soft mallets that damp | -24 dB | -31, -87 dB |
| A mute 0.25 s earlier on the same drum, on the other | 20 dB apart | silent, -44 dBFS |
| Full pressure on Bend at depth 100 % | 12 semitones | +12.00; largest step 1.29 times (pitch alone gives 2) |
| The other ringing drum meanwhile | 0.5 dB | 0.00 dB |
| Rub after one second: no, half, full pressure | silent, rising | -112, -18, -10 dBFS |
| Largest step at a second hit | 1.6 times the first | 0.95 times |
| Peak at velocity 0.8, C1 to C5, default | -18 to -9 dBFS | -12 to -15 dBFS |
| Load, ten drums held and pressed, worst block of 64 | 15 % | 2.6 %, 4.3 % (optimised build, shared machine); 0.1 % when silent |

## Limits

- Two drums with one set of controls: Low drum and High drum set only the pitch of the pads.
- Slide needs a controller that sends it. Without it use the bass row of the Pads layout, or fix Stroke.
- The two skins of a real two-headed drum are coupled; these are not. Body is one resonance, not a measured shell.
- Only one point on the skin is struck at a time, and all hits come from the same side.
- Slaps are the least real stroke: three rim modes stand for the dozens of a real skin, and the hand itself is a puff of filtered noise.
- Judged by measurements only; nobody has listened to it in this build.

## Borrowed code

None.
