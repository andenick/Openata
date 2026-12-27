# Common Tone

A free, open-source suite of effects, instruments and MIDI tools for Ableton Live 12 and 13, Push 3 and any host that loads CLAP, VST3 or Audio Units. Every device has a drawn, colour-coded window and is meant to be operable by AI agents as well as by hand.

**Status: early and unfinished. Nothing here has been opened in Ableton Live, Max or on a Push yet.**

| Part | State |
|---|---|
| Core, interface, CLAP and VST3 wrapper | Works on Linux; passes `clap-validator` and `pluginval` with the first plugin loaded |
| Shared DSP library | Done, measured, 109 tests |
| Plugins | Keel and Thud finished. 40 effects are being built and may not compile. 21 instruments are planned |
| Max for Live | Ebb, Spokes and Pocket built and simulated. 38 more devices are being built |
| Agent access | Being built |
| macOS, Windows, Audio Units | Build workflow written, never run |

## Where things are

- `Inputs/research`: the research the design rests on, with sources
- `Technical/crates`: shared code. `Technical/plugins`: one folder per plugin. `Technical/m4l`: Max for Live devices
- `Technical/docs`: [decisions](Technical/docs/DECISIONS.md), [roster](Technical/docs/ROSTER.md), [testing](Technical/docs/TESTING.md), [checks that need real software](Technical/docs/LIVE_CHECKLIST.md), [how to write a plugin](Technical/docs/PLUGIN_GUIDE.md)
- `Outputs`: Max for Live devices and screenshots

## Build

```sh
python3 Technical/scripts/bundle.py    # Outputs/plugins/CommonTone.clap and CommonTone.vst3
python3 Technical/scripts/install.py   # copies them to your plugin folders
```

Needs a current stable Rust. On Linux also the X11, XCB and OpenGL development packages.

## Licence

MIT or Apache 2.0, whichever you prefer. The Atkinson Hyperlegible fonts are under the SIL Open Font License.
