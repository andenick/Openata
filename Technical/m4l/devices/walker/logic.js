// Walking bass as the cheapest path through all beats. The code and all costs are our own; the ideas come from:
// - Root on the change, chord notes on strong beats, scale or half-step approach on the last beat: E. Friedland, "Building
//   Walking Bass Lines", 1993. A line planned towards its target: R. Dias and C. Guedes, "A Contour-Based Jazz Walking Bass
//   Generator", SMC 2013. The search is dynamic programming (A. Viterbi, 1967).
// - Chords from notes: each beat is compared with chord templates (T. Fujishima, ICMC 1999), and a cost for changing chord
//   joins the beats (A. Sheh and D. Ellis, ISMIR 2003).
//
// A chord is { start, len: beats from the start of the selection, root: pitch class, set: its pitch classes, name }.
var MAJOR = [0, 2, 4, 5, 7, 9, 11], MINOR = [0, 2, 3, 5, 7, 8, 10], SHAPES = [[0, 4, 7], [0, 3, 7], [0, 3, 6], [0, 5, 7]], ENDS = ["", "m", "°", "sus"];
// What a note outside the triad says about a root, by its distance above that root: sevenths fit, ninths nearly, others speak against it.
var EXTRA = [0, -0.8, -0.3, -0.8, -0.8, -0.8, -0.8, -0.8, -0.8, -0.8, 0, 0];
var CHANGES = [[0, 5, 1, 4], [1, 4, 0, 0], [0, 4, 5, 3], [0, 6, 5, 4], [0, 3, 6, 2, 5, 1, 4, 0], null, [0]], BLUES = [0, 0, 0, 0, 5, 5, 0, 0, 7, 5, 0, 7];
var FLATS = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"], SHARPS = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
function mod(a, n) { return ((a % n) + n) % n; }
function has(list, v) { return list.indexOf(v) >= 0; }

