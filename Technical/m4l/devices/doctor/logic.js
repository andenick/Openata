// Key finding follows the idea of Krumhansl and Schmuckler (Krumhansl, "Cognitive Foundations of Musical Pitch", 1990):
// correlate how long each pitch class sounds with a profile per key. The profile here is our own plain ranking of
// tonic, fifth, third, other scale notes, outside notes. The hand test splits a chord into neighbours for each hand.
var MAJOR = [6, 0, 2.5, 0, 4, 2.5, 0, 5, 0, 2.5, 0, 2.5], MINOR = [6, 0, 2.5, 4, 0, 2.5, 0, 5, 2.5, 0, 2.5, 1.5];
var OVERLAP = 0, STUCK = 1, SHORT = 2, WIDE = 3, OFF = 4;
var TOGETHER = 0.06, SAME = 1 / 64, EPS = 1e-6;      // beats: a played chord, one note written twice, rounding

function pc(v) { return ((v % 12) + 12) % 12; }
function byStart(a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }
function median(list) { var s = list.slice().sort(function (a, b) { return a - b; }); return s.length ? s[s.length >> 1] : 1; }
// Notes that start together, in order of time.
function chords(notes) {
  var out = [], i, g;
  for (i = 0; i < notes.length; i++) { g = out[out.length - 1]; if (g && notes[i].start_time - g[0].start_time < TOGETHER) g.push(notes[i]); else out.push([notes[i]]); }
  return out;
}
// Returns { root, minor, inside[12] }, or null if there are fewer than three pitch classes.
function guessKey(groups) {
  var w = [], best = null, k, m, r, i, j, total = 0;
  for (k = 0; k < 12; k++) w.push(0);
  for (i = 0; i < groups.length; i++) for (j = 0; j < groups[i].length; j++) { var d = Math.min(4, groups[i][j].duration); w[pc(groups[i][j].pitch)] += d; total += d; }
  if (w.filter(function (x) { return x > 0; }).length < 3) return null;
  w[pc(groups[0][0].pitch)] += total / 24; w[pc(groups[groups.length - 1][0].pitch)] += total / 12;     // the first and last lowest note hint at the tonic
  for (m = 0; m < 2; m++) for (r = 0; r < 12; r++) {
    var p = m ? MINOR : MAJOR, a = 0, b = 0, ab = 0, aa = 0, bb = 0;
    for (k = 0; k < 12; k++) { a += w[k] / 12; b += p[k] / 12; }
    for (k = 0; k < 12; k++) { var x = w[k] - a, y = p[pc(k - r)] - b; ab += x * y; aa += x * x; bb += y * y; }
    var score = aa > 0 ? ab / Math.sqrt(aa * bb) : 0;
    if (!best || score > best.score + 1e-9) best = { root: r, minor: m, score: score };
  }
  best.inside = (best.minor ? [0, 2, 3, 5, 7, 8, 9, 10, 11] : [0, 2, 4, 5, 7, 9, 11]).map(function (v) { return pc(v + best.root); });
  return best;
}
// How many semitones a chord is beyond the reach of one or two hands. `p` is sorted.
function excess(p, hands, reach) {
  var over = function (a, b) { return Math.max(0, p[b] - p[a] - reach); }, n = p.length, best = over(0, n - 1), i;
  if (hands > 1) for (i = 1; i < n; i++) best = Math.min(best, over(0, i - 1) + over(i, n - 1));
  return best;
}
function sorted(list) { return list.slice().sort(function (a, b) { return a - b; }); }
// Octave moves that bring a chord within reach, fewest first. Returns the new pitches, or null if there is no way.
function reachable(p, hands, reach) {
  var now = p.slice(), low = Math.min.apply(null, p), high = Math.max.apply(null, p), tries, i, s;
  for (tries = 0; tries < 12; tries++) {
    var left = excess(sorted(now), hands, reach), best = null;
    if (!left) return now;
    for (i = 0; i < now.length; i++) for (s = -36; s <= 36; s += 12) {
      var to = now[i] + s;
      if (!s || to < 0 || to > 127 || now.indexOf(to) >= 0) continue;
      var next = now.slice(); next[i] = to;
      var e = excess(sorted(next), hands, reach), cost = e * 100 + Math.abs(to - p[i]) + (p[i] === low ? 2 : p[i] === high ? 1 : 0);   // rather move a middle note than the bass or the tune
      if (e < left && (!best || cost < best.cost)) best = { cost: cost, pitches: next };
    }
    if (!best) return null;
    now = best.pitches;
  }
  return null;
}
function nearestTo(pitch, group) { var d = 128, i; for (i = 0; i < group.length; i++) if (Math.abs(group[i].pitch - pitch) < Math.abs(d)) d = group[i].pitch - pitch; return d; }

