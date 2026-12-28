# Openata Racks for Live 12

Install the Openata VST3 first. Open the [Rack library](../../../Outputs/Openata%20Racks) in Live's browser. The four folders contain 16 starting tools, 16 more instruments, 77 named sounds and 16 effect chains. The 66 Instrument Racks have MPE enabled. The 59 Audio Effect Racks use ordinary stereo chains.

These files have passed automated checks against the Linux VST3. They still need a test in Live and on Push. Try Phase Synth, play a chord and press one pad. Check that only its note changes. Turn the first and last knobs on both pages. Save, close and reopen the Set, then change modes and check that old Rack values do not overwrite the new controls. In Many Players, turn Push and check that both the doubler and chorus respond.

## Generate and verify

Run from the workspace root with the native build environment ready, Cargo dependencies cached, Python 3.10 or later and a writable temporary directory.

```sh
catalogue=$(mktemp)
cargo run --locked --offline -p openata --example export > "$catalogue"
python3 -B Technical/tools/openata_racks/generate.py "$catalogue"
python3 -B Technical/tools/openata_racks/generate.py "$catalogue" --check
python3 -B Technical/tools/openata_racks/test_racks.py
```

The optional Linux host test needs a matching built VST3 bundle and a C++17 compiler. It loads every component by the class ID in the Rack, checks the host parameter IDs at their given indices, restores the state from the XML and compares the returned knob positions at native precision.

```sh
python3 -B Technical/tools/openata_racks/verify_host.py target/Openata/Openata.vst3
```

Add `--all` to check the Rack library, the kit tracks and one newly imported Sampler Rack. This also checks the embedded recording byte for byte and needs Node 22 or newer. The probe loads each VST3 component directly. Test the Rack wiring itself in Live.

## Kits

Use the same catalogue to generate the [28 kits](../../../Outputs/Openata%20Kits/README.md). Each track gets one Rack. Instrument Racks enable MPE on the first device. Effects follow in signal order, with the chain gain set to the original track level. Each kit includes its own setup guide and a JSON file containing the exact source identifiers, plug-in states and routing instructions.

```sh
python3 -B Technical/tools/openata_racks/kits.py "$catalogue"
python3 -B Technical/tools/openata_racks/kits.py "$catalogue" --check
python3 -B Technical/tools/openata_racks/verify_host.py target/Openata/Openata.vst3 --folder "Outputs/Openata Kits"
```

The kit exporter matches the original slug and preset title together. It rejects missing or ambiguous origins, checks modes and instrument placement, compares macro defaults and chain gains with the plan, then restores every state in the native engine. The check command also compares the complete files on disk.

The generator reads two committed frames produced by [ct-loader](../../crates/ct-loader/src/rack.rs), Club kick and Kick harmonics. It replaces their names, annotations, mappings, plug-in identities and states. Each gzip file carries one Live 12 XML document. The generator unpacks each document and sends the decoded states through the native recall path before writing any files. The independent tests compare mappings against [ids.lock](../../native/ids.lock) and the planned tools, modes, sounds and stage order in [tools.json](../../docs/tools.json).

## Mapping choices

- The first eight macros use the first tool page or the named Rack's mode-specific controls. A reversed target gets a reversed mapping range. Macro defaults recall the starting sound. Mode 990 stays off all macros.
- Instrument macros 9–16 use Touch. Step Synth exposes four Touch knobs. The other four places control Sequencer, Rate, Length and Level. Its third host page holds pitch steps.
- [chains.json](chains.json) expresses each stage's settings in the engine's plain units. Each mapped setting gives the macro name and two endpoints. Macro starts are percentages. [resolve.rs](resolve.rs) converts both endpoints through the actual engine's control curve and handles reversed and mode-dependent slots.
- The twelve film chains follow [report 31](../../../Inputs/research/31_film_sound_and_layered_effects.md) and the [Multi FX brief](../../docs/briefs/multi_effect.md). The four everyday chains use new starting settings. Drum Bus, Bass Bus and Track Finish leave Space free. All sixteen need listening checks.
- Mix operates the wet controls of the stages named in the Rack annotation. Parallel dry branches await a Live latency test. In Fuzz Wall, Dirt controls drive intensity, leaving the drive blend for Mix.
- The five dedicated Drum Racks still need a hand-saved Live Drum Rack as a template, as described in [section 6.1](../../docs/REBUILD.md#61-racks-the-way-in-on-a-push). Drum Kit, Hand Drums, Sample Slicer and FM Bass & Drums currently load as ordinary instruments. A Drum Rack for Drum Kit Lite also needs a Max device reference saved by Live.

## FX Stack

The separate [Stack library](../../../Outputs/Openata%20FX%20Stack/README.md) comes from the compiled insert. Regenerate the catalogue into a scratch file and compare it before rebuilding. The Rack exporter refuses to overwrite a different file. Use `factory --out NEW_DIR` when intentionally changing the factory bank.

```sh
cargo run --locked -p openata-stack --example stack_catalogue > target/stack-current.json
cmp target/stack-current.json Technical/stack/catalogue.json
python3 -B Technical/tools/openata_racks/stack.py factory --check
python3 -B Technical/tools/openata_racks/verify_host.py "target/Openata FX Stack/Openata FX Stack.vst3" --folder "Outputs/Openata FX Stack/Racks"
```

For a custom chain, copy a portable preset and change its name. Keep each of A–F once in `order`. Use the exact effect names from the catalogue, boolean `on`, 0–1 for both controls and blends, and −36 to +6 for `output_db`. The converter accepts a portable file or an unmodulated native user preset. It rejects unknown fields, unsupported versions, inconsistent native positions and duplicate keys. The destination must be new.

```sh
python3 Technical/tools/openata_racks/stack.py convert MyChain.json rack "My Chain.adg"
python3 Technical/tools/openata_racks/stack.py convert MyChain.json native "My Chain.json"
python3 Technical/tools/openata_racks/stack.py convert "My Chain.json" portable Copy.json
python3 Technical/tools/openata_racks/stack.py convert MyChain.json max Bank.json
python3 Technical/m4l/extras/fx_stack/build.py --presets Bank.json --out "My Max Build"
```

The first command produces a Live Audio Effect Rack. Put native JSON in the plug-in's user preset folder, `Common Tone/Presets/fx-stack` under the user's application data or configuration folder. With a custom `COMMON_TONE_HOME`, start at that folder and use `Presets/fx-stack`. The last two commands add the new sound to a separate Max build. Live cannot import the JSON by itself. Movement, automation, project clocks, held notes, remote assignments and audio histories stay with the originating project. A state containing Movement must be saved as a separate static copy before conversion.
