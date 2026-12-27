// One row per part, the last 16 notes from left to right, dot size is loudness. Parts that this copy does not play are rings.
function draw(w, h) {
  var n = P.parts, list = V.deal || demo(), top = 36, gap = (h - top - 14) / n, k, i, prev = null, count = list.length / 3, step = (w - 42) / 15;
  label(P.part ? "Part " + P.part : "All parts", 12, 24, 18);
  label(["in order", "by chance", "by pitch", "by loudness", "by step"][P.rule], w - 12, 24, 11, 1);
  for (k = 0; k < n; k++) {
    var y = h - 14 - (k + 0.5) * gap, mine = !P.part || P.part - 1 === k;
    label(k + 1, 12, y + 4, 11, 0, mine ? 1 : 0.6); bar(24, y - 0.5, w - 34, 1, mine ? 0.5 : 0.25);
  }
  for (i = 0; i < count; i++) {
    var x = 30 + i * step, a = place(list[3 * i], h, gap), b = place(list[3 * i + 1], h, gap);
    if (list[3 * i] >= n) { prev = null; continue; }
    if (prev !== null) path([[x - step, prev], [x, a]], 1, 0.3);
    prev = a; mark(x, a, list[3 * i], list[3 * i + 2]);
    if (list[3 * i + 1] >= 0 && list[3 * i + 1] < n) mark(x, b, list[3 * i + 1], list[3 * i + 2]);
  }
}
function place(k, h, gap) { return h - 14 - (k + 0.5) * gap; }
function mark(x, y, k, v) { var r = 2 + v / 127 * 3; if (!P.part || P.part - 1 === k) dot(x, y, r, 1); else ring(x, y, r - 0.5, 1, 0.7); }
// Before the first note: what taking turns looks like.
function demo() {
  var l = [], i, k, n = P.parts;
  for (i = 0; i < 16; i++) { k = Math.floor(i / P.run) % (P.turn === 2 ? 2 * n - 2 : n); l.push(P.turn === 1 ? n - 1 - k : k < n ? k : 2 * n - 2 - k, -1, i % 4 ? 75 : 110); }
  return l;
}
