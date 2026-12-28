# Common Tone

A free, open-source suite of effects, instruments and MIDI tools for Ableton Live 12 and 13, Push 3 and any host that loads CLAP, VST3 or Audio Units. Every device has a drawn, colour-coded window and is meant to be operable by AI agents as well as by hand.

**Status: early and unfinished. Nothing here has been opened in Ableton Live, Max or on a Push yet.**

| Part | State |
|---|---|
| Core, interface, CLAP and VST3 wrapper | Works on Linux; `clap-validator` and `pluginval` passed with the first plugin loaded, not yet repeated with all of them |
| Movement: LFOs, steps, recorded moves, touch and camera, built into every plugin | Works in tests and pictures |
| Shared DSP library | Done, measured, 109 tests |
| Effects | All 41 built and passing their tests, including slowest-block and movement checks. A performance review is under way |
| Instruments | All 29 written, in the suite and through the full tests with their built-in presets. Two draft presets (Vowel, Reed) are still too loud. Nobody has listened to them yet |
| Presets | Essentials in every finished plugin; larger grouped collections are drafts being measured |
| Kits: presets of several plugins that belong together | 28 written, see [KITS.md](Technical/docs/KITS.md). 24 balanced; 4 wait for one instrument |
| Common Tone Camera: hands as controllers | Being built. Never tried with a real camera |
| Max for Live | 45 devices built and tested in our own simulator, never opened in Max. Shared faults are being fixed |
| Agent access | Server, `common-tone` program and guide work in tests; not connected to the plugins yet |
| macOS, Windows, Audio Units | Build workflow written, never run |

## Where things are

- `Inputs/research`: the research the design rests on, with sources
- `Technical/crates`: shared code. `Technical/plugins`: one folder per plugin. `Technical/m4l`: Max for Live devices
- `Technical/docs`: [decisions](Technical/docs/DECISIONS.md), [roster](Technical/docs/ROSTER.md), [testing](Technical/docs/TESTING.md), [checks that need real software](Technical/docs/LIVE_CHECKLIST.md), [how to write a plugin](Technical/docs/PLUGIN_GUIDE.md), [how to write presets](Technical/docs/PRESET_GUIDE.md), [Windows, Apollo and Push](Technical/docs/SETUP_WINDOWS_APOLLO_PUSH.md)
- `Outputs`: Max for Live devices and screenshots

## Build

```sh
python3 Technical/scripts/bundle.py    # Outputs/plugins/CommonTone.clap and CommonTone.vst3
python3 Technical/scripts/install.py   # copies them to your plugin folders
```

Needs a current stable Rust. On Linux also the X11, XCB and OpenGL development packages.

## Licence

MIT or Apache 2.0, whichever you prefer. The Atkinson Hyperlegible fonts are under the SIL Open Font License.
