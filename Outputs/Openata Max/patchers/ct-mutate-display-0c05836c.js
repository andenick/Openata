// Openata Variation, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"mode": 0, "a_distance": 35, "a_reach": 2, "a_rhythm": 30, "a_density": 0, "a_touch": 25, "a_anchor": 1, "a_contour": 1, "a_notes": 0, "a_build": 0, "a_seed": 1, "b_novelty": 40, "b_memory": 3, "b_copies": 4, "b_keep": 0, "b_density": 0, "b_phrase": 1, "b_ending": 1, "b_seed": 1, "b_link": 50, "b_range": 2, "a_meter": 0, "b_meter": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Variation", CANVAS = true;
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
  // Piano roll of the variation. Faint outlines are the notes as they were, solid bars are moved or new, thin bars were kept, dots are anchors.
  function draw(w, h) {
    var list = V.notes && V.notes.length ? V.notes : demo(), info = V.notes ? V.info : [4, 3, 10], low = 127, high = 0, i, top = 17, left = 7, wide = w - 14;
    for (i = 0; i + 3 < list.length; i += 4) { low = Math.min(low, list[i + 2]); high = Math.max(high, list[i + 2]); }
    var beats = Math.max(1, info[0]), view = Math.min(16, Math.ceil(beats - 0.01)), rows = Math.max(5, high - low), thick = limit_((h - top - 7) / rows / 5) * 3 + 2, mid = (low + high) / 2;
    var y = function (p) { return top + (h - top - 7) * (0.5 - (p - mid) / rows); }, x = function (t) { return left + limit_(t / view) * wide; };
    for (i = 0; i <= view; i++) bar(x(i) - 0.5, top - 2, 1, h - top - 1, i % 4 ? 0.12 : 0.3);
    for (i = 0; i + 3 < list.length; i += 4) {
      var t = list[i], state = list[i + 3], a = x(t), b = Math.max(a + 2.5, x(t + list[i + 1]) - 1), c = y(list[i + 2]);
      if (t >= view) continue;
      if (state === 3) path([[a, c - thick / 2 + 0.4], [b, c - thick / 2 + 0.4], [b, c + thick / 2 - 0.4], [a, c + thick / 2 - 0.4], [a, c - thick / 2 + 0.4]], 0.8, 0.5);
      else if (state === 2) bar(a, c - thick / 2, b - a, thick, 1);
      else bar(a, c - 1, b - a, 2, 0.75);
      if (state === 1) dot(a + 0.5, c, 2.4, 0.75);
    }
    label("Changed " + info[1] + " of " + info[2], 7, 11, 10);
  }
  function limit_(v) { return v < 0 ? 0 : v > 1 ? 1 : v; }
  // Before the first notes arrive.
  function demo() {
    var p = [60, 63, 65, 67, 70, 67, 65, 63], l = [], i;
    for (i = 0; i < 8; i++) { var c = i === 2 || i === 5 || i === 6; if (c) l.push(i / 2, 0.45, p[i], 3); l.push(i / 2, 0.45, p[i] + (c ? 2 : 0), c ? 2 : i ? 0 : 1); }
    return l;
  }
  draw(w, h);
}
function view_b(P, V, w, h) {
  // Each dot is a note (or chord), low to high. Arcs above are the moves heard in the clip, arcs below the moves Learner wrote.
  // The more often a move happens, the thicker its arc.
  function draw(w, h) {
    var heard = V.heard || [6, 0, 2, 3, 2, 3, 2, 3, 4, 1, 3, 1, 1, 1, 0, 1, 4, 5, 1, 5, 3, 1], wrote = V.wrote || [6, 0, 2, 2, 2, 4, 1, 4, 3, 2, 3, 2, 1, 2, 1, 1, 1, 0, 1], info = V.info || [4, 12];
    var count = Math.max(1, heard[0]), top = 15, y = top + (h - top) / 2, tall = (h - top) / 2 - 3, x = function (i) { return count === 1 ? w / 2 : 12 + i / (count - 1) * (w - 24); };
    arcs(heard, x, y, -tall, 0.5); arcs(wrote, x, y, tall, 0.95);
    for (var i = 0; i < count; i++) dot(x(i), y, count > 24 ? 1.2 : 2.4, 1);
    label(info[1] ? "Longest copy: " + info[0] + " of " + info[1] + " notes" : "Select two notes or more", 7, 11, 10);
  }
  function arcs(list, x, y, tall, a) {
    for (var i = 1; i + 2 < list.length; i += 3) {
      var from = x(list[i]), to = x(list[i + 1]), high = tall * Math.min(1, 0.35 + Math.abs(to - from) / 70), points = [], k;
      if (list[i] === list[i + 1]) { from -= 3; to += 3; high = tall * 0.45; }
      for (k = 0; k <= 12; k++) points.push([(from + to) / 2 - (to - from) / 2 * Math.cos(Math.PI * k / 12), y + high * Math.sin(Math.PI * k / 12)]);
      path(points, Math.min(2.2, 0.5 + 0.35 * list[i + 2]), a);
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
