# Hearth

A string machine: twelve clocks divided down to every key, four registers with fixed resonances, and an ensemble of three bucket-brigade delays. Live has no divide-down instrument; its chorus has fewer lines and no fast sweep. What the originals never had is a hand: here pressure, slide and velocity act on each key by itself.

## Method

**Generators.** Twelve 64-bit counters run eleven octaves above the lowest octave of keys and are shifted down for each key, so all octaves and registers of a note stay in phase for ever, as in divide-down hardware. Each phase reads a band-limited saw (27 tables, three per octave, harmonics below 20 kHz), made once when the plugin is loaded. Age detunes the twelve clocks by fixed errors and slow wander. A bend adds phase to one key only.

**Keys.** All keys sound, up to 32 with their releases. Each has an attack towards 1.25 that stops at 1, an exponential release, and a tilt above 900 Hz that velocity and pressure move. The 33rd key fades a released slot out in about 4 ms before using it.

**Registers.** Cello 16', Strings 8' and Violin 4' run through fixed high, low and peak filters of their own. Brass gives every key a resonant lowpass that opens as the key swells.

**Ensemble.** Three bucket-brigade delays around 5.2 ms, a third of a turn apart, each moved by the sum of a slow sine (0.6 Hz, up to 2.3 ms) and a fast one (5.9 Hz, up to 0.5 ms) (`Inputs/research/04_dsp.md`, section 18). The delays themselves are modelled after M. Holters and J. Parker, "A Combined Model for a Bucket Brigade Device and its Input and Output Filters", DAFx-18: the clock is what moves. Left, centre and right are mixed so that the mono sum does not depend on Spread.

**Phaser and space.** Six first-order allpasses with feedback, swept a quarter turn apart on the two sides, then the ct-dsp plate. Half a second after the last sound has fallen below -120 dBFS all of this rests.

**Level.** Each key is levelled for its registers: their power, predicted from what a saw leaves below each register's lowpass and above the 900 Hz of the finger's treble, against that of the default mix, to the power -0.4; what a finger adds is held back by the power -0.28 only, because it is meant to be heard. So a single register and all four lie within 6 dB, and the default mix is unchanged. A chord pressed to full Brightness still peaks almost 10 dB higher.

**Ceiling** (`src/guard.rs`, the same file in Partials, Vowel, Reed and Hearth). After Level, a peak follower without look-ahead or latency holds the output at or below -0.5 dBFS. It rises at once, waits 15 ms, lets go over 200 ms, and does nothing below -4.4 dBFS. It replaces a waveshaper that rounded everything above half scale and distorted every hard chord.

**Touch.** Pressure goes to brightness, the octave above, swell, vibrato or a trembling bow; slide to the same without swell; all per key.

## Measured

At 48 kHz. All by `tests/hearth.rs`.

| What | Target | Got |
|---|---|---|
| Tuning of the twelve clocks, Age 0 | 0.1 ct | 0.000 ct |
| Spread of the twelve, Age 100 % | 2.5 to 9 ct | 4.5 ct, from -7 to +8 |
| Shared partial of three octaves over five seconds, Age 100 % | steady within 0.7 dB | 0.03 dB |
| Alias at key 84 and 96, everything open | -70 dB | -99 and -94 dB |
| Ensemble in mono: deepest partial below the mean of eight, over nine seconds | 6 dB | 3.6 dB |
| Correlation of left and right, Spread 100 % | below 0.6 | 0.08 |
| Level change by the ensemble, two keys | none set | 6.3 dB on one side, 5.6 dB in mono |
| Pressure on one of two keys: Brightness (partial 6) / Octave / Swell | +6 / +2 / +20 dB, other key 0.5 dB | +6.1 / +5.6 / +35 dB, other key 0.00 dB |
| Four keys struck at full velocity, then pressed to the bottom, without the ceiling | +6 dBFS | default +1.3, Brightness at 100 % +5.5, that with all registers open +7.0 dBFS |
| Loudest sample at Level +6 dB, pressed | 0 dBFS | -0.54 dBFS |
| Level across seven mixes of registers | 8 dB apart | 5.6 dB (12.2 without the levelling) |
| Hard against soft stroke | brighter, not only louder | +3.4 dB, eighth partial another +4.0 dB |
| Per-key bend | 0.5 ct | 0.00 ct, neighbour unmoved |
| Peak of one key / ten keys at full velocity | -19 to -8 / below -0.5 dBFS | -14.0 / -0.8 dBFS |
| Latency | 16 samples | 0 |
| Load, two chords a second | 15 % | 3.1 % of a core; worst block of 64 samples 3 % |
| Load in silence, against one held key | 40 % | 16 % (103 % before it rested) |

## Limits

Hard chords with bright registers reach the ceiling, which takes up to 7 dB off the loudest presets; turn Level down if they sound squeezed. The ensemble breathes by about 6 dB on held intervals, as three moving combs do; a lower Ensemble setting calms it. The compander found around some hardware delays is not modelled. Brass has no envelope controls of its own; it follows Attack. It has been judged by measurement and pictures, not yet by ear on monitors.

## Borrowed code

`src/guard.rs` is shared by copy with Partials, Vowel and Reed. `src/bucket.rs` is a copy of the file of the same name in this suite's Sway plugin, except that the wanted length is given in stages, worked out once per block instead of once per sample. Its filter values are those published in jpcima/bbd-delay-experimental, Boost Software License 1.0 (https://www.boost.org/LICENSE_1_0.txt); no code was taken from there.
