# Openata FX Stack for Max for Live

Drag **Openata FX Stack.amxd** onto an audio track in a disposable Set. Start with the volume down. This separate stereo audio effect targets Live 12.2 or later with Max 9. The frozen file includes all the code it needs. It can run without the native FX Stack plug-in. The two editions have separate controls and saved state.

**Test status** • In Live 12.4.16 on Windows, the expanded window opened, changed a single Drive control and recalled the saved value after a Set change. Switching Drive to Low pass changed the labels to Cutoff and Resonance. In a four-bar loop in 7/8, Wet D followed automation while Wet C stayed at 42%. Hardware controller and long-session checks are still open. Keep a backup of your Set.

When testing a build, open it first after restarting Live. Reopening a Set in the same session can miss a Gen compilation error. Inspect the Max Console and check both channels. For a timing check, use a single Echo set to Bar, zero feedback and 50% Wet. Send a short quiet tap. At 120 BPM in 7/8 expect a repeat after 1.75 seconds. Switch to local 90 BPM in 4/4 and expect about 2.67 seconds even if Live changes tempo.

Open **Pedals.svg** for a layout preview of the nine effects. The display scripts draw the diagrams from the frozen device. The host controls and fonts are approximate.

## Open a larger editor

Click **Expand** under the clock. The larger window shows the same six pedals in two rows. Read the signal path across the top row, then across the bottom row. Click an effect name to change it, or use the arrows to move that pedal earlier or later. Drag vertically on a knob to adjust it. Hold Shift for finer changes. Double-click a knob to restore its starting value. Click **Follow Live** for local timing and drag the tempo or meter fields. Click **Local** to follow Live again.

The compact strip and the [large editor](Expanded.svg) show what each knob does and the resulting value. Live and Push keep the original parameter names for existing Sets, mappings and automation. For example, D Ctrl 2 changes Feedback on Echo and Depth on Chorus. Both views use that one control. Closing the editor leaves the device active.

If a shortcut does nothing after closing the window, click a track header to return focus to Live before saving or undoing. Verify the saved Set before closing it.

For a host check, open two FX Stack instances, expand each one and change a different pedal in each. Verify that a drag changes just one control, then test undo, automation playback, close, reopen, save and recall. Compare the order and knob values to the compact strips.

## Build a sound

1. Start with **Studio path**. Each letter owns an effect menu, two controls and Wet. The left and middle controls change meaning with the selected effect. The strip shows the resulting values and a diagram. Live automation uses the same normalized 0–1 positions throughout. A value of 0.5 is halfway.
2. Use **Load a preset** to try **Two clocks**. Listen for two independent echoes at C and D. Click **Earlier** on D. The path above the preset menu changes to A B D C E F. Each pedal keeps its letter, automation and tail. Follow the path if your host keeps the panels in fixed positions.
3. Turn **Wet D** to zero to hear the pedal’s input while its echoes continue internally. Bring it back up. Switching D **OFF** or changing its effect clears D’s tail. Replacing an effect reuses its two control positions and any automation. **Earlier** and **Later** change one position at a time. The chain fades through dry for about 5 ms each way during a switch.
4. Use **Stack mix** to blend the chain with its input. **Output** trims both channels from −36 to +6 dB. Green lamps show enabled pedals. The short meters show actual post-Wet peaks per letter and turn red at full scale. The diagrams illustrate the controls. Strong effects can still go over full scale. Check the track meter and lower Output if necessary.

| Effect | Left control | Middle control |
|---|---|---|
| Drive | Saturation up to 24 dB | Tone |
| Low pass | Cutoff, 70 Hz to 15.75 kHz | Resonance |
| Chorus | Rate, 0.06 to 3.84 Hz | Depth |
| Echo | Time division | Cross-channel feedback up to 70% |
| Room | Decay | High-frequency damping |
| Pulse | Period division | Tremolo depth |
| Width | Mono through normal stereo to twice the side level | Left/right balance |
| Compressor | Threshold, −6 down to −42 dB | Ratio, 1 to 12 |
| Crush | Resolution, 16 down to 3 bits | Hold, 1 to 32 samples |

