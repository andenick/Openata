# Notices

Common Tone's own code is licensed under MIT or Apache-2.0, at your choice.

## Included with the plugins

| What | Where | Licence |
|---|---|---|
| Atkinson Hyperlegible Next and Mono, Braille Institute of America | `Technical/crates/ct-ui/fonts` | SIL Open Font License 1.1 (`OFL.txt` beside them) |
| Filter coefficients published in jpcima/bbd-delay-experimental | `Technical/plugins/sway/src/bucket.rs` | Boost Software License 1.0 |

The binaries link Rust libraries, all under permissive licences. `Cargo.lock` names every one with its version. The largest are clack (MIT or Apache-2.0), clap-wrapper (MIT), egui (MIT or Apache-2.0), baseview (MIT or Apache-2.0) and realfft/rustfft (MIT or Apache-2.0).

## Included with Common Tone Camera

The hand models come from Google's MediaPipe and are described in `Technical/crates/ct-camera/assets/README.md`.

## Learned from

The layout of Live's Rack and preset files was learned from four projects under the MIT licence: fxp2adg (Mateusz Kowalczyk), shaperbox3-fst-adg-converter (mamafosho), ableton-vst-presets (Yan White) and ableton-inspector (Owen Bush). None of their files is included. Links are in `Technical/docs/LOADER.md`.

## Names

Ableton, Live and Push are trademarks of Ableton AG. Max is a trademark of Cycling '74. VST is a trademark of Steinberg Media Technologies GmbH. Apollo is a trademark of Universal Audio. Native Instruments, Komplete, Kontakt, Massive, Reaktor, Maschine, Guitar Rig, iZotope, Ozone, RX, Neutron, Nectar, Trash and Brainworx are trademarks of their owners. They are named only in the research and in `Technical/docs/COVERAGE.md`, to say what kind of job a tool of ours does. Nothing of theirs is included, and Openata is independent of all of them.
