// Openata Reverb Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"decay": 2.8, "size": 55, "pre_delay": 18, "damping": 45, "low_cut": 180, "motion": 40, "duck": 10, "recover": 500, "freeze": 0, "width": 100, "dry_wet": 32, "level": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.3176, 0.6706, 1.0], "hi": [0.5373, 0.7765, 1.0], "lo": [0.2863, 0.6039, 0.8941], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Reverb Lite", CANVAS = false;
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
// The tail as a falling landscape: time runs right, lows in front, highs behind. Each ridge ends when its pitch is gone.
// Pre-delay is the empty strip on the left. Freeze keeps every ridge level to the edge. Ducking presses the ridges down.
function draw(w, h) {
  var left = 14, right = w - 12, floor = h - 34, rows = 6, wide = right - left, k, i;
  // Decay stretches the picture; the scale is a square root, so short tails stay readable.
  var reach = wide * (0.16 + 0.9 * Math.sqrt(P.decay / 20)), start = left + 5 + Math.sqrt(P.pre_delay / 250) * 26, hold = P.freeze > 0;
  var press = Math.min(1, (M.duck || 0) / 36), ratio = Math.pow(1 / 16, P.damping / 100), step = 5 + P.size * 0.09;
  label("Clearing", 12, 24, 18);
  label(hold ? "held" : P.decay.toFixed(P.decay < 10 ? 1 : 0) + " s", w - 12, 24, 18, 1);
  path([[left, floor], [start, floor]], 1, 0.6); bar(left - 1, floor - 30, 2.5, 30, 1);
  for (k = rows - 1; k >= 0; k--) {
    var base = floor - k * 10.5, hz = 90 * Math.pow(2.6, k), r = hz * hz / (4000 * 4000), up = r / (1 + r);
    var life = 1 / (1 + (1 / ratio - 1) * up), low = P.low_cut / hz, tall = (30 - 2 * k) * (1 - press * 0.8) / Math.sqrt(1 + low * low), from = start + k * 5, pts = [[from, base]], x, y;
    for (x = from; x <= right; x += 1.5) {
      var t = (x - from) / reach, a = hold ? 1 : Math.max(0, 1 - t / life);
      // Reflections: spaced by Size, merging into a smooth fall.
      var u = (x - from) / step, bump = 1 - 0.45 * Math.exp(-(x - from) / 34) * (0.5 - 0.5 * Math.cos(6.2832 * u)) + P.motion / 100 * 0.1 * Math.sin(x * 0.11 + k * 1.3);
      y = tall * a * bump;
      pts.push([x, base - y]);
      if (a <= 0) break;
    }
    pts.push([Math.min(x, right), base]);
    colour(T.field); fillShape(pts);
    area(pts, 0.12); path(pts.slice(1, -1), k ? 1.3 : 1.8, 1 - 0.1 * k);
  }
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.level || 0)), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 29, (w - 24) * press, 4, 0.6);
  label("reverb level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + M.duck.toFixed(0) + " dB" : "duck " + P.duck.toFixed(0) + " dB", w - 12, h - 5, 10, 1, 0.8);
}
function fillShape(p) {
  for (var i = 0; i < p.length; i++) i ? mgraphics.line_to(p[i][0], p[i][1]) : mgraphics.move_to(p[i][0], p[i][1]);
  mgraphics.close_path(); mgraphics.fill();
}
