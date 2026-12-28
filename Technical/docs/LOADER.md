# Common Tone Loader

`common-tone-loader` is a small program next to the plugins. It does three things:

- **Find.** Browse every plugin with its picture, all sounds by collection and tag, and the kits. One search covers everything, and a star keeps favourites.
- **Load.** Put a sound or a whole kit into Ableton Live as a Rack: drag it from the window, or add it to your User Library.
- **Check.** Look at the installation, say in plain words what is wrong, and repair what it can.

Nothing goes online. The program has no telemetry and makes no network connections.

**State: the Racks are untested in Live.** They follow files that Live itself saved, and every file is taken apart and checked before you get it. But nobody has loaded one in a real Live yet. The window says so wherever it offers a Rack. [The test](#the-test-in-a-real-live) takes about ten minutes, and it is the most useful thing you can do for this program.

![The loader with a search for "warm pad"](../../Outputs/screenshots/loader_search_light.png)

## Use the window

Start "Common Tone Loader" from the Start menu, the Applications folder, or as `common-tone-loader`.

| Page | What you see |
|---|---|
| Plugins | Every plugin with its picture. Click one to see it on the right, then "See its sounds" |
| Sounds | All factory sounds, and the ones you saved yourself under "Yours". Narrow them on the left by kind, family and collection, and above by tag |
| Kits | Sets of sounds that belong together, one coloured block for each track |
| Favourites | Everything with a star |
| Set up | The check of the installation, the three steps in Live, and your User Library |

Type in the search field on any page to search everything at once, for example "warm pad", "snare" or "house".

### Get a sound into Live

**Drag it (Windows and macOS).** Hold the mouse button on the coloured field "Drag this into Live" and move into Live's window. An instrument goes onto a MIDI track, an effect onto any track that carries sound.

**Or add it to your User Library.** Click "Add to Live's User Library". In Live's browser it is under Places > User Library > Common Tone. If you do not see it after a minute, restart Live. From there it can be loaded from Push as well.

A Rack made from a sound has eight macros. They turn the plugin's first eight knobs, by name, so Push shows them at once. The window lists them with their values. You can switch this off under Set up.

### Get a kit into Live

A kit becomes one Rack for each track. Set the tempo, put each Rack on its own track in the order shown, and look at three things that a Rack cannot hold:

- "(choose Kick as sidechain)" in a name means: open that plugin in the Rack and choose the track as its sidechain.
- "(return track)" and "(Main track)" say where the Rack belongs.
- `Read me.txt` in the kit's folder has the tempo and a hint for each track.

### If something does not work

| You see | Do this |
|---|---|
| Nothing happens when you drop a Rack into Live | Close Live and start it normally, not as administrator. Windows does not allow dragging between the two kinds. Do not start the loader as administrator either |
| "No Ableton User Library was found" | In Live, Settings > Library shows the folder. Type it under Set up, or drop the folder onto the window |
| "This program may not write to ..." | Close Live, then run the Common Tone installer again. It asks for permission, the loader never does |
| Live says a plugin is missing | Open Set up. If all is in order there: in Live, Settings > Plug-Ins > Rescan |
| A Rack does not load, or sounds wrong | Tell us, not Ableton: these Racks are made by Common Tone |

## Use the command line

The same functions, for people who like them and for AI agents. Add `--json` to any command for output that programs can read.

```
common-tone-loader list [plugins | sounds | kits | favourites | groups | tags] [--plugin P] [--group G] [--tag T]
common-tone-loader search warm pad [--limit 20]
common-tone-loader show "kit: Low end in order"
common-tone-loader export "thud: Club kick" --to FOLDER [--format vstpreset] [--tree] [--replace] [--no-macros]
common-tone-loader install "thud: Club kick" "kit: Low end in order" [--library FOLDER] [--no-macros]
common-tone-loader install --update
common-tone-loader remove
common-tone-loader doctor [--repair [--delete-copies]] [--source FOLDER]
common-tone-loader favourite "thud: Club kick" [--remove]
common-tone-loader check FILES_OR_FOLDERS
common-tone-loader compare RACK_SAVED_BY_LIVE.adg
common-tone-loader learn RACK_SAVED_BY_LIVE.adg | --forget
common-tone-loader picture "thud: Club kick" --out thud.png [--light]
common-tone-loader open "thud: Club kick" | --search "warm pad" | --page set-up
```

Names: `thud` is a plugin, `thud: Club kick` a sound, `kit: Low end in order` a kit, `kit: Low end in order / Bass` one track of it. `"thud: *"` is a plugin with all its sounds, `"kit: *"` all kits, `favourites` your favourites, `all` everything. A name that is nearly right gets a hint. `open` starts the window at that place. A command that fails, and a `doctor` that finds a problem, end with 1.

`Outputs/live_library` in the repository holds a small test pack made with these commands. The whole library is not kept there, because `export all --tree --to FOLDER` makes it in seconds from the presets as they are now.

![A kit in the loader](../../Outputs/screenshots/loader_kits_dark.png)

## What it writes, and where

| What | Where |
|---|---|
| Racks | `User Library/Common Tone/Sounds`, `Effects` and `Kits` |
| The list of those files | `User Library/Common Tone/Files of Common Tone.txt` |
| Racks that you dragged | `Dragged Racks` in Common Tone's own folder. Live may read them again, so they stay |
| Favourites and choices | `favourites.json` and `loader.json` in the same folder |

Common Tone's own folder is `%APPDATA%\Common Tone` on Windows, `~/Library/Application Support/Common Tone` on macOS and `~/.config/Common Tone` on Linux.

Your User Library belongs to you. The loader replaces and deletes only files that are on its list and unchanged. If you changed one of our Racks, an update renames yours to "Name (my version).adg" and puts the new one next to it. Max for Live devices follow the installers' list and rules (`Technical/packaging/devices.py`).

The User Library is found the way the installers find it: the newest Live's `Library.cfg` names it, a folder that you choose under Set up comes first, and a library that cannot be reached is never made anew somewhere else.

## The check

The check reads `Technical/packaging/parts.json`, the same description of folders that the installers use, and follows the rules of `install.py doctor`. It adds three things: it asks the installed VST3 file which plugins it holds and compares them with the ones the Racks need, it looks after the Racks in your User Library, and it warns when the loader runs as administrator.

It can repair these, each only after a click or with `--repair`. `--repair` mends what is broken or old. It does not add parts that you left out:

- put a plugin file in its place, if there is a fresh copy next to the loader or in a folder you name with `--source`
- delete a second copy that hides the right one. The window asks twice, the command line wants `--delete-copies`
- install or update the Max for Live devices
- update the Racks

It never asks for administrator rights and never tells you to switch off SmartScreen, Smart App Control or Gatekeeper.

## The test in a real Live

Use an empty Set and save other work first. Stop at the first step that fails and tell us which one it was, with your system and Live version. Best is the oldest Live 12 you have, on Windows.

| # | Do | What it decides |
|---|---|---|
| 1 | In Live, put Thud on a track. In its window choose "Club kick". Press Ctrl or Cmd and G to group it into a Rack. Map its first eight knobs to the eight macros. Save the Rack with the disk symbol | This is the pattern for everything else |
| 2 | Run `common-tone-loader compare` with that file, and send us the output and the file | Every line is something we may have wrong |
| 3 | With the loader, add "Club kick" of Thud to the User Library and load it from Live's browser | Does Thud appear, does its window say "Club kick", and does it sound the same as in step 1? |
| 4 | Turn the macro Punch. Then choose another preset in Thud's own window | Do the macros follow, or do they pull the knobs back? If they do, switch the macros off under Set up and tell us |
| 5 | Load "Kick" from the kit "Low end in order" or another track with two plugins, then any effect | Chains and Audio Effect Racks |
| 6 | Drag a Rack from the loader into Live. Then drag a whole kit into the empty space next to the tracks | Does dragging work, and does a kit become several tracks? |
| 7 | While Live is open, add a whole kit | How long until Live shows it, and whether it needs a restart |
| 8 | `common-tone-loader export "thud: *" --format vstpreset --to FOLDER`, copy the folder into the User Library, look under Plug-Ins > Thud | Whether the second format is dependable |
| 9 | Load a Rack from Push 3 that is connected to the computer | Names and values of the macros on the encoders |
| 10 | Load an instrument Rack, play a chord on Push 3 and bend one note with a finger | Only that note must bend, and no macro may move. This shows whether a Rack can switch MPE on |
| 11 | Save the Set, close Live, open it again | Is every sound still there? |
| 12 | Steps 3, 5 and 6 on a Mac, and in Live 13 | One file for all |

**If step 3 fails**, drop the Rack from step 1 onto the loader's window, or use `common-tone-loader learn`. New Racks then take their layout from your own Live. Names and folders from your computer are taken out of it first. Then try step 3 again.

Push 3 without a computer does not run these plugins. There, use the Max for Live devices.

## How the Racks are made

For people who work on this program. The research, with its sources, is in `Inputs/research/17_loading_into_live.md`.

A `.adg` file is packed XML. Ours differ from Live's own in three places only: the plugin with its state, the macros, and the chain's name and volume. All the rest, the frame, is written in `src/frame.rs` after a Rack that Live 12.0.2 saved, because an older Live is likely to refuse a file from a newer one. For the same reason our files name Live 12.0.2 as the version they are written for, in the place where Live looks for it. The outlines of two Racks from Live are in `tests/fixtures`, and tests compare ours with them element by element.

| Part | Rule | Known from |
|---|---|---|
| Plugin ID | UUID version 5 of `org.common-tone.<slug>`, as four signed numbers | All 70 IDs match those that a built library reports |
| Plugin state | The JSON that the plugin itself saves, in hexadecimal | Read back with the plugin's own code for every factory sound |
| Macro | Knob position from 0 to 1, times 127. The knob's number is its place in the list, its range 0 to 1 | The first from Racks saved by Live. That Live sees 0 to 1 also for stepped knobs follows from the wrapper's code, not from a test |
| MPE | On for instruments, so that Push 3 can bend each note by itself. Live does not switch it on for our plugins otherwise | The value comes from Racks that Live saved. That it is enough is an assumption |
| Volume | The kit's fader level, as `10^(dB/20)` in the chain | Racks saved by Live |

If `ct-plugin` numbers its parameters in a new way, a test here fails and says so. Then `rack::param_id` has to follow, and Racks made before stop turning the right knobs.

### What is tested, and how

`cargo test -p ct-loader`. With `CT_BUILT_VST3=<path of CommonTone.vst3>` the check also looks into that built library.

| How | What |
|---|---|
| Automatic tests | Every factory sound and all kits survive the way into a file and back. The rules for the User Library. The check on pretended computers with Windows, macOS and Linux folders. The window without a screen. Where the installers' Python code answers the same question, the tests ask it too and compare |
| The Windows program under Wine 9 | The window, a star and adding a kit with the mouse, "Show the file", and the commands list, search, export, install, remove, favourite, check, doctor (without repairs) and open, with umlauts and an "&" in the path of the User Library. A Rack and a `.vstpreset` made there are the same, byte for byte, as on Linux |
| Compiled only | The code for macOS |
| Steinberg's own reading code | All 2,346 `.vstpreset` files open; damaged ones are refused |
| Not tested | Live, Push, a real Windows, a Mac. Dragging: Wine lacks a function that it needs. The check against a Windows build of the plugins |

### Credits

The layout of Live's files was learned from these projects, all under the MIT licence. Their files are not in this repository; `tests/fixtures` holds only lists of element names and default values.

- fxp2adg by Mateusz Kowalczyk, https://github.com/mateuszkowalczyk/fxp2adg
- shaperbox3-fst-adg-converter by mamafosho, https://github.com/mamafosho/shaperbox3-fst-adg-converter
- ableton-vst-presets by Yan White, https://github.com/yanwhite73/ableton-vst-presets
- ableton-inspector by Owen Bush, https://github.com/owenbush/ableton-inspector
- The VST3 SDK by Steinberg, for the `.vstpreset` format

Ableton, Live, Push and Max for Live are trademarks of Ableton AG. Common Tone is not connected with Ableton.
