# Known faults and wishes

Found by the people who built, tested and wrote presets for the plugins. "Measured" means there is a number behind it; "read" means it follows from the code and was not reproduced. Remove a line when a test covers the fix.

## Wrong results: fix first

| Plugin | Fault | Evidence |
|---|---|---|
| Slowtime | After movement brings Speed back to 100 %, the tape can stay slightly off, so it is no longer transparent. Likely cause: jumps of 2 samples or less are skipped | Measured: -26 to -6 dB residue from bar 5 of "Every other bar in half" |
| Scatter | Moving Fade or an Amount smoothly breaks repeats, because each change restarts the fade-in | Measured with Fade: level drops from -20 to -35 dBFS |
| Snap | Clip barely holds bright hits; NOTES says +0.3 dB | Measured: 3.6 to 7.7 dB over on a noise snare |
| Shear | The soft ceiling overshoots on bright noise more than NOTES says. Strict ceiling holds | Measured: 2.8 dB over (High), 6.7 dB (Live) at -18 dB |
| Squeeze, Press | Level match restarts on every parameter change, so it fights built-in movement and camera routes | Measured |
| Graft | With Freeze on from the start it holds silence, so a saved set opens silent. Itself as carrier makes stereo mono. No peak protection | Measured |
| Berth | With a whole drum bus as sidechain it hardly ducks; it works with the kick alone | Measured: 0 dB against 12 dB |
| Places | Loudness differs between places on tonal music | Measured: -21.3 to -11.2 LUFS |
| Chorale | Lead range Low stops at 45 Hz, but a bass goes down to 41 Hz; low F is sung a semitone wrong | Measured |
| Sieve | Scramble builds rumble below 100 Hz | Measured: +24 to +29 dB |
| Yardstick | A set saved with Capture on starts capturing again when opened | Read |
| Shell | A plugin asleep after silence may not wake when movement or the camera raises the sound without a note (Wand) | Read |

## Shared code

| Where | Fault |
|---|---|
| ct-dsp Limiter, TruePeak | Detector too short; Ceiling has its own corrected version |
| ct-dsp TransientDetector | Does not re-arm |
| ct-dsp Hysteresis | Make-up gain jumps |
| ct-dsp Lfo::sync_to_beats | Order of divisions differs from ct-core |
| ct-dsp Osc | Its kernel folds back at 2x oversampling behind a saturator; Vesper has its own |
| ct-dsp VoiceAllocator | Works per sample and cannot say whether a key is down. Several instruments carry their own copy of a replacement: merge them |
| ct-ui | Lists of choices are cut short; empty right half in small groups; no clickable tiles or free dragging |
| params! | Its constants silently replace constants of the same name from a glob import |

## Uneven or surprising

- No Output knob: Latch, Pump, Slowtime, Scatter, Skew, Chorale, Graft, Hush, the reverbs, Orchard, Cloudbank.
- Built-in presets that are too quiet: Tracer "Broken radio" (-39 LUFS), Sluice "Funk quack" (-34.6) and "Talking bass" (-30.9), Contour "Telephone" (-30). Too loud: Squeeze "Even bass" (+2.2 dBFS).
- Snap: Threshold does not leave ghost notes alone as its text says; "Loop to clicks" sets a knob that does nothing.
- Backline: the tone knobs do little once the amp is driven (Treble 2 to 3 dB instead of 19).
- Whirl: Balance to one side loses 5 to 12 LU.
- Keepsake: some combinations come out 4 to 7 LU louder than the input.
- Skew: Tone does nothing with Feedback 0 and Echo only off.
- Balm: cuts at most 8 to 12 dB with Depth at 24, less than its text promises.
- Orchard: with Reverse the swell peaks one step later than its text says.
- Stillness: at Mix 100 % everything outside Low and High still passes.
- Cloudbank: grains under 40 ms only buzz when there are gaps between them.

## Measuring tools

- `presets`: "moves" measures brightness only and reads 1.7 for the dry test loop. Compare with movement switched off, and add level, width and pitch.
- `presets`: six seconds are too short for four- and eight-bar movement, one test loop does not suit every plugin, and camera routes cannot be driven.
- `measure::spectrum` hides the first milliseconds of a sound.
- Screenshots of instruments are taken after the last note, so they look idle.
- The standard tests overwrite `Outputs/screenshots` unless CT_SCREENSHOTS is set.

## Sound, from the builders' own judgement

Nobody has listened yet. The builders expect these to be weakest: Rudiment's cymbals, Palm's slaps, Drawbar's vibrato, Tine's sameness from key to key, Zither's buzz, Vesper without a chorus, high notes on Orbit and Bend.
