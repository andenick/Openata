# Openata FX Stack

Insert **Openata FX Stack** as a stereo effect in a CLAP or VST3 host. It is a separate plug-in with six serial slots and nine built-in effects. The other Openata plug-ins can stay exactly where they are. This version does not load external plug-ins or split the signal into parallel chains.

## Install or remove

Check which VST3 folders your DAW scans. In Live, look under **Settings > Plug-Ins**. On Windows the installer defaults to `%LOCALAPPDATA%\Programs\Common\VST3`. If your DAW scans a different folder, add `--vst3-dir "path to your folder"` to `install`, `verify` and `remove`. Keep one copy of the bundle across scanned folders.

Close the DAW and extract the separate FX Stack package. In its folder, run `python install.py install` and then `python install.py verify` to check the files. On Windows use `py`, and on Linux use `python3`. Reopen your DAW, rescan and look for **Openata FX Stack**.

By default the script manages both VST3 and CLAP. With the DAW closed, `python install.py remove` removes both managed formats of FX Stack and leaves the regular suite in place. For manual installation of one format, copy the complete **Openata FX Stack.vst3** folder or the **Openata FX Stack.clap** file into a folder your DAW scans.

## Build a chain

1. Start with **Blank canvas**. All six slots are off. Switch A on and click its effect name to choose a processor. You can use the same effect several times.
2. Drag either control up or down. Hold Shift for finer changes, scroll to nudge, or double-click to reset. Each **Wet** control blends the processed signal with that row's input. The meter shows the signal leaving the active row.
3. Sound flows from top to bottom. Drag a letter by the grip or use its arrows. Escape cancels a drag. On a focused grip, try Up, Down, Home and End. Its letter, automation, settings and existing echoes move together. Host parameters **Mix A** through **Mix F** always control Wet by letter.
4. **Stack mix** blends the chain with the original input. **Output** trims the result from −36 to +6 dB. Keep an eye on your DAW meter. Strong resonances and repeated effects can exceed full scale even with the built-in soft knee.

Use **Rack** for six metal panels, **Classic** for the compact table and **Movement** to edit modulation. The percentage menu has zoom, a high-contrast finish, reduced motion and three layouts. Dense shows everything at 768 × 700. Roomy increases touch targets at 1060 × 884. Short scrolls the panels at 768 × 510. These preferences stay outside the sound. A host can decline a resize.

Try **Pad play** to start all six blends at 10%, **Two clocks** for two echoes in series, **Breathing room** for a pulsing reverb, **Night radio** for a narrow-band sound, **Soft edges** for compression before drive, or **Studio path** for the default chain.

## Effects

| Effect | Control 1 | Control 2 |
| --- | --- | --- |
| Drive | Soft saturation drive | Tone |
| Low pass | Cutoff | Resonance |
| Chorus | Modulation rate | Delay modulation depth |
| Echo | Clock division | Cross-channel feedback up to 70% |
| Room | Decay | High-frequency damping |
| Pulse | Clock division | Tremolo depth |
| Width | Mono through normal stereo to twice the side level | Left/right balance |
| Compressor | Linked stereo threshold | Ratio from 1 to 12 |
| Crush | Resolution | Hold time in samples |

Echo and Pulse use the **Clock** in the lower right. Follow the host or set this instance's tempo and meter. Choose a sixteenth, eighth, dotted eighth, quarter, dotted quarter, half note or one bar. Echo caps each delay at four seconds and crossfades taps over 15 ms when timing changes. At 100% wet you will hear only the delayed signal.

Switching a slot off or changing its type clears its stored audio. To keep a tail running in the background, turn its Wet control down instead. Replacing an effect reuses that letter's two control positions and automation with the new meanings shown in the row. Changes to routing, bypass or type briefly fade to dry and back over about 5 ms each way. The processor reports zero latency. Sessions retain settings and order, without recording delay or reverb audio.

## Other hosts and controllers

Live uses VST3. The separate Openata FX Stack folder in the repository includes seven Live Audio Effect Racks. Install this plug-in before opening them. Main maps Wet A through F, Stack mix and Output. For Max for Live, open the separate frozen device in Openata Extras. Its eight Push banks function independently of the optional Live 13 display experiment. The Max and native instances save separately.

CLAP hosts retain the five original remote pages. To try six additional pages named Pedal A through Pedal F, set the environment variable `OPENATA_STACK_REMOTE_PAGES=1` before launching the host. Each page exposes effect type, Control 1, Control 2, Wet and On. Clear the variable and restart the host to return to the original mapping. Host support varies.

Set sample rate and audio buffer in your DAW or audio driver. Stack follows them automatically. The clock panel reports processing settings and lets you switch tempo and meter to local values. Local clock settings belong to the project. The effect never changes hardware preferences.

## Development

Run these commands from the repository root after fetching the workspace dependencies.

```sh
python3 Technical/scripts/openata.py --stack --test
cargo test --locked --offline -p openata-stack
cargo run --locked --offline -p openata-stack --example view -- target/fx-stack.png
```

The CLAP ID is `org.openata.fx-stack`. Parameter numbers increase by ten. The six blends occupy 1000–1050, Stack mix is 1060 and Output is 1070. Signal order at 1080 stores one integer in 0–719 for all permutations and is excluded from host automation. IDs 1090–1320 repeat Effect, On, Control 1 and Control 2 for letters A–F. Changing this order or the order of effect choices would break saved projects.
