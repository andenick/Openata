// Openata Drive Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"drive": 14, "character": 1, "bias": 20, "focus": 0, "tone": 0, "punch": 35, "level": 0, "dry_wet": 100};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8627, 0.498, 0.5451], "hi": [0.9059, 0.6588, 0.6902], "lo": [0.7686, 0.451, 0.4902], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Drive Lite", CANVAS = false;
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
// Left: the curve, with the part the sound reaches drawn bold. Right: the harmonics it makes from one tone, 60 dB from top to bottom.
var NAMES = ["Soft", "Tape", "Tube", "Clip", "Fold"];
function bend(x) {
  if (P.character === 1) return x / Math.sqrt(1 + x * x);
  if (P.character === 3) return Math.max(-1, Math.min(1, x));
  if (P.character === 4) return Math.sin(x);
  var e = Math.exp(2 * Math.max(-20, Math.min(20, x)));
  return (e - 1) / (e + 1);
}
function draw(w, h) {
  var k = Math.max(0.001, Math.pow(10, P.drive / 20) - 1), b = (P.bias / 100 + (P.character === 2 ? 0.45 : 0)) * Math.min(1, k);
  // Without sound the display assumes a peak of -12 dB.
  var reach = Math.min(12, Math.max(0.15, M.push > 0.02 ? M.push : k * 0.25)), i, n, x, s = 79, x0 = 12, y0 = 42, span = Math.max(3, reach * 1.25);
  label("Ember M", 12, 24, 18); label(NAMES[P.character], w - 12, 24, 18, 1);
  bar(x0, y0 + s / 2, s, 1, 0.35); bar(x0 + s / 2, y0, 1, s, 0.35);
  function at(v) { return [x0 + s / 2 * (1 + v / span), y0 + s / 2 * (1 - 0.92 * bend(v + b))]; }
  var all = [], used = [];
  for (i = -48; i <= 48; i++) all.push(at(i / 48 * span));
  for (i = -32; i <= 32; i++) used.push(at(i / 32 * reach));
  path(all, 1.5, 0.5); path(used, 5, 1);
  // Harmonics of a sine that reaches that far.
  var h0 = x0 + s + 18, step = (w - 12 - h0) / 9, wave = [], first = 1;
  for (i = 0; i < 64; i++) wave.push(bend(reach * Math.sin(2 * Math.PI * i / 64) + b));
  for (n = 1; n <= 9; n++) {
    var re = 0, im = 0, a;
    for (i = 0; i < 64; i++) { re += wave[i] * Math.cos(2 * Math.PI * n * i / 64); im += wave[i] * Math.sin(2 * Math.PI * n * i / 64); }
    a = Math.sqrt(re * re + im * im); if (n === 1) first = Math.max(a, 1e-9);
    x = Math.max(0, Math.min(1, 1 + 20 * Math.log(Math.max(a / first, 1e-6)) / Math.LN10 / 60));
    bar(h0 + (n - 1) * step, y0 + s + 1, step - 3, 2, 0.35);
    if (x > 0) bar(h0 + (n - 1) * step, y0 + s - s * x, step - 3, s * x, n % 2 ? 1 : 0.62);
    if (n % 2) label(n, h0 + (n - 1) * step + (step - 3) / 2, y0 + s + 14, 10, 0.5, 0.85);
  }
  label("harmonics", w - 12, h - 6, 10, 1, 0.85);
  label("match " + ((M.match || 0) >= 0 ? "+" : "-") + Math.abs(M.match || 0).toFixed(1) + " dB", 12, h - 6, 10, 0, 0.85);
}