// Moves pitches inside the scale and within reach, and cuts stuck notes. mark(note, kind, fixed, chord) hears of every problem.
function repair(notes, inside, P, mark) {
  var groups = chords(notes), i, j, d, s, g, n;
  var out = function (p) { return inside.indexOf(pc(p)) < 0; }, taken = function (g, p) { return g.some(function (o) { return o.pitch === p; }); };
  if (inside) for (i = 0; i < groups.length; i++) for (j = 0; j < groups[i].length; j++) {
    g = groups[i]; n = g[j];
    if (!out(n.pitch)) continue;
    var from = groups[i - 1] ? nearestTo(n.pitch, groups[i - 1]) : 1, to = groups[i + 1] ? nearestTo(n.pitch, groups[i + 1]) : 0, done = false;
    if (P.passing && g.length === 1 && n.duration <= 0.5 && step(from) && step(to) && !out(n.pitch + to)) continue;
    for (d = 1; d < 12 && !done; d++) for (s = 0; s < 2 && !done; s++) {
      var p = n.pitch + (to > 0 === !s ? d : -d);                                       // ties go towards the next note
      if (p >= 0 && p <= 127 && !out(p) && !taken(g, p)) { n.pitch = p; done = true; }
    }
    mark(n, OFF, done);
  }
  if (P.hands) for (i = 0; i < groups.length; i++) {
    var was = groups[i].map(function (o) { return o.pitch; });
    if (!excess(sorted(was), P.hands, P.reach)) continue;
    var now = reachable(was, P.hands, P.reach);
    for (j = 0; j < was.length; j++) if (!now || now[j] !== was[j]) { if (now) groups[i][j].pitch = now[j]; mark(groups[i][j], WIDE, !!now, i); }
  }
  var typical = median(notes.map(function (o) { return o.duration; }));
  for (i = 0; i < notes.length; i++) if (notes[i].duration > P.longest && notes[i].duration > 4 * typical) { notes[i].duration = Math.min(P.longest, typical); mark(notes[i], STUCK, true); }
}
function step(d) { return d !== 0 && Math.abs(d) <= 2; }
// Joins notes written twice, ends notes in time for the next one, lengthens tiny ones.
function fit(notes, end, P, mark) {
  var groups = chords(notes), next = {}, last = {}, i, j, n, o;
  if (P.overlap) for (i = 0; i < notes.length; i++) {
    n = notes[i]; o = last[n.pitch];
    if (o && n.start_time - o.start_time < SAME) { o.duration = Math.max(o.duration, n.duration); o.velocity = Math.max(o.velocity, n.velocity); n.gone = true; mark(n, OVERLAP, true); } else last[n.pitch] = n;
  }
  for (i = groups.length - 1; i >= 0; i--) for (j = groups[i].length - 1; j >= 0; j--) {
    n = groups[i][j];
    if (n.gone) continue;
    var room = next[n.pitch] === undefined ? Infinity : next[n.pitch] - n.start_time;
    if (P.overlap === 2 && groups[i + 1]) room = Math.min(room, groups[i + 1][0].start_time - n.start_time);
    if (P.overlap && n.duration > room + EPS) { n.duration = room; mark(n, OVERLAP, true); }
    var longer = Math.min(P.shortest, room, end - n.start_time);
    if (longer > n.duration + EPS) { n.duration = longer; mark(n, SHORT, true); }
    next[n.pitch] = n.start_time;
  }
}

function run(notes, ctx, P) {
  notes.sort(byStart);
  var awake = notes.filter(function (n) { return !n.mute; }), i, n;
  var twin = function (n, i) { return { pitch: n.pitch, start_time: n.start_time, duration: n.duration, velocity: n.velocity, at: i }; }, a = awake.map(twin), b = awake.map(twin);
  var count = [0, 0, 0, 0, 0], sick = {}, left = {}, last = -1;
  var mark = function (n, kind, fixed, chord) { sick[n.at] = true; if (!fixed) left[n.at] = true; if (chord === undefined || chord !== last) count[kind]++; if (chord !== undefined) last = chord; };
  var guess = a.length ? guessKey(chords(a)) : null, live = ctx.scaleOn ? ctx.intervals.map(function (v) { return pc(v + ctx.root); }) : null;
  repair(a, P.scale === 1 ? live : P.scale === 2 && guess ? guess.inside : null, P, mark);
  for (i = 0; i < a.length; i++) b[i].duration = a[i].duration;
  fit(b, ctx.end, P, mark);                                   // counts what was wrong with the notes as written
  fit(a, ctx.end, P, function () {});                         // also settles what the new pitches run into
  var ids = Object.keys(sick), bad = [], good = [], home = P.scale !== 2 && live ? [ctx.root, ctx.intervals.indexOf(3) >= 0 && ctx.intervals.indexOf(4) < 0 ? 1 : ctx.intervals.indexOf(4) >= 0 ? 0 : 2] : guess ? [guess.root, guess.minor] : [-1, 0];
  for (i = 0; i < a.length; i++) {
    n = awake[i];
    var to = P.treat ? n.pitch : a[i].gone ? -1 : a[i].pitch;
    (sick[i] ? bad : good).push([n.start_time - ctx.start, n.duration, n.pitch, to, sick[i] ? 1 : 0]);
    if (P.treat === 1 && sick[i]) n.mute = 1;
    if (!P.treat) { n.pitch = a[i].pitch; n.duration = a[i].duration; n.velocity = a[i].velocity; n.start_time = a[i].start_time; }
  }
  show("found", count.concat([ids.length, Object.keys(left).length, a.length, home[0], home[1], P.scale !== 2 && live ? 1 : 0]));
  show("notes", [ctx.end - ctx.start].concat([].concat.apply([], bad.concat(good).slice(0, 96))));
  return P.treat ? notes : notes.filter(function (n) { var i = awake.indexOf(n); return i < 0 || !a[i].gone; });
}
