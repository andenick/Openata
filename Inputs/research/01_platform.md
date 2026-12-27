# 01. Platform constraints: Live 12, Live 13, Push 2/3

Research date: 2026-12-27.

## How to read the tags

**Access limit.** `www.ableton.com`, `help.ableton.com` and `docs.cycling74.com` were blocked from this session for both curl and WebFetch. Their pages were reached only through WebSearch, which returns digests and quoted fragments, not the page. So **no ableton.com claim here is VERIFIED**, even where the digest quotes Ableton's own words. Re-check the [A] items marked "gate" from an unblocked machine before depending on them.

- **VERIFIED**: I read the primary file (GitHub source).
- **REPORTED [A]**: search digest of an ableton.com or cycling74.com page. Strong, but the page was not read.
- **REPORTED [S]**: forum, blog or third-party repository.
- **UNKNOWN**: not found. **INFERENCE**: my reasoning from tagged facts.

## 1. Summary for the architecture

1. **Live 13 is in public beta, not released.** Full release is announced for early 2027. Target Live 12.4 as the shipping host and run Live 13 beta as a second test host.
2. **No CLAP in Live.** Ship VST3 (Mac, Windows) and AUv2 (Mac). CLAP serves other DAWs only.
3. **Push 3 standalone does not run VST or AU.** The "firmware 2.5 Push Plugin SDK" story has one source and fails against Ableton's own pages (section 9). Max for Live is the only supported third-party route.
4. **Keep every plugin at 64 host parameters or fewer**, best 8 first. Above 64 the Live panel starts empty, which should leave Push empty too.
5. **Do not advertise the raw MIDI note dialect in CLAP without testing.** clap-wrapper then adds 2,096 extra VST3 parameters.
6. **MIDI effects do not fit Live's plugin model.** Build them as Max for Live devices.
7. **Live 13 adds a Push custom display for Max for Live** (960 x 160). It is the best route to a designed UI on Push, but the API is still unstable.

## 2. Live 13 status and changes

| Claim | Tag | Source |
|---|---|---|
| Public beta opened with the 10 Nov 2026 announcement; release "early 2027" | REPORTED [A] | A1, A2 |
| Beta open to owners of Live 7 to 12 Standard and Suite | REPORTED [A] | A3 |
| Newest beta seen: 13.0b32 (13.0b27 was dated 25 Nov 2026; b32 date not found) | REPORTED [A] | A4 |
| Latest Live 12 stable seen: 12.4.16; 12.4.15 dated 28 Oct 2026. A 12.4.25 beta exists | REPORTED [A] | A5, A6 |
| ARA 2 support; Melodyne essential comes with Suite | REPORTED [A] | A1 |
| ARA needs VST3 sources enabled in Plug-Ins Settings; not supported in Session View | REPORTED [A] | A4 |
| ARA known limitations listed for iZotope RX, Celemony Tonalic, IK ReSing, Acon Acoustica and others | REPORTED [A] | A4 |
| New: Step Sequencer, Drum Synth, Looplet, Clipper, Transient Shaper, Multiband and Mid-Side Racks, Capture Automation, Envelope Clips, mixer Device Slots, Softube effects | REPORTED [A] | A1, A2 |
| Looplet, Clipper, Transient Shaper and the Softube pack are Suite only | REPORTED [A] | A1 |
| Rack Macros go up to 32 | REPORTED [A] | A7 |
| A Macro mapped to one VST3 or AU parameter now shows the plugin's own value text; VST2 still shows generic values | REPORTED [A] | A4 |
| Windows: Auto-Scale Plugin Window now off by default | REPORTED [A] | A4 |
| VST2 not removed as far as found: the b32 notes still describe VST2 parameter behaviour. No explicit support statement found | REPORTED [A] plus INFERENCE | A4 |
| CLAP: no mention found in any Live 13 page. Treat as unsupported; absence is not proof | UNKNOWN | A4 |
| Whether the Extensions SDK runs in Live 13: not found | UNKNOWN | A8 |

