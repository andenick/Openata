// Openata Wind & Rain Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "wind": 55, "rain": 70, "focus": 72, "density": 9, "ring": 700, "gusts": 55, "scatter": 3, "tone": 7000, "rise": 0, "splash": 25, "pace": 2.5, "attack": 0.5, "release": 2.5, "touch": 60, "width": 85, "level": 0, "seed": 1, "press_to": 2, "press_amt": 60, "press_curve": 0, "slide_to": 3, "slide_amt": 80, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 4, "wheel_amt": -100, "chord": 0, "spread": 0, "strum": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Wind & Rain Lite", CANVAS = false;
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
// The first seconds of the latest key: every dot is a drop the voice really plays, at its time and pitch, as large as it is loud, with its tail.
// The band behind is the wind, as wide as it is unfocused and as strong as it blows. The finger on that key changes it: Wind, Rain and Focus.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
function next(s) { return (s * 16807) % 2147483647; }
function draw(w, h) {
  // Key, Wind, Rain and Focus as logic.js reports them.
  var n = V.finger || [60, 0, 0, 0], windy = Math.max(0, Math.min(130, P.wind + 60 * n[1])), rainy = Math.max(0, Math.min(100, P.rain + 30 * n[2])), falls = P.density * Math.pow(2, 4 * n[2]);
  var left = 30, wide = w - left - 10, low = h - 24, tall = low - 36, clear = Math.max(0, Math.min(1, P.focus / 100 + n[3])), i, j, span = falls > 90 ? 1 : 4;
  var reach = rainy > 0 ? Math.max(2.3, P.scatter + P.rise / 12 + 0.2) : 2.3;
  function y(oct) { return low - 6 - oct / reach * (tall - 6); }
  var number = (1 + P.seed * 7919 + n[0] * 104729) * 16807 % 2147483647;
  // The path of the gusts, as in the voice.
  function walk(start, rate) { var a = start / 1073741823.5 - 1, s = next(start), b = s / 1073741823.5 - 1, turn = 0; return function (t) { var k = Math.floor(t * rate); while (turn < k) { a = b; s = next(s); b = s / 1073741823.5 - 1; turn++; } var p = t * rate - k; return a + (b - a) * p * p * (3 - 2 * p); }; }
  if (windy > 0) {
    for (i = 0; i < 3; i++) {
      var speed = walk(number, 1 / P.pace), flutter = walk(number + 1, 2.7 / P.pace), up = [], down = [], loud = [1, 0.45, 0.3][i] * windy / 100;
      for (j = 0; j <= 80; j++) {
        var t = span * j / 80, blow = P.gusts / 100 * (0.75 * speed(t) + 0.25 * flutter(t)) + 0.5 * n[1], swell = 1 - Math.exp(-2.3026 * t / P.attack);
        var mid = Math.max(0, Math.min(reach, Math.log(i + 1) / Math.LN2 + 2 * blow * (1 - clear))), half = (2.5 + 34 * Math.pow(1 - clear, 1.5)) * loud * swell * Math.pow(2, blow);
        up.push([left + wide * j / 80, Math.max(36, y(mid) - half)]); down.unshift([left + wide * j / 80, Math.min(low, y(mid) + half)]);
      }
      area(up.concat(down), 0.3 + 0.25 * loud);
    }
  }
  if (rainy > 0) {
    var s = number, wait = 0, t0 = 0, drops = 0, even = Math.pow(rainy / 100, 0.5);
    while (t0 < span && drops < 900) {
      s = next(s); var gap = -Math.log(s / 2147483647) / falls;
      s = next(s); var u = drops ? s / 2147483647 * P.scatter : 0, step = Math.floor(u * 2 + 0.5) / 2, tuned = Math.min(Math.floor(step) + (step > Math.floor(step) ? 0.58496 : 0), P.scatter), oct = u + (tuned - u) * clear;
      s = next(s); s = next(s); var force = drops ? 0.12 + 0.88 * Math.pow(s / 2147483647, 2.5) : 1, x = left + wide * t0 / span;
      var tail = Math.min(P.ring / 1000 * 0.5 / span * wide, left + wide - x);
      if (tail > 2 && falls * P.ring < 60000) area([[x, y(oct) - 2.2 * force * even], [x + tail, y(oct + P.rise / 12)], [x, y(oct) + 2.2 * force * even]], 0.4);
      dot(x, Math.max(38, y(oct)), (1 + 3.4 * force) * even, falls > 120 ? 0.6 : 0.95);
      t0 += gap; drops++;
    }
  }
  for (i = 0; i < reach - 0.1; i += reach > 3.4 ? 2 : 1) label(NOTES[n[0] % 12] + (Math.floor(n[0] / 12) - 2 + i), 8, y(i) + 3.5, 10, 0, 0.85);
  label(windy > 0 && rainy > 0 ? "Wind and rain" : rainy > 0 ? "Rain" : windy > 0 ? "Wind" : "Calm", 10, 24, 18);
  label("0", left, h - 8, 10, 0, 0.85); label(span + " s", w - 10, h - 8, 10, 1, 0.85);
}
