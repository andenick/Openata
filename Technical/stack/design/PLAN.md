# Openata FX Stack — pedalboard build plan

**Original design for the shared edition** · Baseline [d2128ad](https://github.com/andenick/Openata/tree/d2128adb0273582cf3b262a925c71885e2cb5a7b) · [Open the silent study](pedalboard.html)

> **Implementation update** · The [native editor](../README.md), [seven Live Racks](../../../Outputs/Openata%20FX%20Stack/README.md), [Max effect](../../m4l/extras/fx_stack/README.md) and [experimental screen](../../../Outputs/Openata%20FX%20Stack/Push%20Display%20Lab/README.md) are built. Pad play extends the original six sounds. The [first Live session](../../../Outputs/Openata%20FX%20Stack/LIVE_SESSION.md) is the next verification step. The design below records the original scope and the proposed hardware checks.

**Start with the existing six-slot FX Stack.** Make every inserted effect a complete, recognizable piece of hardware. Keep all six editable in one window. Follow the signal from top to bottom on desktop, left to right in Live, and by permanent letter under your hands on Push.

The [current plug-in](../README.md) already has the audio engine and saves the order. This proposal adds a new editor, desktop Rack integrations and a separate Max audio effect for hardware portability. The study is a working model of the controls. It runs offline and never opens an audio device, DAW or project.

## 1. The first minute

1. Load **Studio path**. Read Drive, Compressor, Chorus, Echo, Room and Width immediately. The three knobs on every panel are the two effect controls and Wet. The switch and explicit ON/OFF label are always on the right.
2. Choose **Two clocks**. C and D both become Echo. Drag the grip beside D above C. The repeat diagrams and the C and D labels travel with each pedal. Use the arrows for an exact one-place move. Undo once to restore the original path.
3. Choose **Push**, turn Wet C, then choose **Live**. Find the new value on C even when the two echoes have changed places. Select **Rack** again. Click a name to replace that effect.
4. Compare setting Wet to zero with turning a pedal off. In the engine, zero Wet keeps processing the tail. Bypass or replacement clears that letter's stored sound. The silent study demonstrates the controls only.

In the study the three tabs simulate alternative surfaces. In a real session each host opens its own surface. The same saved project state drives the native editor and Live's VST3 controls. The proposed Max processor is a separate instance. It has its own state and requires explicit preset transfer.

## 2. The nine faces

Each panel has a cast edge, four flush fasteners, printed scales, an illuminated switch and a short diagram. Color identifies the effect family. A fixed letter, full name, silhouette and diagram carry the same information without color. The diagrams respond to the controls. Reserve separate peak segments for measured signals.

| Face | Controls before Wet | Visual response |
|---|---|---|
| Drive · orange enamel | Drive, Tone | Clipped wave with a second contour for tone. Black ridged knobs and slanted lettering. |
| Low pass · olive | Cutoff, Resonance | Move the bend and peak of a printed response curve. Mark the cutoff frequency in Hz. |
| Chorus · blue anodized | Rate, Depth | Offset traces spread apart as depth rises. Silver knobs with dark indices. |
| Echo · green chassis | Time, Feedback | A luminous display illustrates repeat spacing and decay. Indicate the four-second cap when active. |
| Room · ivory | Decay, Damping | Nested architectural arches change depth and density. Brass trim and dark knobs. |
| Pulse · yellow | Period, Depth | A cycle diagram shows the chosen note or bar and the amplitude floor. |
| Width · violet | Width, Balance | A stereo figure widens and shifts around its centerline. Mark mono, unity and double width. |
| Compressor · graphite | Threshold, Ratio | A warm backlit transfer curve shows the knee and slope. Label it IN / OUT. |
| Crush · red | Bits, Hold | A stepped trace shows quantization and sample holding. Display bits and samples. |

The diagrams are illustrative. Gain reduction, input level and an oscilloscope would need real measurements. The existing DSP already publishes each slot's peak. Retain that meter in production, with a clip indication distinct from the green enabled lamp. Preserve the current soft knee and warn that output can exceed full scale.

### Interaction rules

- Drag vertically, use the wheel or keyboard, hold Shift for precision, and double-click to reset. Give each knob an accessible letter, effect, label, unit and current value. A disabled effect stays editable.
- A drag previews its target. Commit exactly one change on drop. Escape, lost focus, a cancelled touch or a host order update during the drag cancels the move. Keep adjacent arrows and keyboard equivalents. Maintain focus by letter.
- Make the effect title the replacement menu. Show a warning if changing the meaning of a control with active modulation. Where host automation status is unavailable, show a fixed reminder in the menu. Existing automation follows the letter and control number. Replacing Drive with Echo reuses the normalized positions.
- Retain presets, A/B, Undo, Redo, Movement, access settings, help and clock in the native shell. The study omits production-only commands. Keep the current compact table as **Classic**. Store appearance preferences per user outside the preset and the DAW undo history.
- Offer a flat high-contrast finish, visible focus, reduced motion and explicit text. Provide at least 28-point desktop hits with a 40-point touch option. Target 4.5 to 1 for small text and 3 to 1 for control boundaries. Test contrast on the brightest and darkest parts of the texture.

## 3. One control contract

[Download the 33-control map](controls.csv). The ID, name, range, default, flags and current remote page columns come from the built Linux CLAP. The last three columns propose the Live and Push layout. Page and encoder numbers start at 1. Continuous values in CLAP use 0–1, so Output at 0 dB reads approximately 0.857143. The two effect controls report percentages to the host. Show their physical units on the panel without changing those host parameters.

Treat [the Rust definitions](../src/lib.rs) as authoritative. Generate a versioned catalogue of IDs, ranges, choices, labels, display conversions, factory presets and artwork keys from that code. Use it for the native UI, Rack writer, Max generator, control references and fixtures. Bind each surface to the letter. Translate a row to a letter only when drawing or accepting a gesture.

| Stable target | Native ID | Behavior |
|---|---|---|
| Wet A through F | 1000, 1010, 1020, 1030, 1040, 1050 | 0–100%. Each panel and its performance macro share one parameter. |
| Stack mix, Output | 1060, 1070 | 0–100% and −36 to +6 dB. |
| Order | 1080 | One stored, nonautomatable integer from 0 through 719. ABCDEF is 0. BACDEF is 120. |
| Effect, On, Control 1, Control 2 | 1090 + 40 × slot + 10 × field | Slot and field count from zero. The last ID is 1320. Preserve the nine effect choices in their existing order. |

For example, D Wet is 1030 and D Control 1 is 1230 in every position. In **Two clocks** moving D above C changes ABCDEF to ABDCEF, order code 6. The two echo histories remain distinct. Exercise all 720 permutations before accepting a new serializer.

Keep CLAP ID `org.openata.fx-stack`, VST3 class `A17137A76D615F7BA59E02A01FE90DC1`, all 33 parameters, preset names and normalized values. Keep the original effect enumeration immutable. Adding choices can shift old normalized automation. Use a new, explicitly versioned device for incompatible expansions.

**Timing.** Echo and Pulse follow host tempo and meter by default. Keep local BPM and signature per instance. Sixteenth through half-note divisions use beat lengths. A bar in 7/8 lasts 3.5 quarter notes. At 120 BPM a bar should read 1.75 seconds. Clamp Echo to four seconds and preserve its 15 ms tap transition. Sample rate and maximum block size come from the host. Show the last actual block separately and never set the interface from the effect.

## 4. Native editor and other DAWs

**First working slice.** Implement Drive plus two Echo panels against the running Rust processor. Edit both delays, move them across each other while feedback is audible, switch Classic ↔ Rack and recall the project. This proves the riskiest interaction before drawing every face.

1. Split [the current view](../src/view.rs) into Classic, common gestures, panel layout and effect artwork. Add an opt-in layout in `Technical/crates/ct-ui/src/editor.rs`. The current 768 × 438 window leaves about 732 × 208 for the custom controls. Give Stack a dedicated vertical area. Leave the other 54 layouts alone.
2. Target a roomy 1060 × 884 view and a dense 768 × 700 view. At dense size budget 46 points for the header, 6 × 94 for rows, 20 for spacing and 70 for global controls. Show Wet once per panel. Keep all eight macros addressable in the host. Use the bottom strip for routing, global mix, trim and clock. Keep the six panels in the window at normal desktop height. On smaller screens use a scrollable center with fixed header and master strip.
3. Negotiate size before embedding. Keep both views at the accepted size. Handle a refused resize in `ct-plugin/src/window.rs` by reverting to the previous bounds. Verify display scaling, host zoom, reopen and dragging between monitors.
4. Route edits through `ct_ui::controls::drive`, `toggle_input`, `Shared::checkpoint` and `edit_plain`. Preserve host begin/end gestures. Use stable widget IDs based on letter and field. Put Movement in a drawer or separate mode and return to the previous pedal with focus. Never write a second shadow parameter for a duplicate knob.
5. Create static texture tiles and screw/knob geometry once per theme and scale. Draw dynamic indices, text and diagrams separately. Use the headless renderer's supported drawing primitives. Keep drawing, texture creation, file access and host messages off the audio thread. No new timers in hidden editors. Use existing peak data and repaint pacing.
6. Ship through the existing separate CLAP and VST3 packages. Live gets VST3. Test CLAP and VST3 in a second host such as REAPER or Bitwig. Verify keyboard focus, wheel interaction, automation recording, project recall and offline bounce. Check AU as a separate future packaging effort. The current insert has no direct MIDI input. Map hardware through the host.

**Remote pages.** `ct-plugin/src/main_thread.rs` currently divides the parameters into groups of eight. The second page starts with Order and splits pedal controls. Keep the current pages intact for the first release. Prototype named letter pages as an opt-in mapping, with stable page IDs. Update the specific Stack cases in `Technical/native/clap_check.cpp` before changing page layout. Preserve every existing test for the suite.

## 5. Ableton Live on a computer

Offer two complementary entry points.

| Route | What the player sees | Dependency |
|---|---|---|
| FX Stack VST3 in an Audio Effect Rack | Eight familiar Live macros. Opening the plug-in shows the full vertical metal rack. | Installed FX Stack VST3 on the computer |
| FX Stack Max audio effect | Six miniature pedal faces inside Live's device strip. On supported Push hardware, use the banks below. | A separately built, frozen Max device with its own DSP |

### Desktop Racks

- Export the six Rust presets through the actual library and saved-state path. The existing suite exporter expects a JSON bank. Stack declares presets in Rust and has an empty bank string. Build a separate exporter using `PLUGIN.def.library()`, `Shared::apply_sound` and the device's save path. Include parameter IDs and exact normalized positions. Omit project-local timing overrides from factory Racks.
- Use `Technical/tools/openata_racks/generate.py` with a separate catalogue and destination such as `Outputs/Openata FX Stack/Racks`. Produce six Audio Effect Racks with one Stack VST3 instance each. Keep the 125 existing Racks and kit exports unchanged. Refuse name collisions and never overwrite edited Racks.
- Macro order is Wet A, B, C, D, E, F, Stack mix, Output. Match every default to the embedded state to avoid a jump on first touch. Leave Order unmapped. The writer and inspector infer instruments from 16 macros. Pass Rack kind explicitly before considering extra pages.
- Run `verify_host.py --folder` against the separate Stack bundle. Inspect class ID, routing, normalized macro positions and state. Open each in Live, record a wet sweep, reorder, save, quit, restore and compare a bounce. A missing plug-in must be clearly identifiable.

### Pressure and slide

Use [Effect Pads](../../m4l/extras/effect_pads/README.md) on its own MIDI track, with monitoring enabled and MIDI output disconnected. Test Pressure on an enabled slot's Wet near 10%. Try Slide on Chorus depth with limited range. Start from an enabled low-Wet variation. All slots in Blank canvas start off.

Mappings are session-only. Use enabled continuous targets without existing automation. Keep output, feedback, effect choice, bypass and order out of the starter mappings. Verify two fingers, independent release, latch, stop, return and Unmap. A remotely held target must be released before the player automates it. Provide instructions for Rack macros and for Max controls separately.

## 6. Max for Live and standalone audio

Build a separate `Technical/m4l/extras/fx_stack` audio effect. Follow the existing extras packaging pattern and freeze its assets. Keep the 45 consolidated devices and 48 originals available for older Sets. A desktop plug-in dependency would prevent this version from serving as the standalone route.

### Device View

Use six horizontal modules in a 169-pixel strip. For each letter, allocate a colored panel, a small drawing, a real `live.menu`, three `live.dial` controls, a `live.text` switch and move actions. Reserve a narrow end panel for global mix, output and Timing in the actual device. The browser study keeps these in its shared footer.

The standard `v8ui` hero ignores clicks. Use it for illustrations alongside host controls. Keep live controls out of the illustration's rectangle and use background panels for paint. Preserve the builder's overlap checks. When order changes, move the actual groups' presentation rectangles by letter on the low-priority thread. Test host support for that move. If it fails, keep controls in fixed letter positions and update a separate signal-order diagram. Never repoint an automated control at another slot.

### State and processing

1. Extend `Technical/m4l/builder/device.py` narrowly for a stored-only order float. Its Int path allows 256 steps, while order needs 720 positions. Use plain 0–719, round once, clamp and decode atomically. Verify `parameter_invisible=1` storage and recall in the targeted Max version. Visibility 2 already means unsaved UI state in this builder. Exempt only this verified stored field from the bank check in `check/validate.py`. If storage is unreliable, use a versioned saved state dictionary and run all 720 round trips before proceeding.
2. Prototype one stereo `gen~` with two echoes, then six ordered stages. Use [Spiral's transition](../../m4l/devices/spiral_m/dsp.genexpr) as a starting pattern. Decode only on changes. Keep filter states, phases, held values, ring buffers and valid-sample counts indexed by letter. Use preallocated `Data` with explicit reads and writes. Measure the memory for six four-second stereo delays at the maximum supported rate before declaring standalone support.
3. Move through dry over approximately 5 ms each way on topology changes. Reorder preserves histories, bypass or replacement clears just the affected slot, and Wet zero preserves tails. Avoid repatching signal cords in playback or computing 54 parallel branches. Test repeated identical effects, back-to-back edits and restore while audio runs.
4. Use the existing `builder/host.py` transport path. Test host-follow on start, seek, loop, tempo automation, meter change, stop and resume. The current local Max path assumes 4/4. Provide local numerator and denominator for this device and test a 7/8 bar. Keep scripted UI work independent from audio timing.
5. Generate matching factory settings for both engines. A portable preset carries schema version, ordered letters, type, on, X, Y, Wet per letter, stack mix and output dB. Reject duplicate letters, non-finite values and unsupported versions before changing anything. Leave automation, MIDI assignments, local clock and delayed audio with the project. Compare Max and native using impulse delays, envelope shape, peak, pitch and listening tests. Report any audible differences before claiming parity.

## 7. Push performance and display

**Main always follows the letters.** The signal-order diagram can change when D moves past C. Encoder 4 still means Wet D. Keep the first eight mappings the same on the desktop Rack, native macro page and Max device. The additional seven banks below belong to the Max route. A generic VST3 Rack cannot promise those additional banks.

| Max bank | Encoders 1–8 |
|---|---|
| Main | Wet A, Wet B, Wet C, Wet D, Wet E, Wet F, Stack mix, Output |
| A through F, one bank per letter | Effect, Control 1, Control 2, Wet, Enable, three spare positions |
| Timing | Follow Live, Local BPM, Numerator, Denominator, four spare positions |

Use at most eight banks with eight entries each. Keep short names within nine characters and long names stable. Put A–F enable buttons in the six available positions after the reserved first button on Main. Verify the builder's first-seven-toggle rule. Leave order out of the encoder stream. Try momentary Earlier and Later actions only after checking that host recall cannot retrigger either action. The study uses mouse buttons for these moves.

**Controller mode.** First test ordinary Rack and Max banks in Live 12.2 or later with the matching Max version. Confirm assignment, feedback, knobs after reorder, and on/off state after reopening. The bank display must remain useful even with every custom image disabled.

**Optional display experiment.** The repository's [platform notes](../../../Inputs/research/01_platform.md) and [Max research](../../../Inputs/research/05_max_for_live.md) describe a Live 13 beta and Max 9.2 path through `live.push`. Treat this as an unverified capability. Keep it in an isolated experimental build. Probe a single 960 × 160 matrix, verify format and orientation, then add the six color-coded miniatures, signal order, wet bars and focus outline. Update on a host request only when visible. Start at 15 fps. Stop updates when hidden, disconnected or unsupported. On the display, label the six pictures as signal order and distinguish them from the fixed eight encoder labels. The clickable pictures in the study simulate bank selection. Physical selection must work through the hardware controls.

**Standalone.** Transfer the frozen Max audio effect and a minimal Set without computer plug-ins. Disconnect the computer and cold boot. Verify sound, state, timing, all eight banks, bypass, two repeats, six Rooms, save/reopen and transfer back to Live. If a dependency or CPU limit blocks this route, label it controller-only and offer frozen audio for playback. Never advertise the VST3 itself as running on standalone hardware.

## 8. Delivery order and exit tests

| Stage | Work that can run in parallel | Required evidence to advance |
|---|---|---|
| 0 · Study | Review the desktop, Live and Push layouts. Compare all six preset settings to Rust. | **Available here.** Offline browser checks exercise eight widths, drag, edits, undo, clock and cross-view identity. |
| 1 · Contract | Freeze the 33 IDs, nine choices, six presets and 720 orders. Start the Live Rack exporter and two-echo Max spike. | Old states load with the same controls and stereo output. Verify the same order fixtures in Rust, Max and the exporter. |
| 2 · Native proof | Drive and two Echo panels, arrows and drag, Classic switch, shared header and routing. | One undo per gesture, no wrong-letter changes, uninterrupted tails on reorder, project reopen and refused resize handled. |
| 3 · Desktop release candidate | Finish nine faces, both themes, meters, six Racks and documentation. Expand headless screenshots and host probes. | All native regressions, Linux CLAP/VST3, Windows and macOS build checks. Real Live VST3 and a second DAW must separately pass playback, scaling and recall. |
| 4 · Max and Push | Complete the nine processors, six-stage strip, preset translation, timing bank and mapped-pad guide. | Frozen device validation, transport and automation tests, then actual Live, controller and disconnected hardware checks. |
| 5 · Optional extensions | Test the custom display, port the artwork to Guitar FX's fixed pedals, then investigate wider Openata effects support. | Each extension is independently removable. No change to the existing menu or saved IDs. |

### Release checks

- **Sound isolation.** Render the same inputs with Classic, Rack and no window. Require identical samples for the native editor-only change. Automate every parameter, change presets, use two identical effects, reorder while notes ring, undo/redo and reload prior projects. Test at 44.1, 48 and 96 kHz with 64, 256, 1024 and irregular blocks. Keep the existing 192 kHz finite-output test.
- **UI load.** Compare three matched passes at 48 kHz / 256 frames with the window closed, idle, dragging and repeatedly resized. Log render time, thread CPU, allocations, deadline misses and matching buffer positions. Require zero processing allocations and no reproducible new missed position. Investigate a greater than 5% median CPU increase. Run the existing [buffer comparison](../../docs/BUFFER_TIMING.md) plus a real host test with the editor visible. The engine-only harness excludes this optional insert and cannot measure its UI load.
- **Failure cases.** Reject damage to the control contract, stale slot labels, stuck remote assignments, off-screen controls, timer activity after closing, and missing dependencies on a hardware build. Keep Classic and the original installer available. Remove the optional Stack independently and verify the 54-tool bundle.
- **Future expansion.** Reuse the panel renderer for the existing Guitar FX sequence first. Give each real processor its own control map and an expandable second row for deeper settings. A future chain of full Openata processors needs latency alignment, sidechain routing, state migration and a CPU budget. External plug-in hosting and parallel routing require separate engineering decisions. They are outside the six-slot design.

### Reproduce checks

Run these commands from the repository root with the project dependencies installed. Only the first command exercises this study. It requires Python Playwright and Chromium. The existing engine checks exercise the shipped processor.

```sh
python3 Technical/stack/design/check.py --captures target/pedalboard-study
cargo test --locked -p openata-stack --lib
python3 Technical/scripts/openata.py --stack --test --probe
```

The final command includes Linux-only host probes. On other platforms omit `--probe`. There is no new Max device, hardware driver or replacement plug-in in this study.
