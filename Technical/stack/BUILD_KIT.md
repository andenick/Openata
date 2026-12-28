# Build the Windows Live test kit

The [kit](live_kit.py) packages the two independent x64 Windows releases, seven Audio Effect Racks, standard Max effect, Push display experiment, Effect Pads, a diagnostic delay variant and three synthetic WAV files. The optional robot and script are inert until launched. The kit contains no Set or external plug-in. It needs Python 3.10+, Node 24 and the normal Rust build tools to assemble.

Run from the repository root after building the native packages on Windows. The output ZIP and reference directory should be new. Replace the two package paths for cross-compiled builds.

```sh
cargo run --locked -p openata-stack --example stack_reference -- target/stack-reference
python Technical/m4l/extras/fx_stack/build.py --check --test
python Technical/m4l/extras/fx_stack/push_display/build.py --check
node Technical/m4l/extras/fx_stack/push_display/test.mjs
python Technical/m4l/extras/fx_stack/build.py --literal-delay --test --out target/literal
python Technical/stack/live_kit.py --suite target/Openata --stack "target/Openata FX Stack" --reference target/stack-reference --fallback target/literal --out target/Openata-Live-Test-Kit.zip
```

The packager validates the native manifests before archiving, checks archive integrity, extracts to a temporary folder and checks SHA-256 for each included file except the digest list and editable session log. The [start page](START_HERE.md) and [verification script](verify_kit.py) are copied to the root of the extracted kit. Paths in the start page refer to that location. Keep the extracted kit separate from working copies of plug-ins.
