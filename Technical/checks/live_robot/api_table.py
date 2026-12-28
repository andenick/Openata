"""Every part of Live's interface that the robot uses, how sure we are of it, and what happens
without it. The tests hold this list against the robot's code, against the stand-in, and, if
LIVE_STUBS names the folder `Live-stubs` of the package ableton-live-stubs, against Live 12.3.6's
own lists.

    python api_table.py          prints the table of README.md
"""

READ, SNIPPET, MEMORY = "[read]", "[snippet]", "[memory]"

# Group, names, source, what the robot does if it is missing or behaves differently
CALLS = [
    ("Application", "get_major_version get_minor_version get_bugfix_version browser", READ, "none, needed"),
    ("Application", "get_version_string get_build_id get_variant unavailable_features number_of_push_apps_running control_surfaces", READ, "left out of `about`"),
    ("Application", "open_dialog_count current_dialog_message current_dialog_button_count press_current_dialog_button", READ, "messages are not seen; the owner looks"),
    ("Application", "average_process_usage peak_process_usage", READ, "no load numbers; the scale (1 or 100) is not written down, values up to 2 are taken as parts of 1"),
    ("Browser", "plugins user_library max_for_live audio_effects instruments midi_effects current_project", READ, "that place is refused, the rest goes on"),
    ("Browser", "load_item hotswap_target", READ, "loading: none, needed; hotswap: skipped"),
    ("BrowserItem", "name children is_loadable is_folder uri", READ, "`uri` left empty, the others needed"),
    ("Song", "tracks return_tracks master_track view tempo is_playing current_song_time start_playing stop_playing stop_all_clips clip_trigger_quantization metronome", READ, "none, needed"),
    ("Song", "create_midi_track create_audio_track", READ, "if nothing comes back, the last track of the list is taken"),
    ("Song", "delete_track duplicate_track begin_undo_step end_undo_step undo can_undo", READ, "none, needed"),
    ("Song", "file_path count_in_duration", READ, "left out of `about`"),
    ("Song.View", "selected_track", READ, "none, needed"),
    ("Track", "_live_ptr", READ, "objects are compared directly"),
    ("Track", "name devices clip_slots mixer_device has_midi_input arm can_be_armed current_monitoring_state stop_all_clips delete_device", READ, "none, needed"),
    ("Track", "set_data get_data", READ, "the number in the track's name alone marks it"),
    ("Track", "insert_device", READ, "the limiter is loaded through the browser"),
    ("Track", "arrangement_clips is_foldable", READ, "group tracks count as used"),
    ("Track", "available_input_routing_types available_input_routing_channels input_routing_type input_routing_channel", READ, "none, needed for recordings"),
    ("Track", "output_meter_level performance_impact", READ, "left empty"),
    ("RoutingType", "display_name category", READ, "`category`: by the name 'Resampling'"),
    ("RoutingType", "attached_object", READ, "by the name of the track"),
    ("RoutingChannel", "display_name", READ, "none, needed"),
    ("MixerDevice", "volume", READ, "none, needed"),
    ("ClipSlot", "has_clip clip create_clip delete_clip duplicate_clip_to fire is_recording", READ, "none, needed"),
    ("ClipSlot", "create_audio_clip", READ, "the owner drags the file in"),
    ("Clip", "name looping length is_recording", READ, "none, needed"),
    ("Clip", "add_new_notes get_all_notes_extended", READ, "the older `set_notes` and `get_notes`"),
    ("Clip", "file_path", READ, "the recording is reported without a file"),
    ("Clip", "warping sample_rate sample_length gain_display_string", READ, "`warping` needed for sound files, the others left empty"),
    ("Clip", "automation_envelope create_automation_envelope", READ, "none, needed for g-automation"),
    ("Envelope", "insert_step value_at_time", READ, "none, needed for g-automation"),
    ("Device", "name class_name type parameters can_have_chains", READ, "none, needed"),
    ("Device", "class_display_name is_active latency_in_samples latency_in_ms", READ, "left empty"),
    ("PluginDevice", "get_parameter_names", READ, "left empty"),
    ("RackDevice", "chains macros_mapped", READ, "`macros_mapped`: all eight macros are tried"),
    ("Chain", "devices", READ, "none, needed"),
    ("DeviceParameter", "name value min max is_quantized str_for_value", READ, "none, needed"),
    ("DeviceParameter", "original_name is_enabled value_items", READ, "left out"),
    ("DeviceParameter", "automation_state re_enable_automation", READ, "none, needed for g-automation"),
]

