# Building a Common Tone device for Max for Live

**No device made here has been opened in Max or in Live yet.** Max is not available where we build. Everything below is checked against 41 real `.amxd` files and simulated in Node. What that cannot prove is listed under "What only Live can prove". A person must go through `LIVE_TEST_CHECKLIST.md` before any device is published.

## Quick start

```
cd Technical/m4l
python3 build.py                 build, validate and draw every device
python3 build.py ebb             only one
python3 build.py ebb --test      also run its tests, the shared tests and the builder tests
```

Used with Python 3.13 and Node 22, no packages. Chrome or Chromium can make the optional `previews/all.png`. Use `--no-png` for repeatable builds across different browsers and fonts. It still writes every SVG. `--out DIR` builds and tests in a folder of its own. A device that does not build is reported and does not keep the others from being tested.

A device is a folder:

```
devices/<slug>/device.py          the definition: DEVICE = Device(...)
devices/<slug>/dsp.genexpr        audio, if any
devices/<slug>/logic.js           notes, if any
devices/<slug>/hero.js            the display, if any
devices/<slug>/<slug>.test.mjs    its tests, required
devices/<slug>/example.json       notes or messages for the preview, optional
```

Output goes to `Outputs/max_for_live`: the `.amxd`, a `.maxpat` with the same patch for diffs, an SVG preview, and `index.json`, which lists every parameter for agents. Never edit the output. `opened_in_live` in the index stays `false` until a person has run the checklist and set it in `device.py`.

Copy the closest reference device and change it:

| You want | Start from |
|---|---|
| An audio effect | `devices/ebb` |
| A MIDI Generator | `devices/spokes` |
| A MIDI Transformation | `devices/pocket` |
| An instrument | `devices/tine_m` with voices and fingers, or the small test fixture `tests/fixtures/fingers`, which uses all of it. For a minimal instrument without fingers, see `tests/fixtures/reed` |
| A MIDI effect | `devices/onekey`, with a clock `devices/patternarp`, or the test fixture `tests/fixtures/mirror` |

## The definition

```python
from builder import Choice, Device, Float, Group, Int, Page, Toggle

DEVICE = Device(
    name="Ebb", type="audio_effect", family="Space",
    summary="One sentence that says what it does.",
    params=[Float("time", "Delay Time", "Time between echoes when Sync is Free.", 10, 2000, 380, "ms", curve=2, short="Time"), ...],
    groups=[Group("Echo", ["time", ...]), ...],
    macros=["time", ...],
    dsp="dsp.genexpr", hero="hero.js",
)
```

| Parameter kind | Call |
|---|---|
| Number | `Float(id, name, hint, low, high, default, unit, curve=1, short="", small=False)` |
| Whole number, at most 256 steps | `Int(...)`, the same arguments |
| Menu | `Choice(id, name, hint, (items), default_index)` |
| Switch | `Toggle(id, name, hint, 0 or 1)` |

- `id` is the name in GenExpr and in `P.<id>`. Lower case. Not `tempo`, `pitch`, `velocity`, `strike` or `bend`, and not a GenExpr operator such as `mix`, `delay` or `scale`.
- Units with their own display: `ms`, `Hz`, `dB`, `%`, `pan`, `st`, `note`. Any other text is shown after the number. `st` shows a plus sign only if the range goes below 0.
- Percent runs from 0 to 100, not 0 to 1. Divide in the code.
- `curve` is the exponent: 3 for frequency, 2 for time, 1 for the rest.
- `small=True` shows a number box in the bottom row instead of a dial.

