# Thud

Kick drum and 808 bass designer. Live's own drum devices make kicks, but none show the pitch fall and the resulting wave on one time axis with handles on it, which is what decides whether a kick knocks or booms.

## Method

Sine oscillator with double-precision phase. Pitch falls along a normalised exponential, so Sweep is the time at which it has really arrived, and Curve bends it from straight to steep. Level holds, then falls 60 dB in Decay; a finger that damps shortens what is left and never brings back what is gone. The click is a decaying sine blended with band-passed noise. Everything passes a tanh clipper with first-order antiderivative antialiasing (Parker et al., DAFx-16), divided by tanh(drive) so that the peak stays put, then two one-pole low-passes and a 6 Hz DC blocker.

A retrigger restarts the oscillator at phase zero; the sound that was interrupted fades out over about 3 ms.

Pressure on a held pad repeats the hit on the song's grid (Roll) or moves pitch, drive or damping; finger position moves decay, click or pitch. Bend works per note and per channel.

## Measured

| What | Target | Got |
|---|---|---|
| Tuning at three keys | 2 cents | within 0.07 cents |
| Fall in 500 ms at Decay 1000 ms | 30 dB | 29.8 dB |
| Peak change over 30 dB of Drive | 1.5 dB | +1.3 dB |
| Largest step at a retrigger, relative to the steady tone | 6 times | 1.7 times |
| A quarter second after a damping finger has gone, against a note never touched | 8 dB less | 11 dB less |
| Load at 48 kHz (optimised build) | 5 % | 0.55 %, worst block 0.7 % |

## Limits

Monophonic by design. No sample layer. A roll starts with the next step of the song's grid, up to one step after the pad is pressed.

## Borrowed code

None.

## Change: Key follow is off by default

A Drum Rack pad sends C3 (key 60) unless it is changed, two octaves above the C1 that Tune is measured from. With Key follow on by default, the built-in kicks came out two octaves high there (Club kick 192 Hz instead of 48). Kicks now ignore the key; 808 bass, Drill slide and the melodic presets turn Key follow on themselves. Drill slide is also tuned to C now (it was a major third high), and pressing a held bass note adds drive or bends up instead of repeating the hit.
