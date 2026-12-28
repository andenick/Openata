// The tine or reed of the latest note before its pickup, seen from the side, swinging slowed down to about one a second. Thin lines are how far
// a hard blow carries it. Below, what the pickup makes of one swing: thin for a soft blow, thick for a hard one, with the formulas of the voice.
var NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], MM = 11;
/** Gap and height of the pickup in mm, as this note has them now. */
function pickup(push, reach) {
  return { near: P.distance * Math.exp(-1.9 * (P.press_to === 0 ? push * P.press_amt / 100 : 0)), off: P.offset + (P.slide_to === 0 ? 2 * reach * P.slide_amt / 100 : 0) };
}
/** One swing of so many mm through the pickup, 0 to 1 of a turn. */
function heard(turn, mm, at) {
  var t = 2 * Math.PI * turn, iw = 1 / (P.type ? 0.4 * (at.near + 0.35) : at.near + 0.35), u = (mm * Math.sin(t) - at.off) * iw, q = 1 + u * u;
  return (P.type ? 0.63 * iw + 1.2 : 1.05 * iw + 1.95) * u * mm * Math.cos(t) / Math.pow(q, P.type ? 1.5 : 2.5);
}
function draw(w, h) {
  var n = V.note || [0, 0, 0, 0], at = pickup(n[2], n[3]), soft = 1 - P.touch / 100, far = 1.9, left = 26, tip = 140, mid = 62, i, line, reed = P.type === 1;
  var now = Math.max(-1, Math.min(1, (M.swing || 0) * 0.28)) * far, moving = Math.abs(M.size || 0) > 0.004;
  // The clamped bar bends most near its foot: y = s^2 (3 - s) / 2.
  function rod(mm) { var out = [], j, x; for (j = 0; j <= 20; j++) { x = j / 20; out.push([left + (tip - left) * x, mid - mm * MM * x * x * (3 - x) / 2]); } return out; }
  label(reed ? "Reed" : "Tine", 12, 24, 18);
  if (n[0] > 0) label(NAMES[n[0] % 12] + (Math.floor(n[0] / 12) - 2), w - 12, 24, 18, 1);
  bar(left - 14, mid - 11, 14, 22, 0.95);
  path(rod(far), 0.7, 0.3); path(rod(-far), 0.7, 0.3);
  path([[left, mid], [tip + 58, mid]], 0.5, 0.25);
  line = rod(now); path(line, reed ? 5 : 3, 1);
  if (!reed) bar(line[17][0] - 4, line[17][1] - 4.5, 8, 9, 1);
  // The pickup, drawn where it stands: a magnet with a wedge before the tine, a charged plate before the reed.
  var x = tip + 7 + at.near * 8, y = mid - Math.max(-3.4, Math.min(3.4, at.off)) * MM;
  if (reed) {
    bar(x, y - 11, 7, 22, 0.8); bar(x + 13, y - 0.75, 8, 1.5, 0.8); bar(x + 16.25, y - 4, 1.5, 8, 0.8);
  } else {
    area([[x, y - 1.5], [x + 9, y - 8], [x + 24, y - 8], [x + 24, y + 8], [x + 9, y + 8], [x, y + 1.5]], 0.8);
    bar(x + 24, y - 12, 5, 24, 0.8);
  }
  // One swing at the pickup.
  var base = h - 27, wide = w - 24, tall = 21, blows = [0.3, 1], most = 0.001, waves = [], k, v;
  for (k = 0; k < 2; k++) { waves[k] = []; for (i = 0; i <= 120; i++) { v = heard(i / 120, far * (1 - (1 - soft) * (1 - Math.pow(blows[k], 1.4))), at); waves[k].push(v); most = Math.max(most, Math.abs(v)); } }
  bar(12, base - 0.3, wide, 0.6, 0.25);
  for (k = 0; k < 2; k++) path(waves[k].map(function (v, i) { return [12 + wide * i / 120, base - v / most * tall]; }), k ? 2 : 1, k ? 1 : 0.6);
  if (moving) dot(w - 14, 36, 3, Math.min(1, 0.3 + (M.size || 0) * 0.4));
}
