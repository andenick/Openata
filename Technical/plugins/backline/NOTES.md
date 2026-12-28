# Backline

A valve amp, a speaker cabinet and a microphone in one window, for direct guitar and bass and for dirtying anything else. Loudness is evened out over Gain, Master, amp and cabinet, so what you hear when turning a knob is the change of sound. Mix is time aligned.

## Method

- **Preamp**: one to three valve stages (first two of each voice before the tone network). Each has a lopsided `x / sqrt(1 + k x^2)` curve with a lower ceiling on top, coupling capacitor, treble loss, a bass shelf ahead of later stages, and a bias point that sinks while the grid is overdriven.
- **Tone**: third-order transfer function of the passive three-knob network (Yeh and Smith, "Discretization of the '59 Fender Bassman Tone Stack", DAFx-06), with four sets of part values, bilinear at 4x the sample rate.
- **Power amp**: tanh pair behind a presence shelf. Its supply falls with load (12 ms) and recovers (170 ms), which lowers headroom and gain.
- **Cabinet**: resonance, three broad bumps, 24 dB/octave roll-off and four short echoes per box. Mic position moves the roll-off and the break-up peak. The parameters were chosen by hand, within the published range of 12-inch guitar speakers (about 70 Hz to 5 kHz); they are not measurements of a product.
- **Room**: image-source early reflections and a 0.4 s network.
- 4x linear-phase oversampling with first-order antiderivative curves. Loudness table in `src/loud.rs`, made from decaying fifths; a test compares it with the amp as it is.
- While both inputs are the same, which is usual for a guitar, one amp and one cabinet work for both sides after 4 s. The second takes over the state of the first in the sample where the inputs part.

## Measured

At 48 kHz, input peaking at -12 dBFS.

| What | Target | Got |
|---|---|---|
| Tone network against a node-by-node solution of the circuit | 0.01 dB | 0.0000 dB |
| Loudness against the input, Gain 0 to 10 and Master 0 to 10, four amps | 4 LU | -1.9 to +1.3 LU |
| Loudness spread over the six cabinets | 4 LU | 1.5 LU |
| Distortion at Gain 5, 220 Hz, soft (-34 dBFS) / hard (-12 dBFS) | rises with touch | Clean 1 / 11 %, Crunch 4 / 34 %, Lead 13 / 36 %, Bass 3 / 25 % |
| Loudest alias, 2638 Hz at Gain 8, no cabinet | -60 dB | -106 / -76 / -70 / -108 dB |
| 10 kHz against 1 kHz through the four big boxes | -18 dB | -20 to -29 dB |
| Mic from centre to edge at 4 kHz | -5 dB | -7 to -12 dB |
| Gate on amp noise; loss on notes | 40 dB; 0.5 dB | 78 dB; 0.0 dB |
| Swell of a quiet note after a loud one, Sag 0 to 100 % | 1.5 dB more | 2.2 dB more |
| Mix 0 against the input | 1e-6 | exact, latency 79 samples |
| Processor time (test build) | 15 % | 10 to 15 % |

## Limits

- An original model, not a copy of a named amp, and not checked against a recording of one.
- It cannot load captured (neural) amp models or impulse responses. Set Cabinet to None and use an impulse response loader after it.
- Stages are solved one after another, without the load each puts on the last.
- Changing the amp mutes for 12 ms on each side.

## Borrowed code

None.