| Device field | Meaning |
|---|---|
| `type` | `audio_effect`, `instrument`, `midi_effect`, `midi_generator`, `midi_transformation` |
| `family` | Sets the colour. Dynamics, Tone, Colour, Space, Motion, Pitch, Utility, Synth, Drum, Midi. Read from `ct-ui/src/theme.rs`, so it always matches the plugins |
| `groups` | Every parameter exactly once. `Group` is a card. `Page` is a tab, for MIDI Tools only |
| `macros` | The 8 parameters of the first Push bank, most important first (all of them if there are fewer than 8) |
| `banks` | Further banks, `[(name, [ids])]`. Left out, they are made from the groups. At most 8 in total |
| `hero_size` | Width of the display in effects, 168 by default. MIDI Tools ignore it |
| `meters` | `{"duck": 3}` sends gen~ outlet 3 to the display about 30 times a second. Audio effects, and instruments with a `bus` |
| `tempo=True` | Live's tempo as `Param tempo` |
| `beat=True` | A 0 to 1 ramp every beat as `in3`. Audio effects only. **Unproven, see the risks** |
| `clock="16n"` | MIDI effects: calls `tick(beats)` on that note value |
| `shared` | Instruments: a second GenExpr file that runs once for all voices, see Audio |
| `play` | Instruments: `Play(...)`, voices and fingers, see Notes and fingers |
| `bus`, `presets` | With `play`: a GenExpr file behind all voices, and a JSON file of presets, see Notes and fingers |
| `raw=True` | MIDI effects: the script gets every MIDI message, for MPE and pressure, see `builder/raw_prelude.js` |
| `voices`, `latency` | Polyphony (8), and samples of delay to report to Live |
| `opened_in_live` | Empty until a person has checked the device, then for example `"Live 12.3.2, 2027-01-10"` |
| `engine` | `"v8"` (Live 12.2 and later) or `"js"`, see below |

The builder refuses bad definitions with a message that names the parameter. A parameter that no code uses is an error.

## Names

- Device names are short plain English nouns: Ebb, Spokes, Pocket. One word if possible.
- Never use the name of a device in Live, its packs or its MIDI Tools: Echo, Delay, Roar, Drift, Meld, Euclidean, Rhythm, Seed, Shape, Stacks, Strum, Quantize, Humanize and so on. Check the current list.
- A control may have such a word if it is the plain term (Pocket has "Strum").
- **Never rename a parameter after release.** Live stores values by long name, so old Sets would lose them.

## Agents use these devices too

An agent sees a list of parameter names and values, not the screen.

- The long name carries the unit. The builder adds it: "Delay Time" in ms becomes `Delay Time ms`.
- The short name (at most 9 characters) must make sense alone. One lab reports that Live's API returns the short name. "Low Cut" is good, "Lo" is not.
- The hint is one or two full sentences about what is heard, including which way is more. The builder adds range and default.
- State every link between controls in the hint: "Time between echoes when Sync is Free."
- Give the default a musical result. An agent that adds the device and changes nothing should hear a point to it.
- Randomness has a `Seed`. The same settings always give the same result.

## Layout

The layout is automatic. You choose the groups and their order.

- Effects and instruments are 169 px high. The display is on the left, then one card per group: two rows of dials, then a bottom row for menus, switches and number boxes.
- Put the control people reach for first at the top left. Two to six controls per card. Card titles are one word.
- MIDI Tools are 152 x 147: display, tabs, then up to 5 rows. More than 5 controls need `Page` groups.
- Text is never below 10 px and ink on any family colour has a contrast above 6 to 1. Do not override either.
- Give a MIDI Transformation an `example.json` with `notes` as `[pitch, start, length, velocity]` and a `context`, so that its preview shows a true result. A MIDI effect may have `send` (raw MIDI messages) or `osc`. See `devices/doctor` and `devices/dig`.
- Look at the preview every time. It is **not a Max screenshot**: fonts and dials are approximate, positions and sizes are exact.

## The display (`hero.js`)

Define `draw(w, h)`. Available: `P` (parameters), `M` (meters), `V` (lists sent with `show`), `NAME`, `T` (colours), `page_` (open tab), and `bar`, `dot`, `ring`, `path`, `area`, `label`, `ink`, `colour`. The colour field is drawn for you.

- Show what the device does to sound or notes. Do not repeat the dials.
- It is output only and must never be the only place where a value appears. **Displays are reported not to draw on Push.**
- Do not call `mgraphics.redraw()` in `draw`. Do not animate with a timer.
- Write ES5 in the display, so that it works with both engines.

