// The loop as a ring, one spoke for each step from the top clockwise. Further out is higher, the thin circle is the centre note,
// and the outer edge is the full Spread.
// Filled dots came back from the last pass, open rings are new, short ticks are rests. The bar marks the step that plays.
function draw(w, h) {
  var list = V.ring || [], n = (list.length - 1) / 2, at = list[0], x = w / 2 + 22, y = h / 2, big = h / 2 - 8, small = 12, line = [], wide = Math.max(5, P.spread), i, a, c, s, r, on;
  label(NAME, 11, 23, 18);
  label("kept", 21, h - 25, 10); dot(14, h - 28.5, 3);
  label("new", 21, h - 10, 10); ring(14, h - 13.5, 2.6, 1.4);
  if (n < 1) return;
  ring(x, y, small + (big - small) / 2, 1, 0.3);
  for (i = 0; i < n; i++) {
    a = 2 * Math.PI * i / n - Math.PI / 2; c = Math.cos(a); s = Math.sin(a); on = list[1 + 2 * i] !== 99;
    r = small + (big - small) * (0.5 + (on ? Math.max(-1, Math.min(1, list[1 + 2 * i] / wide)) : 0) / 2);
    if (i === at) path([[x + c * 5, y + s * 5], [x + c * big, y + s * big]], 5, 0.28);
    if (on) line.push([x + c * r, y + s * r, list[2 + 2 * i]]);
    else path([[x + c * (r - 3), y + s * (r - 3)], [x + c * (r + 3), y + s * (r + 3)]], 1.4, 0.6);
  }
  if (line.length > 1) path(line.concat([line[0]]), 1.2, 0.45);
  for (i = 0; i < line.length; i++) line[i][2] ? open_(line[i][0], line[i][1], n > 16 ? 3 : 4.2) : dot(line[i][0], line[i][1], n > 16 ? 3 : 4.4);
}
function open_(x, y, r) { colour(T.field); mgraphics.ellipse(x - r, y - r, 2 * r, 2 * r); mgraphics.fill(); ring(x, y, r, 1.8, 1); }
