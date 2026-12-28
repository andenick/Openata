# Racks for Ableton Live

**Untested in Live.** Nobody has loaded these files in a real Live yet. They were made by the program `common-tone-loader` and taken apart again to check them. They need the Common Tone plugins to be installed.

| Folder | What |
|---|---|
| `Test in Live` | Five files for the first test: an instrument (Club kick), a synth to try with MPE on Push 3 (Evening brass), an effect (Kick harmonics), a track with two plugins (Low end in order), and the second format, `.vstpreset` |
| `Common Tone/Kits` | The 28 kits, one Rack for each track. Each folder has a `Read me.txt` with the tempo and what to do by hand |

Copy a folder into your User Library, or drag single files onto Live. What to look for is in [LOADER.md](../../Technical/docs/LOADER.md#the-test-in-a-real-live).

These Racks are made by Common Tone, not by Ableton. If one does not load, tell us, not Ableton.

## Make them again

The files follow the presets and the plugin IDs of the day they were made. After a change of either, make them again. This also makes the other 2,300 Racks, which are not kept here:

```
common-tone-loader export "kit: *" --tree --replace --to Outputs/live_library
common-tone-loader export "thud: Club kick" "vesper: Evening brass" "ember: Kick harmonics" "kit: Low end in order / Kick" --replace --to "Outputs/live_library/Test in Live"
common-tone-loader export "thud: Club kick" --format vstpreset --replace --to "Outputs/live_library/Test in Live"
common-tone-loader export all --tree --to SOME_FOLDER
common-tone-loader check Outputs/live_library
```
