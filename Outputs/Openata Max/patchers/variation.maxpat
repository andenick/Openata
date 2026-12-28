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
		"description": "Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies. Each mode remembers its own settings.",
		"digest": "Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies. Each mode remembers its own settings.",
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
					"text": "Openata Variation, Common Tone. Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies. Each mode remembers its own settings. MIT OR Apache-2.0."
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
					"filename": "ct-mutate-display-0c05836c.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-mutate-display-0c05836c.js",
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
					"code": "// Openata Variation, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"mode\": 0, \"a_distance\": 35, \"a_reach\": 2, \"a_rhythm\": 30, \"a_density\": 0, \"a_touch\": 25, \"a_anchor\": 1, \"a_contour\": 1, \"a_notes\": 0, \"a_build\": 0, \"a_seed\": 1, \"b_novelty\": 40, \"b_memory\": 3, \"b_copies\": 4, \"b_keep\": 0, \"b_density\": 0, \"b_phrase\": 1, \"b_ending\": 1, \"b_seed\": 1, \"b_link\": 50, \"b_range\": 2, \"a_meter\": 0, \"b_meter\": 0};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\nvar GENERATOR = false;\n// MIDI Tool prelude. The device defines run(notes, ctx, P): a pure function that returns the notes to write.\n// The whole answer happens inside the notes() call, because Live refuses a late or missing reply.\ninlets = 1; outlets = 2;\nvar ctx = {}, reply = new Dict();\nfunction readDict(name) { return JSON.parse(new Dict(name).stringify()); }\nfunction context(name) { ctx = readDict(name); }\nfunction notes(name) {\n  if (!notesClip(ctx.midi_clip_type) || (ctx.clip && !notesClip(ctx.clip.midi_clip_type))) {\n    // Exactly one synchronous reply, even on a generator. Do not tidy or replace these notes.\n    outlet(0, \"dictionary\", name);\n    return;\n  }\n\n  var given = [].concat(readDict(name).notes || []), result;\n  try { result = run(given.map(copy), withDefaults(ctx), P); }\n  catch (e) { error(\"Common Tone: \" + e + \"\\n\"); result = GENERATOR ? [] : given; }\n  reply.parse(JSON.stringify({ notes: tidy(result) }));\n  outlet(0, \"dictionary\", reply.name);\n}\nfunction show(name, list) { outlet(1, [\"show\", name].concat(list)); }\nfunction copy(n) { var r = {}, k; for (k in n) r[k] = n[k]; return r; }\n// Live leaves parts of the context out in some versions, so fill the gaps.\nfunction withDefaults(c) {\n  var clip = c.clip || {}, grid = c.grid || {}, scale = c.scale || {}, start = clip.time_selection_start || 0;\n  return {\n    start: start, end: clip.time_selection_end > start ? clip.time_selection_end : start + 4,\n    grid: grid.interval > 0 ? grid.interval : 0.25, seed: fold(c.seed || 0),\n    scaleOn: !!scale.scale_mode, root: scale.root_note || 0, intervals: [].concat(scale.scale_intervals || [0, 2, 4, 5, 7, 9, 11]),\n    scaleName: scale.scale_name || \"\"\n  };\n}\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\n// Live rejects the whole reply if one note is malformed. Drop what cannot be a note, clamp the rest.\nfunction tidy(list) {\n  var out = [], seen = {}, i, n;\n  for (i = 0; i < list.length; i++) {\n    n = list[i];\n    if (!isFinite(n.pitch) || !isFinite(n.start_time) || !isFinite(n.duration) || n.pitch < 0 || n.pitch > 127) continue;\n    n.pitch = Math.round(n.pitch); n.duration = Math.max(1 / 256, n.duration);\n    n.velocity = limit(isFinite(n.velocity) ? n.velocity : 100, 1, 127);\n    if (n.probability !== undefined) n.probability = limit(n.probability, 0, 1);\n    if (n.velocity_deviation !== undefined) n.velocity_deviation = limit(n.velocity_deviation, -127, 127);\n    if (n.note_id !== undefined) { if (seen[n.note_id]) delete n.note_id; else seen[n.note_id] = true; }\n    out.push(n);\n  }\n  return out;\n}\n// A whole number of any size as 32 bits, in which every digit still counts. Below 2^32 nothing changes. How large Live's own seeds get is not documented.\nfunction fold(v) { return (v % 4294967296 ^ Math.floor(v / 4294967296)) >>> 0; }\n// Repeatable random numbers from 0 to 1. Never use Math.random: the result must only change when the user acts.\n// The product is taken in two halves, because in one piece it would lose its low digits, and neighbouring large seeds would all give the same numbers.\nfunction random(seed) {\n  var u = fold(seed + 1), s = ((u & 65535) * 2654435761 + (u >>> 16) * 31153 % 65536 * 65536) >>> 0 || 1, i;\n  function next() { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }\n  for (i = 0; i < 4; i++) next();\n  return next;\n}\n// Nearest pitch in Live's current scale; ties go down.\nfunction toScale(pitch, c) {\n  if (!c.scaleOn) return pitch;\n  for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (c.intervals.indexOf((((pitch + s * d - c.root) % 12) + 12) % 12) >= 0) return pitch + s * d;\n  return pitch;\n}\nvar engine_a = (function () {\n  var P = {\"distance\": 35, \"reach\": 2, \"rhythm\": 30, \"density\": 0, \"touch\": 25, \"anchor\": 1, \"contour\": 1, \"notes\": 0, \"build\": 0, \"seed\": 1, \"meter\": 0};\n  function show(name, list) { outlet(1, [\"show\", \"a_\" + name].concat(list)); }\n  // Source: devices/mutate/logic.js\n  // Ends each note before the same pitch starts again.\n  function lift(notes) {\n    var next = {}, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });\n    for (var i = 0; i < late.length; i++) {\n      var n = late[i], s = next[n.pitch];\n      if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);\n      next[n.pitch] = n.start_time;\n    }\n  }\n  // Variation as a walk: notes are ranked once per Seed, and Distance says how many steps of the walk are taken. Every step sees\n  // the result of the steps before it, so a larger Distance always contains the smaller one.\n  // Ranking: weighted sampling without replacement with exponential keys, Efraimidis and Spirakis, \"Weighted random sampling\n  // with a reservoir\", Information Processing Letters 97 (2006). Keeping the contour while changing the intervals follows\n  // W. J. Dowling, \"Scale and contour\", Psychological Review 85 (1978): listeners recognise a melody by its ups and downs.\n  var ANCHOR = [0, 4, 2, 1], TOGETHER = 1 / 64, SHORTEST = 0.125;\n\n  function run(notes, ctx, P) {\n    var line = events(notes, P), all = line.slice(), free = line.filter(function (e) { return !e.held; });\n    var seed = (P.seed || ctx.seed) % 1024, order = random(seed * 3001 + 3000), from = ctx.start, span = Math.max(1e-9, ctx.end - from);\n    if (line.length) span = Math.max(span, line[line.length - 1].start - from);\n    var env = { P: P, ctx: ctx, step: limit(ctx.grid, SHORTEST, 1), allowed: material(all, ctx, P), left: line.length };\n    var view = all.slice(0, 96).map(function (e) { return e.notes.map(function (n) { return [n.start_time - from, n.duration, n.pitch]; }); });\n    free.forEach(function (e) {\n      var x = limit((e.start - from) / span, 0, 1);\n      e.key = -Math.log(1 - order()) / Math.exp(12 * P.build / 100 * (x - 1));\n    });\n    free.sort(function (a, b) { return a.key - b.key || a.start - b.start; });\n    var want = Math.round(P.distance / 100 * free.length), done = 0;\n    for (var i = 0; i < free.length && done < want; i++) if (mutate(free[i], env, random(seed * 3001 + free[i].index % 3000))) done++;\n\n    var out = notes.filter(function (n) { return n.mute; }), e = all[0];                              // the first event never goes away\n    for (; e; e = e.next) out = push(out, e.notes);\n    if (done) lift(out);\n    draw_(view, all, from, span, done, free.length);\n    return out;\n  }\n  function push(list, more) { for (var i = 0; i < more.length; i++) list.push(more[i]); return list; }\n\n  // Notes that start together change together. Muted notes are left out and returned as they are.\n  function events(notes, P) {\n    var list = [], every = P.anchor === 1 ? barBeats(P.meter) : ANCHOR[P.anchor], e = null;\n    notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {\n      if (e && n.start_time - e.start < TOGETHER) return e.notes.push(n);\n      var t = n.start_time, p = e;\n      e = { notes: [n], start: t, index: list.length, prev: p, next: null, held: every > 0 && Math.abs(t / every - Math.round(t / every)) * every < 0.07 };\n      if (p) p.next = e;\n      list.push(e);\n    });\n    // Whole-bar chords would leave nothing to change, so then only the first event is held.\n    if (list.filter(function (e) { return !e.held; }).length * 3 < list.length) list.forEach(function (e, i) { e.held = i === 0; });\n    list.forEach(function (e) { e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); });\n    return list;\n  }\n  // The ladder of pitches that a changed note may land on, up to a fourth outside the clip's own range.\n  function material(all, ctx, P) {\n    var low = 127, high = 0, exact = {}, names = {}, out = [], p;\n    all.forEach(function (e) { e.notes.forEach(function (n) { low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); exact[n.pitch] = names[n.pitch % 12] = 1; }); });\n    for (p = Math.max(0, low - 5); p <= Math.min(127, high + 5); p++)\n      if (P.notes === 2 || (P.notes === 1 ? exact[p] === 1 && p >= low : ctx.scaleOn ? toScale(p, ctx) === p : names[p % 12])) out.push(p);\n    return out;\n  }\n\n  // One step of the walk. True if anything changed.\n  function mutate(e, env, rnd) {\n    var P = env.P, rhythmFirst = rnd() * 100 < P.rhythm, can = function (rhythm) { return rhythm ? P.rhythm > 0 && rhythmChange(e, env, rnd) : P.reach > 0 && pitchChange(e, env, rnd); };\n    var hit = can(rhythmFirst) || can(!rhythmFirst), by = (rnd() < 0.5 ? -1 : 1) * (0.4 + 0.6 * rnd()) * 0.5 * P.touch;\n    if (P.touch > 0) e.notes.forEach(function (n) {\n      var v = limit(n.velocity + by, 1, 127); if (v === n.velocity) v = limit(n.velocity - by, 1, 127);\n      n.velocity = v; hit = true;\n    });\n    if (hit) e.changed = true;\n    return hit;\n  }\n  function sign(x) { return x > 0 ? 1 : x < 0 ? -1 : 0; }\n  // The note `d` places up or down the ladder, also for a pitch that is not on it.\n  function step(list, pitch, d) {\n    var i = 0;\n    while (i < list.length && list[i] < pitch) i++;\n    return list[i === list.length || list[i] !== pitch ? (d > 0 ? i + d - 1 : i + d) : i + d];\n  }\n  function pitchChange(e, env, rnd) {\n    var size = e.notes.length, turn = Math.floor(rnd() * size);\n    for (var k = 0; k < size; k++) {\n      var i = (turn + k) % size, p = choosePitch(e, i, env, rnd);\n      if (p !== null) { e.notes[i].pitch = p; return true; }\n    }\n    return false;\n  }\n  // Small moves are likelier than large ones. A chord never crosses itself.\n  function choosePitch(e, i, env, rnd) {\n    var n = e.notes[i], options = [], total = 0, reach = env.P.reach;\n    for (var d = -reach; d <= reach; d++) {\n      var p = d && step(env.allowed, n.pitch, d);\n      if (!d || p === undefined) continue;\n      if (i > 0 && p <= e.notes[i - 1].pitch || i < e.notes.length - 1 && p >= e.notes[i + 1].pitch) continue;\n      if (env.P.contour && !(sameShape(e, i, p, e.prev) && sameShape(e, i, p, e.next)) || busy(e, n, p)) continue;\n      total += 1 / Math.abs(d); options.push([p, total]);\n    }\n    for (var r = rnd() * total, j = 0; j < options.length; j++) if (r < options[j][1]) return options[j][0];\n    return null;\n  }\n  // Compares with the note in the same place, counted from the top, of the chord before or after.\n  function sameShape(e, i, p, other) {\n    if (!other) return true;\n    var o = other.notes[Math.max(0, other.notes.length - e.notes.length + i)].pitch, was = sign(e.notes[i].pitch - o);\n    return !was || sign(p - o) === was;\n  }\n  // Would this pitch run into another note of the same pitch?\n  function busy(e, n, p) {\n    var o, k, same = function (x) { return x.notes.some(function (m) { return m.pitch === p && m.start_time < n.start_time + n.duration - 1e-9 && m.start_time + m.duration > n.start_time + 1e-9; }); };\n    for (o = e.next; o && o.start < n.start_time + n.duration; o = o.next) if (same(o)) return true;\n    for (o = e.prev, k = 0; o && k < 32; o = o.prev, k++) if (same(o)) return true;\n    return false;\n  }\n\n  function rhythmChange(e, env, rnd) {\n    var d = env.P.density / 100, ways = [[(1 - Math.abs(d)) * 1.5, move], [(1 + d) / 2, split], [(1 - d) / 2, drop]];\n    while (ways.length) {\n      var total = ways.reduce(function (s, w) { return s + w[0]; }, 0), r = rnd() * total, i = 0;\n      if (total <= 0) return false;\n      while (i < ways.length - 1 && r >= ways[i][0]) r -= ways[i++][0];\n      if (ways[i][0] > 0 && ways[i][1](e, env, rnd)) return true;\n      ways.splice(i, 1);\n    }\n    return false;\n  }\n  function end(e) { return e.notes.reduce(function (m, n) { return Math.max(m, n.start_time + n.duration); }, 0); }\n  // Cuts notes that would now run into time `t`, if they did not do so before (`was` is the old limit).\n  function cut(e, t, was) { e.notes.forEach(function (n) { var x = n.start_time + n.duration; if (x > t && x <= was + 1e-6) n.duration = t - n.start_time; }); }\n\n  function move(e, env, rnd) {\n    var dir = rnd() < 0.5 ? -1 : 1;\n    return shift(e, env, dir) || shift(e, env, -dir);\n  }\n  function shift(e, env, dir) {\n    var by = dir * env.step, t = e.start + by, was = e.start, p = e.prev, x = e.next, room = env.step / 2 - 1e-6;\n    if (t < env.ctx.start - 1e-9 || p && t - p.start < room || (x ? x.start - t < room : t > Math.max(env.ctx.end, end(e)) - room)) return false;\n    if (p && dir < 0 && p.held && end(p) > t + 1e-6) return false;\n    if (p && dir < 0) cut(p, t, was);\n    if (e.notes.some(function (n) { return busy(e, { start_time: n.start_time + by, duration: SHORTEST }, n.pitch); })) return false;\n    var stop = x ? x.start : Math.max(env.ctx.end, end(e));\n    e.notes.forEach(function (n) { var close = n.start_time + n.duration <= stop + 1e-6; n.start_time += by; if (close) n.duration = Math.min(n.duration, stop - n.start_time); });\n    e.start = t;\n    return true;\n  }\n  // Adds a second note, on the next grid step if there is room, else halfway to the next note.\n  function split(e, env, rnd) {\n    var x = e.next, stop = x ? x.start : Math.max(env.ctx.end, end(e)), gap = stop - e.start, at = gap >= env.step * 1.5 ? env.step : gap / 2;\n    if (at < SHORTEST - 1e-6) return false;\n    var t = e.start + at, add = { start: t, index: e.index, prev: e, next: x, changed: true, fresh: true };\n    add.notes = e.notes.map(function (n) {\n      var c = copy(n), last = n.start_time + n.duration;\n      delete c.note_id;\n      c.start_time = n.start_time + at; c.duration = Math.max(SHORTEST / 2, last <= t + 1e-6 ? Math.min(n.duration, stop - t) : last - c.start_time); c.velocity = limit(n.velocity * 0.8, 1, 127);\n      n.duration = Math.min(n.duration, at);\n      return c;\n    });\n    e.next = add; if (x) x.prev = add;\n    if (env.P.reach > 0 && e.notes.length === 1 && rnd() < 0.6) { var p = choosePitch(add, 0, env, rnd); if (p !== null) add.notes[0].pitch = p; }\n    env.left++;\n    return true;\n  }\n  // Takes a note out. The note before it holds on through the gap if it reached that far, unless it is an anchor.\n  function drop(e, env) {\n    var p = e.prev, x = e.next, t = end(e);\n    if (env.left < 3 || !p) return false;\n    if (!p.held) p.notes.forEach(function (n) { var last = n.start_time + n.duration; if (last >= e.start - 0.06 && last < t) n.duration = (x ? Math.min(t, x.start) : t) - n.start_time; });\n    p.next = x; if (x) x.prev = p;\n    e.gone = true; env.left--;\n    return true;\n  }\n  // For the display: start, length, pitch and state (0 kept, 1 anchor, 2 moved or new, 3 what was there before). At most 120 notes.\n  function draw_(before, all, from, span, done, free) {\n    var now = [], old = [], add = function (list, n, state) { if (now.length + old.length < 480) list.push(n[0], n[1], n[2], state); };\n    for (var e = all[0]; e; e = e.next) e.notes.forEach(function (n, k) {\n      var o = !e.fresh && before[e.index] && before[e.index][k], a = [n.start_time - from, n.duration, n.pitch], same = o ? o[2] === a[2] && Math.abs(o[0] - a[0]) < 1e-6 : !e.fresh;\n      if (o && !same) add(old, o, 3);\n      add(now, a, same ? (e.held ? 1 : 0) : 2);\n    });\n    all.forEach(function (e, i) { if (e.gone && before[i]) before[i].forEach(function (n) { add(old, n, 3); }); });\n    show(\"notes\", old.concat(now)); show(\"info\", [span, done, free]);\n  }\n  return { set: function (k, v) { P[k] = v; }, play: function (notes, ctx) { return run(notes, ctx, P); } };\n})();\nvar engine_b = (function () {\n  var P = {\"novelty\": 40, \"memory\": 3, \"copies\": 4, \"keep\": 0, \"density\": 0, \"phrase\": 1, \"ending\": 1, \"seed\": 1, \"link\": 50, \"range\": 2, \"meter\": 0};\n  function show(name, list) { outlet(1, [\"show\", \"b_\" + name].concat(list)); }\n  // Source: devices/learner/logic.js\n  // A Markov model of variable order. The next note is guessed from the longest remembered context, and each context passes part of\n  // the probability down to the next shorter one: \"escape method C\" of A. Moffat, \"Implementing the PPM data compression scheme\",\n  // IEEE Trans. Communications 38 (1990), after J. Cleary and I. Witten (1984). Pitch and rhythm are separate viewpoints that know the\n  // place in the bar: D. Conklin and I. Witten, \"Multiple viewpoint systems for music prediction\", J. New Music Research 24 (1995).\n  // Below all contexts lies a preference for small steps. The bound on literal quotation is the idea of A. Papadopoulos, P. Roy and\n  // F. Pachet, \"Avoiding plagiarism in Markov sequence generation\", AAAI 2014, done here step by step instead of with an automaton.\n  var TICKS = 24, MOST = 4000;                                 // ticks per beat: 1/32 notes and 1/16 triplets both fall on whole ticks\n\n  function run(notes, ctx, P) {\n    var src = listen(notes, ctx), rnd = random((P.seed || ctx.seed) % 1024);\n    if (!src) { show(\"info\", [0, 0]); return notes; }\n    var from = ctx.start, to = Math.max(ctx.end, Math.ceil(src.list[src.n - 1].at / TICKS + 1e-6));\n    var cut = P.keep ? from + Math.round((to - from) * P.keep / 100 * (to - from < 4 ? 4 : 1)) / (to - from < 4 ? 4 : 1) : from;\n    var first = src.list.filter(function (e) { return e.at >= cut * TICKS - 1; })[0];\n    var out = src.list.filter(function (e) { return e.at < cut * TICKS - 1; }).map(function (e) { return { at: e.at, token: e.token, kept: true }; }), kept = out.length;\n    var longest = cut < to - 1e-6 ? write(out, src, first ? first.at : Math.round(cut * TICKS), Math.round(to * TICKS), P, ctx, rnd) : 0;\n    picture(src, out, kept, longest);\n    return play(out.slice(kept), src, from, to, notes.filter(function (n) { return n.mute || snap(n.start_time) < cut * TICKS - 1; }), rnd);\n  }\n\n  // ---------------------------------------------------------------- what the clip says\n  // The nearest 1/32 or 1/16-triplet place. How far off it was played is kept, and given back when the note is written.\n  function snap(t) { var a = Math.round(t * 8) / 8, b = Math.round(t * 6) / 6; return Math.round((Math.abs(t - a) <= Math.abs(t - b) + 1e-9 ? a : b) * TICKS); }\n  function listen(notes, ctx) {\n    var list = [], names = {}, low = 127, high = 0, single = true, apart = true, last = 0, i;\n    notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {\n      var e = list[list.length - 1], at = snap(n.start_time);\n      if (e && e.at === at) { if (e.pitches.indexOf(n.pitch) < 0) { e.notes.push(n); e.pitches.push(n.pitch); } } else list.push({ at: at, notes: [n], pitches: [n.pitch] });\n      low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); last = Math.max(last, n.start_time + n.duration);\n      names[n.pitch % 12] = (names[n.pitch % 12] || 0) + n.duration;\n    });\n    if (list.length < 2) return null;\n    // Where is home? The note names that last longest, with extra weight for the first note and some for the last.\n    var all = 0, name; for (name in names) all += names[name];\n    names[list[0].pitches[0] % 12] += all / 4; names[list[list.length - 1].pitches[0] % 12] += all / 8;\n    // The clip is heard as a loop, so its last note leads to its first. This matters most in short clips.\n    var body = Math.max(last, list[list.length - 1].at / TICKS + 0.01) - ctx.start, loop = body <= 1.05 ? 1 : body <= 2.05 ? 2 : Math.ceil((body - 0.05) / barBeats(P.meter)) * barBeats(P.meter);\n    list.forEach(function (e, i) {\n      e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); e.pitches.sort(function (a, b) { return a - b; });\n      e.token = e.pitches.join(); e.beat = mod(e.at, TICKS); e.bar = mod(e.at, barBeats(P.meter) * TICKS);\n      e.gap = i + 1 < list.length ? list[i + 1].at - e.at : Math.max(3, Math.round((ctx.start + loop) * TICKS) + list[0].at - Math.round(ctx.start * TICKS) - e.at);\n      if (e.pitches.length > 1) single = false;\n      if (i + 1 < list.length) e.notes.forEach(function (n) { if (n.start_time + n.duration > list[i + 1].notes[0].start_time + 0.06) apart = false; });\n    });\n    return { list: list, n: list.length, low: low, high: high, names: names, single: single, apart: apart };\n  }\n  function mod(a, b) { return ((a % b) + b) % b; }\n\n  // ---------------------------------------------------------------- the model\n  function build(src, P, ctx) {\n    var m = { after: {}, gaps: {}, places: {}, options: [], index: {}, prior: {}, base: {}, rhythm: {} }, list = src.list, n = src.n, i, k, p;\n    var option = function (token, pitches) { if (m.index[token] === undefined) { m.index[token] = m.options.length; m.options.push(pitches); } };\n    var file = function (table, key, i) { (table[key] = table[key] || []).push(i); };\n    src.positions = [];\n    for (i = 0; i < n; i++) {\n      var e = list[i], key = \"\", before = list[(i + n - 1) % n].gap;\n      option(e.token, e.pitches); e.option = m.index[e.token]; file(src.positions, e.option, i);\n      for (k = 1; k <= P.memory; k++) { key = list[(i + k * n - k) % n].token + \"|\" + key; file(m.after, key, i); }\n      file(m.gaps, \"\", i);\n      file(m.gaps, \"b\" + e.beat, i); file(m.gaps, \"bg\" + e.beat + \"_\" + before, i);\n      file(m.gaps, \"m\" + e.bar, i); file(m.gaps, \"mg\" + e.bar + \"_\" + before, i);\n      m.places[e.beat] = true;\n    }\n    // A line of single notes may also use notes that the clip does not have. Chords and drums keep to what they heard.\n    if (src.single) for (p = Math.max(0, src.low - P.range); p <= Math.min(127, src.high + P.range); p++) if (ctx.scaleOn ? toScale(p, ctx) === p : src.names[p % 12]) option(String(p), [p]);\n    m.counts = []; m.seen = {}; m.steps = []; m.usual = [];\n    list.forEach(function (e) { if (m.seen[e.gap] === undefined) { m.seen[e.gap] = m.steps.length; m.steps.push(e.gap); m.usual.push(0); } m.usual[m.seen[e.gap]] += 1 / n; });\n    return m;\n  }\n  // Adds one context's counts to a distribution. Novelty bends the share that is passed down. Method C counts how many different\n  // notes followed; because ours are weighted by place, we take their effective number, 1 / sum of squared shares.\n  function blend(p, counts, total, seen, bend) {\n    var squared = 0, i;\n    for (i = 0; i < counts.length; i++) squared += counts[i] * counts[i];\n    var kinds = total * total / squared, escape = Math.pow(kinds / (seen + kinds), bend);\n    for (i = 0; i < p.length; i++) p[i] = escape * p[i] + (1 - escape) * counts[i] / total;\n  }\n  function even(p) { var s = p.reduce(function (a, b) { return a + b; }, 0) || 1; return p.map(function (v) { return v / s; }); }\n  function pick(p, rnd) {\n    var r = rnd() * p.reduce(function (a, b) { return a + b; }, 0), i;\n    for (i = 0; i < p.length; i++) if (p[i] > 0 && (r -= p[i]) <= 0) return i;\n    for (i = p.length - 1; i >= 0; i--) if (p[i] > 0) return i;\n    return -1;\n  }\n  function pitchOdds(m, src, past, at, P, bend) {\n    var prev = past.length ? m.options[m.index[past[past.length - 1]]] : null, top = prev && prev[prev.length - 1], link = P.link / 100, beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), key = \"\", k, i;\n    if (!m.prior[top]) m.prior[top] = even(m.options.map(function (o) { var d = top === null ? 0 : Math.abs(o[o.length - 1] - top); return d ? Math.exp(-d / 4) : 0.4; }));\n    var p = m.prior[top].slice();\n    for (k = 0; k <= P.memory && k <= past.length; k++) {\n      if (k) key = past[past.length - k] + \"|\" + key;\n      // The counts without a preceding note depend only on the place in the bar.\n      var base = m.base[bar];\n      if (!k && base) { blend(p, base.counts, base.total, base.seen, bend); continue; }\n      var list = k ? m.after[key] : m.gaps[\"\"], total = 0, there = 0;\n      if (!list) break;\n      var counts = k ? m.counts : [];\n      for (i = 0; i < p.length; i++) counts[i] = 0;\n      for (i = 0; i < list.length; i++) {\n        var e = src.list[list[i]], fit = (e.beat === beat ? 0.4 : 0) + (e.bar === bar ? 0.6 : 0), w = 1 + link * (10 * fit - 0.8), o = e.option;\n        counts[o] += w; total += w; there += fit;\n      }\n      // A context that was heard elsewhere in the bar says less, by as much as Link asks.\n      var seen = list.length * (1 - 0.9 * link) + 0.9 * link * there;\n      if (!k) m.base[bar] = { counts: counts, total: total, seen: seen };\n      blend(p, counts, total, seen, bend);\n    }\n    return p;\n  }\n  function gapOdds(m, src, at, before, P, bend) {\n    var beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), seen = m.seen, gaps = m.steps, last = m.rhythm[bar];\n    if (last && last.before === before) return last;\n    var p = m.usual.slice();\n    [\"b\" + beat, \"bg\" + beat + \"_\" + before, \"m\" + bar, \"mg\" + bar + \"_\" + before].forEach(function (key) {\n      var list = m.gaps[key], counts;\n      if (!list) return;\n      counts = gaps.map(function () { return 0; });\n      list.forEach(function (i) { counts[seen[src.list[i].gap]]++; });\n      blend(p, counts, list.length, list.length, bend);\n    });\n    // Density tilts towards short or long steps. Landing where the clip never plays is unlikely.\n    return m.rhythm[bar] = { before: before, gaps: gaps, p: p.map(function (v, i) { return v * Math.pow(gaps[i] / TICKS, -P.density / 100 * 2) * (m.places[mod(at + gaps[i], TICKS)] ? 1 : 0.05); }) };\n  }\n\n  // ---------------------------------------------------------------- writing\n  // Only positions with the same pitch or chord can end a matching run. Alternate two rows and clear only the entries used last time.\n  function runs(src) { return { lengths: src.list.map(function () { return 0; }), positions: [], longest: 0 }; }\n  function follow_(src, run_, gap, option, next) {\n    var i, j, prev, n;\n    for (i = 0; i < next.positions.length; i++) next.lengths[next.positions[i]] = 0;\n    next.positions = src.positions[option] || []; next.longest = 0;\n    for (i = 0; i < next.positions.length; i++) {\n      j = next.positions[i]; prev = j ? j - 1 : src.n - 1;\n      n = 1 + (gap === src.list[prev].gap ? run_.lengths[prev] : 0);\n      next.lengths[j] = n;\n      if (n > next.longest) next.longest = n;\n    }\n  }\n  // Options that would make a run longer than the limit.\n  function barred(src, run_, gap, limit_) {\n    var out = {}, j;\n    if (run_.longest < limit_) return out;\n    for (var i = 0; i < run_.positions.length; i++) {\n      j = run_.positions[i];\n      if (run_.lengths[j] >= limit_ && src.list[j].gap === gap) out[src.list[(j + 1) % src.n].option] = true;\n    }\n    return out;\n  }\n  function write(out, src, start, stop, P, ctx, rnd) {\n    var m = build(src, P, ctx), bend = Math.pow(2, 1 - P.novelty / 25), run_ = runs(src), most = 0, kept = out.length, form = [0, 4, 8, 16][P.phrase] * TICKS, origin = Math.round(ctx.start * TICKS);\n    var past = (kept ? out : src.list).slice(-P.memory).map(function (e) { return e.token; }), at = start, gap = kept ? start - out[kept - 1].at : 0, before = src.list[src.n - 1].gap, forced = null, older = 0, back = runs(src);\n    while (at < stop && out.length < MOST) {\n      var bar = barred(src, run_, gap, P.copies), option = forced && !bar[m.index[forced]] ? m.index[forced] : -1;\n      if (option < 0) {\n        var p = pitchOdds(m, src, past, at, P, bend), any = p.map(function (v, i) { return bar[i] ? 0 : v; }), i = pick(any, rnd);\n        if (i < 0) {\n          // Every note here would extend a copy, as in a line on one pitch: rest once instead.\n          if (out.length > kept && at + gap < stop) { at += gap; gap *= 2; forced = null; continue; }\n          i = pick(p, rnd);\n        }\n        option = i;\n      }\n      var token = m.options[option].join();\n      out.push({ at: at, token: token, option: option, gap: gap });\n      if (run_.longest > most) most = run_.longest;\n      follow_(src, run_, gap, option, back);\n      var swap = back; back = run_; run_ = swap;\n      past.push(token); if (past.length > P.memory) past.shift();\n      // The next time: from the phrase before, if this phrase repeats it, or from the model.\n      forced = null;\n      var next = 0, phrase = form && Math.floor((at - origin) / form);\n      if (form && (phrase % 2 || mod(at - origin, form) + TICKS >= form)) {\n        while (older < out.length && out[older].at + form <= at) older++;\n        var o = out[older], t = o && o.at + form;\n        if (o && Math.floor((t - origin) / form) % 2 && mod(t - origin, form) < form / 2 && older < out.length - 1) { next = t - at; forced = o.token; }\n      }\n      if (!next) { var g = gapOdds(m, src, at, before, P, bend); next = g.gaps[pick(g.p, rnd)]; }\n      before = gap = next; at += next;\n    }\n    // Home can change the last note. Only its row needs to be checked again for the display.\n    if (P.ending && out.length > kept) {\n      home(out, src, P, ctx, m, back, stop);\n      var last = out[out.length - 1];\n      follow_(src, back, last.gap, last.option, run_);\n    }\n    return Math.max(most, run_.longest);\n  }\n  // Ends on the root (or the first chord, if there is a beat of room; a drum loop has none), in the nearest place that the limit on copies allows.\n  function home(out, src, P, ctx, m, back, stop) {\n    var last = out[out.length - 1], bar = barred(src, back, last.gap, P.copies), names = src.names, want = ctx.scaleOn ? mod(ctx.root, 12) : 0, best = null, p;\n    if (!src.single) { if (stop - last.at >= TICKS && !bar[src.list[0].option]) { last.token = src.list[0].token; last.option = src.list[0].option; } return; }\n    if (!ctx.scaleOn) for (p in names) if (!names[want] || names[p] > names[want]) want = +p;\n    for (p = Math.max(0, src.low - 11); p <= Math.min(127, src.high + 11); p++) if (p % 12 === want && !bar[m.index[p]]) {\n      var outside = Math.max(0, src.low - p, p - src.high), cost = Math.abs(p - last.token) + 3 * outside;\n      if (best === null || cost < best[1]) best = [p, cost];\n    }\n    if (best) { last.token = String(best[0]); last.option = m.index[last.token]; }\n  }\n\n  // ---------------------------------------------------------------- from tokens back to notes\n  // Length, velocity and the played offset come from a note of the clip: a chord from the same chord, a single note from one in the\n  // same place in the bar, or else on the same part of the beat, and there rather from one on the same pitch.\n  function play(out, src, from, to, result, rnd) {\n    var like = {}, file = function (key, e) { (like[key] = like[key] || []).push(e); };\n    src.list.forEach(function (e) { if (e.notes.length > 1) file(e.token, e); else { file(\"m\" + e.bar, e); file(\"b\" + e.beat, e); file(\"any\", e); } });\n    out.forEach(function (o, i) {\n      var pitches = o.token.split(\",\").map(Number), beat = mod(o.at, TICKS), bar = mod(o.at, barBeats(P.meter) * TICKS), best = null, most = -1;\n      (pitches.length > 1 ? like[o.token] : like[\"m\" + bar] || like[\"b\" + beat] || like.any).forEach(function (e) {\n        var s = (e.token === o.token ? 2 : 0) + (e.bar === bar ? 2 : 0) + (e.beat === beat ? 2 : 0) + rnd();\n        if (s > most) { most = s; best = e; }\n      });\n      var next = out[i + 1] ? out[i + 1].at / TICKS : to, start = o.at / TICKS;\n      pitches.forEach(function (p, k) {\n        var model = best.notes[Math.min(k, best.notes.length - 1)], n = copy(model), room = next - start, ratio = n.duration * TICKS / best.gap;\n        delete n.note_id;\n        n.pitch = p; n.start_time = Math.max(from, start + (best.beat === beat ? model.start_time - best.at / TICKS : 0));\n        if (src.apart) n.duration = ratio > 0.8 ? Math.min(ratio, 1) * room : Math.min(n.duration, room);\n        if (!out[i + 1] && src.single) n.duration = Math.max(n.duration, Math.min(room, 1) * 0.9);\n        n.duration = Math.max(1 / 32, Math.min(n.duration, to - n.start_time));\n        result.push(n);\n      });\n    });\n    return lift(result, src.apart);\n  }\n  // Ends each note before the same pitch starts again. In a line, no note runs into the next.\n  function lift(notes, line) {\n    var next = {}, group = Infinity, after = Infinity, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });\n    for (var i = 0; i < late.length; i++) {\n      var n = late[i], s = next[n.pitch];\n      if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);\n      next[n.pitch] = n.start_time;\n      if (!line || n.mute) continue;\n      if (group - n.start_time > 0.06) after = group;            // notes closer than this are one chord\n      group = n.start_time;\n      if (n.start_time + n.duration > after) n.duration = Math.max(1 / 256, after - n.start_time);\n    }\n    return notes;\n  }\n  // For the display: how often each pair of notes follows each other, in the clip and in the new part, and the longest copy.\n  function picture(src, out, kept, most) {\n    var tokens = {}, order = [];\n    src.list.concat(out).forEach(function (e) { if (!tokens[e.token]) { tokens[e.token] = 1; order.push(e.token); } });\n    order.sort(function (a, b) { var x = a.split(\",\"), y = b.split(\",\"); return x[x.length - 1] - y[y.length - 1] || x[0] - y[0]; });\n    order.forEach(function (t, i) { tokens[t] = i; });\n    var pairs = function (list) { var c = {}, l = []; for (var i = 1; i < list.length; i++) { var k = tokens[list[i - 1].token] * 1000 + tokens[list[i].token]; c[k] = (c[k] || 0) + 1; } for (var k in c) l.push([Math.floor(k / 1000), k % 1000, c[k]]); l.sort(function (a, b) { return b[2] - a[2]; }); return [].concat.apply([order.length], l.slice(0, 60)); };\n    show(\"heard\", pairs(src.list)); show(\"wrote\", pairs(out.slice(kept))); show(\"info\", [most, out.length - kept]);\n  }\n  return { set: function (k, v) { P[k] = v; }, play: function (notes, ctx) { return run(notes, ctx, P); } };\n})();\nvar paired = {\"a_distance\": [0, \"distance\"], \"a_reach\": [0, \"reach\"], \"a_rhythm\": [0, \"rhythm\"], \"a_density\": [0, \"density\"], \"a_touch\": [0, \"touch\"], \"a_anchor\": [0, \"anchor\"], \"a_contour\": [0, \"contour\"], \"a_notes\": [0, \"notes\"], \"a_build\": [0, \"build\"], \"a_seed\": [0, \"seed\"], \"a_meter\": [0, \"meter\"], \"b_novelty\": [1, \"novelty\"], \"b_memory\": [1, \"memory\"], \"b_copies\": [1, \"copies\"], \"b_keep\": [1, \"keep\"], \"b_density\": [1, \"density\"], \"b_phrase\": [1, \"phrase\"], \"b_ending\": [1, \"ending\"], \"b_seed\": [1, \"seed\"], \"b_link\": [1, \"link\"], \"b_range\": [1, \"range\"], \"b_meter\": [1, \"meter\"]};\nvar activeMode = 0;\nfunction changed(id, value) {\n  if (id === \"mode\") {\n    if (value !== activeMode) {\n      var old = activeMode ? engine_b : engine_a;\n      if (old.release) old.release();\n      activeMode = value;\n    }\n  } else {\n    var route = paired[id];\n    (route[0] ? engine_b : engine_a).set(route[1], value);\n  }\n}\nfunction run(notes, ctx, P) { return (P.mode ? engine_b : engine_a).play(notes, ctx); }\n\n// Transport and clip positions count quarter notes, regardless of denominator.\nvar liveNum = 4, liveDen = 4;\nfunction hostNum(v) { if (v > 0) liveNum = v; }\nfunction hostDen(v) { if (v > 0) liveDen = v; }\nfunction barBeats(choice) {\n  if (choice) return [0, 4, 3, 5, 3, 3.5, 4.5, 6][choice];\n  var clip = typeof ctx !== \"undefined\" && ctx.clip || {};\n  if (clip.signature_numerator > 0 && clip.signature_denominator > 0)\n    return 4 * clip.signature_numerator / clip.signature_denominator;\n  return 4 * liveNum / liveDen;\n}\n// Live 12 does not expose a clip subtype. With an explicit subtype, accept only a\n// named MIDI Notes clip. Numeric beta enum values need verification on the host.\nfunction notesClip(type) {\n  return type === undefined || /^(?:midi[ _-]?)?notes$/i.test(String(type).trim());\n}\n",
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
					"varname": "label_a_distance"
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
					"varname": "label_a_reach"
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
					"varname": "label_a_rhythm"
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
					"varname": "label_a_density"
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
					"varname": "label_a_touch"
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
					"varname": "label_a_anchor",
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
					"varname": "label_a_contour",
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
					"varname": "label_a_notes",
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
					"varname": "label_a_build",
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
					"varname": "label_a_seed",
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
					"varname": "label_a_meter",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Novelty",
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
					"varname": "label_b_novelty",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-36",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Memory",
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
					"varname": "label_b_memory",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Copy Max",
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
					"varname": "label_b_copies",
					"hidden": 1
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
					"text": "Link",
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
					"varname": "label_b_link",
					"hidden": 1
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
					"text": "Range",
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
					"varname": "label_b_range",
					"hidden": 1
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
					"text": "Keep",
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
					"varname": "label_b_keep",
					"hidden": 1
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
						80,
						66,
						15
					],
					"varname": "label_b_density",
					"hidden": 1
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
					"text": "Phrase",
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
					"varname": "label_b_phrase",
					"hidden": 1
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
					"text": "Ending",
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
					"varname": "label_b_ending",
					"hidden": 1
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
					"varname": "label_b_seed",
					"hidden": 1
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
					"varname": "label_b_meter",
					"hidden": 1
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
					"text": "Mode",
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
					"presentation": 0,
					"presentation_rect": [
						4,
						64,
						66,
						15
					],
					"varname": "label_mode",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-47",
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
						78,
						15
					],
					"varname": "mode",
					"parameter_enable": 1,
					"annotation": "Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies. Each mode remembers its own settings. Choices: Mutate, Learn. Default Mutate.",
					"annotation_name": "Mode",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						4,
						45,
						62,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Mode",
							"parameter_enum": [
								"Mutate",
								"Learn"
							],
							"parameter_info": "Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies. Each mode remembers its own settings. Choices: Mutate, Learn. Default Mutate.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mode",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Mode",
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
					"hidden": 0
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
						20,
						265,
						138,
						22
					],
					"text": "prepend param mode"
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
					"id": "obj-50",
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
					"varname": "a_distance",
					"parameter_enable": 1,
					"annotation": "Share of the free notes that change. Turning it up keeps the changes already made and adds more. 0 gives the original. Range 0 to 100 %, default 35 %.",
					"annotation_name": "Mutate Distance",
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
							"parameter_annotation_name": "Mutate Distance",
							"parameter_info": "Share of the free notes that change. Turning it up keeps the changes already made and adds more. 0 gives the original. Range 0 to 100 %, default 35 %.",
							"parameter_initial": [
								35
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Distance %",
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
						180,
						22
					],
					"text": "prepend param a_distance"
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
					"id": "obj-53",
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
					"varname": "a_reach",
					"parameter_enable": 1,
					"annotation": "The furthest a changed note moves, in steps of the notes chosen with Notes. 0 leaves pitch alone. Range 0 to 7 steps, default 2 steps.",
					"annotation_name": "Mutate Pitch Reach",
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
							"parameter_annotation_name": "Mutate Pitch Reach",
							"parameter_info": "The furthest a changed note moves, in steps of the notes chosen with Notes. 0 leaves pitch alone. Range 0 to 7 steps, default 2 steps.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Pitch Reach steps",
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
					"text": "prepend param a_reach"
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
					"id": "obj-56",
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
					"varname": "a_rhythm",
					"parameter_enable": 1,
					"annotation": "Share of the changes that move, split or drop a note instead of changing its pitch. 0 leaves rhythm alone. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Mutate Rhythm",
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
							"parameter_annotation_name": "Mutate Rhythm",
							"parameter_info": "Share of the changes that move, split or drop a note instead of changing its pitch. 0 leaves rhythm alone. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Rhythm %",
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
					"id": "obj-57",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						166,
						22
					],
					"text": "prepend param a_rhythm"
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
					"id": "obj-59",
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
					"varname": "a_density",
					"parameter_enable": 1,
					"annotation": "What rhythm changes do: above 0 they split notes into more, below 0 they drop notes, at 0 they mostly move them by one grid step. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Mutate Density",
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
							"parameter_annotation_name": "Mutate Density",
							"parameter_info": "What rhythm changes do: above 0 they split notes into more, below 0 they drop notes, at 0 they mostly move them by one grid step. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Density %",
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
					"id": "obj-60",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						173,
						22
					],
					"text": "prepend param a_density"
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
					"id": "obj-62",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						200,
						78,
						15
					],
					"varname": "a_touch",
					"parameter_enable": 1,
					"annotation": "How much louder or softer the changed notes get. Unchanged notes keep their velocity. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Mutate Touch",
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
							"parameter_annotation_name": "Mutate Touch",
							"parameter_info": "How much louder or softer the changed notes get. Unchanged notes keep their velocity. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Touch %",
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
					"id": "obj-63",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						159,
						22
					],
					"text": "prepend param a_touch"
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
						800,
						200,
						78,
						15
					],
					"varname": "a_anchor",
					"parameter_enable": 1,
					"annotation": "Notes at the start of each of these spans never change, so the part stays recognisable. If that would hold most of the notes, only the first is held. Choices: Off, 1 Bar, 2 Beats, 1 Beat. Default 1 Bar.",
					"annotation_name": "Mutate Anchor",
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
							"parameter_annotation_name": "Mutate Anchor",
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
							"parameter_longname": "Mutate Anchor",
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
					"id": "obj-66",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						166,
						22
					],
					"text": "prepend param a_anchor"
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
					"id": "obj-68",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						930,
						200,
						78,
						15
					],
					"text": "Off",
					"varname": "a_contour",
					"parameter_enable": 1,
					"annotation": "When on, a melody that rose or fell between two notes still does. Repeated notes may move either way. Choices: Off, On. Default On.",
					"annotation_name": "Mutate Keep Shape",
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
							"parameter_annotation_name": "Mutate Keep Shape",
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
							"parameter_longname": "Mutate Keep Shape",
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
					"id": "obj-69",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						173,
						22
					],
					"text": "prepend param a_contour"
				}
			},
			{
				"box": {
					"id": "obj-70",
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
						1060,
						200,
						78,
						15
					],
					"varname": "a_notes",
					"parameter_enable": 1,
					"annotation": "Pitches that changed notes may land on. Scale is Live's scale, or the note names in the clip if Live's scale is off. Clip is only the exact notes in the clip, best for drums. Choices: Scale, Clip, Any. Default Scale.",
					"annotation_name": "Mutate Notes",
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
							"parameter_annotation_name": "Mutate Notes",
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
							"parameter_longname": "Mutate Notes",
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
					"id": "obj-72",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						265,
						159,
						22
					],
					"text": "prepend param a_notes"
				}
			},
			{
				"box": {
					"id": "obj-73",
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
					"id": "obj-74",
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
					"varname": "a_build",
					"parameter_enable": 1,
					"annotation": "At 0 the changes are spread evenly. Higher, they gather towards the end of the selection, so a loop starts as written and drifts away. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Mutate Build",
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
							"parameter_annotation_name": "Mutate Build",
							"parameter_info": "At 0 the changes are spread evenly. Higher, they gather towards the end of the selection, so a loop starts as written and drifts away. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Build %",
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
					"id": "obj-75",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						159,
						22
					],
					"text": "prepend param a_build"
				}
			},
			{
				"box": {
					"id": "obj-76",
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
					"id": "obj-77",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						290,
						78,
						15
					],
					"varname": "a_seed",
					"parameter_enable": 1,
					"annotation": "Picks another variation at the same distance. The same Seed always gives the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
					"annotation_name": "Mutate Seed",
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
							"parameter_annotation_name": "Mutate Seed",
							"parameter_info": "Picks another variation at the same distance. The same Seed always gives the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Mutate Seed",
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
					"id": "obj-78",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						355,
						152,
						22
					],
					"text": "prepend param a_seed"
				}
			},
			{
				"box": {
					"id": "obj-79",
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
					"id": "obj-80",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						290,
						78,
						15
					],
					"varname": "b_novelty",
					"parameter_enable": 1,
					"annotation": "How readily it leaves the learned paths. Low stays close to moves heard in the clip, high makes new ones. Range 0 to 100 %, default 40 %.",
					"annotation_name": "Learn Novelty",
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
							"parameter_annotation_name": "Learn Novelty",
							"parameter_info": "How readily it leaves the learned paths. Low stays close to moves heard in the clip, high makes new ones. Range 0 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Novelty %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Novelty",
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
					"id": "obj-81",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						173,
						22
					],
					"text": "prepend param b_novelty"
				}
			},
			{
				"box": {
					"id": "obj-82",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						280,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-83",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						290,
						78,
						15
					],
					"varname": "b_memory",
					"parameter_enable": 1,
					"annotation": "How many notes back it looks before it chooses the next. Higher keeps longer figures together. Range 1 to 6 notes, default 3 notes.",
					"annotation_name": "Learn Memory",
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
							"parameter_annotation_name": "Learn Memory",
							"parameter_info": "How many notes back it looks before it chooses the next. Higher keeps longer figures together. Range 1 to 6 notes, default 3 notes.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Memory notes",
							"parameter_mmax": 6.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Memory",
							"parameter_type": 1,
							"parameter_units": "notes",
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
					],
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-84",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						166,
						22
					],
					"text": "prepend param b_memory"
				}
			},
			{
				"box": {
					"id": "obj-85",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						410,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-86",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						290,
						78,
						15
					],
					"varname": "b_copies",
					"parameter_enable": 1,
					"annotation": "The longest run of notes in a row that may match the clip in both pitch and rhythm. Lower is further from the original. For drum loops try 8 or more. Range 2 to 16 notes, default 4 notes.",
					"annotation_name": "Learn Copy Limit",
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
							"parameter_annotation_name": "Learn Copy Limit",
							"parameter_info": "The longest run of notes in a row that may match the clip in both pitch and rhythm. Lower is further from the original. For drum loops try 8 or more. Range 2 to 16 notes, default 4 notes.",
							"parameter_initial": [
								4
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Copy Limit notes",
							"parameter_mmax": 16.0,
							"parameter_mmin": 2.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Copy Max",
							"parameter_type": 1,
							"parameter_units": "notes",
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
					],
					"hidden": 1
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
						540,
						355,
						166,
						22
					],
					"text": "prepend param b_copies"
				}
			},
			{
				"box": {
					"id": "obj-88",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						540,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-89",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						290,
						78,
						15
					],
					"varname": "b_keep",
					"parameter_enable": 1,
					"annotation": "Leaves the first part of the selection as it is and writes the rest as an answer. At 0 everything is new. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Learn Keep",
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
							"parameter_annotation_name": "Learn Keep",
							"parameter_info": "Leaves the first part of the selection as it is and writes the rest as an answer. At 0 everything is new. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Keep %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Keep",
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
					"id": "obj-90",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						355,
						152,
						22
					],
					"text": "prepend param b_keep"
				}
			},
			{
				"box": {
					"id": "obj-91",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						670,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-92",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						290,
						78,
						15
					],
					"varname": "b_density",
					"parameter_enable": 1,
					"annotation": "Above 0 it prefers the shorter steps of the clip's rhythm, below 0 the longer ones. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Learn Density",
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
							"parameter_annotation_name": "Learn Density",
							"parameter_info": "Above 0 it prefers the shorter steps of the clip's rhythm, below 0 the longer ones. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Density %",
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
					],
					"hidden": 1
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
						800,
						355,
						173,
						22
					],
					"text": "prepend param b_density"
				}
			},
			{
				"box": {
					"id": "obj-94",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						800,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-95",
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
						290,
						78,
						15
					],
					"varname": "b_phrase",
					"parameter_enable": 1,
					"annotation": "Every second phrase of this length starts like the one before it and then goes its own way, so the line has a form. Choices: Off, 1 Bar, 2 Bars, 4 Bars. Default 1 Bar.",
					"annotation_name": "Learn Phrase",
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
							"parameter_annotation_name": "Learn Phrase",
							"parameter_enum": [
								"Off",
								"1 Bar",
								"2 Bars",
								"4 Bars"
							],
							"parameter_info": "Every second phrase of this length starts like the one before it and then goes its own way, so the line has a form. Choices: Off, 1 Bar, 2 Bars, 4 Bars. Default 1 Bar.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Phrase",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Phrase",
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
					"id": "obj-96",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						355,
						166,
						22
					],
					"text": "prepend param b_phrase"
				}
			},
			{
				"box": {
					"id": "obj-97",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						930,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-98",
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
						78,
						15
					],
					"varname": "b_ending",
					"parameter_enable": 1,
					"annotation": "Home ends on the root of Live's scale, or on the clip's likely home note if Live's scale is off: long, and first or last. Clips with chords end on their first chord, if a beat is left. Choices: Free, Home. Default Home.",
					"annotation_name": "Learn Ending",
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
							"parameter_annotation_name": "Learn Ending",
							"parameter_enum": [
								"Free",
								"Home"
							],
							"parameter_info": "Home ends on the root of Live's scale, or on the clip's likely home note if Live's scale is off: long, and first or last. Clips with chords end on their first chord, if a beat is left. Choices: Free, Home. Default Home.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Ending",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Ending",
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
					"id": "obj-99",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						166,
						22
					],
					"text": "prepend param b_ending"
				}
			},
			{
				"box": {
					"id": "obj-100",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						1060,
						335,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-101",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						380,
						78,
						15
					],
					"varname": "b_seed",
					"parameter_enable": 1,
					"annotation": "Writes another version. The same Seed always writes the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
					"annotation_name": "Learn Seed",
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
							"parameter_annotation_name": "Learn Seed",
							"parameter_info": "Writes another version. The same Seed always writes the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Seed",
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
					"id": "obj-102",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						152,
						22
					],
					"text": "prepend param b_seed"
				}
			},
			{
				"box": {
					"id": "obj-103",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						20,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-104",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						380,
						78,
						15
					],
					"varname": "b_link",
					"parameter_enable": 1,
					"annotation": "How strongly pitches stick to the places in the bar where the clip has them. At 0 pitch and rhythm are learned apart. Range 0 to 100 %, default 50 %.",
					"annotation_name": "Learn Link",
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
							"parameter_annotation_name": "Learn Link",
							"parameter_info": "How strongly pitches stick to the places in the bar where the clip has them. At 0 pitch and rhythm are learned apart. Range 0 to 100 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Link %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Link",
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
					"id": "obj-105",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						445,
						152,
						22
					],
					"text": "prepend param b_link"
				}
			},
			{
				"box": {
					"id": "obj-106",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						150,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-107",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						380,
						78,
						15
					],
					"varname": "b_range",
					"parameter_enable": 1,
					"annotation": "How far a single-note line may go above and below the clip's own range, in semitones. It stays on Live's scale, or on the clip's note names if Live's scale is off. Range 0 to 12 st, default 2 st.",
					"annotation_name": "Learn Range",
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
							"parameter_annotation_name": "Learn Range",
							"parameter_info": "How far a single-note line may go above and below the clip's own range, in semitones. It stays on Live's scale, or on the clip's note names if Live's scale is off. Range 0 to 12 st, default 2 st.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Learn Range st",
							"parameter_mmax": 12.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Range",
							"parameter_type": 1,
							"parameter_units": "st",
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
					],
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-108",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						159,
						22
					],
					"text": "prepend param b_range"
				}
			},
			{
				"box": {
					"id": "obj-109",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						280,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-110",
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
						380,
						78,
						15
					],
					"varname": "a_meter",
					"parameter_enable": 1,
					"annotation": "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device. Choices: Live, 4/4, 3/4, 5/4, 6/8, 7/8, 9/8, 12/8. Default Live.",
					"annotation_name": "Mutate Meter",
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
							"parameter_annotation_name": "Mutate Meter",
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
							"parameter_longname": "Mutate Meter",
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
					"id": "obj-111",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						159,
						22
					],
					"text": "prepend param a_meter"
				}
			},
			{
				"box": {
					"id": "obj-112",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						410,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-113",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						540,
						380,
						78,
						15
					],
					"varname": "b_meter",
					"parameter_enable": 1,
					"annotation": "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device. Choices: Live, 4/4, 3/4, 5/4, 6/8, 7/8, 9/8, 12/8. Default Live.",
					"annotation_name": "Learn Meter",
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
							"parameter_annotation_name": "Learn Meter",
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
							"parameter_longname": "Learn Meter",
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
					"id": "obj-114",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						445,
						159,
						22
					],
					"text": "prepend param b_meter"
				}
			},
			{
				"box": {
					"id": "obj-115",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						540,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-116",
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
					"annotation": "Choose a page of controls in the selected mode. Mutate pages in order are Change, Keep, Meter. Learn pages in order are Learn, Write, Meter.",
					"annotation_name": "Page",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						45,
						78,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Page",
							"parameter_enum": [
								"1",
								"2",
								"3"
							],
							"parameter_info": "Choose a page of controls in the selected mode. Mutate pages in order are Change, Keep, Meter. Learn pages in order are Learn, Write, Meter.",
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
					"id": "obj-117",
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
					"id": "obj-118",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1000,
						520,
						420,
						120
					],
					"code": "inlets = 1; outlets = 0;\nvar PAGES = [[\"a_distance\", \"label_a_distance\", \"a_reach\", \"label_a_reach\", \"a_rhythm\", \"label_a_rhythm\", \"a_density\", \"label_a_density\", \"a_touch\", \"label_a_touch\"], [\"a_anchor\", \"label_a_anchor\", \"a_contour\", \"label_a_contour\", \"a_notes\", \"label_a_notes\", \"a_build\", \"label_a_build\", \"a_seed\", \"label_a_seed\"], [\"a_meter\", \"label_a_meter\"], [\"b_novelty\", \"label_b_novelty\", \"b_memory\", \"label_b_memory\", \"b_copies\", \"label_b_copies\", \"b_link\", \"label_b_link\", \"b_range\", \"label_b_range\"], [\"b_keep\", \"label_b_keep\", \"b_density\", \"label_b_density\", \"b_phrase\", \"label_b_phrase\", \"b_ending\", \"label_b_ending\", \"b_seed\", \"label_b_seed\"], [\"b_meter\", \"label_b_meter\"]];\nvar mode = 0, current = 0;\nfunction param(id, value) { mode = value; page.call(this, current); }\nfunction page(value) {\n  current = value;\n  var visible = current + mode * PAGES.length / 2;\n  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {\n    var control = this.patcher.getnamed(PAGES[i][j]);\n    if (control) control.hidden = i === visible ? 0 : 1;\n  }\n}\n",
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
					"id": "obj-119",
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
					"id": "obj-120",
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
					"id": "obj-121",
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
					"id": "obj-122",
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
					"id": "obj-123",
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
					"id": "obj-124",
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
					"id": "obj-125",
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
					"id": "obj-126",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-127",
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
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-128",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						215,
						22
					],
					"text": "activeslidercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-129",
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
					"id": "obj-130",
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
					"id": "obj-131",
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
					"id": "obj-132",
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
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-70",
						1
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
						"obj-70",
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
						"obj-69",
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
						"obj-71",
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
						1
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
						"obj-73",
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
						"obj-72",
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
						"obj-74",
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
						1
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
						"obj-76",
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
						"obj-75",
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
						"obj-77",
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
						1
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
						"obj-79",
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
						"obj-78",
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
						"obj-80",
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
						"obj-82",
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
						"obj-82",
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
						"obj-81",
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
						"obj-83",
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
						1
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
						"obj-85",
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
						"obj-84",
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
						"obj-84",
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
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						1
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
						"obj-88",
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
						"obj-87",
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
						"obj-89",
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
						1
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
						"obj-91",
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
						"obj-90",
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
						"obj-90",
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
						"obj-92",
						0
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
						1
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
						"obj-94",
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
						"obj-93",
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
						"obj-93",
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
						"obj-95",
						0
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
						1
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
						"obj-97",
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
						"obj-96",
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
						"obj-96",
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
						"obj-98",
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
						1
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
						"obj-100",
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
						"obj-99",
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
						"obj-99",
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
						"obj-101",
						0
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
						"obj-103",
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
						"obj-102",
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
						"obj-102",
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
						"obj-104",
						0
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
						1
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
						"obj-106",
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
						"obj-105",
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
						"obj-105",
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
						"obj-107",
						0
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
						1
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
						"obj-109",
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
						"obj-108",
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
						"obj-108",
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
						"obj-110",
						0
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
						1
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
						"obj-112",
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
						"obj-111",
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
						"obj-111",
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
						"obj-113",
						0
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
						1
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
						"obj-115",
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
						"obj-114",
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
						"obj-114",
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
						"obj-116",
						0
					],
					"destination": [
						"obj-117",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-117",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-117",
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
						"obj-48",
						0
					],
					"destination": [
						"obj-118",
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
						"obj-119",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-119",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-120",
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
						"obj-119",
						4
					],
					"destination": [
						"obj-121",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-121",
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
						"obj-119",
						3
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-122",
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
						"obj-119",
						2
					],
					"destination": [
						"obj-123",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-123",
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
						"obj-119",
						3
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-124",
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
						"obj-119",
						1
					],
					"destination": [
						"obj-125",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-125",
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
						"obj-119",
						5
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-126",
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
						"obj-119",
						3
					],
					"destination": [
						"obj-127",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-127",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-119",
						5
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-126",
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
						"obj-127",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-119",
						3
					],
					"destination": [
						"obj-129",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-129",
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
						"obj-119",
						5
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-130",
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
						"obj-119",
						3
					],
					"destination": [
						"obj-131",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-131",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-126",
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
						"obj-127",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-128",
						0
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-126",
						0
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
						"obj-127",
						0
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-126",
						0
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
						"obj-127",
						0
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
						"obj-122",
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
						"obj-123",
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
						"obj-124",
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
						"obj-125",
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
						"obj-128",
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-128",
						0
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-128",
						0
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-126",
						0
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
						"obj-127",
						0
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
						"obj-122",
						0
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
						"obj-123",
						0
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
						"obj-124",
						0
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
						"obj-125",
						0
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
						"obj-126",
						0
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
						"obj-127",
						0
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
						"obj-122",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-123",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-124",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-125",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-130",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-119",
						3
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-132",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-47": [
				"Mode",
				"Mode",
				0
			],
			"obj-50": [
				"Mutate Distance %",
				"Distance",
				0
			],
			"obj-53": [
				"Mutate Pitch Reach steps",
				"Reach",
				0
			],
			"obj-56": [
				"Mutate Rhythm %",
				"Rhythm",
				0
			],
			"obj-59": [
				"Mutate Density %",
				"Density",
				0
			],
			"obj-62": [
				"Mutate Touch %",
				"Touch",
				0
			],
			"obj-65": [
				"Mutate Anchor",
				"Anchor",
				0
			],
			"obj-68": [
				"Mutate Keep Shape",
				"Shape",
				0
			],
			"obj-71": [
				"Mutate Notes",
				"Notes",
				0
			],
			"obj-74": [
				"Mutate Build %",
				"Build",
				0
			],
			"obj-77": [
				"Mutate Seed",
				"Seed",
				0
			],
			"obj-80": [
				"Learn Novelty %",
				"Novelty",
				0
			],
			"obj-83": [
				"Learn Memory notes",
				"Memory",
				0
			],
			"obj-86": [
				"Learn Copy Limit notes",
				"Copy Max",
				0
			],
			"obj-89": [
				"Learn Keep %",
				"Keep",
				0
			],
			"obj-92": [
				"Learn Density %",
				"Density",
				0
			],
			"obj-95": [
				"Learn Phrase",
				"Phrase",
				0
			],
			"obj-98": [
				"Learn Ending",
				"Ending",
				0
			],
			"obj-101": [
				"Learn Seed",
				"Seed",
				0
			],
			"obj-104": [
				"Learn Link %",
				"Link",
				0
			],
			"obj-107": [
				"Learn Range st",
				"Range",
				0
			],
			"obj-110": [
				"Mutate Meter",
				"Meter",
				0
			],
			"obj-113": [
				"Learn Meter",
				"Meter",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Mode",
						"Mutate Distance %",
						"Mutate Pitch Reach steps",
						"Mutate Rhythm %",
						"Mutate Density %",
						"Mutate Touch %",
						"Mutate Anchor",
						"Mutate Build %"
					],
					"buttons": [
						"-",
						"Mutate Keep Shape",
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
					"name": "Mutate",
					"parameters": [
						"Mutate Seed",
						"Mutate Keep Shape",
						"Mutate Notes",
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
				},
				"2": {
					"index": 2,
					"name": "Learn 1",
					"parameters": [
						"Learn Novelty %",
						"Learn Memory notes",
						"Learn Copy Limit notes",
						"Learn Keep %",
						"Learn Density %",
						"Learn Phrase",
						"Learn Ending",
						"Learn Seed"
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
					"name": "Learn 2",
					"parameters": [
						"Learn Link %",
						"Learn Range st",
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
				},
				"4": {
					"index": 4,
					"name": "Timing",
					"parameters": [
						"Mutate Meter",
						"Learn Meter",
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
