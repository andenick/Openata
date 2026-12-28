# Checking the devices in Live

All 48 devices still need testing in Max, Live and on Push. Everything we know comes from a simulator that follows Max's documentation. This list finds out what is true. It starts with what could break many devices at once, so **if you only have 20 minutes, do part 1 and send what you wrote down**.

You need Live 12.2 or later with Max for Live. Push is optional until part 3. Write for each line: works, fails, or not tried. For a failure, copy the red text from the Max console. Your Live, Max and system versions belong at the top. Use a new Set, not one you care about.

## Before you start

1. Take the files from `Outputs/max_for_live`.
2. Copy `MIDI Generators/Spokes.amxd` to `User Library/MIDI Tools/Max Generators` and `MIDI Transformations/Pocket.amxd` to `User Library/MIDI Tools/Max Transformations`. If these folders do not exist, search Live's manual for "MIDI Tools" and note where they are.
3. Open a new Set at 120 BPM. Turn your speakers down.
4. Right-click the title bar of any Max device and open the Max window (the console). Keep it visible.

## 1. What could break many devices at once

| | Do this | It should | If not, this is the cause and it affects |
|---|---|---|---|
| 1 | Put `MIDI Effects/One Key.amxd` in front of a synth and play a key | Play a chord. Letting go ends it | All 11 MIDI effects start silent if `live.thisdevice` says "off" where we expect "on" (its middle outlet, 1 when the device is on). Say whether switching the device off and on brings the sound |
| 2 | Hold a key and switch One Key off with its power button. Again, and delete it instead | End the chord at once, both times | Notes hang. The device sends the ends itself, but Live may not take MIDI from a device that is off or being deleted. All 11 MIDI effects |
| 3 | One Key off, press a key, switch it on, let the key go | End the plain note | Same |
| 4 | Put `Audio Effects/Ebb.amxd` on a track and play a loop | Sound, no red text. The display looks like `previews/ebb.svg`; fonts may differ | gen~ does not compile our code: open the device, double-click `gen~`, copy the error. All 21 sound devices |
| 5 | Put `Instruments/Phase Synth Lite.amxd` on a track. Play a chord, wait 5 seconds, play again. Turn dials while it is silent, then play | Sound every time, with the dials where you left them | A silent voice is switched off (`mute 1` to `thispoly~`) and must wake up again for a note or a dial. All 10 instruments |
| 6 | Phase Synth Lite with 8 notes held, then none. Watch Live's processor meter | Fall clearly a second after the last note has faded | Muting does not work. No harm to the sound, but Push has less room. All 10 instruments |
| 7 | Phase Synth Lite: turn a dial while four notes sound | Change all four | Dials reach one voice only. All 10 instruments |
| 8 | Make an empty 1-bar MIDI clip on a Drum Rack, open the Generate tab | List Spokes. Applying it writes notes, C1 on every beat | Live does not accept our Generator files. All 7 generators |
| 9 | Fill a bar with 1/16 hi-hats, open the Transform tab, choose Pocket, turn Swing | Move every second note late. Nothing in the console about "asynchronously" or "in time" | The script answers too late. All 15 MIDI Tools. `engine="js"` in `device.py` is the way out |
| 10 | Click the tabs in Spokes | Change the rows below | Tabs do not hide controls. All MIDI Tools with tabs |
| 11 | Put `MIDI Effects/Rungs.amxd` before a synth, hold a chord, press Play. Stop while holding. 20 times | Run on 1/16 notes in time with a metronome, and end with Stop | `metro` with quantize does not follow Live, or `is_playing` does not arrive. Deja, Rungs, Rake, Hocket, Roots, Dig, Gridwork, Condition, Ripple |
| 12 | Put `MIDI Effects/Dig.amxd` before an instrument and play lightly | Sound as without Dig | Raw MIDI does not pass through a script in a device marked MPE. Dig and Gridwork are useless then; the others are not affected |
| 13 | Save, close and open the Set with all of these | Come back with the same values and displays, no console messages | |

## 2. Data that could be lost, or things that could be left behind

These four devices have their own lists, already sorted by risk. Do at least the lines named here.

| Device | List | First |
|---|---|---|
| Gridwork | `devices/gridwork/CHECKS.md` | Line 2: write your own steps, save, close Live, open again. **The pattern may be lost.** Then line 5: the Push pads must come back every time |
| Dig | `devices/dig/CHECKS.md` | Line 4: 20 rounds of pressing, letting go and Stop without a hanging note. Lines 5 and 6: held notes when Dig is deleted or switched off |
| Lens | `devices/lens/CHECKS.md` | Map one parameter, move it, switch Map off, delete Lens. The parameter must be free again. `live.remote~` was written from memory |
| Bridge | `devices/bridge/CHECKS.md` | Does it start at all, does the Set always open with Access Off, does no `node` process stay behind |

## 3. Push

| Do this | It should |
|---|---|
| Select Ebb with Push connected | Show a bank "Main": Time, Feedback, Low Cut, High Cut, Drive, Wobble, Duck, Mix |
| Move to the next banks | Show the other controls with readable names |
| Open Synth Lite in Note mode | Check that the main bank reads Wave 1, Cutoff, Resonance, Filter Env, Attack, Release, Detune and Width. The display should follow the fingers |
| Change Live from a light theme to a dark one, then back | The controls and labels should stay readable. Check the knobs, menus and numbers within a second of switching |
| Play Dig, Rungs, One Key and Roots with the pads | Follow. In Dig, pressure moves a dot and the repeats |
| Push 3 standalone: send over a Set with Ebb, Phase Synth Lite and Rungs | Load and sound the same. The blue fields may stay empty |
| Push 3 standalone: one instance of each instrument, up to eight notes held, then silence | Record the processor load while playing and after release. Use one note for the monophonic Bass Synth Lite and Kick Lite |
| Push 3 standalone: One Key, Deja and Rungs with a scale set in the Set | Stay in the scale. They read it through the Live API, which nobody has tried there |
| Push 3 standalone: look for Spokes and Pocket | Probably not appear. Write down which it is |

