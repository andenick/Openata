# Gridwork: what a person must check

Gridwork has never been opened in Max, in Live or on a Push. Timing, writing and storing are proved only in our own simulator. The pad takeover follows measurements that another developer published for a Push 3 with Live 12 (m4l-jweb, MAX-FACTS.md). The riskiest lines come first.

You need Live 12.2 or later, a Push and a Drum Rack. Keep the Max window open (right-click the device's title bar) and copy any red text. **Use a new Set for lines 2 to 4, not one you care about.**

| | Do this | It should | If not |
|---|---|---|---|
| 1 | Put Gridwork in front of a Drum Rack and press Play | Play a beat with no red text, and still let you play the pads | Raw bytes do not reach or leave the script |
| 2 | Turn Write on, play a few pads while Live runs, wait one second. Save, close Live, open the Set again | Bring back **your** steps, not the starter beat | **The most uncertain point.** See "Storing" below |
| 3 | Copy the track, change the copy, save and open again. Also press Undo a few times | Keep two different patterns. Tell us what Undo does | |
| 4 | Turn Grid on (second page), with Push in Note mode | Turn the 64 pads into steps after about half a second: green are steps, blue has chance or ratchet, dim is every fourth, white runs along | See "Pads" below |
| 5 | With Grid on: turn it off. On again, select another track. Come back, switch the device off. On again, delete it. On again, close the Set | Give the pads back **every time**: they play notes as usual | Turn Push off and on, and write down which case it was |
| 6 | Tap a pad, tap it again. Hold a pad and turn Ratchet | Fill the step, empty it, change it while you hold | If the picture is upside down, the rows are counted the other way on your Push |
| 7 | Write on: hold a pad over two beats and press in a slow wave. Let it play back into an instrument that reacts to pressure | Repeat the wave, in the form your pads use | Try each Send As. If nothing works, look at the band under the pattern: it draws the recorded pressure |
| 8 | Stop Live, Write on, play pads one after another | Fill steps 1, 2, 3 and move Step on Push's display | |
| 9 | Turn Step on Push | Show velocity, chance, ratchet and length of that step a moment later | The script turns the dials with "set"; only reported to work on `live.dial` |
| 10 | Choose a scale in Live, set Kind to Melody, press Play, change the scale | Stay in the key and follow it | |
| 11 | Loop four beats in the arrangement, jump around, press Stop, 20 times | Leave no note hanging and no pressure stuck | |
| 12 | Record the output over a metronome with Swing at 50, then 67 | Sit on the beat | |

## Storing

The script itself is the stored parameter ("Pattern", type Blob), so Live asks it for the pattern and hands it back. Max documents both halves of this, but no real device we have read stores a `v8.codebox` this way. Real devices use a `pattr` object. If line 2 fails, that is the fix: the script already offers `getvalueof` and `setvalueof`, which `pattr` with `@bindto` uses too. It was not built that way because `check/validate.py` does not know `pattr`.

## Pads

- The pads only report in Note mode. In Session mode they stay silent, reported for a Push 3.
- While Grid is on the pads play no notes and send no pressure. To write pressure, turn Grid off.
- Push 2 is untested by anyone we read. It should find a control called `Button_Matrix`.
- Use Grid on one Gridwork per track. Two on the same track take the pads from each other.
- "no Push found" in the blue field means that Live lists no Push as a control surface.
- Push standalone: not known whether a device may take the pads.

## Known limits

- The pattern is stored 0.2 seconds after your last change. A Set saved within that time misses it.
- A step keeps eight points of pressure. Quick trembling is smoothed away.
- Notes on the same drum pitch from you and from the pattern end each other.
