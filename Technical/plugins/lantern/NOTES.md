# Lantern

A shimmer reverb: the tail is raised in pitch and sent round again, so light climbs away from the note. Live can only build this from a rack with a feedback loop. Lantern adds swells that hide the attack, a second interval, ducking, and a feedback path that cannot run away.

## Method

    in -> 9 ms -> swell gate -> tail 1 (32 lines) -+-----------------------------> low cut -> duck -> mix
                                                   + -> band limit -> shift -> clip -> tail 2 (16 lines) -+
                                                   ^------------------- Climb ----------------------------+

- **Two tails in a row.** Tail 1 is an ordinary reverb. Tail 2 receives only raised sound, so Amount goes from plain to all raised without touching the pitch of what stays. Climb sends tail 2 back into the shifter.
- **Tail.** Eight allpasses into a feedback delay network with a Householder matrix (Jot and Chaigne, 1991), from `ct-dsp`. The diffused input also goes straight out, which fills the gap before the shortest line returns. The output is scaled by the energy the loop stores, so Decay does not change loudness.
- **Shift.** `PhaseVocoder` with 2048 points (43 ms), one per side and interval, transient reset off. The four transform in different buffers, a quarter of a hop apart. Its delay sits inside a reverb and cannot be heard as latency. The two sides are detuned apart by Detune. A 4-pole lowpass in front, set by Damping, keeps anything out that would land above the band.
- **Bounded.** The Climb gain stops at 0.92, two intervals are mixed at equal power, the same interval twice counts once, and a soft clip at +3.5 dBFS sits in the loop.
- **Swell.** An onset shuts the send, which runs 9 ms late so the attack is caught, and opens it along an S-curve. When notes come faster than the swell it shortens to 80 % of their spacing.
- **Duck** as in Clearing, one band.
- **Hold.** Losses and input fade out over 80 ms, then the loops close.
- **Macros** as in the brief.
- **Picture.** Left, the ladder: the loudest partial you play (filled as far as Swell lets it in) and each climb after it, sized by its share. Right, the tail as rows of lights on the same pitch axis. The line is the ceiling set by Damping. Drag the first rung or the ceiling.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning of all seven intervals from 440 Hz | 2 cents | under 0.01 cent |
| Original pitch left in the raised sound | -40 dB | below -109 dB |
| Octaves 2 and 3 against octave 1 at Climb 60 % | falling | -20, -34 dB |
| Same at Climb 100 % | slower | -14, -13 dB |
| Echo density of the plain tail at 20, 30, 60 ms (1 = noise) | 0.8 at 60 ms | 0.78, 0.96, 1.03 |
| Spread of spectral bins, Motion 0 | under 8 dB (noise 5.6) | 5.97 dB |
| RT60 against Decay at 0.5, 1, 2 kHz, 44.1 to 96 kHz | 8 % | within 2.4 % |
| Reverb against a steady chord, over all settings tried | -9 to +4 dB | -2.9 to +2.4 dB |
| Everything at full, three interval settings | under 3 dBFS, dies | -3.1 dBFS, under -53 dBFS after 12 s |
| First 60 ms of a note with 800 ms swell | -18 dB | -43 dB (-7 without) |
| Notes every 250 ms through a 2 s swell | -9 dB | 0.0 dB |
| Hold, 2 s to 8 s | 1 dB | -0.3 dB |
| 12 dB duck while playing, and in the gap | -12, 0 dB | -12.0, 0.0 dB |
| Largest step when any control changes | 2.5 times steady | 1.13 times |
| Load, CPU time, dev build | 15 % | 12.5 to 14 %, 18 % with a second interval |

## Limits

- With a second interval the load is over the 15 % aimed for in the dev build.
- Climbs above the Damping ceiling stop, so at default settings A3 climbs four octaves and a high lead only one or two.
- The raised sound starts about 45 ms after the plain tail.
- Changing an interval fades the raised voice for about 0.2 s.
- The ladder follows the loudest partial, which on a chord is one of its notes.
- Judged by measurement only. Nobody has listened to it yet.

## Borrowed code

None.
