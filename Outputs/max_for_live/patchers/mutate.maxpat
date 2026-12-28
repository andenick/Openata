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
			152,
			147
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
		"devicewidth": 0,
		"integercoordinates": 1,
		"description": "Writes a variation of the selected notes that is as close or as far as you dial in. Unlike Recombine, it holds the strong beats and the melody's shape, and turning Distance up only adds changes.",
		"digest": "Writes a variation of the selected notes that is as close or as far as you dial in. Unlike Recombine, it holds the strong beats and the melody's shape, and turning Distance up only adds changes.",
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
					"text": "Mutation, Common Tone. Writes a variation of the selected notes that is as close or as far as you dial in. Unlike Recombine, it holds the strong beats and the melody's shape, and turning Distance up only adds changes. MIT OR Apache-2.0."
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
					"filename": "ct-mutate-display-7368ae8a.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-mutate-display-7368ae8a.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						4,
						4,
						144,
						38
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						440,
						124,
						22
					],
					"text": "live.miditool.in"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						680,
						131,
						22
					],
					"text": "live.miditool.out"
				}
			},
			{
				"box": {
					"id": "obj-7",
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
					"code": "// Mutation, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"distance\": 35, \"reach\": 2, \"rhythm\": 30, \"density\": 0, \"touch\": 25, \"anchor\": 1, \"contour\": 1, \"notes\": 0, \"build\": 0, \"seed\": 1, \"meter\": 0};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\nvar GENERATOR = false;\n// MIDI Tool prelude. The device defines run(notes, ctx, P): a pure function that returns the notes to write.\n// The whole answer happens inside the notes() call, because Live refuses a late or missing reply.\ninlets = 1; outlets = 2;\nvar ctx = {}, reply = new Dict();\nfunction readDict(name) { return JSON.parse(new Dict(name).stringify()); }\nfunction context(name) { ctx = readDict(name); }\nfunction notes(name) {\n  var given = [].concat(readDict(name).notes || []), result;\n  try { result = run(given.map(copy), withDefaults(ctx), P); }\n  catch (e) { error(\"Common Tone: \" + e + \"\\n\"); result = GENERATOR ? [] : given; }\n  reply.parse(JSON.stringify({ notes: tidy(result) }));\n  outlet(0, \"dictionary\", reply.name);\n}\nfunction show(name, list) { outlet(1, [\"show\", name].concat(list)); }\nfunction copy(n) { var r = {}, k; for (k in n) r[k] = n[k]; return r; }\n// Live leaves parts of the context out in some versions, so fill the gaps.\nfunction withDefaults(c) {\n  var clip = c.clip || {}, grid = c.grid || {}, scale = c.scale || {}, start = clip.time_selection_start || 0;\n  return {\n    start: start, end: clip.time_selection_end > start ? clip.time_selection_end : start + 4,\n    grid: grid.interval > 0 ? grid.interval : 0.25, seed: fold(c.seed || 0),\n    scaleOn: !!scale.scale_mode, root: scale.root_note || 0, intervals: [].concat(scale.scale_intervals || [0, 2, 4, 5, 7, 9, 11]),\n    scaleName: scale.scale_name || \"\"\n  };\n}\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\n// Live rejects the whole reply if one note is malformed. Drop what cannot be a note, clamp the rest.\nfunction tidy(list) {\n  var out = [], seen = {}, i, n;\n  for (i = 0; i < list.length; i++) {\n    n = list[i];\n    if (!isFinite(n.pitch) || !isFinite(n.start_time) || !isFinite(n.duration) || n.pitch < 0 || n.pitch > 127) continue;\n    n.pitch = Math.round(n.pitch); n.duration = Math.max(1 / 256, n.duration);\n    n.velocity = limit(isFinite(n.velocity) ? n.velocity : 100, 1, 127);\n    if (n.probability !== undefined) n.probability = limit(n.probability, 0, 1);\n    if (n.velocity_deviation !== undefined) n.velocity_deviation = limit(n.velocity_deviation, -127, 127);\n    if (n.note_id !== undefined) { if (seen[n.note_id]) delete n.note_id; else seen[n.note_id] = true; }\n    out.push(n);\n  }\n  return out;\n}\n// A whole number of any size as 32 bits, in which every digit still counts. Below 2^32 nothing changes. How large Live's own seeds get is not documented.\nfunction fold(v) { return (v % 4294967296 ^ Math.floor(v / 4294967296)) >>> 0; }\n// Repeatable random numbers from 0 to 1. Never use Math.random: the result must only change when the user acts.\n// The product is taken in two halves, because in one piece it would lose its low digits, and neighbouring large seeds would all give the same numbers.\nfunction random(seed) {\n  var u = fold(seed + 1), s = ((u & 65535) * 2654435761 + (u >>> 16) * 31153 % 65536 * 65536) >>> 0 || 1, i;\n  function next() { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }\n  for (i = 0; i < 4; i++) next();\n  return next;\n}\n// Nearest pitch in Live's current scale; ties go down.\nfunction toScale(pitch, c) {\n  if (!c.scaleOn) return pitch;\n  for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (c.intervals.indexOf((((pitch + s * d - c.root) % 12) + 12) % 12) >= 0) return pitch + s * d;\n  return pitch;\n}\n// Ends each note before the same pitch starts again.\nfunction lift(notes) {\n  var next = {}, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });\n  for (var i = 0; i < late.length; i++) {\n    var n = late[i], s = next[n.pitch];\n    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);\n    next[n.pitch] = n.start_time;\n  }\n}\n// Variation as a walk: notes are ranked once per Seed, and Distance says how many steps of the walk are taken. Every step sees\n// the result of the steps before it, so a larger Distance always contains the smaller one.\n// Ranking: weighted sampling without replacement with exponential keys, Efraimidis and Spirakis, \"Weighted random sampling\n// with a reservoir\", Information Processing Letters 97 (2006). Keeping the contour while changing the intervals follows\n// W. J. Dowling, \"Scale and contour\", Psychological Review 85 (1978): listeners recognise a melody by its ups and downs.\nvar ANCHOR = [0, 4, 2, 1], TOGETHER = 1 / 64, SHORTEST = 0.125;\n\nfunction run(notes, ctx, P) {\n  var line = events(notes, P), all = line.slice(), free = line.filter(function (e) { return !e.held; });\n  var seed = (P.seed || ctx.seed) % 1024, order = random(seed * 3001 + 3000), from = ctx.start, span = Math.max(1e-9, ctx.end - from);\n  if (line.length) span = Math.max(span, line[line.length - 1].start - from);\n  var env = { P: P, ctx: ctx, step: limit(ctx.grid, SHORTEST, 1), allowed: material(all, ctx, P), left: line.length };\n  var view = all.slice(0, 96).map(function (e) { return e.notes.map(function (n) { return [n.start_time - from, n.duration, n.pitch]; }); });\n  free.forEach(function (e) {\n    var x = limit((e.start - from) / span, 0, 1);\n    e.key = -Math.log(1 - order()) / Math.exp(12 * P.build / 100 * (x - 1));\n  });\n  free.sort(function (a, b) { return a.key - b.key || a.start - b.start; });\n  var want = Math.round(P.distance / 100 * free.length), done = 0;\n  for (var i = 0; i < free.length && done < want; i++) if (mutate(free[i], env, random(seed * 3001 + free[i].index % 3000))) done++;\n\n  var out = notes.filter(function (n) { return n.mute; }), e = all[0];                              // the first event never goes away\n  for (; e; e = e.next) out = push(out, e.notes);\n  if (done) lift(out);\n  draw_(view, all, from, span, done, free.length);\n  return out;\n}\nfunction push(list, more) { for (var i = 0; i < more.length; i++) list.push(more[i]); return list; }\n\n// Notes that start together change together. Muted notes are left out and returned as they are.\nfunction events(notes, P) {\n  var list = [], every = P.anchor === 1 ? barBeats(P.meter) : ANCHOR[P.anchor], e = null;\n  notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {\n    if (e && n.start_time - e.start < TOGETHER) return e.notes.push(n);\n    var t = n.start_time, p = e;\n    e = { notes: [n], start: t, index: list.length, prev: p, next: null, held: every > 0 && Math.abs(t / every - Math.round(t / every)) * every < 0.07 };\n    if (p) p.next = e;\n    list.push(e);\n  });\n  // Whole-bar chords would leave nothing to change, so then only the first event is held.\n  if (list.filter(function (e) { return !e.held; }).length * 3 < list.length) list.forEach(function (e, i) { e.held = i === 0; });\n  list.forEach(function (e) { e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); });\n  return list;\n}\n// The ladder of pitches that a changed note may land on, up to a fourth outside the clip's own range.\nfunction material(all, ctx, P) {\n  var low = 127, high = 0, exact = {}, names = {}, out = [], p;\n  all.forEach(function (e) { e.notes.forEach(function (n) { low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); exact[n.pitch] = names[n.pitch % 12] = 1; }); });\n  for (p = Math.max(0, low - 5); p <= Math.min(127, high + 5); p++)\n    if (P.notes === 2 || (P.notes === 1 ? exact[p] === 1 && p >= low : ctx.scaleOn ? toScale(p, ctx) === p : names[p % 12])) out.push(p);\n  return out;\n}\n\n// One step of the walk. True if anything changed.\nfunction mutate(e, env, rnd) {\n  var P = env.P, rhythmFirst = rnd() * 100 < P.rhythm, can = function (rhythm) { return rhythm ? P.rhythm > 0 && rhythmChange(e, env, rnd) : P.reach > 0 && pitchChange(e, env, rnd); };\n  var hit = can(rhythmFirst) || can(!rhythmFirst), by = (rnd() < 0.5 ? -1 : 1) * (0.4 + 0.6 * rnd()) * 0.5 * P.touch;\n  if (P.touch > 0) e.notes.forEach(function (n) {\n    var v = limit(n.velocity + by, 1, 127); if (v === n.velocity) v = limit(n.velocity - by, 1, 127);\n    n.velocity = v; hit = true;\n  });\n  if (hit) e.changed = true;\n  return hit;\n}\nfunction sign(x) { return x > 0 ? 1 : x < 0 ? -1 : 0; }\n// The note `d` places up or down the ladder, also for a pitch that is not on it.\nfunction step(list, pitch, d) {\n  var i = 0;\n  while (i < list.length && list[i] < pitch) i++;\n  return list[i === list.length || list[i] !== pitch ? (d > 0 ? i + d - 1 : i + d) : i + d];\n}\nfunction pitchChange(e, env, rnd) {\n  var size = e.notes.length, turn = Math.floor(rnd() * size);\n  for (var k = 0; k < size; k++) {\n    var i = (turn + k) % size, p = choosePitch(e, i, env, rnd);\n    if (p !== null) { e.notes[i].pitch = p; return true; }\n  }\n  return false;\n}\n// Small moves are likelier than large ones. A chord never crosses itself.\nfunction choosePitch(e, i, env, rnd) {\n  var n = e.notes[i], options = [], total = 0, reach = env.P.reach;\n  for (var d = -reach; d <= reach; d++) {\n    var p = d && step(env.allowed, n.pitch, d);\n    if (!d || p === undefined) continue;\n    if (i > 0 && p <= e.notes[i - 1].pitch || i < e.notes.length - 1 && p >= e.notes[i + 1].pitch) continue;\n    if (env.P.contour && !(sameShape(e, i, p, e.prev) && sameShape(e, i, p, e.next)) || busy(e, n, p)) continue;\n    total += 1 / Math.abs(d); options.push([p, total]);\n  }\n  for (var r = rnd() * total, j = 0; j < options.length; j++) if (r < options[j][1]) return options[j][0];\n  return null;\n}\n// Compares with the note in the same place, counted from the top, of the chord before or after.\nfunction sameShape(e, i, p, other) {\n  if (!other) return true;\n  var o = other.notes[Math.max(0, other.notes.length - e.notes.length + i)].pitch, was = sign(e.notes[i].pitch - o);\n  return !was || sign(p - o) === was;\n}\n// Would this pitch run into another note of the same pitch?\nfunction busy(e, n, p) {\n  var o, k, same = function (x) { return x.notes.some(function (m) { return m.pitch === p && m.start_time < n.start_time + n.duration - 1e-9 && m.start_time + m.duration > n.start_time + 1e-9; }); };\n  for (o = e.next; o && o.start < n.start_time + n.duration; o = o.next) if (same(o)) return true;\n  for (o = e.prev, k = 0; o && k < 32; o = o.prev, k++) if (same(o)) return true;\n  return false;\n}\n\nfunction rhythmChange(e, env, rnd) {\n  var d = env.P.density / 100, ways = [[(1 - Math.abs(d)) * 1.5, move], [(1 + d) / 2, split], [(1 - d) / 2, drop]];\n  while (ways.length) {\n    var total = ways.reduce(function (s, w) { return s + w[0]; }, 0), r = rnd() * total, i = 0;\n    if (total <= 0) return false;\n    while (i < ways.length - 1 && r >= ways[i][0]) r -= ways[i++][0];\n    if (ways[i][0] > 0 && ways[i][1](e, env, rnd)) return true;\n    ways.splice(i, 1);\n  }\n  return false;\n}\nfunction end(e) { return e.notes.reduce(function (m, n) { return Math.max(m, n.start_time + n.duration); }, 0); }\n// Cuts notes that would now run into time `t`, if they did not do so before (`was` is the old limit).\nfunction cut(e, t, was) { e.notes.forEach(function (n) { var x = n.start_time + n.duration; if (x > t && x <= was + 1e-6) n.duration = t - n.start_time; }); }\n\nfunction move(e, env, rnd) {\n  var dir = rnd() < 0.5 ? -1 : 1;\n  return shift(e, env, dir) || shift(e, env, -dir);\n}\nfunction shift(e, env, dir) {\n  var by = dir * env.step, t = e.start + by, was = e.start, p = e.prev, x = e.next, room = env.step / 2 - 1e-6;\n  if (t < env.ctx.start - 1e-9 || p && t - p.start < room || (x ? x.start - t < room : t > Math.max(env.ctx.end, end(e)) - room)) return false;\n  if (p && dir < 0 && p.held && end(p) > t + 1e-6) return false;\n  if (p && dir < 0) cut(p, t, was);\n  if (e.notes.some(function (n) { return busy(e, { start_time: n.start_time + by, duration: SHORTEST }, n.pitch); })) return false;\n  var stop = x ? x.start : Math.max(env.ctx.end, end(e));\n  e.notes.forEach(function (n) { var close = n.start_time + n.duration <= stop + 1e-6; n.start_time += by; if (close) n.duration = Math.min(n.duration, stop - n.start_time); });\n  e.start = t;\n  return true;\n}\n// Adds a second note, on the next grid step if there is room, else halfway to the next note.\nfunction split(e, env, rnd) {\n  var x = e.next, stop = x ? x.start : Math.max(env.ctx.end, end(e)), gap = stop - e.start, at = gap >= env.step * 1.5 ? env.step : gap / 2;\n  if (at < SHORTEST - 1e-6) return false;\n  var t = e.start + at, add = { start: t, index: e.index, prev: e, next: x, changed: true, fresh: true };\n  add.notes = e.notes.map(function (n) {\n    var c = copy(n), last = n.start_time + n.duration;\n    delete c.note_id;\n    c.start_time = n.start_time + at; c.duration = Math.max(SHORTEST / 2, last <= t + 1e-6 ? Math.min(n.duration, stop - t) : last - c.start_time); c.velocity = limit(n.velocity * 0.8, 1, 127);\n    n.duration = Math.min(n.duration, at);\n    return c;\n  });\n  e.next = add; if (x) x.prev = add;\n  if (env.P.reach > 0 && e.notes.length === 1 && rnd() < 0.6) { var p = choosePitch(add, 0, env, rnd); if (p !== null) add.notes[0].pitch = p; }\n  env.left++;\n  return true;\n}\n// Takes a note out. The note before it holds on through the gap if it reached that far, unless it is an anchor.\nfunction drop(e, env) {\n  var p = e.prev, x = e.next, t = end(e);\n  if (env.left < 3 || !p) return false;\n  if (!p.held) p.notes.forEach(function (n) { var last = n.start_time + n.duration; if (last >= e.start - 0.06 && last < t) n.duration = (x ? Math.min(t, x.start) : t) - n.start_time; });\n  p.next = x; if (x) x.prev = p;\n  e.gone = true; env.left--;\n  return true;\n}\n// For the display: start, length, pitch and state (0 kept, 1 anchor, 2 moved or new, 3 what was there before). At most 120 notes.\nfunction draw_(before, all, from, span, done, free) {\n  var now = [], old = [], add = function (list, n, state) { if (now.length + old.length < 480) list.push(n[0], n[1], n[2], state); };\n  for (var e = all[0]; e; e = e.next) e.notes.forEach(function (n, k) {\n    var o = !e.fresh && before[e.index] && before[e.index][k], a = [n.start_time - from, n.duration, n.pitch], same = o ? o[2] === a[2] && Math.abs(o[0] - a[0]) < 1e-6 : !e.fresh;\n    if (o && !same) add(old, o, 3);\n    add(now, a, same ? (e.held ? 1 : 0) : 2);\n  });\n  all.forEach(function (e, i) { if (e.gone && before[i]) before[i].forEach(function (n) { add(old, n, 3); }); });\n  show(\"notes\", old.concat(now)); show(\"info\", [span, done, free]);\n}\n\n// Transport and clip positions count quarter notes, regardless of denominator.\nvar liveNum = 4, liveDen = 4;\nfunction hostNum(v) { if (v > 0) liveNum = v; }\nfunction hostDen(v) { if (v > 0) liveDen = v; }\nfunction barBeats(choice) {\n  if (choice) return [0, 4, 3, 5, 3, 3.5, 4.5, 6][choice];\n  var clip = typeof ctx !== \"undefined\" && ctx.clip || {};\n  if (clip.signature_numerator > 0 && clip.signature_denominator > 0)\n    return 4 * clip.signature_numerator / clip.signature_denominator;\n  return 4 * liveNum / liveDen;\n}\n",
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
					"id": "obj-8",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						130,
						475,
						82,
						22
					],
					"text": "context $2"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						475,
						68,
						22
					],
					"text": "notes $2"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						240,
						440,
						61,
						22
					],
					"text": "qlim 20"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1170,
						190,
						117,
						22
					],
					"text": "prepend hostNum"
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
						1170,
						40,
						103,
						22
					],
					"text": "path live_set"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						1170,
						70,
						75,
						22
					],
					"text": "live.path"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						1170,
						100,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1170,
						130,
						208,
						22
					],
					"text": "property signature_numerator"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						1170,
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
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1330,
						190,
						117,
						22
					],
					"text": "prepend hostDen"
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
						1330,
						40,
						103,
						22
					],
					"text": "path live_set"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						1330,
						70,
						75,
						22
					],
					"text": "live.path"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						1330,
						100,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1330,
						130,
						222,
						22
					],
					"text": "property signature_denominator"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						1330,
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
					"id": "obj-23",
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
						152,
						147
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Distance",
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
						4,
						64,
						66,
						15
					],
					"varname": "label_distance"
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Reach",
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
						4,
						80,
						66,
						15
					],
					"varname": "label_reach"
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Rhythm",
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
						4,
						96,
						66,
						15
					],
					"varname": "label_rhythm"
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
					"text": "Density",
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
						4,
						112,
						66,
						15
					],
					"varname": "label_density"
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
					"text": "Touch",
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
						4,
						128,
						66,
						15
					],
					"varname": "label_touch"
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
					"text": "Anchor",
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
						4,
						64,
						66,
						15
					],
					"varname": "label_anchor",
					"hidden": 1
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
					"text": "Shape",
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
						4,
						80,
						66,
						15
					],
					"varname": "label_contour",
					"hidden": 1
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
					"text": "Notes",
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
						4,
						96,
						66,
						15
					],
					"varname": "label_notes",
					"hidden": 1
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
					"text": "Build",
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
						4,
						112,
						66,
						15
					],
					"varname": "label_build",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-33",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Seed",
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
						4,
						128,
						66,
						15
					],
					"varname": "label_seed",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-34",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Meter",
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
						4,
						64,
						66,
						15
					],
					"varname": "label_meter",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						200,
						78,
						15
					],
					"varname": "distance",
					"parameter_enable": 1,
					"annotation": "Share of the free notes that change. Turning it up keeps the changes already made and adds more. 0 gives the original. Range 0 to 100 %, default 35 %.",
					"annotation_name": "Distance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						64,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Distance",
							"parameter_info": "Share of the free notes that change. Turning it up keeps the changes already made and adds more. 0 gives the original. Range 0 to 100 %, default 35 %.",
							"parameter_initial": [
								35
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Distance %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Distance",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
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
						20,
						265,
						166,
						22
					],
					"text": "prepend param distance"
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						20,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-38",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						78,
						15
					],
					"varname": "reach",
					"parameter_enable": 1,
					"annotation": "The furthest a changed note moves, in steps of the notes chosen with Notes. 0 leaves pitch alone. Range 0 to 7 steps, default 2 steps.",
					"annotation_name": "Pitch Reach",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						80,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pitch Reach",
							"parameter_info": "The furthest a changed note moves, in steps of the notes chosen with Notes. 0 leaves pitch alone. Range 0 to 7 steps, default 2 steps.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pitch Reach steps",
							"parameter_mmax": 7.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Reach",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						265,
						145,
						22
					],
					"text": "prepend param reach"
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						150,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						200,
						78,
						15
					],
					"varname": "rhythm",
					"parameter_enable": 1,
					"annotation": "Share of the changes that move, split or drop a note instead of changing its pitch. 0 leaves rhythm alone. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Rhythm",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						96,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Rhythm",
							"parameter_info": "Share of the changes that move, split or drop a note instead of changing its pitch. 0 leaves rhythm alone. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Rhythm %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Rhythm",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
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
						280,
						265,
						152,
						22
					],
					"text": "prepend param rhythm"
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						280,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						200,
						78,
						15
					],
					"varname": "density",
					"parameter_enable": 1,
					"annotation": "What rhythm changes do: above 0 they split notes into more, below 0 they drop notes, at 0 they mostly move them by one grid step. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Density",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						112,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Density",
							"parameter_info": "What rhythm changes do: above 0 they split notes into more, below 0 they drop notes, at 0 they mostly move them by one grid step. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Density %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Density",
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
					"appearance": 3,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						159,
						22
					],
					"text": "prepend param density"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						410,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-47",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						200,
						78,
						15
					],
					"varname": "touch",
					"parameter_enable": 1,
					"annotation": "How much louder or softer the changed notes get. Unchanged notes keep their velocity. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Touch",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						128,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Touch",
							"parameter_info": "How much louder or softer the changed notes get. Unchanged notes keep their velocity. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Touch %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Touch",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-48",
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
					"text": "prepend param touch"
				}
			},
			{
				"box": {
					"id": "obj-49",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						540,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-50",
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
						78,
						15
					],
					"varname": "anchor",
					"parameter_enable": 1,
					"annotation": "Notes at the start of each of these spans never change, so the part stays recognisable. If that would hold most of the notes, only the first is held. Choices: Off, 1 Bar, 2 Beats, 1 Beat. Default 1 Bar.",
					"annotation_name": "Anchor",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						64,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Anchor",
							"parameter_enum": [
								"Off",
								"1 Bar",
								"2 Beats",
								"1 Beat"
							],
							"parameter_info": "Notes at the start of each of these spans never change, so the part stays recognisable. If that would hold most of the notes, only the first is held. Choices: Off, 1 Bar, 2 Beats, 1 Beat. Default 1 Bar.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Anchor",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Anchor",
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
					],
					"hidden": 1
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
						670,
						265,
						152,
						22
					],
					"text": "prepend param anchor"
				}
			},
			{
				"box": {
					"id": "obj-52",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						670,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						800,
						200,
						78,
						15
					],
					"text": "Off",
					"varname": "contour",
					"parameter_enable": 1,
					"annotation": "When on, a melody that rose or fell between two notes still does. Repeated notes may move either way. Choices: Off, On. Default On.",
					"annotation_name": "Keep Shape",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						80,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Keep Shape",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "When on, a melody that rose or fell between two notes still does. Repeated notes may move either way. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Keep Shape",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Shape",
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
					"texton": "On",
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
					],
					"hidden": 1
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
						800,
						265,
						159,
						22
					],
					"text": "prepend param contour"
				}
			},
			{
				"box": {
					"id": "obj-55",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						800,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-56",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						78,
						15
					],
					"varname": "notes",
					"parameter_enable": 1,
					"annotation": "Pitches that changed notes may land on. Scale is Live's scale, or the note names in the clip if Live's scale is off. Clip is only the exact notes in the clip, best for drums. Choices: Scale, Clip, Any. Default Scale.",
					"annotation_name": "Notes",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						96,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Notes",
							"parameter_enum": [
								"Scale",
								"Clip",
								"Any"
							],
							"parameter_info": "Pitches that changed notes may land on. Scale is Live's scale, or the note names in the clip if Live's scale is off. Clip is only the exact notes in the clip, best for drums. Choices: Scale, Clip, Any. Default Scale.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Notes",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Notes",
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
					],
					"hidden": 1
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
						930,
						265,
						145,
						22
					],
					"text": "prepend param notes"
				}
			},
			{
				"box": {
					"id": "obj-58",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						930,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-59",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						200,
						78,
						15
					],
					"varname": "build",
					"parameter_enable": 1,
					"annotation": "At 0 the changes are spread evenly. Higher, they gather towards the end of the selection, so a loop starts as written and drifts away. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Build",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						112,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Build",
							"parameter_info": "At 0 the changes are spread evenly. Higher, they gather towards the end of the selection, so a loop starts as written and drifts away. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Build %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Build",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"hidden": 1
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
						1060,
						265,
						145,
						22
					],
					"text": "prepend param build"
				}
			},
			{
				"box": {
					"id": "obj-61",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						1060,
						245,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-62",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						290,
						78,
						15
					],
					"varname": "seed",
					"parameter_enable": 1,
					"annotation": "Picks another variation at the same distance. The same Seed always gives the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
					"annotation_name": "Seed",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						128,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Seed",
							"parameter_info": "Picks another variation at the same distance. The same Seed always gives the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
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
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.478431,
						0.827451,
						0.980392,
						1.0
					],
					"hidden": 1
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
						20,
						355,
						138,
						22
					],
					"text": "prepend param seed"
				}
			},
			{
				"box": {
					"id": "obj-64",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						20,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-65",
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
						290,
						78,
						15
					],
					"varname": "meter",
					"parameter_enable": 1,
					"annotation": "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device. Choices: Live, 4/4, 3/4, 5/4, 6/8, 7/8, 9/8, 12/8. Default Live.",
					"annotation_name": "Meter",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						64,
						78,
						15
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Meter",
							"parameter_enum": [
								"Live",
								"4/4",
								"3/4",
								"5/4",
								"6/8",
								"7/8",
								"9/8",
								"12/8"
							],
							"parameter_info": "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device. Choices: Live, 4/4, 3/4, 5/4, 6/8, 7/8, 9/8, 12/8. Default Live.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Meter",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Meter",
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
					],
					"hidden": 1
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
						150,
						355,
						145,
						22
					],
					"text": "prepend param meter"
				}
			},
			{
				"box": {
					"id": "obj-67",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						150,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-68",
					"maxclass": "live.tab",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1000,
						440,
						144,
						16
					],
					"varname": "page",
					"parameter_enable": 1,
					"annotation": "Chooses which controls are shown. It does not change the result. Choices: Change, Keep, Meter. Default Change.",
					"annotation_name": "Page",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						4,
						45,
						144,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Page",
							"parameter_enum": [
								"Change",
								"Keep",
								"Meter"
							],
							"parameter_info": "Chooses which controls are shown. It does not change the result. Choices: Change, Keep, Meter. Default Change.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_invisible": 2,
							"parameter_linknames": 0,
							"parameter_longname": "Page",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Page",
							"parameter_type": 2,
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
					"textoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"num_lines_patching": 1,
					"num_lines_presentation": 1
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
						1000,
						480,
						96,
						22
					],
					"text": "prepend page"
				}
			},
			{
				"box": {
					"id": "obj-70",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1000,
						520,
						420,
						120
					],
					"code": "// Mutation, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\ninlets = 1; outlets = 0;\nvar PAGES = [[\"distance\", \"label_distance\", \"reach\", \"label_reach\", \"rhythm\", \"label_rhythm\", \"density\", \"label_density\", \"touch\", \"label_touch\"], [\"anchor\", \"label_anchor\", \"contour\", \"label_contour\", \"notes\", \"label_notes\", \"build\", \"label_build\", \"seed\", \"label_seed\"], [\"meter\", \"label_meter\"]];\nfunction page(n) {\n  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {\n    var o = this.patcher.getnamed(PAGES[i][j]); if (o) o.hidden = i === n ? 0 : 1;\n  }\n}\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 0
					},
					"varname": "pager"
				}
			},
			{
				"box": {
					"id": "obj-71",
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
					"id": "obj-72",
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
					"id": "obj-73",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						130,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-74",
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
					"id": "obj-75",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						190,
						173,
						22
					],
					"text": "bordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-76",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						220,
						208,
						22
					],
					"text": "focusbordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-77",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						250,
						187,
						22
					],
					"text": "activebgcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-78",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						215,
						22
					],
					"text": "activeslidercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-79",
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
					"id": "obj-80",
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
					"id": "obj-81",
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
					"text": "activetextcolor $1 $2 $3 $4"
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
						400,
						201,
						22
					],
					"text": "activebgoncolor $1 $2 $3 $4"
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
						430,
						215,
						22
					],
					"text": "activetextoncolor $1 $2 $3 $4"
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
						460,
						173,
						22
					],
					"text": "textoncolor $1 $2 $3 $4"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-5",
						1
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
						"obj-7",
						0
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
						"obj-7",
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
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-7",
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
						"obj-2",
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
						"obj-14",
						1
					],
					"destination": [
						"obj-16",
						1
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
						"obj-7",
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
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						1
					],
					"destination": [
						"obj-22",
						1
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
						"obj-7",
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
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						1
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
						"obj-37",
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
						"obj-36",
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
						"obj-38",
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
						1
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
						"obj-40",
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
						"obj-39",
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
						"obj-39",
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
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-43",
						1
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
						"obj-43",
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
						"obj-42",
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
						"obj-44",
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
						1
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
						"obj-46",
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
						"obj-45",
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
						"obj-45",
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
						"obj-47",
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
						1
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
						"obj-49",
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
						"obj-48",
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
						"obj-48",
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
						"obj-52",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						1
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
						"obj-52",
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
						"obj-51",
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
						"obj-53",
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
						1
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
						"obj-55",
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
						"obj-54",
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
						"obj-56",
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
						1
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
						"obj-58",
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
						"obj-57",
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
						"obj-59",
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
						1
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
						"obj-61",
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
						"obj-60",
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
						"obj-62",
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
						1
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
						"obj-64",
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
						"obj-63",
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
						"obj-65",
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
						1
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
						"obj-67",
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
						"obj-66",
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
						"obj-70",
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
						"obj-4",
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
						"obj-23",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						4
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
						"obj-24",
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
						"obj-25",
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
						"obj-26",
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
						"obj-27",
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
						"obj-28",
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
						"obj-29",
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
						"obj-30",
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
						"obj-31",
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
						"obj-32",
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
						"obj-33",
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
						"obj-34",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						2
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
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						1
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
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						5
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
						"obj-35",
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
						"obj-38",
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
						"obj-38",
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
						"obj-38",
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
						"obj-38",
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
						"obj-38",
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
						"obj-41",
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
						"obj-41",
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
						"obj-41",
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
						"obj-41",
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
						"obj-41",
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
						"obj-44",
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
						"obj-44",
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
						"obj-44",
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
						"obj-44",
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
						"obj-44",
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
						"obj-47",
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
						"obj-47",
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
						"obj-47",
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
						"obj-47",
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
						"obj-47",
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
						"obj-50",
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
						"obj-50",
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
						"obj-50",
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
						"obj-50",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						5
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
						"obj-50",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-50",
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
						"obj-53",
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
						"obj-53",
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
						"obj-53",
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
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						5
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
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-53",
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
						"obj-56",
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
						"obj-56",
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
						"obj-56",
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
						"obj-56",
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
						"obj-56",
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
						"obj-56",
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
						"obj-59",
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
						"obj-59",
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
						"obj-59",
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
						"obj-59",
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
						"obj-59",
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
						"obj-62",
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
						"obj-62",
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
						"obj-62",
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
						"obj-62",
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
						"obj-62",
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
						"obj-65",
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
						"obj-65",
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
						"obj-65",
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
						"obj-65",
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
						"obj-65",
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
						"obj-65",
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
						"obj-68",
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
						"obj-68",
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
						"obj-68",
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
						"obj-68",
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
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						3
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
						"obj-68",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-35": [
				"Distance %",
				"Distance",
				0
			],
			"obj-38": [
				"Pitch Reach steps",
				"Reach",
				0
			],
			"obj-41": [
				"Rhythm %",
				"Rhythm",
				0
			],
			"obj-44": [
				"Density %",
				"Density",
				0
			],
			"obj-47": [
				"Touch %",
				"Touch",
				0
			],
			"obj-50": [
				"Anchor",
				"Anchor",
				0
			],
			"obj-53": [
				"Keep Shape",
				"Shape",
				0
			],
			"obj-56": [
				"Notes",
				"Notes",
				0
			],
			"obj-59": [
				"Build %",
				"Build",
				0
			],
			"obj-62": [
				"Seed",
				"Seed",
				0
			],
			"obj-65": [
				"Meter",
				"Meter",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Distance %",
						"Pitch Reach steps",
						"Rhythm %",
						"Density %",
						"Touch %",
						"Anchor",
						"Build %",
						"Seed"
					],
					"buttons": [
						"-",
						"Keep Shape",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"1": {
					"index": 1,
					"name": "Keep",
					"parameters": [
						"Anchor",
						"Keep Shape",
						"Notes",
						"Build %",
						"Seed",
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
						"Meter",
						"-",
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
			"amxdtype": 1851880564,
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
