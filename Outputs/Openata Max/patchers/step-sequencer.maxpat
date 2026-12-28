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
			952,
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
		"devicewidth": 952,
		"integercoordinates": 1,
		"description": "A step sequencer you play in: 64 steps on eight drum lanes or one melody in key, and every step remembers how you pressed the pad. Write by playing, by turning Step, or on Push's own pads.",
		"digest": "A step sequencer you play in: 64 steps on eight drum lanes or one melody in key, and every step remembers how you pressed the pad. Write by playing, by turning Step, or on Push's own pads.",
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
					"text": "Openata Step Sequencer, Common Tone. A step sequencer you play in: 64 steps on eight drum lanes or one melody in key, and every step remembers how you pressed the pad. Write by playing, by turning Step, or on Push's own pads. MIT OR Apache-2.0."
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
					"filename": "ct-gridwork-display-ba6525d3.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-gridwork-display-ba6525d3.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						280,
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
					"code": "// Openata Step Sequencer, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"write\": 0, \"grid\": 0, \"kind\": 0, \"lane\": 1, \"step\": 1, \"vel\": 112, \"chance\": 100, \"ratchet\": 1, \"length\": 1, \"note\": 36, \"steps\": 16, \"rate\": 3, \"swing\": 50, \"press\": 100, \"send\": 0, \"inkey\": 1, \"seed\": 1, \"view\": 0, \"page\": 1, \"clear\": 0, \"follow_live\": 1, \"manual_bpm\": 120};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\n// Prelude of a MIDI effect that needs every message, not only notes (raw=True in device.py).\n// The device defines onMidi(status, a, b); status includes the channel, and b is 0 for messages of two bytes. As in\n// midi_prelude.js it may define tick(beats) and stopped(). It must define forget(): put pressure and controllers back to rest\n// with put(), then clear every memory of keys and notes. put() then sends at once, and all notes are ended after it.\ninlets = 1; outlets = 5;\nvar ready = false, running_ = 0, first_ = -1, awake = true, direct = false, since = null, rolling = false, notes_ = {};\nmidi.immediate = 1;               // as in midi_prelude.js\nif (typeof tick === \"function\") tick.immediate = 1;\nfunction midi(byte_) {\n  var status, a;\n  if (byte_ >= 248) return;                                                         // clock and the like do not belong to a track\n  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }     // system messages are skipped up to the next status\n  if (!running_) return;\n  status = running_ & 240;\n  if (status === 192 || status === 208) heard_(running_, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard_(running_, a, byte_); }\n}\nfunction heard_(status, a, b) {\n  var kind = status & 240, key = (status & 15) * 128 + a;\n  if (!awake) return;\n  // A key that went down while the device was off reached the instrument without us, so its release must get there too.\n  if (since && kind === 144 && b > 0) since[key] = 1;\n  else if (since && (kind === 128 || kind === 144) && !since[key]) { put(status, a, b); return; }\n  onMidi(status, a, b);\n}\n// Sends one message, now or after delayMs. A pipe holds it, and pipes send their right outlet first, so the status goes last here.\nfunction put(status, a, b, delayMs) {\n  var kind = status & 240, two = kind === 192 || kind === 208, key = (status & 15) * 128 + a, on = kind === 144 && b > 0, n, t;\n  if (direct) { outlet(4, status); outlet(4, a); if (!two) outlet(4, b); return; }\n  if (!awake) return;\n  if (on || kind === 128 || kind === 144) {                                          // when the last start and the last end of each note leave the pipe\n    t = now() + (delayMs || 0); n = notes_[key] || (notes_[key] = { on: -1e12, off: -1e12 });\n    if (on) n.on = Math.max(n.on, t); else n.off = Math.max(n.off, t);\n  }\n  if (two) outlet(1, [a, status, delayMs || 0]); else outlet(0, [b, a, status, delayMs || 0]);\n}\nfunction now() { var t = max.time; return typeof t === \"number\" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\nfunction mod(a, b) { return ((a % b) + b) % b; }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. What waits in the pipes is thrown away, so an end\n// that has not certainly left by now is sent again: one end too many is harmless.\nfunction power(on) {\n  if (!on) cancelLocal();\n  var k, n, t = now() - 50;\n  on = !!on;\n  if (on === awake) return;\n  if (!on) {\n    outlet(0, \"clear\"); outlet(1, \"clear\"); direct = true; forget();\n    for (k in notes_) { n = notes_[k]; if (n.on >= n.off || n.off > t) put(128 | Math.floor(k / 128), k % 128, 64); }\n    direct = false; notes_ = {}; awake = false;\n  } else { forget(); awake = true; since = {}; }\n}\n// Live's transport. The clock's own watchdog would notice too, but later.\nfunction playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === \"function\") stopped(); }\nfunction show(name, list) { outlet(2, [\"show\", name].concat(list)); }\n// Turns a control listed in writes=[...]. \"set\" keeps the control from answering, so P is changed here.\nfunction turn(id, value) { P[id] = value; outlet(3, [id, value]); }\n// live.thisdevice: the controls have sent their stored values, and the Live API may be used from now on.\nfunction bang() { ready = true; if (typeof start === \"function\") start(); }\n// A step is {v velocity, c chance, r ratchet, l length in quarter steps, p pitch, k pressure}. k is null or eight values from 0 to 127,\n// spread evenly over the time the pad was down. Lanes 0 to 7 are the drums, lane 8 is the melody.\n//\n// No stuck notes: `voices` lists what sounds, every voice is ended by the same clock that started it, and a watchdog ends all when Live stops.\nvar RATE = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125], CLOCK = 1 / 16, FINE = 1 / 32, MELODY = 8, POINTS = 8;\nvar lanes, notes, touched = false, form = 0, stash = null, last = {};\nvar saver = new Task(save, this), knobber = new Task(knobs, this);\n\nfunction ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }\nfunction lane() { return P.kind ? MELODY : P.lane - 1; }\nfunction fresh(v, p) { return { v: v, c: 100, r: 1, l: 4, p: p, k: null, skip: null, until: 0 }; }\nfunction used(i) { for (var s = 0; s < 64; s++) if (lanes[i][s]) return true; return false; }\n\nfunction blank() { lanes = []; notes = []; for (var i = 0; i < 9; i++) { lanes.push([]); if (i < 8) notes.push(36 + i); } }\nfunction starter() {\n  var i, hat = [84, 0, 58, 0, 92, 0, 62, 0, 84, 0, 58, 0, 92, 0, 70, 0], line = [[0, 48, 6], [3, 60, 4], [6, 67, 4], [8, 55, 8], [11, 70, 4], [14, 72, 6]];\n  blank();\n  lanes[0][0] = fresh(112, 36); lanes[0][6] = fresh(88, 36); lanes[0][10] = fresh(104, 36);\n  lanes[2][4] = fresh(110, 38); lanes[2][12] = fresh(114, 38); lanes[2][15] = fresh(48, 38); lanes[2][15].c = 50;\n  for (i = 0; i < 16; i++) if (hat[i]) lanes[6][i] = fresh(hat[i], 42);\n  lanes[6][14].r = 3; lanes[6][14].c = 60;\n  for (i = 0; i < line.length; i++) { lanes[8][line[i][0]] = fresh(96, line[i][1]); lanes[8][line[i][0]].l = line[i][2]; }\n  lanes[8][8].k = [0, 16, 40, 64, 88, 110, 90, 30];\n}\n\n// ---- the Set. Live stores what getvalueof returns and gives it back through setvalueof. One text per lane, so that no text grows long.\nvar ABC = \"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_\";\nfunction two(v) { return ABC.charAt(v >> 6) + ABC.charAt(v & 63); }\nfunction pack(list) {\n  var s = \"\", i, j, x;\n  for (i = 0; i < 64; i++) {\n    x = list[i];\n    if (!x) { s += \".\"; continue; }\n    s += (x.k ? \"+\" : \"=\") + two(x.v) + two(x.c) + ABC.charAt(x.r - 1) + ABC.charAt(x.l - 1) + two(x.p);\n    for (j = 0; x.k && j < POINTS; j++) s += two(x.k[j]);\n  }\n  return \"L\" + s.replace(/\\.+$/, \"\");\n}\nfunction unpack(text) {                                                              // null if it is damaged\n  var list = [], at = 1, slot = 0, m, j, bad = text.charAt(0) !== \"L\";\n  function num(n, lo, hi) { for (var v = 0, d; n--;) { d = ABC.indexOf(text.charAt(at++) || \"?\"); if (d < 0) bad = true; v = v * 64 + d; } if (v < lo || v > hi) bad = true; return v; }\n  while (at < text.length && !bad) {\n    m = text.charAt(at++);\n    if (slot > 63 || (m !== \".\" && m !== \"=\" && m !== \"+\")) return null;\n    if (m !== \".\") {\n      var x = fresh(num(2, 1, 127), 0); x.c = num(2, 0, 100); x.r = num(1, 0, 7) + 1; x.l = num(1, 0, 63) + 1; x.p = num(2, 0, 127);\n      if (m === \"+\") { x.k = []; for (j = 0; j < POINTS; j++) x.k.push(num(2, 0, 127)); }\n      list[slot] = x;\n    }\n    slot++;\n  }\n  return bad ? null : list;\n}\nfunction getvalueof() {\n  if (!touched) return [\"gridwork1\", \"S\"];\n  var out = [\"gridwork1\", \"N\" + ABC.charAt(form)], i;\n  for (i = 0; i < 8; i++) out[1] += two(notes[i]);\n  for (i = 0; i < 9; i++) out.push(pack(lanes[i]));\n  return out;\n}\nfunction setvalueof() {\n  var a = arrayfromargs(arguments), i, list = [], tune = [];\n  if (a.length === 1 && typeof a[0] === \"object\") a = a[0];\n  if (a[0] !== \"gridwork1\" || typeof a[1] !== \"string\") return;\n  if (a[1] === \"S\") { touched = false; starter(); return after(); }\n  for (i = 0; i < 8; i++) tune.push(ABC.indexOf(a[1].charAt(2 + 2 * i)) * 64 + ABC.indexOf(a[1].charAt(3 + 2 * i)));\n  for (i = 0; i < 9; i++) { list.push(typeof a[2 + i] === \"string\" ? unpack(a[2 + i]) : null); if (!list[i] || !(tune[i] >= 0 && tune[i] < 128 || i === 8)) { post(\"Gridwork: the stored pattern is damaged and was not used\\n\"); return; } }\n  lanes = list; notes = tune; form = Math.max(0, ABC.indexOf(a[1].charAt(1))); touched = true; stash = null;\n  after();\n}\nfunction after() { recs = []; pressing = []; picture(); knobber.schedule(200); }\nfunction save() { notifyclients(); }\nfunction dirty() { touched = true; saver.cancel(); saver.schedule(200); picture(); }\n\n// ---- editing. The dials show the chosen step, so choosing one turns them, but only after Step has rested.\nfunction targets() {\n  var list = [], i;\n  for (i = 0; i < pressing.length; i++) { pressing[i].edited = true; list.push([pressing[i].lane, pressing[i].slot]); }\n  if (list.length) return list;\n  if (P.step) return [[lane(), P.step - 1]];\n  for (i = 0; i < 64; i++) if (lanes[lane()][i]) list.push([lane(), i]);\n  return list;\n}\nfunction edit(id, value) {\n  var list = targets(), all = !pressing.length && !P.step, i, at, x, hit = false;\n  if (id === \"note\" && !P.kind) { if (notes[P.lane - 1] !== value) { notes[P.lane - 1] = value; dirty(); } return; }\n  if (id === \"note\" && all) return;                                                  // one note for the whole melody helps nobody\n  for (i = 0; i < list.length; i++) {\n    at = lanes[list[i][0]]; x = at[list[i][1]];\n    if (id === \"vel\") {\n      if (!x && value) { x = at[list[i][1]] = fresh(0, P.note); x.c = P.chance; x.r = P.ratchet; x.l = limit(Math.round(P.length * 4), 1, 64); }\n      if (x && !value && !all) { delete at[list[i][1]]; hit = true; continue; }\n      if (x && x.v !== Math.max(1, value)) { x.v = Math.max(1, value); hit = true; }\n    } else if (x) {\n      var key = { chance: \"c\", ratchet: \"r\", length: \"l\", note: \"p\" }[id], v = id === \"length\" ? limit(Math.round(value * 4), 1, 64) : value;\n      if (x[key] !== v) { x[key] = v; hit = true; }\n    }\n  }\n  if (hit) dirty();\n}\nfunction knobs() {\n  if (!ready) return;\n  var x = P.step ? lanes[lane()][P.step - 1] : null;\n  if (!P.kind) set(\"note\", notes[P.lane - 1]); else if (x) set(\"note\", x.p);\n  if (!P.step) return picture();\n  set(\"vel\", x ? x.v : 0);\n  if (x) { set(\"chance\", x.c); set(\"ratchet\", x.r); if (Math.round(P.length * 4) !== x.l) set(\"length\", x.l / 4); }\n  picture();\n}\nfunction set(id, value) { if (P[id] !== value) { last[id] = value; turn(id, value); } }\nfunction choose(slot) { set(\"step\", slot + 1); knobber.cancel(); knobber.schedule(200); }\n\nfunction changed(id, value) {\n  if (last[id] === value) return;\n  last[id] = value;\n  if (id === \"grid\") wanting.schedule(0);\n  if (!ready) return picture();\n  if (id === \"vel\" || id === \"chance\" || id === \"ratchet\" || id === \"length\" || id === \"note\") edit(id, value);\n  if (id === \"lane\" || id === \"step\" || id === \"kind\") { knobber.cancel(); knobber.schedule(200); }\n  if (id === \"kind\" || id === \"rate\") silence();\n  if (id === \"clear\") {\n    if (value) { stash = { lane: lane(), list: lanes[lane()] }; lanes[lane()] = []; dirty(); }\n    else if (stash && !used(stash.lane)) { lanes[stash.lane] = stash.list; stash = null; dirty(); }\n    knobber.schedule(200);\n  }\n  picture();\n}\n\n// ---- writing by playing\nvar recs = [], channelPress = [], down = {}, entered = 0;\nfunction onMidi(status, a, b) {\n  var kind = status & 240, c = status & 15, i;\n  put(status, a, b);                                                                 // what you play is always heard as it is\n  if (kind === 144 && b > 0) { down[c * 128 + a] = 1; if (P.write && ready) begin(c, a, b); }\n  else if (kind === 144 || kind === 128) { delete down[c * 128 + a]; for (i = recs.length - 1; i >= 0; i--) if (recs[i].c === c && recs[i].pitch === a) finish(recs.splice(i, 1)[0]); }\n  else if (kind === 160) { form = 1; for (i = 0; i < recs.length; i++) if (recs[i].c === c && recs[i].pitch === a) sample(recs[i], b); }\n  else if (kind === 208) { form = c ? 3 : 2; channelPress[c] = a; for (i = 0; i < recs.length; i++) if (!c || recs[i].c === c) sample(recs[i], a); }\n}\nfunction sample(r, v) { r.list.push([now(), v]); }\nfunction laneFor(pitch) {\n  var i = notes.indexOf(pitch);\n  if (P.kind) return MELODY;\n  if (i < 0) for (i = 7; i >= 0 && used(i); i--) {}\n  if (i >= 0) notes[i] = pitch;\n  return i;\n}\nfunction begin(c, pitch, velocity) {\n  if (!touched) { blank(); touched = true; }\n  var i = laneFor(pitch), x = fresh(velocity, pitch), size = RATE[P.rate], beat = beatNow(), n, best, slot, m;\n  if (i < 0) return show(\"full\", [pitch]);                                           // eight other notes have the lanes\n  if (running) {\n    m = Math.floor(beat / size); best = Math.max(0, m - 1);\n    for (n = best + 1; n <= m + 2; n++) if (Math.abs(place(n) - beat) < Math.abs(place(best) - beat)) best = n;\n    slot = mod(best, P.steps); x.skip = best; x.until = now() + 2 * ms(size);         // you have just played it yourself\n  } else slot = mod(Math.max(1, P.step) - 1, P.steps);\n  lanes[i][slot] = x;\n  if (!running) entered++;\n  recs.push({ c: c, pitch: pitch, x: x, at: now(), beat: beat, live: running, list: [[now(), channelPress[c] || 0]] });\n  dirty();\n}\nfunction finish(r) {\n  var span = Math.max(1, now() - r.at), top = 0, i, j, t;\n  if (r.live) r.x.l = limit(Math.round(4 * span / ms(RATE[P.rate])), 1, Math.min(64, 4 * P.steps));\n  for (i = 0; i < r.list.length; i++) top = Math.max(top, r.list[i][1]);\n  if (top > 3) {                                                                     // less is a finger that only touched the pad\n    r.x.k = [];\n    for (i = 0; i < POINTS; i++) {\n      t = r.at + span * (i + 0.5) / POINTS;\n      for (j = 0; j + 1 < r.list.length && r.list[j + 1][0] <= t; j++) {}\n      r.x.k.push(r.list[j][1]);\n    }\n  }\n  if (!r.live && --entered <= 0) { entered = 0; if (!recs.length) choose(mod(Math.max(1, P.step), P.steps)); }\n  dirty();\n}\nfunction curve(k, t) { t = limit(t * POINTS - 0.5, 0, POINTS - 1); var i = Math.min(POINTS - 2, Math.floor(t)); return k[i] + (k[i + 1] - k[i]) * (t - i); }\n\n// ---- playing. Each tick hands the next 1/16 beat to Max's scheduler with exact delays.\nvar voices = [], sent = {}, sentAt = {}, ends = {}, channelTurn = 0, shown = -1;\nvar bpm = 120, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11], running = false, until = null, here = 0, hereAt = 0, slotNow = -1;\nvar dog = new Task(stopped, this);\nfunction beatNow() { return here + limit((now() - hereAt) / ms(1), 0, 0.25); }\nfunction place(n) { return (n + (mod(n, 2) ? (P.swing - 50) / 50 : 0)) * RATE[P.rate]; }\n// 0 to 1, the same every time for the same seed, lane, step and round (Park and Miller 1988; Marsaglia 2003).\nfunction dice(i, slot, round) {\n  var x = 1 + P.seed, more = [i, slot, round & 0xffffff, 0], j;\n  for (j = 0; j < 4; j++) { x = (x * 48271 + more[j] * 16807 + 11) % 2147483647; x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0; }\n  return x / 4294967296;\n}\nfunction snap(p) { for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (songScale.indexOf(mod(p + s * d - songRoot, 12)) >= 0 && p + s * d >= 0 && p + s * d < 128) return p + s * d; return p; }\nfunction pitchOf(i, x) { return i < MELODY ? notes[i] : P.inkey ? snap(x.p) : x.p; }\n\nfunction tick(beats) { running = true; dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK))); here = beats; hereAt = now(); advance(beats); }\nfunction advance(beat) {\n  var from = until === null || beat < until - CLOCK / 2 || beat > until + 0.5 ? beat - 0.001 : until, size = RATE[P.rate], n, i, j, a, span, slot, x, at, first = P.kind ? MELODY : 0, end = P.kind ? 9 : 8;\n  if (until !== null && from !== until) for (i = 0; i < voices.length; i++) { voices[i].at += beat - until; voices[i].stop += beat - until; }          // the song jumped\n  until = beat + CLOCK;\n  for (n = Math.max(0, Math.floor(from / size) - 2); (a = place(n)) < until - 1e-6; n++) {\n    span = place(n + 1) - a; slot = mod(n, P.steps);\n    if (a + span < from) continue;\n    if (a >= from - 1e-6 && slot !== slotNow) { slotNow = slot; show(\"at\", [slot]); }\n    for (i = first; i < end; i++) {\n      x = lanes[i][slot];\n      if (!x || (x.skip === n && now() < x.until) || (x.c < 100 && dice(i, slot, Math.floor(n / P.steps)) * 100 >= x.c)) continue;\n      for (j = 0; j < x.r; j++) {\n        at = a + span * j / x.r;\n        if (at >= from - 1e-6 && at < until - 1e-6) strike(x, pitchOf(i, x), at, x.r > 1 ? span / x.r * Math.min(1, x.l / 4) : size * x.l / 4, j / x.r, (j + 1) / x.r);\n      }\n    }\n  }\n  flow(from, until);\n  for (i = voices.length - 1; i >= 0; i--) if (voices[i].stop < until - 1e-6) quiet(voices[i], delayOf(voices[i].stop));\n  settle();\n}\nfunction delayOf(beat) { return ms(Math.max(0, beat - here)); }\nfunction strike(x, pitch, beat, length, c0, c1) {\n  var delay = delayOf(beat), as = P.send || form || 1, i, v;\n  for (i = voices.length - 1; i >= 0; i--) if (voices[i].pitch === pitch) quiet(voices[i], Math.min(delay - 1, delayOf(voices[i].stop)));\n  v = { pitch: pitch, c: as === 3 ? freeChannel() : 0, at: beat, stop: beat + length, len: length, k: P.press > 0 ? x.k : null, c0: c0, c1: c1, as: as, on: 0 };\n  delay = Math.max(delay, (ends[v.c * 128 + pitch] || 0) - now()); v.on = now() + delay;\n  if (v.k && as === 3) say(208 | v.c, 0, worth(v, beat), delay);                     // MPE wants the pressure before the note\n  put(144 | v.c, pitch, x.v, delay); voices.push(v);\n}\nfunction quiet(v, delay) {\n  delay = Math.max(0, delay, v.on - now() + 1); ends[v.c * 128 + v.pitch] = now() + delay;\n  put(128 | v.c, v.pitch, 64, delay); voices.splice(voices.indexOf(v), 1);\n  if (v.as === 1) say(160, v.pitch, 0, delay); if (v.as === 3) say(208 | v.c, 0, 0, delay);\n}\nfunction silence() { while (voices.length) quiet(voices[0], 0); settle(); }\nfunction worth(v, beat) { return limit(Math.round(curve(v.k, v.c0 + (v.c1 - v.c0) * (beat - v.at) / v.len) * P.press / 100), 0, 127); }\n// The pressure of everything that sounds, 32 values to the beat. Forms that belong to the whole track carry the strongest voice.\nfunction flow(from, to) {\n  var t, i, v, x, most;\n  for (t = Math.ceil(from / FINE - 1e-6) * FINE; t < to - 1e-6; t += FINE) {\n    most = [0, 0, 0, 0, 0];\n    for (i = 0; i < voices.length; i++) {\n      v = voices[i];\n      if (!v.k || t < v.at - 1e-6 || t >= v.stop) continue;\n      x = worth(v, t); most[v.as] = Math.max(most[v.as], x);\n      if (v.as === 1) say(160, v.pitch, x, Math.max(delayOf(t), v.on - now())); if (v.as === 3) say(208 | v.c, 0, x, delayOf(t));\n    }\n    common(most, delayOf(t));\n  }\n}\nfunction common(most, delay) { say(208, 0, most[2], delay); say(176, 1, most[4], delay); }\nfunction settle() { for (var i = 0; i < voices.length; i++) if (voices[i].k && (voices[i].as === 2 || voices[i].as === 4)) return; common([0, 0, 0, 0, 0], running ? ms(CLOCK) - 0.5 : 0); }\nfunction say(status, number, value, delay) {\n  var key = status * 128 + number, old = sent[key] || 0;\n  if (old === value) return;\n  sent[key] = value; delay = Math.max(delay, (sentAt[key] || 0) - now()); sentAt[key] = now() + delay;       // never overtake a value that still waits in the pipe\n  if ((status & 240) === 208) put(status, value, 0, delay); else put(status, number, value, delay);\n}\nfunction freeChannel() {                                                             // an MPE channel that neither you nor a voice is using\n  var busy = {}, i, k;\n  for (i = 0; i < voices.length; i++) busy[voices[i].c] = 1;\n  for (k in down) busy[Math.floor(k / 128)] = 1;\n  for (i = 0; i < 15; i++) { channelTurn = channelTurn % 15 + 1; if (!busy[channelTurn]) break; }\n  return channelTurn;\n}\nfunction stopped() { running = false; until = null; slotNow = -1; silence(); show(\"at\", [-1]); }\n\n// ---- the Live API answers only once the device has loaded, and only outside the MIDI thread, so everything here runs from Tasks\nvar watching = [], tries = 0, asker = new Task(ask, this), wanting = new Task(want, this), grabber = new Task(grab, this), brush = new Task(paint, this);\nvar surface = null, matrix = null, observer = null, mine = 0, selected = -1, active = true, lit = [], pressing = [];\nfunction start() { tries = 0; asker.schedule(200); knobber.schedule(400); picture(); }\nfunction ask() {\n  if (!Number(new LiveAPI(null, \"live_set\").id)) { if (++tries < 60) asker.schedule(1000); return; }\n  if (watching.length) return;\n  watch(\"live_set\", \"tempo\", function (v) { if (v[0] > 0) bpm = v[0]; });\n  watch(\"live_set\", \"root_note\", function (v) { if (v[0] >= 0) { songRoot = v[0]; picture(); } });\n  watch(\"live_set\", \"scale_intervals\", function (v) { if (v.length) { songScale = v; picture(); } });\n  watch(\"live_set view\", \"selected_track\", function (v) { selected = Number(v[v.length - 1]); wanting.schedule(0); });\n  watch(\"this_device\", \"is_active\", function (v) { active = Number(v[0]) !== 0; wanting.schedule(0); });\n}\nfunction watch(where, name, got) { var api = new LiveAPI(function (a) { if (a[0] === name) got([].slice.call(a, 1)); }, where); watching.push(api); api.property = name; }\n\n// ---- Push's pads. They are ours only while Grid Pads is on, the device is on and its track is selected. Observed by others on a Push 3:\n// grabbing by name works, y counts from the top, presses carry a velocity and nothing else, and what is painted at once is lost.\nfunction want() {\n  var path = /^live_set (tracks \\d+|return_tracks \\d+|master_track)/.exec(String(new LiveAPI(null, \"this_device\").unquotedpath));        // inside a Rack too\n  mine = path ? Number(new LiveAPI(null, path[0]).id) : 0;                           // tracks move, so ask each time\n  if (P.grid && ready && active && mine && mine === selected) { if (!surface) grabber.schedule(60); }       // another Gridwork may have to let go first\n  else { grabber.cancel(); letGo(); }\n}\nfunction idIn(a) { var i = a ? [].indexOf.call(a, \"id\") : -1; return i < 0 ? 0 : Number(a[i + 1]) || 0; }\nfunction grab() {\n  var list = [].slice.call(new LiveAPI(null, \"live_app\").get(\"control_surfaces\")), i, api, id;\n  if (surface) return;\n  for (i = 0; i < list.length; i++) {\n    if (list[i] === \"id\" || !Number(list[i])) continue;\n    api = new LiveAPI(null, \"id \" + list[i]);\n    if (/^Push/.test(String(api.type)) && (id = idIn(api.call(\"get_control\", \"Button_Matrix\")))) { surface = api; break; }\n  }\n  if (!surface) return show(\"pads\", [\"none\"]);\n  surface.call(\"grab_control\", \"Button_Matrix\");\n  matrix = new LiveAPI(null, \"id \" + id); observer = new LiveAPI(pad, \"id \" + id); observer.property = \"value\";\n  lit = []; show(\"pads\", [\"ours\"]); brush.schedule(400);\n}\nfunction letGo() {\n  brush.cancel(); if (!surface) return;\n  if (observer) observer.property = \"\";\n  surface.call(\"release_control\", \"Button_Matrix\");\n  surface = matrix = observer = null; pressing = []; lit = []; show(\"pads\", [\"off\"]);\n}\nfunction cell(x, y) {                                                                // what a pad stands for\n  var row = 7 - y;\n  if (!P.view) return { lane: lane(), slot: 8 * y + x, p: null };\n  return { lane: P.kind ? MELODY : row, slot: 8 * (P.page - 1) + x, p: P.kind ? rowPitch(row) : null };\n}\nfunction rowPitch(row) { var n = songScale.length; return 48 + songRoot + songScale[row % n] + 12 * Math.floor(row / n); }\nfunction pad(a) {\n  if (!surface || a[0] !== \"value\" || a.length < 4) return;                          // the first call only says that we are listening\n  var velocity = Number(a[1]), x = Number(a[2]), y = Number(a[3]), at, q, i, t;\n  if (velocity > 0) {\n    q = cell(x, y); at = lanes[q.lane]; t = at[q.slot];\n    q.x = x; q.y = y; q.t = now(); q.edited = false; q.made = !t || (q.p !== null && pitchOf(MELODY, t) !== q.p);\n    if (q.made) { at[q.slot] = fresh(limit(velocity, 1, 127), q.p === null ? P.note : q.p); dirty(); }\n    pressing.push(q);\n    if (P.view && !P.kind) set(\"lane\", q.lane + 1);\n    choose(q.slot);\n  } else for (i = pressing.length - 1; i >= 0; i--) if (pressing[i].x === x && pressing[i].y === y) {\n    q = pressing.splice(i, 1)[0];\n    if (!q.made && !q.edited && now() - q.t < 500) { delete lanes[q.lane][q.slot]; dirty(); choose(q.slot); }\n  }\n}\n// Colours that Push 2 and Push 3 share: 0 off, 122 white, 123 dim, 125 blue, 126 green, 127 red.\nfunction colourOf(x, y) {\n  var q = cell(x, y), s = lanes[q.lane][q.slot], here_ = s && (q.p === null || pitchOf(MELODY, s) === q.p), i;\n  for (i = 0; i < pressing.length; i++) if (pressing[i].x === x && pressing[i].y === y) return 127;\n  if (running && q.slot === slotNow && (here_ || !P.view)) return 122;\n  if (here_) return s.c < 100 || s.r > 1 ? 125 : 126;\n  return q.slot < P.steps && q.slot % 4 === 0 ? 123 : 0;\n}\nfunction paint() {\n  var x, y, c;\n  if (!matrix) return;\n  for (y = 0; y < 8; y++) for (x = 0; x < 8; x++) { c = colourOf(x, y); if (lit[8 * y + x] !== c) { lit[8 * y + x] = c; matrix.call(\"send_value\", x, y, c); } }\n  brush.schedule(30);\n}\n// Max calls this when the device is deleted. Live also frees the pads of a deleted device by itself.\nfunction notifydeleted() { letGo(); }\nfunction forget() {                                                                  // the prelude ends the notes\n  for (var k in sent) if (sent[k]) { if ((k >> 7 & 240) === 208) put(k >> 7, 0, 0); else put(k >> 7, k & 127, 0); }\n  voices = []; sent = {}; sentAt = {}; ends = {}; recs = []; down = {}; entered = 0; running = false; until = null; slotNow = -1; dog.cancel(); show(\"at\", [-1]);\n}\n\n// ---- the display: one text per lane, five letters per step: velocity, pressure, ratchet, chance, length. \".\" is empty.\nfunction picture() {\n  var rows = [], i, j, s, x, k = [];\n  for (i = P.kind ? 8 : 0; i < (P.kind ? 9 : 8); i++) {\n    for (s = \"L\", j = 0; j < P.steps; j++) { x = lanes[i][j]; s += x ? String.fromCharCode(65 + Math.floor(x.v / 5)) + (x.k ? \"k\" : \"-\") + x.r + (x.c < 100 ? \"?\" : \"-\") + String.fromCharCode(65 + Math.ceil(x.l / 4)) : \".....\"; }\n    rows.push(s);\n  }\n  show(\"rows\", rows);\n  if (P.kind) { for (j = 0; j < P.steps; j++) k.push(lanes[8][j] ? pitchOf(8, lanes[8][j]) : -1); show(\"tune\", k); }\n  x = P.step ? lanes[lane()][P.step - 1] : null;\n  show(\"press\", x && x.k ? x.k : [-1]); show(\"chosen\", [P.lane, P.step]);              // the display does not hear dials that turn() moves\n}\nstarter();\n\nvar localStep = 0.0625;\n// Live starts and stops both clocks. Local mode only takes the first transport\n// position, then uses absolute deadlines so scheduler jitter does not accumulate.\nvar localPulseTask = new Task(localPulse, this), localRunning = false, localDue = 0, localPos = 0;\nvar lastHostTick = 0, liveBpm = 120;\nhostTick.immediate = 1;\nfunction hostTempo(v) {\n  if (!(v > 0)) return;\n  liveBpm = v;\n  if (typeof bpm !== \"undefined\") bpm = v;\n  if (typeof beatMs !== \"undefined\" && P.follow_live) beatMs = 60000 / v;\n}\nfunction cancelLocal() { localRunning = false; localPulseTask.cancel(); }\nfunction hostPlaying(on) { if (!on) cancelLocal(); playing(on); }\nfunction hostTick(beats) {\n  if (!awake) return;\n  lastHostTick = now();\n  if (P.follow_live) {\n    if (localRunning) cancelLocal();\n    tick(beats);\n  } else if (!localRunning) {\n    localRunning = true; localPos = beats; localDue = now(); localPulse();\n  }\n}\nfunction localPulse() {\n  if (!awake || P.follow_live || !localRunning) { cancelLocal(); return; }\n  // A missed transport stop must not leave a local sequencer playing forever.\n  if (now() - lastHostTick > Math.max(250, 3 * localStep * 60000 / liveBpm)) {\n    cancelLocal();\n    if (typeof stopped === \"function\") stopped();\n    return;\n  }\n  tick(localPos);\n  localPos += localStep;\n  localDue += localStep * 60000 / P.manual_bpm;\n  localPulseTask.schedule(Math.max(1, localDue - now()));\n}\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 1
					},
					"varname": "script",
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_invisible": 1,
							"parameter_longname": "Pattern",
							"parameter_shortname": "Pattern",
							"parameter_type": 3
						}
					}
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
					"id": "obj-16",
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
					"id": "obj-17",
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
					"id": "obj-18",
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
					"id": "obj-19",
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
					"id": "obj-20",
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
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						480,
						400,
						243,
						22
					],
					"text": "metro 64n @quantize 64n @active 1"
				}
			},
			{
				"box": {
					"id": "obj-22",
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
					"id": "obj-23",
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
					"id": "obj-24",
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
					"id": "obj-25",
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
					"id": "obj-26",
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
					"id": "obj-27",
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
					"id": "obj-28",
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
					"id": "obj-29",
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
					"id": "obj-30",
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
					"id": "obj-31",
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
						952,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-32",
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
						292,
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
					"id": "obj-33",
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
						402,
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
					"id": "obj-34",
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
						562,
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
					"id": "obj-35",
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
						672,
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
					"id": "obj-36",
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
						782,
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
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						892,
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
					"id": "obj-38",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Write",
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
						297,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Kind",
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
						295,
						84,
						98,
						14
					],
					"varname": "label_kind"
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Step",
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
						407,
						8,
						146,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Loop",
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
						567,
						8,
						96,
						16
					]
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
					"text": "Rate",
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
						565,
						127,
						48,
						14
					],
					"varname": "label_rate"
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
					"text": "Press",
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
						677,
						8,
						96,
						16
					]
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
					"text": "Send As",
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
						675,
						127,
						98,
						14
					],
					"varname": "label_send"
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
					"text": "Pads",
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
						787,
						8,
						96,
						16
					]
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
					"text": "View",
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
						785,
						84,
						98,
						14
					],
					"varname": "label_view"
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
						897,
						8,
						46,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-48",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						200,
						46,
						16
					],
					"text": "Write",
					"varname": "write",
					"parameter_enable": 1,
					"annotation": "On: notes you play land on the nearest step, with their loudness, length and pressure. While Live is stopped they fill Step and move it on. The first note replaces the starter pattern. Choices: Off, On. Default Off.",
					"annotation_name": "Write",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						296,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Write",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "On: notes you play land on the nearest step, with their loudness, length and pressure. While Live is stopped they fill Step and move it on. The first note replaces the starter pattern. Choices: Off, On. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Write",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Write",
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
					"texton": "Write",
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
					"id": "obj-49",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						145,
						22
					],
					"text": "prepend param write"
				}
			},
			{
				"box": {
					"id": "obj-50",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						150,
						200,
						46,
						16
					],
					"text": "Grid",
					"varname": "grid",
					"parameter_enable": 1,
					"annotation": "On: Push's 64 pads show and switch the steps while this track is selected, and hold a pad to turn its settings. The pads then play no notes and send no pressure. Off gives them back. Choices: Off, On. Default Off.",
					"annotation_name": "Grid Pads",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						786,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Grid Pads",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "On: Push's 64 pads show and switch the steps while this track is selected, and hold a pad to turn its settings. The pads then play no notes and send no pressure. Off gives them back. Choices: Off, On. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Grid Pads",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Grid",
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
					"texton": "Grid",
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
					"id": "obj-51",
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
					"text": "prepend param grid"
				}
			},
			{
				"box": {
					"id": "obj-52",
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
					"varname": "kind",
					"parameter_enable": 1,
					"annotation": "Drum Lanes: eight lanes with one note each. Melody: one lane with a note for every step. Both patterns are kept. Choices: Drum Lanes, Melody. Default Drum Lanes.",
					"annotation_name": "Kind",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						296,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Kind",
							"parameter_enum": [
								"Drum Lanes",
								"Melody"
							],
							"parameter_info": "Drum Lanes: eight lanes with one note each. Melody: one lane with a note for every step. Both patterns are kept. Choices: Drum Lanes, Melody. Default Drum Lanes.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Kind",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Kind",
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
					"id": "obj-53",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						138,
						22
					],
					"text": "prepend param kind"
				}
			},
			{
				"box": {
					"id": "obj-54",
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
					"varname": "lane",
					"parameter_enable": 1,
					"annotation": "Drums: the lane that you edit, 1 is the lowest. Melody has a single lane. Range 1 to 8, default 1.",
					"annotation_name": "Lane",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						296,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Lane",
							"parameter_info": "Drums: the lane that you edit, 1 is the lowest. Melody has a single lane. Range 1 to 8, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Lane",
							"parameter_mmax": 8.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Lane",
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
					"id": "obj-55",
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
					"text": "prepend param lane"
				}
			},
			{
				"box": {
					"id": "obj-56",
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
					"annotation": "The step that Velocity, Chance, Ratchet, Note Length and Note show and change. 0 means all steps of the lane. Range 0 to 64, default 1.",
					"annotation_name": "Step",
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
							"parameter_annotation_name": "Step",
							"parameter_info": "The step that Velocity, Chance, Ratchet, Note Length and Note show and change. 0 means all steps of the lane. Range 0 to 64, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Step",
							"parameter_mmax": 64.0,
							"parameter_mmin": 0.0,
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
					"id": "obj-57",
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
					"id": "obj-58",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						200,
						46,
						48
					],
					"varname": "vel",
					"parameter_enable": 1,
					"annotation": "Loudness of the chosen step. 0 empties it, and turning up from 0 fills it. Range 0 to 127, default 112.",
					"annotation_name": "Velocity",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						406,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Velocity",
							"parameter_info": "Loudness of the chosen step. 0 empties it, and turning up from 0 fills it. Range 0 to 127, default 112.",
							"parameter_initial": [
								112
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Velocity",
							"parameter_mmax": 127.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Velocity",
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
					"id": "obj-59",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						131,
						22
					],
					"text": "prepend param vel"
				}
			},
			{
				"box": {
					"id": "obj-60",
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
					"varname": "chance",
					"parameter_enable": 1,
					"annotation": "How often the chosen step plays. Seed decides in which rounds. Range 0 to 100 %, default 100 %.",
					"annotation_name": "Chance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						456,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chance",
							"parameter_info": "How often the chosen step plays. Seed decides in which rounds. Range 0 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chance %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Chance",
							"parameter_type": 1,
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
					"id": "obj-61",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						152,
						22
					],
					"text": "prepend param chance"
				}
			},
			{
				"box": {
					"id": "obj-62",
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
					"varname": "ratchet",
					"parameter_enable": 1,
					"annotation": "Strikes in the time of the chosen step. Range 1 to 8, default 1.",
					"annotation_name": "Ratchet",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						506,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Ratchet",
							"parameter_info": "Strikes in the time of the chosen step. Range 1 to 8, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Ratchet",
							"parameter_mmax": 8.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Ratchet",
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
					"id": "obj-63",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						159,
						22
					],
					"text": "prepend param ratchet"
				}
			},
			{
				"box": {
					"id": "obj-64",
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
					"varname": "length",
					"parameter_enable": 1,
					"annotation": "How long the chosen step sounds, counted in steps. With Ratchet no strike runs into the next. Range 0.25 to 16, default 1.",
					"annotation_name": "Note Length Steps",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						406,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Note Length Steps",
							"parameter_exponent": 2.0,
							"parameter_info": "How long the chosen step sounds, counted in steps. With Ratchet no strike runs into the next. Range 0.25 to 16, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Note Length Steps",
							"parameter_mmax": 16.0,
							"parameter_mmin": 0.25,
							"parameter_modmode": 3,
							"parameter_shortname": "Length",
							"parameter_type": 0,
							"parameter_unitstyle": 1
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
					"id": "obj-65",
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
					"text": "prepend param length"
				}
			},
			{
				"box": {
					"id": "obj-66",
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
					"varname": "note",
					"parameter_enable": 1,
					"annotation": "Drums: the note of the chosen lane. Melody: the note of the chosen step. Range 0 to 127 note, default 36 note.",
					"annotation_name": "Note",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						456,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Note",
							"parameter_info": "Drums: the note of the chosen lane. Melody: the note of the chosen step. Range 0 to 127 note, default 36 note.",
							"parameter_initial": [
								36
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Note",
							"parameter_mmax": 127.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Note",
							"parameter_type": 1,
							"parameter_unitstyle": 8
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
					"id": "obj-67",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						138,
						22
					],
					"text": "prepend param note"
				}
			},
			{
				"box": {
					"id": "obj-68",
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
					"varname": "steps",
					"parameter_enable": 1,
					"annotation": "Steps before the pattern starts again. Steps beyond it are kept. Range 1 to 64 steps, default 16 steps.",
					"annotation_name": "Loop Length",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						566,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Loop Length",
							"parameter_info": "Steps before the pattern starts again. Steps beyond it are kept. Range 1 to 64 steps, default 16 steps.",
							"parameter_initial": [
								16
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Loop Length steps",
							"parameter_mmax": 64.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Loop",
							"parameter_type": 1,
							"parameter_units": "steps",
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
					"id": "obj-69",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						355,
						145,
						22
					],
					"text": "prepend param steps"
				}
			},
			{
				"box": {
					"id": "obj-70",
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
						46,
						16
					],
					"varname": "rate",
					"parameter_enable": 1,
					"annotation": "Length of one step. T is triplet. Choices: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32. Default 1/16.",
					"annotation_name": "Rate",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						566,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Rate",
							"parameter_enum": [
								"1/4",
								"1/8",
								"1/8T",
								"1/16",
								"1/16T",
								"1/32"
							],
							"parameter_info": "Length of one step. T is triplet. Choices: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32. Default 1/16.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Rate",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Rate",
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
					"id": "obj-71",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						138,
						22
					],
					"text": "prepend param rate"
				}
			},
			{
				"box": {
					"id": "obj-72",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						290,
						46,
						48
					],
					"varname": "swing",
					"parameter_enable": 1,
					"annotation": "Where every second step falls. 50 is straight, 67 is triplet swing. Range 50 to 75 %, default 50 %.",
					"annotation_name": "Swing",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						616,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Swing",
							"parameter_info": "Where every second step falls. 50 is straight, 67 is triplet swing. Range 50 to 75 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Swing %",
							"parameter_mmax": 75.0,
							"parameter_mmin": 50.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Swing",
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
					"id": "obj-73",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						145,
						22
					],
					"text": "prepend param swing"
				}
			},
			{
				"box": {
					"id": "obj-74",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						290,
						46,
						48
					],
					"varname": "press",
					"parameter_enable": 1,
					"annotation": "How strongly the recorded pressure is played back. 0 sends none, 100 sends it as you played it. Range 0 to 200 %, default 100 %.",
					"annotation_name": "Pressure",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						676,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pressure",
							"parameter_info": "How strongly the recorded pressure is played back. 0 sends none, 100 sends it as you played it. Range 0 to 200 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pressure %",
							"parameter_mmax": 200.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Pressure",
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
					"id": "obj-75",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						355,
						145,
						22
					],
					"text": "prepend param press"
				}
			},
			{
				"box": {
					"id": "obj-76",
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
						290,
						96,
						16
					],
					"varname": "send",
					"parameter_enable": 1,
					"annotation": "What the recorded pressure becomes. As Played uses the form your pads sent last. Choices: As Played, Poly Touch, Ch Touch, MPE, Mod Wheel. Default As Played.",
					"annotation_name": "Send As",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						676,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Send As",
							"parameter_enum": [
								"As Played",
								"Poly Touch",
								"Ch Touch",
								"MPE",
								"Mod Wheel"
							],
							"parameter_info": "What the recorded pressure becomes. As Played uses the form your pads sent last. Choices: As Played, Poly Touch, Ch Touch, MPE, Mod Wheel. Default As Played.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Send As",
							"parameter_mmax": 4,
							"parameter_modmode": 0,
							"parameter_shortname": "Send As",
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
					"id": "obj-77",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						355,
						138,
						22
					],
					"text": "prepend param send"
				}
			},
			{
				"box": {
					"id": "obj-78",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						800,
						290,
						46,
						16
					],
					"text": "In Key",
					"varname": "inkey",
					"parameter_enable": 1,
					"annotation": "Melody: moves every note to the nearest one of the scale chosen in Live. The notes you wrote are kept. Choices: Off, On. Default On.",
					"annotation_name": "In Key",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						616,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "In Key",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Melody: moves every note to the nearest one of the scale chosen in Live. The notes you wrote are kept. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "In Key",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "In Key",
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
					"texton": "In Key",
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
					"id": "obj-79",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						355,
						145,
						22
					],
					"text": "prepend param inkey"
				}
			},
			{
				"box": {
					"id": "obj-80",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						290,
						46,
						48
					],
					"varname": "seed",
					"parameter_enable": 1,
					"annotation": "Another number, other rounds in which Chance lets steps play. The same number always gives the same. Range 0 to 127, default 1.",
					"annotation_name": "Seed",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						566,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Seed",
							"parameter_info": "Another number, other rounds in which Chance lets steps play. The same number always gives the same. Range 0 to 127, default 1.",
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
					"id": "obj-81",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						355,
						138,
						22
					],
					"text": "prepend param seed"
				}
			},
			{
				"box": {
					"id": "obj-82",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1060,
						290,
						96,
						16
					],
					"varname": "view",
					"parameter_enable": 1,
					"annotation": "Grid Pads: One Lane shows its 64 steps from the top left. All Lanes shows eight steps of every lane, or in Melody eight notes of the scale. Choices: One Lane, All Lanes. Default One Lane.",
					"annotation_name": "Pad View",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						786,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pad View",
							"parameter_enum": [
								"One Lane",
								"All Lanes"
							],
							"parameter_info": "Grid Pads: One Lane shows its 64 steps from the top left. All Lanes shows eight steps of every lane, or in Melody eight notes of the scale. Choices: One Lane, All Lanes. Default One Lane.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pad View",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "View",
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
					"id": "obj-83",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						138,
						22
					],
					"text": "prepend param view"
				}
			},
			{
				"box": {
					"id": "obj-84",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						380,
						46,
						48
					],
					"varname": "page",
					"parameter_enable": 1,
					"annotation": "Grid Pads with All Lanes: which eight steps the pads show. Range 1 to 8, default 1.",
					"annotation_name": "Pad Page",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						786,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pad Page",
							"parameter_info": "Grid Pads with All Lanes: which eight steps the pads show. Range 1 to 8, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pad Page",
							"parameter_mmax": 8.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Page",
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
					"id": "obj-85",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						138,
						22
					],
					"text": "prepend param page"
				}
			},
			{
				"box": {
					"id": "obj-86",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						150,
						380,
						46,
						16
					],
					"text": "Clear",
					"varname": "clear",
					"parameter_enable": 1,
					"annotation": "On empties the chosen lane. Off brings it back, as long as nothing new was written there. Choices: Off, On. Default Off.",
					"annotation_name": "Clear Lane",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						406,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Clear Lane",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "On empties the chosen lane. Off brings it back, as long as nothing new was written there. Choices: Off, On. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Clear Lane",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Clear",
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
					"texton": "Clear",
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
					"id": "obj-87",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						445,
						145,
						22
					],
					"text": "prepend param clear"
				}
			},
			{
				"box": {
					"id": "obj-88",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						280,
						380,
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
						896,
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
					"id": "obj-89",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						187,
						22
					],
					"text": "prepend param follow_live"
				}
			},
			{
				"box": {
					"id": "obj-90",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						380,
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
						896,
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
					"id": "obj-91",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						180,
						22
					],
					"text": "prepend param manual_bpm"
				}
			},
			{
				"box": {
					"id": "obj-92",
					"maxclass": "newobj",
					"numinlets": 8,
					"numoutlets": 8,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						480,
						640,
						334,
						22
					],
					"text": "route lane step vel chance ratchet length note"
				}
			},
			{
				"box": {
					"id": "obj-93",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						480,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-94",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						580,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-95",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						680,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-96",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						780,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-97",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						880,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-98",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						980,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-99",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1080,
						680,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-100",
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
					"id": "obj-101",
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
					"id": "obj-102",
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
					"id": "obj-103",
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
					"id": "obj-104",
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
					"id": "obj-105",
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
					"id": "obj-106",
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
					"id": "obj-107",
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
					"id": "obj-108",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						310,
						201,
						22
					],
					"text": "activetextcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-109",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						201,
						22
					],
					"text": "activebgoncolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-110",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						370,
						215,
						22
					],
					"text": "activetextoncolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-111",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-112",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						430,
						152,
						22
					],
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-113",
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
					"text": "activedialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-114",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						490,
						215,
						22
					],
					"text": "activefgdialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-115",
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
					"text": "activeneedlecolor $1 $2 $3 $4"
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
						"obj-2",
						0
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
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-18",
						1
					],
					"destination": [
						"obj-20",
						1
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
						"obj-8",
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
						7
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
						"obj-27",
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
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-28",
						1
					],
					"destination": [
						"obj-30",
						1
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
						"obj-8",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-61",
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
						"obj-8",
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
						"obj-4",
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
						"obj-63",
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
						"obj-8",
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
						"obj-4",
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
						"obj-65",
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
						"obj-8",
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
						"obj-4",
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
						"obj-67",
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
						"obj-8",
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
						"obj-4",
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
						"obj-69",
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
						"obj-8",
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
						"obj-4",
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
						"obj-71",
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
						"obj-8",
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
						"obj-4",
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
						"obj-73",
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
						"obj-8",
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
						"obj-4",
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
						"obj-75",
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
						"obj-8",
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
						"obj-4",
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
						"obj-77",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-4",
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
						"obj-8",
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
						"obj-54",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						1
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
						"obj-56",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						2
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-95",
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
						"obj-92",
						3
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-96",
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
						"obj-92",
						4
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-97",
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
						"obj-92",
						5
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-98",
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
						"obj-92",
						6
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-99",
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
						"obj-4",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-101",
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
						"obj-100",
						1
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-102",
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
						"obj-102",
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
						"obj-102",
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
						"obj-102",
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
						"obj-102",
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
						"obj-102",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-103",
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
						"obj-100",
						4
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-104",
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
						"obj-103",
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
						"obj-103",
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
						"obj-104",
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
						"obj-103",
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
						"obj-104",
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
						"obj-103",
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
						"obj-104",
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
						"obj-103",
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
						"obj-103",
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
						"obj-100",
						2
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-105",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-106",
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
						"obj-100",
						1
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-107",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-108",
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
						"obj-100",
						5
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-109",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-110",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-107",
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
						"obj-108",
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
						"obj-109",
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
						"obj-110",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-107",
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
						"obj-100",
						5
					],
					"destination": [
						"obj-111",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-112",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-113",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-113",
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
						"obj-100",
						2
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-114",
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
						"obj-100",
						3
					],
					"destination": [
						"obj-115",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-107",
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
						"obj-111",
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
						"obj-112",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-107",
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
						"obj-111",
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
						"obj-112",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-107",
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
						"obj-108",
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
						"obj-109",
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
						"obj-110",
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
						"obj-103",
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
						"obj-105",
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
						"obj-106",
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
						"obj-113",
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
						"obj-114",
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
						"obj-115",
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
						"obj-103",
						0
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
						"obj-105",
						0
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
						"obj-106",
						0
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
						"obj-107",
						0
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
						"obj-111",
						0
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
						"obj-112",
						0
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
						"obj-103",
						0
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
						"obj-105",
						0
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
						"obj-106",
						0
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
						"obj-113",
						0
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
						"obj-114",
						0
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
						"obj-115",
						0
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
						"obj-103",
						0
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
						"obj-105",
						0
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
						"obj-106",
						0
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
						"obj-107",
						0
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
						"obj-108",
						0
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
						"obj-109",
						0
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
						"obj-110",
						0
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
						"obj-103",
						0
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
						"obj-105",
						0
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
						"obj-106",
						0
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
						"obj-107",
						0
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
						"obj-108",
						0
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
						"obj-109",
						0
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
						"obj-110",
						0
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
						"obj-103",
						0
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
						"obj-105",
						0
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
						"obj-106",
						0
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
						"obj-113",
						0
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
						"obj-114",
						0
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
						"obj-115",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-48": [
				"Write",
				"Write",
				0
			],
			"obj-50": [
				"Grid Pads",
				"Grid",
				0
			],
			"obj-52": [
				"Kind",
				"Kind",
				0
			],
			"obj-54": [
				"Lane",
				"Lane",
				0
			],
			"obj-56": [
				"Step",
				"Step",
				0
			],
			"obj-58": [
				"Velocity",
				"Velocity",
				0
			],
			"obj-60": [
				"Chance %",
				"Chance",
				0
			],
			"obj-62": [
				"Ratchet",
				"Ratchet",
				0
			],
			"obj-64": [
				"Note Length Steps",
				"Length",
				0
			],
			"obj-66": [
				"Note",
				"Note",
				0
			],
			"obj-68": [
				"Loop Length steps",
				"Loop",
				0
			],
			"obj-70": [
				"Rate",
				"Rate",
				0
			],
			"obj-72": [
				"Swing %",
				"Swing",
				0
			],
			"obj-74": [
				"Pressure %",
				"Pressure",
				0
			],
			"obj-76": [
				"Send As",
				"Send As",
				0
			],
			"obj-78": [
				"In Key",
				"In Key",
				0
			],
			"obj-80": [
				"Seed",
				"Seed",
				0
			],
			"obj-82": [
				"Pad View",
				"View",
				0
			],
			"obj-84": [
				"Pad Page",
				"Page",
				0
			],
			"obj-86": [
				"Clear Lane",
				"Clear",
				0
			],
			"obj-88": [
				"Follow Live",
				"Live",
				0
			],
			"obj-90": [
				"Local Tempo BPM",
				"BPM",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Write",
						"Lane",
						"Step",
						"Velocity",
						"Chance %",
						"Ratchet",
						"Note Length Steps",
						"Kind"
					],
					"buttons": [
						"-",
						"Write",
						"Grid Pads",
						"In Key",
						"Clear Lane",
						"Follow Live",
						"-",
						"-"
					]
				},
				"1": {
					"index": 1,
					"name": "Loop",
					"parameters": [
						"Loop Length steps",
						"Rate",
						"Swing %",
						"Pressure %",
						"Note",
						"In Key",
						"Send As",
						"Seed"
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
					"name": "Pads",
					"parameters": [
						"Grid Pads",
						"Pad View",
						"Pad Page",
						"Clear Lane",
						"Lane",
						"Step",
						"Velocity",
						"Kind"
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
				"3": {
					"index": 3,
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
