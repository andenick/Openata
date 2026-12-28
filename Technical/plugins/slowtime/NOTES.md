# Slowtime

Half-time, reverse, tape stop and varispeed that stay locked to the bar. Live can do each of these by warping a clip or with a chain of devices; here they are one performable effect on any track or bus, with the read head's path drawn so you can see which part of the bar you will hear and which part is thrown away.

## Method

Audio is written to a 33 s stereo ring and read by heads that run at another speed. The song is divided into windows (1/8 to 4 bars, counted from song position). At each window start the read head returns to the present:

- up to 100 % the head starts at the beginning of the current window and falls behind, so the first part of the window fills all of it;
- above 100 %, and backwards, it reads the window before this one. Playback stays live until a whole window has been recorded, including when the song starts partway through a window.

When Speed returns to 100 % forward, a short crossfade removes any remaining delay, even a fraction of a sample.

**Blends end on the beat.** The usual half-time crossfade starts at the bar line and softens the downbeat. Here the next head fades in *before* the boundary, playing the present at normal speed, and changes speed exactly on the beat, so the attack is at full level whatever the Crossfade. The change of direction is rounded into a parabola 1 ms to either side, which removes the kink in the wave.

**Interpolation** is a 32-tap Kaiser-windowed sinc with 256 interpolated phases, normalised to unity at DC, with narrower kernels above 100 % so nothing folds. It needs 16 samples of look-ahead, reported as latency. The kernel at 100 % is exact at whole samples, which is why normal speed nulls.

**Tape stop** lowers the speed linearly, as a brake does, and the level follows over the last quarter of the speed range. While braking or spinning up the head ignores window starts. Auto stop places the brake so that it ends on the bar line and restarts cleanly there.

**Mix** is linear while the tape is at the present (identical signals) and equal power once it is not.

The eight macros follow the brief. Snap speed is on by default because a half-time effect that is 30 cents off is never what anyone wanted.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| Residual at 100 % speed, or Mix 0 | -120 dBFS | -144 dBFS or lower |
| Image of 9 kHz played at half speed | -80 dB | -112 dB |
| 18 kHz at double speed, folded | -60 dB | -85 dB |
| Two identical bars in, difference between bars out | -80 dBFS | -81 dBFS (reverse), -147 or lower (forward slow) |
| Level of the first 0.5 ms of a bar, Crossfade 1 to 250 ms | above -0.5 dB | +0.85 dB at every setting (interpolation overshoot on a hard onset) |
| A bar looped by the host against the same bars played on | -70 dBFS | -74 dBFS or lower |
| Reverse against a true reversal | -80 dBFS | -144 dBFS |
| Pitch halfway through a linear brake from 1 kHz | 500 Hz | 500 Hz |
| Energy above 6 kHz at a jump, 220 Hz sine | -50 dB | -54 dB at an auto stop, -63 dB or lower elsewhere, including while switching every control |
| Low bypass at 200 Hz: 50 Hz kept, 2 kHz slowed | 0.3 dB | -0.03 and -0.01 dB |
| Load (test build) | 5 % | 0.8 % processor time |

## Limits

- No pitch-preserving mode: speed and pitch move together, as on tape.
- Windows longer than 15 s (four bars below 64 bpm) fall back to half their length.
- Windows count quarter notes from the start of the song, so after a change of time signature the bar windows no longer start on bar lines.
- With Low bypass on, the crossover adds its allpass phase to the whole signal.
- Changing the tempo while a window plays moves the point where it returns; the join is still blended.

## Borrowed code

None.
