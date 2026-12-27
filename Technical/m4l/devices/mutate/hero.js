// Piano roll of the variation. Faint outlines are the notes as they were, solid bars are moved or new, thin bars were kept, dots are anchors.
function draw(w, h) {
  var list = V.notes && V.notes.length ? V.notes : demo(), info = V.notes ? V.info : [4, 3, 10], low = 127, high = 0, i, top = 17, left = 7, wide = w - 14;
  for (i = 0; i + 3 < list.length; i += 4) { low = Math.min(low, list[i + 2]); high = Math.max(high, list[i + 2]); }
  var beats = Math.max(1, info[0]), view = Math.min(16, Math.ceil(beats - 0.01)), rows = Math.max(5, high - low), thick = limit_((h - top - 7) / rows / 5) * 3 + 2, mid = (low + high) / 2;
  var y = function (p) { return top + (h - top - 7) * (0.5 - (p - mid) / rows); }, x = function (t) { return left + limit_(t / view) * wide; };
  for (i = 0; i <= view; i++) bar(x(i) - 0.5, top - 2, 1, h - top - 1, i % 4 ? 0.12 : 0.3);
  for (i = 0; i + 3 < list.length; i += 4) {
    var t = list[i], state = list[i + 3], a = x(t), b = Math.max(a + 2.5, x(t + list[i + 1]) - 1), c = y(list[i + 2]);
    if (t >= view) continue;
    if (state === 3) path([[a, c - thick / 2 + 0.4], [b, c - thick / 2 + 0.4], [b, c + thick / 2 - 0.4], [a, c + thick / 2 - 0.4], [a, c - thick / 2 + 0.4]], 0.8, 0.5);
    else if (state === 2) bar(a, c - thick / 2, b - a, thick, 1);
    else bar(a, c - 1, b - a, 2, 0.75);
    if (state === 1) dot(a + 0.5, c, 2.4, 0.75);
  }
  label("Changed " + info[1] + " of " + info[2], 7, 11, 10);
}
function limit_(v) { return v < 0 ? 0 : v > 1 ? 1 : v; }
// Before the first notes arrive.
function demo() {
  var p = [60, 63, 65, 67, 70, 67, 65, 63], l = [], i;
  for (i = 0; i < 8; i++) { var c = i === 2 || i === 5 || i === 6; if (c) l.push(i / 2, 0.45, p[i], 3); l.push(i / 2, 0.45, p[i] + (c ? 2 : 0), c ? 2 : i ? 0 : 1); }
  return l;
}
