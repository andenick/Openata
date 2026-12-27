# Yardstick

Compares a mix with a reference that you play into it once. It shows where the mix leaves the range the reference normally moves in, says how loudness, punch and width differ, and plays the reference back at the loudness of the mix. Live has no level-matched comparison: dragging a reference into the set and pulling its fader down by ear is what people do, and the louder one wins.

## Method

- **Capture.** While Capture is on, the main input or the sidechain is analysed and its last 20 s are kept as a loop. Recording starts with the first sample above -80 dBFS.
- **Analysis.** 8192-point Hann spectra at 48 kHz (size follows the rate) every 85 ms, summed into third octaves, both channels added. Loudness is BS.1770 K-weighting over the same frames. Every curve is level relative to loudness, so 10 dB of gain changes nothing. Pauses (below -60 LUFS or 15 dB under the average) are left out.
- **Range.** Levels are first averaged over about 1.5 s, then collected in a histogram per band. The pale band runs from the 10th to the 90th percentile, and is never drawn narrower than 3 dB. The centre line is the power average of everything captured.
- **Mix line.** Average over the Averaging time: a plain mean while there is less than that, exponential afterwards.
- **Level match.** The loop's gated loudness (-10 LU gate) against the mix average, limited to +18 dB. Only the reference is moved; the mix is never touched. The loop's seam is crossfaded over 30 ms.
- **Empty slot.** Shows a generic curve: falling 5 dB per octave from 100 Hz to 4 kHz (spectral density), steeper above, rolled off under 45 Hz, plus or minus 3.5 dB. The slope is the commonly reported average of commercial recordings, quoted from memory and **not** measured from a corpus for this plugin. Use it as orientation only.

The brief named Loop and Tilt as macros. The loop has nothing to set, and the display tilt is fixed at 2 dB per octave over third octaves, because one good value beats a knob. Capture, Level match and Averaging took their places.

## Measured

| What | Target | Got |
|---|---|---|
| 6 dB bell at 250 Hz on a 9 dB louder mix, octave reading against theory | 0.5 dB | within 0.5 |
| Bands away from the bell agree with each other | 0.4 dB | 0.1 dB |
| Same material at another level: largest deviation | 1 dB | 0.13 dB |
| Same material: width, punch | 0.3 dB | -0.15, +0.01 dB |
| Reference played back as loud as the mix, loop and sidechain | 0.5 LU | 0.10, 0.08 LU |
| Loop against the captured audio | 1e-5 | under 1e-5 |
| Loop seam, bend relative to the tone's own | 1.5 times | 1.01 times |
| Largest step while switching listen, slot, band, channel | 2 times the tone's own | 1.04 times |
| Low solo at 50 Hz and 500 Hz | -0.5 dB, -40 dB | -0.26 dB, -50 dB |
| Mix path at defaults | bit-identical | bit-identical |
| Load at 48 kHz (test build) | 5 % | 1.0 % |

## Limits

- **Captures are not saved with the session.** The framework stores parameters only, and loads no files. Numbers and curves survive an engine restart while the plugin stays loaded; the audio loop does not survive that, nor a change of sample rate.
- If a session is saved with Capture on, it starts capturing as soon as it is opened.
- Playing the loop is not aligned to song position. It is for tone and level, not for lining up sections.
- With Level match, a very quiet master can be raised above 0 dBFS when the mix is loud. Watch the output meter.
- Below 40 Hz the third octaves are only one bin wide or less at 48 kHz, so the reading there is coarse, and the summary numbers ignore it.
- Memory: up to 23 MB at 48 kHz when all three slots are filled, none before.
- The reference is never analysed in mid and side separately; width is one number for the whole range.

## Borrowed code

None.
