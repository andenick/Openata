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
		"description": "Steps adds accents and slides. Walk follows chord changes and leads into the next root. Each mode remembers its own settings.",
		"digest": "Steps adds accents and slides. Walk follows chord changes and leads into the next root. Each mode remembers its own settings.",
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
					"text": "Openata Bassline, Common Tone. Steps adds accents and slides. Walk follows chord changes and leads into the next root. Each mode remembers its own settings. MIT OR Apache-2.0."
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
					"filename": "ct-acidline-display-ef94b7dd.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-acidline-display-ef94b7dd.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						4,
						4,
						144,
						54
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
					"code": "// Openata Bassline, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"mode\": 0, \"a_density\": 75, \"a_slide\": 35, \"a_accent\": 30, \"a_seed\": 1, \"a_colour\": 50, \"a_jumps\": 25, \"a_root\": 36, \"a_scale\": 0, \"a_steps\": 16, \"a_step\": 3, \"a_swing\": 50, \"a_turn\": 0, \"a_vary\": 25, \"a_gate\": 55, \"a_level\": 75, \"b_chromatic\": 50, \"b_leaps\": 30, \"b_skips\": 12, \"b_seed\": 2, \"b_source\": 0, \"b_changes\": 0, \"b_pace\": 0, \"b_key\": 0, \"b_step\": 1, \"b_swing\": 64, \"b_gate\": 88, \"b_accent\": 40, \"b_low\": 28, \"b_high\": 52, \"b_level\": 92, \"b_meter\": 0};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\nvar GENERATOR = true;\n// MIDI Tool prelude. The device defines run(notes, ctx, P): a pure function that returns the notes to write.\n// The whole answer happens inside the notes() call, because Live refuses a late or missing reply.\ninlets = 1; outlets = 2;\nvar ctx = {}, reply = new Dict();\nfunction readDict(name) { return JSON.parse(new Dict(name).stringify()); }\nfunction context(name) { ctx = readDict(name); }\nfunction notes(name) {\n  if (!notesClip(ctx.midi_clip_type) || (ctx.clip && !notesClip(ctx.clip.midi_clip_type))) {\n    // Exactly one synchronous reply, even on a generator. Do not tidy or replace these notes.\n    outlet(0, \"dictionary\", name);\n    return;\n  }\n\n  var given = [].concat(readDict(name).notes || []), result;\n  try { result = run(given.map(copy), withDefaults(ctx), P); }\n  catch (e) { error(\"Common Tone: \" + e + \"\\n\"); result = GENERATOR ? [] : given; }\n  reply.parse(JSON.stringify({ notes: tidy(result) }));\n  outlet(0, \"dictionary\", reply.name);\n}\nfunction show(name, list) { outlet(1, [\"show\", name].concat(list)); }\nfunction copy(n) { var r = {}, k; for (k in n) r[k] = n[k]; return r; }\n// Live leaves parts of the context out in some versions, so fill the gaps.\nfunction withDefaults(c) {\n  var clip = c.clip || {}, grid = c.grid || {}, scale = c.scale || {}, start = clip.time_selection_start || 0;\n  return {\n    start: start, end: clip.time_selection_end > start ? clip.time_selection_end : start + 4,\n    grid: grid.interval > 0 ? grid.interval : 0.25, seed: fold(c.seed || 0),\n    scaleOn: !!scale.scale_mode, root: scale.root_note || 0, intervals: [].concat(scale.scale_intervals || [0, 2, 4, 5, 7, 9, 11]),\n    scaleName: scale.scale_name || \"\"\n  };\n}\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\n// Live rejects the whole reply if one note is malformed. Drop what cannot be a note, clamp the rest.\nfunction tidy(list) {\n  var out = [], seen = {}, i, n;\n  for (i = 0; i < list.length; i++) {\n    n = list[i];\n    if (!isFinite(n.pitch) || !isFinite(n.start_time) || !isFinite(n.duration) || n.pitch < 0 || n.pitch > 127) continue;\n    n.pitch = Math.round(n.pitch); n.duration = Math.max(1 / 256, n.duration);\n    n.velocity = limit(isFinite(n.velocity) ? n.velocity : 100, 1, 127);\n    if (n.probability !== undefined) n.probability = limit(n.probability, 0, 1);\n    if (n.velocity_deviation !== undefined) n.velocity_deviation = limit(n.velocity_deviation, -127, 127);\n    if (n.note_id !== undefined) { if (seen[n.note_id]) delete n.note_id; else seen[n.note_id] = true; }\n    out.push(n);\n  }\n  return out;\n}\n// A whole number of any size as 32 bits, in which every digit still counts. Below 2^32 nothing changes. How large Live's own seeds get is not documented.\nfunction fold(v) { return (v % 4294967296 ^ Math.floor(v / 4294967296)) >>> 0; }\n// Repeatable random numbers from 0 to 1. Never use Math.random: the result must only change when the user acts.\n// The product is taken in two halves, because in one piece it would lose its low digits, and neighbouring large seeds would all give the same numbers.\nfunction random(seed) {\n  var u = fold(seed + 1), s = ((u & 65535) * 2654435761 + (u >>> 16) * 31153 % 65536 * 65536) >>> 0 || 1, i;\n  function next() { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }\n  for (i = 0; i < 4; i++) next();\n  return next;\n}\n// Nearest pitch in Live's current scale; ties go down.\nfunction toScale(pitch, c) {\n  if (!c.scaleOn) return pitch;\n  for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (c.intervals.indexOf((((pitch + s * d - c.root) % 12) + 12) % 12) >= 0) return pitch + s * d;\n  return pitch;\n}\nvar engine_a = (function () {\n  var P = {\"density\": 75, \"slide\": 35, \"accent\": 30, \"seed\": 1, \"colour\": 50, \"jumps\": 25, \"root\": 36, \"scale\": 0, \"steps\": 16, \"step\": 3, \"swing\": 50, \"turn\": 0, \"vary\": 25, \"gate\": 55, \"level\": 75};\n  function show(name, list) { outlet(1, [\"show\", \"a_\" + name].concat(list)); }\n  // Source: devices/acidline/logic.js\n  // Acid bass lines. The rules are our own; no pattern is taken from anywhere.\n  // Every step carries fixed random draws from the seed, and each control takes the best-ranked share of them (order statistics),\n  // so a control adds or removes its own effect and leaves the rest of the line alone.\n  // A slide is a note that ends after the next one has started: what mono synths with legato glide respond to.\n  var STEP = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 1], MOST = 32;\n  var SCALES = [null, [0, 2, 3, 5, 7, 8, 10], [0, 1, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 3, 5, 6, 7, 10], [0, 3, 5, 7, 10], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]];\n  // How readily a line visits each semitone above home: thirds, fifth and seventh first, then the dark minor second.\n  var PULL = [0, 4, 1, 6, 3, 3, 2, 6, 2, 1, 6, 1];\n\n  // Marks the `count` steps of `n` with the highest score.\n  function top(count, n, score) {\n    var order = [], on = [], i;\n    for (i = 0; i < n; i++) { order.push([score(i), i]); on.push(false); }\n    order.sort(function (a, b) { return b[0] - a[0] || a[1] - b[1]; });\n    for (i = 0; i < count && i < n; i++) on[order[i][1]] = true;\n    return on;\n  }\n  // Always 32 steps, so changing Steps never reshuffles the line.\n  function draws(rnd) {\n    var d = [], i;\n    for (i = 0; i < MOST; i++) d.push({ on: rnd(), colour: rnd(), which: rnd(), jump: rnd(), down: rnd(), slide: rnd(), accent: rnd(), change: rnd() });\n    return d;\n  }\n  // Up to three notes besides home. A line that keeps returning to a few notes is a riff; one that uses all of them is noise.\n  function palette(rnd, intervals) {\n    var left = intervals.filter(function (v) { return v > 0 && v < 12; }), out = [];\n    while (left.length && out.length < 3) {\n      var sum = 0, i;\n      for (i = 0; i < left.length; i++) sum += PULL[Math.round(left[i])];\n      var at = rnd() * sum;\n      for (i = 0; i < left.length - 1 && (at -= PULL[Math.round(left[i])]) >= 0;) i++;\n      var v = left.splice(i, 1)[0];\n      out.push(v >= 8 && rnd() < 0.6 ? v - 12 : v);\n    }\n    return out;\n  }\n  // One repeat of the line. `other` replaces some of the draws where the repeat varies.\n  function repeat(base, other, notes, P) {\n    var n = P.steps, d = [], out = [], played = [], i, j;\n    var changed = top(other ? Math.round((n - 1) * P.vary / 100) : 0, n, function (i) { return other && i ? i / n + other[i].change : -1; });\n    for (i = 0; i < n; i++) d.push(changed[i] ? other[i] : base[i]);\n    // The first step always plays home, so the line has a floor to stand on.\n    var on = top(Math.max(1, Math.round(n * P.density / 100)), n, function (i) { return i ? d[i].on + (i % 4 === 2 ? 0.15 : i % 4 ? 0 : 0.1) : 9; });\n    var away = top(Math.round((n - 1) * P.colour / 100), n, function (i) { return i ? d[i].colour : -1; });\n    var leap = top(Math.round((n - 1) * P.jumps / 100), n, function (i) { return i ? d[i].jump : -1; });\n    for (i = 0; i < n; i++) {\n      if (!on[i]) { out.push(null); continue; }\n      var pick = notes[Math.min(notes.length - 1, d[i].which < 0.5 ? 0 : d[i].which < 0.8 ? 1 : 2)] || 0;\n      out.push({ interval: (away[i] ? pick : 0) + (leap[i] ? (d[i].down < 0.25 ? -12 : 12) : 0) });\n      played.push(i);\n    }\n    // Slides first, wide steps before narrow ones; then accents, drawn to notes that are slid into or follow a gap.\n    var gap = [], wide = [], can = 0;\n    for (j = 0; j < played.length; j++) {\n      var a = played[j], b = played[(j + 1) % played.length];\n      gap[j] = (b - a + n) % n || n; wide[j] = Math.abs(out[b].interval - out[a].interval);\n      if (wide[j] && gap[j] <= 2) can++;\n    }\n    var slid = top(Math.round(can * P.slide / 100), played.length, function (j) { return !wide[j] || gap[j] > 2 ? -9 : d[played[j]].slide + (wide[j] >= 5 ? 0.35 : 0) - (gap[j] > 1 ? 0.5 : 0); });\n    var hard = top(Math.round(played.length * P.accent / 100), played.length, function (j) {\n      var p = (j + played.length - 1) % played.length;\n      return d[played[j]].accent + (slid[p] ? 0.25 : 0) + (gap[p] > 1 ? 0.2 : 0);\n    });\n    for (j = 0; j < played.length; j++) { out[played[j]].slide = slid[j]; out[played[j]].hard = hard[j]; }\n    return out;\n  }\n  function run(notes, ctx, P) {\n    var step = P.step ? STEP[P.step] : ctx.grid, n = P.steps, seed = (P.seed || ctx.seed) * 4, live = !P.scale && ctx.scaleOn;\n    var home = P.root - (live ? ((P.root - ctx.root + 6) % 12 + 12) % 12 - 6 : 0), scale = P.scale ? SCALES[P.scale] : live ? ctx.intervals : SCALES[1];\n    var set = palette(random(seed), scale), base = draws(random(seed + 1));\n    // Repeats run A B A C, so four bars have a question and two answers.\n    var A = repeat(base, null, set, P), B = repeat(base, draws(random(seed + 2)), set, P), C = repeat(base, draws(random(seed + 3)), set, P), order = [A, B, A, C];\n    function time(k) { return ctx.start + (k + (k % 2 ? P.swing / 50 - 1 : 0)) * step; }\n    var count = Math.min(4096, Math.ceil((ctx.end - ctx.start) / step - 1e-9)), out = [], at = [], view = [n], k, i;\n    for (k = 0; k < count; k++) {\n      var s = order[Math.floor(k / n) % 4][((k - P.turn) % n + n) % n];\n      if (!s || time(k) >= ctx.end - 1e-9) continue;\n      out.push({ pitch: home + s.interval, start_time: time(k), duration: 0, velocity: s.hard ? Math.min(127, P.level + 45) : P.level });\n      at.push({ k: k, slide: s.slide, hard: s.hard });\n    }\n    // Backwards, because a slide must end before the note it reaches does.\n    for (i = out.length - 1; i >= 0; i--) {\n      var o = out[i], next = out[i + 1], w = at[i], long = time(w.k + 1) - o.start_time;\n      w.slide = w.slide && !!next && at[i + 1].k - w.k <= 2 && next.pitch !== o.pitch;\n      if (w.slide) o.duration = next.start_time - o.start_time + Math.min(0.2 * step, next.duration / 2);\n      else o.duration = Math.min(long * Math.max(P.gate, i && at[i - 1].slide ? 50 : 0) / 100, ctx.end - o.start_time);\n    }\n    for (i = 0; i < out.length && at[i].k < n; i++) view.push(at[i].k, out[i].pitch - home, at[i].hard ? 1 : 0, at[i].slide ? 1 : 0);\n    show(\"line\", view);\n    return out;\n  }\n  return { set: function (k, v) { P[k] = v; }, play: function (notes, ctx) { return run(notes, ctx, P); } };\n})();\nvar engine_b = (function () {\n  var P = {\"chromatic\": 50, \"leaps\": 30, \"skips\": 12, \"seed\": 2, \"source\": 0, \"changes\": 0, \"pace\": 0, \"key\": 0, \"step\": 1, \"swing\": 64, \"gate\": 88, \"accent\": 40, \"low\": 28, \"high\": 52, \"level\": 92, \"meter\": 0};\n  function show(name, list) { outlet(1, [\"show\", \"b_\" + name].concat(list)); }\n  // Source: devices/walker/logic.js\n  // Walking bass as the cheapest path through all beats. The code and all costs are our own; the ideas come from:\n  // - Root on the change, chord notes on strong beats, scale or half-step approach on the last beat: E. Friedland, \"Building\n  //   Walking Bass Lines\", 1993. A line planned towards its target: R. Dias and C. Guedes, \"A Contour-Based Jazz Walking Bass\n  //   Generator\", SMC 2013. The search is dynamic programming (A. Viterbi, 1967).\n  // - Chords from notes: each beat is compared with chord templates (T. Fujishima, ICMC 1999), and a cost for changing chord\n  //   joins the beats (A. Sheh and D. Ellis, ISMIR 2003).\n  //\n  // A chord is { start, len: beats from the start of the selection, root: pitch class, set: its pitch classes, name }.\n  var MAJOR = [0, 2, 4, 5, 7, 9, 11], MINOR = [0, 2, 3, 5, 7, 8, 10], SHAPES = [[0, 4, 7], [0, 3, 7], [0, 3, 6], [0, 5, 7]], ENDS = [\"\", \"m\", \"°\", \"sus\"];\n  // What a note outside the triad says about a root, by its distance above that root: sevenths fit, ninths nearly, others speak against it.\n  var EXTRA = [0, -0.8, -0.3, -0.8, -0.8, -0.8, -0.8, -0.8, -0.8, -0.8, 0, 0];\n  var CHANGES = [[0, 5, 1, 4], [1, 4, 0, 0], [0, 4, 5, 3], [0, 6, 5, 4], [0, 3, 6, 2, 5, 1, 4, 0], null, [0]], BLUES = [0, 0, 0, 0, 5, 5, 0, 0, 7, 5, 0, 7];\n  var FLATS = [\"C\", \"Db\", \"D\", \"Eb\", \"E\", \"F\", \"Gb\", \"G\", \"Ab\", \"A\", \"Bb\", \"B\"], SHARPS = [\"C\", \"C#\", \"D\", \"D#\", \"E\", \"F\", \"F#\", \"G\", \"G#\", \"A\", \"A#\", \"B\"];\n  function mod(a, n) { return ((a % n) + n) % n; }\n  function has(list, v) { return list.indexOf(v) >= 0; }\n\n  function keyOf(ctx, P) {\n    var minor = has(ctx.intervals, 3) && !has(ctx.intervals, 4), full = ctx.intervals.length === 7 && has(ctx.intervals, 0) && has(ctx.intervals, 7);\n    var root = P.key ? P.key - 1 : mod(ctx.root, 12), scale = full ? ctx.intervals : minor ? MINOR : MAJOR;\n    return { root: root, scale: scale, set: scale.map(function (x) { return mod(x + root, 12); }), names: has([7, 2, 9, 4, 11], mod(root + (minor ? 3 : 0), 12)) ? SHARPS : FLATS };\n  }\n  function chord(start, len, root, set, key) {\n    var third = has(set, mod(root + 4, 12)) ? 0 : has(set, mod(root + 3, 12)) ? (has(set, mod(root + 7, 12)) || !has(set, mod(root + 6, 12)) ? 1 : 2) : 0;\n    return { start: start, len: len, root: root, set: set, name: key.names[root] + ENDS[third] };\n  }\n  // The device's own changes, stacked in thirds on the scale. V is always major, i VII VI V always minor, and the blues uses\n  // sevenths throughout.\n  function own(total, key, P) {\n    var list = CHANGES[P.changes], n = list ? list.length : 12, bar = barBeats(P.meter), len = [n * bar <= total + 1e-6 ? bar : bar / 2, 2, bar, 2 * bar][P.pace], out = [];\n    var scale = P.changes === 3 && !has(key.scale, 3) ? MINOR : key.scale, pcs = scale.map(function (x) { return mod(x + key.root, 12); });\n    for (var i = 0; i * len < total - 1e-6 && i < 4096; i++) {\n      var d = list ? list[i % n] : BLUES[i % n], root = mod(key.root + (list ? scale[d] : d), 12), set;\n      if (list) set = [0, 2, 4, 6].map(function (k) { return pcs[(d + k) % 7]; }); else set = [0, 4, 7, 10].map(function (x) { return mod(root + x, 12); });\n      if (list && d === 4) set[1] = mod(root + 4, 12);\n      out.push(chord(i * len, Math.min(len, total - i * len), root, set, key));\n    }\n    return out;\n  }\n  // Reads chords from notes, one beat at a time. Returns [] if there is nothing to read.\n  function heard(notes, ctx, total, key, bar) {\n    var beats = Math.min(4096, Math.ceil(total - 1e-6)), rows = [], any = false, i, j, r, s, pc;\n    for (i = 0; i < beats; i++) rows.push({ w: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], sum: 0, low: 999, late: 999 });\n    for (i = 0; i < notes.length; i++) {\n      var n = notes[i], a = n.start_time - ctx.start, b = Math.min(beats, a + n.duration);\n      if (n.mute) continue;\n      for (j = Math.max(0, Math.floor(a)); j < b; j++) {\n        // The first half of a beat counts more, because a chord that arrives early belongs to the next beat.\n        var early = Math.max(0, Math.min(j + 0.5, b) - Math.max(j, a)), part = early * 1.5 + Math.max(0, Math.min(j + 1, b) - Math.max(j + 0.5, a)), row = rows[j];\n        if (part < 0.05) continue;\n        row.w[mod(n.pitch, 12)] += part; row.sum += part; any = true;\n        if (early >= 0.2) row.low = Math.min(row.low, n.pitch); else row.late = Math.min(row.late, n.pitch);\n      }\n    }\n    if (!any) return [];\n    // The best chain of chords: each beat's fit, less a price for every change, which is lower on a bar line.\n    var states = [], best = [], from = [];\n    for (r = 0; r < 12; r++) for (s = 0; s < 4; s++) states.push({ root: r, set: SHAPES[s].map(function (x) { return mod(x + r, 12); }), base: s > 1 ? -0.2 : 0 });\n    // The cost of a pitch class depends on the chord, so compute it only once per state.\n    states.forEach(function (c) {\n      c.base += c.set.filter(function (x) { return has(key.set, x); }).length * 0.05;\n      c.weight = [];\n      for (var t = 0; t < 12; t++) c.weight.push(has(c.set, t) ? 1 : EXTRA[mod(t - c.root, 12)]);\n    });\n    for (i = 0; i < beats; i++) {\n      var top = 0, price = Math.abs(mod(i + ctx.start, bar)) < 1e-6 ? 0.3 : 0.7; from.push([]);\n      for (j = 1; i && j < 48; j++) if (best[j] > best[top]) top = j;\n      var peak = best[top], next = [], bass = mod(rows[i].low < 999 ? rows[i].low : rows[i].late, 12);\n      for (j = 0; j < 48; j++) {\n        var c = states[j], x = rows[i], fit = 0;\n        if (x.sum > 0) {\n          for (pc = 0; pc < 12; pc++) fit += x.w[pc] / x.sum * c.weight[pc];\n          for (s = 0; s < 3; s++) if (!x.w[c.set[s]]) fit -= 0.15;\n          fit += c.base + (bass === c.root ? 0.35 : 0);\n        }\n        from[i][j] = i && peak - price > best[j] ? top : j; next.push(fit + (i ? Math.max(best[j], peak - price) : 0));\n      }\n      best = next;\n    }\n    var path = [], at = 0, out = [];\n    for (j = 1; j < 48; j++) if (best[j] > best[at]) at = j;\n    for (i = beats - 1; i >= 0; i--) { path[i] = at; at = from[i][at]; }\n    for (i = 0; i < beats; i = j) {\n      var sum = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], end = i;\n      while (end < beats && states[path[end]].root === states[path[i]].root) { for (pc = 0; pc < 12; pc++) sum[pc] += rows[end].w[pc]; end++; }\n      var set = states[path[i]].set.slice(); j = end;\n      for (pc = 0; pc < 12; pc++) if (sum[pc] >= 0.5 * (end - i) && !has(set, pc) && !has(set, mod(pc + 1, 12))) set.push(pc);   // sevenths and other held notes\n      out.push(chord(i, Math.min(end, total) - i, states[path[i]].root, set, key));\n    }\n    return out;\n  }\n  // Price of moving `by` half steps.\n  function stride(by, leaps) {\n    var d = Math.abs(by);\n    if (d === 0) return 3;\n    if (d <= 2) return leaps * 0.9;\n    return (d <= 4 ? 0.7 : d === 5 || d === 7 ? 1.1 : d === 12 ? 1.4 : d < 10 ? 2.2 : 5) * (1.7 - 1.5 * leaps);\n  }\n  // Every step of the walk gets one pitch. Steps: { t, c: chord, role: 0 passing, 1 root on the change, 2 approach, 3 strong beat }.\n  function walk(list, key, P, size, rnd) {\n    var steps = [], low = P.low, high = Math.max(P.high, low + 12), wide = high - low + 1, leaps = P.leaps / 100, outside = P.chromatic / 100, i, k, p, q, up, lastQ;\n    list.forEach(function (c, at) {\n      for (k = 0; k * size < c.len - 1e-6; k++) {\n        var t = k * size, last = (k + 1) * size >= c.len - 1e-6;\n        steps.push({ t: c.start + t, len: Math.min(size, c.len - t), c: c, next: list[(at + 1) % list.length], role: k === 0 ? 1 : last ? 2 : mod(t, 4) < 1e-6 || mod(t, 2) < 1e-6 ? 3 : 0 });\n      }\n    });\n    // The scale over each chord: the key, without notes that rub against a chord note from outside the key.\n    function fits(c, pc) { return has(c.set, pc) || has(key.set, pc) && !c.set.some(function (x) { return !has(key.set, x) && (mod(x - pc, 12) === 1 || mod(pc - x, 12) === 1); }); }\n    function price(s, pitch, noise) {\n      var pc = mod(pitch, 12), c = s.c;\n      if (s.role === 1) return pc === c.root ? 0 : 1000;\n      if (s.role === 3) return (has(c.set, pc) ? pc === c.root ? 0.3 : 0 : fits(c, pc) ? 1.2 : 4) + noise;\n      if (s.role === 2) return (fits(c, pc) || fits(s.next, pc) ? 1.3 * outside : 1.6 * (1 - outside)) + noise * 0.6;\n      return (has(c.set, pc) ? 0.1 : fits(c, pc) ? 0.2 : 2.5) + noise;\n    }\n    // Where the last beat of a chord may stand, seen from the next root: a step beside it, or a fifth away.\n    function lead(by) { var d = Math.abs(by); return d === 1 ? 0 : d === 2 ? 0.15 : d === 5 || d === 7 ? 0.9 : 6; }\n    var home = low + mod(steps[0].c.root - low, 12), best = [], back = [];\n    var approach = [], crossing = [];\n    for (q = -12; q <= 12; q++) { approach.push(lead(q)); crossing.push(stride(q, leaps)); }\n    if (home + 12 <= high && (home < low + 3 || rnd() < 0.3)) home += 12;\n    for (i = 0; i < steps.length; i++) {\n      var s = steps[i], now = [], trace = [], costs = i && steps[i - 1].role === 2 ? approach : crossing; back.push(trace);\n      for (p = 0; p < wide; p++) {\n        var own = price(s, low + p, 1.1 * rnd()); now[2 * p] = now[2 * p + 1] = 1e9; trace[2 * p] = trace[2 * p + 1] = -1;\n        if (!i) { now[2 * p] = now[2 * p + 1] = low + p === home ? 0 : 1e9; continue; }\n        if (own >= 1000) continue;\n        for (q = Math.max(0, p - 12), lastQ = Math.min(wide - 1, p + 12); q <= lastQ; q++) for (up = 0; up < 2; up++) {\n          var was = best[2 * q + up], way = p > q ? 1 : 0;\n          if (was >= 1e9) continue;\n          var cost = was + own + costs[12 + p - q] + (way !== up && s.role !== 1 ? 0.45 : 0);\n          if (cost < now[2 * p + way]) { now[2 * p + way] = cost; trace[2 * p + way] = 2 * q + up; }\n        }\n      }\n      best = now;\n    }\n    // The selection usually loops, so the last note also leads back to the first.\n    var end = 0;\n    for (p = 0; p < best.length; p++) { best[p] += lead(home - low - Math.floor(p / 2)) * (steps.length > 1 ? 1 : 0); if (best[p] < best[end]) end = p; }\n    for (i = steps.length - 1; i >= 0; i--) { steps[i].pitch = low + Math.floor(end / 2); end = back[i][end]; }\n    return steps;\n  }\n  function run(notes, ctx, P) {\n    var total = Math.min(ctx.end - ctx.start, 4096), key = keyOf(ctx, P), seed = P.seed || ctx.seed, size = [2, 1, 0.5][P.step], bar = barBeats(P.meter), list = P.source ? [] : heard(notes, ctx, total, key, bar), read = list.length > 0;\n    if (!read) list = own(total, key, P);\n    var steps = walk(list, key, P, size, random(seed * 2)), chance = random(seed * 2 + 1), out = [], view = [], names = [read ? 1 : 0], i;\n    // Only the places between the beats swing.\n    var swung = function (t) { var beat = Math.floor(t + 1e-6), x = t - beat; return beat + (x < 0.5 ? x * 2 * P.swing / 100 : P.swing / 100 + (x - 0.5) * 2 * (1 - P.swing / 100)); };\n    for (i = 0; i < steps.length; i++) {\n      var s = steps[i], end = s.t + s.len, skip = chance() * 100 < P.skips && s.len > size * 0.99, mid = end - size / (size > 1 ? 4 : 2);\n      var a = swung(s.t), b = skip ? swung(mid) : swung(end), beat = mod(s.t - s.c.start, 4), loud = P.level + P.accent / 100 * 24 * (beat === 1 || beat === 3 ? 0.5 : beat === 0 || beat === 2 ? -0.5 : -0.9);\n      out.push({ pitch: s.pitch, start_time: ctx.start + a, duration: Math.min(b, total) * P.gate / 100 - a * P.gate / 100, velocity: limit(Math.round(loud), 1, 127) });\n      if (skip) out.push({ pitch: s.pitch, start_time: ctx.start + b, duration: (Math.min(swung(end), total) - b) * Math.min(0.6, P.gate / 100), velocity: limit(Math.round(loud * 0.62), 1, 127) });\n      if (s.t < 16 && s.role === 1) names.push(s.c.name, s.t);\n      if (s.t < 16) view.push(s.t, s.pitch, s.role);\n    }\n    show(\"chords\", names); show(\"walk\", [Math.min(total, 16)].concat(view));\n    return out;\n  }\n  return { set: function (k, v) { P[k] = v; }, play: function (notes, ctx) { return run(notes, ctx, P); } };\n})();\nvar paired = {\"a_density\": [0, \"density\"], \"a_slide\": [0, \"slide\"], \"a_accent\": [0, \"accent\"], \"a_seed\": [0, \"seed\"], \"a_colour\": [0, \"colour\"], \"a_jumps\": [0, \"jumps\"], \"a_root\": [0, \"root\"], \"a_scale\": [0, \"scale\"], \"a_steps\": [0, \"steps\"], \"a_step\": [0, \"step\"], \"a_swing\": [0, \"swing\"], \"a_turn\": [0, \"turn\"], \"a_vary\": [0, \"vary\"], \"a_gate\": [0, \"gate\"], \"a_level\": [0, \"level\"], \"b_chromatic\": [1, \"chromatic\"], \"b_leaps\": [1, \"leaps\"], \"b_skips\": [1, \"skips\"], \"b_seed\": [1, \"seed\"], \"b_source\": [1, \"source\"], \"b_changes\": [1, \"changes\"], \"b_pace\": [1, \"pace\"], \"b_key\": [1, \"key\"], \"b_step\": [1, \"step\"], \"b_swing\": [1, \"swing\"], \"b_gate\": [1, \"gate\"], \"b_accent\": [1, \"accent\"], \"b_low\": [1, \"low\"], \"b_high\": [1, \"high\"], \"b_level\": [1, \"level\"], \"b_meter\": [1, \"meter\"]};\nvar activeMode = 0;\nfunction changed(id, value) {\n  if (id === \"mode\") {\n    if (value !== activeMode) {\n      var old = activeMode ? engine_b : engine_a;\n      if (old.release) old.release();\n      activeMode = value;\n    }\n  } else {\n    var route = paired[id];\n    (route[0] ? engine_b : engine_a).set(route[1], value);\n  }\n}\nfunction run(notes, ctx, P) { return (P.mode ? engine_b : engine_a).play(notes, ctx); }\n\n// Transport and clip positions count quarter notes, regardless of denominator.\nvar liveNum = 4, liveDen = 4;\nfunction hostNum(v) { if (v > 0) liveNum = v; }\nfunction hostDen(v) { if (v > 0) liveDen = v; }\nfunction barBeats(choice) {\n  if (choice) return [0, 4, 3, 5, 3, 3.5, 4.5, 6][choice];\n  var clip = typeof ctx !== \"undefined\" && ctx.clip || {};\n  if (clip.signature_numerator > 0 && clip.signature_denominator > 0)\n    return 4 * clip.signature_numerator / clip.signature_denominator;\n  return 4 * liveNum / liveDen;\n}\n// Live 12 does not expose a clip subtype. With an explicit subtype, accept only a\n// named MIDI Notes clip. Numeric beta enum values need verification on the host.\nfunction notesClip(type) {\n  return type === undefined || /^(?:midi[ _-]?)?notes$/i.test(String(type).trim());\n}\n",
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
					"varname": "label_a_density"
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
					"text": "Slide",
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
					"varname": "label_a_slide"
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
					"text": "Accent",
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
					"varname": "label_a_accent"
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
					"varname": "label_a_seed"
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
					"text": "Colour",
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
					"varname": "label_a_colour",
					"hidden": 1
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
					"text": "Jumps",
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
					"varname": "label_a_jumps",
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
						4,
						112,
						66,
						15
					],
					"varname": "label_a_root",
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
						4,
						128,
						66,
						15
					],
					"varname": "label_a_scale",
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
					"text": "Steps",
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
					"varname": "label_a_steps",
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
					"text": "Step",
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
					"varname": "label_a_step",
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
					"text": "Swing",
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
					"varname": "label_a_swing",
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
					"text": "Turn",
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
					"varname": "label_a_turn",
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
					"text": "Vary",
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
					"varname": "label_a_vary",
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
					"text": "Gate",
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
					"varname": "label_a_gate",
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
					"text": "Velocity",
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
					"varname": "label_a_level",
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
					"text": "Chromatic",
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
					"varname": "label_b_chromatic",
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
					"text": "Leaps",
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
					"varname": "label_b_leaps",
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
					"text": "Skips",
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
					"varname": "label_b_skips",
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
					"text": "From",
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
					"varname": "label_b_source",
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
					"text": "Changes",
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
					"varname": "label_b_changes",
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
					"text": "Pace",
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
					"varname": "label_b_pace",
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
					"text": "Key",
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
					"varname": "label_b_key",
					"hidden": 1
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
					"text": "Step",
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
					"varname": "label_b_step",
					"hidden": 1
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
					"text": "Swing",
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
					"varname": "label_b_swing",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-49",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Gate",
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
					"varname": "label_b_gate",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-50",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Backbeat",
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
					"varname": "label_b_accent",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-51",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Low",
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
					"varname": "label_b_low",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-52",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "High",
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
					"varname": "label_b_high",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Velocity",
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
					"varname": "label_b_level",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-54",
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
						128,
						66,
						15
					],
					"varname": "label_b_meter",
					"hidden": 1
				}
			},
			{
				"box": {
					"id": "obj-55",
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
						80,
						66,
						15
					],
					"varname": "label_mode",
					"hidden": 1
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
						20,
						200,
						78,
						15
					],
					"varname": "mode",
					"parameter_enable": 1,
					"annotation": "Steps adds accents and slides. Walk follows chord changes and leads into the next root. Each mode remembers its own settings. Choices: Steps, Walk. Default Steps.",
					"annotation_name": "Mode",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						4,
						61,
						62,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Mode",
							"parameter_enum": [
								"Steps",
								"Walk"
							],
							"parameter_info": "Steps adds accents and slides. Walk follows chord changes and leads into the next root. Each mode remembers its own settings. Choices: Steps, Walk. Default Steps.",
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
					"id": "obj-57",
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
					"id": "obj-58",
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
					"id": "obj-59",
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
					"varname": "a_density",
					"parameter_enable": 1,
					"annotation": "Share of steps that play. Turning it up adds notes between those already there. 0 leaves only the first note. Range 0 to 100 %, default 75 %.",
					"annotation_name": "Steps Density",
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
							"parameter_annotation_name": "Steps Density",
							"parameter_info": "Share of steps that play. Turning it up adds notes between those already there. 0 leaves only the first note. Range 0 to 100 %, default 75 %.",
							"parameter_initial": [
								75
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Density %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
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
					"id": "obj-60",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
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
					"id": "obj-62",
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
					"varname": "a_slide",
					"parameter_enable": 1,
					"annotation": "Share of neighbouring notes that are joined. The notes overlap, so a mono synth with legato glide slides between them. Range 0 to 100 %, default 35 %.",
					"annotation_name": "Steps Slide",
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
							"parameter_annotation_name": "Steps Slide",
							"parameter_info": "Share of neighbouring notes that are joined. The notes overlap, so a mono synth with legato glide slides between them. Range 0 to 100 %, default 35 %.",
							"parameter_initial": [
								35
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Slide %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Slide",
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
						280,
						265,
						159,
						22
					],
					"text": "prepend param a_slide"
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
					"id": "obj-65",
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
					"varname": "a_accent",
					"parameter_enable": 1,
					"annotation": "Share of notes that are played hard. Notes after a gap or a slide are chosen first. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Steps Accent",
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
							"parameter_annotation_name": "Steps Accent",
							"parameter_info": "Share of notes that are played hard. Notes after a gap or a slide are chosen first. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Accent %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Accent",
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
					"id": "obj-66",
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
					"text": "prepend param a_accent"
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
					"id": "obj-68",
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
					"varname": "a_seed",
					"parameter_enable": 1,
					"annotation": "Picks another line. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5. Range 0 to 127, default 1.",
					"annotation_name": "Steps Seed",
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
							"parameter_annotation_name": "Steps Seed",
							"parameter_info": "Picks another line. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5. Range 0 to 127, default 1.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Seed",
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
						540,
						265,
						152,
						22
					],
					"text": "prepend param a_seed"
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
					"id": "obj-71",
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
					"varname": "a_colour",
					"parameter_enable": 1,
					"annotation": "How many steps leave the home note for the seed's two or three other notes of the scale. 0 is a one-note line. Range 0 to 100 %, default 50 %.",
					"annotation_name": "Steps Colour",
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
							"parameter_annotation_name": "Steps Colour",
							"parameter_info": "How many steps leave the home note for the seed's two or three other notes of the scale. 0 is a one-note line. Range 0 to 100 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Colour %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Colour",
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
					"id": "obj-72",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						166,
						22
					],
					"text": "prepend param a_colour"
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
					"id": "obj-74",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						200,
						78,
						15
					],
					"varname": "a_jumps",
					"parameter_enable": 1,
					"annotation": "How many steps leap an octave, mostly up. 0 keeps the line within one octave. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Steps Jumps",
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
							"parameter_annotation_name": "Steps Jumps",
							"parameter_info": "How many steps leap an octave, mostly up. 0 keeps the line within one octave. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Jumps %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Jumps",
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
						800,
						265,
						159,
						22
					],
					"text": "prepend param a_jumps"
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
					"id": "obj-77",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						78,
						15
					],
					"varname": "a_root",
					"parameter_enable": 1,
					"annotation": "The home note. When Scale is Live and the clip has a scale, the nearest root of that scale is used instead. Range 24 to 72 note, default 36 note.",
					"annotation_name": "Steps Root",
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
							"parameter_annotation_name": "Steps Root",
							"parameter_info": "The home note. When Scale is Live and the clip has a scale, the nearest root of that scale is used instead. Range 24 to 72 note, default 36 note.",
							"parameter_initial": [
								36
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Root Note",
							"parameter_mmax": 72.0,
							"parameter_mmin": 24.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Root",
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
						930,
						265,
						152,
						22
					],
					"text": "prepend param a_root"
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
					"id": "obj-80",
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
					"varname": "a_scale",
					"parameter_enable": 1,
					"annotation": "Notes the line may use. Live follows the clip's scale and key, or Minor on Root when the clip has none. Choices: Live, Minor, Phrygian, Dorian, Blues, Pentatonic, Chromatic. Default Live.",
					"annotation_name": "Steps Scale",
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
							"parameter_annotation_name": "Steps Scale",
							"parameter_enum": [
								"Live",
								"Minor",
								"Phrygian",
								"Dorian",
								"Blues",
								"Pentatonic",
								"Chromatic"
							],
							"parameter_info": "Notes the line may use. Live follows the clip's scale and key, or Minor on Root when the clip has none. Choices: Live, Minor, Phrygian, Dorian, Blues, Pentatonic, Chromatic. Default Live.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Scale",
							"parameter_mmax": 6,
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
						1060,
						265,
						159,
						22
					],
					"text": "prepend param a_scale"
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
					"id": "obj-83",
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
					"varname": "a_steps",
					"parameter_enable": 1,
					"annotation": "Length of the line before it repeats. 16 is one bar of 1/16 steps; 12 or 15 drifts against the beat. Range 1 to 32 steps, default 16 steps.",
					"annotation_name": "Steps Steps",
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
							"parameter_annotation_name": "Steps Steps",
							"parameter_info": "Length of the line before it repeats. 16 is one bar of 1/16 steps; 12 or 15 drifts against the beat. Range 1 to 32 steps, default 16 steps.",
							"parameter_initial": [
								16
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Steps",
							"parameter_mmax": 32.0,
							"parameter_mmin": 1.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Steps",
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
						20,
						355,
						159,
						22
					],
					"text": "prepend param a_steps"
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
					"id": "obj-86",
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
					"varname": "a_step",
					"parameter_enable": 1,
					"annotation": "Length of one step. Grid follows the clip's grid. T is triplet. Choices: Grid, 1/32, 1/16T, 1/16, 1/8T, 1/8, 1/4. Default 1/16.",
					"annotation_name": "Steps Step Length",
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
							"parameter_annotation_name": "Steps Step Length",
							"parameter_enum": [
								"Grid",
								"1/32",
								"1/16T",
								"1/16",
								"1/8T",
								"1/8",
								"1/4"
							],
							"parameter_info": "Length of one step. Grid follows the clip's grid. T is triplet. Choices: Grid, 1/32, 1/16T, 1/16, 1/8T, 1/8, 1/4. Default 1/16.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Step Length",
							"parameter_mmax": 6,
							"parameter_modmode": 0,
							"parameter_shortname": "Step",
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
					"id": "obj-87",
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
					"text": "prepend param a_step"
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
					"id": "obj-89",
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
					"varname": "a_swing",
					"parameter_enable": 1,
					"annotation": "Where every second step falls: 50 is straight, 67 is triplet swing, 75 is dotted. Range 50 to 75 %, default 50 %.",
					"annotation_name": "Steps Swing",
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
							"parameter_annotation_name": "Steps Swing",
							"parameter_info": "Where every second step falls: 50 is straight, 67 is triplet swing, 75 is dotted. Range 50 to 75 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Swing %",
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
						280,
						355,
						159,
						22
					],
					"text": "prepend param a_swing"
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
					"id": "obj-92",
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
					"varname": "a_turn",
					"parameter_enable": 1,
					"annotation": "Moves the line later by this many steps, within its own length. Range 0 to 31 steps, default 0 steps.",
					"annotation_name": "Steps Turn",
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
							"parameter_annotation_name": "Steps Turn",
							"parameter_info": "Moves the line later by this many steps, within its own length. Range 0 to 31 steps, default 0 steps.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Turn steps",
							"parameter_mmax": 31.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Turn",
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
						410,
						355,
						152,
						22
					],
					"text": "prepend param a_turn"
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
					"id": "obj-95",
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
					"varname": "a_vary",
					"parameter_enable": 1,
					"annotation": "Share of steps that change in every second repeat, mostly near its end. Needs a selection longer than Steps. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Steps Vary",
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
							"parameter_annotation_name": "Steps Vary",
							"parameter_info": "Share of steps that change in every second repeat, mostly near its end. Needs a selection longer than Steps. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Vary %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Vary",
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
					"id": "obj-96",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						355,
						152,
						22
					],
					"text": "prepend param a_vary"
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
					"id": "obj-98",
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
					"varname": "a_gate",
					"parameter_enable": 1,
					"annotation": "Length of notes that do not slide, compared with one step. At 100 they touch but never overlap. Range 5 to 100 %, default 55 %.",
					"annotation_name": "Steps Gate",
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
							"parameter_annotation_name": "Steps Gate",
							"parameter_info": "Length of notes that do not slide, compared with one step. At 100 they touch but never overlap. Range 5 to 100 %, default 55 %.",
							"parameter_initial": [
								55
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Gate %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 5.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Gate",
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
					"id": "obj-99",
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
					"text": "prepend param a_gate"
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
					"id": "obj-101",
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
					"varname": "a_level",
					"parameter_enable": 1,
					"annotation": "Velocity of notes without an accent. Accents are 45 higher, up to 127. Range 20 to 100, default 75.",
					"annotation_name": "Steps Velocity",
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
							"parameter_annotation_name": "Steps Velocity",
							"parameter_info": "Velocity of notes without an accent. Accents are 45 higher, up to 127. Range 20 to 100, default 75.",
							"parameter_initial": [
								75
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Steps Velocity",
							"parameter_mmax": 100.0,
							"parameter_mmin": 20.0,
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
						800,
						355,
						159,
						22
					],
					"text": "prepend param a_level"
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
					"id": "obj-104",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						290,
						78,
						15
					],
					"varname": "b_chromatic",
					"parameter_enable": 1,
					"annotation": "How the line slips into the next root. 0 uses notes of the scale, 100 half steps from outside it. Range 0 to 100 %, default 50 %.",
					"annotation_name": "Walk Chromatic",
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
							"parameter_annotation_name": "Walk Chromatic",
							"parameter_info": "How the line slips into the next root. 0 uses notes of the scale, 100 half steps from outside it. Range 0 to 100 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Chromatic %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Chromatic",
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
						930,
						355,
						187,
						22
					],
					"text": "prepend param b_chromatic"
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
					"id": "obj-107",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						290,
						78,
						15
					],
					"varname": "b_leaps",
					"parameter_enable": 1,
					"annotation": "0 walks by step wherever it can. More brings in chord notes, fifths and octaves. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Walk Leaps",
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
							"parameter_annotation_name": "Walk Leaps",
							"parameter_info": "0 walks by step wherever it can. More brings in chord notes, fifths and octaves. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Leaps %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Leaps",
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
					"id": "obj-108",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						159,
						22
					],
					"text": "prepend param b_leaps"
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
					"id": "obj-110",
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
					"varname": "b_skips",
					"parameter_enable": 1,
					"annotation": "Chance of a short, soft extra note between two steps. Range 0 to 100 %, default 12 %.",
					"annotation_name": "Walk Skips",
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
							"parameter_annotation_name": "Walk Skips",
							"parameter_info": "Chance of a short, soft extra note between two steps. Range 0 to 100 %, default 12 %.",
							"parameter_initial": [
								12
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Skips %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Skips",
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
					"id": "obj-111",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						159,
						22
					],
					"text": "prepend param b_skips"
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
					"id": "obj-113",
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
					"varname": "b_seed",
					"parameter_enable": 1,
					"annotation": "Picks another line over the same chords. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5. Range 0 to 127, default 2.",
					"annotation_name": "Walk Seed",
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
							"parameter_annotation_name": "Walk Seed",
							"parameter_info": "Picks another line over the same chords. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5. Range 0 to 127, default 2.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Seed",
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
					"id": "obj-114",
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
					"text": "prepend param b_seed"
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
					"id": "obj-116",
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
						380,
						78,
						15
					],
					"varname": "b_source",
					"parameter_enable": 1,
					"annotation": "Auto reads the chords from the notes you selected, if there are any, and otherwise plays Changes. Changes ignores the selected notes. Choices: Auto, Changes. Default Auto.",
					"annotation_name": "Walk Chords From",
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
							"parameter_annotation_name": "Walk Chords From",
							"parameter_enum": [
								"Auto",
								"Changes"
							],
							"parameter_info": "Auto reads the chords from the notes you selected, if there are any, and otherwise plays Changes. Changes ignores the selected notes. Choices: Auto, Changes. Default Auto.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Chords From",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "From",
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
					"id": "obj-117",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						166,
						22
					],
					"text": "prepend param b_source"
				}
			},
			{
				"box": {
					"id": "obj-118",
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
					"id": "obj-119",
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
					"varname": "b_changes",
					"parameter_enable": 1,
					"annotation": "The chords to walk through when none are read from the clip. They follow the key and scale of the clip, but i VII VI V is always minor. Fifths visits all seven chords of the key. Choices: I vi ii V, ii V I, I V vi IV, i VII VI V, Fifths, Blues, One chord. Default I vi ii V.",
					"annotation_name": "Walk Changes",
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
							"parameter_annotation_name": "Walk Changes",
							"parameter_enum": [
								"I vi ii V",
								"ii V I",
								"I V vi IV",
								"i VII VI V",
								"Fifths",
								"Blues",
								"One chord"
							],
							"parameter_info": "The chords to walk through when none are read from the clip. They follow the key and scale of the clip, but i VII VI V is always minor. Fifths visits all seven chords of the key. Choices: I vi ii V, ii V I, I V vi IV, i VII VI V, Fifths, Blues, One chord. Default I vi ii V.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Changes",
							"parameter_mmax": 6,
							"parameter_modmode": 0,
							"parameter_shortname": "Changes",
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
					"id": "obj-120",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						173,
						22
					],
					"text": "prepend param b_changes"
				}
			},
			{
				"box": {
					"id": "obj-121",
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
					"id": "obj-122",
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
					"varname": "b_pace",
					"parameter_enable": 1,
					"annotation": "Length of one chord of Changes. Fit takes one bar, or half a bar if the selected time is too short for all of them. Choices: Fit, 1/2, 1 bar, 2 bars. Default Fit.",
					"annotation_name": "Walk Chord Length",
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
							"parameter_annotation_name": "Walk Chord Length",
							"parameter_enum": [
								"Fit",
								"1/2",
								"1 bar",
								"2 bars"
							],
							"parameter_info": "Length of one chord of Changes. Fit takes one bar, or half a bar if the selected time is too short for all of them. Choices: Fit, 1/2, 1 bar, 2 bars. Default Fit.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Chord Length",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Pace",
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
					"id": "obj-123",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						445,
						152,
						22
					],
					"text": "prepend param b_pace"
				}
			},
			{
				"box": {
					"id": "obj-124",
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
					"id": "obj-125",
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
						380,
						78,
						15
					],
					"varname": "b_key",
					"parameter_enable": 1,
					"annotation": "The home note of Changes. Live follows the root of the clip's scale. Choices: Live, C, Db, D, Eb, E, F, Gb, G, Ab, A, Bb, B. Default Live.",
					"annotation_name": "Walk Key",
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
							"parameter_annotation_name": "Walk Key",
							"parameter_enum": [
								"Live",
								"C",
								"Db",
								"D",
								"Eb",
								"E",
								"F",
								"Gb",
								"G",
								"Ab",
								"A",
								"Bb",
								"B"
							],
							"parameter_info": "The home note of Changes. Live follows the root of the clip's scale. Choices: Live, C, Db, D, Eb, E, F, Gb, G, Ab, A, Bb, B. Default Live.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Key",
							"parameter_mmax": 12,
							"parameter_modmode": 0,
							"parameter_shortname": "Key",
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
					"id": "obj-126",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						445,
						145,
						22
					],
					"text": "prepend param b_key"
				}
			},
			{
				"box": {
					"id": "obj-127",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						670,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-128",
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
						380,
						78,
						15
					],
					"varname": "b_step",
					"parameter_enable": 1,
					"annotation": "Length of one step of the walk. 1/2 is a relaxed two-feel, 1/8 a running line. Choices: 1/2, 1/4, 1/8. Default 1/4.",
					"annotation_name": "Walk Step Length",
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
							"parameter_annotation_name": "Walk Step Length",
							"parameter_enum": [
								"1/2",
								"1/4",
								"1/8"
							],
							"parameter_info": "Length of one step of the walk. 1/2 is a relaxed two-feel, 1/8 a running line. Choices: 1/2, 1/4, 1/8. Default 1/4.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Step Length",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Step",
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
					"id": "obj-129",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						445,
						152,
						22
					],
					"text": "prepend param b_step"
				}
			},
			{
				"box": {
					"id": "obj-130",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						800,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-131",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						380,
						78,
						15
					],
					"varname": "b_swing",
					"parameter_enable": 1,
					"annotation": "Where notes between the beats fall: 50 is straight, 67 is triplet swing, 75 is dotted. Range 50 to 75 %, default 64 %.",
					"annotation_name": "Walk Swing",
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
							"parameter_annotation_name": "Walk Swing",
							"parameter_info": "Where notes between the beats fall: 50 is straight, 67 is triplet swing, 75 is dotted. Range 50 to 75 %, default 64 %.",
							"parameter_initial": [
								64
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Swing %",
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
					"id": "obj-132",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						445,
						159,
						22
					],
					"text": "prepend param b_swing"
				}
			},
			{
				"box": {
					"id": "obj-133",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						930,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-134",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						380,
						78,
						15
					],
					"varname": "b_gate",
					"parameter_enable": 1,
					"annotation": "Note length compared with the space until the next note. Range 10 to 100 %, default 88 %.",
					"annotation_name": "Walk Gate",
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
							"parameter_annotation_name": "Walk Gate",
							"parameter_info": "Note length compared with the space until the next note. Range 10 to 100 %, default 88 %.",
							"parameter_initial": [
								88
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Gate %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 10.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Gate",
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
					"id": "obj-135",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						445,
						152,
						22
					],
					"text": "prepend param b_gate"
				}
			},
			{
				"box": {
					"id": "obj-136",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						1060,
						425,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-137",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						470,
						78,
						15
					],
					"varname": "b_accent",
					"parameter_enable": 1,
					"annotation": "Makes beats 2 and 4 louder than 1 and 3. Range 0 to 100 %, default 40 %.",
					"annotation_name": "Walk Backbeat",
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
							"parameter_annotation_name": "Walk Backbeat",
							"parameter_info": "Makes beats 2 and 4 louder than 1 and 3. Range 0 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Backbeat %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Backbeat",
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
					"id": "obj-138",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						535,
						166,
						22
					],
					"text": "prepend param b_accent"
				}
			},
			{
				"box": {
					"id": "obj-139",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						20,
						515,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-140",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						470,
						78,
						15
					],
					"varname": "b_low",
					"parameter_enable": 1,
					"annotation": "The line never goes below this note. E0 is the lowest string of a bass. Range 12 to 72 note, default 28 note.",
					"annotation_name": "Walk Lowest Note",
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
							"parameter_annotation_name": "Walk Lowest Note",
							"parameter_info": "The line never goes below this note. E0 is the lowest string of a bass. Range 12 to 72 note, default 28 note.",
							"parameter_initial": [
								28
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Lowest Note",
							"parameter_mmax": 72.0,
							"parameter_mmin": 12.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Low",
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
					"id": "obj-141",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						535,
						145,
						22
					],
					"text": "prepend param b_low"
				}
			},
			{
				"box": {
					"id": "obj-142",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						150,
						515,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-143",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						470,
						78,
						15
					],
					"varname": "b_high",
					"parameter_enable": 1,
					"annotation": "The line never goes above this note, but it always has at least one octave to move in. Range 24 to 96 note, default 52 note.",
					"annotation_name": "Walk Highest Note",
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
							"parameter_annotation_name": "Walk Highest Note",
							"parameter_info": "The line never goes above this note, but it always has at least one octave to move in. Range 24 to 96 note, default 52 note.",
							"parameter_initial": [
								52
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Highest Note",
							"parameter_mmax": 96.0,
							"parameter_mmin": 24.0,
							"parameter_modmode": 4,
							"parameter_shortname": "High",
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
					"id": "obj-144",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						535,
						152,
						22
					],
					"text": "prepend param b_high"
				}
			},
			{
				"box": {
					"id": "obj-145",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						280,
						515,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-146",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						470,
						78,
						15
					],
					"varname": "b_level",
					"parameter_enable": 1,
					"annotation": "Velocity in the middle, before Backbeat. Range 1 to 127, default 92.",
					"annotation_name": "Walk Velocity",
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
							"parameter_annotation_name": "Walk Velocity",
							"parameter_info": "Velocity in the middle, before Backbeat. Range 1 to 127, default 92.",
							"parameter_initial": [
								92
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Walk Velocity",
							"parameter_mmax": 127.0,
							"parameter_mmin": 1.0,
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
					"id": "obj-147",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						535,
						159,
						22
					],
					"text": "prepend param b_level"
				}
			},
			{
				"box": {
					"id": "obj-148",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						410,
						515,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-149",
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
						470,
						78,
						15
					],
					"varname": "b_meter",
					"parameter_enable": 1,
					"annotation": "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device. Choices: Live, 4/4, 3/4, 5/4, 6/8, 7/8, 9/8, 12/8. Default Live.",
					"annotation_name": "Walk Meter",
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
							"parameter_annotation_name": "Walk Meter",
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
							"parameter_longname": "Walk Meter",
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
					"id": "obj-150",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						535,
						159,
						22
					],
					"text": "prepend param b_meter"
				}
			},
			{
				"box": {
					"id": "obj-151",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"float"
					],
					"patching_rect": [
						540,
						515,
						47,
						22
					],
					"text": "t b f"
				}
			},
			{
				"box": {
					"id": "obj-152",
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
					"annotation": "Choose a page of controls in the selected mode. Steps pages in order are Line, Pitch, Time, Play. Walk pages in order are Line, Roots, Feel, Range.",
					"annotation_name": "Page",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						70,
						61,
						78,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Page",
							"parameter_enum": [
								"1",
								"2",
								"3",
								"4"
							],
							"parameter_info": "Choose a page of controls in the selected mode. Steps pages in order are Line, Pitch, Time, Play. Walk pages in order are Line, Roots, Feel, Range.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_invisible": 2,
							"parameter_linknames": 0,
							"parameter_longname": "Page",
							"parameter_mmax": 3,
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
					"id": "obj-153",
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
					"id": "obj-154",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1000,
						520,
						420,
						120
					],
					"code": "inlets = 1; outlets = 0;\nvar PAGES = [[\"a_density\", \"label_a_density\", \"a_slide\", \"label_a_slide\", \"a_accent\", \"label_a_accent\", \"a_seed\", \"label_a_seed\"], [\"a_colour\", \"label_a_colour\", \"a_jumps\", \"label_a_jumps\", \"a_root\", \"label_a_root\", \"a_scale\", \"label_a_scale\"], [\"a_steps\", \"label_a_steps\", \"a_step\", \"label_a_step\", \"a_swing\", \"label_a_swing\", \"a_turn\", \"label_a_turn\"], [\"a_vary\", \"label_a_vary\", \"a_gate\", \"label_a_gate\", \"a_level\", \"label_a_level\"], [\"b_chromatic\", \"label_b_chromatic\", \"b_leaps\", \"label_b_leaps\", \"b_skips\", \"label_b_skips\", \"b_seed\", \"label_b_seed\"], [\"b_source\", \"label_b_source\", \"b_changes\", \"label_b_changes\", \"b_pace\", \"label_b_pace\", \"b_key\", \"label_b_key\"], [\"b_step\", \"label_b_step\", \"b_swing\", \"label_b_swing\", \"b_gate\", \"label_b_gate\", \"b_accent\", \"label_b_accent\"], [\"b_low\", \"label_b_low\", \"b_high\", \"label_b_high\", \"b_level\", \"label_b_level\", \"b_meter\", \"label_b_meter\"]];\nvar mode = 0, current = 0;\nfunction param(id, value) { mode = value; page.call(this, current); }\nfunction page(value) {\n  current = value;\n  var visible = current + mode * PAGES.length / 2;\n  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {\n    var control = this.patcher.getnamed(PAGES[i][j]);\n    if (control) control.hidden = i === visible ? 0 : 1;\n  }\n}\n",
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
					"id": "obj-155",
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
					"id": "obj-156",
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
					"id": "obj-157",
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
					"id": "obj-158",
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
					"id": "obj-159",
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
					"id": "obj-160",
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
					"id": "obj-161",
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
					"id": "obj-162",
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
					"id": "obj-163",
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
					"id": "obj-164",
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
					"id": "obj-165",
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
					"text": "activebgoncolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-166",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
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
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-118",
						1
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
						"obj-118",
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
						"obj-117",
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
						"obj-119",
						0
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
						1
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
						"obj-121",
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
						"obj-120",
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
						"obj-120",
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
						"obj-122",
						0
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
						1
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
						"obj-124",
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
						"obj-123",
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
						"obj-123",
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
						"obj-125",
						0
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
						1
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
						"obj-127",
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
						"obj-126",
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
						"obj-126",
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
						"obj-128",
						0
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
						1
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
						"obj-130",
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
						"obj-129",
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
						"obj-129",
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
						"obj-131",
						0
					],
					"destination": [
						"obj-133",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-133",
						1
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
						"obj-133",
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
						"obj-132",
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
						"obj-132",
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
						"obj-134",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-136",
						1
					],
					"destination": [
						"obj-135",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-136",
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
						"obj-135",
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
						"obj-135",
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
						"obj-137",
						0
					],
					"destination": [
						"obj-139",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-139",
						1
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-139",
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
						"obj-138",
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
						"obj-138",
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
						"obj-140",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-142",
						1
					],
					"destination": [
						"obj-141",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-142",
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
						"obj-141",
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
						"obj-141",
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
						"obj-143",
						0
					],
					"destination": [
						"obj-145",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						1
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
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
						"obj-144",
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
						"obj-144",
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
						"obj-146",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						1
					],
					"destination": [
						"obj-147",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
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
						"obj-147",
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
						"obj-147",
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
						"obj-149",
						0
					],
					"destination": [
						"obj-151",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						1
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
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
						"obj-150",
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
						"obj-150",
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
						"obj-152",
						0
					],
					"destination": [
						"obj-153",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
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
						"obj-154",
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
						"obj-155",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-155",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-156",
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
						"obj-155",
						4
					],
					"destination": [
						"obj-157",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-157",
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
						"obj-155",
						3
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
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
						"obj-155",
						2
					],
					"destination": [
						"obj-159",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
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
						"obj-155",
						3
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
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
						"obj-155",
						1
					],
					"destination": [
						"obj-161",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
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
						"obj-155",
						5
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-162",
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
						"obj-155",
						3
					],
					"destination": [
						"obj-163",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-163",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-155",
						5
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-162",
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
						"obj-163",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-162",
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
						"obj-163",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-164",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-162",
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
						"obj-163",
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
						"obj-158",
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
						"obj-159",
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
						"obj-160",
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
						"obj-161",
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
						"obj-162",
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
						"obj-163",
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
						"obj-158",
						0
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
						"obj-159",
						0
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
						"obj-160",
						0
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
						"obj-161",
						0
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
						"obj-162",
						0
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
						"obj-163",
						0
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
						"obj-158",
						0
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
						"obj-159",
						0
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
						"obj-160",
						0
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
						"obj-161",
						0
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
						"obj-162",
						0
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
						"obj-163",
						0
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
						"obj-158",
						0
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
						"obj-159",
						0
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
						"obj-160",
						0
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
						"obj-161",
						0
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
						"obj-162",
						0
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
						"obj-163",
						0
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
						"obj-158",
						0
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
						"obj-159",
						0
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
						"obj-160",
						0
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
						"obj-161",
						0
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
						"obj-164",
						0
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
						"obj-158",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-162",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-163",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-155",
						5
					],
					"destination": [
						"obj-165",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-165",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-155",
						3
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-166",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-56": [
				"Mode",
				"Mode",
				0
			],
			"obj-59": [
				"Steps Density %",
				"Density",
				0
			],
			"obj-62": [
				"Steps Slide %",
				"Slide",
				0
			],
			"obj-65": [
				"Steps Accent %",
				"Accent",
				0
			],
			"obj-68": [
				"Steps Seed",
				"Seed",
				0
			],
			"obj-71": [
				"Steps Colour %",
				"Colour",
				0
			],
			"obj-74": [
				"Steps Jumps %",
				"Jumps",
				0
			],
			"obj-77": [
				"Steps Root Note",
				"Root",
				0
			],
			"obj-80": [
				"Steps Scale",
				"Scale",
				0
			],
			"obj-83": [
				"Steps Steps",
				"Steps",
				0
			],
			"obj-86": [
				"Steps Step Length",
				"Step",
				0
			],
			"obj-89": [
				"Steps Swing %",
				"Swing",
				0
			],
			"obj-92": [
				"Steps Turn steps",
				"Turn",
				0
			],
			"obj-95": [
				"Steps Vary %",
				"Vary",
				0
			],
			"obj-98": [
				"Steps Gate %",
				"Gate",
				0
			],
			"obj-101": [
				"Steps Velocity",
				"Velocity",
				0
			],
			"obj-104": [
				"Walk Chromatic %",
				"Chromatic",
				0
			],
			"obj-107": [
				"Walk Leaps %",
				"Leaps",
				0
			],
			"obj-110": [
				"Walk Skips %",
				"Skips",
				0
			],
			"obj-113": [
				"Walk Seed",
				"Seed",
				0
			],
			"obj-116": [
				"Walk Chords From",
				"From",
				0
			],
			"obj-119": [
				"Walk Changes",
				"Changes",
				0
			],
			"obj-122": [
				"Walk Chord Length",
				"Pace",
				0
			],
			"obj-125": [
				"Walk Key",
				"Key",
				0
			],
			"obj-128": [
				"Walk Step Length",
				"Step",
				0
			],
			"obj-131": [
				"Walk Swing %",
				"Swing",
				0
			],
			"obj-134": [
				"Walk Gate %",
				"Gate",
				0
			],
			"obj-137": [
				"Walk Backbeat %",
				"Backbeat",
				0
			],
			"obj-140": [
				"Walk Lowest Note",
				"Low",
				0
			],
			"obj-143": [
				"Walk Highest Note",
				"High",
				0
			],
			"obj-146": [
				"Walk Velocity",
				"Velocity",
				0
			],
			"obj-149": [
				"Walk Meter",
				"Meter",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Mode",
						"Steps Density %",
						"Steps Slide %",
						"Steps Accent %",
						"Steps Colour %",
						"Steps Jumps %",
						"Steps Vary %",
						"Steps Root Note"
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
				"1": {
					"index": 1,
					"name": "Steps",
					"parameters": [
						"Steps Seed",
						"Steps Scale",
						"Steps Steps",
						"Steps Step Length",
						"Steps Swing %",
						"Steps Turn steps",
						"Steps Gate %",
						"Steps Velocity"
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
					"name": "Walk 1",
					"parameters": [
						"Walk Chromatic %",
						"Walk Leaps %",
						"Walk Skips %",
						"Walk Swing %",
						"Walk Changes",
						"Walk Lowest Note",
						"Walk Step Length",
						"Walk Seed"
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
					"name": "Walk 2",
					"parameters": [
						"Walk Chords From",
						"Walk Chord Length",
						"Walk Key",
						"Walk Gate %",
						"Walk Backbeat %",
						"Walk Highest Note",
						"Walk Velocity",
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
						"Walk Meter",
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
			"amxdtype": 1851877223,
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
