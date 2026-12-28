// Above, the registers as the finger on the newest note sets them, and the three ensemble lines over the next four seconds: how far each is behind, slow
// swing and fast shimmer together. While it sounds they run along with the real ones, and Swirl stirs them. Below, one string for each sounding note,
// lowest first: as long as Level, as thick as Bright, leaning with the bend, trembling with Shake, broken up by Beat, and the dot where Violin has moved
// it, low down for the cellos. When nothing sounds, the strings say what a finger does.
function part(x) { return Math.max(0, Math.min(1, x)); }
var GOAL = ["Off", "Pitch", "Bright", "Violin", "Level", "Beat", "Shake", "Swirl"], TONES = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
function draw(w, h) {
  var left = 68, wide = w - 80, top = 38, low = 80, mid = (top + low) / 2, amp = (low - top) / 2, i, j, k, t, x, y, v, g, list = [];
  var f = V.all || [0, 0, -1, 0], runs = M.slow > -0.5, slow = runs ? M.slow : 0, fast = runs ? M.fast : 0, speed = P.speed * Math.pow(2, 1.6 * f[1]), deep = Math.max(0, Math.min(1.1, P.depth / 100 + 0.4 * f[1] * (f[1] > 0 ? 1 : 2.5)));
  for (i = 0; i < 24; i++) { v = V["v" + i]; if (v && v[0]) { g = V["w" + i] || [0, 0, 0, 0]; list.push([Math.abs(v[0]) - 1, v[0] > 0, v[1], v[2], v[3], g[0], g[1], g[2], i === f[2]]); } }
  list.sort(function (a, b) { return a[0] - b[0]; });
  function place(upper) { return Math.max(0, Math.min(2, P.stops / 50 + 2 * upper)); }
  function feet(r) { return [part(1.5 - r), (0.65 + 0.35 * (1 - Math.abs(r - 1))) * Math.min(1, 2.5 * r, (2 - r) / 0.6), part(r - 0.4)]; }

  for (v = 0, i = 0; i < list.length; i++) if (list[i][8]) v = list[i][4];
  var bars = feet(place(v)), names = ["16'", "8'", "4'"];
  for (i = 0; i < 3; i++) {
    bar(12 + i * 16, low - (low - top) * bars[i], 11, (low - top) * bars[i] + 1, 0.85);
    label(names[i], 17.5 + i * 16, low + 12, 10, 0.5, 0.85);
  }
  bar(left, low, wide, 0.8, 0.5);
  for (k = 0; k < 3; k++) {
    var line = [], turn = [0, 1, -1][k] / 3;
    for (i = 0; i <= 240; i++) {
      t = i / 60;
      x = 0.88 * Math.sin(2 * Math.PI * (slow + speed * t + turn)) + 0.12 * Math.sin(2 * Math.PI * (fast + 7.7 * Math.sqrt(speed) * t + turn));
      line.push([left + wide * i / 240, mid - amp * deep * x]);
    }
    path(line, [2.6, 1.9, 1.9][k], [1, 0.72, 0.5][k]);
  }
  for (i = 0; i <= 4; i += 2) label(i + (i ? " s" : ""), left + wide * i / 4, low + 12, 10, i / 4, 0.85);
  label("Strings", 12, 24, 18);
  label(f[0] > 1 ? f[0] + " notes" : "three delay lines", w - 12, 24, 10, 1, 0.85);

  // Notes.
  top = 98; low = h - 9; wide = w - 24;
  if (!list.length) {
    for (i = 0; i < 5; i++) {
      t = 12 + (wide + 4) * i / 5; v = ["press", "slide", "side", "strip", "wheel"][i];
      colour(T.ink, 0.12); mgraphics.rectangle_rounded(t, top, (wide + 4) / 5 - 4, low - top, 5, 5); mgraphics.fill();
      label(["Press", "Slide", "Side", "Strip", "Wheel"][i], t + 4, top + 14, 10, 0, 0.8); label(GOAL[P[v + "_to"]], t + 4, top + 27, 10);
      if (P[v + "_to"]) label(P[v + "_amt"].toFixed(0), t + 4, top + 40, 10, 0, 0.8);
    }
    return;
  }
  var n = list.length, room = Math.min(30, wide / n), tall = low - top - (n < 14 ? 11 : 0), string, long_, lean;
  for (i = 0; i < n; i++) {
    v = list[i]; x = 12 + room * (i + 0.5); long_ = Math.max(0.03, Math.min(1, (P.rest / 100 + v[5]) / 2)) * tall; lean = Math.max(-1, Math.min(1, v[2] / 2)) * Math.min(9, 0.4 * room); y = top + tall;
    bar(x - 0.3, top, 0.6, tall, 0.25);
    k = v[1] ? 1 : 0.5; g = Math.abs(v[6]);
    string = []; for (j = 0; j <= 40; j++) { t = j / 40; string.push([x + lean * t + 0.22 * room * v[7] * Math.sin(t * 6 * Math.PI), y - long_ * t]); }
    if (g < 0.02) path(string, 1 + 1.5 * Math.pow(3, v[3]), k); else for (j = 0; j < 40; j += 8) path(string.slice(j, j + 2 + Math.round(7 * (1 - g))), 1 + 1.5 * Math.pow(3, v[3]), k);
    t = place(v[4]) / 2; dot(x + lean * t, y - long_ * t, Math.min(3.6, 0.3 * room), k);
    if (n < 14) label(TONES[v[0] % 12], x, h - 7, 10, 0.5, k);
  }
}
