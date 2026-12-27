// The phrase as a path between three levels: tonic at the bottom, predominant, dominant on top. The words are the chords:
// roman numerals, or plain chord names while the Sound page is open. Before the first notes it shows the default phrase.
// If one name would not fit, all of them lose their 7 or 9.
var FIRST = [0, "I", "C", 0, "vi", "Am", 1, "ii", "Dm", 2, "V", "G"];
function draw(w, h) {
  var list = V.path || FIRST, n = Math.floor(list.length / 3), left = 13, step = (w - left - 3) / Math.max(1, n), points = [], tight = false, i;
  var level = function (f) { return h - 9 - f * (h - 18) / 2; }, mid = function (i) { return left + (i + 0.5) * step; }, text = function (i) { return list[3 * i + (page_ === 1 ? 2 : 1)]; };
  for (i = 0; i < 3; i++) { label(["T", "P", "D"][i], 5, level(i) + 3.5, 10, 0, 0.55); bar(left, level(i) - 0.5, w - left - 5, 1, 0.16); }
  for (i = 0; i < n; i++) { points.push([mid(i), level(list[3 * i])]); tight = tight || wide(text(i)) > step + 6; }
  path(points, 1.5, 0.45);
  for (i = 0; i < n; i++) {
    var word = tight ? text(i).replace(/M?[79](?=$|\/)/, "") : text(i), y = level(list[3 * i]), half, x;
    half = wide(word) / 2 + 2.5; x = Math.min(mid(i), w - half - 1);
    colour(T.field); mgraphics.rectangle_rounded(x - half, y - 7.5, 2 * half, 15, 6, 6); mgraphics.fill();
    label(word, x, y + 4, n > 6 ? 10 : 12, 0.5, 1);
  }
}
function wide(text) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size((V.path || FIRST).length > 18 ? 10 : 12); return mgraphics.text_measure(text)[0]; }
