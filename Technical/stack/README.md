# Openata FX Stack

Insert **Openata FX Stack** as a stereo effect in a CLAP or VST3 host. It is a separate plug-in with six serial slots and nine built-in effects. The other Openata plug-ins can stay exactly where they are. This version does not load external plug-ins or split the signal into parallel chains.

## Install or remove

Close the DAW and extract the separate FX Stack package. In its folder, run `python install.py install` and then `python install.py verify`. On Windows use `py`, and on Linux use `python3`. Rescan the user VST3 folder in Live. For manual installation, copy **Openata FX Stack.vst3** as an intact folder, or **Openata FX Stack.clap** for a CLAP host. If you used the installer, `python install.py remove` removes the stack and leaves the regular suite in place.

## Build a chain

1. Start with **Blank canvas**. All six slots are off. Switch A on and click its effect name to choose a processor. You can use the same effect several times.
2. Drag either control up or down. Hold Shift for finer changes, scroll to nudge, or double-click to reset. Each **Wet** control blends the processed signal with that row's input. The meter shows the signal leaving the active row.
3. Sound flows from top to bottom. Use the arrows to move an effect. Its letter, automation, settings and existing echoes move together. **Mix A** through **Mix F** duplicate the six Wet controls in fixed letter order.
4. **Stack mix** blends the chain with the original input. **Output** trims the result from −36 to +6 dB. Keep an eye on your DAW meter. Strong resonances and repeated effects can exceed full scale even with the built-in soft knee.

Try **Two clocks** for two echoes in series, **Breathing room** for a pulsing reverb, **Night radio** for a narrow-band sound, **Soft edges** for compression before drive, or **Studio path** for the default chain.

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

## Development

Run these commands from the repository root after fetching the workspace dependencies.

```sh
python3 Technical/scripts/openata.py --stack --test
cargo test --locked --offline -p openata-stack
cargo run --locked --offline -p openata-stack --example view -- target/fx-stack.png
```

The CLAP ID is `org.openata.fx-stack`. Parameter numbers increase by ten. The six blends occupy 1000–1050, Stack mix is 1060 and Output is 1070. Signal order at 1080 stores one integer in 0–719 for all permutations and is excluded from host automation. IDs 1090–1320 repeat Effect, On, Control 1 and Control 2 for letters A–F. Changing this order or the order of effect choices would break saved projects.
