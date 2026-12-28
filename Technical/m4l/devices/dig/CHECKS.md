# Dig: what a person must check

Dig has never been opened in Max, in Live or on a Push. Its notes, timing and pressure are proved only in our own simulator, which follows documentation. The riskiest lines come first. If line 1 fails, stop and report that.

You need Live 12.2 or later, a Push, and any instrument. Keep the Max window open (right-click the device's title bar) and copy any red text.

| | Do this | It should | If not |
|---|---|---|---|
| 1 | Put Dig in front of an instrument and play a pad lightly | Sound as without Dig, with an MPE badge in Dig's title bar. No red text | Raw bytes do not reach or leave the script. No MIDI device of ours has used this path before |
| 2 | Start Live, hold a pad, press it firmly | Repeat on 1/16 notes, louder when you press harder, twice as fast near full pressure | Watch the blue field. If no dot climbs, the pressure does not arrive: go to line 3 |
| 3 | In Push's Setup, try each pad setting: polyphonic pressure, mono pressure, MPE | Work the same in all three. In mono every held pad repeats together | Write down which one fails. Live may change the form of pressure on its way into a device that is marked MPE |
| 4 | Hold four pads, press them all, let go at random, 20 times. Then press Stop while you hold and press | Leave no note hanging, ever | Write down the mode and the pad setting |
| 5 | Latch mode: press a pad hard, let go. Then delete Dig from the track | Hold the note. Deleting the device should end it | The end is sent while the device is being deleted (`freebang`), so Live may never let it out. Then set Let Go before deleting |
| 6 | Latch mode with a held note: switch Dig off with its power button | End the note at once | Dig sends the end when Live tells it that it is off. Live may not take MIDI from a device that is off. Then set Let Go first |
| 7 | Turn Learn on, press once gently, once hard, turn Learn off | Move Softest and Hardest, on the device and on Push's display | The script turns the dials with "set"; only reported to work on `live.dial` |
| 8 | Roll at 1/16 and 1/32 over a metronome, at 90 and 174 BPM, with a small audio buffer | Sit on the beat as tightly as Push's own Repeat | Record it and measure. A busy script can be late |
| 9 | Spread, Send on Mod Wheel, then Ch Touch, then MPE with an MPE instrument | Move the sound in each case. MPE bends only the pad you press | |
| 10 | Swell, Send on CC Number 11, with an instrument that listens to it. Then go to another mode | Start soft, grow, and be at full loudness again after you leave the mode | Most of Live's own instruments ignore CC 11: map it, or use Mod Wheel |
| 11 | Look at Push's first page | Mode, Rate, Hard, Soft Vel, Gate, Softest, Hardest, Send, and the switches Learn, Double, Let Go and Keep above the display | If the switches are missing, they are on the next pages |
| 12 | Save, close and open the Set, also with Learn left on | Come back with every value, and not change Softest or Hardest by itself | |

**Tune by hand:** the defaults Softest 16, Hardest 110 and Hard Press 80 are guesses. Write down what Learn finds for three different people.

**Do not combine** with Push's own Repeat: both would repeat.

**Known limits.** A repeat can sound up to 1/32 beat after you let go (16 ms at 120 BPM), because notes are planned that far ahead. A held MPE note keeps its channel, so if you use more than 15 notes at once two notes can share a channel.
