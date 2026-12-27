// Up to four bars of the walk. A large dot is a root on its chord change, a ring is the step that leads into the next root.
// Chord names stand above their root; a line under them means they were read from the clip.
// Before the first notes it shows the default line.
var CHORDS = [0, "C", 0, "Am", 4, "Dm", 8, "G", 12], WALK = [16, 0, 36, 1, 1, 38, 0, 2, 40, 3, 3, 43, 2, 4, 45, 1, 5, 47, 0, 6, 48, 3, 7, 49, 2, 8, 50, 1, 9, 52, 0, 10, 50, 3, 11, 48, 2, 12, 43, 1, 13, 40, 0, 14, 38, 3, 15, 37, 2];
function draw(w, h) {
  var names = V.chords || CHORDS, list = V.walk || WALK, total = list[0] || 16, low = 999, high = 0, points = [], free = 0, i, last = "", crowd = 0;
  var across = function (t) { return 9 + t * (w - 14) / total; };
  for (i = 2; i < list.length; i += 3) { low = Math.min(low, list[i]); high = Math.max(high, list[i]); }
  var y = function (p) { return h - 7 - (p - low) * (h - 30) / Math.max(7, high - low); };
  for (i = 3; i < names.length; i += 2) if (names[i] !== names[i - 2]) crowd++;
  for (i = 1; i < names.length; i += 2) {
    var x = across(names[i + 1]), text = names[i];
    if (i > 1) bar(x - 5, 4, 1, h - 8, 0.16);
    if (text !== last && x - 4 >= free) { label(text, x - 3, 13, crowd > 4 ? 10 : 12, 0, 1); free = x + mgraphics.text_measure(text)[0]; if (names[0]) bar(x - 3, 15.5, free - x, 1.5, 0.6); last = text; }
  }
  for (i = 1; i < list.length; i += 3) points.push([across(list[i]), y(list[i + 1])]);
  path(points, 1, 0.4);
  for (i = 0; i < points.length; i++) {
    var role = list[3 * i + 3], a = points[i][0], b = points[i][1];
    if (role === 2) { colour(T.field); mgraphics.ellipse(a - 2.6, b - 2.6, 5.2, 5.2); mgraphics.fill(); ring(a, b, 2.4, 1.4, 1); } else dot(a, b, role === 1 ? 3.6 : 1.7, 1);
  }
}
