# Plumb

Loudness, true peak, loudness range, stereo and tonal balance in one window, with every reading published for agents. Live 12 has no loudness meter, and free meters usually show one of these at a time. Two things are different here: the loudness history is drawn as a landscape with your target as the horizon, and Trim moves all readings at once, so the passage does not have to be played again to see where a gain change lands.

## Method

Audio passes through; only Trim and Listen change it. Measurements are taken before Trim, and Trim is added to the results.

- **Loudness**: ITU-R BS.1770-4 weighting and gating, momentary, short-term, integrated and range after EBU Tech 3341 and 3342, from `ct_dsp::meter`. Constants and signal definitions: `Inputs/research/04_dsp.md` section 12. A second meter runs on the mono sum; `mono_change` is the difference of the two integrated values.
- **True peak**: linear-phase interpolation to 4 times the rate (2 times from 88.2 kHz up), then a parabola through the three points around each maximum. The parabola removes the reading error a 4x grid has near 20 kHz.
- **Spectrum**: third-octave averages since the start (bars) and an 8192-point spectrum averaged over the Averaging time (line), as the mean power of both channels. `tilt` is a least-squares line through eight octave bands.
- **Correlation**: 300 ms for the live value; sums since the start for the averages, also below 150 Hz.
- A new measurement starts when Measure is switched on and, unless Fresh on play is off, when the host starts playing. With the transport stopped and three seconds of silence, readings freeze.

The research brief named Window, Reference and Freeze. Window became Time span, Freeze became Measure (which also starts over), and Reference lives in Yardstick. Peak limit took the free place because a loudness target means little without one.

## Measured

Signals are synthesised from the published definitions. The EBU files themselves were not available.

| What | Target | Got |
|---|---|---|
| Tech 3341 cases 1 to 5, integrated, 48 kHz | 0.1 LU | -22.993, -32.993, -23.014, -23.014, -22.979 |
| The same at 44.1 kHz (1, 3, 5) | 0.1 LU | -22.991, -23.011, -22.976 |
| Case 1 at 96 and 192 kHz: I, S, M | 0.1 LU | within 0.05 |
| Cases 9, 11, 12, 14 | 0.1 LU | within 0.1 |
| Cases 10 and 13, all twenty offsets | 0.1 LU | 0.007 and 0.006 worst |
| Tech 3342 cases 1 to 4 | 1 LU | 10.00, 5.00, 20.00, 15.00 |
| True peak cases 15 to 19 with 10 ms fades, 44.1 to 192 kHz | +0.2 / -0.4 dB | 0.005 dB worst |
| The same tones switched on without a fade, 48 kHz | +0.2 / -0.4 dB | +0.15, +0.09, **+0.43, +0.73**, +0.10 |
| Tones from 997 Hz to 19,997 Hz at 48 kHz | 0.1 dB | 0.001 dB |
| Isolated peak between samples, four offsets (sample peak reads up to 2.1 dB low) | +0.2 / -0.4 dB | under 0.001 dB |
| Pink noise: tilt, flatness by octave | 0.15 dB/oct, 1 dB | 0.00 dB/oct, 0.27 dB |
| Pass-through at defaults | bit-identical | bit-identical |
| Readings at block sizes 1, 17, 512, 8192 | identical | identical |
| Load at 48 kHz (test build, least disturbed run) | 5 % | **5.7 %** |

Two misses. Cases 17 and 18 read high when the tone starts without a fade: a wave cut on in mid-cycle really does overshoot once it is reconstructed. The 12-tap interpolator in the style of the standard's annex reads +0.38 and +0.69 dB on the same signals, so this is a property of the signal and not of this meter. Load is above the simple-effect budget because the peak detector uses the shared oversampler, whose unneeded downsampling half cannot be switched off, and because two loudness meters run.

## Limits

- Stereo only. Tech 3341 case 6 (5.1) and the two cases that need real programme material were not tested.
- The history and the count of overs cover the last ten minutes. All other readings cover the whole measurement.
- Adding Trim afterwards is exact except for the absolute gate at -70 LUFS, which stays where the untrimmed signal put it. Only material near -70 is affected. Automating Trim during a measurement is not reflected: the last value applies to everything.
- Nothing is saved with the session. Readings start over when a project is reopened or the host restarts the plugin.
- "Phone" is a 400 Hz to 9 kHz mono band, not a model of a particular device.
- `overs` counts 50 ms moments, not single peaks.

## Borrowed code

None.