Product overlap: Drum Synth, Clipper, Transient Shaper, Looplet and Multiband/Mid-Side Racks now ship with Live 13. Our versions need a reason to exist (free on Intro and Standard, other DAWs, better metering, agent control).

## 3. System requirements

| | Live 12 | Live 13 |
|---|---|---|
| macOS | 11 Big Sur or later | 14.8.9 Sonoma up to 27 Golden Gate (Apple silicon); up to 26 Tahoe (Intel) |
| Windows | 10 22H2, or 11 22H2+ | 11 24H2+ |
| Windows CPU | AVX2 required | AVX2 required per help page; the compare page omits it |
| Windows ARM | no statement in the table | supported through Prism emulation |

All REPORTED [A]: A9. Consequences:
- **Windows ARM:** Live is x64 under Prism, so the plugin must be x64. An ARM64-only build should not load (INFERENCE). Older forum posts of Live crashing on Snapdragon predate this [S].
- **SIMD:** AVX2 is safe for Live on native x64 Windows. Keep an SSE2 path and runtime detection, for other hosts and because Prism AVX2 behaviour was not checked.
- **macOS:** ship universal2 (arm64 + x86_64). Deployment target macOS 11 covers Live 12.

## 4. Plugin formats

| Format | Live on macOS | Live on Windows | Tag |
|---|---|---|---|
| VST3 64-bit | yes, since 10.1 | yes | REPORTED [A] A10 |
| VST2 64-bit | yes | yes | REPORTED [A] A10 |
| AUv2 | yes | n/a | REPORTED [A] A10 |
| AUv3 | yes, 11.2+ | n/a | REPORTED [A] A10 |
| CLAP | not listed | not listed | REPORTED [A] A10 lists no CLAP; a forum thread says no [S] F1 |

- Native Live 11.1+ on Apple silicon loads only arm64 VST2/VST3. Intel-only plugins need Live under Rosetta. REPORTED [A] A11.
- Rosetta route ends with macOS 26 Tahoe; Apple dropped it from macOS 27. REPORTED [A] A12.
- Keep VST2 and VST3 in separate folders. REPORTED [A] A13.
- VST2 is out of scope for us: the SDK is no longer licensed to new developers (MEMORY).

## 5. Parameters

### 5.1 The 64 rule
- Up to 64 parameters: the device panel fills automatically. More than 64: the panel starts empty and the user adds parameters in Configure mode by touching controls. REPORTED [A] A14.
- Configured parameters are per instance and saved in the Set. A saved default configuration keeps the choice of parameters, not values. REPORTED [A] A14, A15.
- `-_PluginAutoPopulateThreshold` in Options.txt: default 64, range 1 to 128; at 128 it always fills the first 128 at most. Unsupported option, global to all plugins. REPORTED [A] A16.
- Forum users say a VST3/AU parameter becomes automatable only once it is in the panel. REPORTED [S] F2.
- Forum developers say Live ignores the "not automatable" flag. REPORTED [S] F3. Do not rely on the flag to hide a parameter.

### 5.2 VST3 units and order
- No source found showing Live uses VST3 units or AU clumps for grouping. UNKNOWN. Assume a flat list and put the group in the name ("Env1 Attack").
- No Ableton statement found on order. Expected: host index order (INFERENCE). Test it.