## Colours and Live's theme

A device is saved in light colours and follows Live's theme by itself. You do nothing for it.

- `builder/theme.js` is part of every display. It asks Max for `live_surface_bg`, the background of devices, once a second, works out the other colours, and sends them to the controls only when something has changed. A device without a display gets a small script for it.
- `builder/theme.py` lists what follows: `ground`, `card`, `line`, `text`, `muted` and `glow` (the family colour, darkened behind white text). If you add a kind of control, add its colours there. `tests/test_builder.py` fails if one is forgotten.
- The display keeps its family colour with ink on it in every theme. Use only `T.field`, `T.hi`, `T.lo` and `T.ink` in it.
- If Max gives no answer, nothing is sent and the device looks as it was saved.
- `js_harness/theme.test.mjs` measures every text of every device in nine themes: at least 4.5 to 1. To see one: `CT_THEME=dark CT_M4L_OUT=<build> node preview/render.mjs <folder> <slug>`; also `light`. The dark grey, 0.22, is what a public lab read in Max 9.2; the others are examples.

Where this comes from, all read in published devices: one of Ableton's own devices (its connection kit for a robot) sends `textcolor r g b a` and `bgfillcolor r g b a` to its controls when `live.colors` reports a change; other public devices call `max.getcolor("live_...")` in their displays and ask again every second. We ask instead of using `live.colors`, because then a display and a silent failure need no further object.

## Audio (`dsp.genexpr`)

The text is GenExpr, the language of gen~'s `codebox`. Order: your functions, a line `// @params`, declarations, code. The builder puts the `Param` lines at that mark and copies in the library functions you use:

| Function | Purpose |
|---|---|
| `smooth(x, ms)` | Glide. Put every continuous parameter through it |
| `lowpass(x, hz)`, `highpass(x, hz)` | First order |
| `svf(x, hz, q)` | Returns low, band, high. Safe under modulation |
| `follow(x, attack, release)` | Peak follower, ms |
| `nodc(x)`, `blend(dry, wet, amount)` | DC blocker, equal-power mix |
| `soften(x)` | tanh with less aliasing, at any drive |

Inputs are `in1`, `in2`; outputs `out1`, `out2`; meters from `out3`.

In an instrument the file is **one voice**. It may use `pitch`, `velocity` (0 when released), `bend` in semitones (with `play` also your goals) and `strike`, which changes at every note-on (use `change(strike) != 0`). `out3` must be the envelope: the voice is freed when it stays below 0.00001 for 0.1 s, and half a second later it stops computing altogether. A note or a control wakes it. So:

- `out3` must stay up as long as anything can still be heard. Follow the sound itself if there is a delay behind the envelope (see `hollow_m`).
- A stopped voice stands still: its phases and counters go on where they were. What must move alike in all voices, such as a chorus or a common drift, belongs in a file named in `shared`. Its `out1`, `out2` are `in1`, `in2` of every voice (see `hearth_m`).

Pitfalls. The checker catches those marked *.

- * No `if` or loop around `History`, `Delay` or anything with memory. Compute both sides and choose with `? :`.
- * Assign a variable on every path before you read it. gen~ silently reads 0.
- * Declarations come before statements, functions before declarations. No `return` in the middle.
- * Always write braces. No `require`, because the file would not travel with the device.
- * Do not name a variable, an argument or a function like an operator or a constant: an argument `e` is read as 2.718.
- * `interp="cubic"` is refused, because we could not confirm its formula. Use `"spline"` or `"linear"`.
- Inside a feedback path, clean the input: `clamp(fixnan(in1), -8, 8)`. One bad sample from another device would otherwise stay forever.
- Division by zero gives 0 in gen~, not infinity. Our renderer does the same.
- `Delay` size is in samples. Use `samplerate * seconds`, never a fixed number.
- Do not add a filtered difference back before a large gain, as in `x + nodc(wet - x)`: clean bass leaks through and is lifted by that gain. Filter the whole signal.
- Loops cost processor time on every sample. Push has a small processor.
- Do not copy code from Cycling '74's genlib or gen~ exports.

