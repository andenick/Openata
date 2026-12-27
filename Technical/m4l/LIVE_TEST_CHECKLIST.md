# Checking the devices in Live: about 15 minutes

No device has been opened in Max or Live yet. This list finds out whether they work. You need Live 12.2 or later with Max for Live. Push is optional.

Write down for each line: works, fails, or not tried. For a failure, copy the red text from the Max console. Your Live and Max versions belong at the top.

## Before you start (2 minutes)

1. Take the files from `Outputs/max_for_live`.
2. Copy `MIDI Generators/Spokes.amxd` to `User Library/MIDI Tools/Max Generators`.
3. Copy `MIDI Transformations/Pocket.amxd` to `User Library/MIDI Tools/Max Transformations`.
   If these folders do not exist, search Live's manual for "MIDI Tools" and note where they are.
4. Open a new Set at 120 BPM. Turn your speakers down.
5. Right-click the title bar of any Max device and open the Max window (the console). Keep it visible.

## Ebb, the audio effect (6 minutes)

| Do this | It should |
|---|---|
| Drag `Audio Effects/Ebb.amxd` onto an audio track | Load with no red text in the console |
| Compare it with `previews/ebb.svg` | Have the same controls in the same places. Nothing cut off. Fonts may differ |
| Hover over a dial with Info View open | Show a sentence with range and default |
| Play a drum loop | Give echoes of 380 ms that dip while the drums are loud |
| Set Mix to 0 | Sound exactly like the loop with the device off |
| Set Mix to 100, Sync to 1/4, then the tempo to 60 | Put echoes on the beat, then slow down with the tempo |
| Turn Time while it plays (Sync on Free) | Bend the pitch, without clicks |
| Set Feedback to 110 for 20 seconds, then to 0 | Grow to a steady level and then fade. **Volume down first** |
| Watch the blue field | Move its bars with Time and Feedback, and its level with the echoes |
| Automate High Cut, press Undo a few times | Follow the automation. Undo steps are your actions only |
| Save, close and reopen the Set | Come back with the same values and the blue field drawn |
| Put 8 copies on tracks | Leave Live's processor meter comfortable. Write the number down |

If there is no sound at all, open the device in Max, double-click `gen~`, and copy any error.

## Spokes, the MIDI Generator (3 minutes)

| Do this | It should |
|---|---|
| Make an empty 1-bar MIDI clip on a Drum Rack, open the Generate tab | List Spokes. **If it is missing, stop here and write that down: it is our least certain point** |
| Choose Spokes | Show four wheels, tabs A, B, C, D, All, and five rows |
| Press Apply, or turn a control | Write notes: C1 on every beat, and three other lanes |
| Turn Hits on tab A | Change the notes at once |
| Click tabs B and All | Change the five rows below. The notes stay |
| Set Steps on tab A to 12 | Move lane A against the others |
| Select only beats 2 and 3, then turn a control | Write notes inside the selection only |
| Look at the console | Say nothing about "asynchronously" or "in time" |

## Pocket, the MIDI Transformation (2 minutes)

| Do this | It should |
|---|---|
| Fill a bar with 1/16 hi-hats, open the Transform tab, choose Pocket | List it and show a field with dots |
| Set Swing to 67 and Loose to 0 | Move every second note late, evenly |
| Set Swing to 50, Loose to 100 | Shift notes a little, differently each time |
| Change Seed and change it back | Give another performance, then exactly the first one again |
| Open the Touch tab, add a chord, set Strum to 100 | Spread the chord from the lowest note up |

## Push (2 minutes, optional)

| Do this | It should |
|---|---|
| Select Ebb with Push connected | Show a bank "Main": Time, Feedback, Low Cut, High Cut, Drive, Wobble, Duck, Mix |
| Move to the next banks | Show the other controls with readable names |
| Push 3 standalone: send over a Set with Ebb | Load and sound the same. The blue field may stay empty |
| Push 3 standalone: look for Spokes and Pocket | Probably not appear. Write down which it is |

## Afterwards

- All of a device's lines work: write your Live version and the date into `opened_in_live` in its `device.py`, and build again.
- Something fails: give the notes to whoever maintains `Technical/m4l`. The table "Differences from real devices" in `DEVICE_GUIDE.md` names the likely cause for most failures.

Instruments, MIDI effects and the `js` engine have only test fixtures so far. The first real device of each kind needs the same treatment before more are built on it.
