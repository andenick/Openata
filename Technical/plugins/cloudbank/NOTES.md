# Cloudbank

A live granular effect: it records the last ten seconds and plays up to 128 short pieces of them at once, moving or frozen. Live's Granulator is an instrument that needs a sample, and Grain Delay has one grain stream and no freeze.

## Method

    in -> + -> recording (10 s, 4 copies) -> grains -> haze -> low cut -> mix
          ^------- soft clip <- 100 Hz high-pass <- Feedback --+

- **Reading.** Every grain reads through an 8-point Kaiser-windowed sinc with 1024 positions. Three darker copies of the recording serve grains pitched up by more than 0.5, 8 and 16 semitones, so they do not alias.
- **Locking.** Grains taken from different moments cancel and detune each other when they carry the same note. Below full Texture a new grain moves its start by up to 16 ms to where the wave agrees best with the grain before (as in WSOLA; Verhelst and Roelands, ICASSP 1993). Without it, a sine lowered an octave came out 40 cents flat; with it, 2 cents.
- **Level.** Grains that agree add up in step, others by power. The measured agreement chooses between the two, so Density, Size and Texture hardly change loudness.
- **Freeze** fades the recording out and in over 4 ms at the seam and keeps grains a full length away from the end.
- **Feedback** is recorded again through a tanh, so it cannot exceed full scale. The high-pass is there because lows of overlapping grains always agree; without it 70 % feedback droned on for ever.
- **Sync** starts one grain per grid step of the song.
- **Haze** is five allpasses into an eight-line network of 1.3 s.
- **Macros** as in the brief. No preset is frozen, because a frozen empty recording is silent.
- **Picture.** The land is the recording, the present on the right, with more room for the recent past. Each puff is a grain over the moment it plays: height is pitch and side, size is its window. The shaded strip is where new grains start. Drag the post for Position and Pitch.

`ct_dsp::grain::GrainEngine` was not used: it does not expose grain positions, aliases when pitched up, and cannot lock grains.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| Four even grains at speed 1: level and loudest sideband | 0.1 dB, -80 dB | -0.001 dB, -103 dB |
| Level from 2 to 200 grains per second (overlap 1 to 100), full spray | 2 dB | 3.0 dB range |
| Level from 20 to 1500 ms at 25 per second | none set | -4.0 to 0.0 dB, lowest at 20 ms where gaps remain |
| Pitch at -12, -5, +7, +12, +24 semitones | 5 cents | within 1.9 cents |
| Alias of 15 kHz raised an octave | -50 dB | -58 dB |
| Images of 6 kHz lowered a fourth | -50 dB | -68 dB |
| Frozen level over 16 s, new sound leaking in | 2 dB, -70 dBFS | -0.9 dB, -196 dBFS |
| Click from freezing and letting go, 220 Hz sine | -45 dB | -57 dB |
| Feedback 100 % after a loud input | under 6 dBFS | peak -1.5 dBFS |
| Feedback 70 %, 15 s later | -40 dBFS | -80 dBFS |
| Sync 1/16: grain start against the grid | 1 ms | 0.1 ms |
| Memory allocated with 99 grains sounding | none | none |
| Load, CPU time, dev build | 15 % | 4.0 to 5.7 % |

## Limits

- The level over density misses its 2 dB target by 1 dB.
- Spread moves grains by turning one side down. On a steady mono chord the sides stay fairly alike (correlation 0.85), and the cloud gets 2.3 dB quieter.
- Even at 100 %, Feedback without pitch fades over about 20 s. It is not an endless loop; use Freeze for that.
- Locking follows the strongest wave in a chord, so the other notes may still beat.
- After a freeze is released, older parts of the recording still hold the frozen sound for up to ten seconds.
- Judged by measurement only. Nobody has listened to it yet.

## Borrowed code

None.
