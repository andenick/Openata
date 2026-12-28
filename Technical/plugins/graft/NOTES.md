# Graft

A vocoder: one sound (the voice) lends its changing spectrum to another (the carrier). The carrier is the sidechain or a built-in synth, so it also works with nothing routed. The picture shows both spectra band by band, with threads leading into the result between them; Formant slants the threads.

## Method

**Bank.** 6 to 40 bands, evenly spaced in octaves from 70 Hz to 13 kHz. Each is two ct-dsp state-variable band-passes in a row. Neighbours are added with opposite signs and overlap so that the sum is flat.

**Levels.** Every band's amplitude comes from the band and its quadrature copy, taken from the same filter, instead of a rectifier. This leaves little ripple, so short release times do not buzz much. No band is asked to move faster than it can. A fast attack with a slow release reads high, so each band is corrected by its own slow mean power.

**Morph is cross-synthesis, not a wet knob.** Per band, in dB: result = carrier + Morph x (voice - carrier). At 100 % the carrier's own colour is divided out and replaced, which makes dull carriers intelligible. At 50 % the result has the average of both spectra. A band is lifted by 36 dB at most.

**Noise.** While most of the voice's energy lies above 3.5 kHz, hiss replaces the carrier in front of the bank.

**Level match.** A slow gain makes the result as loud as the voice (or, with Morph down, as loud as the mix of both). It pauses while the voice does, so long releases can ring.

**Freeze.** When a set opens with Freeze on, Graft waits for an audible voice to settle before holding its spectrum. With Itself as the carrier, both the middle and the sides contribute to the analysis. The carrier keeps its stereo image. A linked gain stage protects the mixed output at 0.98 peak and leaves Mix at zero untouched.

**Built-in synth.** Two alias-free saws per note, up to four notes. Follow uses YIN and holds the last note, rounded to semitones.

**Routing.** If the sidechain has never carried sound, Follow takes over. Input is turns the roles around for use on the synth track.

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| Pink voice, white carrier: distance from pink at 14 frequencies, 24 and 40 bands | 2 dB | 1.3 dB |
| Same at Morph 50 %: distance from the average of both | 2 dB | 1.0 dB |
| Bank with all gains equal, 75 Hz to 12 kHz, 8, 24 and 40 bands | 2 dB | -0.7 to +1.4 dB |
| Silent voice, loud carrier | -90 dBFS | -200 dBFS |
| Half a second after the voice stops, Release 45 ms | -90 dBFS | -200 dBFS |
| Formant -12, -5, +4, +12 st: peak moved by | within 1 st | -11.6, -4.8, +3.7, +11.3 st |
| Follow on a melody sung 30 cents sharp | the semitone | 0 cents off it |
| Level against the voice, five carriers; the same 20 dB quieter | 3 dB | 0.4 dB; 1.4 dB |
| Buzz of a 110 Hz vowel on a sine, attack 3 ms, release 45 ms | none set | -36 dB; -20 dB at the fastest settings |
| Random changes on a 220 Hz sine, above 6 kHz | -38 dB | -40 dB |
| Residual at Mix 0; latency | -120 dBFS; 0 | -200 dBFS; 0 |
| Load (test build, processor time), 24 bands; 40 bands with a four-note chord | 15 % | 7 %; 11 % |

## Limits

- Nothing below 70 Hz or above 13 kHz passes the bank. Blend some input back with Mix for air.
- The level match takes about a second to settle, so the first word can be a few dB off.
- Changing Bands rebuilds the filters and can click.
- Hiss is recognised by spectrum alone: hi-hats count as S sounds. Turn Noise down on drums.
- Follow reads one note at a time.
- Notes cannot be played from a keyboard here: effects in this framework have no note input. Use a synth track as sidechain.
- Speech was tested with a synthetic voice only, so intelligibility is not measured.

## Borrowed code

None.
