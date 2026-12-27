// The phrase as notes. The first block is the motif, a thread shows the shape of each copy, words say how it was varied.
var WORDS = ["", "inv", "rev", "inv rev"];
var DEMO = { parts: [4, 1, 1, 1, 1, 1, 2, 1, 0, 2, 3, 1, 1, 3], notes: [0, .5, 60, .5, .25, 62, .75, .25, 67, 1, .5, 62, 1.5, .25, 60, 1.75, .25, 55, 2, .5, 64, 2.5, .25, 65, 2.75, .25, 71, 3, .5, 65, 3.5, .25, 64, 3.75, .25, 60] };
function draw(w, h) {
  var live = V.parts && V.parts[0] > 0, s = live ? V : DEMO, p = s.parts, l = s.notes, a = live ? 1 : 0.5, x = 5, wide = w - 10, i, j, lo = 127, hi = 0;
  var blocks = p[1] > 0 ? [[0, p[1], 0, 0]] : [], across = function (b) { return x + b / p[0] * wide; };
  for (i = 2; i + 3 < p.length; i += 4) blocks.push([p[i], p[i + 1], p[i + 2], p[i + 3]]);
  for (i = 0; i + 2 < l.length; i += 3) { lo = Math.min(lo, l[i + 2]); hi = Math.max(hi, l[i + 2]); }
  var t = 3, span = Math.max(10, hi - lo), mid = (hi + lo) / 2, low = h - 16, down = function (q) { return 5 + (low - 5 - t) * (0.5 - (q - mid) / span); };
  for (j = 0; j < blocks.length; j++) {
    var b = blocks[j], left = across(b[0]), right = across(b[0] + b[1]), line = [], text = !j && p[1] > 0 ? "motif" : (WORDS[b[2]] + (b[3] ? " " + (b[3] > 0 ? "+" : "") + b[3] : "")).replace(/^ /, "");
    if (!j && p[1] > 0) bar(left - 1, 3, right - left, live ? h - 6 : low - 3, 0.13); else if (left > x + 1) bar(left - 1, 3, 1, live ? h - 6 : low - 3, 0.4);
    for (i = 0; i + 2 < l.length; i += 3) if (l[i] >= b[0] - 1e-6 && l[i] < b[0] + b[1] - 1e-6) {
      var from = across(l[i]), to = Math.max(from + 2, across(l[i] + l[i + 1]) - 1), y = down(l[i + 2]);
      bar(from, y, to - from, t, a);
      if (!line.length || from - line[line.length - 1][0] > 0.5) line.push([from, y + t / 2]);
    }
    if (line.length > 1) path(line, 1, a * 0.6);
    mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(10);
    if (!live) text = j ? "" : "Select a melody";
    if (text && (!live || mgraphics.text_measure(text)[0] <= right - left - 3)) label(text, left + 2, h - 6, 10, 0, 1);
  }
}
