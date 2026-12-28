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
			620,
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
		"devicewidth": 620,
		"integercoordinates": 1,
		"description": "Echoes notes instead of sound, and lets the echoes climb through Live's scale, turn back, bounce closer together and drop out by chance. One played note becomes a small figure; Live's Note Echo repeats with one fixed interval and even spacing.",
		"digest": "Echoes notes instead of sound, and lets the echoes climb through Live's scale, turn back, bounce closer together and drop out by chance. One played note becomes a small figure; Live's Note Echo repeats with one fixed interval and even spacing.",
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
					"text": "Openata Note Echo, Common Tone. Echoes notes instead of sound, and lets the echoes climb through Live's scale, turn back, bounce closer together and drop out by chance. One played note becomes a small figure; Live's Note Echo repeats with one fixed interval and even spacing. MIT OR Apache-2.0."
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
					"filename": "ct-echoes-display-dd0e2fb6.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-echoes-display-dd0e2fb6.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						168,
						157
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 8,
					"outlettype": [
						"",
						"",
						"",
						"int",
						"int",
						"",
						"int",
						""
					],
					"patching_rect": [
						20,
						440,
						160,
						22
					],
					"text": "midiparse"
				}
			},
			{
				"box": {
					"id": "obj-6",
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
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 7,
					"numoutlets": 2,
					"outlettype": [
						"int",
						""
					],
					"patching_rect": [
						20,
						680,
						160,
						22
					],
					"text": "midiformat"
				}
			},
			{
				"box": {
					"id": "obj-8",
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
					"id": "obj-9",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						510,
						420,
						120
					],
					"code": "// Openata Note Echo, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"time\": 7, \"free\": 300, \"repeats\": 5, \"bounce\": 0, \"step\": 2, \"unit\": 0, \"turn\": 3, \"feedback\": 80, \"accent\": 0, \"chance\": 100, \"seed\": 1, \"length\": 0, \"dry\": 1, \"follow_live\": 1, \"manual_bpm\": 120};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\n// MIDI effect prelude. The device defines onNote(pitch, velocity). It also defines tick(beats) if it has a clock, stopped() if\n// something must end when Live stops, and forget() if it remembers keys or notes: forget() clears that memory and sends nothing.\n// No stuck notes, whatever the script does: a [flush] after the [pipe] knows what really sounds and ends it when the device is\n// switched off or deleted (see midi_effect in device.py).\ninlets = 1; outlets = 2;\nvar awake = true, since = null, rolling = false, follows = {}, shares = {};\nnote.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters\nif (typeof tick === \"function\") tick.immediate = 1;\nfunction note(pitch, velocity) {\n  if (!awake) return;\n  // A key that went down while the device was off reached the instrument without us, so its release must get there too.\n  if (since) { if (velocity > 0) since[pitch] = 1; else if (!since[pitch]) { outlet(0, [pitch, 0, 0]); return; } }\n  onNote(pitch, velocity);\n}\nfunction send(pitch, velocity, delayMs) { if (awake) outlet(0, [Math.round(pitch), Math.round(velocity), delayMs || 0]); }\nfunction show(name, list) { outlet(1, [\"show\", name].concat(list)); }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.\nfunction power(on) {\n  if (!on) cancelLocal();\n  on = !!on;\n  if (on === awake) return;\n  awake = on; follows = {}; shares = {};\n  if (on) since = {};\n  if (typeof forget === \"function\") forget();\n}\n// Live's transport. The clock's own watchdog would notice too, but later.\nfunction playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === \"function\") stopped(); }\nfunction now() { var t = max.time; return typeof t === \"number\" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\nfunction mod(a, b) { return ((a % b) + b) % b; }\n// Plays `pitches` for one held input note and releases exactly those, even if a control moved in between. A pitch that several\n// keys share sounds until the last of them is up, and is struck again by each.\nfunction follow(input, velocity, pitches) {\n  var old = follows[input] || [], list = [], i, p;\n  delete follows[input];\n  for (i = 0; i < old.length; i++) if (!--shares[old[i]]) { delete shares[old[i]]; send(old[i], 0); }\n  if (!(velocity > 0)) return;\n  for (i = 0; i < pitches.length; i++) {\n    p = Math.round(pitches[i]); if (p < 0 || p > 127 || list.indexOf(p) >= 0) continue;\n    if (shares[p]) send(p, 0);\n    shares[p] = (shares[p] || 0) + 1; list.push(p); send(p, velocity);\n  }\n  follows[input] = list;\n}\n// 0 to 1, the same every time for the same three whole numbers. P.seed chooses the row. Park and Miller's multiplier (1988) and\n// Marsaglia's xorshift (2003).\nfunction dice(kind, slot, take) {\n  var x = 1 + P.seed * 8 + kind, more = [slot, take, 0], i;\n  for (i = 0; i < 3; i++) {\n    x = (x * 48271 + (more[i] & 0xffffff) * 16807 + 11) % 2147483647;\n    x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0;\n  }\n  return x / 4294967296;\n}\n// Live's tempo, and its scale if the device has a variable songScale. The Live API answers only once the device has loaded, so ask\n// until it does. A device that must act on a change defines songMoved(name).\nvar bpm = 120, known = false, watching = [], tries = 0, asker = new Task(ask, this);\nasker.schedule(500);\nfunction ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }\nfunction ask() {\n  if (!Number(new LiveAPI(null, \"live_set\").id)) { if (++tries < 60) asker.schedule(1000); return; }\n  watch(\"tempo\", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; return true; } });\n  if (typeof songScale === \"undefined\") return;\n  watch(\"root_note\", function (v) { if (v[0] >= 0) { songRoot = v[0]; return true; } });\n  watch(\"scale_intervals\", function (v) { if (v.length) { songScale = v; return true; } });\n}\nfunction watch(name, got) {\n  var api = new LiveAPI(function (a) { if (a[0] === name && got([].slice.call(a, 1)) && typeof songMoved === \"function\") songMoved(name); }, \"live_set\");\n  api.property = name; watching.push(api);\n}\n// Voices that are planned ahead and may overlap.\n// Everything goes to Max's scheduler at once with its delay, so timing does not depend on this script being quick. Every planned\n// start is remembered: before each start on a pitch that may still sound goes an end, and an end is left out if a newer start\n// has taken over by then. So starts and ends of one pitch always alternate, whatever overlaps.\nvar plan = {};\nfunction begin(pitch, velocity, delay) {\n  var from = now(), t = from + delay, list = plan[pitch] || [], keep = [], next = null, prior = 0, x = { pitch: pitch, at: t, end: null, least: 1, cut: false }, i, o;\n  for (i = 0; i < list.length; i++) {\n    o = list[i]; if (o.end !== null && o.end < from) continue;\n    keep.push(o);\n    if (o.at > t) { if (!next || o.at < next.at) next = o; } else { prior = Math.max(prior, o.at - from + 0.01); if (o.end === null || o.end >= t - 1) x.cut = true; }\n  }\n  if (x.cut) send(pitch, 0, Math.min(delay, Math.max(0, delay - 1, prior)));\n  send(pitch, velocity, delay);\n  if (next && (!next.cut || next.at - t <= 1)) { next.cut = true; send(pitch, 0, Math.max(delay, next.at - from - 1)); }\n  keep.push(x); plan[pitch] = keep;\n  return x;\n}\nfunction finish(x, delay) {\n  if (x.end !== null) return;\n  var t = Math.max(now() + delay, x.at + x.least), list = plan[x.pitch], mine = list.indexOf(x), i;\n  x.end = t;\n  for (i = 0; i < list.length; i++) if (list[i].at <= t && (list[i].at > x.at || (list[i].at === x.at && i > mine))) return;\n  send(x.pitch, 0, t - now());\n}\n// Echoes of notes. Spacing with Bounce is a geometric series, as the times between impacts of a ball that keeps the same share of\n// its speed at every bounce (any mechanics textbook, coefficient of restitution).\n// Random numbers: a hash of note and echo, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).\nvar BEATS = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 2 / 3, 0.75, 1, 1.5, 2], SHARE = [0, 0.25, 0.5, 1], LONGEST = 20000, CLOSEST = 12, SAME = 6;\nvar held = {}, count = 0, burst = 0, last = 60, lastAt = 0, running = false, heard = null, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11], dog = new Task(stopped, this);\n\n// ---- the trail of one note: a list of [delay in ms, pitch, velocity, time to the next echo], without side effects\nfunction trail(pitch, velocity, number) {\n  var list = [], gap = P.time ? ms(BEATS[P.time]) : P.free, ratio = Math.pow(1 / 0.6, P.bounce / 100), at = 0, k, p, v = velocity, walk;\n  for (k = 1; k <= P.repeats; k++) {\n    at += gap; gap *= ratio; v *= P.feedback / 100;\n    if (at > LONGEST || gap / ratio < CLOSEST || v < 0.5) break;\n    walk = P.turn - Math.abs(mod(k, 2 * P.turn) - P.turn);\n    p = P.unit ? pitch + walk * P.step : climb(pitch, walk * P.step);\n    if (p < 0 || p > 127 || dice(0, number, k) >= P.chance / 100) continue;\n    list.push([at, p, limit(Math.round(P.accent && k % P.accent === 0 ? velocity : v), 1, 127), gap]);\n  }\n  return list;\n}\n// Moves by notes of Live's scale. A note outside the scale sets out from the scale note below it.\nfunction climb(pitch, steps) {\n  if (!steps) return pitch;\n  var set = songScale, n = set.length, from = mod(pitch - songRoot, 12), i = n - 1, base = pitch - from;\n  while (i > 0 && set[i] > from) i--;\n  if (set[i] > from) { i = n - 1; base -= 12; }\n  i += steps;\n  return base + set[mod(i, n)] + 12 * Math.floor(i / n);\n}\n\nfunction onNote(pitch, velocity) {\n  var old = held[pitch], i, list, x, mine = [];\n  // Echoes that last as played end after the same delay with which they began, so moving Time under a held key is safe. They end\n  // 1 ms early, so that a repeated note never leaves an end and a start on one instant for Max to order.\n  if (old) { for (i = 0; i < old.length; i++) finish(old[i][0], old[i][1] ? old[i][1] - 1 : 0); delete held[pitch]; }\n  if (!velocity) return;\n  if (now() - lastAt > 60) burst = 0;\n  burst++; list = trail(pitch, velocity, count++); last = pitch; lastAt = now();\n  if (P.dry) mine.push([begin(pitch, velocity, 0), 0]);\n  for (i = 0; i < list.length; i++) {\n    if (taken(list[i][1], lastAt + list[i][0])) continue;       // another echo of this pitch falls on the same moment\n    x = begin(list[i][1], list[i][2], list[i][0]);\n    if (P.length) finish(x, list[i][0] + list[i][3] * SHARE[P.length] - 1); else mine.push([x, list[i][0]]);\n  }\n  held[pitch] = mine;\n  picture(list);\n}\nfunction taken(pitch, at) { for (var l = plan[pitch] || [], i = 0; i < l.length; i++) if (Math.abs(l[i].at - at) < SAME) return true; return false; }\n\n// ---- clock: tells when Live starts, and the tempo if Live's own report is missing\nfunction tick(beats) {\n  var t = now(), b;\n  if (!known && heard && typeof max.time === \"number\") { b = (beats - heard[0]) * 60000 / (t - heard[1]); if (b >= 20 && b <= 999) bpm = b; }\n  if (!running) count = t - lastAt > 60 ? 0 : burst;            // notes that came with Play itself have been counted already\n  running = true; heard = [beats, t];\n  dog.cancel(); dog.schedule(Math.max(400, 3 * ms(0.5)));\n}\nfunction stopped() { running = false; heard = null; count = 0; }\nfunction songMoved() { changed(); }\nfunction forget() { held = {}; plan = {}; burst = 0; dog.cancel(); stopped(); }\n\n// ---- the display: the trail of the last note\nfunction picture(list) { var flat = [last], i; for (i = 0; i < list.length; i++) flat.push(list[i][0], list[i][1] - last, list[i][2] / 127); show(\"trail\", flat); }\nfunction changed() { picture(trail(last, 100, count)); }\n\nvar localStep = 0.5;\n// Live starts and stops both clocks. Local mode only takes the first transport\n// position, then uses absolute deadlines so scheduler jitter does not accumulate.\nvar localPulseTask = new Task(localPulse, this), localRunning = false, localDue = 0, localPos = 0;\nvar lastHostTick = 0, liveBpm = 120;\nhostTick.immediate = 1;\nfunction hostTempo(v) {\n  if (!(v > 0)) return;\n  liveBpm = v;\n  if (typeof bpm !== \"undefined\") bpm = v;\n  if (typeof beatMs !== \"undefined\" && P.follow_live) beatMs = 60000 / v;\n}\nfunction cancelLocal() { localRunning = false; localPulseTask.cancel(); }\nfunction hostPlaying(on) { if (!on) cancelLocal(); playing(on); }\nfunction hostTick(beats) {\n  if (!awake) return;\n  lastHostTick = now();\n  if (P.follow_live) {\n    if (localRunning) cancelLocal();\n    tick(beats);\n  } else if (!localRunning) {\n    localRunning = true; localPos = beats; localDue = now(); localPulse();\n  }\n}\nfunction localPulse() {\n  if (!awake || P.follow_live || !localRunning) { cancelLocal(); return; }\n  // A missed transport stop must not leave a local sequencer playing forever.\n  if (now() - lastHostTick > Math.max(250, 3 * localStep * 60000 / liveBpm)) {\n    cancelLocal();\n    if (typeof stopped === \"function\") stopped();\n    return;\n  }\n  tick(localPos);\n  localPos += localStep;\n  localDue += localStep * 60000 / P.manual_bpm;\n  localPulseTask.schedule(Math.max(1, localDue - now()));\n}\n",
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
					"id": "obj-10",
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
					"text": "prepend note"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "newobj",
					"numinlets": 3,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						585,
						89,
						22
					],
					"text": "pipe 0 0 0."
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						20,
						615,
						47,
						22
					],
					"text": "flush"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						645,
						68,
						22
					],
					"text": "pack 0 0"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						240,
						540,
						47,
						22
					],
					"text": "sel 0"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						240,
						565,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						140,
						560,
						47,
						22
					],
					"text": "clear"
				}
			},
			{
				"box": {
					"id": "obj-17",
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
					"id": "obj-18",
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
					"id": "obj-19",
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
					"id": "obj-20",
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
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1010,
						190,
						131,
						22
					],
					"text": "prepend hostTempo"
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
						1010,
						40,
						103,
						22
					],
					"text": "path live_set"
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						1010,
						70,
						75,
						22
					],
					"text": "live.path"
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						1010,
						100,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1010,
						130,
						110,
						22
					],
					"text": "property tempo"
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						1010,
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
					"id": "obj-27",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						480,
						400,
						229,
						22
					],
					"text": "metro 8n @quantize 8n @active 1"
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 9,
					"outlettype": [
						"int",
						"int",
						"float",
						"float",
						"float",
						"",
						"int",
						"float",
						""
					],
					"patching_rect": [
						480,
						440,
						160,
						22
					],
					"text": "transport"
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						560,
						475,
						54,
						22
					],
					"text": "/ 480."
				}
			},
			{
				"box": {
					"id": "obj-30",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						640,
						475,
						124,
						22
					],
					"text": "prepend hostTick"
				}
			},
			{
				"box": {
					"id": "obj-31",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						640,
						340,
						145,
						22
					],
					"text": "prepend hostPlaying"
				}
			},
			{
				"box": {
					"id": "obj-32",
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
					"id": "obj-33",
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
					"id": "obj-34",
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
					"id": "obj-35",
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
					"id": "obj-36",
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
					"id": "obj-37",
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
						620,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-38",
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
						180,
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
					"id": "obj-39",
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
						290,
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
					"id": "obj-40",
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
						400,
						6,
						154,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-41",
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
						560,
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
					"id": "obj-42",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Time",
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
						185,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Time",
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
						183,
						127,
						48,
						14
					],
					"varname": "label_time"
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Pitch",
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
						295,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Unit",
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
						293,
						127,
						98,
						14
					],
					"varname": "label_unit"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Touch",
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
						405,
						8,
						146,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-47",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Length",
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
						403,
						127,
						98,
						14
					],
					"varname": "label_length"
				}
			},
			{
				"box": {
					"id": "obj-48",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Timing",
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
						565,
						8,
						46,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-49",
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
					"varname": "time",
					"parameter_enable": 1,
					"annotation": "Time between echoes, in step with Live's tempo. Free uses Free Time. T is triplet, D is dotted. Choices: Free, 1/32, 1/16T, 1/16, 1/8T, 1/8, 1/4T, 1/8D, 1/4, 1/4D, 1/2. Default 1/8D.",
					"annotation_name": "Time",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						184,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Time",
							"parameter_enum": [
								"Free",
								"1/32",
								"1/16T",
								"1/16",
								"1/8T",
								"1/8",
								"1/4T",
								"1/8D",
								"1/4",
								"1/4D",
								"1/2"
							],
							"parameter_info": "Time between echoes, in step with Live's tempo. Free uses Free Time. T is triplet, D is dotted. Choices: Free, 1/32, 1/16T, 1/16, 1/8T, 1/8, 1/4T, 1/8D, 1/4, 1/4D, 1/2. Default 1/8D.",
							"parameter_initial": [
								7
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Time",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Time",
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
					"id": "obj-50",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						138,
						22
					],
					"text": "prepend param time"
				}
			},
			{
				"box": {
					"id": "obj-51",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						46,
						48
					],
					"varname": "free",
					"parameter_enable": 1,
					"annotation": "Time between echoes when Time is Free. Range 20 to 2000 ms, default 300 ms.",
					"annotation_name": "Free Time",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						184,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Free Time",
							"parameter_exponent": 2.0,
							"parameter_info": "Time between echoes when Time is Free. Range 20 to 2000 ms, default 300 ms.",
							"parameter_initial": [
								300
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Free Time ms",
							"parameter_mmax": 2000.0,
							"parameter_mmin": 20.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Free Time",
							"parameter_type": 0,
							"parameter_unitstyle": 2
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
					"id": "obj-52",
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
					"text": "prepend param free"
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						200,
						46,
						48
					],
					"varname": "repeats",
					"parameter_enable": 1,
					"annotation": "Number of echoes after each note. Range 0 to 16, default 5.",
					"annotation_name": "Repeats",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						184,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Repeats",
							"parameter_info": "Number of echoes after each note. Range 0 to 16, default 5.",
							"parameter_initial": [
								5
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Repeats",
							"parameter_mmax": 16.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Repeats",
							"parameter_type": 1,
							"parameter_unitstyle": 0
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
					"id": "obj-54",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						159,
						22
					],
					"text": "prepend param repeats"
				}
			},
			{
				"box": {
					"id": "obj-55",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						200,
						46,
						48
					],
					"varname": "bounce",
					"parameter_enable": 1,
					"annotation": "Below 0 the echoes come closer together like a falling ball, above 0 they spread out, 0 keeps them even. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Bounce",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						234,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Bounce",
							"parameter_info": "Below 0 the echoes come closer together like a falling ball, above 0 they spread out, 0 keeps them even. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Bounce %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Bounce",
							"parameter_type": 0,
							"parameter_unitstyle": 5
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
					"id": "obj-56",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						152,
						22
					],
					"text": "prepend param bounce"
				}
			},
			{
				"box": {
					"id": "obj-57",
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
					"varname": "step",
					"parameter_enable": 1,
					"annotation": "How far each echo moves from the one before, up or down. 0 repeats the note. Range -12 to 12, default 2.",
					"annotation_name": "Pitch Step",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						294,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pitch Step",
							"parameter_info": "How far each echo moves from the one before, up or down. 0 repeats the note. Range -12 to 12, default 2.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pitch Step",
							"parameter_mmax": 12.0,
							"parameter_mmin": -12.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Step",
							"parameter_type": 1,
							"parameter_unitstyle": 0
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
					"id": "obj-58",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						138,
						22
					],
					"text": "prepend param step"
				}
			},
			{
				"box": {
					"id": "obj-59",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						200,
						96,
						16
					],
					"varname": "unit",
					"parameter_enable": 1,
					"annotation": "Scale counts Pitch Step in notes of the scale chosen in Live. Semitones ignores the scale. Choices: Scale, Semitones. Default Scale.",
					"annotation_name": "Step Unit",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						294,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Step Unit",
							"parameter_enum": [
								"Scale",
								"Semitones"
							],
							"parameter_info": "Scale counts Pitch Step in notes of the scale chosen in Live. Semitones ignores the scale. Choices: Scale, Semitones. Default Scale.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Step Unit",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Unit",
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
					"id": "obj-60",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						138,
						22
					],
					"text": "prepend param unit"
				}
			},
			{
				"box": {
					"id": "obj-61",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						200,
						46,
						48
					],
					"varname": "turn",
					"parameter_enable": 1,
					"annotation": "After this many echoes the pitch turns round and walks back, then sets out again. Range 1 to 16 echoes, default 3 echoes.",
					"annotation_name": "Turn After",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						344,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Turn After",
							"parameter_info": "After this many echoes the pitch turns round and walks back, then sets out again. Range 1 to 16 echoes, default 3 echoes.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Turn After echoes",
							"parameter_mmax": 16.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Turn",
							"parameter_type": 1,
							"parameter_units": "echoes",
							"parameter_unitstyle": 9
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
					"id": "obj-62",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						138,
						22
					],
					"text": "prepend param turn"
				}
			},
			{
				"box": {
					"id": "obj-63",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						46,
						48
					],
					"varname": "feedback",
					"parameter_enable": 1,
					"annotation": "Velocity of each echo compared with the one before. 100 keeps them equal, more lets them grow. Range 10 to 120 %, default 80 %.",
					"annotation_name": "Feedback",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						404,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Feedback",
							"parameter_info": "Velocity of each echo compared with the one before. 100 keeps them equal, more lets them grow. Range 10 to 120 %, default 80 %.",
							"parameter_initial": [
								80
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Feedback %",
							"parameter_mmax": 120.0,
							"parameter_mmin": 10.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Feedback",
							"parameter_type": 0,
							"parameter_unitstyle": 5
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
					"id": "obj-64",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						166,
						22
					],
					"text": "prepend param feedback"
				}
			},
			{
				"box": {
					"id": "obj-65",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						200,
						46,
						48
					],
					"varname": "accent",
					"parameter_enable": 1,
					"annotation": "Every echo of this number is as loud as the note you played. 0 turns accents off. Range 0 to 8, default 0.",
					"annotation_name": "Accent Every",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						454,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Accent Every",
							"parameter_info": "Every echo of this number is as loud as the note you played. 0 turns accents off. Range 0 to 8, default 0.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Accent Every",
							"parameter_mmax": 8.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Accent",
							"parameter_type": 1,
							"parameter_unitstyle": 0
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
					"id": "obj-66",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						265,
						152,
						22
					],
					"text": "prepend param accent"
				}
			},
			{
				"box": {
					"id": "obj-67",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						290,
						46,
						48
					],
					"varname": "chance",
					"parameter_enable": 1,
					"annotation": "How often an echo plays. The same Seed leaves out the same echoes each time Live starts to play. Range 0 to 100 %, default 100 %.",
					"annotation_name": "Chance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						504,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chance",
							"parameter_info": "How often an echo plays. The same Seed leaves out the same echoes each time Live starts to play. Range 0 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chance %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Chance",
							"parameter_type": 0,
							"parameter_unitstyle": 5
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
					"id": "obj-68",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						152,
						22
					],
					"text": "prepend param chance"
				}
			},
			{
				"box": {
					"id": "obj-69",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						290,
						46,
						48
					],
					"varname": "seed",
					"parameter_enable": 1,
					"annotation": "Picks which echoes Chance leaves out. Range 0 to 127, default 1.",
					"annotation_name": "Seed",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						404,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Seed",
							"parameter_info": "Picks which echoes Chance leaves out. Range 0 to 127, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Seed",
							"parameter_mmax": 127.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Seed",
							"parameter_type": 1,
							"parameter_unitstyle": 0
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
					"id": "obj-70",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						355,
						138,
						22
					],
					"text": "prepend param seed"
				}
			},
			{
				"box": {
					"id": "obj-71",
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
						290,
						96,
						16
					],
					"varname": "length",
					"parameter_enable": 1,
					"annotation": "As Played holds each echo as long as you held the note. The others are shares of the time to the next echo. Choices: As Played, Quarter, Half, Full. Default As Played.",
					"annotation_name": "Echo Length",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						404,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Echo Length",
							"parameter_enum": [
								"As Played",
								"Quarter",
								"Half",
								"Full"
							],
							"parameter_info": "As Played holds each echo as long as you held the note. The others are shares of the time to the next echo. Choices: As Played, Quarter, Half, Full. Default As Played.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Echo Length",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Length",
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
					"id": "obj-72",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						152,
						22
					],
					"text": "prepend param length"
				}
			},
			{
				"box": {
					"id": "obj-73",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						410,
						290,
						46,
						16
					],
					"text": "Dry",
					"varname": "dry",
					"parameter_enable": 1,
					"annotation": "On: the note you play is heard too. Off: only its echoes. Choices: Off, On. Default On.",
					"annotation_name": "Dry",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						504,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Dry",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "On: the note you play is heard too. Off: only its echoes. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Dry",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Dry",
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
					"texton": "Dry",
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
					"id": "obj-74",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						131,
						22
					],
					"text": "prepend param dry"
				}
			},
			{
				"box": {
					"id": "obj-75",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						540,
						290,
						46,
						16
					],
					"text": "Live",
					"varname": "follow_live",
					"parameter_enable": 1,
					"annotation": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
					"annotation_name": "Follow Live",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						564,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Follow Live",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Follow Live",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Live",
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
					"texton": "Live",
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
					"id": "obj-76",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						355,
						187,
						22
					],
					"text": "prepend param follow_live"
				}
			},
			{
				"box": {
					"id": "obj-77",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						290,
						46,
						48
					],
					"varname": "manual_bpm",
					"parameter_enable": 1,
					"annotation": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
					"annotation_name": "Local Tempo",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						564,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Local Tempo",
							"parameter_info": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
							"parameter_initial": [
								120
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Local Tempo BPM",
							"parameter_mmax": 999.0,
							"parameter_mmin": 20.0,
							"parameter_modmode": 3,
							"parameter_shortname": "BPM",
							"parameter_type": 0,
							"parameter_units": "BPM",
							"parameter_unitstyle": 9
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
					"id": "obj-78",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						355,
						180,
						22
					],
					"text": "prepend param manual_bpm"
				}
			},
			{
				"box": {
					"id": "obj-79",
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
					"id": "obj-80",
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
					"id": "obj-81",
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
					"id": "obj-82",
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
					"id": "obj-83",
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
					"id": "obj-84",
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
					"id": "obj-85",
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
					"id": "obj-86",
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
					"id": "obj-87",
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
					"id": "obj-88",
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
					"id": "obj-89",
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
					"id": "obj-90",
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
					"id": "obj-91",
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
					"id": "obj-92",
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
					"id": "obj-93",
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
					"id": "obj-94",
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
						"obj-6",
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
						"obj-7",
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
						"obj-5",
						1
					],
					"destination": [
						"obj-7",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						2
					],
					"destination": [
						"obj-7",
						2
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						3
					],
					"destination": [
						"obj-7",
						3
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						4
					],
					"destination": [
						"obj-7",
						4
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						5
					],
					"destination": [
						"obj-7",
						5
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						6
					],
					"destination": [
						"obj-7",
						6
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						0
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
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-11",
						1
					],
					"destination": [
						"obj-12",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-12",
						1
					],
					"destination": [
						"obj-13",
						1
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
						"obj-17",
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
						"obj-18",
						0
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
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-17",
						1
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
						"obj-17",
						0
					],
					"destination": [
						"obj-14",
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
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-15",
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
						"obj-15",
						1
					],
					"destination": [
						"obj-16",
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
						"obj-11",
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
						"obj-9",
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
						"obj-4",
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
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-24",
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
						"obj-25",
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
						"obj-26",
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
						"obj-24",
						1
					],
					"destination": [
						"obj-26",
						1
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
						"obj-9",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-27",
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
						"obj-28",
						7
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
						"obj-29",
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
						"obj-30",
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
						"obj-2",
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
						"obj-32",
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
						"obj-35",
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
						"obj-31",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						1
					],
					"destination": [
						"obj-36",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-31",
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
						"obj-49",
						0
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
						"obj-9",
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
						"obj-4",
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
						"obj-9",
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
						"obj-4",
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
						"obj-9",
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
						"obj-4",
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
						"obj-9",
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
						"obj-4",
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
						"obj-9",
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
						"obj-4",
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
						"obj-9",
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
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-61",
						0
					],
					"destination": [
						"obj-62",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-62",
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
						"obj-62",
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
						"obj-63",
						0
					],
					"destination": [
						"obj-64",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-64",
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
						"obj-64",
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
						"obj-65",
						0
					],
					"destination": [
						"obj-66",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-66",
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
						"obj-66",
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
						"obj-67",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-68",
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
						"obj-68",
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
						"obj-69",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-70",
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
						"obj-70",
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
						"obj-71",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-72",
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
						"obj-72",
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
						"obj-73",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-74",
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
						"obj-74",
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
						"obj-75",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-76",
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
						"obj-76",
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
						"obj-77",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-78",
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
						"obj-78",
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
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-80",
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
						"obj-79",
						1
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-81",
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
						"obj-81",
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
						"obj-81",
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
						"obj-81",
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
						"obj-79",
						3
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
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
						"obj-79",
						4
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-83",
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
						"obj-82",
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
						"obj-83",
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
						"obj-82",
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
						"obj-83",
						0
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
						"obj-82",
						0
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
						"obj-82",
						0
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
						"obj-79",
						2
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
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
						"obj-79",
						3
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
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
						"obj-79",
						1
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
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
						"obj-79",
						5
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-87",
						0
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
						"obj-79",
						3
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						0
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
						"obj-82",
						0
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
						"obj-84",
						0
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
						"obj-85",
						0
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
						"obj-79",
						3
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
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
						"obj-79",
						2
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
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
						"obj-79",
						3
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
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
						"obj-82",
						0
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
						"obj-84",
						0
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
						"obj-85",
						0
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
						"obj-89",
						0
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
						"obj-90",
						0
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
						"obj-91",
						0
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
						"obj-82",
						0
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
						"obj-84",
						0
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
						"obj-85",
						0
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
						"obj-89",
						0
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
						"obj-90",
						0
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
						"obj-91",
						0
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
						"obj-82",
						0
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
						"obj-84",
						0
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
						"obj-85",
						0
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
						"obj-89",
						0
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
						"obj-90",
						0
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
						"obj-91",
						0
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
						"obj-82",
						0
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
						"obj-84",
						0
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
						"obj-85",
						0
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
						"obj-86",
						0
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
						"obj-87",
						0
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
						"obj-88",
						0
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
						"obj-82",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-87",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						3
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						5
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-93",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						3
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-94",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-93",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-94",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-49": [
				"Time",
				"Time",
				0
			],
			"obj-51": [
				"Free Time ms",
				"Free Time",
				0
			],
			"obj-53": [
				"Repeats",
				"Repeats",
				0
			],
			"obj-55": [
				"Bounce %",
				"Bounce",
				0
			],
			"obj-57": [
				"Pitch Step",
				"Step",
				0
			],
			"obj-59": [
				"Step Unit",
				"Unit",
				0
			],
			"obj-61": [
				"Turn After echoes",
				"Turn",
				0
			],
			"obj-63": [
				"Feedback %",
				"Feedback",
				0
			],
			"obj-65": [
				"Accent Every",
				"Accent",
				0
			],
			"obj-67": [
				"Chance %",
				"Chance",
				0
			],
			"obj-69": [
				"Seed",
				"Seed",
				0
			],
			"obj-71": [
				"Echo Length",
				"Length",
				0
			],
			"obj-73": [
				"Dry",
				"Dry",
				0
			],
			"obj-75": [
				"Follow Live",
				"Live",
				0
			],
			"obj-77": [
				"Local Tempo BPM",
				"BPM",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Time",
						"Repeats",
						"Pitch Step",
						"Turn After echoes",
						"Feedback %",
						"Bounce %",
						"Chance %",
						"Echo Length"
					],
					"buttons": [
						"-",
						"Dry",
						"Follow Live",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"1": {
					"index": 1,
					"name": "More",
					"parameters": [
						"Free Time ms",
						"Step Unit",
						"Accent Every",
						"Seed",
						"Dry",
						"-",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"2": {
					"index": 2,
					"name": "Timing",
					"parameters": [
						"Follow Live",
						"Local Tempo BPM",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"-",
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
		"is_mpe": 0,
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
