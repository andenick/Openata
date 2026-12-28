# Control changes on the 28 flagged plug-ins

The archived Q3 and M3 lists overlap on 28 plug-ins. Their loudest controls agree on 18. Testing both leaders where they differ gives 38 plug-in/control pairs. Before the Skew repair, all 56 archived maxima reproduced within 0.01 dB on the Linux Rust engines at 48 kHz. The source fixtures come from `Outputs/evaluation/evaluation.csv` and its accompanying cards. This check covers those leaders only. The full evaluation and its published scores remain unchanged.

See [the full readings for all 38 pairs](evidence/control-glide.tsv). To repeat the measurements, run from the workspace root. Add plug-in names after `--` to focus the first command, e.g. `-- skew zither`.

```sh
cargo run --locked -p ct-evaluate --example control_retest > control-glide.tsv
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

## Direct changes and abrupt Steps

The paired columns use seven changes between 85% and 15% at 250 ms intervals with identical block boundaries, source audio, notes and detection windows (−1 to +60 ms). Direct changes keep the host control’s normal smoothing. Steps use zero glide. The fixed control stays at 85%. Using the Q3 and M3 limits as a screening aid gives the following results after the repair.

| Direct | Steps | Pairs | Examples or complete small groups |
|---|---|---:|---|
| Over | Over | 25 | Bowl Swirl, Ember Focus, Keepsake Tone |
| Within | Over | 4 | Zither Tune, Spiral Env, Hollow Feedback and Tone |
| Masked | Over | 2 | Backline Treble, Wand Voice |
| Masked | Within | 3 | Clearing Size, Ember Clean above, Hearth Ensemble |
| Masked | Masked | 3 | Backline Gate, Pixel Bits, Weather Focus |
| Within | Within | 1 | Skew Delay |

## Short glide on the same 38 controls

Steps approaches its next value **before** the beat. Measuring only after the beat could miss the transient. Every `glide_*pct` column, including 0%, uses the same window from 26 ms before to 60 ms after the boundary. Reference windows run from −100 to −33 ms and +75 to +112.5 ms. The TSV retains the original direct, zero-glide and fixed measurements and adds `wide_direct` and `wide_still` for comparison.

| Glide | Ramp at 1/8, 120 BPM | Over −45 dB | Within limit | Masked | Median reduction vs 0% |
|---:|---:|---:|---:|---:|---:|
| 0% | 0 ms | 31 | 4 | 3 | — |
| 1% | 2.5 ms | 27 | 7 | 4 | 5.4 dB |
| 2% | 5 ms | 19 | 14 | 5 | 10.5 dB |
| 5% | 12.5 ms | 7 | 25 | 6 | 17.4 dB |
| 10% | 25 ms | 4 | 27 | 7 | 23.3 dB |

The median uses the same 31 pairs measurable at every setting. A separate count tracks the 31 pairs initially over the limit. At 10%, 24 of those came within it, three became masked and four stayed over. Masked results remain undecided.

* **Try 5% first** to preserve a sharper rhythmic edge. Spiral Env already drops from −26.72 to −74.44 dB at 1%. Hollow Tone and Feedback both clear the limit at 2%.
* **Try 10% on Zither Tune.** At 5% it still measures −25.69 dB. At 10% it reaches −48.22 dB. Listen for the pitch change anticipating the beat.
* **Keep hard steps where they already work.** Repaired Skew Delay measures −128.76 dB at 0% and −86.88 dB at 10%. Both clear the limit comfortably.
* **Check the source before adding more glide.** At 10% Palm Buzz worsens from −27.13 to −23.12 dB. Pixel Attack (−34.14), Keepsake Follow (−38.88) and Keepsake Tone (−35.27) still exceed the limit. Fixed Keepsake Tone itself reaches −28.04 dB in the wider window. Retest it with a steadier sound before attributing that peak to control movement.

### Trying it in the plug-in

Open **Movement → Steps → Glide**. Drag horizontally, hold Shift for fine adjustment, or use left and right arrows with Glide focused for one percentage point at a time. To approximate the test, set the target knob halfway through its travel, alternate full high and low steps, set length to 1/8 at 120 BPM and use **Assign** to give the knob +35% depth. The shared editor and engine code confirm these controls in `crates/ct-ui/src/movement.rs` and `crates/ct-core/src/movement.rs`.

Glide applies to every destination of this Steps row. It leaves direct knob movement and host automation alone. A fresh row defaults to 10% at 1/16 with no destination. That gives 12.5 ms at 120 BPM, half the duration tested at 10% with 1/8 steps. Faster tempos also shorten the ramp. These are offline engine measurements. Listening and host verification are still pending.
