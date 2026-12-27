// The way from finger to result. Across: pressure from the pad. Up: what comes out. The shaded field is your range, from Softest to
// Hardest; the dashes are Hard Press. Every held pad is a dot that climbs the curve, and Latch counts the notes it holds.
var DOES = [["Roll", "press for repeats"], ["Swell", "press to grow"], ["Shape", "fitted to your hand"], ["Spread", "press to move"], ["Latch", "press hard to hold"]];
function draw(w, h) {
  var list = V.hand || [], soft = list.length ? list[0] : P.soft, firm = list.length ? list[1] : P.firm, x0 = 12, wide = w - 24, top = 52, low = h - 22, pts = [], i, r, x, y, rings = 0;
  function at(raw) { return x0 + wide * raw / 127; }
  function up(v) { return low - (low - top) * v; }
  function shape(raw) { return raw <= soft ? 0 : Math.pow(Math.min(1, (raw - soft) / Math.max(1, firm - soft)), Math.pow(2, -P.curve / 50)); }
  label(DOES[P.mode][0], 12, 24, 18);
  label(list[2] ? (list[3] < 1 ? "press gently" : list[3] < 2 ? "now press hard" : "got it, turn Learn off") : DOES[P.mode][1], 12, 39, 11);
  for (i = 0; i <= 40; i++) { r = soft + (firm - soft) * i / 40; if (firm > soft) pts.push([at(r), up(shape(r))]); }
  area([[at(soft), low]].concat(pts, [[at(127), top], [at(127), low]]), 0.16);
  path([[x0, low], [at(soft), low]].concat(pts, [[at(127), top]]), 2, 1);
  if (P.mode === 0 && P.double || P.mode === 4) {
    y = up(P.hard / 100); for (x = x0; x < w - 12; x += 7) bar(x, y - 0.5, 4, 1, 0.75);
    label(P.mode ? "hold" : "x 2", x0, y - 4, 11);
  }
  label("rest", at(soft) / 2 + x0 / 2, low + 14, 10, soft > 22 ? 0.5 : 0.3); label("full", Math.min(at(firm), w - 14), low + 14, 10, firm > 118 ? 1 : 0.5);
  for (i = 4; i + 2 < list.length; i += 3) {
    if (list[i + 2] === 2) { rings++; continue; }
    x = at(list[i]); y = up(list[i + 1]);
    bar(x - 0.5, y, 1, low - y, 0.6); dot(x, y, list[i + 2] ? 7 : 5, 1);
  }
  if (rings) { label(rings + " held", w - 28, 24, 11, 1); ring(w - 18, 20, 5, 2.5, 1); }
}
