# Stillness

Spectral freeze, blur and smear. It turns notes into pads, holds a chord for as long as you like without a loop, and dissolves a part into tuned noise. The picture shows what arrives (light) and what lingers (dark).

## Method

- `StereoStft`, 4096 points at 44.1 and 48 kHz (doubled with the rate), 8 overlapping frames.
- **Memory.** Each bin remembers a level and a direction per channel. Where the input is as loud as the memory, the memory is the input. Where the input is quieter, the memory fades at the rate of Blur and keeps turning by the phase advance last measured between frames, averaged over about two frames weighted by energy.
- **Whole partials.** The spectrum is cut at the valleys between peaks and every region turns by the advance of its peak, so a partial keeps its shape and does not beat with itself.
- **Freeze** stops following and fading. It takes effect at the first frame with sound (above -66 dB) whose level is no longer rising by more than 1 dB per frame, which skips attacks. Frames overlap, so it enters and leaves without a click.
- **Drift** gives each partial a slow random pitch (up to about 25 cents standard deviation at 100 %) and level (up to about 5 dB), partly different left and right. It is a wander of the frequency, not random phase per frame, so the tone stays clean.
- **Smear** replaces a share of each bin by noise with the energy of its neighbourhood (up to nearly a semitone and three bins to either side). The gain for 8 incoherent overlapping frames is the square root of 8.
- **Mix.** Up to 50 % the original is untouched and the memory adds only what the original no longer contains, so steady notes do not get louder. Above, the original gives way.
- **Low and High** choose what is remembered. The rest passes unchanged at every Mix.

## Measured

| What | Target | Got |
|---|---|---|
| Mix 0 against the delayed input | identical | identical |
| Mix 100 %, Blur 0 (brief S1) | -120 dB | -141 dB |
| 440 Hz frozen for 10 s (brief S2): level | 0.2 dB | 0.000 dB at the start and at the end |
| pitch | 1 cent | 0.000 cents |
| sidebands at the hop rate | -60 dB | -63 dB |
| Frozen drum hit: modulation at the frame rate | -30 dB | -44 dB |
| Blur 1 s and 4 s, measured decay | 5 % | 1.00 s, 4.00 s |
| Steady note at Mix 50 %, Blur 5 s | 0.2 dB | 0.00 dB |
| Level at Smear 30, 60, 100 % | 1 dB | -0.12, -0.14, -0.07 dB |
| 60 Hz with Low at 200 Hz | -60 dB | -78 dB error, -82 dB left behind |
| Drift 100 % | in tune, moving, wide | +1 cent mean, 16 cents widest, correlation 0.01 |
| Latency | reported | 4096 samples (85 ms) at 48 kHz |
| Load at 48 kHz (test build, busy machine) | 15 % | 8.2 % |

## Limits

- 85 ms of latency. The host compensates in playback, but playing live through it feels late. Shorter windows would merge low notes.
- Two partials closer than about 25 Hz share one region and one pitch. Low chords freeze into something simpler than they were; Low at 100 Hz or more avoids that.
- Attacks inside the held sound are softened by the window. At Mix 100 % a drum loses its punch only through Fade in and Blur; the untouched signal is still exact.
- A freeze is lost when the host restarts the plugin or the set is closed; only the switch is saved. On reopening it waits for the next sound.
- The meters `held_level` and `live_level` are power within the band from one window, good to about 1 dB.

## Borrowed code

None. The library's `SpectralFreeze` is mono and cannot fade or follow, so this plugin has its own.