The renderer models only what is in `SUPPORTED` in `genexpr/genexpr.mjs`. Another operator needs an entry there and a test against its closed form.

## Notes and fingers (`play`)

Every new instrument should have this. A script (`builder/voices.js`) gives each note a voice and brings pressure, slide, bend, touch strip, wheel, pedals and release velocity to the notes they belong to. The voice only reads a few numbers.

```python
from builder import Device, Group, Play

PLAY = Play(
    goals={"bright": "Tone", "swell": "Level", "shake": "Pulse"},     # Params of the voice, and their names in the menus (6 characters)
    shared=("shake",),                                                # one for all notes: goes to `bus` or `shared`
    press=("swell", 60), slide=("bright", 40), wheel=("shake", 100),  # where each source goes at first, and how far in %
    chord=True, mode=("poly", "mono", "legato"), ring=8,
)
DEVICE = Device(..., type="instrument", params=[..., *PLAY.params()], groups=[..., *PLAY.groups()], dsp="voice.genexpr", bus="bus.genexpr", play=PLAY, voices=16)
```

```
hz = mtof(pitch + bend);                     // bend: semitones of this finger and the touch strip together
level = velocity / 127 * (1 + swell);        // a goal is 0 at rest and goes from -1 to 1
```

The builder declares `bend` and the goals. Smooth them in the voice: `smooth(bend, 3)`, about 10 ms for the others. At `change(strike)` take the new value at once, or the note begins where the last finger was.

| Source | Is | On Push | Without MPE |
|---|---|---|---|
| `press` | 0 to 1 | Press a held pad | Pressure per key (0xA0) or for the channel |
| `slide` | 0 to 1 from the bottom of the pad; with `landing=True` -1 to 1 from where the finger landed | Finger up and down | Controller 74 |
| `side` | Semitones | Finger left and right | None |
| `strip` | -1 to 1; as pitch, times the bend range | Touch strip | Pitch wheel |
| `wheel` | 0 to 1 | Touch strip when it is set to modulation | Controller 1 |
| `lift` | -1 to 1, 0 at the usual 64 | Speed of letting go | Release velocity |

| Field of `Play` | Meaning |
|---|---|
| `menus` | Sources that get a menu (Off, Pitch, the goals) and a depth. The others stay as you set them. All but `lift` by default |
| `curves` | Sources that also get a curve: x to the power of 4^(curve/100). `press` and `slide` by default |
| `chord` | Adds Chord (Off, 17 chord shapes and Last Held), Spread and Strum. Every added note follows the finger of its key and ends with it. Live keeps the last held chord in the Set |
| `mode` | `"poly"`, `"mono"`, `"legato"`, or a tuple for a menu. Mono strikes at each new key, Legato only when no other key is down. Letting go moves the pitch back without a new strike |
| `priority` | One voice: `"last"`, `"low"` or `"high"` |
| `pitch`, `raw` | Another name for `bend`; and sources that go to the voice as they are, `{"push": "press"}`, when the voice itself decides what they do (Tine) |
| `ring` | Seconds a held note takes to fall by 60 dB, so that the module knows which note is the quietest |

A bass: `Play(mode="legato", priority="low", press=("bite", 80), goals={"bite": "Drive"})` with `voices=1`. A kick: `Play(mode="mono")`.

Rules that are built in:

- **Voice for a new note**: where the same key still rings; else the one let go longest ago; else the quietest that only the pedal holds; else the quietest. The lowest note is taken last.
- **Pressure** is the highest of key, finger channel and first channel. It falls to 0 when the finger leaves, even under the pedal. Slide and bend stay as the finger left them. The touch strip and the wheel still reach notes under the pedal.
- **Several notes on one channel**, as some chord layouts send them, all follow what comes on that channel. Two fingers on one pitch are two notes.
- **Bend range** is 48 semitones for a finger and 2 for the strip, until an MPE setting (RPN 6) or a range (RPN 0) says otherwise.
- **Order**: what a finger says before its note counts from the first sample; what follows counts at once.
- **Strum** cancels pending notes on early release unless the sustain pedal is down. All notes count slide from the original landing point. Under sustain, the remaining notes keep the bend and slide at release even when a new finger takes over the channel.
- Switching the device off, deleting it, and "all notes off" end every note and forget every finger and pedal.
- A preset does not touch Chord, Spread and Strum.

