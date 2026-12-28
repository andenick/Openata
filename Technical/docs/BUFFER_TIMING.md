# What made the 113 buffers late?

The [original 48 kHz run](evidence/buffers/original.csv) counted 113 late buffers across 22 of the 54 devices. That was 0.093% of 121,500 simulated buffers. Layer Synth, Drone Synth, Plucked Strings, Reverb and Wavetable Synth accounted for 69. The original report kept totals only. It cannot tell us why each individual buffer was late.

**One delay was repeatable.** The only buffer late in all three full baseline traces started at frame 11,264 in Reverb. The first switch to Rooms at 235 ms forced construction of the room response during processing. This took 19.20–24.02 ms for a buffer with a 5.33 ms budget.

The original executable also recorded just 31 late buffers when replayed unchanged. Another intermediate build recorded 543 during parallel compilation, when the Linux control group hit its CPU quota in 365 of 602 scheduling periods. The same workload can give very different results on this shared machine.

## Matched results at 48 kHz and 256 frames

Each pass plays 12 seconds per device with the same notes, gestures, stops and mode changes. The 54 devices run one at a time. There are 2,250 buffers per device, 121,500 per pass and 364,500 per group of three passes. The optional FX Stack has its own tests outside this comparison.

| Measurement | Baseline | First revision | Final |
|---|---:|---:|---:|
| Late buffers by pass | 73, 79, 48 | 36, 41, 27 | 24, 42, 27 |
| Total late | 200 | 104 | 93 |
| Also over budget on the thread clock | 177 | 89 | 80 |
| Positions late on every pass | 1 | 0 | 0 |
| First switch to Rooms | 19.20–24.02 ms | 0.32–0.46 ms | 0.33–0.71 ms |
| Sum of per-position median CPU times | 25.27 s | 22.41 s | 23.13 s |

The final group recorded **53.5% fewer late buffers** than the matched baseline and 8.5% less aggregate median CPU time. All 121,500 stereo buffer fingerprints matched across the six baseline and final runs. The first revision already included factory room preparation. The final revision also skips clearing dormant convolution history.

The largest measured reductions in CPU time included Layer Synth (2,228 to 1,573 ms) and Additive Synth (1,418 to 976 ms). Late counts rose from zero to five each for Hand Drums and Granular FX. Neither had the same late position across all three passes.

The baseline experienced more CPU throttling, especially in its second pass. The groups ran at different times on a shared machine. Treat the overall change as an observation, with the specific room switch providing stronger evidence. A separate untraced comparison recorded 54 late buffers on the original and 30 on the first revision.

[All devices](evidence/buffers/comparison.csv) · [Individual runs and CPU throttling](evidence/buffers/runs.csv) · [First revision before the reset change](evidence/buffers/first-revision.csv) · [First room switch in each run](evidence/buffers/room-switch.csv)

## What changed

- Reverb builds its factory room response and display outline during preparation. A switch to that exact room reuses them. This moves work to loading and sample-rate changes. A different first room can still require a synchronous calculation. Later edits use the existing incremental builder.
- On reset, Rooms discards old input spectra by resetting a counter. It skips products using those old spectra until new input fills the history. A test resets a loaded convolver partway through a block and checks the next impulse through two full turns of the buffer.
- Layer Synth resolves control names once. Additive Synth reuses harmonic coefficients. Plucked Strings reuses tuning and delay calculations. Drone Synth avoids an unused pass through an oversampling filter. Several voices and filters now share calculations that stay constant within a processing block.
- Guitar FX skips work on bypassed paths. Multi FX avoids unused grain reads and follows the host meter for bar lengths. Beat divisions stay fixed. The comparison uses 4/4, with other meters checked separately.

## Reverb at three sample rates

These [Reverb-only runs](evidence/buffers/rooms.csv) used the same 256-frame setting. Each row includes three passes per build. The switch times show the range across those passes. The late counts include every buffer.

| Rate | Deadline | First switch before | First switch after | Late before | Late after | Buffers per build |
|---|---:|---:|---:|---:|---:|---:|
| 44.1 kHz | 5.80 ms | 16.57–23.16 ms | 0.45–0.65 ms | 8 | 6 | 6,204 |
| 48 kHz | 5.33 ms | 19.34–20.13 ms | 0.34–1.10 ms | 14 | 8 | 6,750 |
| 96 kHz | 2.67 ms | 39.74–41.46 ms | 0.36–0.44 ms | 206 | 199 | 13,500 |

**96 kHz still needs a workstation test.** The final 99th percentile at that rate was 3.01 ms, above the 2.67 ms budget. Six positions missed on every baseline run, and none did that after the changes. The [first revision](evidence/buffers/rooms-first-revision.csv) recorded 165 late buffers at this rate. The reset change avoids a large memory clear, but these runs do not show a reliable reduction in the overall 96 kHz late count.

The [variable-block test](evidence/buffers/variable.csv) passed all 162 cases with zero tracked processing allocations, engine faults or missed releases. The report includes a fresh run of Reverb after the final reset change. See the [test score and pass criteria](NATIVE_STRESS.md). Timing is measured separately from correctness.

## Repeat the comparison

Use Linux x86-64 and the same Rust toolchain and build profile for both copies. These tests used rustc 1.101.0 and the workspace dev optimization settings. The baseline linked the tracing example against the unchanged libraries from `ead4956`. Commit `c49f463` contains the same instrumentation before the DSP edits. The final suite uses `70eb636`.

In separate checkouts of the baseline and final source, build the example before measuring. Run the following once with `label=before` and once with `label=after`, sharing the same empty results directory. For a closer comparison on a busy computer, alternate the two executables between passes. Each trace needs a new filename.

```sh
cargo build --locked -p openata --example stress
results=/tmp/openata-buffers
mkdir -p "$results"
label=before
for i in 1 2 3
do
  target/debug/examples/stress --rate 48000 --buffer 256 \
    --trace "$results/$label-$i.trace" > "$results/$label-$i.csv"
done
```

After both builds have run, compare the traces. To isolate Reverb at all three rates, omit `--rate 48000` and add `reverb` to the stress command for both builds.

```sh
python3 Technical/native/compare_buffers.py \
  --before "$results"/before-*.trace --after "$results"/after-*.trace \
  > "$results/comparison.csv"
```

The trace groups calls split by automation under one deadline based on the actual frame count. The harness reads elapsed time and Linux thread CPU time around processing. Stereo fingerprints and CSV writes happen outside the timed portion. The comparison rejects different schedules, unequal lengths, gaps and changed fingerprints. A matching fingerprint is a regression check for this specific input.

- `late` counts elapsed times above the budget. `also_over_cpu` counts those that also exceeded it on the thread clock. The CPU clock includes measurement overhead and can be affected by the virtual machine.
- `same_buffer_late_each_run` counts exact device and frame positions late across all passes of a build.
- `sum_frame_medians_ms` sums the median thread time at each matching position. This reduces the effect of isolated stalls. Unchanged devices also vary with machine load.

These are offline engine timings. They cannot measure dropouts in a particular audio driver or predict how many instances fit in a Live Set. Keep the DAW's preferred rate and buffer. Check real playback, heavy mode automation and long tails at that setting before relying on a low-latency configuration.
