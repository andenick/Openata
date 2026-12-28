CRITIC REPORT on Technical/docs/REBUILD.md (450 lines) and Technical/docs/tools.json

Root: .. "R:130" means Technical/docs/REBUILD.md line 130. Plugin and crate paths are below Technical/. "Wrapper" means ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap-wrapper-0.18.0/external/clap-wrapper/src/. "Report 1" to "report 5" are the studies in (temporary folder)/.
I read code and counted with my own scripts. Nothing was built, run or changed in the repository.

## A. Problems that break the design or the sound

1. **Carrying values into the next mode changes the sound, and starts with the pilot.** R:130 carries Mix, Output, Level, Attack, Release, Glide and touch depth when the control id is equal. Equal ids do not mean equal units or calibration:
   - Digital Synth `release` is a multiplier 0.1 to 10 in FM (`plugins/sextet/src/lib.rs:36`) and milliseconds in the other six modes. Wavetable's 480 ms arrives in FM as x10. FM's 1.0 arrives in Wavetable as its 5 ms minimum.
   - Digital Synth `level` starts at 0 dB (Wavetable, Vector, Multi), -7 FM, -8 Phase, -9 Chip, -11 Additive. Carrying 0 dB makes Additive 11 dB louder.
   - Level starts also differ in Texture Synth (0, -6, -8), Synth (0, -5, 0) and Bells & Mallets (0, -9).
   - Mix starts at 50 % in Chorus and Phaser, 100 % in Rotary and Drawn. Reverb Mix starts at 30, 28, 38 and 50 %.
   - Ranges clip and lose the value. Synth release goes to 12 s in Analogue and 1 s in Bass. Gate attack goes to 100 ms and 1,000 ms.
   - It contradicts R:103 ("coming back to a mode finds it as it was left") and the undo test "There and back: every value equal" in section 5.1.
   - Report 1 had a carry flag per slot and the rule "same unit". The plan dropped both.
   - Fix: no carrying in version one. Or a `carry` flag per slot in tools.json, only for equal unit and range, never for Level or Mix.

2. **The latency table (R:142-145) uses start values. Real maxima are far higher.** At 48 kHz:

   | Tool | Plan | Code |
   |---|---|---|
   | Compressor | 5, padded | Leveler look-ahead 0 to 100 ms = 4,800 (`plugins/ride/src/lib.rs:21`, `src/dsp.rs:138`); Single 5 + 480 (`plugins/squeeze/src/lib.rs:23`, `src/dsp.rs:273`) |
   | Gate | up to 2,048 | Spectral 1,024 to 8,192 (`plugins/sieve/src/lib.rs:35-37`); Whole 0 to 480 (`plugins/latch/src/lib.rs:21`) |
   | Ducker, EQ | up to 2,048 | 1,024 to 4,096 (`fft_size` in `plugins/berth/src/lib.rs`, `plugins/balm/src/lib.rs`) |
   | Pitch | up to 1,280 | about 2,134 in Harmony, range Low (`plugins/chorale/src/dsp.rs`, `wait`) |

   - The spectral sizes double above 75 kHz and quadruple above 150 kHz.
   - Padding Compressor to its longest mode would add 100 ms to every compressor.
   - FM and Phase report no latency, although their down-filter has about 2 samples by its own formula (`plugins/sextet/src/down.rs:84`; no `latency` in `sextet/src/lib.rs` or `bend/src/lib.rs`).
   - Fix: replace the table with minimum and maximum per mode, move Compressor to "each its own", and measure the instruments before padding.

3. **"Made and prepared" on the builder thread (R:132) does not prepare Rooms.** `plugins/places/src/lib.rs:182-189` computes the whole response inside the first `process` call (`while !self.builder.done()`). The plan's own estimate is 0.1 to 0.5 s, and it would land on the audio thread. This is the pilot.
   - The silent run-in cannot be relied on. `ct-plugin/src/audio.rs` runs 0 to 31 blocks, sometimes none, and skips instruments.
   - Fix: the builder runs at least one silent block with the new mode's values. It must use a private copy of the state, because `Engine::process` takes `movement_in`, `capture`, `snap` and `reset_request` out of the shared state (`ct-core/src/engine.rs:307, 382, 389, 414`) and would steal them from the playing engine.

4. **"The tail length follows the mode" (R:147) causes the gap the plan wants to avoid.** The wrapper turns a tail change into `kLatencyChanged` (wrapper `wrapasvst3.cpp:1856-1862`).
   - Drive's modes have equal latency but tails of 0.2, 0.3, 6.0 and 0.05 s (ember, reel, keepsake, shear), so R:142 "no gap" fails.
   - Fix: report the longest tail of all modes, once, and never announce a change.

