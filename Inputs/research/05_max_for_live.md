# 05. Max for Live devices built without Max; GenExpr; Ableton Extensions SDK

Research date: 2026-12-27.

## How to read the tags

- **VERIFIED**: I read the primary file (source code or a real device file) or measured it myself. "Own dissection" means I parsed real `.amxd` files read-only with my own Python.
- **REPORTED**: secondary source, or a search extract of a primary page I could not open.
- **MEMORY**: from training only. **UNKNOWN**: not established. **INFERENCE**: my reasoning from tagged facts.

**Access limits.** `www.ableton.com`, `help.ableton.com`, `ableton.github.io`, `docs.cycling74.com` and `cdm.link` were blocked to fetching. They have to be allowed in the session's network settings before their pages can be read. Everything cited from them here is a search extract, so REPORTED.

**Nothing here was loaded in Max, Live or Push.** File layout is proven against real files. Behaviour inside Live is not.

## 1. What matters for the build

1. **We can write both unfrozen and frozen `.amxd` files from a script.** My 25-line writer (section 2.5) rebuilt 5 of 5 cleanly frozen real devices byte for byte. A sixth, deliberately odd test file differed only in one 4-byte field.
2. **Prefer self-contained unfrozen devices.** gen~ patchers and `v8.codebox` source embed in the patcher JSON, so no freezing is needed. Freeze only for `v8ui` scripts, images, samples or externals.
3. **Save `parameterbanks` in every device file.** Without it Push falls back to default banks in some loads.
4. **The brief's "no custom externals on Push" is outdated.** Externals built as `.mxl_x86_64` (Linux ELF) and frozen in the device are used on Push 3 standalone. Ableton's own guidelines name the platform. This opens a route for our Rust DSP on Push.
5. **MIDI Tools must answer synchronously** and are not known to work on Push.
6. **Write our own GenExpr and our own interpreter.** Do not copy Cycling '74's `genlib` or exported gen~ C++ into an MIT/Apache repo.
7. **Do not put the Extensions SDK in the repo.** Built extensions may be shipped under its licence; the SDK may not.

## 2. The `.amxd` container

All VERIFIED by own dissection of 31 real device files plus Ableton's MIT parser [1], unless tagged.

### 2.1 Outer chunks (little-endian sizes, payload only)

| Offset | Bytes | Content |
|---|---|---|
| 0 | 4 | `ampf` |
| 4 | 4 | LE u32 = 4 |
| 8 | 4 | device type code |
| 12 | 4 | `meta` |
| 16 | 4 | LE u32 = 4 |
| 20 | 4 | LE u32 meta value |
| 24 | 4 | `ptch` |
| 28 | 4 | LE u32 payload size = file size - 32 |
| 32 | n | payload |

| Type code | Device | `amxdtype` (FOURCC as BE u32) | Real file seen |
|---|---|---|---|
| `aaaa` | Audio effect | 1633771873 | yes |
| `iiii` | Instrument | 1768515945 | yes |
| `mmmm` | MIDI effect | 1835887981 | yes |
| `natt` | MIDI Tool, Transformation | 1851880564 | yes |
| `nagg` | MIDI Tool, Generator | 1851877223 | yes, but script-built, not saved by Max: LivePilot's `LivePilot_MIDITool_Generate.amxd` |

- CORRECTED: the `nagg` row said no real file had been seen. One exists in https://github.com/dreamrec/LivePilot (`m4l_device/LivePilot_MIDITool_Generate.amxd`, meta 0, `amxdtype` 1851877223). That project's `scripts/build_miditool_amxd.py` wrote it from Ableton's factory template, so a Generator saved by Max itself is still unseen here.
- `meta` seen: 0 and 1 on unfrozen devices; on frozen ones mostly 7, but also 4, and 117440512 (7 written big-endian). Exact bit meaning UNKNOWN. Write 0 unfrozen and 7 frozen; never reject a file on its `meta` value.
- CORRECTED: this line said frozen devices always carry 7. LivePilot_Elektron.amxd is frozen with 4; Ableton's own test file WithGarbage.amxd is frozen with 117440512. Detect freezing by `mx@c` at the payload start, not by `meta`.
- `meta` can be missing: py2max's sample exported by Max has `ptch` at offset 12. Readers must walk chunks, not use fixed offsets.
- Encrypted devices carry a `ciph` chunk (332 bytes in the sample) between `meta` and `ptch`; the payload is unreadable.

### 2.2 Unfrozen payload

Plain UTF-8 patcher JSON ending in `\0`, usually `\n\0`. Tabs, 2-space and 4-space indents, LF and CRLF all occur in real files.

### 2.3 Frozen payload (big-endian from here on)

```
0   'mx@c'
4   u32 16            header size
8   u32 0
12  u32 D             offset of 'dlst' from payload start
16  file 0 bytes      main device JSON, including its trailing \0
..  file 1, file 2 ... back to back, no padding
D   'dlst' u32 size   sizes INCLUDE the 8-byte header from here on
      'dire' u32 size, one per file:
        'type' 12  4cc
        'fnam' n   NUL-terminated name, zero-padded to a multiple of 4
        'sz32' 12  file size
        'of32' 12  file offset from payload start (first = 16)
        'vers' 12  0
        'flag' 12  see below
        'mdat' 12  modification time, seconds since 1904-01-01 (Unix + 2082844800)
```

