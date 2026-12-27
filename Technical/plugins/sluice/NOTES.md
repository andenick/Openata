# Sluice

Two filters share one cutoff and one resonance, and Morph moves from one to the other. An envelope and an LFO can move cutoff and morph together, so a sound can circle between two shapes and not just open and close. The picture is the response the filter really has at this moment, with a puck to hold and a dot for where the modulation has taken it.

## Method

Input, drive (tanh with first-order antiderivative antialiasing), filters A and B side by side, linear crossfade, output, mix. Drive and filters run at twice the sample rate behind a linear-phase resampler; the dry path is delayed by the same 71 samples, so Mix has no comb effect of its own.

- **Low, band and high-pass** are taps of the shared four-pole ladder (`ct_dsp::filter::Ladder`: D'Angelo and Välimäki 2014, Zavalishin ch. 6), whose saturation catches the resonance. **Notch** is a state-variable filter, **Comb** a tuned feedback comb with constant power, **Vowel** a formant bank whose cutoff walks from "ee" to "er".
- **Polarity.** At its cutoff a 24 dB filter inverts the signal and a band-pass does not, so a plain crossfade makes a hole exactly where both ring. The band-pass is inverted when paired with a 24 dB filter. Low-pass 12 into high-pass 12 is left alone, because the notch in the middle is the classic sound.
- **Drive** is levelled by formula, not by measuring: gain sqrt(1/g^2 + s^2) with s at -18 dBFS RMS. It cannot pump.
- **Envelope** works in dB over a 30 dB window under "Full at", so equal steps in loudness are equal steps in pitch.
- **LFO** phase is the song position, and the random shapes are a hash of the cycle number, so a loop renders the same each time. (`ct_dsp::osc::Lfo` draws from a running generator and cannot do this.) With sync on, the rate knob stays alive and snaps to the nearest note length, shown in the picture.

Macros follow the brief, with "Env" as a bipolar amount. Output is in its own group because all eight macros are used.

## Measured

| What | Target | Got |
|---|---|---|
| Mix 0 % against the input delayed by the reported 71 samples | null | exact |
| Heard against drawn response, all types, 150 Hz to 6 kHz | 0.3 dB | 0.17 dB worst |
| Self-oscillation at 110, 440, 1760 Hz | 5 cents | 0.3 cents |
| Envelope +60 % at -50 / -27 / -6 dBFS, Full at -12 dB | 0 / 1.5 / 3 octaves | 0.00 / 1.45 / 3.00 |
| Level of pink noise at -18 dBFS RMS over 36 dB of Drive | 1 dB | 1.1 dB (at 24 dB) |
| Alias, 5 kHz at -6 dBFS | -80 dB at default, -60 dB driven | -170 dB (measurement floor), -60 dB at 24 dB of Drive |
| Splash above 6 kHz from a 100 Hz tone at -9 dBFS while jumping cutoff / morph / type | -48 dBFS | -107 / -80 / -63 dBFS |
| Level at the cutoff over a morph from low-pass to band-pass, five steps | never falls | 3.9 to 9.1 dB, rising |
| Processor time, 48 kHz (test build) | 15 % | 5.8 % with one filter sounding, 8.7 % with both |

The battery prints wall time, which is higher when other builds share the machine; the last row counts this thread only.

## Limits

- Above about 24 dB of Drive on bright, sustained high notes the alias floor rises past -60 dB. 4x would fix it and double the load.
- Drive leveling assumes ordinary levels. Material far above -18 dBFS RMS gets quieter as it is driven, as saturation does.
- The envelope does not hear MIDI notes.
- The response is drawn for small signals; loud, resonant input flattens the peak a little.

## Borrowed code

None.