**Clock** starts on **LIVE**. Echo and Pulse follow Live’s tempo and time signature. Switch to **LOCAL** to use Local BPM, Beats and Unit for this instance. For 7/8 enter 7 and 8. At 120 BPM one bar lasts 1.75 seconds. Echo caps repeats at four seconds and crossfades timing changes over 15 ms. Pulse follows transport position during playback and free-runs when stopped or local. Live’s position observer can lag around seeks and loops.

**Presets** replace all six pedals, their order, stack mix and output. Timing stays as you set it. The menu returns to its prompt so reopening does not reapply the preset. Try **Blank canvas** for six off switches, **Night radio** for Crush before Low pass, **Breathing room** for a pulse after reverb, **Soft edges** for compression before Drive, and **Pad play** for low-Wet mappings. Delay and reverb audio are not saved.

## Push and mapped pressure

- **Main** places Wet A–F on encoders 1–6, Stack mix on 7 and Output on 8. Buttons after the first toggle A–F. Encoder 4 remains Wet D after a move.
- **A–F** each have a fixed bank with Effect, Control 1, Control 2, Wet and Enable. **Timing** contains Follow Live, Local BPM, Numerator and Denom. The reorder arrows and preset menu are desktop actions. Save your order and starting sound in Live before transfer. No custom Push display is required.
- To try pressure, select **Pad play**. On a dedicated MIDI track, load the separate **Effect Pads** device, enable monitoring and disconnect MIDI output. In Effect pads mode choose **Pad 1** and **Press**, set low Depth, turn on Map and click this device’s Wet C. Map **Slide** to C Control 2 for chorus depth. Try MIDI note 36. Lift to hear both targets return. Test a second pad, latch, stop and Unmap. Avoid automated parameters, feedback, gain, bypass, effect choice and order. Release mappings before recording automation. Mappings last for this session only.

**Standalone trial** • Connect Push and Live over the same network. In Standalone mode, use Live’s browser to copy the frozen device to Push’s own User Library before copying the test project. Use a minimal Set without desktop plug-ins. Disconnect and cold boot. Check sound, bypass, all eight banks, two echoes, six Rooms, timing in 7/8, CPU use and save/reopen. Transfer back to Live and verify each letter’s settings. Until this succeeds, keep the computer available or freeze audio for playback.

## Developer checks

From the repository root run `python3 Technical/m4l/extras/fx_stack/build.py --test`. Add `--check` to check an existing build without overwriting it. The builder uses Python 3 and Node 22 or later and leaves both Max rosters intact. Keep the editable patch and its two hashed display scripts together. Set `FX_STACK_REFERENCE` to the directory produced by the native `stack_reference` example for the optional cross-engine render tests.

To add a portable preset to the menu, run these commands from the repository root with your own filenames. Live does not read the JSON directly.

```sh
python3 Technical/tools/openata_racks/stack.py convert "My pedals.json" max bank.json
python3 Technical/m4l/extras/fx_stack/build.py --presets bank.json --out "My Max stack"
```

Keep the resulting frozen file alongside the Set. If the new preset shares a factory name, the menu adds **(imported)** to the copy.

For a larger bank, use a JSON object with `format` equal to 1 and a `presets` array. Each entry needs a unique `name` and a complete 33-field `controls` object in the same plain units as `Technical/stack/catalogue.json`. The builder translates native `mix` into Max `stack_mix`. Order is one whole number from 0 through 719. The builder rejects incomplete presets and out-of-range values.

The model reserves 12 × (4 × sample rate + 2) × 8 bytes for two channels of delay per letter, about 17.6 MiB at 48 kHz or 70.3 MiB at 192 kHz, plus filter state and host overhead. This is a memory estimate. Hardware load is unmeasured. Before a performance check the Max console, automation, undo, clock changes, saves made with the device off and recall in your exact Live version. Test numeric equivalence and listen at matched levels. The GenExpr and native engines can differ slightly, especially in chorus phase.

**If Gen rejects the delay declaration** • Save the console error and try a second build with `--literal-delay --out "Literal delay"`. It reserves the full 70.3 MiB per instance even at 44.1 kHz, with four seconds available per echo up to 192 kHz. Sample rate, buffer and timing still follow Live. Load only one build at a time. This fallback is for diagnosing a compiler difference on a computer.