- Flags: `0x11` main patcher; `0x08` seen on a file run by `node.script` (and once on an `.aif`); `0` everything else.
- Type codes: `JSON` patchers and .json; `TEXT` .js, .txt; `gDSP` .gendsp; `gJIT` .genjit; `svg `, `PNG `, `AIFF`; externals `iLaX` .mxo, `mx64` .mxe64, `xdll` .mxe, `ELFX` .mxl_x86_64.
- A `.mxo` is a 4-byte `iLaX` entry followed by three type-0 entries: `name/zipfile`, `name/executable`, `name/plist`.
- Real frozen JSON can have bytes after the closing brace. Read with a raw decoder that ignores trailing data.

### 2.4 Evidence that writing works

| Project | Licence | What it does | Tag |
|---|---|---|---|
| Producer Pal [2] | MIT | Freezes its shipped device in Node with no Max: `amxd-container.ts`, `frozen-body.ts`, `freeze-device-from-root.ts` | VERIFIED (code read) |
| py2max [3] | MIT | Writes unfrozen devices; its docs report Max 9 loads them | code VERIFIED, loading REPORTED |
| js2max [4] | MIT | Writes a one-file frozen container, meta 7, mdat 0 | VERIFIED (code read) |
| My writer | ours | Byte-identical rebuild of CornerClip, kPlate140 (9 files each, with externals), Retrigger, Scale Viewer (3 files), FrozenTest (22 files) | VERIFIED |

The rebuild reused each original's file bytes, order, flags and times. It proves the layout, not that Live accepts new content.

Warnings:
- py2max notes that a device without a `project` block makes Max post "a project without a name is like a day without sunshine. fatal." Always write it. REPORTED [3]
- push3-max-lab says not to edit `.amxd` files as text, because Max and Live cache them and break silently. REPORTED [5]. That is about editing in place. For generated files: give changed scripts a new filename per build, then delete and reload the device.
- The same lab found no way to script freezing inside Max. We do not need one.

### 2.5 Reference writer (tested here on Python 3; clean to reuse)

```python
import json, struct
be = lambda *a: struct.pack('>%dI' % len(a), *a)
le = lambda n: struct.pack('<I', n)
def sub(cc, b): return cc + be(8 + len(b)) + b

def entry(cc, name, size, off, flag, mdat):
    n = name.encode() + b'\0'; n += b'\0' * (-len(n) % 4)
    return sub(b'dire', sub(b'type', cc) + sub(b'fnam', n) + sub(b'sz32', be(size))
        + sub(b'of32', be(off)) + sub(b'vers', be(0)) + sub(b'flag', be(flag)) + sub(b'mdat', be(mdat)))

def wrap(kind, meta, payload):
    return b'ampf' + le(4) + kind + b'meta' + le(4) + le(meta) + b'ptch' + le(len(payload)) + payload

def patcher_bytes(doc): return json.dumps(doc, indent='\t').encode() + b'\n\0'
def unfrozen(kind, doc): return wrap(kind, 0, patcher_bytes(doc))

def frozen(kind, files):          # [(name, 4cc, bytes, flag, mdat)], main device first with flag 0x11
    body = ents = b''
    for name, cc, data, flag, md in files:
        ents += entry(cc, name, len(data), 16 + len(body), flag, md); body += data
    return wrap(kind, 7, b'mx@c' + be(16, 0, 16 + len(body)) + body + sub(b'dlst', ents))
```

For reproducible builds use a fixed `mdat`. js2max writes 0.

## 3. Patcher JSON

### 3.1 Root

Smallest real device found: Ableton's `DoneLoading.amxd`, 4,292 bytes, saved by Max 9.1.5 [1]. VERIFIED. Skeleton from it, plus `openinpresentation` and version fields as Producer Pal sets them:

```json
{"patcher": {
  "fileversion": 1,
  "appversion": {"major": 9, "minor": 1, "revision": 5, "architecture": "x64", "modernui": 1},
  "classnamespace": "box",
  "rect": [100, 100, 800, 400],
  "openrect": [0, 0, 0, 169], "openrectmode": 0, "openinpresentation": 1,
  "default_fontsize": 10, "default_fontname": "Arial Bold",
  "gridsize": [8, 8], "boxanimatetime": 500,
  "boxes": [ {"box": {}} ],
  "lines": [ {"patchline": {"source": ["obj-1", 0], "destination": ["obj-2", 0]}} ],
  "parameters": {},
  "latency": 0, "is_mpe": 0, "external_mpe_tuning_enabled": 0,
  "minimum_live_version": "12.2", "minimum_max_version": "9", "platform_compatibility": 0,
  "project": {
    "version": 1, "creationdate": 3590052493, "modificationdate": 3590052493,
    "viewrect": [0, 0, 300, 500], "autoorganize": 1, "hideprojectwindow": 1,
    "showdependencies": 1, "autolocalize": 0, "contents": {"patchers": {}},
    "layout": {}, "searchpath": {}, "detailsvisible": 0, "amxdtype": 1633771873,
    "readonly": 0, "devpathtype": 0, "devpath": ".", "sortmode": 0, "viewmode": 0,
    "includepackages": 0},
  "autosave": 0
}}
```

