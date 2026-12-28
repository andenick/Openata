# Test robot for Ableton Live

A program works a test Set in Live 12, so that a person only has to play and to listen. **It has never met a real Live.** Everything below was tried against a stand-in only. The plan of the day is in [LIVE_DAY.md](../../docs/LIVE_DAY.md).

| Part | What it is |
|---|---|
| `OpenataTestRobot/` | Runs inside Live as a control surface. Copied into `User Library/Remote Scripts` |
| `run.py` | The commands. `python run.py --help` lists them |
| `checks.py`, `session.py`, `phrases.py`, `listening.json` | The checks a to h, what they play, and the listening round |
| `offline.py` | Loads the installed `.clap` file without Live: names, controls and sound of the very same build |
| `measure.py` | Reads sound files, compares level, colour, pitch, delay and clicks |
| `look_around.ps1` | Reads what matters on the PC. **Untested**: no PowerShell was at hand |
| `stand_in/`, `tests/` | The stand-in for Live, and the tests |
| `catalogue_fallback.json` | The list of plugins of 28 December 2026, used only if `prepare` was not run |

It needs Python 3.9 or later and nothing else.

## Match the audio settings

Keep Live's audio preferences as they are. Copy the current sample rate in Hz and buffer in frames. For example, from this folder run

```sh
python run.py prepare --library /path/to/Openata.clap --rate 44100 --buffer 128
python offline.py list --library /path/to/Openata.clap
python offline.py play synth test.wav --library /path/to/Openata.clap --rate 44100 --buffer 128
```

`prepare` reads the actual CLAP descriptors, controls and latency. For the new library this lists 54 native tools. Add slugs after `prepare` to render a subset, for example `prepare synth delay`. The catalogue still includes every tool. Instruments play a scale and chords, drums start on MIDI key 36, and effects receive a stereo test signal. Max devices use the separate `f` check.

The default is 48,000 Hz and 256 frames. Both flags also work with `offline.py catalogue catalogue.json`. The catalogue records the rate, maximum block size and latency in samples at that rate. The older `latency_at_48k` field keeps a separate 48 kHz reading. Processing may use a shorter block at the start of playback or end of a take.

Live comparisons use the rate in the actual recording. The robot cannot read the audio interface buffer from Live. It reuses the prepared buffer for offline references unless you supply `--buffer` again. Reference files are separate for each build, rate and buffer. Use `--again all` to repeat completed Live checks with changed settings. For `g-many`, always supply the current buffer explicitly.

## What it may and may not do

- It listens on 127.0.0.1 only and lets one client in, with a key that is new at every start. The key is in `connection.json` in the work folder. A wrong first line ends the connection; ten of them close the door until the control surface is chosen again.
- Until a client is there it does nothing.
- It changes nothing in a Set with tracks that it did not make. A new Set always has empty tracks: `--empty-tracks-ok` allows those. `--any-set` allows a Set with music in it, and even then only the robot's own tracks are touched. Both are for the owner to decide.
- Its tracks are called `ROBOT 1 ...` and carry a hidden mark. A track that somebody renames is no longer its own.
- On the Main track it adds a limiter and turns the volume down to -12 dB, never up. `clean` puts both back. `clean` also deletes the robot's tracks.
- It cannot save, open or close a Set, and it does not touch Live's settings. Messages with a choice are left to the owner. `undo` steps back at most as often as the robot has changed something. Live has one history for everybody: if the owner did something after the robot, that goes first.
- It does change the tempo of the test Set to 120.

## Results

`work/results/` holds one table (`.md`) and one data file (`.json`) for each check; `python run.py status` puts all into `ALL.md`. They are written after every item. If Live stops, the item is marked **LIVE STOPPED** and skipped from then on; the rest goes on when Live is back. `--again crash`, `--again fail` or `--again NAME` tries again.

"pass" means: the numbers fit. "a person must look" means: something differs and somebody has to decide. **No number says that a sound is good.**

How sound is compared: each plugin plays the same notes three times without Live. How far these three differ is what the plugin owes to chance. Live's recording may differ by 1 dB in level, 1.5 dB in colour (third-octave bands) and 5 cents in pitch, or by twice that chance, whichever is more.

## What it cannot do

- Write bend, slide or pressure for single notes: Live 12.3.6 has no call for it. `hand` records one gesture from Push, `hand-all` copies it to every instrument.
- Save and open a Set, export, scan for plugins, choose buffer size or audio device. The owner does that.
- Look at windows. Size, sharpness and Push's display are for the owner's eyes.
- Open Max MIDI tools (generators, transformations). It only finds them in the browser.
- Hear dropouts at the output. It reads Live's load and asks the owner.

## Live's interface: what we use and how sure we are