5. **Sidechain does not appear in the plan at all.** `sidechain: true` stands in 11 `lib.rs` files: berth:201, contour:354, footing:75, graft:57, latch:171, pump:166, ride:154, sluice:273, squeeze:167, tracer:444, yardstick:90.
   - Merged tools have it in some modes only: Compressor 2 of 3, Gate 1 of 2, Modulation 1 of 5 (Drawn), Meter 1 of 2. Of the chains, EQ and Utility have it in one stage each.
   - The port is fixed per plugin. `ct-core/src/engine.rs:444` feeds any sidechain to the loudness mover, so a Chorus with a connected sidechain would move differently from today.
   - Kits key their sidechain by slug (`ct-kits/src/lib.rs:35-37`, `kits.json:124` and `:129`). After the merge four kit tracks hold the same tool twice, so a slug no longer names one device. Those four use no sidechain today.
   - Fix: add `sidechain` per mode in tools.json. The player passes it only if the mode declares it. Kits name the position in the chain, not the slug.

6. **Rows of slots change kind between modes, and the plan has no rule for them.** I count 203 slots that serve two or more modes. In 29 one mode has a list or switch and another a smooth knob; the plan says 22 (R:450).
   - Digital Synth 7, Texture Synth 6, Pitch 4, Meter 4, Stutter 3, Drive 2, Strings 1, Bells & Mallets 1, Modulation 1.
   - 19 more are lists in every mode, several with different lengths. The touch target lists have 4, 5 or 6 entries.
   - Step count and flags are fixed when the parameter is made (wrapper `detail/vst3/parameter.cpp`). A rescan copies only the title (wrapper `wrapasvst3.cpp:1773-1790`).
   - Report 1 had the rule: 0 to 1 unless every target has the same steps. Fix: restore it, add `kind` and `steps` per slot, and list "no menu in Live for these slots" as a loss in section 5.4.

7. **One host default serves all modes.** At least 139 of the 203 shared slots have start positions that differ by more than 2 % of the travel. Gate Threshold is 0 against 0.62, Modulation Mix 0.5 against 1.0. The wrapper never updates the default, so "reset" in the host gives a wrong value in all but one mode.
   - Report 1 says so; section 5.4 (R:202-209) does not.
   - Fix: list the loss, and let reset in our window use the mode's own default.

8. **Export and automation of Mode are unfinished.**
   - R:136 needs to know that an export is running. That is the CLAP `render` extension, which `ct-plugin/src/main_thread.rs:41-48` does not register and no team is given.
   - The plan never says whether Mode can be automated. In Reverb, Pitch, Ducker, Gate and Modulation each automated change would ask for a restart (`audio.rs`, `watch_latency`; wrapper `wrapasvst3.cpp:2133-2137`), and an export cannot be re-aligned.
   - Two rules of report 1 are missing: apply Mode before the other changes in a block, and announce titles and latency separately because of a reported Live crash.
   - Fix: add `render` to Shell's work at R:312, make Mode not automatable where latency differs, and restore the two rules.

9. **The planned new instruments do not fit as modes.** R:415 turns Burnish, Pleat and Stoke into modes of Synth. Synth uses 53 of 63 slots, Mode included, so 10 are free.
   - Burnish has 62 controls (`docs/briefs/burnish.md:37`), of which 13 share a name with a control in Synth: 49 new.
   - Stoke has 56 controls (`stoke.md:34`), 32 new. Pleat has 40 (`pleat.md:46`), 29 new.
   - Groovebox has 63 and no Mode, so it can never get one, against R:107. Modulation has 1 free slot, EQ 3, Guitar FX 7.
   - Fix: say in section 10 that Burnish, Stoke and Pleat are decided separately, and add the free-slot count per tool.

## B. Work order: the waves do not run as written

10. **tools.json cannot produce what wave 3 asks of it.** R:322 says the script reads it and writes the tables and `ids.lock`. Missing are: order of slots, page or group per slot, kind and steps, carry flag, latency rule, sidechain, whether held notes are replayed, family, tagline, guide.
    - EQ, Utility, Guitar FX and Sampler have only names in `first_eight` and no slot table. Their counts (60, 23, 56, 59) match reports 3 and 2 but cannot be derived from the file.
    - Those lists exist only in a temporary folder that a restart can clear. R:262 points to "report 3, part 3".
    - Fix: copy the five reports to `docs/evidence/rebuild/` today, not at the end of wave 0, and add the fields before wave 1 freezes the types.

