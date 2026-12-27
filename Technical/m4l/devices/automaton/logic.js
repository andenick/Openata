// Notes from an elementary cellular automaton: a ring of cells, each alive or dead, where a cell's next state depends on
// itself and its two neighbours. The 8 cases are the 8 bits of Rule. S. Wolfram, "Statistical mechanics of cellular automata",
// Reviews of Modern Physics 55 (1983), 601-644. How the cells become notes is our own.
var STEP = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 1], ALIVE = [0, 0.25, 0.5, 0.75], STILL = 4;
var SCALES = [null, [0, 3, 5, 7, 10], [0, 2, 3, 5, 7, 8, 10], [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 9, 10], [0, 2, 4, 6, 8, 10], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]];

function firstRow(start, cells, rnd, again) {
  var row = [], free = [], i, n = start ? Math.max(1, Math.round(cells * ALIVE[start])) : 1;
  for (i = 0; i < cells; i++) { row.push(0); free.push(i); }
  if (!start && !again) row[Math.floor(cells / 2)] = 1;
  else while (n--) row[free.splice(Math.floor(rnd() * free.length), 1)[0]] = 1;
  return row;
}
function nextRow(row, rule) {
  var n = row.length, out = [], i;
  for (i = 0; i < n; i++) out.push(rule >> (4 * row[(i + n - 1) % n] + 2 * row[i] + row[(i + 1) % n]) & 1);
  return out;
}
// All rows of one loop. Many rules die out or freeze; then a new first row is drawn, so that every rule makes music.
// A frozen row stays for STILL rows, because a held chord or a steady bar is worth hearing.
function grow(P, seed) {
  var rnd = random(seed * 3), flips = random(seed * 3 + 1), row = firstRow(P.start, P.cells, rnd, false), rows = [row], same = 1, i;
  while (rows.length < P.rows) {
    var old = row; row = nextRow(row, P.rule);
    for (i = 0; i < P.cells; i++) if (flips() < P.noise / 200) row[i] = 1 - row[i];
    same = row.join("") === old.join("") ? same + 1 : 1;
    if (row.indexOf(1) < 0 || same > STILL) { row = firstRow(P.start, P.cells, rnd, true); same = 1; }
    rows.push(row);
  }
  return rows;
}
function run(notes, ctx, P) {
  var step = P.step ? STEP[P.step] : ctx.grid, seed = P.seed || ctx.seed, live = !P.scale && ctx.scaleOn;
  var home = P.root - (live ? ((P.root - ctx.root + 6) % 12 + 12) % 12 - 6 : 0), scale = P.scale ? SCALES[P.scale] : live ? ctx.intervals : SCALES[1];
  var rows = grow(P, seed), pick = random(seed * 3 + 2), count = Math.min(2048, Math.ceil((ctx.end - ctx.start) / step - 1e-9));
  var rhythm = P.read === 1, lanes = rhythm ? P.voices : P.cells, round = rhythm ? P.cells * P.rows : P.rows, plan = [], out = [], t, l;
  function living(l, t) { return rhythm ? rows[(Math.floor(t / P.cells) + l) % P.rows][t % P.cells] : rows[t % P.rows][l]; }
  // 0 dead, 1 alive but not heard, 2 sounding, 3 a note starts. One loop is planned, then repeated exactly.
  // At least 32 steps are planned, so the display does not depend on the length of the selection.
  for (t = 0; t < Math.min(round, Math.max(count, 32)); t++) {
    var now = [], born = [], heard = 0;
    for (l = 0; l < lanes; l++) {
      var on = living(l, t), before = t ? plan[t - 1][l] : 0;
      now.push(on); if (!on) continue;
      if (before > 1) { now[l] = 2; heard++; } else if (!before) born.push(l);
    }
    while (born.length && heard < P.voices) { now[born.splice(Math.floor(pick() * born.length), 1)[0]] = 3; heard++; }
    plan.push(now);
  }
  function pitch(l) {
    var i = l * P.leap, p = home + 12 * Math.floor(i / scale.length) + scale[i % scale.length];
    while (p > 127) p -= 12;
    return p;
  }
  function beat(t) { var at = t * step, near = function (g) { return Math.abs(at / g - Math.round(at / g)) * g < 0.02; }; return near(1) ? 1 : near(0.5) ? -0.2 : -0.7; }
  for (t = 0; t < count; t++) for (l = 0; l < lanes; l++) {
    var at = t % round, state = plan[at][l], from = ctx.start + t * step, long = 1;
    if (P.hold ? state !== 3 : state < 2) continue;
    if (P.hold) while (at + long < round && t + long < count && plan[at + long][l] === 2) long++;
    out.push({ pitch: pitch(l), start_time: from, duration: Math.min(long * step, ctx.end - from) * P.gate / 100, velocity: limit(Math.round(P.level + 30 * P.accent / 100 * beat(t)), 1, 127) });
  }
  var view = [], wide = Math.min(plan.length, round > 16 ? 32 : 16);
  for (t = 0; t < wide; t++) view.push("c" + plan[t].join(""));
  show("cells", view);
  return noOverlap(out);
}
// High cells can fold down onto a pitch that is already sounding.
function noOverlap(list) {
  var last = {}, out = [];
  list.sort(function (a, b) { return a.start_time - b.start_time || b.duration - a.duration; });
  for (var i = 0; i < list.length; i++) {
    var n = list[i], p = last[n.pitch];
    if (p && n.start_time - p.start_time < 1e-6) continue;
    if (p) p.duration = Math.min(p.duration, n.start_time - p.start_time);
    last[n.pitch] = n; out.push(n);
  }
  return out;
}
