// The first repeat of the line. Height is pitch, a tall block is an accent, a slope is a slide, width is Gate, the thin rule is the home note.
// V.line is [steps, then step, semitones from home, accent, slide for each note].
// Until Live asks for notes, the line that the default settings give; the test keeps the two equal.
var DEFAULT = [16,0,0,1,0,2,0,0,0,4,0,1,0,5,3,0,0,6,0,0,1,7,12,0,0,8,-12,1,1,9,0,0,0,10,5,0,0,12,3,0,1,13,7,1,1,14,19,0,0];
function draw(w, h) {
  var v = V.line || DEFAULT, n = v[0], x = (w - 12) / n, low = -2, high = 2, i;
  for (i = 1; i < v.length; i += 4) { low = Math.min(low, v[i + 1]); high = Math.max(high, v[i + 1]); }
  function y(p) { return h - 9 - (p - low) / (high - low) * (h - 18); }
  for (i = 0; i < n; i += 4) bar(6 + i * x, 4, 1, h - 8, 0.25);
  bar(6, y(0) - 0.5, w - 12, 1, 0.35);
  for (i = 1; i < v.length; i += 4) {
    var left = 6 + v[i] * x + 1, wide = Math.max(2, v[i + 3] ? x * 0.55 : x * P.gate / 100), tall = v[i + 2] ? 9 : 4;
    bar(left, y(v[i + 1]) - tall / 2, wide, tall, v[i + 2] ? 1 : 0.7);
    if (v[i + 3] && i + 4 < v.length) path([[left + wide, y(v[i + 1])], [6 + v[i + 4] * x + 1, y(v[i + 5])]], 1.6, 0.9);
  }
}
