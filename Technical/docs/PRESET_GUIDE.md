# Writing presets

Each plugin has `presets.json` beside its `Cargo.toml`. It is built into the plugin and shown in the preset list by group, with search over names, groups, descriptions and tags.

```json
{"presets": [
  {"name": "Slow tide", "group": "Moving", "desc": "Filter opens and closes over four bars, for held chords",
   "tags": ["pad", "ambient", "slow"],
   "values": {"cutoff": 900, "character": "Warm", "sync": true},
   "movement": {"lfo1": {"shape": "Triangle", "length": "4 bars"},
                "routes": [{"from": "lfo1", "to": "cutoff", "depth": 0.3}]}}
]}
```

`values`: parameter ids from the plugin's `src/lib.rs`, in plain units (Hz, ms, dB; percent parameters as 0 to 1), choices by their text, switches as true or false. Leave out whatever stays at its default. So 30 % is `0.3` or `"30 %"`, never `30` or `"0.3"`, and half left is `-0.5`. (Until 23:45 UTC on 27 December 2026 the loader read `0.3` as 0.3 %. If you measured before the tool was rebuilt, measure again; do not change numbers to make up for it.)

`movement` (all parts optional): `lfo1`, `lfo2`, `lfo3` with `shape` (Sine, Triangle, Saw up, Saw down, Square, Random, Drift), `length` ("8 bars" to "1/32") **or** `hz`, `phase` 0 to 1, `retrigger`; `steps` with 1 to 16 `values` from -1 to 1, `length`, `glide` 0 to 1; `envelope` with `attack`, `decay` in ms; `follow` with `attack`, `release`; `camera_hold`; `routes` from `lfo1..3`, `steps`, `follow` (loudness of input or sidechain), and in instruments `envelope`, `velocity`, `pressure`, `slide`, `key`, `wheel`, and from the camera `camera_right_height`, `camera_right_open`, `camera_right_pinch` and so on (ids in `ct-core/src/camera.rs`). A route adds `source x depth` to the knob's 0 to 1 travel, so 0.2 to 0.4 is a lot. Set the knob so that the sound is good at both ends.

## Groups

Four to seven groups per plugin, at least three presets in each, in this order:

1. By **use**, in the words of a producer: "Drums", "Bass", "Vocals", "Guitar & keys", "Mix bus", "Leads", "Pads", "Keys", "Plucks", "Percussion", "Drones", "Sound design". Pick the two to four that this plugin is really for.
2. **Moving**: the built-in movement does something musical, in time with the song. Every plugin has this group.
3. **Touch** (instruments): made to be played with pad pressure; the description says what pressing does.
4. **Camera**: two or three hand gestures that make sense (opening the hand opens the filter; height is pitch bend or space). They must also sound finished with no camera running, when these sources rest at 0.
5. **Extreme**: worth keeping, clearly not polite.

Do not repeat the essentials already in the code. 18 to 30 presets for instruments and headline effects, 12 to 18 for the rest. Fewer good ones beat more near-copies.

## Names and descriptions

- Name: 28 characters at most, sentence case, concrete. A use ("Snare up front") or an image ("Rain on tin"), never "Preset 3", never a product, artist, song or company name.
- Description: 10 to 110 characters. What it does to the sound, and on what. For Touch, Moving and Camera say what moves and with what.
- Tags: two to five lower-case words: instrument, genre, mood, speed. People and agents search for these ("warm", "techno", "wide", "short").

## Check with numbers

```sh
target/tools/examples/presets <slug>            # reads Technical/plugins/<slug>/presets.json as it is on disk
target/tools/examples/presets <slug> "Name"     # one preset in detail
```

(Built with `cargo build --profile tools -p ct-suite --example presets`. It needs no rebuild when a JSON file changes.)

It lists every mistake (unknown parameter, value out of range, silent, clipping, two presets that are the same) and prints one line per preset with loudness (LUFS), peak, brightness (spectral centre), width, attack, how much the sound moves over time, and, for instruments, what pressure changes. The file is finished when it reports no mistakes.

Look at the table as a whole:

- **Loudness**: within about 6 dB of each other inside a plugin, except where quiet is the point. Trim with the output knob.
- **Variety**: brightness, attack and width should spread. If ten presets sit in the same corner, replace some.
- **Moving** presets must show movement; Touch presets must react to pressure (the last column).
- Peaks stay under +4 dBFS.
- Does the description agree with the numbers? "Dark" with a brightness above 3 kHz is wrong.
