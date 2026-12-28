# FX Stack processor stress test

The offline Rust engine produced **bit-identical stereo on every replay**, with zero processing allocations and zero nonfinite resets. The timing runs did show late buffers, especially at 96 kHz with 64 frames. Verify this setting on the intended audio computer before using it on stage.

## Reproduce

From the repository root, use the native build environment and cached dependencies.

```sh
cargo test --locked --offline -p openata-stack --example stack_stress
cargo run --locked --offline -p openata-stack --example stack_stress
cargo run --locked --offline -p openata-stack --example stack_stress -- --perf
```

[The example](examples/stack_stress.rs) emits one JSON line per case and a combined summary. It runs all seven factory sounds and nine more chains with six copies of the same effect. The default covers 44.1, 48 and 96 kHz at 64, 256, 1024 and changing block lengths. The changing sequence repeats 37, 127, 513, 64, 255, 1024 and 91 frames.

Each two-second cycle starts with independent sweeps and impulses. After 800 ms the test changes signal order, undoes and redoes the move, changes tempo and meter, then updates controls and routing every 2 ms for 200 ms. It stops playback, recalls another sound under a local 7/8 clock, resumes the host clock, restores the project and checks the tail. Each replay resets the running engine. The comparison checks every sample against the same case and block sequence.

A separate test feeds two impulses to six fully wet delays capped at four seconds each. The first stereo impulse returns exactly at frame 1,152,000 at 48 kHz. A reset while the second impulse is still in the chain leaves the next 24 seconds silent. This check also exercises the idle path. Its buffers are excluded from the timing figures.

## Observations on the shared Linux x86-64 computer

The runs used Rust 1.101.0 and the workspace's optimized development profile. The timer covers engine processing. State preparation, host calls, the editor and audio driver are outside the measurement. Split calls share the original host buffer deadline. The final partial buffer uses its actual length. Thread CPU includes timer overhead and is available on 64-bit Linux.

| Run | Cases | Renders | Stereo frames | Wall time over budget | Thread CPU over budget |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full matrix, two passes | 192 | 384 | 48,153,600 | 209 / 286,976 | 211 / 286,976 |
| Six seconds, three passes at 48 kHz / 256 frames | 16 | 48 | 13,824,000 | 4 / 54,000 | 2 / 54,000 |

No late position repeated within the same case in these two runs. An earlier run of the matrix before adding per-buffer CPU reporting showed 851 late wall times, including one repeated position in six Rooms at 96 kHz / 64 frames. That position did not recur. Load varies on this computer.

The highest median processor CPU use in the longer test was **1.39% of one thread** for six choruses. The worst 99th percentile wall time was **12.64% of a buffer**. The peak reached **1.20 times full scale** in both runs. The soft knee allows overshoots, so leave headroom after the insert. These measurements do not establish standalone Push performance or DAW reliability.

## Follow-up on late buffers and UI load

A second matrix run on this machine logged 512 late wall times in 286,976 buffers and 524 late thread times. One Night radio position, frame 64,704 at 96 kHz with 64 frames, was late in both passes. A targeted 32-pass replay found **zero misses at that position**. Its highest measured wall time consumed 0.71% of the buffer budget. The replay recorded 102 late buffers elsewhere in 96,000. Only one position was late twice. A repeat of the 48 kHz / 256-frame test recorded six late buffers in 54,000, with no repeated position. These are offline deadlines. No single reproducible DSP event explains the variation.

The separate headless editor test used three two-second passes at 48 kHz / 256 frames per mode. All 4,500 blocks matched sample for sample. No processing allocations or late blocks occurred on the clean run. Earlier runs with simultaneous builds saw 28 and 6 late blocks, with no consistent position in all three passes. Median audio thread CPU per block was 33.29 µs closed, 33.49 µs idle, 34.46 µs during drag previews and 34.54 µs while resizing. The benchmark excludes GPU work and the host. The Linux X11 test separately embeds a packaged CLAP in a small host, changes Wet A, checks B, refuses and then accepts a resize and verifies the reopened bounds.

```sh
cargo run --locked -p openata-stack --example stack_stress -- --focus "Night radio" 64704
cargo run --locked -p openata-stack --example view -- --bench target/stack-editor.csv
sh Technical/stack/test_window.sh "target/Openata FX Stack/Openata FX Stack.clap"
```
