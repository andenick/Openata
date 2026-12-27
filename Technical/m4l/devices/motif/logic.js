// Motivic development with the operations of any counterpoint or composition textbook: sequence, inversion, retrograde,
// augmentation, diminution and fragmentation (for example A. Schoenberg, "Fundamentals of Musical Composition", 1967).
// They work on scale steps, so a copy stays in key. The key guess correlates how long each pitch class sounds with a
// profile per key, after Krumhansl and Schmuckler (Krumhansl, "Cognitive Foundations of Musical Pitch", 1990); the
// profile is our own plain ranking of tonic, fifth, third, other scale notes, outside notes.
var STRETCH = [0.5, 2 / 3, 1, 1.5, 2], TAKE = [0, 0, 1, 2, 4, 8], EPS = 1e-6;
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
// Counts pitches in scale steps from `root`: at(pitch) gives [step, semitones above it], pitch(step, off) goes back.
// A note between two steps stays between two steps where there is room. `off` is negative below the step.
function ladder(scale, root) {
  var n = scale.length, step = function (s) { var o = Math.floor(s / n); return root + 12 * o + scale[s - n * o]; };
  return {
    size: n,
    at: function (p) { var o = Math.floor((p - root) / 12), r = p - root - 12 * o, i = n - 1; while (scale[i] > r) i--; return [o * n + i, r - scale[i]]; },
    pitch: function (s, off) { var here = step(s), room = Math.abs(step(s + (off < 0 ? -1 : 1)) - here) - 1; return here + (off < 0 ? -Math.min(-off, room) : Math.min(off, room)); }
  };
}
// The opening that is copied, in beats.
function opening(notes, span, P) {
  if (P.take === 1 || TAKE[P.take] >= span) return span;
  if (P.take) return TAKE[P.take];
  var last = notes[notes.length - 1].start_time, size;
  for (size = 1; size < span / 2; size *= 2) if (last < size - EPS) return size;
  return span / 2;
}
// Where the copies go: [start, length, number, turned].
function plan(size, span, P) {
  var out = [], long = (P.part ? size / 2 : size) * STRETCH[P.stretch], at;
  if (size >= span - EPS) return [[0, size * STRETCH[P.stretch], 1, true]];
  for (at = size; at < span - EPS; at += long) out.push([at, long, out.length + 1, P.when === 1 || (P.when === 0 && out.length % 2 === 0)]);
  if (P.when === 2) out[out.length - 1][3] = true;
  return out;
}
// One copy of `notes`, whose times count from the start of the part and end at `size`.
function vary(notes, size, copyOf, P, steps, all) {
  var ends = notes.length ? [notes[0], notes[notes.length - 1]] : [], turn = copyOf[3] ? P.turn : 0, up = P.climb * copyOf[2], where = notes.map(function (n) { return steps.at(n.pitch)[0]; }), sum = 0;
  if (up) up = (up < 0 ? -1 : 1) * ((Math.abs(up) - 1) % steps.size + 1);
  if (notes.length) sum = P.axis === 1 ? Math.min.apply(null, where) + Math.max.apply(null, where) : 2 * steps.at(top(notes, ends[P.axis ? 1 : 0].start_time))[0];
  return notes.map(function (n) {
    var r = copy(n), s = steps.at(n.pitch), long = all && turn < 2 ? n.duration : Math.min(n.duration, size - n.start_time);
    if (turn > 1) r.start_time = size - n.start_time - long;
    r.duration = long * STRETCH[P.stretch]; r.start_time = copyOf[0] + r.start_time * STRETCH[P.stretch];
    r.pitch = turn & 1 ? steps.pitch(sum - s[0] + up, -s[1]) : steps.pitch(s[0] + up, s[1]);
    while (r.pitch > 127) r.pitch -= 12; while (r.pitch < 0) r.pitch += 12;
    return r;
  });
}
// The highest note at this moment carries the tune.
function top(notes, time) { var p = 0; notes.forEach(function (n) { if (Math.abs(n.start_time - time) < 0.06) p = Math.max(p, n.pitch); }); return p; }

function run(notes, ctx, P) {
  notes.sort(byStart);
  if (!notes.length) { show("parts", [0]); show("notes", [0]); return notes; }
  var span = ctx.end - ctx.start, live = ctx.scaleOn && ctx.intervals.length > 1, guess = live ? null : guessKey(notes), root = live ? ctx.root : guess ? guess[0] : 0;
  var scale = P.scale ? [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] : live ? ctx.intervals.slice().sort(function (a, b) { return a - b; }) : guess && guess[1] ? [0, 2, 3, 5, 7, 8, 10] : [0, 2, 4, 5, 7, 9, 11], steps = ladder(scale, root);
  notes.forEach(function (n) { n.start_time -= ctx.start; });
  var size = opening(notes, span, P), all = size >= span - EPS, motif = notes.filter(function (n) { return n.start_time < size - EPS; }), copies = plan(size, span, P);
  var from = P.part === 2 && !all ? size / 2 : 0, to = P.part === 1 && !all ? size / 2 : size;
  var part = motif.filter(function (n) { return n.start_time >= from - EPS && n.start_time < to - EPS; }).map(function (n) { var r = copy(n); r.start_time -= from; if (!all) delete r.note_id; return r; });
  if (!all) motif.forEach(function (n) { n.duration = Math.min(n.duration, size - n.start_time); });
  var out = all ? [] : motif;
  copies.forEach(function (c) { out = out.concat(vary(part, to - from, c, P, steps, all)); });
  out = out.filter(function (n) { return n.start_time < span - EPS; });
  if (!all || P.stretch > 2) out.forEach(function (n) { n.duration = Math.min(n.duration, span - n.start_time); });
  out.sort(byStart);
  if (P.home && (live || guess)) land(out, root);
  out = single(out);
  show("parts", [span, all ? 0 : size].concat([].concat.apply([], copies.slice(0, 32).map(function (c) { return [c[0], Math.min(c[1], span - c[0]), c[3] ? P.turn : 0, P.climb * c[2]]; }))));
  show("notes", [].concat.apply([], out.slice(0, 160).map(function (n) { return [n.start_time, n.duration, n.pitch]; })));
  out.forEach(function (n) { n.start_time += ctx.start; });
  return out;
}
function land(notes, root) {
  var n = notes[notes.length - 1], before = notes[notes.length - 2], up;
  if (!n || (before && n.start_time - before.start_time < 0.06)) return;
  up = pc(root - n.pitch); up = up < 6 ? up : up - 12;
  if (n.pitch + up >= 0 && n.pitch + up <= 127) n.pitch += up;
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
