# Compass

A vector synthesiser: four sounds sit in the corners of a map, a note is a point on it, and a drawn path moves every note across the map on its own. Live has no instrument of this kind. The point of Compass is that directions keep their meaning in all ten sets (south mellow, north bright, west plain, east colourful), so a finger on a pad learns the map once and can use it everywhere.

## Method

Each voice plays four band-limited wavetables twice, once per side, detuned against each other by Detune. The sixteen waves are harmonic spectra written for this plugin: textbook shapes, drawbar and octave stacks, vowels with formants placed at a nominal 220 Hz, sparse "glass" and "bell" partials, scattered "strings" and "wire". Each is scaled half way between equal power and equal A-weighted loudness.

The shares of the corners are bilinear and then divided by the fourth root of their summed squares, half way between adding amplitudes (right for equal waves in phase) and adding powers (right for unrelated ones). The path is a Catmull-Rom curve through the start and four points stored relative to the start, so moving the start moves the whole gesture. Positions settle in 9 ms and shares glide per sample. With In time on, the lap follows the song position, so loops repeat exactly.

Two state-variable filters in series give a 24 dB per octave low-pass; its cutoff follows the envelope every 8 samples, key position by 40 %, and velocity. Velocity also moves the starting point north. Pressure pushes north and finger position pushes east by default: the pad is a joystick for that one note. Vibrato comes from pressure or the mod wheel. The plate reverb (Dattorro topology, from the shared library) stops running once it has rung out.

The macros differ from the brief: Corner drift became Wander in the Path group, and Release took its place, because attack-to-release is what a player changes between a chord part and a melody.

## Measured

| What | Target | Got |
|---|---|---|
| Triangle corner, 3rd harmonic | -19.08 dB | -19.08 dB, even harmonics below -120 dB |
| Loudness between nine places on the map, worst of ten sets | 6 dB | 5.7 dB (3.6 to 5.7) |
| Tuning, E1 to C7, also after a per-note bend of a fifth | 0.5 cents | 0.02 cents |
| Alias floor, saw at 1976 Hz | -80 dB | -106 dB |
| Pressure on one of two notes: change of the other | 0.05 dB | below 0.001 dB |
| Largest step during a pressure sweep, against the held sound | 1.3 times | 1.0 times |
| Largest step while stealing voices, against eight steady notes | 1.6 times | 0.97 times |
| One-beat path: difference a beat later | 0.3 dB | below 0.01 dB |
| Centre of the spectrum, soft, hard, soft but pressed (G2, defaults) | hard +15 %, pressed +25 % | 252, 386, 406 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -13.7; -1.8 dBFS |
| Load, eight voices, 48 kHz (test build); worst block of 64 | 15 % | 8.8 to 9.1 %; 11 % |

## Limits

- The largest-step test cannot see zipper noise smaller than the jumps a saw makes by itself; it only proves that no larger one appears.
- Places on the map differ by up to 5.7 dB in level. Full levelling would need the loudness of every mixture and was not done.
- Changing a corner's tuning while a note sounds jumps in pitch (the phase continues). Changing its wave crossfades over 20 ms.
- The path has four points. There is no recording of a joystick move; the built-in Movement panel can record West to east and South to north.
- Waves are harmonic: bells and wires get their character from spectrum and beating, not from true inharmonic partials.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None.
