# First session with FX Stack

Use a **disposable Set** and start with low monitor volume. Keep your usual sample rate and interface buffer for playback. Record the Live and Max versions, OS, interface, driver, sample rate, buffer, controller model and firmware. The plug-in takes the rate and block limit from the host. Change those in the host or driver. The last processed block can be shorter. Local BPM and meter are per instance.

## First ten minutes

| Step | Try | Pass condition |
|---|---|---|
| 1 · Max | Drag the standard **Openata FX Stack.amxd** from Openata Extras/FX Stack onto a stereo audio track. Start with an ordinary clip at a low level. Inspect the Max Console. | Stereo sound, no red errors, six panels and meters, clock follows Live. Save the first error verbatim if it fails. |
| 2 · VST3 | On a separate track, open **FX Stack - Two clocks.adg**. Open the plug-in via the wrench. | One insert, six stacked faces and eight Rack macros. Wet C is 42%, Wet D is 39%. Touching either at its starting value should leave the sound unchanged. |
| 3 · Order | In each version independently, choose **Two clocks**. Move D before C while echoes ring. Record a slow Wet D sweep and play it back. | The path reads **A B D C E F**. Both echoes persist. Only D follows its automation, even after moving D back. In Max, follow the path strip if the host fixes the panel positions. |
| 4 · Recall | Leave D before C. Save, quit and reopen. Check the two instances separately. | Restore all six effect choices, wet values, order and automation. Old audio in the delays should be gone. Undo an adjacent move in the native editor. |
| 5 · Clock | Select **Breathing room**. Set Pulse to one bar. Try 120 BPM in 7/8, seek, loop, stop and restart. Set local 90 BPM in 4/4 and move Live's tempo. Return to host sync. | A host bar at 120 in 7/8 is 1.75 s. A local bar at 90 in 4/4 is about 2.67 s. Local timing stays independent. |

**If loading fails** check the separate VST3 installation and rescan before opening a Rack again. In Max, check Gen compilation, missing dependencies and the first error before continuing. If the delay declaration fails, the test kit includes a diagnostic copy in **Fallback**. Use it alone on a computer at up to 192 kHz. It reserves about 70.3 MiB per instance. Save console output for both builds.

## Push and pressure

- Begin in controller mode using the regular Max device. On Main, turn encoders 1–6 for Wet A–F, 7 for Stack mix and 8 for Output. Start with the output low. Check A–F enable buttons and every letter bank. Each should show Effect, Control 1, Control 2, Wet and On. Check Timing and reopen the Set. On the VST3 Rack check only its eight macros.
- With **Pad play**, put **Effect Pads** on a separate monitored MIDI track with its output disconnected. Keep Depth low. Map Pad 1 Press to **Wet C** on a VST3 Rack or the **Wet C** dial on the Max device. For Max, try Pad 1 Slide on **C Control 2** (Chorus depth). Try Pad 2 Press on Wet E. Keep automation off while mapped. Avoid Output and Feedback.
- Play MIDI notes 36 and 37. Vary one finger while holding both, lift one, then try a double-tap latch and stop playback. Check independent returns. Unmap and confirm that each target is editable. These assignments are session-only.
- For Live 13 and Max 9.2+, try [Display Lab](Push%20Display%20Lab/README.md) separately. Confirm normal banks before enabling the custom picture. Record orientation, color and reconnect behavior. Keep the regular device for fallback.
- For Push 3 Standalone use the standard frozen Max device in a new Set without computer plug-ins. Transfer the device and Set, disconnect, cold boot, test audio with two echoes and six Rooms, save and bring the Set back to Live. Verify load and memory before relying on this path.

## Rendering and load

1. In a separate session, **mute monitors and headphones** for the 48 kHz synthetic sweep. Follow the bounce guide in the kit's Bounce folder or [source tree](../../Technical/stack/BOUNCE.md). Check Blank canvas first, then Two clocks. Compare pre-save and post-reopen exports from the same host and settings.
2. Compare three passes with the editor closed, open, dragging and resizing during ordinary playback. Try Dense, Roomy, Short and Classic, host zoom, two displays and keyboard focus. If a resize is refused the last size should stay usable. Try the CLAP and VST3 versions in a second host where available.
3. Record the exact clip position of each overload or click. Retry identical settings before increasing the buffer. Check 48 kHz / 256 frames and, if available, 96 kHz / 64 frames separately. Keep headroom after the insert. The stress fixture reached 1.20 times full scale, about +1.6 dBFS. Lower Output before the next stage if needed.
4. Preserve the first failing Set, version numbers, console error, before/after values and bounce. Restore your original interface settings after a rate or buffer trial. A successful simulation cannot establish Live or hardware compatibility.
