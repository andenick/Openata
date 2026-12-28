# Openata Live test kit

Use a short extraction path. This kit includes the Windows x64 plug-ins, seven Live Racks, the standard Max effect, Effect Pads, a separate Push screen experiment and offline checks. The binaries are unsigned previews. Back up any Set you want to keep.

**Fastest test** · In a disposable Set drag [Openata FX Stack.amxd](Outputs/Openata%20Extras/FX%20Stack/Openata%20FX%20Stack.amxd) onto an audio track in Live 12.2 or later with Max 9. No installer is needed for this route. Follow the [session checklist](Outputs/Openata%20FX%20Stack/LIVE_SESSION.md). Start quietly. Use the standard device before testing the display.

## Windows native insert

Close Live. With Python 3.10 or later, run these commands from the extracted folder.

```bat
py -3 verify_kit.py
py -3 "Windows/Openata FX Stack/install.py" install
py -3 "Windows/Openata FX Stack/install.py" verify
```

Alternatively, copy the complete **Openata FX Stack.vst3** folder into your user VST3 location. Reopen Live and rescan VST3. Load **FX Stack - Two clocks.adg** from Outputs/Openata FX Stack/Racks. The other 54 tools have their own installer in Windows/Openata and are optional. Use `remove` in place of `install` to remove an installer-managed package while Live is closed.

## What to test next

- [FX Stack on desktop and controllers](Outputs/Openata%20FX%20Stack/README.md) includes [the Max strip](Outputs/Openata%20Extras/FX%20Stack/Pedals.svg), the [native editor](Technical/stack/editor.png) and an [experimental screen](Outputs/Openata%20FX%20Stack/Push%20Display%20Lab/README.md).
- [Effect Pads](Outputs/Openata%20Extras/Effect%20Pads/README.md) can control individual Wet macros. Use **Pad play** first.
- **Mute hardware monitors and headphones before playing any file in Bounce.** The [bounce test](Bounce/BOUNCE.md) uses a synthetic sweep with a short DC step. Only Sweep.wav is input. The two other WAVs are offline references.
- The [robot guide](Technical/checks/live_robot/README.md#fx-stack-session) covers automated checks. Nothing installs the robot automatically. Leave the Push control surface assignment alone.
- Fallback contains a second build of the Max effect with a fixed memory reservation. Only use it on a computer if Max rejects the standard delay declaration. Keep it outside Live's library until needed.
- Write observations in **Session.csv**. Keep the first failing Set and any Max Console or plug-in error. Close Live before changing the native installations.

The Windows exports were inspected after cross-compilation. The actual plug-in host tests ran on Linux. The Max and Push tests used simulations. Live and controller acceptance are pending.