**How many voices.** 16 are enough for ten fingers and a pedal. With `chord`, ten keys of a five-note chord ask for 50. A silent voice costs nothing, so take 24 or 32 if one voice is light, and measure. Notes that find no voice take one by the rules above.

A `script` is optional. It shares one scope with the module and may define `struck(voice)`, `moved()`, `changed(id, value)` and `loud(voice)`. It can read `stateOf`, `pitchOf`, `keyOf`, `velocityOf`, `pressOf`, `slideOf`, `P` and `wheel`, call `show(name, a, b, c, d)` for the display, and send to the bus with `outlet(1, name, value)`. See `devices/tine_m/logic.js`. **Make no lists, objects, functions or texts in `struck` and `moved`**: Max runs them in its MIDI thread, and cleaning up memory there would be heard. Never send to `poly~` (outlet 0) from anywhere else in the patch: it is told first which voice is meant, and a second sender could come in between.

`presets="presets.json"` holds `{"presets": [{"name", "group", "values"}]}`. Make one menu for each group with `preset_menu(Path(__file__).with_name("presets.json"), group, name, what)`. Choosing a preset turns the controls. Opening a Set does not.

`tests/fixtures/voices.test.mjs` compares the module with a second, independent description of what must sound, after every message. If you change the module, change nothing there first. `js_harness/hanging.test.mjs` plays 25 storms into every built instrument that uses it.

## Notes in MIDI Tools (`logic.js`)

Define one pure function:

```js
function run(notes, ctx, P) { return notes; }
```

- A note has `pitch`, `start_time` and `duration` in beats, `velocity`, and maybe `note_id`, `mute`, `probability`, `velocity_deviation`, `release_velocity`. Change notes in place so that these survive.
- `ctx` has `start`, `end`, `grid` (beats), `seed`, `scaleOn`, `root`, `intervals`, `scaleName`.
- Helpers: `random(seed)`, `toScale(pitch, ctx)`, `limit(v, low, high)`, `show(name, list)`.
- A generator returns new notes; a transformation returns the notes that replace the selection.
- **The answer must come back inside the same call.** No `Task`, no delay, no callbacks. Live rejects late replies.
- `Math.random` is refused. Use `random(P.seed || ctx.seed)`.
- Do not let the same pitch overlap itself. Keep notes inside `ctx.start` to `ctx.end` in a generator.
- `tidy` removes notes that Live would refuse, but only as a safety net.

## Notes in MIDI effects (`logic.js`)

Define `onNote(pitch, velocity)`, and `tick(beats)` if there is a `clock`. Send with `send(pitch, velocity, delayMs)`. Use `follow(pitch, velocity, [pitches])` whenever one input note makes others: it releases exactly the notes it started, even if a control moved in between. Two keys may share a pitch: it ends with the last of them.

**No note may hang.** The builder tells the script when the device is switched off (`live.thisdevice`), deleted (`freebang`) and when Live stops (`is_playing`, only with a `clock`), and ends at its output whatever is still sounding. What the script keeps in its own variables is its own business:

- `forget()` is called when the device goes off or comes back. Empty every list of keys, chords and planned notes there.
- `stopped()` is called when Live stops.
- While the device is off, `onNote` and `tick` are not called and `send` does nothing.
- `now()` is the time in ms, `limit()` and `mod()` are there too. `note` and `tick` run at high priority by themselves.

`js_harness/hanging.test.mjs` plays random keys and controls into every built MIDI effect and interrupts it in each of these ways.

## Shared pieces of script