### 5.3 What clap-wrapper really emits (VERIFIED, G1)
- CLAP parameters are added first, in `clap_plugin_params.get_info` index order. So our declaration order is the VST3 order.
- CLAP `module` becomes VST3 units, and AU clumps. The module is **not** put in the title when units are used.
- VST3 ID is `clap_id & 0x7FFFFFFF`: keep our IDs under 2^31.
- `units` text is always empty. Put the unit inside our value-to-text output, which Live 13 Macros also show.
- Stepped parameters export `stepCount = max - min`. Set `CLAP_PARAM_IS_STEPPED` and `IS_ENUM` properly.
- **Trap:** if any input note port supports `CLAP_NOTE_DIALECT_MIDI`, the wrapper adds, for each of 16 channels, 130 controller parameters plus 1 program-change parameter: **16 x 131 = 2,096**. They carry IDs from `0xB00000`, are not flagged hidden, and come after ours.
- Whether Live counts these toward 64 is UNKNOWN. JUCE does the same thing, and one JUCE thread sees odd Live behaviour at 65+ parameters (F4, [S], cause unresolved).
- CORRECTED (omission): clap-wrapper adds one more VST3 parameter, "Preset" (ID `0xC00000`), when the plugin supports preset-load and has a preset-discovery factory. It is not automatable, and hidden while the list is empty. So 64 own parameters plus presets makes 65. Until Live is tested, keep own parameters at **63 or fewer** if we ship preset-discovery, as file 06 section 11 proposes. VERIFIED (G1, `src/wrapasvst3.cpp`).
- CORRECTED (omission): if we supply `clap_plugin_as_vst3`, implement **both** function pointers, `getNumMIDIChannels` (return 1 to 16) and `supportedNoteExpressions`. The wrapper calls both without a null check. VERIFIED (G1).
- Mitigation: advertise only `CLAP_NOTE_DIALECT_CLAP`, or implement `clap_plugin_as_vst3.getNumMIDIChannels` to return 1 (131 extras). Avoid own IDs at or above `0xB00000`. Losing the MIDI dialect likely loses pitch bend and CC over VST3, so test both variants in Live.

## 6. Push parameter banks

From decompiled Live 12 remote scripts (VERIFIED as source text, G2; unofficial decompile, files compiled March 2024):
- Bank size is 8.
- A device that offers `get_bank_count() > 0` (Max for Live with `live.banks`) uses its own banks and names, including an optional "Main" bank.
- Built-in devices use hand-written bank definitions, matched by class name.
- **Everything else, which includes plugins,** takes `device.parameters[1:]` (dropping On/Off), cuts it into groups of 8 and calls them "Bank 1", "Bank 2" and so on.
- Quantized parameters move at 1/15 encoder sensitivity.

Limits: this is the Push 2 and shared framework code. Push 3 has no Python script in the dump, so applying it to Push 3 is INFERENCE.

What follows:
- A plugin cannot name its banks. Order is everything: parameters 1 to 8 are Push page 1.
- An unpopulated panel (over 64 parameters) gives Push nothing to show (INFERENCE).
- Forum workaround for plugins: wrap in a Rack and lay out Macros. REPORTED [S] F5. **We should ship `.adg` Racks** with named Macros for the main plugins.
- Push 2 cannot browse presets inside VST3 plugins. REPORTED [A] A17. Ship presets as `.adg`/`.adv` files too.
- Live 13: Push 3 jog wheel walks devices, banks and Rack chains. Custom Layouts (up to 8 per Set) map faders and XYZ pads to parameters; not on Push 2. REPORTED [A] A7.

## 7. Plugin windows and HiDPI

- Plugin UIs open in floating windows. Options: Multiple Plug-In Windows, Auto-Hide, Auto-Open. REPORTED [A] A18.
- **Live 12 on Windows:** VST3 windows are auto-scaled by default, so they can look blurry; users can turn it off per plugin. REPORTED [A] A19, [S] F6.
- **Live 13 beta on Windows:** auto-scale is off by default. HiDPI-aware plugins are sharp, others may be tiny. `-_LegacyPluginDpiMode` restores the old mode. REPORTED [A] A4.
- NIH-plug source notes that Live does not call VST3 `setContentScaleFactor`, and another note says Live tries to change scale while the editor is open. VERIFIED that the comments exist (G3); undated developer observations.
- JUCE source notes that Live calls `checkSizeConstraint` even when `canResize` is false, and gives Live special handling in `getSize` and on self-resize under Windows. VERIFIED (G4).
- clap-wrapper: `checkSizeConstraint` simply forwards to CLAP `adjust_size`, whether or not resizing is allowed; `setContentScaleFactor` forwards to `set_scale`. VERIFIED (G1).

