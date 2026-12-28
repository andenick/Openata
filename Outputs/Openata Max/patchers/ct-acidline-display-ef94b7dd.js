// Openata Bassline, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"mode": 0, "a_density": 75, "a_slide": 35, "a_accent": 30, "a_seed": 1, "a_colour": 50, "a_jumps": 25, "a_root": 36, "a_scale": 0, "a_steps": 16, "a_step": 3, "a_swing": 50, "a_turn": 0, "a_vary": 25, "a_gate": 55, "a_level": 75, "b_chromatic": 50, "b_leaps": 30, "b_skips": 12, "b_seed": 2, "b_source": 0, "b_changes": 0, "b_pace": 0, "b_key": 0, "b_step": 1, "b_swing": 64, "b_gate": 88, "b_accent": 40, "b_low": 28, "b_high": 52, "b_level": 92, "b_meter": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Bassline", CANVAS = true;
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
function view_a(P, V, w, h) {
  // The first repeat of the line. Height is pitch, a tall block is an accent, a slope is a slide, width is Gate, the thin rule is the home note.
  // V.line is [steps, then step, semitones from home, accent, slide for each note].
  // Until Live asks for notes, the line that the default settings give; the test keeps the two equal.
  var DEFAULT = [16,0,0,1,0,2,0,0,0,4,0,1,0,5,3,0,0,6,0,0,1,7,12,0,0,8,-12,1,1,9,0,0,0,10,5,0,0,12,3,0,1,13,7,1,1,14,19,0,0];
  function draw(w, h) {
    var v = V.line || DEFAULT, n = v[0], x = (w - 12) / n, low = -2, high = 2, i;
    for (i = 1; i < v.length; i += 4) { low = Math.min(low, v[i + 1]); high = Math.max(high, v[i + 1]); }
    function y(p) { return h - 9 - (p - low) / (high - low) * (h - 18); }
    for (i = 0; i < n; i += 4) bar(6 + i * x, 4, 1, h - 8, 0.25);
    bar(6, y(0) - 0.5, w - 12, 1, 0.35);
    for (i = 1; i < v.length; i += 4) {
      var left = 6 + v[i] * x + 1, wide = Math.max(2, v[i + 3] ? x * 0.55 : x * P.gate / 100), tall = v[i + 2] ? 9 : 4;
      bar(left, y(v[i + 1]) - tall / 2, wide, tall, v[i + 2] ? 1 : 0.7);
      if (v[i + 3] && i + 4 < v.length) path([[left + wide, y(v[i + 1])], [6 + v[i + 4] * x + 1, y(v[i + 5])]], 1.6, 0.9);
    }
  }
  draw(w, h);
}
function view_b(P, V, w, h) {
  // Up to four bars of the walk. A large dot is a root on its chord change, a ring is the step that leads into the next root.
  // Chord names stand above their root; a line under them means they were read from the clip.
  // Before the first notes it shows the default line.
  var CHORDS = [0, "C", 0, "Am", 4, "Dm", 8, "G", 12], WALK = [16, 0, 36, 1, 1, 38, 0, 2, 40, 3, 3, 43, 2, 4, 45, 1, 5, 47, 0, 6, 48, 3, 7, 49, 2, 8, 50, 1, 9, 52, 0, 10, 50, 3, 11, 48, 2, 12, 43, 1, 13, 40, 0, 14, 38, 3, 15, 37, 2];
  function draw(w, h) {
    var names = V.chords || CHORDS, list = V.walk || WALK, total = list[0] || 16, low = 999, high = 0, points = [], free = 0, i, last = "", crowd = 0;
    var across = function (t) { return 9 + t * (w - 14) / total; };
    for (i = 2; i < list.length; i += 3) { low = Math.min(low, list[i]); high = Math.max(high, list[i]); }
    var y = function (p) { return h - 7 - (p - low) * (h - 30) / Math.max(7, high - low); };
    for (i = 3; i < names.length; i += 2) if (names[i] !== names[i - 2]) crowd++;
    for (i = 1; i < names.length; i += 2) {
      var x = across(names[i + 1]), text = names[i];
      if (i > 1) bar(x - 5, 4, 1, h - 8, 0.16);
      if (text !== last && x - 4 >= free) { label(text, x - 3, 13, crowd > 4 ? 10 : 12, 0, 1); free = x + mgraphics.text_measure(text)[0]; if (names[0]) bar(x - 3, 15.5, free - x, 1.5, 0.6); last = text; }
    }
    for (i = 1; i < list.length; i += 3) points.push([across(list[i]), y(list[i + 1])]);
    path(points, 1, 0.4);
    for (i = 0; i < points.length; i++) {
      var role = list[3 * i + 3], a = points[i][0], b = points[i][1];
      if (role === 2) { colour(T.field); mgraphics.ellipse(a - 2.6, b - 2.6, 5.2, 5.2); mgraphics.fill(); ring(a, b, 2.4, 1.4, 1); } else dot(a, b, role === 1 ? 3.6 : 1.7, 1);
    }
  }
  draw(w, h);
}
function draw(w, h) {
  var prefix = P.mode ? "b_" : "a_";
  function part(obj) {
    var result = {}, k;
    for (k in obj) if (k.slice(0, 2) === prefix) result[k.slice(2)] = obj[k];
    return result;
  }
  (P.mode ? view_b : view_a)(part(P), part(V), w, h);
}
