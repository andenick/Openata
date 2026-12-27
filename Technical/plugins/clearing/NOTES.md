# Clearing

A dense algorithmic reverb that gets out of the way. Live's Reverb and Hybrid Reverb need a compressor and a sidechain to duck, and ducking there takes the whole tail down. Clearing compares source and tail band by band, needs no threshold, keeps its loudness when Decay moves, can tie its decay to the bar, and shows how each frequency dies away.

## Method

    in -> pre-delay -> early reflections (image source, 24 taps) ----------------------------+
                  \-> 6 allpasses per side, three scales blended by Size -> 32-line network -+-> low and high cut -> 4-band duck -> width -> mix

- **Tail.** `ct_dsp::reverb::Fdn<32>` (Hadamard mixing, prime lengths over 1:2.6, 25 to 125 ms longest line, per-line shelves for frequency-dependent RT60 after Jot and Chaigne, AES 90, 1991). A first version with 16 lines rang: the spectrum late in the tail spread 9 to 10 dB within a third octave, where noise gives 5.6. Smoothness needs total delay, not cleverness; 32 lines hold 0.5 to 2.6 seconds of it.
- **Onset.** The network is silent until its shortest line comes round (up to 48 ms), so the diffused input is also sent straight to the output. This took the density of the largest hall at 50 ms from 0.19 to 0.71. The allpass gain is 0.64 and drops for very short decays so that the diffusers never outlast the tail.
- **Loudness.** The tail is scaled by sqrt(1 - g^2), with g the loss per pass at 700 Hz, so steady sound comes out equally loud at any Decay.
- **Freeze.** Losses and input fade out over 80 ms, then the loop is closed with whole-sample reads, which are lossless. The way back is the same.
- **Duck.** Source and tail are split at 250, 1200 and 5000 Hz (Linkwitz-Riley, flat sum). A band ducks fully while the source is less than 3 dB below the tail and not at all when it is 15 dB below. Duck focus blends from one decision for all bands to one per band.
- **Macros.** The eight from the brief, with Decay before Size because it is reached for first. The brief's tempo-locked decay, freeze and tail EQ are in the detail rows. A Diffusion knob was tried and removed: every setting but the highest sounded worse.
- **Picture.** Thin lines are the settings: equaliser and RT60 by frequency, now at the back and later at the front, using the same functions as the sound. Solid shapes are the measured wet spectrum, moving forward as it ages. Low cut and Damping can be dragged on the surface.

## Measured

At 48 kHz, reverb only, unless noted.

| What | Target | Got |
|---|---|---|
| Echo density reaches 0.9 (small, default, hall) | 100 ms | 10, 17, 31 ms |
| Echo density afterwards | above 0.8 | never below 0.90 |
| Third-octave energy, 100 Hz to 6.4 kHz, spread | 2 dB rms | 1.5, 1.4, 1.3 dB |
| Spread inside a third octave late in the tail (noise 5.6) | under 7.5 dB | 6.6, 7.1, 6.5 dB |
| RT60, 500 Hz to 8 kHz, at 44.1, 48 and 96 kHz, Motion 0 | 6 % | within 4.2 % |
| RT60 at 125 Hz | 15 % | within 7.1 % |
| RT60 against the drawn curve with damping and bass decay | 30 % | within 5 %, but 20 % longer at the damping corner |
| Loudness of steady noise, Decay 0.4 to 6 s, Size 0 to 100 % | 4 dB | 2.0 dB |
| Level after 12 s of freeze | 0.3 dB | 0.1 dB |
| Largest step entering or leaving freeze | 1.3 times normal | 0.1 times |
| Largest step while Size, Pre-delay, Decay, Damping or Motion move | 3 times steady | 1.2 times |
| 12 dB duck while a tone plays, and 0.6 s after | -12, 0 dB | -12.0, 0.0 dB |
| Bass note at Focus 100 %: low band, high band | -12, 0 dB | -12.0, 0.0 dB |
| Decay lock, one bar at 150 bpm | 1.60 s | 1.57 s |
| Correlation of left and right tails | under 0.2 | 0.00 |
| Mix 0 | exact | exact |
| Load at 48 kHz (test build, CPU time) | 15 % | 11 % |

## Limits

- With Motion up, the interpolated reads shorten the tail at the very top: at 30 % the RT60 is about 8 % short at 8 kHz and 40 % short at 16 kHz.
- Size bends the pitch of a sounding tail while it moves, like old hardware.
- Below about 200 Hz small sizes have few modes, so single bass notes can come out several dB louder or softer than their neighbours. Low cut hides it; real small rooms do the same.
- Early reflections are fed in mono.
- Judged by measurement only. Nobody has listened to it yet.

## Borrowed code

None.
