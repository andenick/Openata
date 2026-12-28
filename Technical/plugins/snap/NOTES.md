# Snap

A transient shaper that treats a sound as two parts, the hit and the body, and gives each a level in real dB. Live 13 has a transient shaper in Suite only and Drum Buss has one knob; neither lets you hear what is counted as the hit, or keeps a kick from dragging the hats with it.

## Method

Three followers run on a held peak: a fast one, a slow one with two poles (its rise time is Hit length) and one with a long release (Tail time). The share of the level that the slow one has not reached yet is the hit; how far the level has dropped below the long one is the tail. Only ratios are used, so there is no level threshold. Peaks are held for 6 to 12 ms (14 to 28 ms for lows) before the followers, so they see the level of a note and not its waveform. The idea of comparing followers is described in `Inputs/research/04_dsp.md` section 13; the hold, the two-pole follower and the ratio form are ours.

This is done for the whole signal and for three Linkwitz-Riley bands; Band split blends between the two. A band more than 38 dB under the whole is ignored, since that is what the filters leak. The gain itself (Attack x hit + Sustain x tail, in dB) is applied through first-order bands that add up to the input exactly, written as input plus change, so neutral settings pass every bit unchanged.

The clip adds the difference signal from a quadratic-knee clipper, antialiased with first-order antiderivatives (Parker et al., DAFx-16) at 4 times the rate. A stereo gain stage catches residual peaks after downsampling, with a 5 ms hold and 40 ms release.

The hit/body split is made from levels in three bands, in time, not from a spectrogram. That was a choice: a spectral split separates overlapping notes better but smears hits over its window (20 ms or more) and adds that much latency.

Macros differ from the brief in one place: Speed is called Hit length and carries milliseconds; Focus frequency became Hit tone, because one knob from thump to snap has no dead positions.

## Measured

| What | Target | Got |
|---|---|---|
| Neutral settings, and Mix 0 at extreme settings | null | bit-exact |
| Attack +12 / +6 / -12 dB on a 200 Hz drum | within 1.5 dB | +11.8 / +5.9 / -11.8 dB |
| Sustain +12 / -12 dB, 200 ms after the hit | within 2 dB | +11.7 / -11.6 dB, hit moves 0.0 dB |
| Same drum 40 dB quieter | within 1.5 dB | 0.3 dB |
| Gain ripple on held 41, 100 and 1000 Hz at +18/+18 dB | 0.3 dB | 0.00 dB |
| Hit plus Body minus input | -120 dBFS | -144 dBFS |
| Held 220 Hz note left in Hit between clicks | -40 dB | -156 dB |
| 0.5 ms click kept in Hit | -3 dB | -2.2 dB |
| Lifting a kick by 12 dB moves a 9 kHz ride | 2 dB | +9.3 dB at Band split 0 %, +1.5 dB at 100 % |
| Clip 11 dB into a 5 kHz sine: strongest alias | -60 dB | -80 dB |
| Clip sample peak above the setting | drums 0.6 dB | drums +0.16 dB, 5 kHz sine +0.23 dB |
| Largest step while controls jump, against the steady tone | 3 times | 1.1 times |
| Load at 48 kHz (test build, shared machine) | 5 % | 2 to 7 %, varies with what else runs |
| Latency at 48 kHz | | 101 samples; 5 with Look ahead off |

## Limits

- In dense material the hit is only partly above what was already sounding, so Attack +6 dB raises such a hit by less (3.5 dB on the battery's mix). The large number in the picture shows the real change.
- A kick has real energy above 180 Hz in its first milliseconds, which is why the ride still moves by 1.5 dB at full Band split.
- With Look ahead off, the first 1 to 2 ms of low notes pass before the low band has seen them.
- Clip allows up to 0.30 dB of sample overshoot on the wet signal before Mix and Output. Use Ceiling for true peaks.
- Sustain raises the noise floor between hits along with the ring.
- No sidechain input.

## Borrowed code

None.