# Not objects of the Set: how Live and a control surface meet. The package does not hold these.
FRAME = [
    ("`create_instance(c_instance)` in `__init__.py`, folder in `User Library/Remote Scripts`", READ, "described in a public guide and used by MIT projects; none, needed"),
    ("`c_instance.song()`, `log_message`, `show_message`", READ, "as above; messages are skipped if they fail"),
    ("`update_display()` about ten times a second", READ, "the clock if there is no timer"),
    ("`disconnect`, `build_midi_map`, `receive_midi`, `refresh_state`, `connect_script_instances`, `port_settings_changed`, `can_lock_to_devices`, `suggest_input_port`, `suggest_output_port`, `suggest_map_mode`, `suggest_needs_takeover`", READ, "Live calls them; all are there and do nothing"),
    ("`supports_pad_translation`", MEMORY, "Live may ask for it; answers no"),
    ("`Live.Base.Timer(callback, interval, repeat, start)`", READ, "`update_display`"),
    ("`Live.Clip.MidiNoteSpecification(pitch, start_time, duration, velocity)`", READ, "`Clip.set_notes`"),
    ("`Clip.set_notes`, `Clip.get_notes`", MEMORY, "only used if the newer calls are missing"),
]

# What the words above do not say, and what we build on all the same.
BELIEFS = [
    ("A plugin is ready when `load_item` returns", "[read] in an MIT project that tried it on Live 12.4", "waits up to 60 s for the device to appear"),
    ("Our plugins stand under Plug-Ins > VST3 > maker > name", "[read] in the same project", "searches the whole tree by name and notes where it found them"),
    ("The input channel is called 'Post FX'", SNIPPET, "any channel; the dry sound shows whether its level is right; `--route resampling`"),
    ("Controls of a VST3 run from 0 to 1, also those with steps", "[read] in our wrapper's code", "uses the range that Live reports"),
    ("The first control of a device is Live's own 'Device On'", MEMORY, "our first control is searched by its name"),
    ("A clip and a recording fired together start on the same bar", MEMORY, "the dry sound recorded next to it measures the true start"),
    ("A copied track carries the plugin's state along", MEMORY, "saving and opening the Set by hand (keep-set)"),
    ("A clip that is copied to another track keeps bend, slide and pressure of each note", MEMORY, "the owner plays the gesture on each instrument"),
    ("Recordings of a Set that was never saved go to a temporary folder", SNIPPET, "the owner saves an empty Set in the test folder first"),
    ("Live's log is `Preferences/Log.txt` and holds errors of control surfaces", READ, "`why` prints nothing"),
]


def members():
    return {(g, n): (tag, without) for g, names, tag, without in CALLS for n in names.split()}


def markdown():
    out = ["| Object | What | Source | Without it |", "|---|---|---|---|"]
    out += ["| %s | %s | %s | %s |" % (g, ", ".join("`%s`" % n for n in names.split()), tag, w) for g, names, tag, w in CALLS]
    out += ["", "How Live and a control surface meet:", "", "| What | Source | Without it |", "|---|---|---|"]
    out += ["| %s | %s | %s |" % row for row in FRAME]
    out += ["", "What we expect of Live beyond these names:", "", "| We expect | Source | If it is not so |", "|---|---|---|"]
    out += ["| %s | %s | %s |" % row for row in BELIEFS]
    return "\n".join(out)


if __name__ == "__main__":
    print(markdown())
