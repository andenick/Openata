# Openata Max

Open a disposable Live Set first. The 45 devices in this folder are a separate build of the 48 sources in `Outputs/max_for_live`. Existing Sets can keep their original devices. Test these copies in Live 12.2 or later with Max 9 before replacing anything. Live and Push verification is still pending.

Drag a device from Instruments, Audio Effects or MIDI Effects onto a track. Put the MIDI Generators and MIDI Transformations in the matching folders in your Live User Library. Open them from the corresponding panel of a MIDI Notes clip.

| Device | First mode | Second mode |
|---|---|---|
| Chords | **One Key** builds chords from one input. | **Roots** adds bass, drone and latch to played chords. |
| Bassline | **Steps** uses Acidline's accents and slides. | **Walk** uses Walker's chord changes and approaching notes. |
| Variation | **Mutate** edits selected notes with anchors. | **Learn** uses Learner's sequence analysis and copy limit. |

Use **Mode** to switch. Each mode remembers its own controls. Chords shows both sets of controls and releases the old chord, bass and drone when you switch. Play the keys again. In Bassline and Variation the numbered tabs show the selected mode's pages. The first Push bank starts with Mode. Further banks include both modes.

In Live 13, duplicate Step Sequencer clips and use **Create → Convert to MIDI Notes** on the copy. Check accents, timing, repeats and chance after conversion. When the host supplies an explicit clip type, these tools accept named MIDI Notes types only. They leave other types unchanged. Agent Access declines note operations on unrecognised types. If the host identifies an unsupported type only after clip creation, the new clip stays empty. Numeric beta values still need checking in Live. Hosts that omit the property keep their usual behaviour.

Before unplugging Push, freeze tracks that depend on computer plug-ins. Check the Max devices, displays and knob assignments on Push in a copy of your Set.

Agent Access is the renamed Bridge. Access starts Off. Keep it Off unless you intend to use the local agent connection. The companion program is in `agent/`. The devices themselves contain their scripts and voices. For editing, keep the files in `patchers/` together. See `index.json` for the entire source map, control ranges and Push banks.

Rebuild from the repository root with `python3 Technical/m4l/openata.py --test`. The original build command and output folder stay separate.
