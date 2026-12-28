// Openata Voice Leading, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"bass": 0, "top": 0, "voices": 0, "gap": 1, "widest": 24, "parallels": 0, "low": 36, "high": 84, "loop": 1};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Voice Leading", CANVAS = true;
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
// Each voice is a thread through the chords. Outlined notes show where the chords were written.
// Without chords a faint example is shown.
var DEMO = [4, 0, 3, 3, 60, 64, 67, 60, 64, 67, 1, 3, 3, 60, 64, 69, 57, 60, 64, 2, 3, 3, 60, 65, 69, 65, 69, 72, 3, 3, 3, 59, 62, 67, 67, 71, 74];
function draw(w, h) {
  var m = V.moved, live = m && m[0], text = !m || !m[3] ? "Select some chords" : !live ? "Needs chords of 3 notes" : m[0] === 1 ? "One chord, nothing to lead" : m[2] + " semitones, was " + m[1];
  label(text, 7, h - 6, 11, 0, 1);
  threads(live ? V.lines : DEMO, 6, 6, w - 12, h - 26, live ? 1 : 0.4);
}
function threads(l, x, y, w, h, a) {
  var list = [], i = 1, lo = 127, hi = 0, j, k;
  while (i < l.length) {
    var c = { at: l[i], led: l.slice(i + 3, i + 3 + l[i + 1]), was: l.slice(i + 3 + l[i + 1], i + 3 + l[i + 1] + l[i + 2]) };
    list.push(c); i += 3 + l[i + 1] + l[i + 2];
    c.led.concat(c.was).forEach(function (p) { lo = Math.min(lo, p); hi = Math.max(hi, p); });
  }
  var n = list.length, cell = w / n, span = Math.max(14, hi - lo), mid = (hi + lo) / 2, t = Math.max(2, Math.min(4, h / span * 1.1));
  var down = function (p) { return y + h / 2 - (p - mid) / span * (h - t); }, half = Math.min(9, cell * 0.3);
  for (i = 0; i < n; i++) {
    var X = x + (i + 0.5) * cell;
    for (j = 0; j < list[i].was.length; j++) if (list[i].led.indexOf(list[i].was[j]) < 0) box(X - half, down(list[i].was[j]) - t / 2, 2 * half, t, a);
    if (i + 1 < n) {
      var A = list[i].led, B = list[i + 1].led, from = A.length >= B.length ? A : B, to = from === A ? B : A;
      for (j = 0; j < from.length; j++) {
        k = A.length === B.length ? j : near(from[j], to);
        var p = from === A ? from[j] : to[k], q = from === A ? to[k] : from[j];
        path([[X + half, down(p)], [X + cell - half, down(q)]], 1.4, a * 0.75);
      }
    }
    for (j = 0; j < list[i].led.length; j++) bar(X - half, down(list[i].led[j]) - t / 2, 2 * half, t, a);
  }
}
function near(p, list) { var b = 0, i; for (i = 1; i < list.length; i++) if (Math.abs(list[i] - p) < Math.abs(list[b] - p)) b = i; return b; }
function box(x, y, w, h, a) { ink(a * 0.55); mgraphics.set_line_width(0.8); mgraphics.rectangle(x + 0.4, y + 0.4, w - 0.8, Math.max(0.8, h - 0.8)); mgraphics.stroke(); }
