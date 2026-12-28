# Lens: what a person must check in Live

Nothing here has been opened in Max, Live or Push. The tests run the built device in a simulator with an invented Live Set (`stage.mjs`), written from documentation. Do the checks in this order. Stop at the first failure in part 1 and report the text of the Max console.

**Before you start.** Open Common Tone Camera, start the camera and look for "Send to Live (Lens)", which must say that it is sending. It uses OSC on port 9010 of this computer and is on by default. Put Lens on a MIDI track before an instrument. Use a copy of a Set, not your only one.

## Why a MIDI effect

An audio effect fits on more tracks, but it cannot send notes. A MIDI effect can, and through the Live API it still reaches parameters on every track, return and the main track. So one Lens on any MIDI track serves the whole Set. It cannot sit on an audio track; use an empty MIDI track there.

## 1. Can break the whole device

| Do this | It should | If not |
|---|---|---|
| Load Lens with the camera running | Show "Camera is live" and moving bars, no console messages | Windows may ask about the firewall; the camera sends only inside this computer, so "Cancel" should also work. Another program may hold port 9010 |
| Click Cutoff on a synth on another track, switch Map 1 on, raise your right hand | Name the parameter in the display and move it, starting where it stood | `live.remote~` was written from memory, without a real file to compare: its inlets, and the attributes `normalized` and `smoothing`. It is fed by `line~`, which needs signals to run in a MIDI effect |
| Save the Set, close Live, open it again, move your hand | Move the same parameter again | The target is a stored-only `pattr` of type blob, the form a published open device uses. A list as its content is our choice |
| Drag the mapped track to another place, wait 2 seconds, save, reopen | Still move the same parameter | The second check, by name, did not find it |
| Pinch with the right hand, then open it | Play one note and end it | |

## 2. On Push

| Do this | It should |
|---|---|
| Select Lens | Show the bank Main: Slot 1 to 4 Map, Play, Note, When Lost, Freeze |
| Turn Slot 1 Map to On, select a synth, turn one of its encoders | Give slot 1 that parameter. Lens compares values ten times a second while it waits; nobody has tried this on Push |
| The same, with a volume of the selected track | The same |
| Turn the knob of a mapped parameter while the camera runs | Probably do nothing: Lens has taken it over. Freeze does not free it, Map off does |
| Push's own mapping gesture while a slot waits | Give the slot that parameter, if this Live version has `mod_mapping_device`. If the mapping mode stays lit afterwards, note it |
| Push 3 standalone | Unknown. The camera program does not run there, and Lens listens on the computer that runs Live |

## 3. When things stop

| Do this | It should |
|---|---|
| Close the camera program, When Lost on Hold | Say "Camera lost, parameters hold" after half a second. Parameters stay |
| The same with Return | Glide back to where the parameter stood, then free the knob. **Watch for a jump at the end**: what Live does when `live.remote~` lets go is not documented well enough to be sure |
| Switch Map off while the hand is up | Leave the parameter or restore it. Write down which |
| Stop the camera while a note sounds | End the note |
| Freeze with a pinch closed, take the hand away | Keep the note until Freeze is off |
| Two Lenses in one Set, then delete the first | Both work; the second goes on after a few seconds. One line in the console about the port is expected |
| Delete a mapped device, then undo | Show "Lost:" and the name, then map again by itself |
| Undo after mapping | Undo the mapping, not a flood of single movements |
| Map a parameter that a Rack macro controls | Say that a macro or device already moves it |

## 4. Feel

- Delay from hand to sound. Lens adds up to 35 ms on top of the camera and Smooth.
- Level 60 % and Touch 60 % with a real pinch. The velocity curve was chosen on paper.
- With Reach above 0, a held pinch that moves up plays the scale. Does it change notes when you did not mean to?
- Load on the processor with eight slots mapped.
- `play` on a synth and pads at the same time: if both use the same pitch, the first release ends both.

## Limits

- Push does not draw the display, so there it is clear only by ear what a slot controls.
- When a Set opens, a target is looked for at its place and then by the names of parameter, device and track. If the track has gone, the slot says "Lost:", even if another track has a device of the same name: it could be the wrong one.
- The device is about 1,330 px wide. The first card and the display hold what is needed most.
