# Openata

A free, open-source suite of effects, instruments and MIDI tools for Ableton Live 12 and 13, Push 3 and any host that loads CLAP, VST3 or Audio Units. Every device has a drawn, colour-coded window and is meant to be operable by AI agents as well as by hand.

**Early preview.** The frozen Max effect and the Two clocks VST3 Rack passed initial stereo playback and automation checks in Live 12.4.7 on Windows. See the [FX Stack test notes](Outputs/Openata%20FX%20Stack/README.md). Listening tests, Push and the wider suite still need verification.

The [54-tool native preview](Technical/docs/NATIVE_PREVIEW.md) contains CLAP and VST3 builds with their own identities. Keep Common Tone installed for old projects. See the [installation guide](Technical/native/README.md).

- Stack up to six effects in one window with the optional [Openata FX Stack](Technical/stack/README.md). Drag six metal pedals, repeat any of nine effects and keep automation attached to each letter. [See the editor](Technical/stack/editor.png), [open seven Live Racks](Outputs/Openata%20FX%20Stack/README.md), or [try the frozen Max effect and Push banks](Outputs/Openata%20Extras/FX%20Stack/README.md). [Start the hardware checks](Outputs/Openata%20FX%20Stack/LIVE_SESSION.md).
- Play the [45 Openata Max devices](Outputs/Openata%20Max/README.md) or keep the [original 48](Technical/docs/ROSTER_M4L.md).
- Try [Song Key](Outputs/Openata%20Extras/Song%20Key/README.md) for scale changes or [Effect Pads](Outputs/Openata%20Extras/Effect%20Pads/README.md) for pressure and slide control of 16 pads.
- Choose a [drum layout](Outputs/Openata%20Drum%20Maps/README.md) with printable pad cards and REAPER note names.
- Use the [125 Racks](Technical/tools/openata_racks/README.md) with Openata VST3. The [28 kits](Outputs/Openata%20Kits/README.md) include 111 track Racks and setup instructions.
- Drop a WAV into [Openata Sample Import](Outputs/Openata%20Sample%20Import.html) to make a Sampler Rack with embedded audio or an SFZ for another player. Map the whole keyboard, cue points or 4–64 equal slices to pads.
- Browse [Openata Studio](Outputs/Openata%20Studio.html) for 2,337 sound recipes, 324 rhythm references, per-drum timing and velocity editing, and MIDI file export.

## Timing in your DAW

The sample rate and audio buffer follow the host. Change them in the host’s audio preferences. Installation leaves the existing settings intact.

- **Native instruments and effects** follow host tempo and meter by default. Click the clock at the lower right to see audio settings or choose a local BPM and meter for one instance. See [the native guide](Technical/native/README.md#host-audio-and-clock).
- **Max for Live** devices with a [Timing bank](Technical/m4l/OPENATA_MAX.md#timing) start on Follow Live. MIDI Tools with a Meter menu follow clip or Set timing by default.
- **Offline Studio** follows an imported file’s tempo and time signatures. [Manual reference settings](Technical/tools/studio/README.md) leave its original events in the exported MIDI.

## Earlier Common Tone baseline

The following table records the original suite. For the current preview, see the [implementation checkpoint](Technical/docs/NATIVE_PREVIEW.md).

| Part | State |
|---|---|
| Core, interface, CLAP and VST3 wrapper | Works on Linux. `clap-validator` finds 55 failures in 2,597 checks, most of them values that change in their last digits when saved. Bends and pressure per note arrive in all instruments in our own VST3 test host |
| Movement: LFOs, steps, recorded moves, touch and camera, built into every plugin | Works in tests and pictures |
| Effects | All 41 built. Reviewed for speed: [PERFORMANCE.md](Technical/docs/PERFORMANCE.md) |
| Instruments | All 29 built, repaired after a test that presses and slides every preset as hard as it goes. 408 tests |
| Presets | 2,277 for the 70 plugins, chosen by measurement. Weak spots are in [KNOWN_FAULTS.md](Technical/docs/KNOWN_FAULTS.md) |
| Kits: presets of several plugins that belong together | 28, see [KITS.md](Technical/docs/KITS.md) |
| Installers and Common Tone Loader, a window that checks the setup and puts sounds into Live's library | Built. Installing and removing works on Linux. The Windows setup ran only under Wine, the macOS package never ran. See [INSTALL.md](Technical/docs/INSTALL.md) and [LOADER.md](Technical/docs/LOADER.md) |
| Common Tone Camera: hands as controllers | Built. Follows two hands in photographs and drawn test pictures. Never tried with a real camera |
| Max for Live | [48 devices](Technical/docs/ROSTER_M4L.md), including 10 Lite instruments. [Synth Lite](Outputs/max_for_live/Instruments/Synth%20Lite.amxd) has 24 voices and per-note expression. [Checks in Live and on Push](Technical/m4l/LIVE_TEST_CHECKLIST.md) are pending |
| Agent access | The `common-tone` program sets controls and loads presets in running plugins, tested on Linux: [AGENTS_GUIDE.md](Technical/docs/AGENTS_GUIDE.md) |
| macOS, Windows, Audio Units on GitHub's computers | Workflow written, never run |

## Openata Studio

Open [Openata Studio.html](Outputs/Openata%20Studio.html) in a desktop browser for a searchable preset catalogue and rhythm library. Shape velocity, pin the kick, swing the hi-hat, inspect shared channel pressure, compare two meters, check a grid for Live 13 and save a copy for any host that imports Standard MIDI Files. The editor runs offline. Only opening a source link requires the web.

Inspect the timing of an imported performance by drum role and subdivision. The 60 new sound recipes also show measured loudness and true peaks for two inputs. Check [the test signals](Technical/docs/NATIVE_PREVIEW.md#measured-levels) before comparing them.

See [what to build next](Technical/docs/STUDIO_PLAN.md) and [the per-plugin backlog](Technical/docs/MIGRATION_BACKLOG.md). Regenerate the offline page with `python3 Technical/tools/studio/build.py`.

## Where things are

- `Inputs/research`: the research the design rests on, with sources
- `Technical/crates`: shared code. `Technical/plugins`: one folder per plugin. `Technical/m4l`: Max for Live devices. `Technical/packaging`: installers. `Technical/checks`: programs that test in a real Live
- `Technical/docs`: [decisions](Technical/docs/DECISIONS.md), [roster](Technical/docs/ROSTER.md), [testing](Technical/docs/TESTING.md), [checks that need real software](Technical/docs/LIVE_CHECKLIST.md), [plan for the first day with Live](Technical/docs/LIVE_DAY.md), [how to write a plugin](Technical/docs/PLUGIN_GUIDE.md), [how to write presets](Technical/docs/PRESET_GUIDE.md), [Windows, Apollo and Push](Technical/docs/SETUP_WINDOWS_APOLLO_PUSH.md)
- `Outputs`: Max for Live devices, Racks for Live's library, measurements and screenshots

## Build the preview

```sh
python3 Technical/scripts/openata.py --test
python3 Technical/m4l/openata.py --test
python3 Technical/tools/studio/build.py
python3 Technical/tools/sample_import/build.py
```

## Build the earlier suite

```sh
python3 Technical/scripts/bundle.py    # Outputs/plugins/CommonTone.clap and CommonTone.vst3
python3 Technical/scripts/install.py   # copies them to your plugin folders
```

Needs a current stable Rust. On Linux also the X11, XCB and OpenGL development packages.

## Licence

MIT or Apache 2.0, whichever you prefer. The Atkinson Hyperlegible fonts are under the SIL Open Font License.
