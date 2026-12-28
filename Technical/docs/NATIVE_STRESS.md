# Openata native engine stress test

See the [investigation of 113 late buffers](BUFFER_TIMING.md) for the newer per-buffer traces and measurements.

Run these commands from the workspace root. The first checks a note-release bug in isolation. The second runs the complete stress test and prints one CSV row per tool and sample rate.

```sh
cargo test --locked -p openata --test rapid_modes
cargo run --locked -p openata --example stress > stress.csv
```

For a longer run, add an even number of seconds from 4 to 3600. To isolate a failure, give one sample rate from 44100 to 192000 and the tool identifiers from the first CSV column. For example, this runs each of two tools for five minutes.

```sh
cargo run --locked -p openata --example stress -- --seconds 300 --rate 48000 synth reverb
```

For a fixed driver buffer, pass `--buffer` with a size from 16 to 1,024 frames. This example tests a dense instrument and a switching effect at 96 kHz. Omit the tool names to cover all 54.

```sh
cargo test --locked -p openata --example stress
cargo run --locked -p openata --example stress -- --rate 96000 --buffer 256 layer-synth reverb
```

The fixed-size report includes `buffer_frames`, `buffers` and `overruns`. Each automation split still counts as a processing call in `blocks`. All calls inside the same driver buffer share one deadline. For the final partial buffer, the deadline uses its actual frame count. An overrun means the measured processing time exceeded that deadline. Background work and scheduling affect this estimate.

## What happens during a run

Each tool starts fresh at 44.1, 48 and 96 kHz. The default run gives it 12 continuous seconds per rate. Host buffers cycle through 37, 64, 128, 257, 511 and 1024 frames with further splits at automation boundaries.

- Every two seconds the transport loops in 4/4 at 120 BPM, stopping for the last 300 ms. Three bursts of ten notes carry individual pressure, timbre and pitch bends. Sustain goes down before the key releases and up afterwards. Alternate loops also send All Notes Off.
- Where available, the Chord and Strum controls change between loops. Mode switches include a reversal after 20 ms, inside the 30 ms crossfade. Both key and pedal releases fall inside that interval. Further switches visit every position of the mode selector.
- Effects process stereo test tones and impulses with intermittent sidechain input on tools that support it. Feedback tails may continue after transport stops.

Before rendering, the command checks all 54 tools against [ids.lock](../native/ids.lock), including plugin identifiers, visible parameter IDs, slot names, order and menu lengths. A changed contract stops the run. The remaining checks mark a row `FAIL` and produce a nonzero exit at the end if any of these conditions occur.

- The processing call allocates or frees memory, output contains a non-finite sample, or the engine reports a fault even if it suppressed the bad sample.
- An input key still shows as pressed 1.4 seconds into a loop, a selector position was missed, or the entire run stayed at or below −120 dBFS.
- An instrument exceeds a sample peak of 1 in either channel.
- An instrument reaches −120 dBFS or louder in any block starting in the last 100 ms. All Sound Off arrives 200 ms before the end. This tests emergency silence. The separate regression checks normal release without that command.

## Recorded run

The optimized Linux development build passed [all 162 cases](evidence/native-stress.csv) after the repairs. It rendered 32 minutes 24 seconds of audio across 362,747 processing calls and 4,005 selector changes. The allocation counter, fault counter and missed key-release count stayed at zero. The host contract matched. Sampler used its built-in material. Separate recording tests cover audio embedded in the project.

Each rate ran in its own process, alongside the other rates and the level measurements. Use this run for functional checks. Use the separate fixed-buffer run below to investigate timing.

| Rate | Cases passed | Processing calls |
| --- | ---: | ---: |
| 44.1 kHz | 54 of 54 | 85,143 |
| 48 kHz | 54 of 54 | 92,683 |
| 96 kHz | 54 of 54 | 184,921 |

## Dense chords and timing

Six instruments initially exceeded full scale. The largest sample peaks were Vector Synth +4.66, Chip Synth +3.58, FM Synth +3.44, Synth +3.20, Drone Synth +3.11 and Organ +2.25 dBFS. These six now ramp their gain over 30 ms as the number of held and sustained notes changes above four. A stereo-linked soft knee above 0.90 bounds sample peaks without adding delay. The highest sample in the repeat run was 0.98982 in Chip Synth. Intersample peaks, different patches and summed tracks still need monitoring.

When the machine was compiling other tools, Reverb at 96 kHz took an average of 101.9% of the available time. An isolated repeat averaged 20.3%. For a more useful comparison, the [fixed-buffer tests](evidence/native-buffers.csv) ran one at a time after the builds and parallel stress tests ended. Here are their 99th percentiles as a percentage of each buffer interval. Values above 100% warrant another test on the intended workstation.

| Tool | Rate | 64 frames | 256 frames | 1,024 frames |
| --- | ---: | ---: | ---: | ---: |
| Layer Synth | 48 kHz | 145.1% | 62.9% | 43.7% |
| Layer Synth | 96 kHz | 255.9% | 136.4% | 87.2% |
| Reverb | 48 kHz | 96.2% | 59.6% | 33.8% |
| Reverb | 96 kHz | 203.2% | 110.6% | 63.5% |

## Reset during a chord

A host reset can leave three milliseconds of outgoing sound underneath the next attack. Before the repair, resetting Chip Synth after 1,024 frames and immediately retriggering eight notes at 48 kHz raised the peak from 0.9900 to 1.2403. The six protected instruments now check the combined stereo peak during the overlap. The same CLAP probe measured 0.9990 after the repair. The engine regression also covers two more sample rates and several resets inside the fade.

## Rapid mode return

Before the repair, a Synth key released while the first mode faded out could sound indefinitely after a quick switch back. At 44.1 kHz, the attack peaked at 0.2472 and the tail still reached 0.1557 after two seconds. Switching back after 10 ms kept the first engine from ever reaching the reset at zero gain.

The retiring instrument now receives All Notes Off once at the start of the fade. The incoming instrument retains its existing held-key replay behavior. All 18 cases in [rapid_modes.rs](../native/tests/rapid_modes.rs) passed across both Synth modes, three sample rates and three types of release (key up, pedal up and All Notes Off). Each case requires a real attack above 0.01 and a tail below −100 dBFS after two seconds.

## Interpreting the CSV

`peak` and `final_peak` are absolute sample peaks across both channels. A value above 1 can clip on conversion to fixed point. `latency_frames` is the maximum reported engine latency. `mean_wall_pct` measures total elapsed processing time divided by audio duration. `p99_wall_pct` is the 99th percentile of per-call time divided by the corresponding buffer duration. At 100% the call takes the entire buffer interval.

Timing includes scheduler delays and the short split buffers. Treat large values as leads for profiling on an idle machine with the intended audio driver and buffer size. This offline test exercises the Rust engine directly. It cannot establish real-time host performance, plugin loading, controller behavior or audio quality.