## 4. Every device once (two or three minutes each)

For each: load it, no red text, compare with its picture in `previews`, turn every control once, save and reopen.

### MIDI effects

Play, let go, switch off while notes sound, delete while notes sound, Stop while notes sound. No note may stay.

| Device | Also |
|---|---|
| Condition | Chance at 50 with a fixed Seed: the same clip gives the same gaps each time it starts. Two keys on the same beat both count |
| Deja | Lock at 100: a loop. Lock at 0: always new. Change the scale of the Set while it runs |
| Rungs | Write an order with the step dials. Accents drift when their length differs from the pattern |
| Rake | Strum a chord, then Pattern. Two chords quickly after each other: no note cut short or left |
| Hocket | Six parts by chance. Ring up: a part ends its note when the next one comes |
| One Key | Chords move in small steps. The display names them |
| Roots | Latch a chord, press Stop. Live Stop on: it ends. Off: it goes on, and ends when the device is switched off |
| Ripple | Long feedback, then Stop: the trail of echoes plays out and ends. Switched off: it ends at once |

### Audio effects

Put Mix at 0 where there is one: exactly the dry sound. Turn each control quickly on a held tone: no clicks. Automate one.

| Device | Also |
|---|---|
| Pump M, Steps M | **The beat signal (`plugphasor~`) is written from memory and is in no real file we have.** Check that both start on the beat, follow a tempo change and run on at the tempo when Live is stopped. If not, their Tempo mode should still work |
| Clearing M, Cloud M, Sympathy M | They write to memory inside conditions, which only Max can confirm. If one is silent or loud, note which. Freeze must hold for minutes |
| Ember M | Same loudness at Drive 0 and 100 |
| Keepsake M, Ebb | Drive at 100 on bright material: dull and warm, not harsh. The saturation was corrected after a fault that let treble through |
| Snap M | Loud drums can peak above 0 dBFS. Is the default level right? |
| Skew M, Spiral M | Leave them running for ten minutes at high feedback |
| Ebb | Feedback 110 for 20 seconds, volume down first: grows to a steady level. Put 8 on tracks and write down the load |

### Instruments

Equal notes sound equal. Steal voices with more notes than it has. No click at a note, a steal or a dial.

| Device | Also |
|---|---|
| String Machine Lite | After ten silent seconds, a new note joins an ensemble that kept moving. Two keys an octave apart stay locked. Its common part runs outside `poly~` and enters through a second inlet |
| Synth Lite | In Poly, hold three pads, press one, slide another and bend the third. Each gesture should affect only its own note. Set Chord to Minor 7 and Strum to 100 ms. Press one pad, hold the sustain pedal, lift and play a different pad. Listen for unwanted bends in the first chord and check that releasing the pedal clears it |
| Electric Piano Lite | With MPE pads, press one note of a chord: only that note growls. Choose a preset: all dials move. Save, change nothing, reopen: same sound. Fast repeated notes keep time. Does the picture show on Push? |
| Drum Kit Lite | From a clip, play kick, snare and hat at exactly the same time: all three must sound. Press a pad: the drum answers. Choose a kit: all dials move; does one Undo take it back? Five more points are in `devices/rudiment_m/NOTES.md` under "Check first in Live" |
| Bass Synth Lite, Kick Lite | Set Slide By to Overlap on Bass Synth Lite and enable Legato on Kick Lite. Overlapping notes should slide and separate notes should strike again |
| Drone Synth Lite | Hold off after a long drone: fades, and the load falls |
| Wind & Rain Lite, Bells & Mallets Lite, Phase Synth Lite | Hold eight notes for a minute |

### MIDI Tools

Turning a control rewrites the notes at once. Undo gives the original back. Select only part of a clip: nothing outside changes. Change Seed and back: the same result.

| Device | Also |
|---|---|
| Walker | It should read the chords you select. **We do not know whether Live gives a Generator the selected notes, or keeps them when it writes** |
| Progress | A diminished chord shows the signs ° and ø |
| Doctor, Remap, Motif, Voicelead | Use a real clip with chords. Remap names the key it guessed |
| Mutation, Learner, Ghost, Pocket | With Seed at 0 or automatic, each use gives another result |
| Hook, Acidline, Automaton, Beatmap, Spokes | Selection of one bar in a longer clip |

## 5. Claims to compare

The one-sentence summaries say what Live's own devices cannot do. Those statements come from research notes and general knowledge, not from trying. While you are in Live, read the summary in `index.json` for each device and strike what is wrong. Most doubtful: Condition (clip chance), Ripple (Note Echo), Remap (Fit to Scale), Motif (Invert, Reverse), One Key (Expressive Chords), Bells & Mallets Lite (Collision), and every "no such instrument in Live".

## Afterwards

- All of a device's lines work: write your Live version and the date into `opened_in_live` in its `device.py`, and build again.
- Something fails: give the notes to whoever maintains `Technical/m4l`. The table "Differences from real devices" in `DEVICE_GUIDE.md` names the likely cause for most failures.
