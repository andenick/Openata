// Openata String Machine Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "stops": 45, "tone": 2200, "attack": 90, "fall": 1400, "depth": 60, "speed": 0.6, "phaser": 25, "age": 30, "touch": 40, "rest": 100, "width": 80, "level": 0, "press_to": 2, "press_amt": 75, "press_curve": 0, "slide_to": 3, "slide_amt": 60, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 7, "wheel_amt": 100, "chord": 0, "spread": 0, "strum": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata String Machine Lite", CANVAS = false;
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
// Above, the registers as the finger on the newest note sets them, and the three ensemble lines over the next four seconds: how far each is behind, slow
// swing and fast shimmer together. While it sounds they run along with the real ones, and Swirl stirs them. Below, one string for each sounding note,
// lowest first: as long as Level, as thick as Bright, leaning with the bend, trembling with Shake, broken up by Beat, and the dot where Violin has moved
// it, low down for the cellos. When nothing sounds, the strings say what a finger does.
function part(x) { return Math.max(0, Math.min(1, x)); }
var GOAL = ["Off", "Pitch", "Bright", "Violin", "Level", "Beat", "Shake", "Swirl"], TONES = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
function draw(w, h) {
  var left = 68, wide = w - 80, top = 38, low = 80, mid = (top + low) / 2, amp = (low - top) / 2, i, j, k, t, x, y, v, g, list = [];
  var f = V.all || [0, 0, -1, 0], runs = M.slow > -0.5, slow = runs ? M.slow : 0, fast = runs ? M.fast : 0, speed = P.speed * Math.pow(2, 1.6 * f[1]), deep = Math.max(0, Math.min(1.1, P.depth / 100 + 0.4 * f[1] * (f[1] > 0 ? 1 : 2.5)));
  for (i = 0; i < 24; i++) { v = V["v" + i]; if (v && v[0]) { g = V["w" + i] || [0, 0, 0, 0]; list.push([Math.abs(v[0]) - 1, v[0] > 0, v[1], v[2], v[3], g[0], g[1], g[2], i === f[2]]); } }
  list.sort(function (a, b) { return a[0] - b[0]; });
  function place(upper) { return Math.max(0, Math.min(2, P.stops / 50 + 2 * upper)); }
  function feet(r) { return [part(1.5 - r), (0.65 + 0.35 * (1 - Math.abs(r - 1))) * Math.min(1, 2.5 * r, (2 - r) / 0.6), part(r - 0.4)]; }

  for (v = 0, i = 0; i < list.length; i++) if (list[i][8]) v = list[i][4];
  var bars = feet(place(v)), names = ["16'", "8'", "4'"];
  for (i = 0; i < 3; i++) {
    bar(12 + i * 16, low - (low - top) * bars[i], 11, (low - top) * bars[i] + 1, 0.85);
    label(names[i], 17.5 + i * 16, low + 12, 10, 0.5, 0.85);
  }
  bar(left, low, wide, 0.8, 0.5);
  for (k = 0; k < 3; k++) {
    var line = [], turn = [0, 1, -1][k] / 3;
    for (i = 0; i <= 240; i++) {
      t = i / 60;
      x = 0.88 * Math.sin(2 * Math.PI * (slow + speed * t + turn)) + 0.12 * Math.sin(2 * Math.PI * (fast + 7.7 * Math.sqrt(speed) * t + turn));
      line.push([left + wide * i / 240, mid - amp * deep * x]);
    }
    path(line, [2.6, 1.9, 1.9][k], [1, 0.72, 0.5][k]);
  }
  for (i = 0; i <= 4; i += 2) label(i + (i ? " s" : ""), left + wide * i / 4, low + 12, 10, i / 4, 0.85);
  label("Strings", 12, 24, 18);
  label(f[0] > 1 ? f[0] + " notes" : "three delay lines", w - 12, 24, 10, 1, 0.85);

  // Notes.
  top = 98; low = h - 9; wide = w - 24;
  if (!list.length) {
    for (i = 0; i < 5; i++) {
      t = 12 + (wide + 4) * i / 5; v = ["press", "slide", "side", "strip", "wheel"][i];
      colour(T.ink, 0.12); mgraphics.rectangle_rounded(t, top, (wide + 4) / 5 - 4, low - top, 5, 5); mgraphics.fill();
      label(["Press", "Slide", "Side", "Strip", "Wheel"][i], t + 4, top + 14, 10, 0, 0.8); label(GOAL[P[v + "_to"]], t + 4, top + 27, 10);
      if (P[v + "_to"]) label(P[v + "_amt"].toFixed(0), t + 4, top + 40, 10, 0, 0.8);
    }
    return;
  }
  var n = list.length, room = Math.min(30, wide / n), tall = low - top - (n < 14 ? 11 : 0), string, long_, lean;
  for (i = 0; i < n; i++) {
    v = list[i]; x = 12 + room * (i + 0.5); long_ = Math.max(0.03, Math.min(1, (P.rest / 100 + v[5]) / 2)) * tall; lean = Math.max(-1, Math.min(1, v[2] / 2)) * Math.min(9, 0.4 * room); y = top + tall;
    bar(x - 0.3, top, 0.6, tall, 0.25);
    k = v[1] ? 1 : 0.5; g = Math.abs(v[6]);
    string = []; for (j = 0; j <= 40; j++) { t = j / 40; string.push([x + lean * t + 0.22 * room * v[7] * Math.sin(t * 6 * Math.PI), y - long_ * t]); }
    if (g < 0.02) path(string, 1 + 1.5 * Math.pow(3, v[3]), k); else for (j = 0; j < 40; j += 8) path(string.slice(j, j + 2 + Math.round(7 * (1 - g))), 1 + 1.5 * Math.pow(3, v[3]), k);
    t = place(v[4]) / 2; dot(x + lean * t, y - long_ * t, Math.min(3.6, 0.3 * room), k);
    if (n < 14) label(TONES[v[0] % 12], x, h - 7, 10, 0.5, k);
  }
}
