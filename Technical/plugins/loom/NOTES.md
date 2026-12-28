# Loom

A wavetable polysynth played through its table: pressure moves one note at a time from the first wave to the last. Live's own wavetable instrument has more tables and a modulation matrix; Loom shows every sounding note as a thread in the table, bends waves while they are read, and is ready for the hand without any mapping.

## Method

**Tables.** Eight tables of twelve waves, all computed from formulas when the plugin is loaded (partials directly, or by Fourier analysis of a drawn cycle), so there is no sample content. Waves have equal energy, slightly less for bright ones. Each is kept in 21 band-limited copies half an octave apart; a reader fades to the darker copy before the pitch needs it. The twelve waves of one phase lie next to each other in memory, so moving through the table costs one cubic read and not two. The tables take about 11 MB and are shared by all instances.

**Warps.** A warp changes the phase at which the wave is read: Bend moves the middle of the cycle, Sync reads the wave several times per cycle and closes just before the restart, Pinch reads it quickly with round corners and then rests, Feedback and Ripple add a sine of one or five turns, Steps rests on stairs. Reading faster raises the bandwidth, so the copy is chosen for the steepest part of the warp. Voices run at twice the host rate.

**Voices.** Eight voices with one to seven readers. Readers of neighbouring pitch stand on opposite sides and every second voice is mirrored. Drive is a tanh before the filter; the filter is one or two trapezoidal state-variable stages from ct-dsp, followed by a soft ceiling. One envelope moves level, filter, position and warp. Every voice wanders through the table on two unrelated slow sines.

**Touch.** Pressure goes to position (and opens the filter a little on the way), warp, brightness, swell or vibrato; slide to position, warp or resonance; all per note.

## Measured

At 48 kHz. All by `tests/loom.rs`.

| What | Target | Got |
|---|---|---|
| Tuning of all tables at four places | 0.1 ct | 0.007 ct |
| Loudness within one table | 5 dB | 0.1 to 3.9 dB (worst: Reeds) |
| Alias without warp at 523 and 1568 Hz | -80 dB | -127 and -111 dB |
| Alias with full warp at 1568 Hz: Pinch, Feedback, Ripple / Steps, Sync, Bend | -45 dB | -95 or better / -58, -53, -52 dB |
| Slope of the two lowpasses | 24 and 12 dB/oct | 23.8 and 11.7 |
| Correlation of left and right, seven readers | below 0.6 | 0.51 |
| Loudness of one, three, seven readers | within 3 dB | -14.4, -15.1, -15.3 dB |
| Pressure on one of two notes, partials 8 to 19: Position / Warp / Swell | +5 dB, other note 0.3 dB | +21 / +18 / +35 dB, other note 0.00 dB |
| Soft against hard stroke, default patch | brighter, not only louder | centre of the spectrum 780 to 1042 Hz, +8.2 dB |
| Largest sample step during a pressure sweep through the whole table / when a voice is stolen, against the held sound | 2 / 1.6 times | 1.00 / 1.22 times |
| Per-note bend | 0.5 ct | 0.00 ct |
| Peak of one note / eight at full velocity | -19 to -8 / below -0.5 dBFS | -14.8 / -0.7 dBFS |
| Latency | 16 samples | 4 samples |
| Load, default patch, two chords a second | 15 % | 9.6 % of a core; worst block of 64 samples 8 % |
| Load with 56 warped readers | none set | 22 % of a core |
| Time to compute the tables | none set | 28 ms, once per host process |

## Limits

The load figures come from the test build, in which this crate is only lightly optimised. Seven readers on eight voices cost more than the 15 % budget there. Position fades between neighbouring waves, so a table with very different neighbours (Glass) sounds like a crossfade and not like a glide. There is one envelope for everything; use Movement for more. Tables cannot be loaded from files. Bend and Sync are the least clean warps on high notes, because their corners are part of their sound. Above 80 kHz the voices run at the host rate. It has been judged by measurement and pictures, not yet by ear on monitors.

## Borrowed code

None.