`builder/parts.js` holds what several devices need: `dice`, `chance`, `tempo`, `steps`, `overlap`, `chords`, `key`, `single`, `stack`, `lift`. A line `// @use key stack` at the top of `logic.js` copies them in, with whatever they need themselves. Each part says at its head what it offers. The builder refuses a script that defines a name twice.

## v8 or js

| | `engine="v8"` (default) | `engine="js"` |
|---|---|---|
| Needs | Live 12.2, Max 9 | Live 12.0 |
| Language | Modern JavaScript | ES5 only, checked |
| Logic is stored | Inside the patch | As a frozen file in the device |
| Push 3 standalone | One lab reports v8 devices running, on a Live 13 beta | Older, so probably safe. No evidence of our own |

Use `v8`. Write ES5 anyway where it costs nothing: then switching is a one-word change. If the checklist shows that v8 fails on Push, set `engine="js"` and rebuild.

## Tests

Tests open the **built** `.amxd`, so build first. Copy the reference tests.

```js
import { Patch } from '../../js_harness/patch.mjs'          // the whole device: controls, wiring, scripts, audio
import * as M from '../../genexpr/measure.mjs'              // signals and measurements

const p = new Patch('spokes', { tempo: 120 })
p.set('hits_a', 3)                                          // by id, or by the long name
p.apply(notes, { clip: {...}, grid: {...}, seed: 0 })       // one MIDI Tool cycle; throws if the reply is late or missing
p.note(60, 100); p.midi                                     // MIDI effects and instruments
p.power(0); p.power(1); p.free(); p.setSong('is_playing', 0) // switched off and on, deleted, Live stopped
new Patch('deja', { live: { live_set: { root_note: 2 } } })  // what scripts read through LiveAPI
p.process([left, right])                                    // audio in, audio out
p.hero.paint()                                              // the drawing, as SVG
```

Every audio device needs: neutral settings leave the signal alone; each control does what its hint says, **as a number compared with theory**; `M.extremes` stays finite and bounded; a parameter jump does not click (`M.seam(before, after)`: the click is the step from the last sample before the change to the first one after it, which `M.maxStep(after)` misses); no DC; the tail ends; 44.1, 48 and 96 kHz agree; a NaN at the input does not stay.

Every note device needs: known input gives known output; neutral settings change nothing; the same seed repeats; no notes, one note and 2,000 notes work; every parameter at both ends gives legal notes; no overlaps on one pitch.

Then **break the code on purpose** and see the test fail. A test that has never failed proves little.

## What is checked, and how

| Claim | Evidence |
|---|---|
| The container is right | Our writer rebuilds all 18 frozen devices in the sample byte for byte |
| Objects have the right inlets and outlets | Compared with 82,539 real boxes. All kinds agree except the differences below |
| Lines, names, banks, layout, code | `check/validate.py` re-reads each `.amxd`. `tests/test_builder.py` damages devices in 23 ways and each is found |
| GenExpr is understood | The parser reads 40 of 41 real codeboxes (the other is for video). The operators are tested against closed forms |
| Sound and notes are right | Measured in our own renderer and simulator, which follow the documentation, **not observed behaviour** |

Compare again with `python3 -I check/compare.py <folder of real devices>`. Real devices are other people's files: parse them, never run them, never copy from them.

## Differences from real devices, and the risk

