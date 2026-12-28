# Openata Live test kit

Use a short extraction path. This kit includes the Windows x64 plug-ins, seven Live Racks, the standard Max effect, Effect Pads, a separate Push screen experiment and offline checks. The binaries are unsigned previews. Back up any Set you want to keep.

**Fastest test** · In a disposable Set drag [Openata FX Stack.amxd](Outputs/Openata%20Extras/FX%20Stack/Openata%20FX%20Stack.amxd) onto an audio track in Live 12.2 or later with Max 9. No installer is needed for this route. Follow the [session checklist](Outputs/Openata%20FX%20Stack/LIVE_SESSION.md). Start quietly. Use the standard device before testing the display.

**Open the full editor** · On the Max device click **Expand** below the clock. See the [large view](Outputs/Openata%20Extras/FX%20Stack/Expanded.svg). In a VST3 Rack, reveal the devices and click the wrench on the plug-in to show its floating window. The Rack macros stay available in Live.

For sample timing tests, use WAV. If the only source is MP3, decode a copy to PCM with a decoder that reads delay and padding information. Check its first and last transients against a known reference. A fixed offset correction can misalign files made with another encoder.

## Windows native insert

In Live, check **Settings > Plug-Ins** for the VST3 folders already in use. Live may skip the installer’s default folder, `%LOCALAPPDATA%\Programs\Common\VST3`. To use an existing scanned folder, add `--vst3-dir "path to your folder"` to each `install.py` command, including `verify` and `remove`. Keep one copy of each bundle across scanned folders.

Close Live. With Python 3.10 or later, run these commands from the extracted folder.

```bat
py -3 verify_kit.py
py -3 "Windows/Openata FX Stack/install.py" install
py -3 "Windows/Openata FX Stack/install.py" verify
```

The optional 54 tools use a separate installer in `Windows/Openata` with the same folder options. Both installers manage VST3 and CLAP by default. To remove both managed formats of a package, close Live and run its installer with `remove` in place of `install`. For a manual VST3-only installation, copy the complete **Openata FX Stack.vst3** folder into a folder Live scans.

`verify` checks the installed files. Reopen Live, rescan VST3 and confirm **Openata FX Stack** appears under Plug-Ins. Load **FX Stack - Two clocks.adg** from Outputs/Openata FX Stack/Racks.

## What to test next

- [FX Stack on desktop and controllers](Outputs/Openata%20FX%20Stack/README.md) includes [the Max strip](Outputs/Openata%20Extras/FX%20Stack/Pedals.svg), the [native editor](Technical/stack/editor.png) and an [experimental screen](Outputs/Openata%20FX%20Stack/Push%20Display%20Lab/README.md).
- [Effect Pads](Outputs/Openata%20Extras/Effect%20Pads/README.md) can control individual Wet macros. Use **Pad play** first.
- **Mute hardware monitors and headphones before playing any file in Bounce.** The [bounce test](Bounce/BOUNCE.md) uses a synthetic sweep with a short DC step. Only Sweep.wav is input. The two other WAVs are offline references.
- The [robot guide](Technical/checks/live_robot/README.md#fx-stack-session) covers automated checks. Nothing installs the robot automatically. Leave the Push control surface assignment alone.
- Fallback contains a second build of the Max effect with a fixed memory reservation. Only use it on a computer if Max rejects the standard delay declaration. Keep it outside Live's library until needed.
- Write observations in **Session.csv**. Keep the first failing Set and any Max Console or plug-in error. Close Live before changing the native installations.

The frozen Max effect and the Two clocks VST3 Rack passed initial stereo playback and Wet D automation checks in Live 12.4.7 on Windows. All seven Windows Rack presets passed offline state checks. Listening, controller checks and playback of the other six Racks are pending.
