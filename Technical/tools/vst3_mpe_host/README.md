# A VST3 host that plays with MPE

Shows that bend, slide and pressure of one finger reach the note under that finger in the finished
VST3 file, and that they never move a knob. The unit tests cannot show this, because the way from the host
to the plugin leads through `clap-wrapper`.

```
Technical/tools/vst3_mpe_host/run.sh                                  # builds the suite and the host, tests Loom, Vesper, Tine and Keel
Technical/tools/vst3_mpe_host/run.sh path/to/CommonTone.vst3          # the same for a finished file
Technical/tools/vst3_mpe_host/run.sh path/to/CommonTone.vst3 Reed     # chosen plugins
Technical/tools/vst3_mpe_host/run.sh path/to/CommonTone.vst3 --all    # every plugin, shorter
Technical/tools/vst3_mpe_host/run.sh "$PWD/target/Openata/Openata.vst3" --timing
```

Linux only. Needs `g++`, `python3` and `cargo`. Steinberg's headers come from the copy of `clap-wrapper` that cargo
has fetched, so nothing is downloaded or stored here. Everything built goes to `target/vst3_mpe_host`, or to the
folder in `MPE_HOST_BUILD`. The exit code is 0 if every check passed.

## Openata tempo and position

Use `--timing` on its own for nine timing checks. Run `--all` separately for the 134 Openata expression and bus checks.

The timing test passes a constant signal through Openata Volume Shaper in Tremolo mode. It measures eighth notes at 120 and 150 BPM, changing tempo on a block boundary 307 frames after the first second. It repeats at 44.1, 48 and 96 kHz with buffer lengths from 1 to 1024 frames.

The host also tests two partial VST3 process contexts. A musical position without a bar start must move the gain from a crest to a trough when the host jumps half a swing. With only the bar start and sample position, the swing must continue through the tempo change. In that test the host reports tempo only at the start and when it changes. A peak difference above 0.00001 from the full continuous timeline fails the check.

## What it does

1. Asks for the parameter behind aftertouch, bend and CC 74 on 16 channels. All 48 must exist, differ, and not be a knob.
2. Plays two notes on two channels and bends one. The bent note must be within 5 cents of its target, the
   other within 1 cent of where it was.
3. Does the same with slide and pressure: the partials of one note change, those of the other stay within 0.1 dB.
   Then one note alone, while everything moves on the next channel: every sample must stay the same.
4. Does the same with VST3 note expression, which other hosts use.
5. Counts the parameters the host sees, and how they are marked.
6. Gives null for channels, as VST3 allows when nobody uses them: every mixture on every port. Then leaves out
   buses. A plugin that reads there anyway ends the whole program, without the last line of the report.

After every take the saved state and all knob values are compared with those from before.

Each comparison is between two fresh instances that differ only in the gesture. Pitch is the strongest frequency
near the note over one second, so instruments with detuned voices read up to a cent or two off.

## What the words mean

`pass` and `FAIL` are ours. `wrap` marks a fault of `clap-wrapper` 0.18.0 that only `Technical/patches` can mend. It is shown but
not counted:

- Poly pressure from a host that sends no note ids goes to the newest note instead of the pressed one.
- Of several bends in one block only the last arrives.
- The middle of the bend range is 0.6 cents low, because the wrapper cuts off decimals.
- If a bus is missing, the plugin is not called, and what the output held before stays in it.
