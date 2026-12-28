# Critic's report: a musician with a Push 3

**Sources:** REBUILD.md, tools.json, the five study reports, KNOWN_FAULTS, LOADER, and the parameter tables, presets.json and NOTES.md of the old plugins.
**Counts:** made by script from tools.json, the `params!` tables and the 1,690 bank presets (built-in presets not counted). The scripts are in `(temporary folder)/critic_musician/`, a temporary folder.
**Limits:** nothing was built or heard. Where I say "unknown", only Live or a Push can answer.

## A. Problems, worst first

**1. The tool people open first has eight wrong labels.**
- Synth in Analogue mode wires Brightness = Cutoff, Character = Filter env, Onset = Attack, Length = Release, Thickness = Detune, Force = Filter drive, Size = stereo Width. In Bass, Size is Drive.
- Behind page 1 there are host controls called "Attack" and "Release". In Analogue they read "not in Analogue", because they belong to Lead and Bass. The real ones are Onset and Length.
- My script finds 9 such traps: 6 in Synth, 1 each in Strings (Release), Drive (Age) and Modulation (Pan).
- **Fix:** name Synth's page 1 in Analogue's words: Cutoff, Resonance, Filter env, Attack, Release, Detune, Drive, Width. Swap knobs 7 and 8 in Bass so Drive is Drive. Call the others "Lead attack" and "Bass release" through `slot_names`. Then have a script fail whenever an idle host name equals a control the mode does have.

**2. The rule that values "go along in real units" (4.2, step 1) damages sounds.** It moves any control with the same id:
- **Release:** FM's is a factor from 0.1 to 10 (`sextet/src/lib.rs:36`), the other modes use milliseconds. Wavetable at 480 ms clamps to ×10 in FM. Back again, "1.0" becomes 5 ms.
- **Level:** Wavetable starts at 0 dB, FM at -7, Phase -8, Chip -9, Additive -11. Every Wavetable bank level (-4 to +5 dB) lies above every Additive one (-24.5 to -7 dB).
- **Mix:** Chorus and Phaser start at 50 %, Rotary and Drawn at 100 %. A chorus turned into a trance gate gates only half. The other way round, 100 % is a vibrato, not a chorus (their own texts).
- **Glide:** Lead's 85 ms lands on Analogue chords.
- **Slide depth:** changes sign between Bowed (-0.5) and Plucked (+0.4).
- **Lost for good:** a 4 s Analogue release is cut to 1 s in Bass and comes back as 1 s. That contradicts 4.1 point 1 ("finds it as it was left") and the gate "every value of every mode back".
- Report 1 demanded "carried rows have the same unit". REBUILD dropped that, and tools.json has no field for it.
- **Fix:** carry nothing by default. Add an explicit `carry` list per tool, and start it with Reverb Mix only.

**3. A recorded lane can stop or crush the track after a mode change.**
- Stutter "Break" is Chance in Repeats (starts at 100 %) and Stop on/off in Half-time. A Chance lane above the middle brakes the tape to a standstill.
- Drive "Detail" is Focus in Saturation (neutral in the middle) and Ceiling in Clipper (-24 to 0 dB). A neutral lane becomes a -12 dB ceiling.
- Report 2 wanted a warning before the change. REBUILD has only a remark under "Not checked".
- **Fix:** never wire a switch, ceiling or threshold behind a role knob of another kind. Give Stop and Ceiling slots of their own. Restore the warning line in the window.

**4. Everything rests on value text that nobody has seen on a Push.**
- Only 121 of 360 page-1 cells in the tools with modes keep the control's own name. The other 239 are explained by the value text alone.
- Line 160 says "with fixed names we need no answer". Line 383 says the tools must be split if the text does not refresh. Both cannot hold, and "we do not wait".
- The name stands before the number: "Filter drive 6.0 dB" has 19 characters. Report 5 estimates that 11 to 14 fit in a Push column. In my estimate 105 of 318 such texts exceed 14, so the number is cut first.
- **Fix:** put the number first ("6.0 dB Drive"). Do the half-hour Live test with a tiny plugin in wave 1, and make it a gate for wave 3.

