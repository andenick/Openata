# Openata FX Stack

Choose a path for a **six-pedal stereo chain**. All seven starting sounds use the same nine built-in effects. Letter assignments stay fixed when the signal order changes.

| Host | Start here | What opens |
|---|---|---|
| Ableton Live with VST3 | Install **Openata FX Stack.vst3** separately. Open [FX Stack - Two clocks.adg](Racks/FX%20Stack%20-%20Two%20clocks.adg). | One Audio Effect Rack with eight macros. Open the plug-in editor for the vertical pedals. |
| Live 12.2+ with Max 9 | Drag [Openata FX Stack.amxd](../Openata%20Extras/FX%20Stack/Openata%20FX%20Stack.amxd) onto an audio track. | [Six horizontal pedals](../Openata%20Extras/FX%20Stack/Pedals.svg), stereo processing and eight Push banks. No native plug-in dependency. |
| Push in controller mode | Select the Max effect or the VST3 Rack. | Both expose Wet A–F, Stack mix and Output. Max also has six letter banks and Timing. The [optional display lab](Push%20Display%20Lab/README.md) targets Live 13 and Push 2 or 3. |
| Other DAWs | Install **Openata FX Stack.clap** or the complete VST3 bundle. | [Metal rack and Classic](../../Technical/stack/README.md) in the same editor. Optional letter pages for CLAP remote controls. |

![Actual native editor with all six pedals](../../Technical/stack/editor.png)

## A one-minute check

Start quiet. In **Two clocks**, C and D are independent echoes. Move D before C and change Wet D. Listen for the difference. Turn a pedal's Wet down to keep its echo running, or turn it off to clear its history. **Blank canvas** disables everything. For mapped pressure try **Pad play**, with all six blends at 10%.

The [seven Racks](Racks) require the **separate** Stack VST3. The 54-tool bundle can stay installed. Native and Max instances recall independently. Loading both on one track processes the signal twice. [Portable presets](Presets) carry settings between the editions through the [conversion tool](../../Technical/tools/openata_racks/README.md#fx-stack). They are editable JSON files. Live loads the resulting Rack or frozen device.

Use [the Live session checklist](LIVE_SESSION.md) before relying on this build. The automated tests used packaged Linux plug-ins, exported states, simulated Max processing and a simulated controller display. The Windows binaries were cross-compiled. Actual Live, Max, Push, standalone hardware and other commercial DAWs still need confirmation.
