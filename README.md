# Common Tone

A free, open-source suite of effects, instruments and MIDI tools for Ableton Live 12 and 13, Push 3 and any host that loads CLAP, VST3 or Audio Units. Every device has a drawn, colour-coded window and is meant to be operable by AI agents as well as by hand.

**Status: early and unfinished. Nothing here has been opened in Ableton Live, Max or on a Push yet.**

| Part | State |
|---|---|
| Core, interface, CLAP and VST3 wrapper | Works on Linux; `clap-validator` and `pluginval` passed with the first plugin loaded, not yet repeated with all of them |
| Movement: LFOs, steps, recorded moves, touch and camera, built into every plugin | Works in tests and pictures |
| Shared DSP library | Done, measured, 109 tests |
| Effects | All 41 built and passing their tests, including slowest-block and movement checks. A performance review is under way |
| Instruments | All 29 written and in the suite. A new test presses four pads as hard as they go; the faults it finds are being fixed. Nobody has listened to them yet |
| Presets | Grouped collections for all 70 plugins, about 1,700 presets, chosen by measurement. Known weak spots are in [KNOWN_FAULTS.md](Technical/docs/KNOWN_FAULTS.md) |
| Kits: presets of several plugins that belong together | 28 written, see [KITS.md](Technical/docs/KITS.md). All balanced, none clips |
| Common Tone Camera: hands as controllers | Built. Follows two hands in photographs and drawn test pictures; 40 tests. Never tried with a real camera, on Windows or on macOS |
| Max for Live | 47 devices built and tested in our own simulator (more than 1,000 tests), among them a drum kit and an electric piano for Push on its own, never opened in Max or Live |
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
