// Grooves of a worn recording. Wobble bends them, Drive makes them heavy, Crush cuts them into steps, Age breaks them up,
// Hiss and Crackle lie on top as dust, Space leaves a shadow behind them.
function rand(n) { var x = Math.sin(n * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); }
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 38, bottom = h - 10, lines = 10, gap = (bottom - top) / lines, i, k, x, y, pts;
  var bendy = P.wobble / 100, age = P.age / 100, cells = P.crush > 1 ? Math.round(44 - 34 * P.crush / 100) : 66, now = M.sway || 0;
  label("Keepsake M", 12, 24, 18);
  function groove(l, dx, dy, thick, a) {
    pts = [];
    function flush() { if (pts.length > 1) path(pts, thick, a); pts = []; }
    for (k = 0; k <= cells; k++) {
      var u = k / cells, ends = Math.min(u, 1 - u) * 2;
      x = x0 + (x1 - x0) * u + dx;
      y = top + gap * (l + 0.5) + dy + bendy * gap * 2.6 * Math.sin(u * 5.2 + l * 0.22 + now * 2.2) * (0.35 + 0.65 * u) + gap * 0.3 * Math.sin(u * 70 + l * 2.1) * Math.pow(Math.sin(u * 7 + l * 1.3), 2);
      // Age eats the ends first, then holes.
      if (ends < age * 0.75 * rand(l * 97 + (u < 0.5 ? 0 : 7)) || rand(l * 31 + Math.floor(u * 17) + 500) < age * age * 0.5) { flush(); continue; }
      if (P.crush > 1 && pts.length) pts.push([x, pts[pts.length - 1][1]]);
      pts.push([x, y]);
    }
    flush();
  }
  for (i = 0; i < lines; i++) {
    if (P.space > 1) groove(i, 3 + P.space * 0.04, 3 + P.space * 0.03, 2, 0.08 + 0.22 * P.space / 100);
    groove(i, 0, 0, 1 + 3 * P.drive / 100, 0.95);
  }
  for (i = 0; i < P.dust * 1.2; i++) bar(x0 + rand(i + 900) * (x1 - x0), top + rand(i + 1700) * (bottom - top), 1, 1, 0.55);
  for (i = 0; i < P.crackle * 0.28; i++) dot(x0 + rand(i + 40) * (x1 - x0), top + rand(i + 333) * (bottom - top), 1 + 1.6 * rand(i + 77), 0.9);
}
