# Contour

An equaliser with up to eight bands on one draggable curve. Any band can also react to level, from the input or from a sidechain. Live's EQ Eight has no dynamic bands; the well-known alternatives are paid, or limited to a few bands. Contour adds a level match that keeps "louder" from passing for "better", and a curve that stays true to 20 kHz without oversampling or latency.

## Method

**Layout for eight encoders.** The brief put a Band selector on macro 1. Knobs cannot be rebound here, so the first bank is a console: frequency and gain of Low, Low mid, High mid and High. The second bank is width and dynamic range of the same four. Bands 5 to 8 are off until their type is set or the field is double-clicked. Whichever band moves last, by hand, Push or agent, is shown in the panel on the right. There is therefore no Output on macro 7; it is in the Output group.

**Filters** (`shape.rs`). Poles by impulse invariance; the numerator is solved so that |H| is exact at DC, at the band frequency and at Nyquist. This is the idea of Vicanek's matched second-order filters (Inputs/research/04_dsp.md, 7.1), generalised to any prototype given as |H|^2, so shelves and tilt are matched too. Low cuts keep both zeros at DC instead; notches keep exact zeros. High shelves are designed as the inverse of a cut so that no pole goes near Nyquist. The coefficients are then rewritten as a trapezoidal state-variable filter, which stays stable under any modulation (same file, section 3), and glide sample by sample. `ct-dsp` has matched bells and it has a modulation-safe filter, but not both in one, hence the local code.

**On a cut, Gain raises the corner**, so no macro is dead when a band changes type. Shelf Q stops at 2; above that a shelf is a peak and a dip.

**Dynamics.** Each reacting band has its own band-pass (or low-/high-pass) on the untouched input, so bands cannot trigger each other. Power is averaged over one cycle of the band frequency; the excess over the threshold passes a 6 dB knee and a 4:1 slope, then closes in on the band's range exponentially instead of hitting it. Attack and release act on the gain in dB (time to 63 %).

**Match level** weighs the still curve with K-weighting on pink noise at 32 frequencies. Dynamic movement is not included, so the correction does not pump.

## Measured

| What | Target | Got |
|---|---|---|
| Flat at defaults | bit-exact | bit-exact, 0 samples latency |
| Bells, shelves, tilt against analogue, 20 Hz to 20 kHz, 44.1 to 192 kHz, Q 0.5 to 10, bands up to 5 kHz | 0.7 dB | 0.76 dB worst (shelf at Q 2), bells 0.56 dB |
| Same, bands at 10 and 16 kHz | 0.7 dB | missed: 1.5 dB worst, bells 1.4 dB (16 kHz, Q 0.5) |
| Cuts, down to -40 dB | none set | 1.5 dB up to 5 kHz, 2.0 dB above, both at Q 10 |
| Sound against drawn curve | 0.05 dB | under 0.001 dB |
| -6 dB range at 10 dB under / at / 24 dB over threshold | 0 / small / near -6 | 0.00 / -0.57 / -5.71 dB |
| Attack 20 ms, release 200 ms | 5 % | 20.0 and 200.7 ms |
| Splash above 8 kHz from a 200 Hz tone at -6 dBFS while jumping frequency / gain / type / solo | -50 dBFS | -103 / -69 / -60 / -62 dBFS |
| Loudness left by Match level on pink noise (up to 6.5 LU uncorrected) | 0.5 LU | 0.50 LU worst (9 dB high shelf) |
| Load at 48 kHz (test build) | 5 % | 0.3 % |

## Limits

- Minimum phase only: no linear-phase mode, no per-bin spectral dynamics (Balm does that).
- Cuts are 12 or 24 dB per octave.
- Attack and release are shared by all bands.
- Match level assumes a pink-like spectrum. On a bass or a hi-hat it is only a rough guide.
- Moving a handle by hand was tested with synthetic pointer input, not in a host.

## Borrowed code

None.
