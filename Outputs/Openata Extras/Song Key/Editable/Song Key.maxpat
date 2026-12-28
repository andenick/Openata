{
	"patcher": {
		"fileversion": 1,
		"appversion": {
			"major": 9,
			"minor": 1,
			"revision": 5,
			"architecture": "x64",
			"modernui": 1
		},
		"classnamespace": "box",
		"rect": [
			100,
			100,
			1500,
			800
		],
		"openrect": [
			0,
			0,
			402,
			169
		],
		"openrectmode": 0,
		"bglocked": 0,
		"openinpresentation": 1,
		"default_fontsize": 10,
		"default_fontface": 0,
		"default_fontname": "Ableton Sans Medium",
		"gridonopen": 1,
		"gridsize": [
			8,
			8
		],
		"gridsnaponopen": 1,
		"boxanimatetime": 500,
		"devicewidth": 402,
		"integercoordinates": 1,
		"description": "Read the Set's scale, choose a key by hand or follow another Song Key. Move incoming notes to the scale while keeping their channels, pressure and releases.",
		"digest": "Read the Set's scale, choose a key by hand or follow another Song Key. Move incoming notes to the scale while keeping their channels, pressure and releases.",
		"tags": "Common Tone Midi",
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						10,
						700,
						20
					],
					"text": "Openata Song Key, Common Tone. Read the Set's scale, choose a key by hand or follow another Song Key. Move incoming notes to the scale while keeping their channels, pressure and releases. MIT OR Apache-2.0."
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"bang",
						"int",
						"int"
					],
					"patching_rect": [
						20,
						40,
						117,
						22
					],
					"text": "live.thisdevice"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						160,
						40,
						82,
						22
					],
					"text": "live.banks"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "v8ui",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						700,
						200,
						100
					],
					"border": 0,
					"filename": "ct-song_key-display-801e5b6f.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-song_key-display-801e5b6f.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						220,
						157
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						720,
						61,
						22
					],
					"text": "midiout"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						475,
						96,
						22
					],
					"text": "prepend midi"
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"int"
					],
					"patching_rect": [
						20,
						400,
						54,
						22
					],
					"text": "midiin"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 5,
					"outlettype": [
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						20,
						510,
						420,
						120
					],
					"code": "// Openata Song Key, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"source\": 0, \"root\": 0, \"scale\": 0, \"snap\": 0, \"shift\": 0, \"share\": 0};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\n// Prelude of a MIDI effect that needs every message, not only notes (raw=True in device.py).\n// The device defines onMidi(status, a, b); status includes the channel, and b is 0 for messages of two bytes. As in\n// midi_prelude.js it may define tick(beats) and stopped(). It must define forget(): put pressure and controllers back to rest\n// with put(), then clear every memory of keys and notes. put() then sends at once, and all notes are ended after it.\ninlets = 1; outlets = 5;\nvar ready = false, running_ = 0, first_ = -1, awake = true, direct = false, since = null, rolling = false, notes_ = {};\nmidi.immediate = 1;               // as in midi_prelude.js\nif (typeof tick === \"function\") tick.immediate = 1;\nfunction midi(byte_) {\n  var status, a;\n  if (byte_ >= 248) return;                                                         // clock and the like do not belong to a track\n  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }     // system messages are skipped up to the next status\n  if (!running_) return;\n  status = running_ & 240;\n  if (status === 192 || status === 208) heard_(running_, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard_(running_, a, byte_); }\n}\nfunction heard_(status, a, b) {\n  var kind = status & 240, key = (status & 15) * 128 + a;\n  if (!awake) return;\n  // A key that went down while the device was off reached the instrument without us, so its release must get there too.\n  if (since && kind === 144 && b > 0) since[key] = 1;\n  else if (since && (kind === 128 || kind === 144) && !since[key]) { put(status, a, b); return; }\n  onMidi(status, a, b);\n}\n// Sends one message, now or after delayMs. A pipe holds it, and pipes send their right outlet first, so the status goes last here.\nfunction put(status, a, b, delayMs) {\n  var kind = status & 240, two = kind === 192 || kind === 208, key = (status & 15) * 128 + a, on = kind === 144 && b > 0, n, t;\n  if (direct) { outlet(4, status); outlet(4, a); if (!two) outlet(4, b); return; }\n  if (!awake) return;\n  if (on || kind === 128 || kind === 144) {                                          // when the last start and the last end of each note leave the pipe\n    t = now() + (delayMs || 0); n = notes_[key] || (notes_[key] = { on: -1e12, off: -1e12 });\n    if (on) n.on = Math.max(n.on, t); else n.off = Math.max(n.off, t);\n  }\n  if (two) outlet(1, [a, status, delayMs || 0]); else outlet(0, [b, a, status, delayMs || 0]);\n}\nfunction now() { var t = max.time; return typeof t === \"number\" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\nfunction mod(a, b) { return ((a % b) + b) % b; }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. What waits in the pipes is thrown away, so an end\n// that has not certainly left by now is sent again: one end too many is harmless.\nfunction power(on) {\n  var k, n, t = now() - 50;\n  on = !!on;\n  if (on === awake) return;\n  if (!on) {\n    outlet(0, \"clear\"); outlet(1, \"clear\"); direct = true; forget();\n    for (k in notes_) { n = notes_[k]; if (n.on >= n.off || n.off > t) put(128 | Math.floor(k / 128), k % 128, 64); }\n    direct = false; notes_ = {}; awake = false;\n  } else { forget(); awake = true; since = {}; }\n}\n// Live's transport. The clock's own watchdog would notice too, but later.\nfunction playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === \"function\") stopped(); }\nfunction show(name, list) { outlet(2, [\"show\", name].concat(list)); }\n// Turns a control listed in writes=[...]. \"set\" keeps the control from answering, so P is changed here.\nfunction turn(id, value) { P[id] = value; outlet(3, [id, value]); }\n// live.thisdevice: the controls have sent their stored values, and the Live API may be used from now on.\nfunction bang() { ready = true; if (typeof start === \"function\") start(); }\n// One sender per Max process. The message carries intervals relative to the root.\n// Reading the Set happens only on the low-priority queue, never inside onMidi.\nvar scales = [\n  [0,2,4,5,7,9,11], [0,2,3,5,7,8,10], [0,2,3,5,7,9,10], [0,1,3,5,7,8,10],\n  [0,2,4,6,7,9,11], [0,2,4,5,7,9,10], [0,2,3,5,7,8,11],\n  [0,2,4,7,9], [0,3,5,7,10], [0,1,2,3,4,5,6,7,8,9,10,11]\n];\nvar scaleNames = [\"Major\",\"Minor\",\"Dorian\",\"Phrygian\",\"Lydian\",\"Mixolydian\",\"Harm minor\",\"Major pent\",\"Minor pent\",\"Chromatic\"];\nvar song = null, remote = null, activeKey = null, sharing = false;\nvar reader = null, observers = [], poll = new Task(readSong), refresh = new Task(readSong);\nvar held = {}, counts = {}, sustain = {};\n\nfunction keyData(root, enabled, intervals, name) {\n  if (!Number.isInteger(root) || root < 0 || root > 11 || (enabled !== 0 && enabled !== 1)) return null;\n  var mask = 0, steps = [], i;\n  for (i = 0; i < intervals.length; ++i) {\n    var n = intervals[i];\n    if (!Number.isInteger(n) || n < 0 || n > 12) return null;\n    if (n !== 12) mask |= 1 << n;\n  }\n  if (!(mask & 1) || mask === 1) return null;\n  for (i = 0; i < 12; ++i) if (mask & (1 << i)) steps.push(i);\n  if (!name) {\n    for (i = 0; i < scales.length; ++i) if (steps.join() === scales[i].join()) name = scaleNames[i];\n  }\n  return {root:root, enabled:enabled, mask:mask, steps:steps, name:name || \"Custom\"};\n}\nfunction sendKey() {\n  if (activeKey) outlet(3, [\"songkey\", activeKey.root, activeKey.enabled].concat(activeKey.steps));\n  else outlet(3, \"keygone\");\n}\nfunction updateKey() {\n  if (!ready || !awake) return;\n  activeKey = P.source === 0 ? song : P.source === 1 ? keyData(P.root, 1, scales[P.scale], scaleNames[P.scale]) : remote;\n  var was = sharing;\n  sharing = !!P.share && P.source !== 2;\n  if (sharing) sendKey();\n  else if (was) outlet(3, \"keygone\");\n  var k = activeKey;\n  show(\"key\", k ? [k.root, k.mask, k.enabled, k.name, Number(sharing)] : [-1, 0, 0, \"Waiting\", Number(sharing)]);\n}\nfunction bus(type, root, enabled) {\n  if (!ready || !awake) return;\n  if (type === \"request\" && sharing) sendKey();\n  if (P.source !== 2) return;\n  if (type === \"songkey\") {\n    var k = keyData(root, enabled, arrayfromargs(arguments).slice(3), \"\");\n    if (!k) return;\n    remote = k;\n  } else if (type === \"keygone\") remote = null;\n  else return;\n  updateKey();\n}\nfunction changed(id) {\n  if (!ready || !awake) return;\n  if (id === \"source\") remote = null;\n  updateKey();\n  if (id === \"source\" && P.source === 2) outlet(3, \"request\");\n}\nfunction notified() { if (awake && ready) refresh.schedule(0); }\nfunction readOne(id) {\n  var value = reader.get(id);\n  return value !== null && typeof value === \"object\" ? value[0] : value;\n}\nfunction readSong() {\n  if (!awake || !ready) return;\n  var k = null;\n  try {\n    if (!reader || !Number(reader.id)) {\n      reader = new LiveAPI(null, \"live_set\");\n      if (Number(reader.id)) {\n        observers = [];\n        [\"root_note\", \"scale_intervals\", \"scale_name\", \"scale_mode\"].forEach(function (p) {\n          try {\n            var o = new LiveAPI(notified, \"live_set\");\n            o.property = p; observers.push(o);\n          } catch (e) {} // polling also covers properties that cannot be observed\n        });\n      }\n    }\n    if (Number(reader.id)) {\n      var mode = 1, name = \"\";\n      try { var a = readOne(\"scale_mode\"); if (a != null) mode = Number(a); } catch (e) {}\n      try { name = [].concat(reader.get(\"scale_name\") || []).join(\" \"); } catch (e) {}\n      k = keyData(readOne(\"root_note\"), mode, reader.get(\"scale_intervals\"), name);\n    }\n  } catch (e) { reader = null; }\n  if (JSON.stringify(k) !== JSON.stringify(song)) {\n    song = k;\n    if (P.source === 0) updateKey();\n  }\n  poll.schedule(1000);\n}\nfunction start() {\n  updateKey();\n  if (P.source === 2) outlet(3, \"request\");\n  refresh.schedule(0);\n}\n\nfunction pitchFor(p) {\n  var k = activeKey;\n  if (!k || !k.enabled || P.snap === 3) return p;\n  p = limit(p + P.shift, 0, 127);\n  for (var distance = 0; distance < 12; ++distance) {\n    var down = p - distance, up = p + distance;\n    var lower = down >= 0 && (k.mask & (1 << mod(down - k.root, 12)));\n    var higher = up <= 127 && (k.mask & (1 << mod(up - k.root, 12)));\n    if (lower && P.snap !== 2) return down;\n    if (higher && P.snap !== 1) return up;\n  }\n  // At a MIDI boundary the requested direction can contain no scale tones.\n  for (var d = 1; d < 12; d++) {\n    var q = P.snap === 1 ? p + d : p - d;\n    if (q >= 0 && q <= 127 && (k.mask & (1 << mod(q - k.root, 12)))) return q;\n  }\n  return p;\n}\n\n// Each channel has its own note space. Inputs that converge on one output share\n// a gate until the last release. Repeated presses of one key release in order.\nfunction onMidi(status, a, b) {\n  var kind = status & 240, ch = status & 15, id = 128 * ch + a, keys = held[id], q, target;\n  if (kind === 144 && b) {\n    q = pitchFor(a);\n    target = 128 * ch + q;\n    if (!keys) keys = held[id] = [];\n    keys.push(q);\n    counts[target] = (counts[target] || 0) + 1;\n    if (counts[target] === 1) put(status, q, b);\n    show(\"last\", [a, q]);\n  } else if (kind === 128 || kind === 144) {\n    if (!keys) return;\n    q = keys.shift();\n    if (!keys.length) delete held[id];\n    target = 128 * ch + q;\n    if (--counts[target] === 0) { delete counts[target]; put(status, q, b); }\n  } else if (kind === 160) {\n    if (keys) put(status, keys[keys.length - 1], b);\n  } else {\n    if (kind === 176) {\n      if (a === 64) sustain[ch] = b >= 64;\n      if (a === 121) sustain[ch] = false;\n      if (a === 120 || a === 123) endChannel(ch);\n    }\n    put(status, a, b);\n  }\n}\nfunction endChannel(ch) {\n  if (sustain[ch]) put(176 | ch, 64, 0);\n  sustain[ch] = false;\n  for (var id in counts) if (Math.floor(id / 128) === ch) {\n    put(128 | ch, id % 128, 64); delete counts[id];\n  }\n  for (var note in held) if (Math.floor(note / 128) === ch) delete held[note];\n}\nfunction stopped() {\n  for (var ch = 0; ch < 16; ch++) endChannel(ch);\n}\nfunction forget() {\n  // raw_prelude flushes sounding notes directly when the device leaves.\n  if (direct) {\n    for (var ch = 0; ch < 16; ++ch) if (sustain[ch]) put(176 | ch, 64, 0);\n    if (sharing) outlet(3, \"keygone\");\n    sharing = false; remote = null; song = null;\n    refresh.cancel(); poll.cancel(); restart.cancel();\n  } else restart.schedule(0);\n  held = {}; counts = {}; sustain = {};\n}\nvar restart = new Task(start);\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 0
					},
					"varname": "script"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "newobj",
					"numinlets": 4,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						20,
						640,
						103,
						22
					],
					"text": "pipe 0 0 0 0."
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 3,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						160,
						640,
						89,
						22
					],
					"text": "pipe 0 0 0."
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						240,
						460,
						47,
						22
					],
					"text": "t i i"
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						340,
						430,
						40,
						22
					],
					"text": "0"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						300,
						490,
						103,
						22
					],
					"text": "prepend power"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						340,
						400,
						68,
						22
					],
					"text": "freebang"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						480,
						685,
						166,
						22
					],
					"text": "s openata.songkey.v1"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "newobj",
					"numinlets": 0,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						480,
						570,
						166,
						22
					],
					"text": "r openata.songkey.v1"
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						480,
						610,
						89,
						22
					],
					"text": "prepend bus"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						640,
						340,
						117,
						22
					],
					"text": "prepend playing"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						640,
						40,
						103,
						22
					],
					"text": "path live_set"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						640,
						70,
						75,
						22
					],
					"text": "live.path"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						640,
						100,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						640,
						130,
						145,
						22
					],
					"text": "property is_playing"
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						640,
						160,
						103,
						22
					],
					"text": "live.observer",
					"saved_object_attributes": {
						"_persistence": 0
					}
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.87451,
						0.894118,
						0.886275,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						0,
						0,
						402,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						232,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						342,
						6,
						54,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Key",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						237,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Source",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						235,
						127,
						48,
						14
					],
					"varname": "label_source"
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Root",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						285,
						127,
						48,
						14
					],
					"varname": "label_root"
				}
			},
			{
				"box": {
					"id": "obj-30",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Scale",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						235,
						31,
						98,
						14
					],
					"varname": "label_scale"
				}
			},
			{
				"box": {
					"id": "obj-31",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Play",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						347,
						8,
						46,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-32",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Snap",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						345,
						127,
						48,
						14
					],
					"varname": "label_snap"
				}
			},
			{
				"box": {
					"id": "obj-33",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						200,
						46,
						16
					],
					"varname": "source",
					"parameter_enable": 1,
					"annotation": "Live reads the Set. Manual uses Root and Scale. Shared follows another Song Key with Share on. Choices: Live, Manual, Shared. Default Live.",
					"annotation_name": "Source",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						236,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Source",
							"parameter_enum": [
								"Live",
								"Manual",
								"Shared"
							],
							"parameter_info": "Live reads the Set. Manual uses Root and Scale. Shared follows another Song Key with Share on. Choices: Live, Manual, Shared. Default Live.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Source",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Source",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-34",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						152,
						22
					],
					"text": "prepend param source"
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						46,
						16
					],
					"varname": "root",
					"parameter_enable": 1,
					"annotation": "Choose the first note of the scale in Manual mode. Choices: C, Db, D, Eb, E, F, F#, G, Ab, A, Bb, B. Default C.",
					"annotation_name": "Root",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						286,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Root",
							"parameter_enum": [
								"C",
								"Db",
								"D",
								"Eb",
								"E",
								"F",
								"F#",
								"G",
								"Ab",
								"A",
								"Bb",
								"B"
							],
							"parameter_info": "Choose the first note of the scale in Manual mode. Choices: C, Db, D, Eb, E, F, F#, G, Ab, A, Bb, B. Default C.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Root",
							"parameter_mmax": 11,
							"parameter_modmode": 0,
							"parameter_shortname": "Root",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-36",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						265,
						138,
						22
					],
					"text": "prepend param root"
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						200,
						96,
						16
					],
					"varname": "scale",
					"parameter_enable": 1,
					"annotation": "Choose a scale when Source is Manual. Choices: Major, Minor, Dorian, Phrygian, Lydian, Mixolydian, Harm minor, Major pent, Minor pent, Chromatic. Default Major.",
					"annotation_name": "Scale",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						236,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Scale",
							"parameter_enum": [
								"Major",
								"Minor",
								"Dorian",
								"Phrygian",
								"Lydian",
								"Mixolydian",
								"Harm minor",
								"Major pent",
								"Minor pent",
								"Chromatic"
							],
							"parameter_info": "Choose a scale when Source is Manual. Choices: Major, Minor, Dorian, Phrygian, Lydian, Mixolydian, Harm minor, Major pent, Minor pent, Chromatic. Default Major.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Scale",
							"parameter_mmax": 9,
							"parameter_modmode": 0,
							"parameter_shortname": "Scale",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-38",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						145,
						22
					],
					"text": "prepend param scale"
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						410,
						200,
						46,
						16
					],
					"varname": "snap",
					"parameter_enable": 1,
					"annotation": "Nearest favours the lower note on a tie. Through leaves pitches unchanged and keeps sharing the key. Choices: Nearest, Down, Up, Through. Default Nearest.",
					"annotation_name": "Snap",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						346,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Snap",
							"parameter_enum": [
								"Nearest",
								"Down",
								"Up",
								"Through"
							],
							"parameter_info": "Nearest favours the lower note on a tie. Through leaves pitches unchanged and keeps sharing the key. Choices: Nearest, Down, Up, Through. Default Nearest.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Snap",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Snap",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						138,
						22
					],
					"text": "prepend param snap"
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						200,
						46,
						48
					],
					"varname": "shift",
					"parameter_enable": 1,
					"annotation": "Transpose in semitones before snapping. Through skips this step. Range -12 to 12 st, default 0 st.",
					"annotation_name": "Shift",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						346,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Shift",
							"parameter_info": "Transpose in semitones before snapping. Through skips this step. Range -12 to 12 st, default 0 st.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Shift st",
							"parameter_mmax": 12.0,
							"parameter_mmin": -12.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Shift",
							"parameter_type": 1,
							"parameter_unitstyle": 7
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-42",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						145,
						22
					],
					"text": "prepend param shift"
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						670,
						200,
						46,
						16
					],
					"text": "Share",
					"varname": "share",
					"parameter_enable": 1,
					"annotation": "Send the current key to other Song Key devices. Choose one sender per Set. Shared never sends its key back. Choices: Off, On. Default Off.",
					"annotation_name": "Share",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						346,
						99,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Share",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Send the current key to other Song Key devices. Choose one sender per Set. Shared never sends its key back. Choices: Off, On. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Share",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Share",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Share",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						145,
						22
					],
					"text": "prepend param share"
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "newobj",
					"numinlets": 7,
					"numoutlets": 7,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1640,
						60,
						278,
						22
					],
					"text": "route ground card line text muted glow"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						100,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-47",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						130,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-48",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						160,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-49",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						190,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-50",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						220,
						173,
						22
					],
					"text": "bordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-51",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						250,
						208,
						22
					],
					"text": "focusbordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-52",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						187,
						22
					],
					"text": "activebgcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						310,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-54",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						152,
						22
					],
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-55",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						370,
						201,
						22
					],
					"text": "activedialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-56",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
						215,
						22
					],
					"text": "activefgdialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-57",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						430,
						215,
						22
					],
					"text": "activeneedlecolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-58",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						460,
						201,
						22
					],
					"text": "activetextcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-59",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						490,
						201,
						22
					],
					"text": "activebgoncolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-60",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						520,
						215,
						22
					],
					"text": "activetextoncolor $1 $2 $3 $4"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-7",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						0
					],
					"destination": [
						"obj-9",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						0
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						1
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						2
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						1
					],
					"destination": [
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-10",
						0
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-10",
						1
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						4
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						1
					],
					"destination": [
						"obj-11",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						0
					],
					"destination": [
						"obj-12",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-12",
						0
					],
					"destination": [
						"obj-11",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-11",
						0
					],
					"destination": [
						"obj-13",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						2
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						3
					],
					"destination": [
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-16",
						0
					],
					"destination": [
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-17",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-19",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-19",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						0
					],
					"destination": [
						"obj-21",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-22",
						0
					],
					"destination": [
						"obj-23",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-23",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						1
					],
					"destination": [
						"obj-23",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-18",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-33",
						0
					],
					"destination": [
						"obj-34",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-35",
						0
					],
					"destination": [
						"obj-36",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-36",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-36",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-38",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-38",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-38",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-40",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-42",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-43",
						0
					],
					"destination": [
						"obj-44",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-4",
						0
					],
					"destination": [
						"obj-45",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-46",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						1
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-47",
						0
					],
					"destination": [
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-47",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-48",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-27",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						4
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-49",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-49",
						0
					],
					"destination": [
						"obj-29",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-49",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-31",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-49",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						2
					],
					"destination": [
						"obj-50",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						1
					],
					"destination": [
						"obj-52",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						5
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-53",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-54",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-53",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-53",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-53",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-55",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						2
					],
					"destination": [
						"obj-56",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-56",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-57",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-58",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-58",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						5
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-59",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						3
					],
					"destination": [
						"obj-60",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-60",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-33": [
				"Source",
				"Source",
				0
			],
			"obj-35": [
				"Root",
				"Root",
				0
			],
			"obj-37": [
				"Scale",
				"Scale",
				0
			],
			"obj-39": [
				"Snap",
				"Snap",
				0
			],
			"obj-41": [
				"Shift st",
				"Shift",
				0
			],
			"obj-43": [
				"Share",
				"Share",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Source",
						"Root",
						"Scale",
						"Snap",
						"Shift st",
						"Share",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"Share",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				}
			},
			"inherited_shortname": 1
		},
		"dependency_cache": [],
		"latency": 0,
		"is_mpe": 1,
		"external_mpe_tuning_enabled": 0,
		"minimum_live_version": "12.2",
		"minimum_max_version": "9",
		"platform_compatibility": 0,
		"project": {
			"version": 1,
			"creationdate": 3590052493,
			"modificationdate": 3590052493,
			"viewrect": [
				0,
				0,
				300,
				500
			],
			"autoorganize": 1,
			"hideprojectwindow": 1,
			"showdependencies": 1,
			"autolocalize": 0,
			"contents": {
				"patchers": {}
			},
			"layout": {},
			"searchpath": {},
			"detailsvisible": 0,
			"amxdtype": 1835887981,
			"readonly": 0,
			"devpathtype": 0,
			"devpath": ".",
			"sortmode": 0,
			"viewmode": 0,
			"includepackages": 0
		},
		"autosave": 0
	}
}