Sources: **[read]** Live 12.3.6's own lists with their descriptions, in the package `ableton-live-stubs` 12.3.6 (MIT), or the source that the row names. **[snippet]** only seen in search results. **[memory]** from memory, not confirmed. "Read" means that the call exists and is described, not that we have used it.

| Object | What | Source | Without it |
|---|---|---|---|
| Application | `get_major_version`, `get_minor_version`, `get_bugfix_version`, `browser` | [read] | none, needed |
| Application | `get_version_string`, `get_build_id`, `get_variant`, `unavailable_features`, `number_of_push_apps_running`, `control_surfaces` | [read] | left out of `about` |
| Application | `open_dialog_count`, `current_dialog_message`, `current_dialog_button_count`, `press_current_dialog_button` | [read] | messages are not seen; the owner looks |
| Application | `average_process_usage`, `peak_process_usage` | [read] | no load numbers; the scale (1 or 100) is not written down, values up to 2 are taken as parts of 1 |
| Browser | `plugins`, `user_library`, `max_for_live`, `audio_effects`, `instruments`, `midi_effects`, `current_project` | [read] | that place is refused, the rest goes on |
| Browser | `load_item`, `hotswap_target` | [read] | loading: none, needed; hotswap: skipped |
| BrowserItem | `name`, `children`, `is_loadable`, `is_folder`, `uri` | [read] | `uri` left empty, the others needed |
| Song | `tracks`, `return_tracks`, `master_track`, `view`, `tempo`, `is_playing`, `current_song_time`, `start_playing`, `stop_playing`, `stop_all_clips`, `clip_trigger_quantization`, `metronome` | [read] | none, needed |
| Song | `create_midi_track`, `create_audio_track` | [read] | if nothing comes back, the last track of the list is taken |
| Song | `delete_track`, `duplicate_track`, `begin_undo_step`, `end_undo_step`, `undo`, `can_undo` | [read] | none, needed |
| Song | `file_path`, `count_in_duration` | [read] | left out of `about` |
| Song.View | `selected_track` | [read] | none, needed |
| Track | `_live_ptr` | [read] | objects are compared directly |
| Track | `name`, `devices`, `clip_slots`, `mixer_device`, `has_midi_input`, `arm`, `can_be_armed`, `current_monitoring_state`, `stop_all_clips`, `delete_device` | [read] | none, needed |
| Track | `set_data`, `get_data` | [read] | the number in the track's name alone marks it |
| Track | `insert_device` | [read] | the limiter is loaded through the browser |
| Track | `arrangement_clips`, `is_foldable` | [read] | group tracks count as used |
| Track | `available_input_routing_types`, `available_input_routing_channels`, `input_routing_type`, `input_routing_channel` | [read] | none, needed for recordings |
| Track | `output_meter_level`, `performance_impact` | [read] | left empty |
| RoutingType | `display_name`, `category` | [read] | `category`: by the name 'Resampling' |
| RoutingType | `attached_object` | [read] | by the name of the track |
| RoutingChannel | `display_name` | [read] | none, needed |
| MixerDevice | `volume` | [read] | none, needed |
| ClipSlot | `has_clip`, `clip`, `create_clip`, `delete_clip`, `duplicate_clip_to`, `fire`, `is_recording` | [read] | none, needed |
| ClipSlot | `create_audio_clip` | [read] | the owner drags the file in |
| Clip | `name`, `looping`, `length`, `is_recording` | [read] | none, needed |
| Clip | `add_new_notes`, `get_all_notes_extended` | [read] | the older `set_notes` and `get_notes` |
| Clip | `file_path` | [read] | the recording is reported without a file |
| Clip | `warping`, `sample_rate`, `sample_length`, `gain_display_string` | [read] | `warping` needed for sound files, the others left empty |
| Clip | `automation_envelope`, `create_automation_envelope` | [read] | none, needed for g-automation |
| Envelope | `insert_step`, `value_at_time` | [read] | none, needed for g-automation |
| Device | `name`, `class_name`, `type`, `parameters`, `can_have_chains` | [read] | none, needed |
| Device | `class_display_name`, `is_active`, `latency_in_samples`, `latency_in_ms` | [read] | left empty |
| PluginDevice | `get_parameter_names` | [read] | left empty |
| RackDevice | `chains`, `macros_mapped` | [read] | `macros_mapped`: all eight macros are tried |
| Chain | `devices` | [read] | none, needed |
| DeviceParameter | `name`, `value`, `min`, `max`, `is_quantized`, `str_for_value` | [read] | none, needed |
| DeviceParameter | `original_name`, `is_enabled`, `value_items` | [read] | left out |
| DeviceParameter | `automation_state`, `re_enable_automation` | [read] | none, needed for g-automation |

How Live and a control surface meet:

| What | Source | Without it |
|---|---|---|
| `create_instance(c_instance)` in `__init__.py`, folder in `User Library/Remote Scripts` | [read] | described in a public guide and used by MIT projects; none, needed |
| `c_instance.song()`, `log_message`, `show_message` | [read] | as above; messages are skipped if they fail |
| `update_display()` about ten times a second | [read] | the clock if there is no timer |
| `disconnect`, `build_midi_map`, `receive_midi`, `refresh_state`, `connect_script_instances`, `port_settings_changed`, `can_lock_to_devices`, `suggest_input_port`, `suggest_output_port`, `suggest_map_mode`, `suggest_needs_takeover` | [read] | Live calls them; all are there and do nothing |
| `supports_pad_translation` | [memory] | Live may ask for it; answers no |
| `Live.Base.Timer(callback, interval, repeat, start)` | [read] | `update_display` |
| `Live.Clip.MidiNoteSpecification(pitch, start_time, duration, velocity)` | [read] | `Clip.set_notes` |
| `Clip.set_notes`, `Clip.get_notes` | [memory] | only used if the newer calls are missing |

What we expect of Live beyond these names:

| We expect | Source | If it is not so |
|---|---|---|
| A plugin is ready when `load_item` returns | [read] in an MIT project that tried it on Live 12.4 | waits up to 60 s for the device to appear |
| Our plugins stand under Plug-Ins > VST3 > maker > name | [read] in the same project | searches the whole tree by name and notes where it found them |
| The input channel is called 'Post FX' | [snippet] | any channel; the dry sound shows whether its level is right; `--route resampling` |
| Controls of a VST3 run from 0 to 1, also those with steps | [read] in our wrapper's code | uses the range that Live reports |
| The first control of a device is Live's own 'Device On' | [memory] | our first control is searched by its name |
| A clip and a recording fired together start on the same bar | [memory] | the dry sound recorded next to it measures the true start |
| A copied track carries the plugin's state along | [memory] | saving and opening the Set by hand (keep-set) |
| A clip that is copied to another track keeps bend, slide and pressure of each note | [memory] | the owner plays the gesture on each instrument |
| Recordings of a Set that was never saved go to a temporary folder | [snippet] | the owner saves an empty Set in the test folder first |
| Live's log is `Preferences/Log.txt` and holds errors of control surfaces | [read] | `why` prints nothing |

## Tests

    cd Technical/checks/live_robot/tests
    python -m unittest

78 tests, about four minutes; one of them needs `LIVE_STUBS`. They need neither Live nor our library: small toy plugins stand in for ours. The stand-in is strict where Live is strict (one thread, known names, ranges, late answers) and can crash, forget, swap and delay on demand. Set `LIVE_STUBS` to the folder `Live-stubs` of the package to hold the table above against Live's own lists as well.

The stand-in can also run our real library: `python stand_in/world.py settings.json`; `tests/helpers.py` shows the settings.

## What was tried on 28 December 2026, without Live

- All 70 plugins of that day ran through the checks a to f in the stand-in, at 48 kHz: loading, controls, copying, sound, three Racks, 47 Max devices as empty shells. This proves the path of commands and files. It says nothing about Live, and nothing about how our plugins behave inside it.
- **False alarms.** A plugin in Live has been running for a while when its first note comes, so chance falls out differently than in the reference. With such a take, 68 of 70 plugins passed; `bowl` and `whirl` were at the edge. If these two say "a person must look", listen first.
- **Is the comparison awake?** 35 plugins, 3 dB quieter: noticed 34 times (not in `twin`, which varies that much by itself). The first control moved to its end: noticed 27 times. The other eight controls do nothing to this test sound, such as the depth of a ducker without a sidechain. Stereo width is not compared at all.

## FX Stack session

Use a new work folder for the separate insert so the 54-tool catalogue and earlier results remain available. With the matching installed CLAP and your actual Live settings, try `python run.py prepare --work stack-work --library "/path/to/Openata FX Stack.clap" --rate 44100 --buffer 128`. Substitute the interface's current rate and buffer. This stage is offline. It reads the controls of the packaged insert and renders its default sound.

For a Live session use the usual disposable Set procedure above, the same work folder on every command and an empty dedicated test library. Supply `--racks` pointing to `Outputs/Openata FX Stack/Racks` when installing the test robot. Supply the same `--user-library` to the **e** check to identify Audio Effect Racks from the files. For Stack, each Wet A–F macro must move its corresponding native Mix A–F parameter. Stack mix and Output must match by name.

Make the standard Max device visible in the User Library. The **f** check accepts `--max-index "path/to/Outputs/Openata Extras/FX Stack/index.json"`. A CLAP instrument is unnecessary for this audio-only Max check. This index checks 36 exposed controls. Verify the hidden order separately on save/reopen. The [hardware checklist](../../../Outputs/Openata%20FX%20Stack/LIVE_SESSION.md) covers panel positions, the effects of automation, controller banks, local time and the opt-in display. No computer-side test can establish standalone operation.
