# Live probe

A test plugin with one job: it answers the questions of [REBUILD.md](../../docs/REBUILD.md), section 8.4, in a real Live 12 with a Push. **It has never met a real Live.** What Live does is open until you have seen it. The probe is not part of the suite, the installer or the list of plugins. It uses no network.

One file holds five plugins:

| Plugin | For |
|---|---|
| **Openata Probe** (effect, 32 controls) | Mode, texts, names, "not automatable", delay |
| **Openata Probe Keys** (instrument, 64 controls) | Sidechain, notes, MPE |
| **Openata Probe 128 9B12...** (effect, 128 controls) | How many controls Live shows, how much of a long name |
| **Openata Probe Notes In** (effect, 8 controls) | Notes into an effect |
| **Openata Probe Outs** (instrument, 8 controls, maker "Openata More") | Four more outputs |

**Counting texts.** Many texts end in signs that count: `1` to `9`, then `A` for ten, `1` to `9`, `B` for twenty, up to `F` for sixty. The last sign that you can read is the length that fits. `37 456789A12` is complete with 12 signs.

## Put it in place

VST3, in PowerShell **as administrator**, from the folder that holds the two files. Close Live first.

    Copy-Item -Recurse -Force .\OpenataProbe.vst3 "C:\Program Files\Common Files\VST3\"

The `.clap` file is for the robot, which reads it without Live from any folder. It needs no installing. If you want it in the usual place all the same:

    New-Item -ItemType Directory -Force "C:\Program Files\Common Files\CLAP" | Out-Null
    Copy-Item -Force .\OpenataProbe.clap "C:\Program Files\Common Files\CLAP\"

Then start Live, Settings > Plug-Ins > Rescan. The probe has no signature. **If Windows or Smart App Control refuses it: do not switch anything off. Stop and write it down.**

Take it away, with Live closed, as administrator:

    Remove-Item -Recurse "C:\Program Files\Common Files\VST3\OpenataProbe.vst3"
    Remove-Item "C:\Program Files\Common Files\CLAP\OpenataProbe.clap"

It leaves one file behind: `openata-probe-report.txt` in the user's temp folder.

## Do this, look here, write down this

Use a new Set. Turn the monitor knob down before you switch a tone on. Look at three places: Live's device panel, the Push, and the probe's window. In Live, press the triangle in the title bar of the device to see its controls. **After each number press "Copy report", paste it into the notes, then press "Count anew".**

| # | Do | Look | Write down | Decides |
|---|---|---|---|---|
| 1 | **Texts.** Openata Probe on an audio track. Turn *Mode* (control 9) on the Push through all five modes. Then the same in Live, then with the buttons in the window | Do the texts of Knob 1 to 8 change on their own? What is the last sign you can read? The window shows the full text, and "texts asked": how often Live asked for them | Live: yes/no, last sign. Push: yes/no, last sign. "Texts asked" | How Mode is offered. Cut texts: shorter names |
| 1b | If they do not change: set *After change* to "Texts, move knobs", turn *Mode* again | The same | Does that help? | The way round it |
| 2 | **Names.** *After change* to "Texts and names". Turn *Mode* | Does "Knob 1" become "Twelve 1"? At once, after selecting the device again, or never? | Live, Push | Names that follow the mode. Nothing depends on it |
| 3 | **Not automatable.** Look for *Automatable* and *Not automatable* | Are both there? Can you turn both? Press A in Live: which one can be chosen for an automation lane? | Live, Push, lane | How Mode is marked |
| 4 | **Gap.** Two tracks with a probe each, *Tone* on in the second only. Play. In the first turn *Delay* to 82, 1024, 4096, and back to 0. Then *Tone* on in the first only, and again | Does the tone of the other track stop, too? "Gap", "song jumped", and "longest pause" in the window of the **other** probe | Gap in ms for each step. Does everything stop, or one track? | The spectral modes. A long gap: pad the delay instead |
| 4b | *Told by* to "Latency only", and again | Shorter? Hold the mouse over the title of the device: does Live know the new delay? | Gap, delay that Live shows | Whether a restart is needed at all |
| 5 | **Macros.** Put the probe in a Rack. Map Macros 1 to 8 to Knob 1 to 8. *Own positions* on. Turn *Mode* | Do the knobs stay at their new places? "Pulled back n of 8". Then touch one macro: does its knob jump? | n of 8, for Racks and without a Rack | Racks, or preset files instead. Also the Sound knob: *Mode* is a knob that moves others |
| 6 | **Sidechain.** Openata Probe Keys on a MIDI track. Look for a sidechain choice in its title bar or its routing. Send it a loud track | *Side level* and "sidechain blocks" in the window. Play a note: is there sound? "Refused blocks" that grow mean that Live gave another number of inputs than we declared | Is there a choice? Level? Sound? Refused blocks | Capture |
| 7 | **Drop.** First a sound file from Windows Explorer onto the window, as a check. Then a file from Live's browser, then an audio clip, then a MIDI clip | The window shows the path of what came. It is not in the report. "Drags in" counts even if nothing is accepted | For each of the four: path, only "drags in", or nothing | Sampler, step 1 |
| 8 | **Start and stop.** Nothing new: play, stop, change the buffer size, switch the device off and on, freeze the track, export ten seconds. A report after each | "Last calls": what Live called, on which thread. Block sizes, "uneven" | The reports | What an engine may rely on; `ct-core` |
| 8b | **MPE.** Keys, play the Push with slide and bend. Then the same with *Enable MPE Mode* on (right click on the title bar) | "Per note" or "MIDI"? With an id? Which channels? | A report with MPE off, one with MPE on | How touch reaches 29 instruments |
| 9 | **Lengths.** The plugin with the long name: browser, title bar, Push. Openata Probe, controls 25 to 29 (long names) and 30 to 32 (units) | The last sign | A number for each place | Names of tools and controls |
| 10 | **128 controls.** Load it, do not press Configure | Is the panel empty? Do 63, 64, 65 show? Then Configure, click some knobs in the window. The same with Keys, which has exactly 64 | Number of controls shown, both plugins | At most 64 controls, and one free for Mode |
| 11 | **Two paths.** A Rack with two chains: one empty, one with the probe at 4096. Send a click through | One click or two? | One or two. Again with "Latency only" | Dry branches |
| 12 | **Order.** Look at Plug-Ins in the browser | Four plugins name "Openata" as their maker, *Openata Probe Outs* names "Openata More". Are they in two groups, in one, or under the name of the file? | What you see | "Openata" and "Openata More" |
| 13 | **Notes into an effect.** Openata Probe Notes In: is it among the effects or the instruments? Put it on an audio track with a sound. Then a MIDI track with a clip: *MIDI To* the audio track, and look for the plugin in the second menu. Then the same with the Push playing the MIDI track | Does Live load it as an effect, and does the sound go through? Does control 1, *Notes*, count? Each note also sounds as a plain tone | Effect or instrument. For the clip and for the Push: notes yes/no, *Last key* | A note input for effects: in the first release or never |
| 14 | **More outputs.** Openata Probe Outs on a MIDI track. Play a note: is there sound? "Refused blocks" must stay 0. Then a new audio track, *Audio From* the MIDI track: does the second menu offer Out 2 to Out 5? Choose one, monitor In, switch its *Tone in Out ...* on | Do you hear the tone there, and only there? Compare "outputs" and "no address" in the window before and after you choose an output. Look at Live's CPU meter with nothing chosen | Offered yes/no, names in the menu, tone in the right track, both lines before and after | More outputs: in the first release or never |
| 15 | **MPE on a drum pad.** Openata Probe Keys on a pad of a Drum Rack, *Enable MPE Mode* on. Play the pad on the Push, move the finger left and right, then up and down, then press | "Per note": do bend, slide and press count? "Last: channel, key" | A report. Which of the three arrive | Side on drums |

