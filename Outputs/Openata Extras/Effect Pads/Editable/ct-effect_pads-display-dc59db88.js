// Openata Pad Pressure - Effect Pads, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"mode": 5, "rate": 3, "hard": 80, "floor": 25, "gate": 55, "soft": 16, "firm": 110, "send": 3, "curve": 0, "smooth": 15, "swing": 50, "cc": 11, "follow": 1, "learn": 0, "double": 1, "let_go": 0, "keep": 0, "follow_live": 1, "manual_bpm": 120, "pad": 1, "axis": 0, "assign": 0, "unlink": 0, "first": 36, "depth": 25, "back": 300, "twice": 270};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Pad Pressure - Effect Pads", CANVAS = false;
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
function classic(w,h) {
  // The way from finger to result. Across: pressure from the pad. Up: what comes out. The shaded field is your range, from Softest to
  // Hardest; the dashes are Hard Press. Every held pad is a dot that climbs the curve, and Latch counts the notes it holds.
  var DOES = [["Roll", "press for repeats"], ["Swell", "press to grow"], ["Shape", "fitted to your hand"], ["Spread", "press to move"], ["Latch", "press hard to hold"]];
  function draw(w, h) {
    var list = V.hand || [], soft = list.length ? list[0] : P.soft, firm = list.length ? list[1] : P.firm, x0 = 12, wide = w - 24, top = 52, low = h - 22, pts = [], i, r, x, y, rings = 0;
    function at(raw) { return x0 + wide * raw / 127; }
    function up(v) { return low - (low - top) * v; }
    function shape(raw) { return raw <= soft ? 0 : Math.pow(Math.min(1, (raw - soft) / Math.max(1, firm - soft)), Math.pow(2, -P.curve / 50)); }
    label(DOES[P.mode][0], 12, 24, 18);
    label(list[2] ? (list[3] < 1 ? "press gently" : list[3] < 2 ? "now press hard" : "got it, turn Learn off") : DOES[P.mode][1], 12, 39, 11);
    for (i = 0; i <= 40; i++) { r = soft + (firm - soft) * i / 40; if (firm > soft) pts.push([at(r), up(shape(r))]); }
    area([[at(soft), low]].concat(pts, [[at(127), top], [at(127), low]]), 0.16);
    path([[x0, low], [at(soft), low]].concat(pts, [[at(127), top]]), 2, 1);
    if (P.mode === 0 && P.double || P.mode === 4) {
      y = up(P.hard / 100); for (x = x0; x < w - 12; x += 7) bar(x, y - 0.5, 4, 1, 0.75);
      label(P.mode ? "hold" : "x 2", x0, y - 4, 11);
    }
    label("rest", at(soft) / 2 + x0 / 2, low + 14, 10, soft > 22 ? 0.5 : 0.3); label("full", Math.min(at(firm), w - 14), low + 14, 10, firm > 118 ? 1 : 0.5);
    for (i = 4; i + 2 < list.length; i += 3) {
      if (list[i + 2] === 2) { rings++; continue; }
      x = at(list[i]); y = up(list[i + 1]);
      bar(x - 0.5, y, 1, low - y, 0.6); dot(x, y, list[i + 2] ? 7 : 5, 1);
    }
    if (rings) { label(rings + " held", w - 28, 24, 11, 1); ring(w - 18, 20, 5, 2.5, 1); }
  }
  draw(w,h);
}
function draw(w, h) {
  if (P.mode !== 5) return classic(w, h);
  var v = V.pads || [], i, j, x, y, active;
  label("Effect pads", 10, 19, 15);
  label(P.first + " - " + (P.first + 15), w - 10, 18, 11, 1);
  for (i = 0; i < 16; i++) {
    j = i * 5;
    x = 9 + 49 * (i % 4);
    y = 26 + 23 * (3 - Math.floor(i / 4));
    active = v[j + 2];
    bar(x, y, 46, 20, P.pad === i + 1 ? 0.24 : 0.08);
    label(i + 1, x + 4, y + 13, 11);
    dot(x + 25, y + 7, 2.5, v[j] ? 1 : 0.15);
    dot(x + 35, y + 7, 2.5, v[j + 1] ? 1 : 0.15);
    if (active) {
      bar(x + 2, y + 17, 42 * v[j + 3], 2);
      dot(x + 23 + v[j + 4] * 18, y + 13, 1.7);
      if (active === 2) ring(x + 25, y + 7, 4.5, 1.5);
    }
  }
  label("Pad " + P.pad + (P.axis ? "   Slide" : "   Press"), 10, 131, 11);
  label((V.target || ["Choose Map"])[0], 10, 146, 11);
}
