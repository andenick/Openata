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

Found while 850 instrument presets were being written. All measured unless marked "read".

| Plugin | Fault |
|---|---|
| Partials | Finger brightness was added after levelling: a pressed four-note chord reached +30 dBFS with default settings and full Press depth. Levelling per voice is in; test and presets still have to follow |
| Vowel | No output protection. One pressed note reached +14 dBFS in drafts; built-in "Soprano line" +5.4, "Talking lead" +3.8 |
| Weather | Nine presets pass +6 dBFS when four pads are struck and pressed hard: "Vinyl by the fire" +14.4, "Dry leaves underfoot" +10.5, the others +6.6 to +9.7 |
| Orbit | Jumps of place or size on flat ground raise the gain up to 250 times for one chunk: +33 dBFS in chords, +18 for one note |
| Reed | Low Breath with Press to Blow jumps in chords (+7.6 dBFS). Air at 100 % adds only 0.4 to 2.7 % noise, less than its text says. Mute makes it 4 to 8 dB louder |
| Rosin | No output protection: four heavy players and four notes +12.5 dBFS. Position hardly changes the tone (872 to 825 Hz). Rosin knob does nothing to 60 %, then jumps |
| Loom | Bend, Sync and Steps put a constant offset on the output (Bend at 80 %: 2 dB under the sound); Slide goes there by default |
| Mist | Grains stick at both ends of the recording and give a constant offset. Read: `spawn()` moves the start after it was limited |
| Hollow | Cross gives a constant offset stronger than the sound, and loses 6 dB |
| Hearth | Registers add up without levelling (-29 to -6 LUFS at the same Level) |
| Sextet | Harmonics makes voices with low ratios darker, although the text promises glassy |
| Bend | Ring loses 7 to 8 dB as it opens |
| Compass | Any Detune above 0 makes left and right almost unrelated, also in the bass; mixed corners swell and dip by 8 dB |
| Anvil | The bow does not hold a note with String above 60 % and turns to hiss; Press goes there by default |
| Mosaic | Mouth: Structure runs from closed to open and back, so full pressure ends where it began. Loudness differs between engines |
| Thicket | Bite costs 4 to 8 dB |
| Pixel | Bits at 1 is 7 dB louder; moving Shape through the stored waves loses 5 dB |
| Bowl | Mallet does almost nothing to a rubbed rim; rubbed materials sound alike |
| Tether | Press to Storm is weak (0.4 dB) |
| Zither | Pick at 100 % gives a click 14 dB above the note. Slide to Place acts only when picked, which its text does not say |
| Tine | In Swell the unpressed strike is fixed at 3 %, so it hardly sounds on a keyboard without pressure |
| Vesper, Compass, Wand | No tune or transpose control, so movement and camera cannot bend a held note |
| Vesper | Slide to Pulse width does nothing, without a hint, when no wave has a pulse |
| Swell essentials | "Rises under the hand", "Out of a whisper", "Wind lead", "Lean in", "Played by pressure": -43 to -56 LUFS until pressed, so they seem broken on a keyboard without pressure. A depth of 0.8 keeps the effect |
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
| ct-dsp VoiceAllocator | Works per sample and cannot say whether a key is down. Several instruments carry their own copy of a replacement: merge them |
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
