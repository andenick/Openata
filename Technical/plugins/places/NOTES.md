# Places

A convolution reverb without samples. Ten impulse responses are calculated inside the plugin, so any two can blend into a space between them, and size and decay change the space itself and do not stretch a recording. Live's Hybrid Reverb loads recordings and cannot morph them.

## Method

**Convolution** (`src/conv.rs`). The first 64 samples run as a direct filter, then FFT partitions of 64, 512 and 4096 samples (doubled at 96 kHz, times four at 192 kHz). The two larger sizes start late enough to spread their work evenly over a block (Gardner, JAES 1995). There is no added latency. Two responses can be loaded: a new one fades in while the old one still plays.

**Places** (`src/place.rs`). A response is a texture of constant level, split at 250 Hz, 1.5 and 6 kHz, times one level curve per band.

- Rooms, hall, cathedral: random reflections whose rate grows with the square of time, as geometry demands, turning into noise. Tiled room adds a flutter between two walls.
- Plate and foil: dense from the first sample, with different balances of low and high decay.
- Spring tank: two loops through 64 stretched allpasses, so every echo is a longer chirp (after Välimäki, Parker and Abel, JAES 2010).
- Glass bells uses 40 inharmonic partials with a small spread of frequencies around each one. That keeps sustained notes from setting off a single loud resonance. Rain produces 55 echoes per second and Bloom has a 1.1 s swell.

All instances share the same 48 kHz spring and bell textures. Fractional reads account for the host sample rate and the Size setting.

**Morph** blends decay times by ratio, levels and arrival in a straight line, and mixes the textures at equal power. Halfway between a 0.5 s room and a 6 s cathedral is one 1.7 s space. A plain crossfade would give the room with a cathedral behind it.

**Rendering** happens on the audio thread, 20 samples of response per sample of audio, with no allocation. A change is heard after 0.1 to 0.5 s. Long partitions are transformed one channel at a time in a block that renders nothing. Only the first block after loading waits for its response.

**Loudness.** Each response is scaled by its weighted energy, with a small fixed trim per place.

**Macros** as in the brief. Pre-delay is a delay line and Tone a tilt filter, so both act at once.

**Picture.** Place A far behind, place B in the middle, the blend in front with its true spikes. The input travels over the front ridge at the speed of time, so the black part is what sounds now. Drag the slope for Decay and the path between the names for Morph. Time starts after the pre-delay.

## Measured

At 48 kHz unless noted.

| What | Target | Got |
|---|---|---|
| Convolution against the direct sum, 48 and 96 kHz | -80 dB | -124 dB |
| The same after fading to another response | -80 dB | -131 dB |
| Added latency | 0 | 0 samples |
| RT60 against the time shown, all ten places | 20 % | within 9 % |
| RT60 from Wooden room to Cathedral at 0, 25, 50, 75, 100 % | rising evenly | 0.48, 0.96, 1.70, 3.14, 6.01 s |
| Loudness of all places on a steady chord, Decay 30 to 300 % | 12 dB window | -0.6 to +2.1 dB |
| Loudness difference across all places on three five-note chords | 6 LU | 3.2 to 5.6 LU |
| Echo density: Wooden room at 40 ms, hall at 180 ms, plate at 12 ms | 0.85 | 0.98, 1.15, 1.34 |
| Clicks above 4 kHz when any control jumps, 220 Hz sine | -45 dB | -70 dB |
| Cathedral after a 300 ms cut-off | -70 dB | -97 dB |
| Longest response rendered while playing | 700 ms | 550 ms |
| Load, CPU time, dev build | 15 % | 1.9 to 2.5 % |
| Load while Morph never stops, and the longest 128-sample block, optimised build | 15 %, under 2.67 ms | 5.7 %, 0.25 ms |
| Memory allocated while rendering | none | none |

## Limits

- The spaces are models, not measurements of real ones. There is no loading of impulse responses, because the framework has no file access.
- Nothing moves inside a response: no modulation, as with any convolution.
- Left and right are convolved separately with a little crossfeed. It is not a four-channel "true stereo" response.
- Responses stop after 8 s.
- Turning Size, Decay or Morph renders again and again, so a fast automation is heard in steps of 0.2 to 0.5 s, each faded.
- The first block after loading takes as long as rendering the response, up to tens of milliseconds.
- At 192 kHz an instance holds about 70 MB of spectra.
- Judged by measurement only. Nobody has listened to it yet.

## Borrowed code

None. Uses the `realfft` crate directly, because `ct-dsp` offers no convolution or public FFT.
