// The six voices as a ring, each marked with its pitch over the key you play. Waves on the links show how much each bends the next;
// the spokes are the way back from the chamber, whose walls lie around the ring.
var R = [["1", "1", "1", "1", "1", "1"], ["1", "2", "1", "4", "1/2", "2"], ["1/2", "1", "3/2", "4", "2", "3"], ["1/2", "1", "3/2", "6/5", "2", "3"], ["1/2", "1", "3/2", "5/4", "2", "3"], ["1/2", "1", "3/2", "9/8", "2", "3"], ["1/2", "1", "3/2", "7/4", "5/2", "3"], ["1", "2", "3", "5", "7", "9"]];
var NAMES = ["Unison", "Octaves", "Fifths", "Minor", "Major", "Suspended", "Seventh", "Harmonics"], LEAN = [0, 0.55, -0.7, 1, -0.45, -1], LOUD = [1, 1, 0.8, 0.7, 0.55, 0.45];
function draw(w, h) {
  var cx = w * 0.5, cy = h * 0.5 + 13, i, j, at = [], deep = Math.pow(P.cross / 100, 1.5), back = P.again / 100;
  var walls = P.space > 0 ? Math.round(1 + P.space / 20) : 0;
  for (i = 0; i < walls; i++) ring(cx, cy, 61 - i * 3.4, 0.7 + 1.1 * P.space / 100, 0.6 - 0.09 * i);
  for (i = 0; i < 6; i++) {
    var s = R[P.stack][i].split("/"), o = Math.log(s[0] / (s[1] || 1)) / Math.LN2, a = Math.PI / 3 * i - Math.PI / 2 + LEAN[i] * P.detune / 100, r = 27 + 3.6 * o;
    at.push([a, r, cx + r * Math.cos(a), cy + r * Math.sin(a)]);
  }
  for (i = 0; i < 6; i++) {
    var p = at[i], q = at[(i + 1) % 6], dx = q[2] - p[2], dy = q[3] - p[3], len = Math.sqrt(dx * dx + dy * dy) || 1, line = [];
    if (back > 0) path([[cx, cy], [p[2], p[3]]], 0.4 + 3 * back, 0.45);
    if (deep > 0) {
      for (j = 0; j <= 48; j++) { var t = j / 48, wave = 5.5 * deep * Math.sin(2 * Math.PI * t * (2 + Math.round(3 * deep))) * Math.sin(Math.PI * t); line.push([p[2] + dx * t - dy / len * wave, p[3] + dy * t + dx / len * wave]); }
      path(line, 0.8 + 1.2 * deep, 0.9);
    }
  }
  if (back > 0) dot(cx, cy, 1.5 + 3 * back, 1);
  for (i = 0; i < 6; i++) {
    // Drift leaves a trail as wide as the voice may wander.
    var arc = [], reach = 0.3 + P.drift / 100 * 0.55, size = 6.8 + 2.6 * LOUD[i];
    for (j = -12; j <= 12; j++) arc.push([cx + at[i][1] * Math.cos(at[i][0] + reach * j / 12), cy + at[i][1] * Math.sin(at[i][0] + reach * j / 12)]);
    if (P.drift > 0) path(arc, 5 * LOUD[i], 0.28);
    dot(at[i][2], at[i][3], size, 1);
    colour(T.field); mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(10);
    mgraphics.move_to(at[i][2] - mgraphics.text_measure(R[P.stack][i])[0] / 2, at[i][3] + 3.6); mgraphics.show_text(R[P.stack][i]);
  }
  label(NAMES[P.stack], 12, 24, 18);
  if (P.hold) label("held", w - 12, 24, 10, 1);
}
