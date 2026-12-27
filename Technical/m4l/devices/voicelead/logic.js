// The distance between two chords is the smallest sum of semitones that turns one into the other. For voices sorted by
// pitch the best pairing never crosses, and chords of different size are aligned by dynamic programming: D. Tymoczko,
// "The Geometry of Musical Chords", Science 313 (2006), and "Scale Theory, Serial Theory and Voice Leading", Music
// Analysis 27 (2008). The path through all voicings of all chords is a shortest path (A. Viterbi, 1967), so the result is
// the true minimum for the clip and not chord-by-chord guessing. Limits: a chord in a clip of up to 16 chords offers its
// 1000 voicings nearest the first chord's height, in longer clips fewer (120 at least). Three and four notes stay below that.
var TOGETHER = 0.06, NEAR = 60, STEP = 1e6, PARALLEL = 100 * STEP;       // beats; voicings weighed with Avoid; one semitone; a forbidden parallel

function pc(v) { return ((v % 12) + 12) % 12; }
function chords(notes) {
  var out = [], i, g;
  for (i = 0; i < notes.length; i++) { g = out[out.length - 1]; if (g && notes[i].start_time - g[0].start_time < TOGETHER) g.push(notes[i]); else out.push([notes[i]]); }
  return out;
}
// One semitone counts 1e6 (STEP). The squares below it only decide ties: two small moves before one large one.
// The two inner loops use no names from outside, because looking those up costs more than the arithmetic.
function distance(a, b, parallel) {
  var n = a.length, m = b.length, sum = 0, i, j, d;
  if (n === m) {
    for (i = 0; i < n; i++) { d = b[i] - a[i]; sum += (d < 0 ? -d : d) * 1e6 + d * d; }
    if (parallel) for (i = 0; i < n; i++) if (a[i] !== b[i]) for (j = i + 1; j < n; j++) if (b[i] - a[i] === b[j] - a[j]) { d = (a[j] - a[i]) % 12; if (d === 0 || d === 7) sum += parallel; }
    return sum;
  }
  var row = [], left, over, both;
  for (i = 0; i < n; i++) for (j = 0; j < m; j++) {
    d = b[j] - a[i]; over = row[j]; left = j ? row[j - 1] : Infinity;
    sum = i && j ? (over < left ? over : left) : i ? over : j ? left : 0;
    if (i && j && both < sum) sum = both;
    both = over; row[j] = sum + (d < 0 ? -d : d) * 1e6 + d * d;
  }
  return row[m - 1];
}
// The cheapest arrival at voicing `to` from any of the voicings `set[keep[...]]`, as [cost, where from].
function arrive(set, keep, last, to, parallel, distance) {
  var best = Infinity, from = 0, n = to.length, size = keep.length, same = !parallel && set[0].length === n, k, v, d, c, a;
  for (k = 0; k < size; k++) {
    c = last[keep[k]];
    if (c >= best) break;                                       // `keep` is sorted by cost
    a = set[keep[k]];
    if (same) for (v = 0; v < n && c < best; v++) { d = to[v] - a[v]; c += (d < 0 ? -d : d) * 1e6 + d * d; } else c += distance(a, to, parallel);
    if (c < best) { best = c; from = keep[k]; }
  }
  return [best, from];
}
// What must stay and what may move in one chord. `p` is sorted, without repeats.
function plan(p, P) {
  var n = p.length, stay = P.bass === 1 || (P.bass === 0 && p[1] - p[0] >= 12), top = P.top && n > 1 + stay, need = {}, all = {}, i, k;
  var free = p.slice(stay ? 1 : 0, top ? n - 1 : n), slots = free.length, root = pc(p[0]);
  for (i = 0; i < n; i++) all[pc(p[i])] = true;
  if (P.voices) {
    slots = Math.max(1, P.voices + 2 - (stay ? 1 : 0) - (top ? 1 : 0));
    var held = {}, rank = function (k) { var v = pc(k - root); return v === 0 ? 0 : v === 3 || v === 4 ? 1 : v === 10 || v === 11 ? 2 : v === 7 ? 4 : 3; };
    if (stay) held[root] = true; if (top) held[pc(p[n - 1])] = true;
    var wanted = Object.keys(all).map(Number).filter(function (k) { return !held[k]; }).sort(function (a, b) { return rank(a) - rank(b) || a - b; }).slice(0, slots);
    for (i = 0; i < wanted.length; i++) need[wanted[i]] = 1;
  } else for (i = 0; i < slots; i++) { k = pc(free[i]); need[k] = (need[k] || 0) + 1; }
  return { bass: stay ? p[0] : null, top: top ? p[n - 1] : null, need: need, all: all, slots: slots, lowest: P.bass === 2 ? root : -1 };
}
// Every allowed voicing, each once: walks upwards and takes a pitch if its class is still needed or may be doubled.
function voicings(c, P, gap, widest) {
  var lo = c.bass === null ? P.low : Math.max(P.low, c.bass + gap), hi = c.top === null ? P.high : Math.min(P.high, c.top - gap), out = [], chosen = [], need = c.need, spare = c.slots, k;
  for (k in need) spare -= need[k];
  function walk(from, left) {
    if (!left) { out.push((c.bass === null ? [] : [c.bass]).concat(chosen, c.top === null ? [] : [c.top])); return; }
    var end = chosen.length ? Math.min(hi, chosen[0] + widest) : hi;
    for (var p = from; p <= end && out.length < 20000; p++) {
      var k = pc(p), needed = need[k] > 0;
      if (!chosen.length && c.lowest >= 0 && k !== c.lowest) continue;
      if (!needed && !(spare > 0 && c.all[k])) continue;
      if (needed) need[k]--; else spare--;
      chosen.push(p); walk(p + gap, left - 1); chosen.pop();
      if (needed) need[k]++; else spare++;
    }
  }
  walk(lo, c.slots);
  return out;
}
// Relaxes Gap, then Widest, if a chord has no voicing within the limits. As a last resort it stays as written.
function options(p, P, home, most) {
  var c = plan(p, P), gap = P.gap, widest = P.widest, out = [];
  if (p.length <= 10) while (!out.length && widest <= 96) { out = voicings(c, P, gap, widest); if (gap > 1) gap--; else widest += 6; }
  if (!out.length) return [p];
  if (out.length > most) out = out.map(function (v) { return [Math.abs(mean(v) - home), v]; }).sort(function (a, b) { return a[0] - b[0]; }).slice(0, most).map(function (x) { return x[1]; });
  return out;
}
function mean(v) { var s = 0, i; for (i = 0; i < v.length; i++) s += v[i]; return s / v.length; }
function total(list, loop) { var s = 0, i; for (i = 1; i < list.length; i++) s += distance(list[i - 1], list[i]); if (loop && list.length > 1) s += distance(list[list.length - 1], list[0]); return Math.floor(s / STEP); }
function ranked(cost) { return cost.map(function (c, i) { return i; }).sort(function (a, b) { return cost[a] - cost[b]; }); }
// Voicings of one chord that can still be on a cheapest path. Voicing j is out if walking to it from voicing k costs no more
// than arriving at it directly: then every path through j is matched through k. `reuse` covers chords of other sizes,
// where one voice may walk to all of the next. This never loses the minimum.
function alive(set, cost, reuse) {
  var order = ranked(cost), semis = cost.map(function (c) { return Math.floor(c / 1e6); }), keep = [], i, k, v, d;
  for (i = 0; i < order.length; i++) {
    var j = order[i], b = set[j], n = b.length, out = false;
    for (k = 0; k < keep.length && !out; k++) {
      var a = set[keep[k]], room = (semis[j] - semis[keep[k]]) / reuse;
      for (v = 0, d = 0; v < n && d <= room; v++) d += a[v] < b[v] ? b[v] - a[v] : a[v] - b[v];
      out = d <= room;
    }
    if (!out) keep.push(j);
  }
  return keep;
}
// Costs of the cheapest way to every voicing of every chord, starting from `cost` at the first chord in `sets`.
function sweep(sets, cost, avoid) {
  var costs = [cost], back = [], i, j;
  for (i = 1; i < sets.length; i++) {
    var last = costs[i - 1], keep = avoid ? ranked(last) : alive(sets[i - 1], last, sets[i][0].length === sets[i - 1][0].length ? 1 : sets[i][0].length), next = [], from = [];
    for (j = 0; j < sets[i].length; j++) { var a = arrive(sets[i - 1], keep, last, sets[i][j], avoid ? PARALLEL : 0, distance); next.push(a[0]); from.push(a[1]); }
    costs.push(next); back.push(from);
  }
  return { costs: costs, back: back };
}
// The cheapest path. The first chord stays as written, or as close to it as the limits allow.
function lead(written, P) {
  var home = mean(written[0]), most = limit(Math.floor(16000 / written.length), 120, 1000), known = {}, sets = written.map(function (p) { var key = p.join(); return known[key] || (known[key] = options(p, P, home, most)); }), n = sets.length, i, j, best = 0, out = [];
  for (j = 1; j < sets[0].length; j++) if (distance(written[0], sets[0][j]) < distance(written[0], sets[0][best])) best = j;
  var first = [sets[0][best]], end = function (set, avoid) { return set.map(function (v) { return P.loop ? distance(v, first[0], avoid ? PARALLEL : 0) : 0; }); };
  sets[0] = first;
  if (n < 2) return first;
  var path = sweep(sets, [0]);
  if (P.parallels) {                                          // look again with the rule, among the voicings on the shortest paths
    var rest = sweep(sets.slice().reverse(), end(sets[n - 1])).costs.reverse();
    for (i = 1; i < n; i++) sets[i] = sets[i].map(function (v, j) { return [path.costs[i][j] + rest[i][j], v]; }).sort(function (a, b) { return a[0] - b[0]; }).slice(0, NEAR).map(function (x) { return x[1]; });
    path = sweep(sets, [0], true);
  }
  var close = end(sets[n - 1], P.parallels), cost = path.costs[n - 1].map(function (c, j) { return c + close[j]; });
  best = 0; for (j = 1; j < cost.length; j++) if (cost[j] < cost[best]) best = j;
  for (i = n - 1; i >= 0; i--) { out[i] = sets[i][best]; if (i) best = path.back[i - 1][best]; }
  return out;
}
// Gives the notes of one chord their new pitches. Each note keeps its pitch class, touch and time; extra voices copy a neighbour.
function place(group, pitches, out) {
  var used = [], i, j;
  for (i = 0; i < pitches.length; i++) {
    for (j = 0; j < group.length; j++) if (!used[j] && pc(group[j].pitch) === pc(pitches[i])) break;
    var n = j < group.length ? group[j] : copy(group[Math.min(i, group.length - 1)]);
    if (j < group.length) used[j] = true; else delete n.note_id;
    out.push([n, pitches[i]]);
  }
}
function run(notes, ctx, P) {
  notes.sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; });
  var awake = notes.filter(function (n) { return !n.mute; }), out = notes.filter(function (n) { return n.mute; }), found = [], written = [], placed = [], i, j;
  chords(awake).forEach(function (g) {
    var own = g.slice().sort(function (a, b) { return a.pitch - b.pitch; }).filter(function (n, i, l) { return !i || n.pitch !== l[i - 1].pitch; });
    if (own.length < 3) { out = out.concat(g); return; }
    found.push(own); written.push(own.map(function (n) { return n.pitch; }));
  });
  var led = found.length ? lead(written, P) : [], view = [], fit = function (l) { return l.length > 8 ? l.slice(0, 7).concat(l.slice(-1)) : l; };
  for (i = 0; i < found.length; i++) {
    place(found[i], led[i], placed);
    if (i < 16) view = view.concat([found[i][0].start_time - ctx.start, fit(led[i]).length, fit(written[i]).length], fit(led[i]), fit(written[i]));
  }
  for (i = 0; i < placed.length; i++) { placed[i][0].pitch = placed[i][1]; out.push(placed[i][0]); }
  lift(out);
  show("moved", [found.length, total(written, P.loop), total(led, P.loop), notes.length]);
  show("lines", [ctx.end - ctx.start].concat(view));
  return out;
}
// Ends each note before the same pitch starts again.
function lift(notes) {
  var next = {}, late = notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return b.start_time - a.start_time; });
  for (var i = 0; i < late.length; i++) {
    var n = late[i], s = next[n.pitch];
    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);
    next[n.pitch] = n.start_time;
  }
}