function keyOf(ctx, P) {
  var minor = has(ctx.intervals, 3) && !has(ctx.intervals, 4), full = ctx.intervals.length === 7 && has(ctx.intervals, 0) && has(ctx.intervals, 7);
  var root = P.key ? P.key - 1 : mod(ctx.root, 12), scale = full ? ctx.intervals : minor ? MINOR : MAJOR;
  return { root: root, scale: scale, set: scale.map(function (x) { return mod(x + root, 12); }), names: has([7, 2, 9, 4, 11], mod(root + (minor ? 3 : 0), 12)) ? SHARPS : FLATS };
}
function chord(start, len, root, set, key) {
  var third = has(set, mod(root + 4, 12)) ? 0 : has(set, mod(root + 3, 12)) ? (has(set, mod(root + 7, 12)) || !has(set, mod(root + 6, 12)) ? 1 : 2) : 0;
  return { start: start, len: len, root: root, set: set, name: key.names[root] + ENDS[third] };
}
// The device's own changes, stacked in thirds on the scale. V is always major, i VII VI V always minor, and the blues uses
// sevenths throughout.
function own(total, key, P) {
  var list = CHANGES[P.changes], n = list ? list.length : 12, bar = barBeats(P.meter), len = [n * bar <= total + 1e-6 ? bar : bar / 2, 2, bar, 2 * bar][P.pace], out = [];
  var scale = P.changes === 3 && !has(key.scale, 3) ? MINOR : key.scale, pcs = scale.map(function (x) { return mod(x + key.root, 12); });
  for (var i = 0; i * len < total - 1e-6 && i < 4096; i++) {
    var d = list ? list[i % n] : BLUES[i % n], root = mod(key.root + (list ? scale[d] : d), 12), set;
    if (list) set = [0, 2, 4, 6].map(function (k) { return pcs[(d + k) % 7]; }); else set = [0, 4, 7, 10].map(function (x) { return mod(root + x, 12); });
    if (list && d === 4) set[1] = mod(root + 4, 12);
    out.push(chord(i * len, Math.min(len, total - i * len), root, set, key));
  }
  return out;
}
// Reads chords from notes, one beat at a time. Returns [] if there is nothing to read.
function heard(notes, ctx, total, key, bar) {
  var beats = Math.min(4096, Math.ceil(total - 1e-6)), rows = [], any = false, i, j, r, s, pc;
  for (i = 0; i < beats; i++) rows.push({ w: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], sum: 0, low: 999, late: 999 });
  for (i = 0; i < notes.length; i++) {
    var n = notes[i], a = n.start_time - ctx.start, b = Math.min(beats, a + n.duration);
    if (n.mute) continue;
    for (j = Math.max(0, Math.floor(a)); j < b; j++) {
      // The first half of a beat counts more, because a chord that arrives early belongs to the next beat.
      var early = Math.max(0, Math.min(j + 0.5, b) - Math.max(j, a)), part = early * 1.5 + Math.max(0, Math.min(j + 1, b) - Math.max(j + 0.5, a)), row = rows[j];
      if (part < 0.05) continue;
      row.w[mod(n.pitch, 12)] += part; row.sum += part; any = true;
      if (early >= 0.2) row.low = Math.min(row.low, n.pitch); else row.late = Math.min(row.late, n.pitch);
    }
  }
  if (!any) return [];
  // The best chain of chords: each beat's fit, less a price for every change, which is lower on a bar line.
  var states = [], best = [], from = [];
  for (r = 0; r < 12; r++) for (s = 0; s < 4; s++) states.push({ root: r, set: SHAPES[s].map(function (x) { return mod(x + r, 12); }), base: s > 1 ? -0.2 : 0 });
  // The cost of a pitch class depends on the chord, so compute it only once per state.
  states.forEach(function (c) {
    c.base += c.set.filter(function (x) { return has(key.set, x); }).length * 0.05;
    c.weight = [];
    for (var t = 0; t < 12; t++) c.weight.push(has(c.set, t) ? 1 : EXTRA[mod(t - c.root, 12)]);
  });
  for (i = 0; i < beats; i++) {
    var top = 0, price = Math.abs(mod(i + ctx.start, bar)) < 1e-6 ? 0.3 : 0.7; from.push([]);
    for (j = 1; i && j < 48; j++) if (best[j] > best[top]) top = j;
    var peak = best[top], next = [], bass = mod(rows[i].low < 999 ? rows[i].low : rows[i].late, 12);
    for (j = 0; j < 48; j++) {
      var c = states[j], x = rows[i], fit = 0;
      if (x.sum > 0) {
        for (pc = 0; pc < 12; pc++) fit += x.w[pc] / x.sum * c.weight[pc];
        for (s = 0; s < 3; s++) if (!x.w[c.set[s]]) fit -= 0.15;
        fit += c.base + (bass === c.root ? 0.35 : 0);
      }
      from[i][j] = i && peak - price > best[j] ? top : j; next.push(fit + (i ? Math.max(best[j], peak - price) : 0));
    }
    best = next;
  }
  var path = [], at = 0, out = [];
  for (j = 1; j < 48; j++) if (best[j] > best[at]) at = j;
  for (i = beats - 1; i >= 0; i--) { path[i] = at; at = from[i][at]; }
  for (i = 0; i < beats; i = j) {
    var sum = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], end = i;
    while (end < beats && states[path[end]].root === states[path[i]].root) { for (pc = 0; pc < 12; pc++) sum[pc] += rows[end].w[pc]; end++; }
    var set = states[path[i]].set.slice(); j = end;
    for (pc = 0; pc < 12; pc++) if (sum[pc] >= 0.5 * (end - i) && !has(set, pc) && !has(set, mod(pc + 1, 12))) set.push(pc);   // sevenths and other held notes
    out.push(chord(i, Math.min(end, total) - i, states[path[i]].root, set, key));
  }
  return out;
}
// Price of moving `by` half steps.
function stride(by, leaps) {
  var d = Math.abs(by);
  if (d === 0) return 3;
  if (d <= 2) return leaps * 0.9;
  return (d <= 4 ? 0.7 : d === 5 || d === 7 ? 1.1 : d === 12 ? 1.4 : d < 10 ? 2.2 : 5) * (1.7 - 1.5 * leaps);
}
// Every step of the walk gets one pitch. Steps: { t, c: chord, role: 0 passing, 1 root on the change, 2 approach, 3 strong beat }.
function walk(list, key, P, size, rnd) {
  var steps = [], low = P.low, high = Math.max(P.high, low + 12), wide = high - low + 1, leaps = P.leaps / 100, outside = P.chromatic / 100, i, k, p, q, up, lastQ;
  list.forEach(function (c, at) {
    for (k = 0; k * size < c.len - 1e-6; k++) {
      var t = k * size, last = (k + 1) * size >= c.len - 1e-6;
      steps.push({ t: c.start + t, len: Math.min(size, c.len - t), c: c, next: list[(at + 1) % list.length], role: k === 0 ? 1 : last ? 2 : mod(t, 4) < 1e-6 || mod(t, 2) < 1e-6 ? 3 : 0 });
    }
  });
  // The scale over each chord: the key, without notes that rub against a chord note from outside the key.
  function fits(c, pc) { return has(c.set, pc) || has(key.set, pc) && !c.set.some(function (x) { return !has(key.set, x) && (mod(x - pc, 12) === 1 || mod(pc - x, 12) === 1); }); }
  function price(s, pitch, noise) {
    var pc = mod(pitch, 12), c = s.c;
    if (s.role === 1) return pc === c.root ? 0 : 1000;
    if (s.role === 3) return (has(c.set, pc) ? pc === c.root ? 0.3 : 0 : fits(c, pc) ? 1.2 : 4) + noise;
    if (s.role === 2) return (fits(c, pc) || fits(s.next, pc) ? 1.3 * outside : 1.6 * (1 - outside)) + noise * 0.6;
    return (has(c.set, pc) ? 0.1 : fits(c, pc) ? 0.2 : 2.5) + noise;
  }
  // Where the last beat of a chord may stand, seen from the next root: a step beside it, or a fifth away.
  function lead(by) { var d = Math.abs(by); return d === 1 ? 0 : d === 2 ? 0.15 : d === 5 || d === 7 ? 0.9 : 6; }
  var home = low + mod(steps[0].c.root - low, 12), best = [], back = [];
  var approach = [], crossing = [];
  for (q = -12; q <= 12; q++) { approach.push(lead(q)); crossing.push(stride(q, leaps)); }
  if (home + 12 <= high && (home < low + 3 || rnd() < 0.3)) home += 12;
  for (i = 0; i < steps.length; i++) {
    var s = steps[i], now = [], trace = [], costs = i && steps[i - 1].role === 2 ? approach : crossing; back.push(trace);
    for (p = 0; p < wide; p++) {
      var own = price(s, low + p, 1.1 * rnd()); now[2 * p] = now[2 * p + 1] = 1e9; trace[2 * p] = trace[2 * p + 1] = -1;
      if (!i) { now[2 * p] = now[2 * p + 1] = low + p === home ? 0 : 1e9; continue; }
      if (own >= 1000) continue;
      for (q = Math.max(0, p - 12), lastQ = Math.min(wide - 1, p + 12); q <= lastQ; q++) for (up = 0; up < 2; up++) {
        var was = best[2 * q + up], way = p > q ? 1 : 0;
        if (was >= 1e9) continue;
        var cost = was + own + costs[12 + p - q] + (way !== up && s.role !== 1 ? 0.45 : 0);
        if (cost < now[2 * p + way]) { now[2 * p + way] = cost; trace[2 * p + way] = 2 * q + up; }
      }
    }
    best = now;
  }
  // The selection usually loops, so the last note also leads back to the first.
  var end = 0;
  for (p = 0; p < best.length; p++) { best[p] += lead(home - low - Math.floor(p / 2)) * (steps.length > 1 ? 1 : 0); if (best[p] < best[end]) end = p; }
  for (i = steps.length - 1; i >= 0; i--) { steps[i].pitch = low + Math.floor(end / 2); end = back[i][end]; }
  return steps;
}
function run(notes, ctx, P) {
  var total = Math.min(ctx.end - ctx.start, 4096), key = keyOf(ctx, P), seed = P.seed || ctx.seed, size = [2, 1, 0.5][P.step], bar = barBeats(P.meter), list = P.source ? [] : heard(notes, ctx, total, key, bar), read = list.length > 0;
  if (!read) list = own(total, key, P);
  var steps = walk(list, key, P, size, random(seed * 2)), chance = random(seed * 2 + 1), out = [], view = [], names = [read ? 1 : 0], i;
  // Only the places between the beats swing.
  var swung = function (t) { var beat = Math.floor(t + 1e-6), x = t - beat; return beat + (x < 0.5 ? x * 2 * P.swing / 100 : P.swing / 100 + (x - 0.5) * 2 * (1 - P.swing / 100)); };
  for (i = 0; i < steps.length; i++) {
    var s = steps[i], end = s.t + s.len, skip = chance() * 100 < P.skips && s.len > size * 0.99, mid = end - size / (size > 1 ? 4 : 2);
    var a = swung(s.t), b = skip ? swung(mid) : swung(end), beat = mod(s.t - s.c.start, 4), loud = P.level + P.accent / 100 * 24 * (beat === 1 || beat === 3 ? 0.5 : beat === 0 || beat === 2 ? -0.5 : -0.9);
    out.push({ pitch: s.pitch, start_time: ctx.start + a, duration: Math.min(b, total) * P.gate / 100 - a * P.gate / 100, velocity: limit(Math.round(loud), 1, 127) });
    if (skip) out.push({ pitch: s.pitch, start_time: ctx.start + b, duration: (Math.min(swung(end), total) - b) * Math.min(0.6, P.gate / 100), velocity: limit(Math.round(loud * 0.62), 1, 127) });
    if (s.t < 16 && s.role === 1) names.push(s.c.name, s.t);
    if (s.t < 16) view.push(s.t, s.pitch, s.role);
  }
  show("chords", names); show("walk", [Math.min(total, 16)].concat(view));
  return out;
}
