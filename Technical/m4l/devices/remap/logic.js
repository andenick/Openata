// Notes are read as scale degree, octave and distance above the degree, and written with the same three in the new scale
// (diatonic transposition and change of mode, as in any harmony textbook). The key guess correlates how long each pitch
// class sounds with a profile per key, after Krumhansl and Schmuckler (Krumhansl, "Cognitive Foundations of Musical
// Pitch", 1990); the profile is our own plain ranking of tonic, fifth, third, other scale notes, outside notes.
var SCALES = [
  [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 1, 3, 5, 7, 8, 10], [0, 2, 4, 6, 7, 9, 11], [0, 2, 4, 5, 7, 9, 10], [0, 1, 3, 5, 6, 8, 10],
  [0, 2, 3, 5, 7, 8, 11], [0, 2, 3, 5, 7, 9, 11], [0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 3, 5, 6, 7, 10], [0, 2, 4, 6, 8, 10], [0, 2, 3, 5, 6, 8, 9, 11]
];
var MAJOR = [6, 0, 2.5, 0, 4, 2.5, 0, 5, 0, 2.5, 0, 2.5], MINOR = [6, 0, 2.5, 4, 0, 2.5, 0, 5, 2.5, 0, 2.5, 1.5];

function pc(v) { return ((v % 12) + 12) % 12; }
function byStart(a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }
// [root, scale index] of the best of 24 keys, or null if there are fewer than three pitch classes. `notes` are in order.
function guessKey(notes) {
  var w = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], sum = 0, best = null, top = -2, i, k, m, r;
  for (i = 0; i < notes.length; i++) { var d = Math.min(4, notes[i].duration); w[pc(notes[i].pitch)] += d; sum += d; }
  if (w.filter(function (x) { return x > 0; }).length < 3) return null;
  for (i = notes.length - 1; i > 0 && notes[i].start_time - notes[i - 1].start_time < 0.06; i--);
  w[pc(notes[0].pitch)] += sum / 24; w[pc(notes[i].pitch)] += sum / 12;                 // the first and last lowest note hint at the tonic
  for (m = 0; m < 2; m++) for (r = 0; r < 12; r++) {
    var p = m ? MINOR : MAJOR, a = 0, b = 0, ab = 0, aa = 0, bb = 0;
    for (k = 0; k < 12; k++) { a += w[k] / 12; b += p[k] / 12; }
    for (k = 0; k < 12; k++) { var x = w[k] - a, y = p[pc(k - r)] - b; ab += x * y; aa += x * x; bb += y * y; }
    var score = aa > 0 ? ab / Math.sqrt(aa * bb) : 0;
    if (score > top + 1e-9) { top = score; best = [r, m]; }
  }
  return best;
}
// Where each degree of `a` goes in `b`. Equal sizes: first to first, second to second. More notes: the nearest one, ties down.
// Fewer notes: the choice of different, rising degrees with the smallest total distance, by dynamic programming.
function degrees(a, b) {
  var n = a.length, m = b.length, i, j;
  if (n === m) return b.slice();
  if (n > m) return a.map(function (v) { var best = 0; b.concat([12]).forEach(function (x) { if (Math.abs(x - v) < Math.abs(best - v)) best = x; }); return best; });
  var cost = [], from = [], out = [];
  for (i = 0; i < n; i++) {
    cost.push([]); from.push([]);
    for (j = 0; j < m; j++) {
      var low = i ? Infinity : j ? Infinity : 0;                       // root goes to root
      if (i) for (var k = 0; k < j; k++) if (cost[i - 1][k] < low) { low = cost[i - 1][k]; from[i][j] = k; }
      cost[i].push(low + Math.abs(a[i] - b[j]));
    }
  }
  for (j = 0, i = 0; i < m; i++) if (cost[n - 1][i] < cost[n - 1][j]) j = i;
  for (i = n - 1; i >= 0; i--) { out[i] = b[j]; j = from[i][j]; }
  return out;
}
// Returns a function from distance above the old root to distance above the new one, or null for a note to be muted.
function mapping(a, b, P) {
  var n = a.length, m = b.length, table = degrees(a, b);
  function degree(s) { var o = Math.floor(s / n), i = s - o * n; if (!P.rule) return table[i] + 12 * o; var q = Math.floor(s / m); return b[s - q * m] + 12 * q; }
  return function (v) {
    var o = Math.floor(v / 12), r = v - 12 * o, i = n - 1;
    while (a[i] > r) i--;
    var s = o * n + i, off = r - a[i], here = degree(s);
    if (!off) return here;
    if (P.between === 2) return null;
    var next = degree(s + 1), gap = next - here, wide = (i + 1 < n ? a[i + 1] : 12) - a[i];
    if (P.between === 1 || gap < 2) return off * 2 > wide ? next : here;
    return here + (gap === wide ? off : Math.min(off, gap - 1));
  };
}
function run(notes, ctx, P) {
  notes.sort(byStart);
  var awake = notes.filter(function (n) { return !n.mute; }), live = ctx.scaleOn && ctx.intervals.length > 1, moved = 0, i, n;
  var known = P.from_scale === 0 ? guessKey(awake) || [awake.length ? pc(awake[0].pitch) : 0, 0] : P.from_scale === 1 ? [live ? ctx.root : 0, live ? -1 : 0] : [P.from_root, P.from_scale - 2];
  var a = known[1] < 0 ? ctx.intervals.slice().sort(function (x, y) { return x - y; }) : SCALES[known[1]];
  var goal = P.to_scale === 0 ? [known[0], a.indexOf(3) >= 0 && a.indexOf(4) < 0 ? 0 : 1] : P.to_scale === 1 ? (live ? [ctx.root, -1] : known.slice()) : [known[0], P.to_scale - 2];
  if (P.to_scale !== 1 && P.to_root) goal[0] = P.to_root - 1;
  var b = goal[1] < 0 ? ctx.intervals.slice().sort(function (x, y) { return x - y; }) : SCALES[goal[1]];
  var shift = pc(goal[0] - known[0]);
  if (P.way === 0 && shift > 6) shift -= 12; else if (P.way === 2 && shift) shift -= 12;
  var mid = awake.map(function (n) { return n.pitch; }).sort(function (x, y) { return x - y; })[awake.length >> 1] || 60, base = mid - pc(mid - known[0]), to = mapping(a, b, P), used = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
  for (i = 0; i < awake.length; i++) {
    n = awake[i]; used[pc(n.pitch - known[0])]++;
    if (n.start_time - ctx.start < P.leave - 1e-6) continue;
    var v = to(n.pitch - base);
    if (v === null) { n.mute = 1; continue; }
    v += base + shift; while (v > 127) v -= 12; while (v < 0) v += 12;
    if (v !== n.pitch) { n.pitch = v; moved++; }
  }
  show("keys", [known[0], known[1], goal[0], goal[1], awake.length ? 1 : 0, moved, awake.length, P.to_scale === 1 && !live ? 1 : 0]);
  show("map", [].concat.apply([], a.map(function (v) { return [v, to(v), used[v]]; })));
  return single(notes);
}
// Two notes that land on one pitch at the same time become one, and each note ends before its pitch starts again.
function single(notes) {
  var last = {}, gone = [];
  notes.forEach(function (n, i) {
    var p = n.mute ? null : last[n.pitch];
    if (p && n.start_time - p.start_time < 1 / 64) { p.duration = Math.max(p.duration, n.duration); p.velocity = Math.max(p.velocity, n.velocity); gone[i] = true; return; }
    if (p && p.start_time + p.duration > n.start_time) p.duration = n.start_time - p.start_time;
    if (!n.mute) last[n.pitch] = n;
  });
  return notes.filter(function (n, i) { return !gone[i]; });
}
