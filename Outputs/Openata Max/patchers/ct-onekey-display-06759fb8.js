// Openata Chords, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"mode": 0, "a_notes": 4, "a_stack": 0, "a_voicing": 0, "a_bass": 2, "a_centre": 62, "a_width": 14, "a_touch": 0, "a_top": 20, "a_tie": 1, "a_scale": 0, "a_key": 0, "a_outside": 0, "b_latch": 0, "b_bass": 1, "b_bass_low": 28, "b_bass_level": 100, "b_again": 1, "b_drone": 0, "b_drone_key": 0, "b_drone_low": 36, "b_drone_level": 55, "b_linger": 1000, "b_part": 0, "b_stop": 1, "b_wait": 20};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Chords", CANVAS = false;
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
  // The last eight chords from left to right: dots are notes, lines show how each voice moved, the short bar is the bass.
  // Before the first chord: I vi IV V iii vi ii V in C, as this device voices it.
  var DEMO = [4,36,55,60,64,71,4,45,55,60,64,69,4,41,53,60,64,69,4,43,53,59,62,67,4,40,52,59,62,67,4,45,52,57,60,67,4,38,50,57,60,65,4,43,50,55,59,65];
  function draw(w, h) {
    var name = V.name || ["G7", "V"], l = V.lines || DEMO, chords = [], i = 0, k, lo = 127, hi = 0;
    while (i < l.length) { var c = l.slice(i + 2, i + 2 + l[i]); chords.push({ bass: l[i + 1], v: c }); lo = Math.min(lo, c[0]); hi = Math.max(hi, c[c.length - 1]); i += 2 + l[i]; }
    label(name[0], 12, 24, 18); label(name[1], w - 12, 24, 12, 1);
    if (hi - lo < 20) { var mid = (hi + lo) / 2; lo = mid - 10; hi = mid + 10; }
    var top = 40, foot = h - 28, step = (w - 36) / 7, y = function (p) { return foot - (p - lo) / (hi - lo) * (foot - top); };
    for (i = 0; i < chords.length; i++) {
      var x = 18 + i * step, a = chords[i], b = chords[i - 1], newest = i === chords.length - 1;
      if (b && b.v.length === a.v.length) for (k = 0; k < a.v.length; k++) path([[x - step, y(b.v[k])], [x, y(a.v[k])]], b.v[k] === a.v[k] ? 3 : 1.5, 0.45);
      for (k = 0; k < a.v.length; k++) dot(x, y(a.v[k]), newest ? 4.5 : 3, newest ? 1 : 0.75);
      if (a.bass >= 0) bar(x - 6, h - 10 - a.bass % 12, 12, 3, newest ? 1 : 0.6);
    }
  }
  draw(w, h);
}
function view_b(P, V, w, h) {
  // From left to right is low to high. Above the ground line: the chord. Below it: the bass its notes lead to, and the drone as a bar.
  var NOTE = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
  function draw(w, h) {
    var l = V.notes || demo(), root = l[0], at = 1, chord = take(), bass = take(), drone = take(), all = chord.concat(bass, drone), lo = 127, hi = 0, i, j;
    function take() { var n = l[at], r = l.slice(at + 1, at + 1 + n); at += n + 1; return r; }
    for (i = 0; i < all.length; i++) { lo = Math.min(lo, all[i]); hi = Math.max(hi, all[i]); }
    if (hi - lo < 36) { lo = Math.min(lo, hi - 18); hi = lo + 36; }
    function x(p) { return 18 + (p - lo) / (hi - lo) * (w - 36); }
    label(root < 0 ? "Roots" : "Root " + NOTE[root], 12, 24, 18);
    label(["", "hold", "add"][P.latch], w - 12, 24, 12, 1);
    var sky = 52, ground = 76, deep = 104, floor = 134;
    bar(8, ground - 0.5, w - 16, 1, 0.5);
    for (i = 0; i < chord.length; i++) for (j = 0; j < Math.min(1, bass.length); j++) path([[x(chord[i]), sky], [x(chord[i]), ground - 6], [x(bass[j]), ground + 8], [x(bass[j]), deep]], 1.5, 0.45);
    for (i = 0; i < chord.length; i++) dot(x(chord[i]), sky, 4.5, 1);
    for (i = 0; i < bass.length; i++) { dot(x(bass[i]), deep, 6, 1); label(NOTE[bass[i] % 12], x(bass[i]), deep + 20, 11, 0.5); }
    for (i = 0; i < drone.length; i++) { bar(8, floor + 7 * i, w - 16, 3, 0.8); dot(x(drone[i]), floor + 7 * i + 1.5, 4, 1); }
  }
  // Before the first chord: C major over E, whose root is C.
  function demo() {
    var b = P.bass_low + ((60 - P.bass_low) % 12 + 12) % 12, bass = P.bass === 0 ? [] : P.bass === 3 ? [b, b + 7] : [P.bass === 2 ? P.bass_low + ((64 - P.bass_low) % 12 + 12) % 12 : b];
    return [0, 3, 64, 67, 72, bass.length].concat(bass, P.drone ? [1, P.drone_low + ((60 - P.drone_low) % 12 + 12) % 12] : [0]);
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