| Difference | Risk if we are wrong |
|---|---|
| MIDI Generator container type `nagg`: three unrelated public projects write the same marker (AcidSeed Core, Hook Garden, Scale Arpeggiator), but all three files were made by scripts, not saved by Max | Medium for generators. Live may not list them. Pocket (`natt`) is unaffected |
| `plugphasor~` (`beat=True`): from memory, in no real file we have | **High where used**: Pump M and Steps M. Both have a mode without it |
| Instruments: parameters reach all voices through `target 0, param x $1` | Medium. If it fails, dials act on one voice only |
| MIDI effects trust the middle outlet of `live.thisdevice` to say 1 when the device is on. Max's reference says so, and Ableton's own devices use it like that | **High: if it says 0 while the device is on, all MIDI effects are silent.** First line of the checklist |
| Instruments: silent voices are stopped with `mute 1` to `thispoly~`. Max documents it; that a stopped voice still takes new parameter values is assumed, so controls wake it first | Medium. A voice might not wake up |
| Instruments: signals shared by all voices enter through `in~ 2` and higher (String Machine Lite and Synth Lite) | Low to medium. Documented, in no real device we have |
| Instruments with `play`: one voice is reached with `target n`, then the message. Documented for `poly~`; the script alone sends there | Medium. If it fails, gestures reach the wrong note |
| Instruments with `play`: Live sends MPE to a device whose patch says `is_mpe`: 1. A public lab saw it with Push 3, through `midiin`, in Note mode; in Session mode the pads send none | Low. If not, everything comes on channel 1 and only pressure per key stays apart |
| Instruments with `play`: notes run in the MIDI thread (`immediate`). Whether `v8.codebox` obeys is not confirmed | Medium. Timing may be less exact; the notes are the same |
| Colours: `max.getcolor("live_surface_bg")` gives the background of devices. A public lab read this name in Max 9.2 (grey, 0.22, in Max's default theme); the call is in public devices with other names of the same family | Low. If not, all devices stay light |
| Colours: a panel takes `bgfillcolor r g b a`, as in one of Ableton's own devices | Low. If not, cards stay light under white text, so look at one dark theme first |
| `live.remote~` (Lens): from memory, in no real file we have | High for Lens |
| Instruments: the voice is a frozen `.maxpat` with our hashed name | Medium. Without it there is no sound |
| MIDI Tools: tabs hide controls with `patcher.getnamed(...).hidden` | Medium. Tabs may do nothing, so only the first page shows. Two real devices set `hidden` from a script, neither a MIDI Tool |
| `v8.codebox` in a MIDI Tool; real examples use a frozen `js` | Medium. Live might call the reply late. `engine="js"` is the way out |
| The display is a frozen script beside `v8ui` | Low to medium. A blank field; sound and controls still work |
| `dependency_cache` is empty although files are frozen. 7 of 18 real frozen devices do the same | Low. Max may rebuild it on save |
| Frozen files share one fixed date, so builds repeat exactly | Low. Max may keep an old script; the hash in each file name prevents this |
| The page tab is a hidden parameter, so Push does not show it | None for sound. All controls are in the Push banks |
| `ignoreclick` on `v8ui`, `varname` on `gen~`, `parameter_info` on menus and number boxes | Low. Known attributes, only new on these objects |
| `midiparse`, `midiformat`, `transport` carry no font settings | None |
| `live.miditool.in` is written with 2 outlets; newer Max versions have a third, which we do not use | Low |
| `midiparse` with 8 outlets and `midiformat` with 2, as in Max 8 and later files | Low. Older files have one fewer |

## What only Live can prove

- That Live opens the file, and that the Max console stays empty.
- That gen~ compiles the code and sounds like our renderer.
- That Live accepts the MIDI Tool reply, and that knobs rewrite the clip.
- Fonts, colours, and how the display really looks. That a change of Live's theme arrives within a second.
- That each finger on Push reaches its own note, what Push sends for left and right, and how a chord of 10 fingers feels.
- Recall in saved Sets, automation, undo, and Push banks.
- Processor load, latency and timing under a real audio engine.
- Everything on Push 3 standalone.

## Push

- The first bank is what most Push players will ever see. Choose the macros for them.
- MIDI Tools were reported as not available on Push standalone (2024 sources). Do not advertise them there.
- Displays do not draw on Push, and menus with many items are slow to turn through.
- Only objects that ship with Max are used, so no extra builds are needed for Push.

## Working on a device in Max

The files are generated, so changes made in Max are lost at the next build. If you fix something there, move the fix into the builder. After a rebuild, delete the device from the track and drag it in again: Max and Live keep old copies. A device open in the Max editor can look blank in Live until the editor is closed.
