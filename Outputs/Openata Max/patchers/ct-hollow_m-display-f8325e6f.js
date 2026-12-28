// Openata Drone Synth Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "stack": 2, "cross": 50, "again": 30, "drift": 45, "tone": 1900, "space": 45, "detune": 5, "hold": 0, "attack": 0.25, "release": 3, "glide": 0.4, "pace": 7, "touch": 40, "rest": 100, "width": 80, "level": 0, "seed": 1, "press_to": 2, "press_amt": 50, "press_curve": 0, "slide_to": 3, "slide_amt": 60, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 4, "wheel_amt": 70, "mode": 0, "priority": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Drone Synth Lite", CANVAS = false;
// Hero display prelude. The device defines draw(w, h) and uses the helpers below. V holds lists sent with show(), M holds meters.
// The outlet carries colours, see theme.js.
inlets = 1; outlets = 1;
var V = {}, M = {}, page_ = 0;
mgraphics.init(); mgraphics.relative_coords = 0; mgraphics.autofill = 0;
function changed() { mgraphics.redraw(); }
function meter(name, v) { if (Math.abs((M[name] || 0) - v) > 0.002) { M[name] = v; mgraphics.redraw(); } }
function show(name) { V[name] = arrayfromargs(arguments).slice(1); mgraphics.redraw(); }
function page(i) { page_ = i; mgraphics.redraw(); }
function paint() {
  var s = mgraphics.size;
  colour(T.field); mgraphics.rectangle_rounded(0, 0, s[0], s[1], 8, 8); mgraphics.fill();
  draw(s[0], s[1]);
}
function colour(c, a) { mgraphics.set_source_rgba(c[0], c[1], c[2], a === undefined ? 1 : a); }
function ink(a) { colour(T.ink, a); }
function bar(x, y, w, h, a) { ink(a); mgraphics.rectangle(x, y, w, h); mgraphics.fill(); }
function dot(x, y, r, a) { ink(a); mgraphics.ellipse(x - r, y - r, 2 * r, 2 * r); mgraphics.fill(); }
function ring(x, y, r, width, a) { ink(a); mgraphics.set_line_width(width || 1.5); mgraphics.ellipse(x - r, y - r, 2 * r, 2 * r); mgraphics.stroke(); }
function path(points, width, a) {
  ink(a); mgraphics.set_line_width(width || 2);
  for (var i = 0; i < points.length; i++) i ? mgraphics.line_to(points[i][0], points[i][1]) : mgraphics.move_to(points[i][0], points[i][1]);
  mgraphics.stroke();
}
function area(points, a) {
  ink(a);
  for (var i = 0; i < points.length; i++) i ? mgraphics.line_to(points[i][0], points[i][1]) : mgraphics.move_to(points[i][0], points[i][1]);
  mgraphics.close_path(); mgraphics.fill();
}
// Text with its baseline at y. align 0 left, 0.5 centre, 1 right.
function label(text, x, y, size, align, a) {
  ink(a); mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(size || 10);
  mgraphics.move_to(x - (align ? align * mgraphics.text_measure(String(text))[0] : 0), y); mgraphics.show_text(String(text));
}
// Live's theme. The display asks for the colour that Live gives the background of devices, works out the other colours from it and sends
// them to every control (theme.py says which goes where). Text gets at least 7 to 1 on its card, small grey text at least 4.5 to 1.
// If Live gives no colour, nothing is sent and the device keeps the light colours that are saved in it.
var surface_ = "", sent_ = 0, watcher_ = new Task(follow_, this);
watcher_.interval = 1000; watcher_.repeat();
function notifydeleted() { watcher_.cancel(); }
function follow_() {
  var s = null, c, k, name;
  try { if (typeof max.getcolor === "function") s = max.getcolor("live_surface_bg"); } catch (e) { watcher_.cancel(); }
  if (!s || !(s.length >= 3) || s[3] === 0) return;                                  // some names answer 0 0 0 0, which means nothing
  for (k = 0; k < 3; k++) if (!(s[k] >= 0 && s[k] <= 1)) return;
  name = s[0] + " " + s[1] + " " + s[2];
  if (name !== surface_) sent_ = 0;
  if (sent_ === 3) return;                                                           // three times, because at the first the patch may not be whole yet
  surface_ = name; sent_++;
  c = palette_([s[0], s[1], s[2]]);
  for (k in c) outlet(0, k, c[k][0], c[k][1], c[k][2], 1);
}
function light_(c) { var s = 0, i, v; for (i = 0; i < 3; i++) { v = c[i]; s += [0.2126, 0.7152, 0.0722][i] * (v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4)); } return s; }
function apart_(a, b) { a = light_(a); b = light_(b); return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05); }            // WCAG contrast
function blend_(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
/** From a towards b, beginning at t and only as far as it takes to stand out from `against` by `least`. */
function until_(a, b, t, against, least) { var c = blend_(a, b, t); while (t < 1 && apart_(c, against) < least) { t = Math.min(1, t + 0.02); c = blend_(a, b, t); } return c; }
function palette_(s) {
  var dark = light_(s) < 0.2, text = dark ? T.paper : T.ink, card, ground;
  card = dark ? until_(s, [0, 0, 0], 0, text, 8) : blend_(s, [1, 1, 1], 0.6);
  if (dark && apart_(blend_(s, [1, 1, 1], 0.07), text) >= 8) card = blend_(s, [1, 1, 1], 0.07);
  ground = CANVAS ? card : s;                                                        // in a MIDI Tool the names stand on the ground itself
  return { ground: ground, card: card, line: blend_(card, text, 0.28), text: text, muted: until_(card, text, 0.66, card, 4.5),
    glow: dark ? until_(T.field, card, 0.35, text, 4.5) : T.field };                 // the family colour, under numbers and on what is switched on
}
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