- Set `amxdtype` to the container type code. 24 of 30 readable real files match; six older ones have 0 or no value, so Live seems to tolerate that.
- `latency` is in samples. `platform_compatibility`: 0 all, 1 Mac, 2 Windows. REPORTED [6]. No documented value for Push.
- `creationdate` 3590052493 is the commonest value in the files seen (14 of 30).

### 3.2 Boxes

Common keys: `id`, `maxclass`, `numinlets`, `numoutlets`, `outlettype`, `patching_rect [x,y,w,h]`, `varname`. Text objects use `maxclass:"newobj"` and `text`. Visible UI adds `presentation:1` and `presentation_rect`. Subpatchers and bpatchers nest a `patcher` object. VERIFIED.

| Object | in/out | outlettype |
|---|---|---|
| `plugin~`, `plugout~` | 2/2 | signal, signal (Producer Pal's writes `plugout~` as 2/0) |
| `midiin` 1/1, `midiparse` 1/8, `midiout` | | `midiparse` outlet 0 is a note pitch/velocity list (MEMORY) |
| `live.thisdevice` | 1/3 | bang, int, int |
| `live.dial`, `live.numbox` | 1/2 | "", float |
| `live.tab`, `live.menu` | 1/3 | "", "", float |
| `live.text` | 1/2 | "", "" |
| `live.gain~` | 2/5 | |
| `live.banks` | 1/1 | "" |
| `live.push` | 1/0 | |
| `live.miditool.in` | 1/2 (Max 8.6.2 files) | "", "" ; a third outlet since Max 8.6.3, REPORTED [7] |
| `live.miditool.out` | 1/0 | |
| `v8.codebox` | 1/n | "" each |
| `v8ui` | 1/0 or 1/1 | "" |

### 3.3 Presentation size

- Device view height is **169 px**. `openrect: [0,0,W,169]`; `W = 0` lets Live fit the width. Explicit widths seen: 116 to 407. VERIFIED in files.
- MIDI Tools use a different canvas: `[0,0,152,147]` in two devices, `[0,0,182,176]` in a third. VERIFIED. No maximum was found; treat 152 x 147 as the safe size.

## 4. Parameters (`live.*`)

A parameter object has `parameter_enable: 1` and its settings in `saved_attribute_attributes.valueof`:

```json
{"box": {"id": "obj-5", "maxclass": "live.dial", "varname": "Cutoff",
  "numinlets": 1, "numoutlets": 2, "outlettype": ["", "float"], "parameter_enable": 1,
  "patching_rect": [200, 40, 44, 48], "presentation": 1, "presentation_rect": [8, 20, 44, 48],
  "annotation_name": "Cutoff", "annotation": "Low-pass cutoff frequency.",
  "saved_attribute_attributes": {"valueof": {
    "parameter_longname": "Cutoff", "parameter_shortname": "Cutoff",
    "parameter_type": 0, "parameter_unitstyle": 3,
    "parameter_mmin": 20.0, "parameter_mmax": 20000.0, "parameter_exponent": 3.0,
    "parameter_initial_enable": 1, "parameter_initial": [1000.0],
    "parameter_modmode": 3}}}}
```

| Field | Values |
|---|---|
| `parameter_type` | 0 Float, 1 Int (up to 256 steps), 2 Enum, 3 Blob; `live.drop` uses 4 |
| `parameter_unitstyle` | 0 Int, 1 Float, 2 ms, 3 Hz, 4 dB, 5 %, 6 Pan, 7 Semitones, 8 MIDI note, 9 Custom, 10 Native |
| `parameter_units` | with unitstyle 9: a suffix or a sprintf form such as `"%.1f"` |
| `parameter_mmin` / `mmax` | omitted when at default (0 / 127) |
| `parameter_enum` | item list, with type 2 |
| `parameter_initial` | always a list; needs `parameter_initial_enable: 1` |
| `parameter_invisible` | 0 Automated and Stored, 1 Stored Only, 2 Hidden; 3 Visible, 4 Visible (Not Stored) from Max 9.2 |
| `parameter_modmode` | 0 None, 1 Unipolar, 2 Additive, 3 Bipolar, 4 Absolute |
| Others seen | `parameter_steps`, `order`, `linknames`, `modmin`, `modmax`, `speedlim`, `defer`, `info`, `annotation_name`, `button_mode`, `mapping_index` |

Field names and shape: VERIFIED in 3,000+ boxes. The value tables: consistent with that corpus, names from max9cli [6], so REPORTED.

Rules from Ableton's production guidelines (VERIFIED [1]):
- Long names must be unique, and must never change after release: Live recalls stored values by long name.
- No `live.dial[1]` style names. Give info text and a default for every control.
- Ableton usually uses Bipolar modulation for Float and Absolute for Int.
- A `live.*` object driven from inside the patch floods the undo history. Set it to Hidden.

### 4.1 Push banks

Saved at `patcher.parameters`:

```json
"parameters": {
  "obj-5": ["Cutoff", "Cutoff", 0],
  "obj-16::obj-32": ["Nested", "Nested", 0],
  "parameterbanks": {
    "0": {"index": 0, "name": "Main",
      "parameters": ["Cutoff", "-", "-", "-", "-", "-", "-", "-"],
      "buttons": ["-", "-", "-", "-", "-", "-", "-", "-"]}},
  "inherited_shortname": 1}
```

Shape VERIFIED in several devices. The first two strings are long and short name. `obj-16::obj-32` is a path into a bpatcher. Behaviour below is REPORTED, from one lab's dated tests, mostly against a virtual Push [5]:

- Devices without saved banks fell back to Live's default order in about 4 of 9 loads; a device with saved banks loaded correctly 9 of 9 times. A bank of only `-` counts as empty.
- Use at most **8 banks**. A ninth tab is hidden.
- `live.banks` edits at run time work, but renaming a bank or changing the bank count moves Push to the last bank.
- `Device.store_chosen_bank` crashes Live (12.4.15, 13.0b26, 13.0b28). Never call it.
- Quantized parameters take about 16 encoder detents per item. Two-item lists feel slow; put switches in `buttons`.
- Use visibility 3 for page selectors that should reach Push without being automatable. 1 and 2 never reach Push.
- A device loaded while switched off sends no parameter values until first enabled. Do not base start-up on them.

## 5. gen~ inside a device

VERIFIED against real files. A `gen~` box carries its own patcher with `classnamespace: "dsp.gen"`:

```json
{"box": {"id": "obj-3", "maxclass": "newobj", "text": "gen~ @title Filter",
  "numinlets": 2, "numoutlets": 2, "outlettype": ["signal", "signal"],
  "patching_rect": [30, 160, 140, 22],
  "patcher": {"fileversion": 1,
    "appversion": {"major": 9, "minor": 1, "revision": 5, "architecture": "x64", "modernui": 1},
    "classnamespace": "dsp.gen", "rect": [80, 100, 700, 500],
    "boxes": [
      {"box": {"id": "obj-1", "maxclass": "newobj", "text": "in 1", "numinlets": 0, "numoutlets": 1, "outlettype": [""], "patching_rect": [20, 20, 28, 22]}},
      {"box": {"id": "obj-2", "maxclass": "newobj", "text": "in 2", "numinlets": 0, "numoutlets": 1, "outlettype": [""], "patching_rect": [320, 20, 28, 22]}},
      {"box": {"id": "obj-3", "maxclass": "codebox", "code": "Param gain(1, min=0, max=4);\nout1 = in1 * gain;\nout2 = in2 * gain;\n",
        "fontface": 0, "fontname": "<Monospaced>", "fontsize": 12, "numinlets": 2, "numoutlets": 2, "outlettype": ["", ""], "patching_rect": [20, 60, 640, 340]}},
      {"box": {"id": "obj-4", "maxclass": "newobj", "text": "out 1", "numinlets": 1, "numoutlets": 0, "patching_rect": [20, 420, 35, 22]}},
      {"box": {"id": "obj-5", "maxclass": "newobj", "text": "out 2", "numinlets": 1, "numoutlets": 0, "patching_rect": [320, 420, 35, 22]}}],
    "lines": [
      {"patchline": {"source": ["obj-1", 0], "destination": ["obj-3", 0]}},
      {"patchline": {"source": ["obj-2", 0], "destination": ["obj-3", 1]}},
      {"patchline": {"source": ["obj-3", 0], "destination": ["obj-4", 0]}},
      {"patchline": {"source": ["obj-3", 1], "destination": ["obj-5", 0]}}]}}}
```

- Codebox `numinlets`/`numoutlets` must match the highest `inN`/`outN` in the code. Our generator should derive them.
- External form: `gen~ @gen name.gendsp`, or `gen~ name`. The `.gendsp` file is the same JSON. It must then be frozen (type `gDSP`).
- Drive a `Param` with a message: `live.dial` -> `prepend gain` -> gen~ inlet 1. REPORTED as tested in Max 9.2.0 [6]; the pattern also appears in many corpus patches.
- A gen~ that fails to compile gives no visible error in the device. Only a signal measurement shows it. REPORTED [5]
- Compile time: a 25,000-value table written as code took about 20 minutes and 33 GB; a 24-engine synth about 2 minutes on Push. REPORTED [5]. Keep tables in `Data`/`Buffer` and gen~ code modest.

## 6. JavaScript

| Form | Box | Self-contained |
|---|---|---|
| `v8.codebox` | `code` holds the source, `filename: "none"`, `fontname: "<Monospaced>"`, `saved_object_attributes: {"parameter_enable": 0}` | yes, VERIFIED [2] |
| `v8 file.js` | `newobj` with `text`, `filename`, `textfile: {"filename": "file.js", "flags": 0, "embed": 0, "autowatch": 1}` | freeze to embed, VERIFIED |
| `v8ui` | `maxclass: "v8ui"`, `filename`, same `textfile`, `border: 0`, `parameter_enable: 0` | freeze to embed, VERIFIED |
| `node.script x.js` | adds `saved_object_attributes: {autostart, defer, watch, node_bin_path, npm_bin_path}` | freeze, flag 0x08 |

- `textfile.embed` exists but is 0 in every file seen. Whether `embed: 1` with inline source works for `v8ui` is UNKNOWN. Plan on freezing.
- Write ES2022. Live 12 bundles an older Max 9 than standalone. REPORTED [6]
- `LiveAPI` is not usable until `live.thisdevice` bangs. Start from that bang. REPORTED, matches real devices.
- `fetch()` only from Max 9.2 (Live 13); `XMLHttpRequest` worked in 9.1.5. REPORTED [5]
- Producer Pal notes (REPORTED [2]): `save()`/`embedmessage` do not run inside Live; each Max-side parameter change is its own undo step; 774 parameters took 2.3 s to load.

Agent route on desktop: Producer Pal runs its MCP server in `node.script` inside a device. VERIFIED (box and code in repo [2]). `node.script` on Push standalone: UNKNOWN. `udpsend`/`udpreceive` worked from a device on Push over Wi-Fi: REPORTED [5].

## 7. Live 12 MIDI Tools

Containers `nagg` and `natt`. Real chain in h1data's Retrigger (VERIFIED, dissected [8]):

```
live.miditool.in  outlet 0 (notes)   -> js -> live.miditool.out
                  outlet 1 (context) -> t i i / setContext $2 -> js
live.dial -> t b f -> (f) setFactor $1 -> js,  then (b) bang -> live.miditool.in
```

A control stores its value first, then bangs `live.miditool.in` to run again.

**Notes dictionary** (outlet 0, and the required reply). Times are in beats:

```json
{"notes": [{"note_id": 1, "pitch": 60, "start_time": 0.0, "duration": 0.25,
  "velocity": 100.0, "mute": 0, "probability": 1.0, "velocity_deviation": 0.0, "release_velocity": 64.0}]}
```

Reply minimum per note: `pitch`, `start_time`, `duration`.

**Context dictionary** (outlet 1, arrives before the notes). REPORTED [7]:

```json
{"clip": {"time_selection_start": 0, "time_selection_end": 4, "insert_marker_time": 0,
          "first_note_start": 0, "last_note_end": 4, "lowest_pitch": 36, "highest_pitch": 72},
 "grid": {"interval": 0.25, "enabled": 1},
 "scale": {"scale_mode": 1, "root_note": 0, "scale_name": "Major", "scale_intervals": [0,2,4,5,7,9,11]},
 "seed": 0}
```

- `insert_marker_time` only when no notes are selected. `scale_name` from Live 12.0.5. `seed` from 12.1.5. Tuning data: UNKNOWN.
- The third outlet sends `pitch_range` messages (Max 8.6.3+).

**Rules**
- The reply must reach `live.miditool.out` in the same call chain. No `node.script`, `jweb`, `deferlow` or `delay` between them. Live reports "Received a Note dictionary asynchronously" or "Did not receive a Note dictionary in time". REPORTED [7]
- A Transformation replaces the selected notes; a Generator adds notes. REPORTED [7]
- Randomness must be seeded, and the seed may change only by user action. Ableton's checklist requires this. VERIFIED [1]
- Use `qlim` on control bangs (Separate uses `qlim 20`). VERIFIED [8]
- Parameters are not automatable. REPORTED [7]
- Push: a June 2024 memo says MIDI Tools are not available there. Ableton's MIDI Tools pack page also says they are not available on Push Standalone (REPORTED, search digest; the page may predate Live 13). Status in Live 13 UNKNOWN; do not advertise it.

**v8 handler** for `v8.codebox` (ours; passes in Node with a mock `Dict`, not run in Live; uses only documented `Dict` calls that Retrigger also uses):

```js
inlets = 1; outlets = 1;
var ctx = {}, amount = 0.5, out = new Dict();
function context(name) { ctx = JSON.parse(new Dict(name).stringify()); }
function setAmount(v) { amount = v; }
function dictionary(name) {
  var notes = [].concat(JSON.parse(new Dict(name).stringify()).notes || []);
  var res = notes.map(function (n) {
    return Object.assign({}, n, { velocity: Math.max(1, Math.min(127, n.velocity * amount)) });
  });
  out.parse(JSON.stringify({ notes: res }));
  outlet(0, "dictionary", out.name);
}
```

Route the context outlet through a message box `context $2`: the outlet sends `dictionary <name>`, so `$2` is the name. Keep the note logic in a pure function in a separate file, unit-test it in Node, and let the build script paste it into the codebox. Adam Murray's guide uses the newer `msg_dictionary(obj)` and `outlet_dictionary(0, obj)` handlers with Live 12.2+/Max 9: REPORTED [9].

The h1data repo has no licence file. Study it, do not copy it.

## 8. Push 3 standalone

| Point | Tag |
|---|---|
| Max objects outside the standard distribution "need to be compiled separately for Mac, PC and Push 3 Linux platforms" | VERIFIED, Ableton guidelines [1] |
| Two frozen devices embed `cornerclip~.mxl_x86_64` and `kplate140~.mxl_x86_64` (type `ELFX`) beside Mac and Windows builds | VERIFIED, own dissection |
| They run on Push hardware; build is x86-64 ELF, glibc 2.35 or lower, only `ext_main` exported, cross-built with Zig 0.15.2 for glibc 2.28 | REPORTED [5] |
| Ableton's Granulator III ships `.mxl_x86_64` externals | REPORTED [5] |
| Older sources say third-party externals are unsupported | REPORTED [10]; out of date by the rows above |
| Cycling '74's max-sdk repo has no Linux or `mxl` mention | VERIFIED (searched clone) |
| Intel i3-1115G4, about 7.7 GB RAM, 44.1 kHz, 128 samples | REPORTED [5] |
| `v8ui` drawing does not appear on Push; Push shows parameter banks | REPORTED [5] |
| Custom Push screen: `live.push` with `jit_matrix` 960 x 160, up to 30 fps, only Live 13 beta with Max 9.2; Live 12 rejects it | REPORTED [5] |
| No Max search path: freeze everything, or put files beside the device | REPORTED [5] |
| Overwriting an external that a loaded device uses crashed Live on Push; upload under a new name | REPORTED [5] |
| Sample import into a device needs Live 13.0b30 or later | REPORTED [5] |
| Ableton does not guarantee third-party devices on Push | REPORTED [11] |
| `node.script`, `jweb`, MIDI Tools on standalone | UNKNOWN |

The lab's text is AI-assisted with dated evidence logs. I rate it useful but unconfirmed. Bundled Max: Live 12.4.x has 9.1.5, Live 13 beta 9.2.1 or 9.2.2. REPORTED [5]

## 9. GenExpr reference

Basis: about 40 distinct real codeboxes, and the behaviour of `genlib_ops.h` as read in an exported project [12]. The official pages were blocked. Points from neither are tagged.

### 9.1 Grammar

```
program  := function* declaration* statement*
function := name "(" args ")" "{" statement* [ "return" expr ("," expr)* ";" ] "}"
decl     := ("Param"|"History"|"Delay"|"Data"|"Buffer") name [ "(" args ")" ] ("," name [...])* ";"
stmt     := name ("," name)* ("="|"+="|"-="|"*="|"/=") expr ("," expr)* ";"
          | "if" "(" expr ")" block ("else" "if" "(" expr ")" block)* ["else" block]
          | "for" "(" init ";" cond ";" step ")" block | "while" "(" expr ")" block
          | "break" ";" | "continue" ";" | obj "." method "(" args ")" ";"
expr     := ternary over || && ^^ | ^ & == != < <= > >= << >> + - * / % and unary - ! ~
args     := positional, then name=value
```

- One type: 64-bit float. True is 1, false is 0. No `var`; first assignment creates a local, valid for one sample.
- Functions come first and have no keyword. Then declarations, then statements.
- Extra targets on the left get 0: `a, b, c = 0;`.
- Comments `//` and `/* */`. A one-line codebox may omit the semicolon.
- Precedence is as in C (MEMORY). Use parentheses in our code so it cannot matter.
- `break`/`continue`, `/=`: MEMORY. `require("lib")` loads a `.genexpr` file; avoid it so devices stay self-contained.

### 9.2 Declarations and state

| Form | Meaning |
|---|---|
| `Param p(0.5, min=0, max=1);` | Set by message `p value`. Default comes first; `Param r(0.1, 20, 5)` makes 0.1 the default |
| `History h(0);` | One-sample memory. Reads the last sample's value until assigned in this sample, then the new one |
| `Delay d(samplerate*2);` | `d.write(x)`, `d.read(t, interp="linear")`; `t` in samples; default linear |
| `Data t(1024, 2);` | Local 64-bit array, zero at start |
| `Buffer b("name");` | Reads a Max `buffer~` (32-bit) |

Delay rules: power-of-two memory; read before write has a 1-sample minimum, read after write 0; cubic and spline need one more; longer than the maximum clamps.

`peek(buf, index, chan, index="samples", interp="none", boundmode="ignore")`, `poke(buf, value, index, chan)`, plus `sample`, `lookup`, `wave`, `nearest`, `cycle`, `dim(buf)`, `channels(buf)`. Bound modes: ignore, wrap, fold/mirror, clip/clamp.

Constants: `pi twopi halfpi invpi e degtorad radtodeg sqrt2 sqrt1_2 ln2 ln10 log2e log10e phi` (upper case also accepted for common ones), and `samplerate vectorsize voice voicecount mc_channel mc_channelcount elapsed`.

### 9.3 Operator semantics an interpreter must match

| Operator | Behaviour |
|---|---|
| `a / b` | 0 when `b == 0` |
| `a % b` | uses abs(b); result keeps the sign of `a`; 0 when b is near 0 |
| `pow` | NaN result becomes 0 |
| `wrap(v, lo, hi)` | half-open [lo, hi); swaps lo > hi; `lo == hi` returns lo |
| `fold` | reflects at both ends |
| `clamp` / `clip` | `min(max(v, lo), hi)` |
| `mix(x, y, a)` | `x + a*(y-x)` |
| `scale(in, il, ih, ol, oh, p)` | linear map with sign-preserving power `p` on the 0..1 value |
| `mtof(m, tuning=440)` | `tuning * exp(0.057762265 * (m-69))` |
| `atodb(a)` | -999 for a <= 0 |
| `dbtoa(d)` | `10^(0.05 d)` |
| `mstosamps`, `sampstoms` | `ms * sr / 1000` and inverse |
| `delta(x)`, `change(x)` | `x - x1`; sign of that |
| `dcblock(x)` | `y = x - x1 + 0.9997*y1` |
| `phasor(hz)` | adds hz/sr, wraps to [0,1), returns the value **after** the increment |
| `sah(x, trig, thr=0)` | samples when previous trig <= thr and trig > thr |
| `accum`/`+=` object | reset returns min, or min + incr, by `resetmode` |
| `noise()` | uniform -1..1. Seed our interpreter; do not expect equal samples |
| `gtp` and family (`>p`) | returns `a` if true, else 0 |
| `slide(x, up, down)` | `y += (x-y)/up` rising, `/down` falling, factors at least 1 (MEMORY) |
| `fixnan` | NaN and infinities to 0. `isnan` returns 1 or 0 (MEMORY) |
| `fixdenorm` | no-op in the exported desktop code |
| `fastsin`, `fastcos`, `fasttan`, `fastexp`, `fastpow` | approximations; allow tolerance |
| loops | exported code stops a runaway loop at 100,000 passes |

Full list: about 154 operators by category in gen-dsp's coverage document [12] (MIT, unofficial). Categories: math, comparison, logic, bitwise, trigonometry, powers, numeric, range, routing (`switch gate selector mix smoothstep r`), filter, waveform (`phasor cycle triangle train noise`), buffer, convert, DSP, FFT info.

### 9.4 Interpreter plan

1. Tokenizer and precedence parser for 9.1. About 40 operators cover the corpus: abs, sin, cos, tanh, exp, log, sqrt, pow, min, max, clip, wrap, fold, scale, mix, floor, round, sign, noise, mstosamps, slide, sah, delta, dcblock, peek, poke, dim, phasor, cycle, history and delay access.
2. **Give each stateful call site its own state**, keyed by syntax-tree node plus function call path. Two `phasor()` calls are two oscillators, and a helper called twice has two states.
3. Decide on state in conditional code. UNKNOWN whether gen~ advances an operator's state inside a branch not taken. House rule: no stateful operators inside `if` or loops; use `History`.
4. Restrict devices to the subset the interpreter supports. The build fails on any unknown name, because gen~ itself fails silently.
5. Test in Rust against the matching Common Tone kernel: same input, compare within tolerance.
6. The interpreter is a model. A capture from real Max is still needed to confirm it.

### 9.5 Licence line

`genlib` and exported gen~ C++ are dual-licensed: Cycling '74's Max-Generated Code licence, which limits commercial distribution, or GPLv3. VERIFIED, header read [12]. Neither fits an MIT/Apache repo. **Do not commit exported gen~ code or genlib.** GenExpr we write is ours, and running it in Max needs none of that code in the repo. Write the interpreter from the behaviour table, not from the C++.

## 10. Ableton Extensions SDK

| Question | Answer | Tag |
|---|---|---|
| What is it | TypeScript/JavaScript extensions run by Live, launched June 2026 in public beta | REPORTED [13] |
| Public package | **Not on npm**: `@ableton-extensions/sdk` returns 404. Ableton's placeholder `ableton-extensions-sdk` 1.0.0 only points to that name | VERIFIED [14] |
| How to get it | Ableton beta programme download: `ableton-extensions-sdk-1.0.0-beta.1.tgz` and a CLI tarball. The GitHub repo `Ableton/extensions-sdk` could not be cloned | REPORTED [13]; clone failure observed |
| Requires | Live 12.4.5+ **Suite**; Node 24.16+ | REPORTED [13] |
| Out of beta by Dec 2026; runs in Live 13; runs on Push | | UNKNOWN |

**Licence.** VERIFIED: I read `LICENSE.md` in the SDK tarball that a third-party repo has committed [15]. That repo's copy looks unauthorised, so I kept nothing from it.
- Allowed: build applications using "parts or all" of the SDK and publish, sell or distribute them under your own brand, royalty-free.
- Not allowed: distributing the SDK or parts of it outside your application, reverse engineering, using Ableton logos, breaking its UI guidelines.
- Also: confidentiality, a clause against building substantially similar technology, termination by Ableton, indemnity, German law. This is not an open-source licence. It is not legal advice; have the terms read before shipping.

**API surface.** REPORTED [16]. `activate(activation)` then `initialize(activation, "1.0.0")`:
- Song model: Song, tracks, take lanes, clips, MIDI notes read/write, scenes, cue points, devices, racks, Simpler, parameters, mixers.
- Services: commands, context-menu actions, modal web dialogs, progress dialogs, undo transactions, storage, file import, pre-FX audio render.
- Missing: real-time audio, transport, clip launch, browser, inserting third-party plugins.
- Plain V8 host without web globals. A local HTTP server inside an extension works in one public MCP project [15].

**Packaging.** `.ablx` is a ZIP with `manifest.json` (`name, author, entry, version, minimumApiVersion`) and one bundled JS file. Installed from Settings > Extensions. REPORTED [16]

**Verdict: optional extra, not a base.** It reaches only Suite users, and contributors and CI cannot fetch the SDK. If we do it: keep logic in SDK-free TypeScript, one thin adapter file, no SDK types or tarball in git, CI tests against our own mock, and release `.ablx` files built by a person who accepted the terms.

## 11. Build and test pipeline

1. `spec.toml` per device: type, parameters, banks, layout, GenExpr file, JS file.
2. A generator emits patcher JSON and calls the writer from 2.5. Stable ids, fixed dates, sorted output, so diffs are readable.
3. Static checks: container round trip; every line's ids and ports exist; `amxdtype` equals the type code; unique long names; at most 8 banks and every bank name real; presentation inside 169 px; codebox ports match code; no absolute paths in the file.
4. Logic tests: GenExpr through the interpreter; MIDI Tool JS in Node.
5. **Manual gate, cannot be automated here:** load each device in Live 12 with Max for Live, check the Max console, save and reopen the Set, measure output, then check on Push. Until that is done, mark the device "not yet tested in Live".

Fallback for gen~ limits: a Rust external built for `.mxo`, `.mxe64` and `.mxl_x86_64`, frozen into the device. This shares DSP with the plugins and is the only route found to our own compiled code on Push. Prove it with one device before planning on it.

## 12. Conflicts between sources

| Topic | A | B | Taken here |
|---|---|---|---|
| Externals on Push standalone | Not supported (2023 to 2024 posts) [10] | Supported if built for Linux [1][5] | B: primary text plus real files |
| Writing `.amxd` outside Max | Breaks silently [5] | Producer Pal ships that way [2] | B, with a manual load test |
| Default font | Arial Bold in Ableton's own examples | Ableton Sans Medium in others | Either; test both on Push |

## Sources

1. Ableton maxdevtools, MIT: https://github.com/Ableton/maxdevtools (`maxdiff/amxd_textconv.py`, `m4l-production-guidelines/m4l-production-guidelines.md`, `DoneLoading.amxd`, `CPU Reporter.amxd`, maxdiff test files)
2. Producer Pal, MIT: https://github.com/adamjmurray/producer-pal
3. py2max, MIT: https://github.com/shakfu/py2max
4. js2max, MIT: https://github.com/ktamas77/js2max
5. push3-max-lab-live13, code MIT, docs CC BY 4.0: https://github.com/cardamien/push3-max-lab-live13 (`guides/standalone.md`, `banks-and-parameters.md`, `controls-and-live-api.md`, `screen-drawing.md`, `samples-from-push.md`, `BUILDING.md`)
6. max9cli, MIT: https://github.com/cardamien/max9cli (`rules/live-params.md`, `patcher-attrs.md`, `patcher-types.md`, `recipes/control-into-gen.md`)
7. Cycling '74 docs, search extracts only: https://docs.cycling74.com/userguide/m4l/live_miditools/ , https://docs.cycling74.com/legacy/max8/refpages/live.miditool.in , https://docs.cycling74.com/reference/live.banks , https://docs.cycling74.com/userguide/gen/gen_genexpr/ ; Ableton release notes, search extracts only: https://www.ableton.com/en/release-notes/live-12/
8. h1data MIDI Tool examples, no licence file: https://github.com/h1data/M4L-MIDI-tool-examples
9. Adam Murray, v8 MIDI Tools, search extract only: https://adammurray.link/max-for-live/v8-in-live/midi-tools/
10. CDM, search extract only: https://cdm.link/making-max-for-live-devices-work-on-push-and-push-3-standalone/
11. Ableton help, search extract only: https://help.ableton.com/hc/en-us/articles/8506527153308
12. gen-dsp: https://github.com/shakfu/gen-dsp (`docs/graph/coverage.md`; `examples/gen_export/fm_bells/gen_dsp/genlib_ops.h`, which is Cycling '74's file)
13. Extensions SDK, search extracts only: https://ableton.github.io/extensions-sdk/ , https://www.ableton.com/en/live/extensions/ , https://www.ableton.com/en/blog/introducing-extensions-sdk/ , https://help.ableton.com/hc/en-us/articles/27303428331420
14. npm registry: https://registry.npmjs.org/ableton-extensions-sdk and https://registry.npmjs.org/@ableton-extensions%2Fsdk (404)
15. ableton-live-mcp, MIT, with a vendored SDK we must not copy: https://github.com/ulm0/ableton-live-mcp
16. Extension skill, MIT: https://github.com/aker-dev/ableton-extension-skill ; also Loophole, MIT: https://github.com/OthmanAdi/loophole
17. Corpus for box, parameter and codebox statistics: https://github.com/stretta/beap , https://github.com/NSGoat/m4m8 , https://github.com/composingcap/grainflow , https://github.com/sdinulescu/AnaloGen , https://github.com/Leofltt/lf.gen , https://github.com/Cycling74/miraweb , https://github.com/Cycling74/max-sdk , https://github.com/anzbert/m4l_tools
