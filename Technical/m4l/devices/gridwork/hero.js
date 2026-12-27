// The pattern: across are the steps, up are the lanes, or the pitch in Melody. A bar is as tall as the step is loud. A split bar is a
// ratchet, a hollow one plays by chance, and a line under it says that it remembers your pressure. The band below draws that pressure for the chosen step.
function draw(w, h) {
  var lane = V.chosen ? V.chosen[0] : P.lane, step = V.chosen ? V.chosen[1] : P.step;
  var rows = V.rows || [], n = P.steps, x0 = 12, top = 34, low = h - 36, wide = (w - 24) / n, gap = n > 32 ? 1 : 2, at = V.at ? V.at[0] : -1, i, j, tall, lo = 127, hi = 0, tune = V.tune || [], k = V.press || [-1], pts = [], s, parts, each, pads = V.pads ? V.pads[0] : "off";
  label(P.kind ? "Melody" : "Lane " + lane, 12, 24, 18);
  label(P.write ? "writing" : pads === "ours" ? "on the pads" : pads === "none" && P.grid ? "no Push found" : step ? "step " + step : "all steps", w - 12, 24, 11, 1);
  if (P.write) dot(w - 62, 20, 4, 1);
  for (j = 0; j < n; j += 4) bar(x0 + j * wide, top, 1, low - top, j % 16 ? 0.18 : 0.45);
  if (at >= 0 && at < n) bar(x0 + at * wide, top, wide, low - top, 0.18);
  for (j = 0; j < tune.length && P.kind; j++) if (tune[j] >= 0) { lo = Math.min(lo, tune[j]); hi = Math.max(hi, tune[j]); }
  tall = (low - top) / (P.kind ? 1 : 8);
  for (i = 0; i < rows.length; i++) {
    var base = low - i * tall, mine = P.kind || i === lane - 1;
    if (!P.kind && mine) bar(x0, base - tall, w - 24, tall, 0.12);
    for (j = 0; j < n; j++) {
      var c = rows[i].charAt(1 + 5 * j), v, x = x0 + j * wide + gap / 2, ww = Math.max(1.5, wide - gap), y = base - 1, hh, r;
      if (c === "." || !c) { if (mine && !P.kind) bar(x + ww / 2 - 0.5, base - 3, 1, 1.5, 0.5); continue; }
      v = (c.charCodeAt(0) - 65) / 25; r = Number(rows[i].charAt(3 + 5 * j));
      hh = P.kind ? 4 + 5 * v : Math.max(2, (tall - 3) * v); if (P.kind) y = low - 6 - (low - top - 20) * (hi > lo ? (tune[j] - lo) / (hi - lo) : 0.5);
      if (P.kind) ww = Math.min(wide * (rows[i].charCodeAt(5 + 5 * j) - 65) - gap, w - 12 - x);           // a melody note is as long as it sounds
      parts = ww > 3 * r ? r : 1; each = (ww + 1) / parts;
      for (s = 0; s < parts; s++) {
        if (rows[i].charAt(4 + 5 * j) === "?" && each > 3) { ink(1); mgraphics.set_line_width(1); mgraphics.rectangle(x + s * each + 0.5, y - hh + 0.5, each - 2, Math.max(1, hh - 1)); mgraphics.stroke(); }
        else bar(x + s * each, y - hh, each - 1, hh, mine ? 1 : 0.72);
      }
      if (rows[i].charAt(2 + 5 * j) === "k") bar(x, y + 0.6, ww, 1, 1);
    }
  }
  if (step && step <= n) { ink(1); mgraphics.set_line_width(1.5); mgraphics.rectangle(x0 + (step - 1) * wide, P.kind ? top : low - lane * tall, wide, P.kind ? low - top : tall); mgraphics.stroke(); }
  bar(x0, h - 10, w - 24, 1, 0.5);
  if (k.length < 8) label(step ? "no pressure on this step" : "choose a step to see its pressure", x0, h - 14, 10);
  else { for (i = 0; i < 8; i++) pts.push([x0 + (w - 24) * (i + 0.5) / 8, h - 10 - 20 * k[i] / 127]); area([[x0, h - 10], [x0, pts[0][1]]].concat(pts, [[w - 12, pts[7][1]], [w - 12, h - 10]]), 0.85); }
}
