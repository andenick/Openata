// Openata Chord Progression, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"chords": 4, "cadence": 0, "tension": 40, "seed": 1, "size": 0, "voicing": 0, "centre": 62, "bass": 1, "pace": 0, "rhythm": 0, "gate": 95, "level": 92, "key": 0, "mode": 0, "borrow": 0, "leading": 1, "meter": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Chord Progression", CANVAS = true;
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
// The phrase as a path between three levels: tonic at the bottom, predominant, dominant on top. The words are the chords:
// roman numerals, or plain chord names while the Sound page is open. Before the first notes it shows the default phrase.
// If one name would not fit, all of them lose their 7 or 9.
var FIRST = [0, "I", "C", 0, "vi", "Am", 1, "ii", "Dm", 2, "V", "G"];
function draw(w, h) {
  var list = V.path || FIRST, n = Math.floor(list.length / 3), left = 13, step = (w - left - 3) / Math.max(1, n), points = [], tight = false, i;
  var level = function (f) { return h - 9 - f * (h - 18) / 2; }, mid = function (i) { return left + (i + 0.5) * step; }, text = function (i) { return list[3 * i + (page_ === 1 ? 2 : 1)]; };
  for (i = 0; i < 3; i++) { label(["T", "P", "D"][i], 5, level(i) + 3.5, 10, 0, 0.55); bar(left, level(i) - 0.5, w - left - 5, 1, 0.16); }
  for (i = 0; i < n; i++) { points.push([mid(i), level(list[3 * i])]); tight = tight || wide(text(i)) > step + 6; }
  path(points, 1.5, 0.45);
  for (i = 0; i < n; i++) {
    var word = tight ? text(i).replace(/M?[79](?=$|\/)/, "") : text(i), y = level(list[3 * i]), half, x;
    half = wide(word) / 2 + 2.5; x = Math.min(mid(i), w - half - 1);
    colour(T.field); mgraphics.rectangle_rounded(x - half, y - 7.5, 2 * half, 15, 6, 6); mgraphics.fill();
    label(word, x, y + 4, n > 6 ? 10 : 12, 0.5, 1);
  }
}
function wide(text) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size((V.path || FIRST).length > 18 ? 10 : 12); return mgraphics.text_measure(text)[0]; }
