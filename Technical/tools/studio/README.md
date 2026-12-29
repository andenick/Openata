# Offline Openata Studio

Open `Outputs/Openata Studio.html` locally and choose **Open MIDI**. Studio reads beat-based Standard MIDI Files of type 0 and 1. All processing happens in the page.

## Timing on import

**Follow MIDI** reads tempo and time signatures independently across all tracks. Expand **Timing in the MIDI file** to see their positions in quarter notes. The list shows up to 128 marks of each kind. The calculations use the complete maps.

- Tempo is measured in quarter notes per minute. Duration integrates each tempo interval through the last track end. Unknown intervals leave the duration unknown. The groove report counts attacks with known tempo separately.
- Each time signature starts a new bar. The cycle length is the numerator times four divided by the denominator. A 5/8 bar lasts 2.5 quarter notes. The selected accent grouping spans that bar. MIDI does not specify how to group the five beats. Swing and drum offsets use the denominator as their beat, so 10% of an eighth moves half as many ticks as 10% of a quarter.
- Groove measurement follows the original attacks. Rows split by beat unit so percentages remain comparable. Uncheck **Follow MIDI meter changes** under **Measure recorded groove** to try another measurement grid independently.
- The two meter comparisons are fixed alternatives. Meter A starts with the first supported signature of up to 99 beats. A single Live step layout requires a fixed grid.

Choose **Manual** under **Tempo reference** for a constant estimate and report tempo. Choose **Manual grid** under **Meter for edits** to set one cycle, beat and origin. Switching back restores the file map. **Reset** restores file following where available and sets Mix to zero.

**Save MIDI copy** keeps the original tempo and signature events at their original ticks, even with manual overrides. The preview and export edit note velocities and optionally shift paired note attacks and releases. Crossing a tempo change preserves duration in ticks, so elapsed seconds may change. With Mix at zero the output is byte-identical.

**Groove by drum** keeps a note in place if its attack or release would cross a system message packet. This protects split SysEx messages. Events at the same tick retain their original order within one track. If a packet on another track makes that order uncertain, Studio keeps the original timing. In files missing an end marker, Studio also holds notes whose release defines the track end. Other eligible notes can still move.

## Missing data and older recipes

Missing, conflicting or malformed marks stay unknown until the next valid event. Studio does not infer 120 BPM. An unknown meter interval uses the manual fields, initially four quarters from zero. Supported signatures use a positive numerator, a denominator from 1 to 128 in powers of two and standard notation of eight thirty-second notes per MIDI quarter. Other marks remain in the saved copy.

Version 3 recipes remember the timing source choices, manual BPM when selected and grid controls. Following recipes use the map of the file you open. Versions 1 and 2 restore their fixed manual grids and keep the imported tempo reference. A recipe carries no MIDI events.

## Build and verify

Run from the repository root with Python 3 and Node.js. The browser check uses Playwright and a local Chromium installation.

```sh
python3 Technical/tools/studio/build.py
node --test Technical/tools/studio/*.test.cjs
python3 Technical/tools/studio/test_browser.py
```
