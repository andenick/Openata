# Testing

```sh
cargo test --workspace                       # everything
Technical/scripts/ct.sh ct-keel              # one crate, short output
python3 Technical/scripts/bundle.py          # Outputs/plugins/CommonTone.clap and .vst3
Technical/scripts/validate.sh [tools dir]    # clap-validator and pluginval (Linux)
python3 Technical/m4l/build.py --test        # Max for Live devices
```

`validate.sh` looks for the two programs in `~/.cache/common-tone-tools`:

- `clap-validator`: `cargo install --git https://github.com/free-audio/clap-validator --tag 0.4.1 --locked`
- `pluginval`: https://github.com/Tracktion/pluginval/releases (used version: 1.0.4)

## Layers

1. **Core**: parameters, undo, lock-free queues, chunking (`ct-core`).
2. **DSP library**: each building block against its theory (`ct-dsp/tests/measurements`).
3. **Every plugin**: the battery in `ct-test` checks metadata, every preset, four sample rates, 60 rounds of random settings and block sizes, bad input, reset, repeatability, allocations, load, both colour schemes, dragging and undo.
4. **Each plugin's claim**: measured in its own `tests/`, listed in its `NOTES.md`.
5. **Formats**: independent validators on the finished bundles.
6. **Agents**: conversations with the bridge over a real socket (`ct-bridge/tests`, `ct-agent/tests`).
7. **Live, Push, ears**: by hand, `LIVE_CHECKLIST.md`.
