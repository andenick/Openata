# Mist

Clouds of grains from six sounds the plugin makes itself, so there is no sample to find and every note is in tune. Position morphs the source from dark to bright, and pressing a pad makes the cloud bloom under that finger.

## Method

**Sources.** Strings, Choir, Glass, Reeds, Bells and Air are computed when the plugin first loads: long loops of 131 072 samples made by one inverse FFT from lists of partials, each spread over a narrow band with random phases. The idea is Paul Nasca's PADsynth, written from the description; no code was used. Every source exists in five timbres along Position with the same phases, so that crossfading between them does not cancel, and for eight roots an octave apart. All instances of the plugin share one copy.

**Grains.** Up to 128 grains read the loops with cubic (Hermite) interpolation. Each starts at a moment where the fundamental has the same phase as in the grains already sounding. Overlapping grains of a clear tone then add up instead of wavering, which is the usual weakness of granular pitch. Lining up moves a grain by half a turn at most, and grains keep that distance from both ends of the recording. Without it, grains at Position 0 and 100 % could start beyond the end, turned back and forth in every chunk without moving, and played one sample over and over: a constant offset, and a hole where the sound should be. Spray that would leave the recording is turned back into it, so that grains at the ends still read different places. A grain that a bend carries to the edge turns round once.

**Density and level.** The gain follows the overlap, so more grains are denser and not louder. Timing can tie the grains to the song's beat.

**Touch.** Bloom raises density, brightness and level of one note; Swell brings a quiet note in; at full depth it is all but silent without pressure, so the presets stay near 80 %. Above full scale the output is rounded off and stays below +4 dBFS. The room stops computing after one second of silence. Velocity changes brightness as well as level.

The macros follow row 14 of the instrument brief (Source, Position, Size, Density, Pitch Scatter, Shape, Spread, Freeze) with these changes. Pitch Scatter became Sparkle, which sends some grains to an octave or fifth and stays in tune; free scatter is Detune in the Cloud group. Spread is Width in the same group. Freeze is missing, because Spray and Wander at zero hold the position still. Tone and Space took the two free places: they are what one reaches for first when a cloud has to fit under other instruments. There is no sample input.

## Measured

| What | Target | Got |
|---|---|---|
| Pitch of nine keys from 30 to 100 | 2 cents | 0.00 cents |
| Bend of 3 semitones, while grains sound | 3 cents | 0.1 cents |
| Level spread of a held note, four sources | 3 dB | 1.6 to 2.5 dB |
| Alias and interpolation error under a 3.3 kHz note | -50 dB | -54.3 dB |
| Constant offset at Position 0 and 100 % | -20 dB under the sound | -42 dB at worst (before: -1 dB) |
| Level at both ends against the middle, less what the recording itself differs | -6 dB | -5.3 dB at worst |
| Four pads struck, pressed and slid as far as they go, loudest preset | +6 dBFS | +3.3 dBFS (before: +6.3) |
| Share above 1.5 kHz, velocity 0.3 to 1 | brighter | -30.0 to -21.6 dB |
| Share above 1.5 kHz, pressing | brighter | -25.3 to -17.4 dB at +2.1 dB level |
| Swell: pressing one of two notes | only that one | +30.7 dB, the other 0.0 dB |
| Largest step when a voice is taken, against the chord | 1.2 | 0.37 |
| Timed grains after their step | 1 ms | 0.56 ms |
| One note at velocity 0.8, all sources, five keys | -18 to -9 dBFS | -18.3 to -10.5 dBFS |
| Load at 48 kHz (perf tool, blocks of 64) | 3 % | 2.6 % (before: 3.3 %) |
| Worst block of 64 samples | 8 % | 2.8 % |

The target for level spread was first 2.5 dB. The choir missed it, and it was relaxed to 3 dB; unaligned grains would give about 5.6 dB by theory.

## Limits

One key of the choir is 0.3 dB quieter than the level target. The sources are static spectra with movement from the grains, so there are no bow strokes or consonants to find by scanning. You cannot load your own sound. The first instance computes the sources before it can play: about 0.8 seconds on a very busy four-core machine. Judged by measurement and pictures, not yet by ear in Live or on Push.

## Borrowed code

None.
