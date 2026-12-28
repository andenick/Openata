// Openata Delay Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"time": 380, "sync": 7, "feedback": 45, "bounce": 30, "low_cut": 120, "high_cut": 5500, "drive": 25, "wobble": 20, "duck": 9, "recover": 300, "dry_wet": 35, "level": 0, "follow_live": 1, "manual_bpm": 120};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.3176, 0.6706, 1.0], "hi": [0.5373, 0.7765, 1.0], "lo": [0.2863, 0.6039, 0.8941], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Delay Lite", CANVAS = false;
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
// Echoes over time as standing bars: height is loudness, the side shows left or right. Ducking presses the field's top edge down.
var NAMES = ["", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1"];
var BEATS = [0, 0.125, 1 / 6, 0.25, 0.375, 1 / 3, 0.5, 0.75, 2 / 3, 1, 1.5, 2, 4];
function draw(w, h) {
  var ms = P.sync ? BEATS[P.sync] * 500 : P.time, mid = h * 0.56, half = h * 0.27, k, x, a, up, down;
  // About two seconds fit the width, on a scale that keeps short times readable.
  var step = Math.max(5, 10 + 58 * Math.sqrt(ms / 2000)), fb = P.feedback / 100, side = P.bounce / 100;
  label("Ebb", 12, 24, 18);
  label(P.sync ? NAMES[P.sync] : Math.round(P.time) + " ms", w - 12, 24, 18, 1);
  bar(12, mid - 0.5, w - 24, 1, 0.35);
  bar(14, mid - half, 4, 2 * half, 1);
  for (k = 1, a = 1; k < 60; k++, a *= fb) {
    x = 16 + k * step;
    if (x > w - 14 || a < 0.02) break;
    var tall = half * Math.min(1, Math.sqrt(a)), sway = P.wobble / 100 * 3 * Math.sin(k * 1.9);
    up = k % 2 ? 1 : 1 - side; down = k % 2 ? 1 - side : 1;
    var strength = 0.35 + 0.65 * Math.min(1, (P.high_cut / 20000) * 2.2) / (1 + k * 0.12), thick = 3 + P.drive / 100 * 3;
    bar(x - thick / 2 + sway, mid - tall * up, thick, tall * up, strength);
    bar(x - thick / 2 + sway, mid, thick, tall * down, strength);
  }
  var press = Math.min(1, (M.duck || 0) / 36), level = Math.min(1, M.echo || 0);
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(level), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 30, (w - 24) * press, 4, 0.6);
  label("echo level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + (M.duck).toFixed(0) + " dB" : "duck " + P.duck.toFixed(0) + " dB", w - 12, h - 5, 10, 1, 0.8);
}