Notes for reading the numbers:

- The hole that you hear in the probe's own sound is the gap **plus** its new delay, because the engine starts again empty. That is what our plugins do today.
- "Gap" is the time from the end of the last block to the start of the next one. A gap of about one buffer is no gap.
- Leave the device switched on. The wrapper passes on nothing from our window while the device is off.
- A program may leave out the address of an input or output that nobody uses. Our common frame does not expect that and would crash. The probe stands in front of it, and counts: "blocks with an input that has no address" in the report, "no address" in the window. Our frame needs the same repair, because the VST3 rules allow it. **If one of the two is not 0, Live does it, and our own plugins can crash Live until then.**
- A VST3 host cannot reach our plugin while it is stopped: the wrapper keeps those calls. So "process while stopped" stays 0 in Live whatever Live does. The same wrapper calls reset itself after every stop.
- Controls 17 to 24 of Openata Probe show *Gap, Jump, Activates, Texts asked, Host writes, Pulled back, Blocks, Events*; 1 to 8 of Keys and of Notes In show the sidechain and the notes, 5 to 8 of Outs the outputs. A program can read them through Live. On the panel they may be old: Live is not told when they change, because that would disturb questions 1 and 2. Only *Side level* of Keys, *Notes* of Notes In and *Outputs given* tell Live, at most twice a second.
- In our window, read the numbers in the picture at the top. The knobs under it only show per cent.
- The presets, undo and Movement buttons belong to our common frame. Leave them alone here. The size button writes our common settings file.

## With the robot

The robot of [live_robot](../live_robot/README.md) can load the probe and read its controls. It needs a second work folder, and the key of the running Live from the first one (copy it again after each start of Live):

    mkdir C:\...\work-probe
    copy C:\...\work\connection.json C:\...\work-probe
    python run.py --work C:\...\work-probe --empty-tracks-ok --library C:\...\OpenataProbe.clap prepare
    python run.py --work C:\...\work-probe --empty-tracks-ok a
    python run.py --work C:\...\work-probe --empty-tracks-ok h-gap probe
    python run.py --work C:\...\work-probe --empty-tracks-ok h-watch probe --note "turn Mode in the window" --seconds 40

`h-gap` tries *Mode*, too, and says that it "says nothing": right, its delay stays 0. `h-watch` lists every text and value that changes in Live.

## Build and test

    python build.py --out FOLDER                                      on Windows (with Visual Studio's C++ tools) or Linux
    cargo test                                                        a small CLAP host inside

The folder has its own workspace and lock file. The frame of our plugins (`ct-plugin/src/audio.rs`, `main_thread.rs`, `window.rs`, `pace.rs`) is compiled in unchanged. So sound, state, window, ports, restart and most controls are those of our real plugins. The probe adds itself: counting; Mode and its texts; new names; the flag "not automatable"; "Latency only"; the note input of the effect; the four more outputs; and listening for drops, because today's frame throws them away.

clap-validator finds two things that are meant to be so. The `param-fuzz` tests of Openata Probe fail because "Latency only" tells a new delay without a restart, which the CLAP rules do not allow. `param-set-wrong-namespace` can fail for Keys and Outs because *Side level* and *Outputs given* move by themselves.
