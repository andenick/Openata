// Openata Frequency Shifter Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"shift": 7, "direction": 2, "beat": 0, "time": 280, "sync": 6, "feedback": 62, "low_cut": 90, "high_cut": 7000, "sway": 15, "duck": 6, "dry_wet": 38, "level": 0, "follow_live": 1, "manual_bpm": 120};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.7255, 0.5412, 0.7804], "hi": [0.8118, 0.6863, 0.851], "lo": [0.6471, 0.4902, 0.698], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Frequency Shifter Lite", CANVAS = false;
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
// Partials of a low note on a log ruler, low at the bottom. Every step to the right is one repeat: all partials move by the
// same number of hertz, so low ones run away from high ones. Lines thin out with Feedback and stop where the cuts take over.
var BEATS = [0, 0.125, 1 / 6, 0.25, 0.375, 1 / 3, 0.5, 0.75, 2 / 3, 1, 1.5, 2, 4], NAMES = ["", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1"];
var PARTIALS = [110, 220, 440, 880, 1650, 3080, 5500];
var TURNS = ["", "4 bars", "2 bars", "1/1", "1/2", "1/4", "1/8", "1/16"];
function draw(w, h) {
  var left = 14, right = w - 12, top = 36, bottom = h - 34, k, n, side;
  var hz = P.beat ? 2 / Math.pow(2, 5 - P.beat) : P.shift, fb = P.feedback / 100, ms = P.sync ? BEATS[P.sync] * 500 : P.time;
  function y(f) { return bottom - (bottom - top) * Math.log(f / 50) / Math.log(200); }
  label("Skew", 12, 24, 18);
  label(P.beat ? TURNS[P.beat] : (hz < 10 ? hz.toFixed(1) : hz.toFixed(0)) + " Hz", w - 12, 24, 18, 1);
  // Ruler: 100 Hz, 1 kHz, 10 kHz.
  for (k = 100; k <= 10000; k *= 10) bar(left, y(k), right - left, 1, 0.16);
  // Repeats: closer together when the time is short.
  var step = 7 + 26 * Math.sqrt(ms / 1500), ways = [[1], [-1], [1, -1], [1, -1]][P.direction];
  // Small shifts are drawn larger than life, or they would look like nothing.
  var seen = 60 * Math.pow(hz / 60, 0.55);
  for (side = 0; side < ways.length; side++) for (n = 1; n <= 7; n++) {
    var f0 = PARTIALS[n - 1], last = [left, y(f0)], a = 1;
    for (k = 1; k < 40; k++) {
      var f = Math.abs(f0 + ways[side] * seen * k), x = left + k * step, cut = 1 / Math.sqrt(1 + Math.pow(f / P.high_cut, 2) * k) / Math.sqrt(1 + Math.pow(P.low_cut / Math.max(f, 1), 2) * k), at = a * cut;
      if (x > right || at < 0.04 || f < 50 || f > 10000) break;
      path([last, [x, y(f)]], 0.6 + 2.2 * at / Math.sqrt(n), 0.25 + 0.7 * at); dot(x, y(f), 0.7 + 2.1 * at / Math.sqrt(n), 0.3 + 0.7 * at);
      last = [x, y(f)]; a *= fb;
    }
    if (!side) dot(left, y(f0), 2.6 / Math.sqrt(n) + 0.8, 1);
  }
  var press = Math.min(1, (M.duck || 0) / 36);
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.echo || 0)), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 29, (w - 24) * press, 4, 0.6);
  label("echo level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + M.duck.toFixed(0) + " dB" : P.sync ? NAMES[P.sync] : Math.round(P.time) + " ms", w - 12, h - 5, 10, 1, 0.8);
}