GUI rules:
- `adjust_size` must return a valid size at all times, including for fixed-size editors.
- On Windows find the DPI ourselves (`GetDpiForWindow` on the parent). Do not wait for the host.
- Offer our own UI scale (75 to 200%) saved outside the preset.
- Test: 150% monitor, mixed-DPI monitors, Live 12 auto-scale on and off, Live 13 default.

## 8. Audio and MIDI routing

### Sidechain
- Since Live 10.1, plugins with a sidechain input get Live's own sidechain panel ("Audio From", Gain, Mix). VST2, VST3 and AU inputs also appear in track routing. REPORTED [A] A20, A21.
- The plugin's own external sidechain must be on. REPORTED [A] A18. Default our switch to "Auto/External when a signal is present", or users will see nothing happen.
- clap-wrapper marks every non-main **input** as VST3 `kAux`, and all buses `kDefaultActive`. VERIFIED (G1). So: main port first, sidechain second, stereo.
- NIH-plug notes: Live can call process with 0 channels as a parameter flush, and gives no outputs for bypassed VST3s. VERIFIED comments (G3). **Handle missing buffers without panicking.**

### Multi-out
- Limit raised to 32 output buses in a Live 12 update. REPORTED [A] A5; digests disagree on which version (12.4.16 was named once and contradicted once). The help page still says 16 stereo. A22.
- Stay at 16 stereo or fewer.

### MIDI out
- VST: works through a second track's "MIDI From". Live merges all channels to one. REPORTED [A] A23.
- VST3: CC, pitch bend and aftertouch out since 10.1.25, for SDK 3.6.12+. REPORTED [A] A21.
- AU: "do not support direct MIDI out". REPORTED [A] A24. Tell Mac users to use the VST3 for MIDI out.
- clap-wrapper turns CLAP MIDI output into VST3 note events and `kLegacyMIDICCOutEvent`. VERIFIED (G1). The path exists end to end on paper; untested in Live.

### MIDI effect plugins
- Live treats a MIDI plugin as an instrument, so it cannot sit before another instrument on the same track. REPORTED [S] F7.
- NIH-plug: Live does not support MIDI-only plugins and may refuse ones with no main output. VERIFIED comment (G3).
- clap-wrapper maps `note-effect` to AU type `aumi`. VERIFIED (G1). Whether Live loads `aumi` is UNKNOWN.
- Decision: MIDI effects are Max for Live devices. If we also ship one as VST3, declare it an instrument with a silent stereo output.

### MPE
- Per-device MPE toggle in the context menu since Live 11; on by default for plugins that report support. REPORTED [A] A25.
- An 11.0 beta note names auto-detection for VST2 and AU only. A later note says one VST3 (TAL J-8) was being loaded in MPE mode by default, so some VST3 path exists. REPORTED [A] A25. How Live detects it for VST3: UNKNOWN.
- SynthEdit says Live does not support VST3 Note Expression. REPORTED [S] F8, undated.
- clap-wrapper has no `INoteExpressionPhysicalUIMapping` or MPE-support interface in source. VERIFIED by search (G1).
- So our synths need **MPE decoding from plain per-channel MIDI** (bend, CC74, channel pressure) plus an MPE switch in our UI and a line in the manual on enabling Live's toggle. This conflicts with dropping the MIDI dialect in 5.3: synths may need the 2,096 parameters. **This is the most important Live test for instruments.**

### Multi-class VST3 bundles
- Waves' VST3 shell appears in Live as individual plugins under the vendor. REPORTED [S] F9. No Ableton statement found.
- clap-wrapper exposes several CLAP plugins from one binary as several VST3 classes (VERIFIED in the entry source, G1).
- Suggested: one bundle per plugin for release (a crash or a scan failure stays contained, users install what they want), and one all-in-one bundle for development.

## 9. Push 3 standalone

### 9.1 What can run

