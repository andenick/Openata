# Openata Max

Open a disposable Live Set first. The 45 devices in this folder are a separate build of the 48 sources in `Outputs/max_for_live`. Existing Sets can keep their original devices. Test these copies in Live 12.2 or later with Max 9 before replacing anything. Live and Push verification is still pending.

Drag a device from Instruments, Audio Effects or MIDI Effects onto a track. Put the MIDI Generators and MIDI Transformations in the matching folders in your Live User Library. Open them from the corresponding panel of a MIDI Notes clip.

| Device | First mode | Second mode |
|---|---|---|
| Chords | **One Key** builds chords from one input. | **Roots** adds bass, drone and latch to played chords. |
| Bassline | **Steps** uses Acidline's accents and slides. | **Walk** uses Walker's chord changes and approaching notes. |
| Variation | **Mutate** edits selected notes with anchors. | **Learn** uses Learner's sequence analysis and copy limit. |

Use **Mode** to switch. Each mode remembers its own controls. Chords shows both sets of controls and releases the old chord, bass and drone when you switch. Play the keys again. In Bassline and Variation the numbered tabs show the selected mode's pages. The first Push bank starts with Mode. Further banks include both modes.

## Timing

Synced delays, motion and MIDI patterns start at the Set tempo. Open the **Timing** bank and turn **Follow Live** off to choose **Local Tempo** for one instance. Local MIDI playback starts from the first transport position and stops with Live. It keeps its own beat across tempo changes and loop jumps. The local scheduler may jitter under load. Free rates, release times, pitch shifts and other deliberately fixed controls keep their units.

A **bar** uses the Set signature, or four quarter notes with Follow Live off. MIDI Tools with a **Meter** menu prefer the clip signature when supplied, then the Set, with 4/4 as fallback. Select a fixed meter to override that choice. Apply the tool again after a Set change. A quarter note always lasts one beat. Devices read the current signature, not a timeline of past signature changes.

On the 64-control synth, choose a millisecond value under **Echo Time** and **Free** under **Wobble Sync** for independent timing. Selecting a preset can recall its own rates.

In Live 13, duplicate Step Sequencer clips and use **Create → Convert to MIDI Notes** on the copy. Check accents, timing, repeats and chance after conversion. When the host supplies an explicit clip type, these tools accept named MIDI Notes types only. They leave other types unchanged. Agent Access declines note operations on unrecognised types. If the host identifies an unsupported type only after clip creation, the new clip stays empty. Numeric beta values still need checking in Live. Hosts that omit the property keep their usual behaviour.

Before unplugging Push, freeze tracks that depend on computer plug-ins. Check the Max devices, displays and knob assignments on Push in a copy of your Set.

Agent Access is the renamed Bridge. Access starts Off. Keep it Off unless you intend to use the local agent connection. The companion program is in `agent/`. The devices themselves contain their scripts and voices. For editing, keep the files in `patchers/` together. See `index.json` for the entire source map, control ranges and Push banks.

Rebuild from the repository root with `python3 Technical/m4l/openata.py --test`. The original build command and output folder stay separate.
