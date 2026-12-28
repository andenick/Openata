// The six voices as a ring, each marked with its pitch over the key you play. Waves on the links show how much each bends the next; the spokes are the
// way back from the chamber, whose walls lie around the ring. Waves and spokes show the finger that asks most of Cross and of Feedback. On the outer wall
// every sounding note has a pin, low keys at the bottom left, higher ones clockwise. Its finger moves it along the wall (bend), makes it longer or shorter
// (Tone), thicker (Cross), its head larger or smaller (Level) or double (Detune), gives it a trail (Drift) and a line inwards (Feedback).
var R = [["1", "1", "1", "1", "1", "1"], ["1", "2", "1", "4", "1/2", "2"], ["1/2", "1", "3/2", "4", "2", "3"], ["1/2", "1", "3/2", "6/5", "2", "3"], ["1/2", "1", "3/2", "5/4", "2", "3"], ["1/2", "1", "3/2", "9/8", "2", "3"], ["1/2", "1", "3/2", "7/4", "5/2", "3"], ["1", "2", "3", "5", "7", "9"]];
var NAMES = ["Unison", "Octaves", "Fifths", "Minor", "Major", "Suspended", "Seventh", "Harmonics"], LEAN = [0, 0.55, -0.7, 1, -0.45, -1], LOUD = [1, 1, 0.8, 0.7, 0.55, 0.45];
function part(x) { return Math.max(0, Math.min(1, x)); }
function draw(w, h) {
  var cx = w * 0.5, cy = h * 0.5 + 13, i, j, v, g, list = [], cross = 0, feed = 0, f = V.all || [0, -1, 0, 0];
  for (i = 0; i < 16; i++) { v = V["v" + i]; if (v && v[0]) { g = V["w" + i] || [0, 0, 0, 0]; list.push([v, g]); if (Math.abs(v[2]) > Math.abs(cross)) cross = v[2]; if (Math.abs(g[0]) > Math.abs(feed)) feed = g[0]; } }
  function asked(knob, x) { return part(knob / 100 + (x > 0 ? 1 - knob / 100 : knob / 100) * x); }
  var deep = Math.pow(asked(P.cross, cross), 1.5), back = asked(P.again, feed), at = [];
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
  for (i = 0; i < list.length; i++) {
    v = list[i][0]; g = list[i][1]; j = v[0] > 0 ? 1 : 0.5;
    var turn = function (st) { return Math.PI * (0.75 + (Math.max(12, Math.min(108, Math.abs(v[0]) - 1 + v[1] + st)) - 12) / 64); }, a = turn(0), far = 64 + 7 * Math.pow(2, v[3]), size = 1.4 + 1.5 * Math.min(2, Math.max(0, P.rest / 100 + g[1]));
    if (Math.abs(g[2]) > 0.02) { arc = []; for (var k = -8; k <= 8; k++) arc.push([cx + 66 * Math.cos(turn(6 * g[2] * k / 8)), cy + 66 * Math.sin(turn(6 * g[2] * k / 8))]); path(arc, 3, 0.4 * j); }
    if (Math.abs(g[0]) > 0.02) path([[cx + 45 * Math.cos(a), cy + 45 * Math.sin(a)], [cx + 61 * Math.cos(a), cy + 61 * Math.sin(a)]], 0.5 + 3 * Math.abs(g[0]), 0.4 * j);
    path([[cx + 61 * Math.cos(a), cy + 61 * Math.sin(a)], [cx + far * Math.cos(a), cy + far * Math.sin(a)]], Math.max(0.6, 1.3 + 3 * v[2]), j);
    dot(cx + far * Math.cos(turn(-3 * g[3])), cy + far * Math.sin(turn(-3 * g[3])), size, j);
    if (Math.abs(g[3]) > 0.02) dot(cx + far * Math.cos(turn(3 * g[3])), cy + far * Math.sin(turn(3 * g[3])), size, j);
  }
  label(NAMES[P.stack], 12, 24, 18);
  if (f[0] > 1 || P.hold) label((f[0] > 1 ? f[0] + " notes" : "") + (f[0] > 1 && P.hold ? ", " : "") + (P.hold ? "held" : ""), w - 12, 24, 10, 1, 0.85);
}
