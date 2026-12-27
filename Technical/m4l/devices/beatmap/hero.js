// Left the map with the current spot, right the first bar there: open hat, hat, snare and kick from top to bottom.
// V.bar is one word per drum with a loudness from 0 to 9 for each step.
// Until Live asks for notes, what the default settings give; the test keeps the two equal.
var DEFAULT = ["v9000600070006000","v0000900000009000","v0090609070900000","v0000000000000090"];
function draw(w, h) {
  var v = V.bar || DEFAULT, m = h - 10, left = m + 16, x = (w - left - 5) / 16, y = m / 4, i, d;
  bar(5, 5, m, m, 0.12);
  // Straight and Broken below, Half-time and Rolling above.
  for (i = 0; i < 4; i++) label("SBHR".charAt(i), i % 2 ? 2 + m : 8, i < 2 ? 2 + m : 15, 10, i % 2, 0.7);
  var px = 5 + 4 + P.x / 100 * (m - 8), py = 5 + m - 4 - P.y / 100 * (m - 8);
  path([[px, 5], [px, 5 + m]], 1, 0.35); path([[5, py], [5 + m, py]], 1, 0.35); dot(px, py, 4, 1);
  for (i = 0; i < 16; i += 4) bar(left + (i + 0.5) * x - 0.5, 4, 1, h - 8, 0.25);
  for (d = 0; d < v.length; d++) for (i = 0; i < 16; i++) {
    var s = +v[d].charAt(i + 1), cy = 5 + m - (d + 0.5) * y;
    if (s) dot(left + (i + 0.5) * x, cy, 1 + s / 9 * 2, 0.4 + s / 15);
  }
}
