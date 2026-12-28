// Openata Bells & Mallets Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "shape": 25, "decay": 4, "material": 70, "hard": 62, "place": 21, "rub": 0, "slack": 0, "release": 1.5, "grit": 15, "touch": 70, "tune": 0, "pulse": 0, "speed": 5, "width": 55, "level": 0, "press_to": 2, "press_amt": 60, "press_curve": 0, "slide_to": 3, "slide_amt": 50, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 6, "wheel_amt": 100, "chord": 0, "spread": 0, "strum": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Bells & Mallets Lite", CANVAS = false;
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
// The sound as a sonogram drawn with the formulas of the voice: each partial is a wedge at its pitch that thins out as it dies. It shows the latest
// key, and what its finger does: Shape moves the partials, Ring stretches or chokes them, Rub keeps them from dying.
var OBJECTS = ["String", "Marimba", "Bar", "Bell", "Drumhead"], NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var BELL = [1, 1.183, 1.506, 2, 2.514, 2.662, 3.011, 4.166, 5.433, 6.796, 8.215], SKIN = [2.4048, 3.8317, 5.1356, 5.5201, 6.3802, 7.0156, 7.5883, 8.4172, 8.6537, 8.7715, 9.761, 9.9361, 10.1735, 11.0647, 11.0864, 11.6198];
function octaves(s, k) {
  var r = k === 1 ? 4.73004 : (k + 0.5) * Math.PI, v = s === 0 ? k * Math.sqrt((1 + 0.0002 * k * k) / 1.0002) : s === 1 ? (k === 1 ? 1 : k === 2 ? 4 : 10 * Math.pow(r / 10.9956, 2)) : s === 2 ? Math.pow(r / 4.73004, 2) : s === 3 ? (k < 12 ? BELL[k - 1] : 8.215 * Math.pow(1.19, k - 11)) : SKIN[k - 1] / SKIN[0];
  return Math.log(v) / Math.LN2;
}
function draw(w, h) {
  // Key, Rub, Shape and Ring as logic.js reports them.
  var n = V.finger || [60, 0, 0, 0], rub = Math.max(0, Math.min(100, P.rub + 100 * n[1])), hz = 440 * Math.pow(2, (n[0] - 69 + P.tune) / 12);
  var decay = P.decay / Math.sqrt(hz / 261.6256) * Math.pow(2, (n[3] > 0 ? 3 : 7) * n[3]);
  var pos = Math.max(0, Math.min(4, P.shape / 25 + 4 * n[2])), s = Math.min(Math.floor(pos), 3), f = pos - s, near = Math.round(pos), i, j, left = 32, wide = w - left - 12, low = h - 24, tall = low - 40;
  label(Math.abs(pos - near) < 0.12 ? OBJECTS[near] : OBJECTS[s] + " > " + OBJECTS[s + 1], 12, 24, 18);
  var span = Math.max(P.decay / Math.sqrt(hz / 261.6256) * 0.75, 0.1), contact = Math.min(8 * Math.pow(0.00625, P.hard / 100 * (1 - 0.65 * P.touch / 100 * 0.21)), 700 / hz), amps = [], tops = [], most = 0;
  for (i = 0; i < 16; i++) {
    tops[i] = octaves(s, i + 1) * (1 - f) + octaves(s + 1, i + 1) * f;
    var f16 = hz * Math.pow(2, tops[i]), u = f16 * contact / 1000;
    amps[i] = Math.abs(Math.sin(Math.PI * (i + 1) * P.place / 100)) * Math.pow(2, -0.3 * tops[i]) / (1 + 1.5 * u * u) * Math.max(0, Math.min(1, (19000 - f16) / 4000)); most = Math.max(most, amps[i]);
  }
  var marks = [1, 2, 4, 8, 16, 32, 64];
  for (i = 0; i < 6; i++) { var y = low - i / 5.6 * tall; bar(left, y - 0.35, wide, 0.7, 0.22); if (i % 2 === 0) label("x" + marks[i], 12, y + 3.5, 10, 0, 0.85); }
  for (i = 15; i >= 0; i--) {
    var up = [], down = [], steep = 2 - P.material / 50, rate = 6.9078 / decay * Math.pow(2, steep * tops[i]), dB = 20 * Math.log(Math.max(amps[i] / most, 0.0001)) / Math.LN10, mid = low - Math.min(tops[i] / 5.6, 1.04) * tall;
    if (tops[i] > 5.8) continue;
    for (j = 0; j <= 40; j++) {
      var t = span * j / 40, level = Math.max(0, 1 + (dB - 8.6859 * rate * t) / 60), fat = 6.5 * level * level + (rub > 0 ? rub / 100 * 2.2 * Math.max(0, 1 + dB / 40) : 0), bent = P.slack / 12 * 0.18 * tall * Math.exp(-14 * t);
      if (fat < 0.12) break;
      up.push([left + wide * j / 40, mid - bent - fat]); down.unshift([left + wide * j / 40, mid - bent + fat]);
    }
    if (up.length === 1) { bar(left, up[0][1], 1.5, down[0][1] - up[0][1], 0.8); continue; }
    if (up.length > 1) area(up.concat(down), i ? 0.62 : 0.95);
  }
  label("0", left, h - 8, 10, 0, 0.85);
  label((span < 1 ? (span * 1000).toFixed(0) + " ms" : span.toFixed(1) + " s"), w - 12, h - 8, 10, 1, 0.85);
  label("partials of " + NOTES[n[0] % 12] + (Math.floor(n[0] / 12) - 2), left + wide / 2, h - 8, 10, 0.5, 0.85);
}
