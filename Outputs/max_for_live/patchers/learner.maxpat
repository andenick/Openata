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
		"description": "Learns how the selected notes move and writes new ones in the same style, from as few as eight notes. No Live tool learns from your clip, and a limit keeps Learner from copying it.",
		"digest": "Learns how the selected notes move and writes new ones in the same style, from as few as eight notes. No Live tool learns from your clip, and a limit keeps Learner from copying it.",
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
					"text": "Learner, Common Tone. Learns how the selected notes move and writes new ones in the same style, from as few as eight notes. No Live tool learns from your clip, and a limit keeps Learner from copying it. MIT OR Apache-2.0."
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
					"filename": "ct-learner-display-94f4364d.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-learner-display-94f4364d.js",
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
					"code": "// Learner, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"novelty\": 40, \"memory\": 3, \"copies\": 4, \"keep\": 0, \"density\": 0, \"phrase\": 1, \"ending\": 1, \"seed\": 1, \"link\": 50, \"range\": 2, \"meter\": 0};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\nvar GENERATOR = false;\n// MIDI Tool prelude. The device defines run(notes, ctx, P): a pure function that returns the notes to write.\n// The whole answer happens inside the notes() call, because Live refuses a late or missing reply.\ninlets = 1; outlets = 2;\nvar ctx = {}, reply = new Dict();\nfunction readDict(name) { return JSON.parse(new Dict(name).stringify()); }\nfunction context(name) { ctx = readDict(name); }\nfunction notes(name) {\n  var given = [].concat(readDict(name).notes || []), result;\n  try { result = run(given.map(copy), withDefaults(ctx), P); }\n  catch (e) { error(\"Common Tone: \" + e + \"\\n\"); result = GENERATOR ? [] : given; }\n  reply.parse(JSON.stringify({ notes: tidy(result) }));\n  outlet(0, \"dictionary\", reply.name);\n}\nfunction show(name, list) { outlet(1, [\"show\", name].concat(list)); }\nfunction copy(n) { var r = {}, k; for (k in n) r[k] = n[k]; return r; }\n// Live leaves parts of the context out in some versions, so fill the gaps.\nfunction withDefaults(c) {\n  var clip = c.clip || {}, grid = c.grid || {}, scale = c.scale || {}, start = clip.time_selection_start || 0;\n  return {\n    start: start, end: clip.time_selection_end > start ? clip.time_selection_end : start + 4,\n    grid: grid.interval > 0 ? grid.interval : 0.25, seed: fold(c.seed || 0),\n    scaleOn: !!scale.scale_mode, root: scale.root_note || 0, intervals: [].concat(scale.scale_intervals || [0, 2, 4, 5, 7, 9, 11]),\n    scaleName: scale.scale_name || \"\"\n  };\n}\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\n// Live rejects the whole reply if one note is malformed. Drop what cannot be a note, clamp the rest.\nfunction tidy(list) {\n  var out = [], seen = {}, i, n;\n  for (i = 0; i < list.length; i++) {\n    n = list[i];\n    if (!isFinite(n.pitch) || !isFinite(n.start_time) || !isFinite(n.duration) || n.pitch < 0 || n.pitch > 127) continue;\n    n.pitch = Math.round(n.pitch); n.duration = Math.max(1 / 256, n.duration);\n    n.velocity = limit(isFinite(n.velocity) ? n.velocity : 100, 1, 127);\n    if (n.probability !== undefined) n.probability = limit(n.probability, 0, 1);\n    if (n.velocity_deviation !== undefined) n.velocity_deviation = limit(n.velocity_deviation, -127, 127);\n    if (n.note_id !== undefined) { if (seen[n.note_id]) delete n.note_id; else seen[n.note_id] = true; }\n    out.push(n);\n  }\n  return out;\n}\n// A whole number of any size as 32 bits, in which every digit still counts. Below 2^32 nothing changes. How large Live's own seeds get is not documented.\nfunction fold(v) { return (v % 4294967296 ^ Math.floor(v / 4294967296)) >>> 0; }\n// Repeatable random numbers from 0 to 1. Never use Math.random: the result must only change when the user acts.\n// The product is taken in two halves, because in one piece it would lose its low digits, and neighbouring large seeds would all give the same numbers.\nfunction random(seed) {\n  var u = fold(seed + 1), s = ((u & 65535) * 2654435761 + (u >>> 16) * 31153 % 65536 * 65536) >>> 0 || 1, i;\n  function next() { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }\n  for (i = 0; i < 4; i++) next();\n  return next;\n}\n// Nearest pitch in Live's current scale; ties go down.\nfunction toScale(pitch, c) {\n  if (!c.scaleOn) return pitch;\n  for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (c.intervals.indexOf((((pitch + s * d - c.root) % 12) + 12) % 12) >= 0) return pitch + s * d;\n  return pitch;\n}\n// A Markov model of variable order. The next note is guessed from the longest remembered context, and each context passes part of\n// the probability down to the next shorter one: \"escape method C\" of A. Moffat, \"Implementing the PPM data compression scheme\",\n// IEEE Trans. Communications 38 (1990), after J. Cleary and I. Witten (1984). Pitch and rhythm are separate viewpoints that know the\n// place in the bar: D. Conklin and I. Witten, \"Multiple viewpoint systems for music prediction\", J. New Music Research 24 (1995).\n// Below all contexts lies a preference for small steps. The bound on literal quotation is the idea of A. Papadopoulos, P. Roy and\n// F. Pachet, \"Avoiding plagiarism in Markov sequence generation\", AAAI 2014, done here step by step instead of with an automaton.\nvar TICKS = 24, MOST = 4000;                                 // ticks per beat: 1/32 notes and 1/16 triplets both fall on whole ticks\n\nfunction run(notes, ctx, P) {\n  var src = listen(notes, ctx), rnd = random((P.seed || ctx.seed) % 1024);\n  if (!src) { show(\"info\", [0, 0]); return notes; }\n  var from = ctx.start, to = Math.max(ctx.end, Math.ceil(src.list[src.n - 1].at / TICKS + 1e-6));\n  var cut = P.keep ? from + Math.round((to - from) * P.keep / 100 * (to - from < 4 ? 4 : 1)) / (to - from < 4 ? 4 : 1) : from;\n  var first = src.list.filter(function (e) { return e.at >= cut * TICKS - 1; })[0];\n  var out = src.list.filter(function (e) { return e.at < cut * TICKS - 1; }).map(function (e) { return { at: e.at, token: e.token, kept: true }; }), kept = out.length;\n  var longest = cut < to - 1e-6 ? write(out, src, first ? first.at : Math.round(cut * TICKS), Math.round(to * TICKS), P, ctx, rnd) : 0;\n  picture(src, out, kept, longest);\n  return play(out.slice(kept), src, from, to, notes.filter(function (n) { return n.mute || snap(n.start_time) < cut * TICKS - 1; }), rnd);\n}\n\n// ---------------------------------------------------------------- what the clip says\n// The nearest 1/32 or 1/16-triplet place. How far off it was played is kept, and given back when the note is written.\nfunction snap(t) { var a = Math.round(t * 8) / 8, b = Math.round(t * 6) / 6; return Math.round((Math.abs(t - a) <= Math.abs(t - b) + 1e-9 ? a : b) * TICKS); }\nfunction listen(notes, ctx) {\n  var list = [], names = {}, low = 127, high = 0, single = true, apart = true, last = 0, i;\n  notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {\n    var e = list[list.length - 1], at = snap(n.start_time);\n    if (e && e.at === at) { if (e.pitches.indexOf(n.pitch) < 0) { e.notes.push(n); e.pitches.push(n.pitch); } } else list.push({ at: at, notes: [n], pitches: [n.pitch] });\n    low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); last = Math.max(last, n.start_time + n.duration);\n    names[n.pitch % 12] = (names[n.pitch % 12] || 0) + n.duration;\n  });\n  if (list.length < 2) return null;\n  // Where is home? The note names that last longest, with extra weight for the first note and some for the last.\n  var all = 0, name; for (name in names) all += names[name];\n  names[list[0].pitches[0] % 12] += all / 4; names[list[list.length - 1].pitches[0] % 12] += all / 8;\n  // The clip is heard as a loop, so its last note leads to its first. This matters most in short clips.\n  var body = Math.max(last, list[list.length - 1].at / TICKS + 0.01) - ctx.start, loop = body <= 1.05 ? 1 : body <= 2.05 ? 2 : Math.ceil((body - 0.05) / barBeats(P.meter)) * barBeats(P.meter);\n  list.forEach(function (e, i) {\n    e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); e.pitches.sort(function (a, b) { return a - b; });\n    e.token = e.pitches.join(); e.beat = mod(e.at, TICKS); e.bar = mod(e.at, barBeats(P.meter) * TICKS);\n    e.gap = i + 1 < list.length ? list[i + 1].at - e.at : Math.max(3, Math.round((ctx.start + loop) * TICKS) + list[0].at - Math.round(ctx.start * TICKS) - e.at);\n    if (e.pitches.length > 1) single = false;\n    if (i + 1 < list.length) e.notes.forEach(function (n) { if (n.start_time + n.duration > list[i + 1].notes[0].start_time + 0.06) apart = false; });\n  });\n  return { list: list, n: list.length, low: low, high: high, names: names, single: single, apart: apart };\n}\nfunction mod(a, b) { return ((a % b) + b) % b; }\n\n// ---------------------------------------------------------------- the model\nfunction build(src, P, ctx) {\n  var m = { after: {}, gaps: {}, places: {}, options: [], index: {}, prior: {}, base: {}, rhythm: {} }, list = src.list, n = src.n, i, k, p;\n  var option = function (token, pitches) { if (m.index[token] === undefined) { m.index[token] = m.options.length; m.options.push(pitches); } };\n  var file = function (table, key, i) { (table[key] = table[key] || []).push(i); };\n  src.positions = [];\n  for (i = 0; i < n; i++) {\n    var e = list[i], key = \"\", before = list[(i + n - 1) % n].gap;\n    option(e.token, e.pitches); e.option = m.index[e.token]; file(src.positions, e.option, i);\n    for (k = 1; k <= P.memory; k++) { key = list[(i + k * n - k) % n].token + \"|\" + key; file(m.after, key, i); }\n    file(m.gaps, \"\", i);\n    file(m.gaps, \"b\" + e.beat, i); file(m.gaps, \"bg\" + e.beat + \"_\" + before, i);\n    file(m.gaps, \"m\" + e.bar, i); file(m.gaps, \"mg\" + e.bar + \"_\" + before, i);\n    m.places[e.beat] = true;\n  }\n  // A line of single notes may also use notes that the clip does not have. Chords and drums keep to what they heard.\n  if (src.single) for (p = Math.max(0, src.low - P.range); p <= Math.min(127, src.high + P.range); p++) if (ctx.scaleOn ? toScale(p, ctx) === p : src.names[p % 12]) option(String(p), [p]);\n  m.counts = []; m.seen = {}; m.steps = []; m.usual = [];\n  list.forEach(function (e) { if (m.seen[e.gap] === undefined) { m.seen[e.gap] = m.steps.length; m.steps.push(e.gap); m.usual.push(0); } m.usual[m.seen[e.gap]] += 1 / n; });\n  return m;\n}\n// Adds one context's counts to a distribution. Novelty bends the share that is passed down. Method C counts how many different\n// notes followed; because ours are weighted by place, we take their effective number, 1 / sum of squared shares.\nfunction blend(p, counts, total, seen, bend) {\n  var squared = 0, i;\n  for (i = 0; i < counts.length; i++) squared += counts[i] * counts[i];\n  var kinds = total * total / squared, escape = Math.pow(kinds / (seen + kinds), bend);\n  for (i = 0; i < p.length; i++) p[i] = escape * p[i] + (1 - escape) * counts[i] / total;\n}\nfunction even(p) { var s = p.reduce(function (a, b) { return a + b; }, 0) || 1; return p.map(function (v) { return v / s; }); }\nfunction pick(p, rnd) {\n  var r = rnd() * p.reduce(function (a, b) { return a + b; }, 0), i;\n  for (i = 0; i < p.length; i++) if (p[i] > 0 && (r -= p[i]) <= 0) return i;\n  for (i = p.length - 1; i >= 0; i--) if (p[i] > 0) return i;\n  return -1;\n}\nfunction pitchOdds(m, src, past, at, P, bend) {\n  var prev = past.length ? m.options[m.index[past[past.length - 1]]] : null, top = prev && prev[prev.length - 1], link = P.link / 100, beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), key = \"\", k, i;\n  if (!m.prior[top]) m.prior[top] = even(m.options.map(function (o) { var d = top === null ? 0 : Math.abs(o[o.length - 1] - top); return d ? Math.exp(-d / 4) : 0.4; }));\n  var p = m.prior[top].slice();\n  for (k = 0; k <= P.memory && k <= past.length; k++) {\n    if (k) key = past[past.length - k] + \"|\" + key;\n    // The counts without a preceding note depend only on the place in the bar.\n    var base = m.base[bar];\n    if (!k && base) { blend(p, base.counts, base.total, base.seen, bend); continue; }\n    var list = k ? m.after[key] : m.gaps[\"\"], total = 0, there = 0;\n    if (!list) break;\n    var counts = k ? m.counts : [];\n    for (i = 0; i < p.length; i++) counts[i] = 0;\n    for (i = 0; i < list.length; i++) {\n      var e = src.list[list[i]], fit = (e.beat === beat ? 0.4 : 0) + (e.bar === bar ? 0.6 : 0), w = 1 + link * (10 * fit - 0.8), o = e.option;\n      counts[o] += w; total += w; there += fit;\n    }\n    // A context that was heard elsewhere in the bar says less, by as much as Link asks.\n    var seen = list.length * (1 - 0.9 * link) + 0.9 * link * there;\n    if (!k) m.base[bar] = { counts: counts, total: total, seen: seen };\n    blend(p, counts, total, seen, bend);\n  }\n  return p;\n}\nfunction gapOdds(m, src, at, before, P, bend) {\n  var beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), seen = m.seen, gaps = m.steps, last = m.rhythm[bar];\n  if (last && last.before === before) return last;\n  var p = m.usual.slice();\n  [\"b\" + beat, \"bg\" + beat + \"_\" + before, \"m\" + bar, \"mg\" + bar + \"_\" + before].forEach(function (key) {\n    var list = m.gaps[key], counts;\n    if (!list) return;\n    counts = gaps.map(function () { return 0; });\n    list.forEach(function (i) { counts[seen[src.list[i].gap]]++; });\n    blend(p, counts, list.length, list.length, bend);\n  });\n  // Density tilts towards short or long steps. Landing where the clip never plays is unlikely.\n  return m.rhythm[bar] = { before: before, gaps: gaps, p: p.map(function (v, i) { return v * Math.pow(gaps[i] / TICKS, -P.density / 100 * 2) * (m.places[mod(at + gaps[i], TICKS)] ? 1 : 0.05); }) };\n}\n\n// ---------------------------------------------------------------- writing\n// Only positions with the same pitch or chord can end a matching run. Alternate two rows and clear only the entries used last time.\nfunction runs(src) { return { lengths: src.list.map(function () { return 0; }), positions: [], longest: 0 }; }\nfunction follow_(src, run_, gap, option, next) {\n  var i, j, prev, n;\n  for (i = 0; i < next.positions.length; i++) next.lengths[next.positions[i]] = 0;\n  next.positions = src.positions[option] || []; next.longest = 0;\n  for (i = 0; i < next.positions.length; i++) {\n    j = next.positions[i]; prev = j ? j - 1 : src.n - 1;\n    n = 1 + (gap === src.list[prev].gap ? run_.lengths[prev] : 0);\n    next.lengths[j] = n;\n    if (n > next.longest) next.longest = n;\n  }\n}\n// Options that would make a run longer than the limit.\nfunction barred(src, run_, gap, limit_) {\n  var out = {}, j;\n  if (run_.longest < limit_) return out;\n  for (var i = 0; i < run_.positions.length; i++) {\n    j = run_.positions[i];\n    if (run_.lengths[j] >= limit_ && src.list[j].gap === gap) out[src.list[(j + 1) % src.n].option] = true;\n  }\n  return out;\n}\nfunction write(out, src, start, stop, P, ctx, rnd) {\n  var m = build(src, P, ctx), bend = Math.pow(2, 1 - P.novelty / 25), run_ = runs(src), most = 0, kept = out.length, form = [0, 4, 8, 16][P.phrase] * TICKS, origin = Math.round(ctx.start * TICKS);\n  var past = (kept ? out : src.list).slice(-P.memory).map(function (e) { return e.token; }), at = start, gap = kept ? start - out[kept - 1].at : 0, before = src.list[src.n - 1].gap, forced = null, older = 0, back = runs(src);\n  while (at < stop && out.length < MOST) {\n    var bar = barred(src, run_, gap, P.copies), option = forced && !bar[m.index[forced]] ? m.index[forced] : -1;\n    if (option < 0) {\n      var p = pitchOdds(m, src, past, at, P, bend), any = p.map(function (v, i) { return bar[i] ? 0 : v; }), i = pick(any, rnd);\n      if (i < 0) {\n        // Every note here would extend a copy, as in a line on one pitch: rest once instead.\n        if (out.length > kept && at + gap < stop) { at += gap; gap *= 2; forced = null; continue; }\n        i = pick(p, rnd);\n      }\n      option = i;\n    }\n    var token = m.options[option].join();\n    out.push({ at: at, token: token, option: option, gap: gap });\n    if (run_.longest > most) most = run_.longest;\n    follow_(src, run_, gap, option, back);\n    var swap = back; back = run_; run_ = swap;\n    past.push(token); if (past.length > P.memory) past.shift();\n    // The next time: from the phrase before, if this phrase repeats it, or from the model.\n    forced = null;\n    var next = 0, phrase = form && Math.floor((at - origin) / form);\n    if (form && (phrase % 2 || mod(at - origin, form) + TICKS >= form)) {\n      while (older < out.length && out[older].at + form <= at) older++;\n      var o = out[older], t = o && o.at + form;\n      if (o && Math.floor((t - origin) / form) % 2 && mod(t - origin, form) < form / 2 && older < out.length - 1) { next = t - at; forced = o.token; }\n    }\n    if (!next) { var g = gapOdds(m, src, at, before, P, bend); next = g.gaps[pick(g.p, rnd)]; }\n    before = gap = next; at += next;\n  }\n  // Home can change the last note. Only its row needs to be checked again for the display.\n  if (P.ending && out.length > kept) {\n    home(out, src, P, ctx, m, back, stop);\n    var last = out[out.length - 1];\n    follow_(src, back, last.gap, last.option, run_);\n  }\n  return Math.max(most, run_.longest);\n}\n// Ends on the root (or the first chord, if there is a beat of room; a drum loop has none), in the nearest place that the limit on copies allows.\nfunction home(out, src, P, ctx, m, back, stop) {\n  var last = out[out.length - 1], bar = barred(src, back, last.gap, P.copies), names = src.names, want = ctx.scaleOn ? mod(ctx.root, 12) : 0, best = null, p;\n  if (!src.single) { if (stop - last.at >= TICKS && !bar[src.list[0].option]) { last.token = src.list[0].token; last.option = src.list[0].option; } return; }\n  if (!ctx.scaleOn) for (p in names) if (!names[want] || names[p] > names[want]) want = +p;\n  for (p = Math.max(0, src.low - 11); p <= Math.min(127, src.high + 11); p++) if (p % 12 === want && !bar[m.index[p]]) {\n    var outside = Math.max(0, src.low - p, p - src.high), cost = Math.abs(p - last.token) + 3 * outside;\n    if (best === null || cost < best[1]) best = [p, cost];\n  }\n  if (best) { last.token = String(best[0]); last.option = m.index[last.token]; }\n}\n\n// ---------------------------------------------------------------- from tokens back to notes\n// Length, velocity and the played offset come from a note of the clip: a chord from the same chord, a single note from one in the\n// same place in the bar, or else on the same part of the beat, and there rather from one on the same pitch.\nfunction play(out, src, from, to, result, rnd) {\n  var like = {}, file = function (key, e) { (like[key] = like[key] || []).push(e); };\n  src.list.forEach(function (e) { if (e.notes.length > 1) file(e.token, e); else { file(\"m\" + e.bar, e); file(\"b\" + e.beat, e); file(\"any\", e); } });\n  out.forEach(function (o, i) {\n    var pitches = o.token.split(\",\").map(Number), beat = mod(o.at, TICKS), bar = mod(o.at, barBeats(P.meter) * TICKS), best = null, most = -1;\n    (pitches.length > 1 ? like[o.token] : like[\"m\" + bar] || like[\"b\" + beat] || like.any).forEach(function (e) {\n      var s = (e.token === o.token ? 2 : 0) + (e.bar === bar ? 2 : 0) + (e.beat === beat ? 2 : 0) + rnd();\n      if (s > most) { most = s; best = e; }\n    });\n    var next = out[i + 1] ? out[i + 1].at / TICKS : to, start = o.at / TICKS;\n    pitches.forEach(function (p, k) {\n      var model = best.notes[Math.min(k, best.notes.length - 1)], n = copy(model), room = next - start, ratio = n.duration * TICKS / best.gap;\n      delete n.note_id;\n      n.pitch = p; n.start_time = Math.max(from, start + (best.beat === beat ? model.start_time - best.at / TICKS : 0));\n      if (src.apart) n.duration = ratio > 0.8 ? Math.min(ratio, 1) * room : Math.min(n.duration, room);\n      if (!out[i + 1] && src.single) n.duration = Math.max(n.duration, Math.min(room, 1) * 0.9);\n      n.duration = Math.max(1 / 32, Math.min(n.duration, to - n.start_time));\n      result.push(n);\n    });\n  });\n  return lift(result, src.apart);\n}\n// Ends each note before the same pitch starts again. In a line, no note runs into the next.\nfunction lift(notes, line) {\n  var next = {}, group = Infinity, after = Infinity, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });\n  for (var i = 0; i < late.length; i++) {\n    var n = late[i], s = next[n.pitch];\n    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);\n    next[n.pitch] = n.start_time;\n    if (!line || n.mute) continue;\n    if (group - n.start_time > 0.06) after = group;            // notes closer than this are one chord\n    group = n.start_time;\n    if (n.start_time + n.duration > after) n.duration = Math.max(1 / 256, after - n.start_time);\n  }\n  return notes;\n}\n// For the display: how often each pair of notes follows each other, in the clip and in the new part, and the longest copy.\nfunction picture(src, out, kept, most) {\n  var tokens = {}, order = [];\n  src.list.concat(out).forEach(function (e) { if (!tokens[e.token]) { tokens[e.token] = 1; order.push(e.token); } });\n  order.sort(function (a, b) { var x = a.split(\",\"), y = b.split(\",\"); return x[x.length - 1] - y[y.length - 1] || x[0] - y[0]; });\n  order.forEach(function (t, i) { tokens[t] = i; });\n  var pairs = function (list) { var c = {}, l = []; for (var i = 1; i < list.length; i++) { var k = tokens[list[i - 1].token] * 1000 + tokens[list[i].token]; c[k] = (c[k] || 0) + 1; } for (var k in c) l.push([Math.floor(k / 1000), k % 1000, c[k]]); l.sort(function (a, b) { return b[2] - a[2]; }); return [].concat.apply([order.length], l.slice(0, 60)); };\n  show(\"heard\", pairs(src.list)); show(\"wrote\", pairs(out.slice(kept))); show(\"info\", [most, out.length - kept]);\n}\n\n// Transport and clip positions count quarter notes, regardless of denominator.\nvar liveNum = 4, liveDen = 4;\nfunction hostNum(v) { if (v > 0) liveNum = v; }\nfunction hostDen(v) { if (v > 0) liveDen = v; }\nfunction barBeats(choice) {\n  if (choice) return [0, 4, 3, 5, 3, 3.5, 4.5, 6][choice];\n  var clip = typeof ctx !== \"undefined\" && ctx.clip || {};\n  if (clip.signature_numerator > 0 && clip.signature_denominator > 0)\n    return 4 * clip.signature_numerator / clip.signature_denominator;\n  return 4 * liveNum / liveDen;\n}\n",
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
					"varname": "label_novelty"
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
					"varname": "label_memory"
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
					"varname": "label_copies"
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
					"varname": "label_link"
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
					"varname": "label_range"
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
					"varname": "label_keep",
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
					"varname": "label_density",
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
					"varname": "label_phrase",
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
					"varname": "label_ending",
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
					"varname": "novelty",
					"parameter_enable": 1,
					"annotation": "How readily it leaves the learned paths. Low stays close to moves heard in the clip, high makes new ones. Range 0 to 100 %, default 40 %.",
					"annotation_name": "Novelty",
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
							"parameter_annotation_name": "Novelty",
							"parameter_info": "How readily it leaves the learned paths. Low stays close to moves heard in the clip, high makes new ones. Range 0 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Novelty %",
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
						159,
						22
					],
					"text": "prepend param novelty"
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
					"varname": "memory",
					"parameter_enable": 1,
					"annotation": "How many notes back it looks before it chooses the next. Higher keeps longer figures together. Range 1 to 6 notes, default 3 notes.",
					"annotation_name": "Memory",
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
							"parameter_annotation_name": "Memory",
							"parameter_info": "How many notes back it looks before it chooses the next. Higher keeps longer figures together. Range 1 to 6 notes, default 3 notes.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Memory notes",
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
						152,
						22
					],
					"text": "prepend param memory"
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
					"varname": "copies",
					"parameter_enable": 1,
					"annotation": "The longest run of notes in a row that may match the clip in both pitch and rhythm. Lower is further from the original. For drum loops try 8 or more. Range 2 to 16 notes, default 4 notes.",
					"annotation_name": "Copy Limit",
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
							"parameter_annotation_name": "Copy Limit",
							"parameter_info": "The longest run of notes in a row that may match the clip in both pitch and rhythm. Lower is further from the original. For drum loops try 8 or more. Range 2 to 16 notes, default 4 notes.",
							"parameter_initial": [
								4
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Copy Limit notes",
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
					"text": "prepend param copies"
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
					"varname": "keep",
					"parameter_enable": 1,
					"annotation": "Leaves the first part of the selection as it is and writes the rest as an answer. At 0 everything is new. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Keep",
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
							"parameter_annotation_name": "Keep",
							"parameter_info": "Leaves the first part of the selection as it is and writes the rest as an answer. At 0 everything is new. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Keep %",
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
						138,
						22
					],
					"text": "prepend param keep"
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
					"varname": "density",
					"parameter_enable": 1,
					"annotation": "Above 0 it prefers the shorter steps of the clip's rhythm, below 0 the longer ones. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Density",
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
							"parameter_annotation_name": "Density",
							"parameter_info": "Above 0 it prefers the shorter steps of the clip's rhythm, below 0 the longer ones. Range -100 to 100 %, default 0 %.",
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
					],
					"hidden": 1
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
						159,
						22
					],
					"text": "prepend param density"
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
					"varname": "phrase",
					"parameter_enable": 1,
					"annotation": "Every second phrase of this length starts like the one before it and then goes its own way, so the line has a form. Choices: Off, 1 Bar, 2 Bars, 4 Bars. Default 1 Bar.",
					"annotation_name": "Phrase",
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
							"parameter_annotation_name": "Phrase",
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
							"parameter_longname": "Phrase",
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
					"text": "prepend param phrase"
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
					"varname": "ending",
					"parameter_enable": 1,
					"annotation": "Home ends on the root of Live's scale, or on the clip's likely home note if Live's scale is off: long, and first or last. Clips with chords end on their first chord, if a beat is left. Choices: Free, Home. Default Home.",
					"annotation_name": "Ending",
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
							"parameter_annotation_name": "Ending",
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
							"parameter_longname": "Ending",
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
						152,
						22
					],
					"text": "prepend param ending"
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
					"varname": "seed",
					"parameter_enable": 1,
					"annotation": "Writes another version. The same Seed always writes the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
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
							"parameter_info": "Writes another version. The same Seed always writes the same one. 0 follows Live's seed. Range 0 to 127, default 1.",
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
						138,
						22
					],
					"text": "prepend param seed"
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
					"varname": "link",
					"parameter_enable": 1,
					"annotation": "How strongly pitches stick to the places in the bar where the clip has them. At 0 pitch and rhythm are learned apart. Range 0 to 100 %, default 50 %.",
					"annotation_name": "Link",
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
							"parameter_annotation_name": "Link",
							"parameter_info": "How strongly pitches stick to the places in the bar where the clip has them. At 0 pitch and rhythm are learned apart. Range 0 to 100 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Link %",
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
						1060,
						265,
						138,
						22
					],
					"text": "prepend param link"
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
					"varname": "range",
					"parameter_enable": 1,
					"annotation": "How far a single-note line may go above and below the clip's own range, in semitones. It stays on Live's scale, or on the clip's note names if Live's scale is off. Range 0 to 12 st, default 2 st.",
					"annotation_name": "Range",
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
							"parameter_annotation_name": "Range",
							"parameter_info": "How far a single-note line may go above and below the clip's own range, in semitones. It stays on Live's scale, or on the clip's note names if Live's scale is off. Range 0 to 12 st, default 2 st.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Range st",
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
						20,
						355,
						145,
						22
					],
					"text": "prepend param range"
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
					"annotation": "Chooses which controls are shown. It does not change the result. Choices: Learn, Write, Meter. Default Learn.",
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
								"Learn",
								"Write",
								"Meter"
							],
							"parameter_info": "Chooses which controls are shown. It does not change the result. Choices: Learn, Write, Meter. Default Learn.",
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
					"code": "// Learner, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\ninlets = 1; outlets = 0;\nvar PAGES = [[\"novelty\", \"label_novelty\", \"memory\", \"label_memory\", \"copies\", \"label_copies\", \"link\", \"label_link\", \"range\", \"label_range\"], [\"keep\", \"label_keep\", \"density\", \"label_density\", \"phrase\", \"label_phrase\", \"ending\", \"label_ending\", \"seed\", \"label_seed\"], [\"meter\", \"label_meter\"]];\nfunction page(n) {\n  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {\n    var o = this.patcher.getnamed(PAGES[i][j]); if (o) o.hidden = i === n ? 0 : 1;\n  }\n}\n",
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
					"text": "activebgoncolor $1 $2 $3 $4"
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
						"obj-79",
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
						"obj-80",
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
						"obj-78",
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
						"obj-71",
						5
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
						"obj-68",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-35": [
				"Novelty %",
				"Novelty",
				0
			],
			"obj-38": [
				"Memory notes",
				"Memory",
				0
			],
			"obj-41": [
				"Copy Limit notes",
				"Copy Max",
				0
			],
			"obj-44": [
				"Keep %",
				"Keep",
				0
			],
			"obj-47": [
				"Density %",
				"Density",
				0
			],
			"obj-50": [
				"Phrase",
				"Phrase",
				0
			],
			"obj-53": [
				"Ending",
				"Ending",
				0
			],
			"obj-56": [
				"Seed",
				"Seed",
				0
			],
			"obj-59": [
				"Link %",
				"Link",
				0
			],
			"obj-62": [
				"Range st",
				"Range",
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
						"Novelty %",
						"Memory notes",
						"Copy Limit notes",
						"Keep %",
						"Density %",
						"Phrase",
						"Ending",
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
				"1": {
					"index": 1,
					"name": "Learn",
					"parameters": [
						"Novelty %",
						"Memory notes",
						"Copy Limit notes",
						"Link %",
						"Range st",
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