| Content | Runs? | Tag |
|---|---|---|
| VST2, VST3, AU | **No.** Freeze tracks first; plugin devices are not transferred | REPORTED [A] A26, A27, A28 |
| Built-in and Pack Max for Live devices | Most; some limited or broken (parts of CV Tools and Connection Kit, Inspired by Nature) | REPORTED [A] A29 |
| Third-party and self-built Max for Live | May work, "cannot guarantee"; copy through Live's browser to the Push | REPORTED [A] A27, A29 |
| `gen~` devices | Users report yes | REPORTED [S] F10 |
| Max externals | Only if compiled for Push's Linux. Ableton says to compile separately for "Mac, PC and Push 3 Linux" | VERIFIED G5 |
| Max for Live MIDI Tools (Generators, Transformations) | "Not available on Push Standalone", on a page about 2 years old | REPORTED [A] A30 |
| Extensions SDK | UNKNOWN; described only for Live Suite on Mac and Windows | A8 |
| `node.script`, `jweb`, `v8` | UNKNOWN. No device test found | - |
| OpenGL/Jitter | Release notes mention crashes from OpenGL devices (fix status not confirmed) | REPORTED [A] A31 |

Other facts:
- Push 2.4.15 pairs with Live 12.4.15. 2.4.5 updated bundled Max to 9.1.4 and allowed new modulation mappings from Push. REPORTED [A] A31. The older help page still says new mappings are impossible in standalone.
- Push 13.0b31 bundles Max 9.2.2. Samples can be loaded onto Max devices from 13.0b30. REPORTED [A] A7.
- Hardware, from one owner's inspection: Intel i3-1115G4 x86_64, about 8 GB RAM, glibc 2.35, Linux externals named `.mxl_x86_64`. Their probe device loaded and showed its dial on Push, but **the native external produced silence**; a fix was not yet confirmed. REPORTED [S] G6. That is one failed build, not a platform limit.
- CORRECTED: this section concluded that a third-party native external on Push "is not proven". Ableton's Max for Live guidelines say non-standard externals must be compiled "for Mac, PC and Push 3 Linux platforms by their developers" (VERIFIED, https://github.com/Ableton/maxdevtools). A second project reports two x86-64 ELF externals running on Push 3 hardware on 2026-10-26 (REPORTED, https://github.com/cardamien/push3-max-lab-live13, `guides/standalone.md`), and shipped devices do contain `.mxl_x86_64` files (VERIFIED, own dissection). The route is supported on paper; our own build still needs a hardware test.
- The same project refers to a hidden Live preference for scanning Linux VST3s on Push. Unsupported, needs SSH changes. Do not build on it. REPORTED [S] G6.

### 9.2 The "Push Plugin SDK" claim: refuted as far as this session can check
Claim: firmware 2.5 added third-party plugins through a "Push Plugin SDK", with Arturia, u-he and Valhalla on board.
- Only source found: one music-prod.com article, no byline or date in the digest, about 262 days old (around April 2026). S1.
- Ableton's tech specs, Technical FAQ and Projects pages all say standalone has no VST or AU. A26 to A28.
- Push versions track Live: 2.4.5 with 12.4.5, 2.4.15 with 12.4.15, then 13.0 betas. A 2.5 would pair with a Live 12.5, and no trace of either was found. The latest 12-line version is still 2.4.15, months after the article. A31, A7.
- Two targeted searches found no announcement from Ableton, Arturia, u-he or Valhalla.

Verdict: **treat as false.** Confidence is high but rests on digests, so it is not VERIFIED. Gate: read A26 and A31 directly once.

## 10. Live 13 custom display on Push for Max for Live

- Custom Device Display API arrived in Push 13.0b26. Ableton warns it may break compatibility during the beta. Looplet uses it. REPORTED [A] A7.
- `live.push` reference, REPORTED [A] C1:
  - Attribute `display` turns the custom view on. If never set, the first `jit_matrix` turns it on.
  - Frame: 2D `jit.matrix`, 4-plane char (ARGB), **960 x 160**.
  - Live pulls frames; render on the bang from the left outlet. Other outlets report view state and whether the device is on the display.
  - Needs Live 13.0+. On older versions the outlets stay silent.
  - One display per device.
