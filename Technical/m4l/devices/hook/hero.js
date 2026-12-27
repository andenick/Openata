// One phrase. Each letter heads its part; equal letters show equal shapes. A ring is a question that stays open,
// a full dot an answer that comes home. Before the first notes it shows the default melody.
var FIRST = ["A", 0, 0.1, 0, 0, 0.125, 0.2, 0, 0, 0.375, 0.4, 0.833, 0, 0.875, 0.1, 0.167, 0, "B", 1, 0.1, 0, 0, 1.125, 0.1, 0.167, 0, 1.25, 0.5, 0.333, 1, "A", 2, 0.1, 0, 0, 2.125, 0.2, 0, 0, 2.375, 0.4, 0.833, 0, 2.875, 0.1, 0.167, 0, "C", 3, 0.1, 0, 0, 3.125, 0.1, 0.667, 0, 3.25, 0.5, 0.833, 2];
function draw(w, h) {
  var list = V.line || FIRST, parts = 0, i, k = 0, left = 6, top = 17, x, y;
  for (i = 0; i < list.length; i++) if (typeof list[i] === "string") parts++;
  var wide = (w - 2 * left) / Math.max(1, parts), old = null;
  for (i = 0; i < list.length;) {
    if (typeof list[i] === "string") {
      label(list[i], left + k * wide + 2, 13, 12, 0, 1);
      if (k) bar(left + k * wide - 1.5, 5, 1, h - 10, 0.25);
      k++; i++; old = null; continue;
    }
    x = left + list[i] * wide + 1; y = h - 7 - list[i + 2] * (h - top - 9);
    var end = x + Math.max(2, list[i + 1] * wide - 2);
    if (old) path([old, [x, y]], 1, 0.35);
    path([[x, y], [end, y]], 3, 1);
    if (list[i + 3] === 1) { colour(T.field); mgraphics.ellipse(end - 3, y - 3, 6, 6); mgraphics.fill(); ring(end, y, 3, 1.5, 1); }
    if (list[i + 3] === 2) dot(end, y, 4, 1);
    old = [end, y]; i += 4;
  }
}
