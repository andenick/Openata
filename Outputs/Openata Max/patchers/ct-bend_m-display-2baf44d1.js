// Openata Phase Synth Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "shape_a": 0, "shape_b": 3, "warp": 22, "sweep": 58, "decay": 800, "balance": 45, "detune": 9, "ring": 0, "peak": 14, "interval": 0, "attack": 3, "sustain": 55, "fall": 450, "touch": 60, "rest": 100, "width": 45, "level": 0, "press_to": 2, "press_amt": 60, "press_curve": 0, "slide_to": 3, "slide_amt": 100, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 7, "wheel_amt": 50, "chord": 0, "spread": 0, "strum": 0, "mode": 0, "priority": 0, "glide": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Phase Synth Lite", CANVAS = false;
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
// Left: how the phase of line A runs, bent, against the straight line of a sine. Right: the two lines mixed, at the start of a note
// (bold) and where it settles. Both follow the finger on the latest note.
var NAMES = ["Saw", "Square", "Pulse", "Reso Saw", "Reso Tri", "Reso Wide"];
var peak = 14;
function reach(m) { return 1 + m * (peak - 1); }
function part(x) { return Math.max(0, Math.min(1, x)); }
function phase(p, s, m) {
  var k = Math.max(0.5 * (1 - m), 0.02), h = 2 * p;
  if (s === 0) return p < k ? 0.5 * p / k : 0.5 + 0.5 * (p - k) / (1 - k);
  if (s === 1) return 0.5 * (Math.floor(h) + Math.min(0.5 * (h - Math.floor(h)) / k, 1));
  if (s === 2) return Math.min(0.5 * p / Math.max(k, 0.04), 1);
  return p * reach(m);
}
function wave(p, s, m) {
  p -= Math.floor(p);
  var c = Math.cos(2 * Math.PI * phase(p, s, m)), k = Math.max(0.5 * (1 - m), 0.02);
  if (s < 3) return s === 1 ? -0.8 * c : s === 2 ? 1 - 2 * Math.max(k, 0.04) - c : -c;
  return 1.25 * ((s === 3 ? 1 - p : s === 4 ? 1 - Math.abs(2 * p - 1) : Math.min(2 - 2 * p, 1)) * (1 - c) - (s === 5 ? 0.75 : 0.5));
}
function draw(w, h) {
  var top = 48, low = h - 24, size = low - top, left = 12, x0 = left + size + 14, wide = w - 12 - x0, mid = (top + low) / 2, i, p;
  var f = V.finger || [0, 0, 0, 0], bend = P.warp / 100 + f[0], rest = part(bend), start = part(bend + P.sweep / 100), turn = part(P.balance / 100 + f[3]) * Math.PI / 2, wet = part(P.ring / 100 + f[2]) * Math.PI / 2;
  var a = Math.cos(turn), b = Math.sin(turn);
  peak = Math.max(1, Math.min(64, P.peak * Math.pow(2, 2 * f[1])));
  // The lines drift against each other; the picture shows them in step, with the interval but without the detune.
  var ratio = Math.pow(2, P.interval / 12);
  function mix(p, m) { var u = wave(p, P.shape_a, m), v = wave(p * ratio, P.shape_b, m); return Math.max(-1, Math.min(1, ((a * u + b * v) * Math.cos(wet) + u * v * Math.sin(wet)) / 1.9)); }
  bar(left, top, size, size, 0.1);
  path([[left, low], [left + size, top]], 1, 0.4);
  var curve = [], q, last = 0;
  for (i = 0; i <= 200; i++) {
    p = i / 200; q = phase(p, P.shape_a, start); q -= P.shape_a < 3 ? 0 : Math.floor(q);
    if (P.shape_a > 2 && q < last - 0.3) { path(curve, 2.4, 1); curve = []; }
    curve.push([left + p * size, low - q * size]); last = q;
  }
  path(curve, 2.4, 1);
  var faint = [], bold = [];
  for (i = 0; i <= 320; i++) { p = i / 160; faint.push([x0 + wide * i / 320, mid - size / 2 * mix(p, rest)]); bold.push([x0 + wide * i / 320, mid - size / 2 * mix(p, start)]); }
  bar(x0, mid - 0.4, wide, 0.8, 0.35);
  path(faint, 1.4, 0.5);
  path(bold, 2.4, 1);
  label("Phase", 12, 24, 18);
  label(NAMES[P.shape_a] + (wet > Math.PI / 4 ? " x " : " + ") + NAMES[P.shape_b], w - 12, 24, 10, 1, 0.85);
  label("phase of A", left, h - 8, 10, 0, 0.85);
  label("start bold, settled thin", w - 12, h - 8, 10, 1, 0.85);
}
