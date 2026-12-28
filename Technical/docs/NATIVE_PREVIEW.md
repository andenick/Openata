# Openata implementation checkpoint

The 54-tool preview can run alongside Common Tone. Choose the Openata VST3 for the supplied Live Racks. See [installation and playing](../native/README.md), [Max devices](../../Outputs/Openata%20Max/README.md), [Rack mappings](../tools/openata_racks/README.md) and [kits](../../Outputs/Openata%20Kits/README.md).

## What is in the build

| Area | Implementation and checks |
|---|---|
| Native library | 26 instruments, 28 effects. `tools.json` connects the original 70 engines and 1,573 parameters to the new tools. The 1,681 host controls have an [ID and menu lock](../native/ids.lock). The window also exposes additional settings. |
| Modes | Preallocated children, 30 ms transitions in the original multimode tools, independent knob banks, shared Reverb Mix, mode-first processing for simultaneous automation and a reserved Mode ID of 990. Inactive controls are labelled. Switching some effects requires a host latency update. |
| Instruments | The shared chord player keeps note ownership through changes, with delayed attacks, voicings, touch curves and channel monitoring. Sampler and FM Bass & Drums have their own voice players. Layer Synth combines four parts. |
| Effects | EQ, Utility and Guitar FX chain existing processors or stages. Extra inserts default to bypass on Guitar FX. Multi FX has 12 selectable performance effects. |
| Recall | 2,277 source sounds, 60 new candidates and 15 starting settings. The new bank carries exact normalised positions and translated modulation destinations. The source render comparison includes all 169 chain presets. |
| Live | 125 Racks including 16 chains. Another 111 track Racks cover 217 plugin instances in 28 kits. Wire sends and sidechains as described in each kit. |
| Max | 45 new builds cover 48 sources. Chords, Bassline and Variation each combine two sources. The original 48 builds remain available for existing projects. |
| Extras | [Song Key](../../Outputs/Openata%20Extras/Song%20Key/README.md) follows Live or shares a manual scale with other instances. It snaps incoming notes independently of each instrument’s chord settings. [Effect Pads](../../Outputs/Openata%20Extras/Effect%20Pads/README.md) maps pressure and slide to 32 session-only targets with latch and return. Both are separate Max MIDI effects. |
| Drum maps | [Five layouts](../../Outputs/Openata%20Drum%20Maps/README.md) include printable pad cards, exact note assignments, instrument settings, REAPER labels and JSON. |
| Studio | 2,337 named sound recipes and 324 rhythm references. Edit drum roles, pin a row, swing individual drums, move attacks and releases together, compare two meters, inspect shared channel gestures and save versioned settings. Zero Mix preserves the original MIDI bytes. |

## Reproduce the checks

Use stable Rust, a C++17 compiler, Python 3.10 or newer and Node 22 or newer. Linux build packages and the macOS and Windows jobs are in [the workflow](../../.github/workflows/openata.yml). The packaging command uses the repaired CLAP wrapper. Run from the repository root.

```sh
python3 Technical/scripts/openata.py --test
python3 Technical/native/test_install.py
python3 Technical/m4l/openata.py --test
python3 Technical/m4l/extras/effect_pads/build.py --test
python3 Technical/m4l/extras/song_key/build.py
node --test --test-isolation=none Technical/m4l/extras/song_key/song_key.test.mjs
python3 Technical/tools/drum_maps/build.py --check
python3 -m unittest discover -s Technical/tools/drum_maps
python3 Technical/tools/studio/build.py
python3 Technical/tools/studio/audit.py
node Technical/tools/studio/midi.test.cjs
node Technical/tools/studio/groove.test.cjs
python3 Technical/docs/evidence/rebuild/scripts/check2.py --test
```

For Linux hosts and the slower audio comparison use the following commands. The Python script also supports `--dev` for a local optimized debug build. Changing the profile requires the same flag on subsequent packaging commands.

```sh
python3 Technical/scripts/openata.py --skip-build --probe
export CLAP_WRAPPER_CPP_DIR="$PWD/target/clap-wrapper-mended"
sh Technical/tools/vst3_mpe_host/run.sh "$PWD/target/Openata/Openata.vst3" --all
cargo test --locked -p openata --profile tools --lib -- --include-ignored --test-threads 1
cargo run --locked -p openata --example views
python3 Technical/packaging/tests/needs.py target/Openata
```

The comparison renders 4,096 samples per channel at 48 kHz, checks latency, and uses a maximum absolute difference of 0.00001. It tests the remapping against the repaired source engines from the same checkout. It cannot detect a fault common to both. The short signal also misses some slow attacks, delayed events and long releases. Compare a long passage at matched loudness before relying on a patch.

## Next acceptance work

- Run [the real Live and Push session](LIVE_DAY.md). On Live 13, duplicate a Step Sequencer clip and convert that copy to MIDI Notes before using note transformations. The new Max build declines explicit unknown clip types. Numeric values need beta verification.
- Test the Windows build in Live and another host. Verify Push encoders, per-pad expression, MPE flags after Rack recall, screen scaling, saves, uninstall and rollback. macOS packaging is available in CI. Signing, notarisation and distribution are pending.
- Retain the original plugins for existing projects. Newly generated Racks use new component IDs. The current exports are VST3 and CLAP. The old AU path still belongs to Common Tone.
- Supply a Live-saved Drum Rack before generating the five dedicated Drum Rack layouts. Test the chain macros and parallel dry paths in Live. Test Effect Pads return ramps and Song Key reconnection across Set loads in Live. Native in-key chords currently use C major.
- The preview prepares multiple children up front. Measure memory, switch CPU, latency changes and sustained pedal behavior under load. Movement settings are shared at the tool level. Some tools keep the original engines' polyphony. The full voice-pool redesign, per-project Sampler media and unique visualizations for each sound engine remain open.
- Review the [historical evaluation](MIGRATION_BACKLOG.md) and repeat the measured cases. The 60 extra sounds need blind evaluation, player feedback and loudness checks. The changes to Places and the new 50 ms low-range tracking latency in Harmony particularly need listening.
