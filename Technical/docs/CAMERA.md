# Camera: play with your hands

`common-tone-camera` watches a webcam and turns what it sees into 18 numbers between 0 and 1: where your hands are, how open they are, whether you pinch, how much moves in the room, how bright and how warm the light is. Every Common Tone plugin can use them as movement sources, just like its LFOs.

**Privacy.** Pictures stay in the program's own memory for a fraction of a second. They are never stored and never sent. Only the numbers leave the program, and only to other programs on your computer. The camera stays off until you press Start, and a red sign shows whenever it is on.

**State.** Hand tracking has been checked on photographs. Nobody has yet tried the program with a real camera, or on Windows or macOS.

## Set up

### Windows

1. Start `common-tone-camera.exe`. Windows may warn about an unknown publisher, because the program is not signed: "More info", then "Run anyway".
2. Choose your webcam, press **Start**, and hold up a hand, palm to the camera, about an arm's length away.
3. If there is no picture: Settings, Privacy & security, Camera. "Camera access" and "Let desktop apps access your camera" must both be on. Close other programs that use the camera; most cameras serve one program at a time.
4. In Live, open a Common Tone plugin, choose a camera source such as "Right hand open" as a movement source and connect it to a knob.

### macOS

The same, except that macOS asks once whether the program may use the camera. If you said no: System Settings, Privacy & Security, Camera. When you start the program from a terminal, it is the terminal that needs the permission.

### Linux

You need read access to `/dev/video*`, often through the group `video`. ALSA must be present for MIDI, and the window needs `libxkbcommon-x11`.

## What each value does

"Right" and "left" are your own right and left, and the picture is a mirror.

| Value | Follows | 0 | 1 |
|---|---|---|---|
| Height | Middle of the palm | low in the picture | high |
| Side | Middle of the palm | your left | your right |
| Open | Finger tips measured from the wrist | fist | spread hand |
| Pinch | Thumb tip to index finger tip | apart | touching |
| Tilt | The line from wrist to middle finger | leaning left by 60 degrees | leaning right by 60 degrees; 0.5 is upright |
| Near | Size of the palm | far | close |
| Hands apart | Distance between both palms | together | far apart |
| Motion | How much of the picture changes | still | a lot |
| Motion side, height | Where the change is | left, bottom | right, top |
| Light | Brightness of the picture | dark | bright |
| Warmth | Red against blue | blue light | red light |

Open and pinch are measured in palm lengths, so they stay the same whether you are close or far. All values are steadied with a One Euro filter (Casiez and others, 2012), which holds still hands still and lets quick ones through.

**Learn** sets your own range: press it, move through the range you want to use, press Done. That range then runs from 0 to 1. **Reset** forgets it.

**When a hand leaves the picture**, nothing happens for a quarter of a second, so a short dropout goes unnoticed. After that, *Rest* lets the values glide to zero (tilt to the middle) in about a second, and *Hold* keeps them. "Hands apart" needs both hands and does the same when one is missing. When the hand returns, the values take over smoothly.

**When you press Stop**, plugins let go of the camera after half a second, and each plugin's own hold setting decides whether it rests or stays. MIDI controllers simply stop where they are.

## Five things to try

1. **Filter by hand.** Right hand open to the filter cutoff of a synth. A fist is dark, a spread hand is bright. Use Learn so that a relaxed hand sits in the middle.
2. **A pinch for the delay throw.** Right pinch to the send of a delay. Pinch on the last word of a phrase, let go, and the echoes fade.
3. **Conduct the room.** Hands apart to reverb size, left hand height to reverb level. Opening your arms opens the space.
4. **Dance as an instrument.** Motion to distortion drive or to the density of a granular effect, with the camera on the dancers rather than on you. This one needs no hands and works for a crowd.
5. **Let the evening in.** Light to the level of a pad, warmth to its colour, over an hour at a window. Set Smooth to 100 %.

While your hands are on a Push, aim the camera at them from the front, or use motion, light and warmth, which need no visible palm.

## Other programs

- **Lens, our Max for Live device.** Nothing to set up: put Lens on a track and start the camera. The switch **Send to Live (Lens)** is on from the beginning, and the word beside it says whether numbers are going out ("sending"). It cannot tell whether Lens is listening; Lens shows that itself.
- **Anything else that speaks OSC** can use the same numbers: one message per value and picture, `/ct/<id> <number>`, for example `/ct/right_open 0.42`, to port 9010 of this computer. They never go to another computer, and pictures are never sent. Another port is yours to choose, but Lens only hears 9010. Turn the switch off if you use neither.
- **Hosts without our plugins.** Switch MIDI on. The values become controllers 20 to 31 and 102 to 107, on channel 16 unless you choose another. To assign one, start your host's MIDI learn, press **Map** in that value's row and move; Map sends that value alone. Press it again to send all.
  - *Windows* has no MIDI connection between programs. Install a loopback driver such as loopMIDI, make a port in it, and choose that port here and in the host.
  - *macOS and Linux*: the program offers a port of its own, "Common Tone Camera".

| Id | Controller | Id | Controller | Id | Controller |
|---|---|---|---|---|---|
| `right_height` | 20 | `left_height` | 26 | `spread` | 102 |
| `right_side` | 21 | `left_side` | 27 | `motion` | 103 |
| `right_open` | 22 | `left_open` | 28 | `motion_side` | 104 |
| `right_pinch` | 23 | `left_pinch` | 29 | `motion_height` | 105 |
| `right_tilt` | 24 | `left_tilt` | 30 | `light` | 106 |
| `right_near` | 25 | `left_near` | 31 | `warmth` | 107 |

## When something is wrong

| You see | Do this |
|---|---|
| "There is no camera" | Connect it, press Start again. |
| "The camera does not open" | Close other programs that use it, check the privacy settings above. |
| No hand is found | More light, from the front. Show the whole hand with the palm towards the camera. Take off gloves. Come closer than about two metres. |
| Left and right are exchanged | Raise your right hand. If it appears on the left of the picture, tick "The picture is already a mirror". If the place is right but the name is wrong, tick "Swap left and right hand". |
| Values tremble | Move Smooth to the right. Avoid a bright window behind you. |
| Values lag | Move Smooth to the left. Check the pictures per second under the preview: many cameras halve their speed in the dark. |
| Light and warmth drift by themselves | The camera corrects its own exposure and white balance. Switch that off in the camera maker's program. |
| "Another Common Tone Camera is already running" | Close the other one. Only one may feed the plugins. |
| Lens shows no camera | "Send to Live (Lens)" must be on and say "sending", with port 9010. If it says "waiting", press Start. |
| A plugin does not react | Is a camera source connected in the plugin, and is the camera started? The plugin must run on the same computer under the same user. |

## Without a window

`common-tone-camera --headless` runs with the settings that the window saved and switches the camera on. `--demo` plays drawn hands instead of a camera, which is handy for trying connections. `--source <picture or folder>` uses pictures. `--help` lists everything.

Settings are in `camera.json` in the Common Tone folder: `%APPDATA%\Common Tone` on Windows, `~/Library/Application Support/Common Tone` on macOS, `~/.config/Common Tone` on Linux.

## Packaging

- Linux: building needs the ALSA, V4L and libclang development packages; running needs `libxkbcommon-x11`.
- macOS: the program must be a bundle with `Technical/crates/ct-camera/assets/Info.plist`, or the system refuses the camera. This code has never been compiled on macOS.
- Windows: a build with the GNU tools runs under Wine. The Microsoft build has not been tried.
- The networks are inside the program (56 MB on Linux). `assets/LICENSE` (Apache 2.0) must go with it.
