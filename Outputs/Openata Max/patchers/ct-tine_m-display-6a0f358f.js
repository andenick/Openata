// Openata Electric Piano Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "type": 0, "distance": 1.4, "offset": 0.5, "hardness": 45, "bell": 80, "decay": 18000, "fall": 190, "action": 25, "touch": 85, "wear": 35, "tune": 0, "drive": 6, "tone": 0, "speaker": 40, "chorus": 0, "room": 12, "tremolo": 25, "speed": 4.6, "stereo": 100, "press_to": 0, "press_amt": 60, "slide_to": 0, "slide_amt": 40, "level": 0, "chord": 0, "spread": 0, "strum": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Electric Piano Lite", CANVAS = false;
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