11. **Wave 1 leaves files that will not compile without an owner.** 48 Rust files in `crates/` use the registry, `Shared`, `Engine::new`, `Edit`, `Sound` or `def.*`. 25 of them are in neither team's list at R:311-312.
    - ct-agent: find, render, tests/agent. ct-bridge: journal, view, tests/bridge. ct-camera: main, ui. ct-evaluate: listen, main, stage, travel, useful. ct-kits: lib, examples/kits. ct-loader: catalog, doctor, main, probe, ui, vstpreset, tests/command_line. ct-suite examples: list, presets. ct-ui: hero. `ct-bridge/src/change.rs` probably belongs here too.
    - Fix: give them to Shell, or keep the old `ct_registry::all()` and `find()` unchanged and add `tools()` beside them.

12. **The wave 2 pilot has no files and no owner, and its gate needs work planned for later.** R:316 is one sentence.
    - The gate asks for an agent session that sets every value of every mode, but modes in `oa-bridge` and `oa-agent` come in slot 4b (R:331).
    - Pilot tools need a workspace entry for `Technical/tools/*`, which waits for moving `vst3_mpe_host` (R:232), and no wave does that move.
    - Fix: add a file table to wave 2 with the registry, bridge, agent and `vst3_mpe_host` named.

13. **The wave 3 gate cannot pass.** It demands that "the workflow passes on Windows and macOS" (R:322), but the workflow, `bundle.py`, `install.py`, `auval.py` and `packaging` are changed only in 4a (R:330).
    - `.github/workflows/ci.yml:121, 124, 129, 146-150, 166-189, 269` and `release.yml:34, 37, 47` hard-code `CommonTone` file names. `ci.yml:174` sets `COMMON_TONE_TEST_INSTALL`.
    - `ci.yml:134` builds `--only keel`, which becomes a stage of Utility and no plugin.
    - Fix: move these files into wave 3.

14. **"No old name outside ..." (R:322) cannot be tested by search.** Many slugs are ordinary words. Whole-word lower-case hits in our Rust sources: 1,869, led by press 409, bend 223, skew 141, snap 120, ceiling 107. Presets and kits hold 148 capitalised hits in 44 files, mostly plain words such as Press, Hollow, Bend.
    - Some are real: the kit text at `kits.json:129` says "Berth delays by about 43 ms".
    - Fix: limit the automatic gate to `ct_<slug>`, `ct-`, `commontone`, "Common Tone" and a list of unambiguous slugs. Give the rest to a person as a printed list.

15. **The eleven sweep points are not done for 12 engines.** R:326 puts them in wave 4, but the pilot's 11 engines (Reverb 4, Digital Synth 7) and Guitar FX's amp are in no slot of 4a to 4c. The three slots cover 58 of 70. Lists cannot be extended after release, and these include the largest tool.
    - `docs/HYPERPLAN.md:294` also wants an output knob in Latch, Pump, Slowtime, Scatter, Skew, Chorale, Graft, Hush, Orchard, Cloudbank and the reverbs. None is in the tools.json counts.
    - Fix: add a pilot row to 4c, and reserve these slots in tools.json now.

16. **Guitar FX starts without anybody having listened.** R:336 lets it wait only for 4a to 4c. R:29 and `docs/HYPERPLAN.md:227` ("Wave 4 may not") forbid new tools before Gate A. The step gate at R:278 covers only Sampler.
    - Fix: write "waits for Gate A" at R:336.

17. **The disk rule fails on the plan's own number.** Measured: 20 GB free, `target` 9.2 GB, of which `target/debug` 8.2 GB; I saw no release folder. R:290 says the task plans with 10 GB. A second build folder of similar size (R:293) leaves 0.8 GB, and R:295 stops all builds below 5 GB. Wave 3 also builds all crates under new names before the old files go.
    - Fix: allow `target-b` only above 15 GB free, empty `target` before the first build of wave 3, and turn incremental builds off for `target-b`.
    - Processor: 4 cores, load average 18.4 at 04:12. "Two teams with two jobs" is right only after all present builds have stopped. Put that in the wave 0 gate.

18. **The wave 1 gate "clap-validator 0 failures" (R:314) has no work behind it.** The 55 failures come from saved values that change in their last digits, in 34 plugins (`docs/KNOWN_FAULTS.md:21`). Fix: add "exact round trip of saved values" to Core at R:311.

19. **49 mode Racks in 4c (R:332, R:334) is impossible.** The 14 tools with modes have 47. The other two are Sampler's Keys and Slices, which come in wave 5. Fix: 47 in 4c, 2 in wave 5.

## C. Smaller errors and omissions

