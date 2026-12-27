// Faint posts are the written times, dots are the played times, dot size is velocity. Two beats fit the width.
function draw(w, h) {
  var list = V.notes || demo(), scale = (w - 16) / 2, y = h / 2, i;
  bar(6, y - 0.5, w - 12, 1, 0.3);
  for (i = 0; i <= 8; i++) bar(8 + i * scale / 4 - 0.5, i % 4 ? y - 6 : 5, 1, i % 4 ? 12 : h - 10, 0.35);
  for (i = 0; i + 2 < list.length; i += 3) {
    if (list[i] >= 2) break;
    var a = 8 + list[i] * scale, b = Math.min(w - 5, 8 + list[i + 1] * scale);
    path([[a, y], [b, y]], 3, 0.8);
    dot(b, y, 1.5 + list[i + 2] / 127 * 5, 1);
  }
}
// Before the first notes arrive: eight sixteenths with the current swing.
function demo() {
  var l = [], i, s = P.pair ? 0.5 : 0.25;
  for (i = 0; i < 8; i++) { var t = i * 0.25, p = t / (2 * s) % 1; l.push(t, t + (p === 0.5 ? (P.swing / 100 - 0.5) * 2 * s : 0) + P.lean / 400, i % 4 ? 70 : 105); }
  return l;
}
