# Tether

Scanned synthesis: a key hits a slow elastic string, and the shape of that string, read round and round at the pitch of the key, is the sound wave. The timbre therefore moves like an object and not like a table with an envelope. Live has nothing of the kind, and pressure has a literal meaning here: it pushes the string up.

## Method

After B. Verplank, M. Mathews and R. Shaw, "Scanned Synthesis" (ICMC 2000).

- **String.** A ring of 128 masses with springs to its neighbours, bending stiffness, springs to its place (centring) and friction. Uniform rings have sines as modes, so it is moved as 64 waves, each with the exact solution of the damped oscillator, 375 times per second. There is no integration step that can become unstable. Speed of wave k: Motion x sqrt((1 - t²) + t² k² + 0.02 s² k⁴), t = Tension, s = Stiffness.
- **Hammer and finger.** A Gaussian bump, of constant RMS whatever its width. A pressing finger carries the string up with it at once; when it lets go the string swings back by itself.
- **Storm.** Every wave of the string is carried from one random place to the next, by smoothed random numbers, 3 times a second under a light finger and 14 times under a heavy one. The size grows with pressure to the power 1.6, up to an RMS of 0.8, more than the blow itself. Before, pressure only added random kicks to the speed of the waves; a slow string hardly answers those, and what was left changed the level and not the character.
- **Swell.** Press depth says how much of the note waits for the finger: all of it at 100 %, and at 80 % a note without pressure is 14 dB down, so that a keyboard without pressure still plays it.
- **Rest shape.** The string returns to this instead of to a straight line, so a held note has somewhere to go. The brief's Centring became Tension (its opposite) for the macro, and Damping became Settle, in seconds.
- **Scanner.** At each step the shape (512 points) is read along the path, transformed, cut above 20 kHz for the key, and written as a clean 1024-point cycle; the sound glides between consecutive cycles. Two scanners, detuned by Spread, feed left and right.
- **Turns.** Moving a string takes three Fourier transforms. Eight voices take turns, evenly spread over the 128 samples between two steps; a chord used to do them all in one block. The path and the finger's bump are kept until they change.
- A state-variable filter, an envelope, a plate reverb and a guard follow. The guard rides loud chords down and rounds only what gets past it, where a limiter without memory used to bend every loud wave.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning, C1 to C6, folded path | 3 cents | 0.03 cents |
| Motion 1.5 Hz | 4 % | 1.50 Hz |
| Settle 3 s | 5 % | 2.95 s |
| Alias floor, four paths fully folded, three keys up to 3.1 kHz | -60 dB | -96.6 dB |
| Push on one of two notes: its 5th harmonic, the other note | +6 dB, 0.5 dB | +10.6 dB, 0.00 dB |
| Per-note bend of a fifth | 1 cent | under 0.01 cents |
| Loudest of 36 extreme strings over 5 s, before the guard | +12 dBFS | +4.4 dBFS |
| Storm, pressure 0, 33, 67, 100 %, what lies between the harmonics, key 48 | more with every step | -31, -8, -3, -1 dB (before -31, -23, -20, -20) |
| The same, level | louder | -30, -29, -24, -20 dB |
| Swell at 80 %, no pressure to full | 10 to 20 dB | 16 dB |
| Loudest preset, four pads struck, pressed and slid | +6 dBFS | -0.1 dBFS |
| Load, 8 pressed voices, mean and worst block of 32 | | 3.7 and 4.0 % (before 7.1 and 21) |

## Limits

- The string is linear and uniform: no collisions, no uneven masses, no nonlinear springs, which some scanned instruments use for harsher motion.
- Waves faster than 157 Hz are held at that speed. This concerns only the smallest ripples at high Motion with Tension or Stiffness up.
- Fast motion shifts and splits partials by design, so tuning is exact for the reading speed but the ear may hear beating above 10 Hz.
- Shapes change at most every 2.7 ms.

## Borrowed code

None. The Fourier transforms come from the `realfft` crate (MIT), as in ct-dsp.
