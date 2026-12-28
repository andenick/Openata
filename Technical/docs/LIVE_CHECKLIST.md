# Checks that need real software

None of these has been done yet. Please report results as an issue with system, Live version and plugin format.

## Plugins in Live 12 and 13

| # | Do | Expect | If not |
|---|---|---|---|
| 1 | Install, rescan | All plugins under "Common Tone", in VST3 and (Mac) AU | Scan log in Live's Preferences folder |
| 2 | Load Keel, open its window | Window opens at the right size, sharp on high-resolution screens | Note scale factor |
| 3 | Open the device panel in Live | Eight macros and the rest listed in order | More than 64 parameters are being counted |
| 4 | Load Vesper (instrument), open the panel | Parameters listed, no "MIDI CC" entries first | The wrapper's MIDI helpers are visible; see DECISIONS |
| 5 | Bend and slide on an MPE keyboard or Push 3 | Notes bend one by one | Note which format |
| 6 | Automate Gain with a steep ramp, export | No steps or clicks | |
| 7 | Turn a knob in the window while recording automation | Automation is written, one lane | |
| 8 | Choose a different Ceiling oversampling | Tracks stay in time | Latency change was not picked up |
| 9 | Route a sidechain into Berth in Live's device header | Ducking follows it | |
| 10 | Save, close, reopen the set | Same sound, same preset name | |
| 11 | Space bar with the plugin window focused | Live plays and stops | |
| 12 | 20 instances playing | No dropouts; window open costs under 5 % CPU | |

## Push 3 connected to a computer

| # | Do | Expect |
|---|---|---|
| 13 | Select a plugin | First bank shows the eight macros with values in units |
| 14 | Turn encoders slowly and quickly | Fine and coarse steps both useful, stepped values do not skip |
| 15 | Next bank | Same order as the groups in the window |

Push 3 standalone and Max for Live have their own list: `../m4l/LIVE_TEST_CHECKLIST.md`, riskiest checks first.

## Agent access

| # | Do | Expect |
|---|---|---|
| 16 | `common-tone agent enable --read-only`, ask an agent what is on the track | It lists instances and reads settings, cannot change them |
| 17 | Allow control, ask for "a little less harsh" on a vocal | It measures, tries, changes, reports what it did; one Undo reverts it |
| 18 | Switch access off in one window | That instance disappears for the agent at once |