- Whether it works in standalone, and on Push 2: press coverage says Push 2 and 3 [S]; standalone UNKNOWN.
- Design: draw our own 960 x 160 frame, with eight 120 px columns aligned to the encoders (arithmetic; matches Push's 8 encoders). Keep `live.banks` fully working so Live 12 users lose nothing.
- Pad takeover works from Max on a real Push 3, but only gives press, release and velocity: no aftertouch or slide. The first paint after a grab is lost unless delayed. REPORTED [S] G7.

## 11. Agent control surface

- Live 12.4.5 beta notes: Max for Live can open and close plugin editor windows through the Live Object Model. REPORTED [A] A6. Shipped version not confirmed.
- Forum users ask for an API to list and configure plugin parameters, which implies there is none: the Live API sees only panel parameters. REPORTED [S] F2. **So the agent bridge must talk to the plugin directly**, not through Live. It also makes the 64 limit matter for any Live-side agent.
- **Extensions SDK** (public beta since June 2026, Live 12.4.5 Suite): JavaScript/TypeScript on Node.js, started from the right-click menu, runs once and stops. REPORTED [A] A8. A third-party write-up of the beta says it has full Node file and network access and packages as `.ablx`; the SDK itself may not be redistributed. REPORTED [S] G8. Good for one-shot actions ("send this clip to the agent"), not for a persistent bridge. Do not vendor the SDK in our repo.

## 12. Test matrix to run on real machines

1. Synth with and without the MIDI dialect: does the Live panel auto-fill at 60 parameters? Do bend, CC74 and pressure arrive?
2. 64 versus 65 parameters: panel and Push behaviour.
3. Panel and Push order against declaration order; any use of units.
4. Windows DPI cases (section 7) in Live 12 and 13 beta.
5. VST3 sidechain panel appears; bypass and zero-channel calls do not crash.
6. VST3 MIDI out to a second track; AU `aumi` load.
7. MPE toggle default for our VST3 and AU.
8. Push 3 standalone: `gen~`, `v8`, `live.push` display, bundled samples.

None of these can run in this Linux session: Live has no Linux version.

## Sources

Ableton and Cycling '74 (search digests only, pages not read)
- A1 https://www.ableton.com/en/blog/live-13-is-coming/
- A2 https://www.ableton.com/en/live/
- A3 https://www.ableton.com/en/beta/ and https://help.ableton.com/hc/en-us/articles/115001663870-Live-Beta-FAQ
- A4 https://www.ableton.com/en/release-notes/live-13-beta/
- A5 https://www.ableton.com/en/release-notes/live-12/
- A6 https://www.ableton.com/en/release-notes/live-12-beta/
- A7 https://www.ableton.com/en/release-notes/push-13-beta/ and https://www.ableton.com/en/push/all-new-features/
- A8 https://help.ableton.com/hc/en-us/articles/27303428331420-Ableton-Extensions-FAQ and https://www.ableton.com/en/live/extensions
- A9 https://help.ableton.com/hc/en-us/articles/115001663530-Live-Minimum-System-Requirements and https://www.ableton.com/en/trial/ and https://www.ableton.com/en/live/compare-editions/
- A10 https://help.ableton.com/hc/en-us/articles/5937501570460-Supported-Plug-in-Formats
- A11 https://help.ableton.com/hc/en-us/articles/4410323149074-Plug-ins-on-Mac-in-Live-11-1-and-later
- A12 https://help.ableton.com/hc/en-us/articles/4415807634322-How-to-open-Live-using-Rosetta-on-macOS
- A13 https://help.ableton.com/hc/en-us/articles/5232428442002-Plug-ins-Tips-and-Troubleshooting
- A14 https://www.ableton.com/en/live-manual/12/using-plug-ins/
- A15 https://help.ableton.com/hc/en-us/articles/209073089-Saving-plug-in-parameter-configurations
- A16 https://help.ableton.com/hc/en-us/articles/6003224107292-Options-txt-file
- A17 https://help.ableton.com/hc/en-us/articles/209776485-Push-1-2-Browsing-plug-in-presets
- A18 https://www.ableton.com/en/live-manual/12/using-plug-ins/
- A19 https://help.ableton.com/hc/en-us/articles/209775985-High-DPI-monitor-support
- A20 https://help.ableton.com/hc/en-us/articles/209775325-Sidechaining-a-third-party-plug-in
- A21 https://www.ableton.com/en/release-notes/live-10/
- A22 https://help.ableton.com/hc/en-us/articles/209773065-Using-multi-out-plug-ins
- A23 https://help.ableton.com/hc/en-us/articles/209070189-Accessing-the-MIDI-output-of-a-VST-plug-in
- A24 https://help.ableton.com/hc/en-us/articles/209068929-Using-AU-and-VST-plug-ins-on-macOS
- A25 https://www.ableton.com/en/release-notes/live-11/ and https://www.ableton.com/en/release-notes/live-11-beta/ and https://help.ableton.com/hc/en-us/articles/360019144999-MPE-in-Live-FAQ
- A26 https://www.ableton.com/en/push/tech-specs/
- A27 https://help.ableton.com/hc/en-us/articles/8483166334748-Push-3-Technical-FAQ
- A28 https://help.ableton.com/hc/en-us/articles/8863603744412-Projects-on-Push-3-standalone
- A29 https://help.ableton.com/hc/en-us/articles/8506527153308-Push-standalone-Max-for-Live-Device-compatibility
- A30 https://www.ableton.com/en/packs/midi-tools/
- A31 https://www.ableton.com/en/release-notes/push-12/
- C1 https://docs.cycling74.com/reference/live.push

GitHub (cloned and read)
- G1 https://github.com/free-audio/clap-wrapper at c3a2531 (src/wrapasvst3.cpp, src/wrapasvst3_entry.cpp, src/detail/vst3/parameter.cpp, plugview.cpp, process.cpp, src/wrapasauv2.cpp, src/detail/auv2/build-helper/build-helper.cpp)
- G2 https://github.com/gluon/AbletonLive12_MIDIRemoteScripts at e83d519 (ableton/v2/control_surface/banking_util.py, device_parameter_bank.py, Push2/parameter_mapping_sensitivities.py)
- G3 https://github.com/robbert-vdh/nih-plug at de42101 (src/wrapper/vst3/view.rs, src/wrapper/vst3/wrapper.rs, src/wrapper/clap/wrapper.rs, src/plugin.rs, nih_plug_vizia/src/editor.rs)
- G4 https://github.com/juce-framework/JUCE at 2c30378 (modules/juce_audio_plugin_client/juce_audio_plugin_client_VST3.cpp)
- G5 https://github.com/Ableton/maxdevtools (m4l-production-guidelines/m4l-production-guidelines.md, "OS Compatibility")
- G6 https://github.com/myldy20/BRKNAM/pull/21 (docs/PUSH3-M4L.md, docs/LINUX-BUILD.md; one developer's notes)
- G7 https://github.com/alienmind/m4l-jweb (doc/MAX-FACTS.md; one developer's measurements)
- G8 https://github.com/chris-arsenault/ableton-extensions (docs/extensions-sdk.md; one developer's notes)

Forums and blogs (search digests only)
- F1 https://forum.ableton.com/viewtopic.php?t=245510
- F2 https://forum.ableton.com/viewtopic.php?t=253414
- F3 https://forum.juce.com/t/ableton-live-and-not-automatable-parameters/15594
- F4 https://forum.juce.com/t/super-specific-and-nasty-vst3-ableton-bug-progress-achieved/60565
- F5 https://forum.ableton.com/viewtopic.php?t=192175 (thread attribution uncertain: the digest did not link the quote to one URL)
- F6 https://forum.juce.com/t/blurry-vst3-in-ableton-live-11-hidpi/61587
- F7 https://forum.ableton.com/viewtopic.php?t=229629
- F8 https://www.synthedit.com/downloads/
- F9 https://forum.waves.com/t/how-to-consolidate-multiple-waveshells-version-11/1156
- F10 https://cycling74.com/forums/push3-standalone-gen
- S1 https://music-prod.com/articles/ableton-push-3-standalone-firmware-update (unreliable)