**5. The Rack was the remedy and has shrunk to a search word.**
- Reports 2 and 4 rely on one Rack per mode with that mode's **own knob names**, "before the merge ships, not after". REBUILD never mentions Rack macros. Report 1 takes them "from the first eight slots", so the FM Rack would say "Edge" and "Warp".
- 49 Racks equal the 49 modes. The 20 tools without modes get none, so "dub", "echo", "wah" and "amp" find nothing.
- The Rack names are listed nowhere in tools.json. "Whole sound" and "Spectral" would each occur twice.
- Whether macros pull the knobs back after a preset change is unknown (LOADER, test 4). A mode change has the same risk.
- **Fix:** add `racks` to tools.json: name, mode, eight controls with their own names. Include report 5's words and at least one Rack for each of the 20 tools. Make "mode changed inside a Rack" a gate.

**6. The pads do not lie like drum pads.**
- Push shows its drum layout only on a track with a Drum Rack (`m4l/devices/rudiment_m/NOTES.md:7`). Alone, Drum Kit gets the melodic layout, and in a scale the hats are missing (line 15).
- The same must hold for Hand Drums and for Sampler's slices, which lie on neighbouring keys. "Drum Rack" does not occur in REBUILD.
- **Fix:** ship a Drum Rack for Drum Kit, Drum Kit Lite, Hand Drums and Sampler, saved once by hand in Live. Move it from HYPERPLAN wave 3 into wave 4.

**7. Nobody has decided what comes after page 1.**
- tools.json has no order and no pages, yet the wave 3 script writes `ids.lock` from it.
- In file order (my assumption), Lead's pitch controls Hand, Lift, Snap and Scale land on pages 6 and 7 behind three empty pages. Half-time has live pages 1, 2 and 7.
- The plan names Synth/Bass as the worst case (33 of 53 idle). In fact Chorus and Phaser have 47 of 62 idle, Rotary 44, Half-time 41 of 55.
- **Fix:** add `pages` to tools.json. Page 2 is Mode plus the most used controls of all modes. No mode may have an empty page before its last live one.

**8. Compressor: page 1 misleads in two of three modes.**
- "Threshold" is Noise guard in Multiband. Turning it down for "more" lifts the hiss.
- Push up, the point of that mode, is set in 18 of 18 presets and left page 1. Noise guard is set in 6.
- In Leveler, Speed is set in 17 of 18 presets and is off page 1, while two knobs are idle.
- **Fix:** Multiband: Threshold = Push up, or idle. Leveler: Release = Speed.

**9. Pitch hides the one control that must be right.** The Key of a harmony is called "Detail". Its own text says "set this first", and a preset says "Set Key first". "Extra" is Voice 3, "Voices" is Voice 2, Scale is off page 1. **Fix:** name knob 3 "Key" and leave it idle elsewhere.

**10. Two or more of the same tool on a track look alike.** Four movement effects become four "Openata Modulation": 244 lane names (mode knobs left out), of which 75 work. A vocal needs two "Openata Compressor". The plan does not mention it. **Fix:** the mode Racks of point 5, and test whether a renamed device shows its name on Push.

**11. Often used controls left page 1 for rarely used ones.**

| Mode | Off page 1 now (set in presets) | On page 1 instead |
|---|---|---|
| Reverb, Smooth | Duck 29/29, Low cut 28/29 | Freeze 0/29 |
| Reverb, Freeze | Low 18/18, Drift 14/18 | two idle knobs |
| Rotary | Drive and Distance 20/20 | Tremolo 2/20, two idle |
| Bowed | Bow force 30/30 | Body 8/30 |
| Phaser | Stages 20/20 | Beat 5/20 |

