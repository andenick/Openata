# Openata Pad Pressure • Effect Pads

A separate MIDI effect for Live 12.2 or later with Max 9. It opens in **Effect pads**. The Mode menu also has the original Roll, Swell, Shape, Spread and Latch modes.

## Try a mapped pad

1. In a disposable Set, drag the `.amxd` to a dedicated MIDI track. Select your controller as input, enable monitoring and leave the track’s MIDI output disconnected. Effect pads consumes incoming MIDI. Use a separate track for the sound.
2. On the sound track, set a Rack macro or an effect knob to a safe starting value. For a first test try reverb mix near 10%. Keep Depth low. Avoid gain, feedback and parameters with automation.
3. Choose **Pad 1** and **Press**. Turn **Map** on, wait for “Click a knob in Live”, then click the macro or knob within 15 seconds. The display should show its name. For **Slide**, repeat with a different knob, such as tone. Use **Unmap** to free the selected target.
4. Play MIDI note 36. **First Key** sets the start of the sixteen consecutive notes. Pad 1 is bottom left in the display. Each cell has a left dot for pressure and a right dot for slide. A dark dot means mapped. A ring means held.

Velocity starts the press. Polyphonic aftertouch or channel pressure then moves it towards maximum. Softest, Hardest and Curve shape pressure. Slide uses CC74, with 64 at the captured starting value. Depth limits travel in both directions and Smooth sets the ramp time. Use separate MPE channels for independent slide and channel pressure. On a shared channel they move all held pads on that channel.

Lifting returns both controls to the captured values over **Return**. Double tap within **Tap Gap** to hold the second strike’s peak pressure and last non-centred slide. Tap again to release, or change **Let Go** to release every pad. Set Tap Gap to zero to disable new latches. Stopping a running transport releases all pads.

## Limits

Mappings use Live’s selected parameter and `live.remote~`. Each target must be an enabled, continuous device parameter without automation. A mapped knob stays under remote control even at rest. Assignments last only for this session and clear on bypass, deletion or switching out of Effect pads. They do not reload with the Set. Recheck mappings after changing devices. No CC loopback or external program is needed.

The compiled device passed simulated MIDI, mapping and release tests. Check that the physical knobs move, return without a jump and become editable again after Unmap in Live. Push and on-device signal processing still need verification. Keep the display script beside the editable `.maxpat`. The `.amxd` contains it.

Rebuild and test from the repository root with `python3 Technical/m4l/extras/effect_pads/build.py --test`.
