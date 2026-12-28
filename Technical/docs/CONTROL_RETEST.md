# Control changes on the 28 flagged plug-ins

The archived Q3 and M3 lists overlap on 28 plug-ins. Their loudest controls agree on 18. Testing both leaders where they differ gives 38 plug-in/control pairs. Before the Skew repair, all 56 archived maxima reproduced within 0.01 dB on the Linux Rust engines at 48 kHz. The source fixtures come from `Outputs/evaluation/evaluation.csv` and its accompanying cards. This check covers those leaders only. The full evaluation and its published scores remain unchanged.

Run from the workspace root. Add plug-in names after `--` to focus the first command, e.g. `-- skew zither`.

```sh
cargo run --locked -p ct-evaluate --example control_retest > control-retest.tsv
cargo test --locked -p ct-skew
```

The two historical columns repeat the original knob jumps (Q3, limit −60 dB) and zero-glide Steps (M3, −45 dB) on current code. The detector measures the strongest millisecond above 6 kHz, subtracts neighboring background power and expresses the excess relative to each render’s peak. A change in timbre or pitch can also raise this reading. A masked result means no edge cleared the 3 dB background threshold, so the detector cannot judge it. This diagnostic shows raw M3 values below the scorecard’s −120 dB floor.

## Skew Delay

Large jumps sent a moving read head across hundreds of milliseconds of feedback, producing a high-frequency sweep even on a 220 Hz sine. Changes greater than 4 ms now crossfade between two fixed taps over 16 ms. Small changes retain the original glide. A new regression checks both control paths and guards against silence. The other 37 rows were unchanged to 0.01 dB.

| Delay measurement, dB | Before | After |
|---|---:|---:|
| Historical Q3 | −15.38 | −88.08 |
| Historical M3 | −21.90 | −128.70 |
| Matched direct | −22.39 | −84.34 |
| Matched Steps | −20.84 | −128.76 |
| Fixed control | −70.08 | −70.08 |

## Where to look next

The paired columns use seven changes between 85% and 15% at 250 ms intervals with identical block boundaries, source audio, notes and detection windows (−1 to +60 ms). Direct changes keep the host control’s normal smoothing. Steps use zero glide. The fixed control stays at 85%. Using the Q3 and M3 limits as a screening aid gives the following results after the repair.

| Direct | Steps | Pairs | Examples or complete small groups |
|---|---|---:|---|
| Over | Over | 25 | Bowl Swirl, Ember Focus, Keepsake Tone |
| Within | Over | 4 | Zither Tune, Spiral Env, Hollow Feedback and Tone |
| Masked | Over | 2 | Backline Treble, Wand Voice |
| Masked | Within | 3 | Clearing Size, Ember Clean above, Hearth Ensemble |
| Masked | Masked | 3 | Backline Gate, Pixel Bits, Weather Focus |
| Within | Within | 1 | Skew Delay |

Start with Zither Tune (−95.12 direct, −22.25 Steps) and Spiral Env (−93.64, −26.72). Compare short glide settings and listen for pitch or envelope changes that are part of the intended sound before changing shared Steps behavior. For the 25 pairs over both limits, inspect each processor with the same input first. Recheck masked cases with a quieter high band. These are automated measurements, with listening and host verification still pending.
