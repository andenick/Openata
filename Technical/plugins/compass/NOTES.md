# Compass

A vector synthesiser: four sounds sit in the corners of a map, a note is a point on it, and a drawn path moves every note across the map on its own. Live has no instrument of this kind. The point of Compass is that directions keep their meaning in all ten sets (south mellow, north bright, west plain, east colourful), so a finger on a pad learns the map once and can use it everywhere.

## Method

Each voice plays four band-limited wavetables. All four start together and stay together, so a mixture holds still while a note is held. Detune lays a copy around that sound: the same four waves, each detuned by a slightly different share of the knob, only in the sides and never louder than nine tenths of the middle, however far the knob goes. The left gets it added, the right taken away. A one-pole allpass sends three tenths of the copy to the middle as well, so that Detune also beats in mono. The sides have no bass: a 12 dB per octave high-pass at 170 Hz keeps it in the middle. At zero the instrument is exactly mono, but for Space. The sixteen waves are harmonic spectra written for this plugin: textbook shapes, drawbar and octave stacks, vowels with formants placed at a nominal 220 Hz, sparse "glass" and "bell" partials, scattered "strings" and "wire". Each is scaled half way between equal power and equal A-weighted loudness.

The shares of the corners are bilinear and then scaled so that every place on the map is as loud as the corners around it. Waves that start together add harmonic by harmonic, as amplitudes where they agree in phase; how much that gives is known from their spectra. It is summed once for every pair of corners, as power and as A-weighted power, whenever a corner changes, and the level aims half way between both. The lift is limited to 6 dB where waves cancel. The path is a Catmull-Rom curve through the start and four points stored relative to the start, so moving the start moves the whole gesture. Positions settle in 9 ms and shares glide per sample. With In time on, the lap follows the song position, so loops repeat exactly; Press to Path speed then doubles or halves the pace in steps, up to three times at full depth, so that it stays on the beat.

Two state-variable filters in series, computed for middle and sides at once, give a 24 dB per octave low-pass; its cutoff follows the envelope every 8 samples, key position by 40 %, and velocity. Velocity also moves the starting point north. Pressure pushes north and finger position pushes east by default: the pad is a joystick for that one note. Vibrato comes from pressure or the mod wheel. The plate reverb (Dattorro topology, from the shared library) stops running once it has rung out or Space is closed. Tune moves all notes, also held ones, by up to two octaves, on top of the corners' own tuning.

The macros differ from the brief: Corner drift became Wander in the Path group, and Release took its place, because attack-to-release is what a player changes between a chord part and a melody.

## Measured

| What | Target | Got |
|---|---|---|
| Triangle corner, 3rd harmonic | -19.08 dB | -19.08 dB, even harmonics below -120 dB |
| Loudness between nine places on the map, worst of ten sets | 5 dB | 4.2 dB (2.0 to 4.2) |
| Movement of the level while a mixed note is held, worst of ten sets | 3 dB | 2.2 dB (it was 8 dB with unrelated phases) |
| Share of the sides at Detune 0, 5, 12, 50 cents | 0 %, then rising, below 48 % | 0, 12, 18, 27 % |
| The same below 110 Hz | below 12 % | 0, 5, 8, 12 % |
| Left against right, any Detune | 1 dB | 0.8 dB |
| Press to Path speed with In time | twice the pace, on the beat | half a beat later the same place, within 0.01 dB |
| Tune by a movement on a held note, an octave | 0.5 ct, no step | 0.01 ct; largest step 1.00 times the sound's own |
| Swell preset without and with full pressure | above -42 dB RMS; 12 to 20 dB louder | -31.3, -17.1 dB |
| Tuning, E1 to C7, also after a per-note bend of a fifth | 0.5 cents | 0.02 cents |
| Alias floor, saw at 1976 Hz | -80 dB | -114 dB |
| Pressure on one of two notes: change of the other | 0.05 dB | below 0.001 dB |
| Largest step during a pressure sweep, against the held sound | 1.3 times | 1.0 times |
| Largest step while stealing voices, against eight steady notes | 1.6 times | 0.97 times |
| One-beat path: difference a beat later | 0.3 dB | below 0.01 dB |
| Centre of the spectrum, soft, hard, soft but pressed (G2, defaults) | hard +15 %, pressed +25 % | 265, 410, 411 Hz |
| One note at velocity 0.8; four hard, pressed notes | -18 to -9 dBFS; below 0 | -14.7; -2.6 dBFS |
| Load at 48 kHz with all eight voices, average of all presets, release build | 3 % of a core; worst block of 64 samples 8 % | 2.8 %; 5.0 % (heaviest preset, Hand on the map: 3.3 %; 6.0 %); 0.2 % in silence |

## Limits

- The largest-step test cannot see zipper noise smaller than the jumps a saw makes by itself; it only proves that no larger one appears.
- Places on the map differ by up to 4.2 dB in level, because the levels aim half way between power and loudness.
- With a corner in another interval than octaves (Fifths, Metal, Broadcast) nothing stays in phase, and such mixtures still beat, by about 2 dB.
- Detune no longer makes two unrelated sides: at most a quarter of the sound is in the sides. For more, use a chorus behind it.
- Changing a corner's tuning while a note sounds jumps in pitch (the phase continues). Changing its wave crossfades over 20 ms.
- The path has four points. There is no recording of a joystick move; the built-in Movement panel can record West to east and South to north.
- Waves are harmonic: bells and wires get their character from spectrum and beating, not from true inharmonic partials.
- No listening test by people yet. Not tried in a host or on Push hardware in this session.

## Borrowed code

None.
