var LANES = ["a", "b", "c", "d"], STEP = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 1];

// True where a hit falls when `hits` are spread as evenly as possible over `steps`.
function hit(i, steps, hits, turn) { return ((((i - turn) % steps) + steps) % steps) * hits % steps < hits; }

function run(notes, ctx, P) {
  var out = [], step = P.step ? STEP[P.step] : ctx.grid, count = Math.min(4096, Math.ceil((ctx.end - ctx.start) / step - 1e-9));
  for (var l = 0; l < LANES.length; l++) {
    var k = LANES[l], steps = P["steps_" + k], hits = Math.min(P["hits_" + k], steps), turn = P["turn_" + k], first = 0;
    var rnd = random((P.seed || ctx.seed) * 4 + l);
    if (!hits) continue;
    while (!hit(first, steps, hits, turn)) first++;
    for (var i = 0; i < count; i++) {
      if (!hit(i, steps, hits, turn)) continue;
      var lift = (i % steps === first ? 1 : -0.5) * P.accent / 100 * 30, start = ctx.start + i * step;
      out.push({
        pitch: P["pitch_" + k], start_time: start, duration: Math.min(step * P.gate / 100, ctx.end - start),
        velocity: limit(Math.round(P["vel_" + k] + lift + (rnd() - 0.5) * 80 * P.vary / 100), 1, 127)
      });
    }
  }
  return noOverlap(out);
}
// A long Gate, or two lanes on one pitch, must not stack the same note.
function noOverlap(list) {
  var last = {}, out = [];
  list.sort(function (a, b) { return a.start_time - b.start_time || b.velocity - a.velocity; });
  for (var i = 0; i < list.length; i++) {
    var n = list[i], p = last[n.pitch];
    if (p && n.start_time - p.start_time < 1e-6) continue;
    if (p) p.duration = Math.min(p.duration, n.start_time - p.start_time);
    last[n.pitch] = n; out.push(n);
  }
  return out;
}
