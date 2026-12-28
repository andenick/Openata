# The first day with a real Live

Nothing of ours has run in Live before this day. A program does the loading, turning and measuring; the owner plays, listens, and clicks what no program may click. **P** = program, started by the agent. **H** = the owner's hands. **E** = the owner's ears. How the program works: [live_robot](../checks/live_robot/README.md).

The commands below run in `Technical/checks/live_robot`. `R` stands for `python run.py --work C:\...\work --empty-tracks-ok`, with a work folder inside the shared folder. `--empty-tracks-ok` is the owner's permission: a new Set has four empty tracks that the program did not make. Every check goes on where it stopped: just start it again.

For the optional insert use the [FX Stack session checklist](../../Outputs/Openata%20FX%20Stack/LIVE_SESSION.md) and a [separate robot work folder](../checks/live_robot/README.md#fx-stack-session). Begin with the standard Max device and the desktop VST3 Racks. Keep the experimental Push display for a separate pass.

## Audio settings for this session

Keep the existing audio device, sample rate and buffer in Live. Write down the rate in Hz and the buffer in samples. Use them for the offline reference and any load comparisons. The installer does not set either value.

For the native Openata preview, open the clock at the bottom right of Volume Shaper and watch the readout during playback. Compare the rate with Live. The maximum and last block describe what the host supplies to the plug-in. They may differ from each other and from the interface buffer.

In a test Set, try a tempo change, a loop jump and a 7/8 bar. Leave **Follow host tempo and meter** on in one instance. Turn it off in a second instance and set a different tempo and meter. Check both after reopening the Set. Restore following in the second instance and confirm it rejoins the first. Try the **Timing** bank on a Max device such as Delay Lite. If you change audio preferences in Live, check the new rate after audio restarts and restore your original preferences when finished.

The robot commands below apply to the earlier Common Tone collection.

## Before anything

| Who | Do |
|---|---|
| H | Save and close every other Set. Close other music programs |
| H | **Ears and speakers.** Apollo monitor knob all the way down. **No headphones** until the first notes (step 9) have been heard quietly from the speakers. The program turns Live's Main track down to -12 dB and puts a limiter there; that does not replace the knob |
| P | `powershell -NoProfile -ExecutionPolicy Bypass -File look_around.ps1`. It only reads. Show the owner the text. It was never tried on Windows: if it stops, read the same things one by one |
| P | With the owner's yes, as these lie outside the shared folder: copy `%APPDATA%\Ableton` to `%APPDATA%\Ableton_copy`, and check that Python 3.9 or later is there (if not, the owner decides about installing it) |
| H | Run our installer and choose VST3, CLAP and Max for Live. Windows asks for permission. **Smart App Control on?** Then Windows may refuse our files, because they are not signed. Do not switch it off for us. Stop here and write it down |

**Undo everything:** `R clean`; close Live without saving; `R uninstall`; Windows Settings > Apps > our entry > Uninstall. Only if Live itself behaves oddly: close it and put `Ableton_copy` back.

## The first 15 minutes: does anything work at all?

| # | Who | Do | We expect | If not |
|---|---|---|---|---|
| 1 | P | `python offline.py list` | All our plugins in a second, without Live | Windows or the build is at fault. Live cannot do better. Stop, send the message |
| 2 | P | `R prepare --rate HZ --buffer FRAMES` with the numbers from Live. Allow 10 to 15 minutes in the background | "Ready", all pass | Look at it first: it will fail in c or d, too |
| 3 | P | `R install --user-library "..." --racks "..\..\..\Outputs\live_library\Test in Live"`. The place is in look_around.txt; the owner allows writing there | "files are in the User Library" | H copies the folder `OpenataTestRobot` into `User Library\Remote Scripts` |
| 4 | H | Start Live. Settings > Plug-Ins: VST3 system folders on, Rescan. Keep the current audio settings | Our name under Plug-Ins | `R why`, then the Windows event log |
| 5 | H | Settings > Link, Tempo & MIDI: a free line, Control Surface **OpenataTestRobot**, Input and Output None. Leave Push's line as it is | No message | Restart Live. `R why` shows Python errors |
| 6 | H | New Set. File > Save Live Set As: `empty` in the shared folder. Recordings then land there | | |
| 7 | P | `R about`, `R protect`, `R a` | Version, limiter true, every plugin "pass" | Nothing found: hold Alt while you press Rescan, look at PluginScanner.txt in look_around |
| 8 | P | `R b tine`, then `R b` (5 to 10 minutes) | pass. "a person must look" is a finding, not a failure | **Live stops:** H starts it, answers **No** to recovering, opens `empty`. The program notes the plugin, leaves it out and goes on |

**If more than ten plugins fail in step 8, stop the plan** and find the common cause. All of them share the same frame.

## The first hour: does it make the right sound?

| # | Who | Do | We expect | If not |
|---|---|---|---|---|
| 9 | P, E | `R c tine thud vesper`. H turns the monitor knob up slowly | A scale and three big chords, clean; pass | Sound but "look": keep the file named in the table, go on. Silence: try `--route resampling` |
| 10 | H | On Push, play Tine: soft, hard, ten fingers, pedal. Two minutes, just play | It feels immediate | Note the latency. Try a smaller supported buffer if needed |
| 11 | H, P | The pattern Rack: LOADER.md, test steps 1 and 2. H builds it, P compares | Lines that differ are ours to fix | |
| 12 | P | `R e` | Racks open, eight macros right | `common-tone-loader learn` with the Rack from step 11 |
| 13 | P | `R c`, `R d`, `R f --max-index ..\..\..\Outputs\max_for_live\index.json` one after another: 13, 12 and 7 minutes | pass, 0 samples late | "late" at the Main output too: a real fault, report it at once |

Step 13 needs nobody. Meanwhile **Push on its own** (page 3), or a break. Do not touch Live while the program records.

## The rest of the day

| # | Who | Do | We expect |
|---|---|---|---|
| 14 | E | The listening round (below) | |
| 15 | H | Push with the computer (below) | |
| 16 | P, H | `R keep-set`. H: Save Live Set As `kept`, close Live, start it, open `kept`. `R keep-compare`, `R clean`. Then open `empty` | Every control where it was |
| 17 | P, H | `R g-automation`. Run `R g-many --buffer FRAMES` with the current buffer. Repeat for other supported sizes if desired. H says if it crackles | Automation reaches the sound; load numbers for 1, 8 and 20 |
| 18 | P, H | `R h-gap`. Then the questions of REBUILD 8.4 by hand: `R h-watch NAME --note "turn Mode in the window" --seconds 40`, while H turns it and looks at the device and at Push | A list of what changed. H answers: do names and texts change, are they cut, do the knobs jump back? |
| 19 | H | By hand: window size and sharpness, space bar with our window in front, sidechain into Berth and into an instrument, a clip dropped on our window, one Drum Rack with our drums on four pads saved in the shared folder | Yes or no to each, in `R answer questions "space bar" pass` |
| 20 | P | `R status`, `R clean`, `R uninstall`. Copy `work\results` | One page with all results |

If time runs out, 14, 15 and 16 come before 17 to 19.

### Between 16 and 17: five trials for the next tools

They decide how the new tools are built ([REBUILD.md](REBUILD.md), sections 8.2 and 8.4). About 85 minutes; if time is short, in this order.

| # | Who | Do | Decides |
|---|---|---|---|
| A | P, H | The test plugin [live-probe](../checks/live-probe/README.md): its list from top to bottom. It takes the place of the hand part of step 18 | How a tool offers its modes, Racks, sidechain, dropped files |
| B | E | `Outputs/listening/film_ideas`, files 01 and 02 first. **Would you want this under your finger?** Then one Instrument Rack with four chains: Vesper "Sub with a knuckle" (keys below C3 only), Rosin "The whole section breathes", Vowel "Oohs behind the lead" 9 dB lower, Loom "Speaking in eighths" 12 dB lower. MPE on for all, pressure to Macro 1, Macro 1 to the four volumes | The sounds of the film instrument. The Rack is weaker than the plan; it cannot cancel it |
| C | P | One Rack with two chains, a drive and an empty one, a click through both | Whether Live lines up parallel chains |
| D | H | Synth Lite on Push: hold a chord, press one finger, slide one, move one sideways. Then "Chord: Minor 7" and one pad | Whether the gestures feel right |
| E | H | The ten questions in [PUSH_GESTURES.md](PUSH_GESTURES.md), section 7, with Vesper, Tine and Synth Lite | Dead ways, curves, left-right on drums |

## Listening round: 12 to 15 minutes, one page

`R listen` loads 14 sounds, `R play 1` plays the first in a loop, `R play 2` the next. About 45 seconds each; first thought counts. Speakers first, comfortable level, do not change it in between. The owner says one word: **keep**, **change** or **drop**, and what is wrong: *harsh, thin, muddy, dull, noisy, clicks, too loud, too soft, lifeless, out of tune*. The agent types `R answer ears "1 Tine" change harsh`.

| # | Sound | Mark | What is wrong | # | Sound | Mark | What is wrong |
|---|---|---|---|---|---|---|---|
| 1 | Electric piano | | | 8 | Bowed string | | |
| 2 | Organ | | | 9 | Voices | | |
| 3 | String machine | | | 10 | Drums | | |
| 4 | Analogue chords | | | 11 | 1 with chorus | | |
| 5 | Bass | | | 12 | 1 with reverb | | |
| 6 | FM line | | | 13 | 10 with compressor | | |
| 7 | Plucked strings | | | 14 | 5 through the amp | | |

These are the plugins as they open, without a factory sound. A verdict on one sound is not a verdict on the plugin. For a fair test of details there is `ct-evaluate listen`, on another day. Then `R clean`.

## Push round

**With the computer.** Our plugins do not get bend per note from Live by themselves: right-click the device's title bar > Enable MPE Mode, or load a Rack of ours, where it should be on.

| # | Do | We expect | Result |
|---|---|---|---|
| 1 | Choose a plugin; look at the display | Eight controls with names and units, same order as in the window | |
| 2 | Turn each encoder slowly, then fast | Fine and wide both useful, no jumping steps | |
| 3 | One pad: soft, hard | Louder and brighter, no holes | |
| 4 | One pad held, press harder (pressure) | The sound opens, no steps | |
| 5 | Two pads, move one finger left and right | Only that note bends. **No knob moves** | |
| 6 | Slide a finger up the pad | The colour changes, that note only | |
| 7 | Touch strip: bend and mod wheel | Back to the exact pitch when let go | |
| 8 | Ten fingers, then the pedal and more | No note cut that you still hold | |
| 9 | First `common-tone-loader install all`: our sounds as Racks with MPE on. P: `R hand vesper --beats 16`; H plays one long note: still, bend, press, slide. P: `R hand-all` (6 minutes) | Every instrument bends | |
| 10 | Four Max devices on a track, rename one | Which name does Push show? | |

**Push on its own.** It plays Max devices, not plugins. Before step 13, H sends a Set with Ebb, Phase Synth Lite and Rungs to Push. Then, without the cable: does each load and sound the same; hold eight notes on String Machine Lite, Phase Synth Lite and Wind & Rain Lite and read the processor load, playing and silent; One Key, Deja and Rungs with a scale set; are Spokes and Pocket there at all? The first four devices to look at are in part 2 of `Technical/m4l/LIVE_TEST_CHECKLIST.md`: they could lose data.

## Results

`R status` fills in the numbers. By hand, one line each:

| Step | pass, look or fail | What we saw | Live, buffer | What next |
|---|---|---|---|---|
| | | | | |
| | | | | |
| | | | | |
