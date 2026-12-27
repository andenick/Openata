// The tail as a falling landscape: time runs right, lows in front, highs behind. Each ridge ends when its pitch is gone.
// Pre-delay is the empty strip on the left. Freeze keeps every ridge level to the edge. Ducking presses the ridges down.
function draw(w, h) {
  var left = 14, right = w - 12, floor = h - 34, rows = 6, wide = right - left, k, i;
  // Decay stretches the picture; the scale is a square root, so short tails stay readable.
  var reach = wide * (0.16 + 0.9 * Math.sqrt(P.decay / 20)), start = left + 5 + Math.sqrt(P.pre_delay / 250) * 26, hold = P.freeze > 0;
  var press = Math.min(1, (M.duck || 0) / 36), ratio = Math.pow(1 / 16, P.damping / 100), step = 5 + P.size * 0.09;
  label("Clearing", 12, 24, 18);
  label(hold ? "held" : P.decay.toFixed(P.decay < 10 ? 1 : 0) + " s", w - 12, 24, 18, 1);
  path([[left, floor], [start, floor]], 1, 0.6); bar(left - 1, floor - 30, 2.5, 30, 1);
  for (k = rows - 1; k >= 0; k--) {
    var base = floor - k * 10.5, hz = 90 * Math.pow(2.6, k), r = hz * hz / (4000 * 4000), up = r / (1 + r);
    var life = 1 / (1 + (1 / ratio - 1) * up), low = P.low_cut / hz, tall = (30 - 2 * k) * (1 - press * 0.8) / Math.sqrt(1 + low * low), from = start + k * 5, pts = [[from, base]], x, y;
    for (x = from; x <= right; x += 1.5) {
      var t = (x - from) / reach, a = hold ? 1 : Math.max(0, 1 - t / life);
      // Reflections: spaced by Size, merging into a smooth fall.
      var u = (x - from) / step, bump = 1 - 0.45 * Math.exp(-(x - from) / 34) * (0.5 - 0.5 * Math.cos(6.2832 * u)) + P.motion / 100 * 0.1 * Math.sin(x * 0.11 + k * 1.3);
      y = tall * a * bump;
      pts.push([x, base - y]);
      if (a <= 0) break;
    }
    pts.push([Math.min(x, right), base]);
    colour(T.field); fillShape(pts);
    area(pts, 0.12); path(pts.slice(1, -1), k ? 1.3 : 1.8, 1 - 0.1 * k);
  }
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.level || 0)), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 29, (w - 24) * press, 4, 0.6);
  label("reverb level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + M.duck.toFixed(0) + " dB" : "duck " + P.duck.toFixed(0) + " dB", w - 12, h - 5, 10, 1, 0.8);
}
function fillShape(p) {
  for (var i = 0; i < p.length; i++) i ? mgraphics.line_to(p[i][0], p[i][1]) : mgraphics.move_to(p[i][0], p[i][1]);
  mgraphics.close_path(); mgraphics.fill();
}
