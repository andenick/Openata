// Acid bass lines. The rules are our own; no pattern is taken from anywhere.
// Every step carries fixed random draws from the seed, and each control takes the best-ranked share of them (order statistics),
// so a control adds or removes its own effect and leaves the rest of the line alone.
// A slide is a note that ends after the next one has started: what mono synths with legato glide respond to.
var STEP = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 1], MOST = 32;
var SCALES = [null, [0, 2, 3, 5, 7, 8, 10], [0, 1, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 3, 5, 6, 7, 10], [0, 3, 5, 7, 10], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]];
// How readily a line visits each semitone above home: thirds, fifth and seventh first, then the dark minor second.
var PULL = [0, 4, 1, 6, 3, 3, 2, 6, 2, 1, 6, 1];

// Marks the `count` steps of `n` with the highest score.
function top(count, n, score) {
  var order = [], on = [], i;
  for (i = 0; i < n; i++) { order.push([score(i), i]); on.push(false); }
  order.sort(function (a, b) { return b[0] - a[0] || a[1] - b[1]; });
  for (i = 0; i < count && i < n; i++) on[order[i][1]] = true;
  return on;
}
// Always 32 steps, so changing Steps never reshuffles the line.
function draws(rnd) {
  var d = [], i;
  for (i = 0; i < MOST; i++) d.push({ on: rnd(), colour: rnd(), which: rnd(), jump: rnd(), down: rnd(), slide: rnd(), accent: rnd(), change: rnd() });
  return d;
}
// Up to three notes besides home. A line that keeps returning to a few notes is a riff; one that uses all of them is noise.
function palette(rnd, intervals) {
  var left = intervals.filter(function (v) { return v > 0 && v < 12; }), out = [];
  while (left.length && out.length < 3) {
    var sum = 0, i;
    for (i = 0; i < left.length; i++) sum += PULL[Math.round(left[i])];
    var at = rnd() * sum;
    for (i = 0; i < left.length - 1 && (at -= PULL[Math.round(left[i])]) >= 0;) i++;
    var v = left.splice(i, 1)[0];
    out.push(v >= 8 && rnd() < 0.6 ? v - 12 : v);
  }
  return out;
}
// One repeat of the line. `other` replaces some of the draws where the repeat varies.
function repeat(base, other, notes, P) {
  var n = P.steps, d = [], out = [], played = [], i, j;
  var changed = top(other ? Math.round((n - 1) * P.vary / 100) : 0, n, function (i) { return other && i ? i / n + other[i].change : -1; });
  for (i = 0; i < n; i++) d.push(changed[i] ? other[i] : base[i]);
  // The first step always plays home, so the line has a floor to stand on.
  var on = top(Math.max(1, Math.round(n * P.density / 100)), n, function (i) { return i ? d[i].on + (i % 4 === 2 ? 0.15 : i % 4 ? 0 : 0.1) : 9; });
  var away = top(Math.round((n - 1) * P.colour / 100), n, function (i) { return i ? d[i].colour : -1; });
  var leap = top(Math.round((n - 1) * P.jumps / 100), n, function (i) { return i ? d[i].jump : -1; });
  for (i = 0; i < n; i++) {
    if (!on[i]) { out.push(null); continue; }
    var pick = notes[Math.min(notes.length - 1, d[i].which < 0.5 ? 0 : d[i].which < 0.8 ? 1 : 2)] || 0;
    out.push({ interval: (away[i] ? pick : 0) + (leap[i] ? (d[i].down < 0.25 ? -12 : 12) : 0) });
    played.push(i);
  }
  // Slides first, wide steps before narrow ones; then accents, drawn to notes that are slid into or follow a gap.
  var gap = [], wide = [], can = 0;
  for (j = 0; j < played.length; j++) {
    var a = played[j], b = played[(j + 1) % played.length];
    gap[j] = (b - a + n) % n || n; wide[j] = Math.abs(out[b].interval - out[a].interval);
    if (wide[j] && gap[j] <= 2) can++;
  }
  var slid = top(Math.round(can * P.slide / 100), played.length, function (j) { return !wide[j] || gap[j] > 2 ? -9 : d[played[j]].slide + (wide[j] >= 5 ? 0.35 : 0) - (gap[j] > 1 ? 0.5 : 0); });
  var hard = top(Math.round(played.length * P.accent / 100), played.length, function (j) {
    var p = (j + played.length - 1) % played.length;
    return d[played[j]].accent + (slid[p] ? 0.25 : 0) + (gap[p] > 1 ? 0.2 : 0);
  });
  for (j = 0; j < played.length; j++) { out[played[j]].slide = slid[j]; out[played[j]].hard = hard[j]; }
  return out;
}
function run(notes, ctx, P) {
  var step = P.step ? STEP[P.step] : ctx.grid, n = P.steps, seed = (P.seed || ctx.seed) * 4, live = !P.scale && ctx.scaleOn;
  var home = P.root - (live ? ((P.root - ctx.root + 6) % 12 + 12) % 12 - 6 : 0), scale = P.scale ? SCALES[P.scale] : live ? ctx.intervals : SCALES[1];
  var set = palette(random(seed), scale), base = draws(random(seed + 1));
  // Repeats run A B A C, so four bars have a question and two answers.
  var A = repeat(base, null, set, P), B = repeat(base, draws(random(seed + 2)), set, P), C = repeat(base, draws(random(seed + 3)), set, P), order = [A, B, A, C];
  function time(k) { return ctx.start + (k + (k % 2 ? P.swing / 50 - 1 : 0)) * step; }
  var count = Math.min(4096, Math.ceil((ctx.end - ctx.start) / step - 1e-9)), out = [], at = [], view = [n], k, i;
  for (k = 0; k < count; k++) {
    var s = order[Math.floor(k / n) % 4][((k - P.turn) % n + n) % n];
    if (!s || time(k) >= ctx.end - 1e-9) continue;
    out.push({ pitch: home + s.interval, start_time: time(k), duration: 0, velocity: s.hard ? Math.min(127, P.level + 45) : P.level });
    at.push({ k: k, slide: s.slide, hard: s.hard });
  }
  // Backwards, because a slide must end before the note it reaches does.
  for (i = out.length - 1; i >= 0; i--) {
    var o = out[i], next = out[i + 1], w = at[i], long = time(w.k + 1) - o.start_time;
    w.slide = w.slide && !!next && at[i + 1].k - w.k <= 2 && next.pitch !== o.pitch;
    if (w.slide) o.duration = next.start_time - o.start_time + Math.min(0.2 * step, next.duration / 2);
    else o.duration = Math.min(long * Math.max(P.gate, i && at[i - 1].slide ? 50 : 0) / 100, ctx.end - o.start_time);
  }
  for (i = 0; i < out.length && at[i].k < n; i++) view.push(at[i].k, out[i].pitch - home, at[i].hard ? 1 : 0, at[i].slide ? 1 : 0);
  show("line", view);
  return out;
}