- Share of set values on page 1, before and now: Smooth 71 to 54 %, Freeze 85 to 55 %, Rotary 60 to 41 %. Movement routes: Bowed 64 to 28 %, Lead 91 to 47 %.
- **Fix:** idle cells get the mode's most used missing control; a zero-use knob loses its place.

**12. "Synth Lite" is a one-voice acid bass.** Analogue synths are among your first sounds, and without a computer you get no chords. Report 5 advised to wait and asked the owner; REBUILD dropped the question. "Modulation Lite" has no chorus. **Fix:** hold the name "Synth Lite" back until it plays chords, and ask the owner again.

**13. The same name does not mean the same knobs.** Between tools and Lite versions, 37 of 128 page-1 knobs have the same name in the same place; Digital Synth and Bells & Mallets have none. A Set moved from computer to Push loses its plugins, and the plan says nothing about it. **Fix:** agree one page-1 order per pair where the control exists, and add one help page: "Before you unplug: freeze these tracks".

**14. EQ: a low cut is four pages away.** "Low type" is control 33 (page 5). 19 of 30 bank presets set it, 13 to a low cut. Page 2 holds four Dyn knobs, and Low dyn is set in 2 of 30. **Fix:** swap the four types with the four Dyn knobs.

**15. Sampler does not fit how you sample on a Push.**
- You must drop a file on a window with the mouse. Capture comes only in step 2, and the plan does not say where its sound comes from. An instrument gets no track audio by itself, and whether Live sends it a sidechain is disputed (`Inputs/research/10`, line 231).
- **Fix:** test sidechain into an instrument in the owner's hour. If it fails, strike Capture.

**16. Pressure into a filter is impossible for effects.** Effects receive no notes (DECISIONS), and that work now comes after wave 6. **Fix:** say so in Filter's text, and offer a Rack with Synth and its own pressure to Brightness.

**17. Drive got slower for players.** All modes wait 158 samples (3.3 ms). Saturation alone needs 82, Clipper 83. The plan refuses exactly this for Modulation ("a guitar must not wait for a rotary speaker"). **Fix:** give each Drive mode its own delay, or an own "Live" setting.

**18. A Set from last year may sound different.** HYPERPLAN row 4 demands a sound revision. The format in report 1 (4.6) lacks it, and REBUILD wave 1 only says "state format 2". The engines "grow up" after wave 6. **Fix:** store a revision per mode, and keep one test Set per release.

**19. Labels freeze before their modes arrive.** Clavichord is to become a mode of Electric Piano, whose permanent knobs say "Pickup distance" and "Bell". Mode would also push itself in at place 9 later. **Fix:** give every tool with a mode already planned (Electric Piano, Delay) its Mode knob now, and check the labels against that mode.

**20. The gate "held keys sound on" cannot pass in Synth.** Bass and Lead play one note. **Fix:** word it "as many as the mode can play", and show "one note" in the Mode text.

**21. Unheard modes hide behind heard ones.** The first release was to hold fifteen heard plugins. Now a heard FM ships beside modes nobody has heard. **Fix:** give the grade per mode and show "Draft" in the mode tab.

**22. The plan breaks its own rule.** "Page 1 must be alive in every mode" stands in section 2. Section 3 admits idle knobs, and I count 16 cells. **Fix:** state the exception, or fill them as in point 11.

## B. Ten situations