20. **The hyphen fix at R:232 is incomplete.** Allowing hyphens in the check at `ct-suite/build.rs:8` is not enough: the next line builds the Rust path `ct_registry::{slug}::PLUGIN`, and `digital-synth` is not a valid name there. `scripts/sync_registry.py` already replaces `-` by `_`. Fix: do the same in `build.rs`.

21. **Mode at position 9 breaks the second page.** Mode plus Detail 1 to 7 fills Push page 2, so Detail 8 lands alone on page 3 in modes with eight details. R:108 and R:444 ("a page of their own") are then wrong. Fix: at most seven details.

22. **Seven shared slots have different names per mode but no `slot_names` entry.** Digital Synth `width`, `velocity`, `play`; Strings `velocity`, `width`; Drive `match`; Reverb `duck_return`. tools.json has entries only at lines 169, 1265 and 3183. The host name is therefore undefined. Fix: add seven entries.

23. **Value text after a mode change may not refresh.** `CLAP_PARAM_RESCAN_TEXT` alone does nothing in VST3 (wrapper `wrapasvst3.cpp:1758-1765` returns early). If a slot has the same position in both modes, the host sees no difference. The plan also does not say what an idle slot returns, or whether it keeps a value written by the host. Fix: always send INFO too, define idle slots, and test both in the pilot.

24. **Two statements about the first eight knobs are untrue.**
    - R:27 says page 1 "must be alive in every mode". R:97 admits idle knobs in 7 tools.
    - R:106 says right always means more or brighter. Pitch "Voices" is `direction` in Frequency shift, Pitch "Extra" is an output level in Doubler, Ducker "Focus" is `mid_side` in one mode.
    - Fix: correct the sentences, or change those targets.

25. **Preset lookup by name becomes ambiguous.** Six names occur twice within one tool (R:178 lists them). `ct-agent/src/tools.rs:232` and `ct-kits/src/lib.rs` look presets up by name. The plan names ids only for kits. Fix: the agent tool accepts the id, and returns both presets if a name fits twice.

26. **More maker and service names are left than R:213-215 lists.** In descriptions and tags I found "Rhodes" twice, "Spotify" once and "YouTube" once. Three presets of Wand and Pixel carry "Theremin" in the name; whether that word is protected I did not check. Fix: add these words to the search list.

27. **These appear in no wave:**
    - `NOTICE.md:9-10` gives licence paths that move. `sway/src/bucket.rs` (Boost licence) moves in wave 3 and, if Parts takes it into `oa-dsp`, again in wave 5. The text also says "Common Tone".
    - `Outputs/live_library`, with a folder "Common Tone".
    - `crates/ct-loader/tests/fixtures/vst3_ids.txt`: the VST3 ids of the old names, read by a test at `ct-loader/src/rack.rs:402`. It needs a finished bundle to be made again.
    - `Outputs/screenshots`: 148 old pictures. Wave 6 makes 138 new ones, but nothing removes the old.
    - `Technical/packaging/parts.json`, full of the old name, is covered only by the word "Packaging" in 4a.
    - Fix: add NOTICE, fixture and `live_library` to wave 3; pictures to wave 6.

28. **tools.json has one owner but many editors.** R:297 reserves it for the coordinator, while every wave 4 team changes lists and adds knobs through the sweep. Fix: one small table file per tool, joined by a script, or one fixed merge point per slot.

## What I counted and found consistent (so nobody repeats it)

- 70 plugin folders with 1,573 parameters. All 14 tools with modes and all 17 single tools match `host_controls`; the total of the 35 is 1,112. Window-only: 64.
- Synth 53, Digital Synth 38, Texture Synth 32, Strings 35, Bells & Mallets 33, Drive 33, Compressor 35, Ducker 21, Gate 24, Reverb 34, Modulation 62, Stutter 55, Pitch 27, Meter 13.
- All 70 slugs and all 47 Max device folders appear exactly once. No unknown control ids, no control in two places.
- 2,277 presets (1,690 + 587), 217 kit entries, 28 kits. The 35 Audio Unit codes do not collide.
- The movement fault after a restart and the three messages per knob (`ct-core/src/shared.rs:320-328`) are real.

## Not checked

- Anything in Live, in Max or on a Push. No compile, no test, no render.
- Memory: the limit of 100 kB per unused mode, the size of real engines, and build times. Only the Rooms code path was read.
- Load of merged tools, and the merges of the Max devices.
- The 169 preset conversions, and whether old and new sound are equal.
- Trademark registers and the patent question for Berth.
- `ct-agent` and `ct-evaluate` were searched, not read in full.
