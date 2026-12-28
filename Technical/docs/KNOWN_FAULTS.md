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
| All plugins (save and load) | A saved value can change in its last digits when loaded: 645.70898 became 645.70880. clap-validator calls the state not reproducible for 34 plugins | clap-validator, 28 December 2026: 55 failures in 2,597 checks |
| 18 plugins | A shown value does not convert back to itself, for instance "1.00 s" becomes "1000 ms" | Same run |
| Lantern, Stillness | Fail when the sample rate changes between runs. Cause not looked into | Same run |

## Instruments

The faults found while 850 presets were being written are fixed, and tests in the plugins cover them (for Hearth "Out of a whisper", Mosaic "Wind lead" and Satchel "Lean in", which were too quiet until pressed, only the presets tool shows it). This is what a second check left open on 28 December 2026: ten keys, random pressure, slide and bends of an octave on every preset. All measured unless marked "read" or "team" (reported by the people who made the fixes, not measured again).

| Plugin | Fault |
|---|---|
| Orbit | The ground tone can fall far below the second harmonic while a note is held, so a note may be heard an octave up: "Toy organ" on G flat 4 goes from 6 dB above it to 8 dB below, the default sound does the same around B 3 |
| Mist, Mosaic, Bend, Pixel, Sextet, Compass, Orbit, Thicket, Vesper | No ceiling: ten keys played as hard as possible reach +2 to +6 dBFS. "Level" above its preset value takes them past +6 |
| Partials, Vowel, Reed, Hearth, Rosin, Loom and others with a ceiling | The standard test sees only the ceiling, not how hard it is hit. It takes up to 11 dB off the largest Partials sounds and 7 dB off Vowel's hardest chords (team) |
| Load | Above the goal of 3 % mean and 8 % worst block, ten keys, blocks of 64, busy machine: Vowel "One vowel to the next" 11.4 / 15.2 %, Reed "Two-bar tide of brass" 8.5 / 13.4, Sextet "Modem in a blender" 8.2 / 8.5, Loom "Hornets in a jar" 7.6 / 13.5, Rosin "The whole section breathes" 7.0 / 11.4, Partials "Every wire at once" 6.1 / 9.1 |
| Mist "Counting radiation", Mosaic "Bell works, night shift" | Constant offset 19 and 20 dB under the sound under wild playing; the limit is 20 |
| Mist "Hold it down", Mosaic "Talking pad" | 4 and 3 dB quieter when pressed (team) |
| Bend, Bowl, Drawbar, Hearth, Loom, Nettle, Rudiment, Sextet, Vesper, Vowel | A negative Press or Slide depth does nothing when the knob it moves is already at zero, as with the default sound: Ring, Water, Rotor, Octave, Warp, Wave, Place, Clang, Cross mod, Nose. The interface does not say so |
| Nettle | Glide and envelopes run up to 8 % faster in blocks that are no multiple of its step, such as 37 samples; blocks of 32 to 1024 are the same to the bit |
| Anvil "Handbell row" | Pressing rubs the bell, and it then sings an octave above the struck note |
| Palm, Rudiment | Very soft hits nearly vanish: hats at -62 dBFS with velocity 0.15 |
| Rudiment | Closed tune also shifts the open hat (team) |
| Rudiment, Vesper, Drawbar | A square LFO or a step that throws Drive from one end to the other overshoots by 7 to 8 dB for a moment, up to +1 dBFS, and clicks (Rudiment, Vesper: highs near -38 dBFS). Smooth movement is clean |
| Tine, Reed, Zither | Pitch thrown over four octaves at once leaves a faint click (highs near -50 dBFS) |
| All but Bend, Drawbar, Nettle, Palm, Partials, Rudiment, Sextet, Thud, Vesper | "All notes off" is an ordinary release and leaves echo and room alone, although the engine promises to stop everything now: sound for another 0.8 s (Reed) to 6.4 s (Bowl) |
| Camera tilt sources | 0.5 for an upright hand but 0 with no hand, so a tilt route jumps when a hand appears |
| Movement steps | With glide 0, a note exactly on the grid sometimes still gets the previous step |
| Slowtime, reverse | After the very first start the window before is empty, so "Double-time lift" is silent for half a bar. It should play the present until there is a past |

## Shared code

| Where | Fault |
|---|---|
| ct-dsp Limiter, TruePeak | Detector too short; Ceiling has its own corrected version |
| ct-dsp TransientDetector | Does not re-arm |
| ct-dsp Hysteresis | Make-up gain jumps |
| ct-dsp Lfo::sync_to_beats | Order of divisions differs from ct-core |
| ct-dsp Osc | Its kernel folds back at 2x oversampling behind a saturator; Vesper has its own |
| ct-dsp VoiceAllocator | Works per sample and cannot say whether a key is down. Several instruments carry their own copy of a replacement (`guard.rs`, `poly.rs`, `pool.rs`, `hands.rs`): merge them |
| ct-dsp VoiceAllocator | `voice_finished` frees a voice that was just handed to a new note, if the old note dies away in the same 3 ms: the new note is silent, or never ends. Fourteen instruments did this; they now guard themselves, each with the test `a_taken_voice_keeps_its_new_note`. Reed, Tine and Zither have the guard too, but no case that failed without it. The guard belongs in the allocator and the test in `ct_test::standard` |
| ct-ui | Lists of choices are cut short; empty right half in small groups; no clickable tiles or free dragging |
| params! | Its constants silently replace constants of the same name from a glob import |
| Wrapper (VST3) | Four faults with per-note pressure, bend and visible helper parameters. Patch written and tested, not built in yet: see `Technical/patches` (measured in a test host) |
| Satchel, Rudiment | With 16 visible program-change helpers they show 80 and 64 automatable parameters. Live may hide Satchel's knobs. The patch should bring both back to their own 64 and 48 (counted) |
| Touch | The same key held on two MIDI channels: the later channel's pressure and slide win for both notes (read) |
| Max for Live devices | Light colours only: they do not follow Live's dark theme (builder/theme.py) |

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

- `presets`: "moves" shows brightness and level, but not width or pitch, and decay counts as movement. Compare with movement switched off.
- `presets`: six seconds are too short for four- and eight-bar movement, one test loop does not suit every plugin, and camera routes cannot be driven.
- `measure::spectrum` hides the first milliseconds of a sound.
- Screenshots of instruments are taken after the last note, so they look idle.
- The standard tests overwrite `Outputs/screenshots` unless CT_SCREENSHOTS is set.

## Sound, from the builders' own judgement

Nobody has listened yet. The builders expect these to be weakest: Rudiment's cymbals, Palm's slaps, Drawbar's vibrato, Tine's sameness from key to key, Zither's buzz, Vesper without a chorus, high notes on Orbit and Bend.