| # | Situation | What you do | Where it fails |
|---|---|---|---|
| 1 | Dub delay in 10 s | Type "dub", nothing. Type "delay", choose ours, open the window, search, "Dub chamber" | Points 5 and 11: Low cut and Ping-pong (27/29 each) are off page 1. From Push alone no preset is reachable unless you exported Racks before |
| 2 | Wavetable to FM, chord held | Page 2, knob 1, one step | Release ×10, wrong level (2). A new attack leaves a hole that the gate does not measure |
| 3 | Automate, then change mode | Lane on Chance, switch to Half-time | The track stops (3) |
| 4 | Vocal chain | De-Esser, Leveler, Compressor, EQ, Drive, Reverb | Twin names (10), "Attack" = Listens over (8), low cut on page 5 (14), Tame adds 2,048 samples (43 ms) while you sing |
| 5 | Drumming, no computer | Load Drum Kit Lite | Melodic pads, hats missing (6) |
| 6 | Four modulation effects | Load the tool four times, page 2 each time to set Mode | Four equal names (10) |
| 7 | Pressure into a filter | Load Filter on the track | No pressure arrives (16) |
| 8 | Set from last year | Open it | Knobs return; the sound may not (18) |
| 9 | Sample and slice a record | Record in Live, find the file, drag it with the mouse | No way from Push; pads skip slices in a scale (6, 15) |
| 10 | Guitar, 64 samples | Guitar FX adds 1.6 ms, fine on paper | No bass, middle or treble on page 1. The tuner note is planned for the window only. Openata Drive in front adds 3.3 ms (17). Nothing for guitar before wave 5 |

## C. The first eight, tool by tool

| Verdict | Tools |
|---|---|
| Usable as they are | Drum Kit, Kick, Hand Drums, String Machine, Winds & Brass, Filter, De-Esser, Transient Shaper, Resonator, Granular FX, Gate |
| One or two knobs wrong | **Limiter:** Target "does not change the sound", Match level 0/18. **Delay:** Ping-pong and Low cut missing. **Organ:** Brilliance 2/29, no drawbar on page 1. **Electric Piano:** two pickup knobs, no Tone. **Vocoder:** Chord missing (14/20). **Groovebox:** Sequencer 1/30, pattern length not on Push at all. **Utility:** "Output" is what people call Gain. **Voice Synth:** Tongue, Mouth, Throat need the picture. **Sampler:** "Converter amount" |
| Needs new wiring | EQ (14), Guitar FX (tone controls), Reverb, Modulation, Strings, Ducker (Trigger missing; Threshold set in 2/18), Stutter (3), Bells & Mallets (Position 30/30 missing, Scrape 3/30 present) |
| Needs new names | Synth, Drive (Detail = Ceiling, Extra = Hiss), Compressor, Pitch, Meter ("Reference" = target loudness, "Measure" = Capture) |
| Learn by heart or leave | Digital Synth and Texture Synth: 7 and 6 meanings per knob. "Space" is Echo in Chip, Blur in Additive, Chorus in FM |

## D. Names a beginner will misread

- **Detail** and **Extra:** 9 and 15 different things, plus "Detail 1" to "Detail 8".
- **Onset:** slide time in Bass, pre-delay in Reverb.
- **Amount** in Reverb: read as "how much reverb". It is early reflections in Smooth, a blend of two rooms in Rooms.
- **Size:** width, drive or room in Synth.
- **Shimmer** in Strings is vibrato. **Ring** there is release, against HYPERPLAN's own word list.
- **Strike** in Digital Synth is a filter envelope or a fade.
- **Break, Flip** (Stutter); **Clip share, Turn down** (Limiter, De-Esser).
- **Bell:** the opening of a horn, a chime in the piano, and a tool.
- **Strings, String Machine, Moving string, String:** four things. **Phase, Phaser, Phase (Utility):** three.
- **Modulation:** in Live people think of LFOs; they type "chorus".
- **Drawn, Whole sound, Multi, Leveler:** nobody guesses these.
- **Digital Synth:** nobody looks there for FM. The owner's own example was "FM Synth"; report 2 also says FM would be better alone. That deserves a real question, not a footnote.

## E. Not checked

- Live, Push, Max, and any sound.
- How a Push shortens text; I used report 5's estimate.
- Whether Live's macros fight a mode change.
- Kits, agent tools, camera and installer, beyond what is quoted.
- Page order after page 1 is my assumption, because the plan gives none.
- Knobs were matched between Lite and full by exact name ("Grain Size" against "Size" counts as different).
