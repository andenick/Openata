// Melodies with a form. The code and all weights are our own; the ideas come from:
// - Pitch: notes stay near each other and near the middle of their range, as in D. Temperley, "A Probabilistic Model of Melody
//   Perception", Cognitive Science 32, 2008. The turn after a leap: P. von Hippel and D. Huron, "Why Do Skips Precede
//   Reversals?", Music Perception 18, 2000. The arch as default: D. Huron, "The Melodic Arch in Western Folksongs", 1996.
// - Rhythm: strong and weak places in the bar, from F. Lerdahl and R. Jackendoff, "A Generative Theory of Tonal Music", 1983.
// - Question on an open note, answer on a closed one: W. Caplin, "Classical Form", 1998, on the period.
//
// A part is { on: slots that hold a note, at: scale steps above the lowest note, one per slot in `on` }.
var FORMS = ["ABAC", "AAAB", "AABA", "ABAB"], SCALES = [null, [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 4, 7, 9], [0, 3, 5, 7, 10]];
function mod(a, n) { return ((a % n) + n) % n; }

// Every pitch of the scale, from low to high.
function ladder(ctx, P) {
  var root = P.key ? P.key - 1 : mod(ctx.root, 12), set = SCALES[P.mode] || ctx.intervals, out = [], p;
  for (p = 0; p < 128; p++) if (!set.length || set.indexOf(mod(p - root, 12)) >= 0) out.push(p);
  return { root: root, pitches: out };
}
// Strength of a time inside the part, from 1 on its first beat to 0.1 on the weakest place.
function weight(t, length) {
  var on = function (g) { return Math.abs(t / g - Math.round(t / g)) < 1e-6; };
  return t < 1e-6 ? 1 : length > 3 && on(2) ? 0.8 : on(1) ? 0.65 : on(0.5) ? 0.35 : 0.1;
}
// How much a place wants a note, for a taste between the beats and the places between them.
function wish(t, length, offbeat) {
  var w = weight(t, length), off = w >= 1 ? 0.45 : w > 0.6 ? 0.2 : w > 0.3 ? 1 : 0.65;
  return w + (off - w) * offbeat;
}
// The `count` places with the highest score, in order of time.
function best(score, count) {
  return score.map(function (s, i) { return [s, i]; }).sort(function (a, b) { return b[0] - a[0] || a[1] - b[1]; }).slice(0, count).map(function (x) { return x[1]; }).sort(function (a, b) { return a - b; });
}
function path(kind, u) { return [Math.sin(Math.PI * u), 1 - Math.sin(Math.PI * u), u, 1 - u, 0.5 + 0.5 * Math.sin(2 * Math.PI * u)][kind]; }
// Draws one scale step per note: near the contour, near the note before, back after a leap, chord notes on the beat.
function line(on, chance, shift, G) {
  var out = [], last = null, move = 0, reach = 0.8 + 3.2 * G.leaps, loose = 0.6 + G.range * 0.16;
  for (var i = 0; i < on.length; i++) {
    var t = on[i] * G.step, u = on.length > 1 ? (on[i] - on[0]) / (on[on.length - 1] - on[0]) : 0.5, aim = limit(path(G.contour, u) * G.range + shift, 0, G.range), w = [], total = 0, d;
    for (d = 0; d <= G.range; d++) {
      var x = Math.exp(-(d - aim) * (d - aim) / (2 * loose * loose)), by = last === null ? 0 : d - last;
      if (last !== null) x *= (by ? 1 : 0.4) * Math.exp(-by * by / (2 * reach * reach)) * (Math.abs(move) > 2 && by * move > 0 ? 0.25 : 1);
      if (weight(t, G.length) > 0.6 && G.stable(d)) x *= 2.5;
      w.push(x); total += x;
    }
    var at = chance[i % chance.length] * total;
    for (d = 0; d < G.range && at >= w[d]; d++) at -= w[d];
    move = last === null ? 0 : d - last; last = d; out.push(d);
  }
  return out;
}
// Gives a part its last note: the nearest of the wanted notes, reached by step.
function close(part, wanted, G) {
  var at = part.at.slice(), n = at.length - 1, goal = -1, d;
  for (d = 0; d <= G.range; d++) if (wanted(d) && (goal < 0 || Math.abs(d - at[n]) < Math.abs(goal - at[n]))) goal = d;
  if (goal < 0) return part;
  at[n] = goal;
  if (n > 1 && Math.abs(at[n - 1] - goal) > 2 || n > 1 && at[n - 1] === goal) at[n - 1] = goal + (at[n - 2] >= goal && goal < G.range || goal === 0 ? 1 : -1);
  return { on: part.on, at: at };
}
// A part returns with some notes moved by one step. Its first and last note stay, because the ear knows it by them.
function changed_(part, amount, rnd, G) {
  return { on: part.on, at: part.at.map(function (d, i) { var a = rnd(), b = rnd(); return i && i < part.at.length - 1 && a < amount ? limit(d + (b < 0.5 ? -1 : 1), 0, G.range) : d; }) };
}
function compose(ctx, P, length, step) {
  var scale = ladder(ctx, P), n = Math.max(1, Math.floor(length / step + 1e-6)), rnd = random((P.seed || ctx.seed) * 3), other = random((P.seed || ctx.seed) * 3 + 1), i, c = P.contrast / 100;
  var middle = 0; while (middle < scale.pitches.length - 1 && scale.pitches[middle] < P.centre) middle++;
  var range = Math.min(P.range, scale.pitches.length - 1), low = limit(middle - Math.round(range / 2), 0, scale.pitches.length - 1 - range);
  // The range must hold the root somewhere, or the answer has no home to come to.
  var rel = function (d) { return mod(scale.pitches[low + d] - scale.root, 12); }, held = function () { for (var d = 0; d <= range; d++) if (!rel(d)) return true; return false; };
  for (i = 0; !held() && i < 12 && low > 0; i++) low--;
  var G = { step: step, length: length, range: range, leaps: P.leaps / 100, contour: P.contour, stable: function (d) { return [0, 3, 4, 7].indexOf(rel(d)) >= 0; } };
  var a = [], b = [], chance = [], fresh = [], count = Math.max(1, Math.round(n * P.density / 100)), free = Math.max(1, Math.min(n, Math.ceil(n * (1 - P.space / 100) - 1e-6)));
  for (i = 0; i < n; i++) {
    var w = wish(i * step, length, P.offbeat / 100), x = w + 0.7 * rnd(), y = w + 0.7 * other();
    a.push(x); b.push(x + (y - x) * c); chance.push(rnd()); fresh.push(other() < c ? other() : chance[i]);
  }
  var A = { on: best(a, count) }, on = best(b, count).filter(function (s) { return s < free; });
  A.at = line(A.on, chance, 0, G);
  // The ending falls on a beat, unless the player asked for offbeats, and rests until the part is over.
  var end = on.length ? on[on.length - 1] : 0;
  if (P.offbeat <= 60) { while (end > 0 && weight(end * step, length) < 0.6) end--; if (!end && free * step > 1) end = Math.floor(1 / step + 1e-6); }
  on = on.filter(function (s) { return s < end; }).concat(end);
  var B = { on: on, at: line(on, fresh, c * 2, G) };
  var goal = [[0], [3, 4], [7]][P.ending], home = function (d) { return goal.indexOf(rel(d)) >= 0; }, root = function (d) { return !rel(d); }, open = function (d) { return [2, 7, 10, 11].indexOf(rel(d)) >= 0; };
  for (i = 0, x = false; i <= range; i++) x = x || home(i);
  if (!x) home = root;
  return { A: A, open: close(B, open, G), shut: close(B, home, G), home: function (part) { return close(part, home, G); }, G: G, free: free, slots: n, pitch: function (d) { return scale.pitches[low + d]; } };
}
function run(notes, ctx, P) {
  var total = ctx.end - ctx.start, bar = barBeats(P.meter), length = [total >= 2 * bar ? Math.min(2 * bar, total / 4) : total / 2, 2, bar, 2 * bar][P.unit], step = [length >= bar ? 0.5 : 0.25, 0.5, 1 / 3, 0.25][P.step];
  length = Math.min(length, total); step = Math.min(step, length);
  var count = Math.min(2048, Math.max(1, Math.ceil(total / length - 1e-6))), form = FORMS[P.form], music = compose(ctx, P, length, step), out = [], view = [], rnd = random((P.seed || ctx.seed) * 3 + 2), seen = {};
  for (var i = 0; i < count; i++) {
    var left = count - (i - i % 4), last = i % 4 === 3 || i === count - 1, letter = last ? form.charAt(3) : left < 4 && i % 4 === left - 1 ? form.charAt(3) : form.charAt(i % 4);
    var ends = letter !== "A" || last, shut = last || P.form === 3 && letter === "B", part = letter === "A" ? (last ? music.home(music.A) : music.A) : shut ? music.shut : music.open;
    if (seen[letter + shut] && P.vary) part = changed_(part, P.vary / 100, rnd, music.G);
    seen[letter + shut] = true;
    if (i < 4) view.push(letter);
    // The time may end inside the last part. Then the part is shortened first and brought home afterwards.
    var room = Math.min(length, total - i * length), free = Math.max(Math.min(step, room), Math.min(room, music.free * step * room / length));
    if (room < length - 1e-6) { var fits = part.on.filter(function (s) { return s * step < free - 1e-6; }).length; part = music.home(fits ? { on: part.on.slice(0, fits), at: part.at.slice(0, fits) } : { on: [0], at: part.at.slice(0, 1) }); }
    for (var k = 0; k < part.on.length; k++) {
      var t = part.on[k] * step, final = ends && k === part.on.length - 1, next = k + 1 < part.on.length ? part.on[k + 1] * step : ends && letter !== "A" ? Math.max(t + step, free) : room;
      var start = ctx.start + i * length + t, stop = Math.min(ctx.end, start + (Math.min(next, room) - t) * (final ? 1 : P.gate / 100));
      out.push({ pitch: music.pitch(part.at[k]), start_time: start, duration: stop - start, velocity: limit(Math.round(P.level + P.accent / 100 * 40 * (weight(t, length) - 0.45)), 1, 127) });
      if (i < 4) view.push(i + t / length, (stop - start) / length, part.at[k] / music.G.range, final ? shut ? 2 : 1 : 0);
    }
  }
  show("line", view);
  return out;
}
