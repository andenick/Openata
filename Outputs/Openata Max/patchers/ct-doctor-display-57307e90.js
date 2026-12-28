// Openata Note Repair, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"treat": 0, "overlap": 1, "scale": 1, "longest": 8, "shortest": 0.04, "passing": 1, "hands": 2, "reach": 14};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Note Repair", CANVAS = true;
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
// Above, the clip as a piano roll: healthy notes are faint, notes with a problem are solid, an outline marks where a moved note was.
// Below, in words, what was found.
var KINDS = [["overlap", "overlaps", "overlaps"], ["stuck note", "stuck notes", "stuck"], ["tiny note", "tiny notes", "tiny"], ["wide chord", "wide chords", "wide"], ["off scale", "off scale", "off scale"]];
var KEYS = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], DONE = ["repaired", "muted", "found"];
function draw(w, h) {
  var f = V.found, lines = [], i;
  if (!f || !f[7]) lines = ["Select some notes"];
  else {
    var key = f[8] < 0 ? "" : (f[10] ? "In " : "Sounds like ") + KEYS[f[8]] + ["", " minor", ""][f[9]] + (f[9] ? "" : " major");
    lines.push(!f[5] ? "Nothing wrong found" : f[6] && !P.treat ? (f[5] - f[6]) + " of " + f[5] + " repaired" : f[5] + (f[5] === 1 ? " note " : " notes ") + DONE[P.treat]);
    var parts = listed(f, w - 14, false);
    if (parts.length > 2) parts = listed(f, w - 14, true);
    lines = lines.concat(parts);
    if (lines.length < 3 && key) lines.push(key);
  }
  var top = h - 4 - 12 * lines.length;
  for (i = 0; i < lines.length; i++) label(lines[i], 7, top + 11 + 12 * i, i ? 10 : 11, 0, 1);
  roll(5, 5, w - 10, top - 6);
}
// The problems in words, broken into lines that fit.
function listed(f, room, brief) {
  var out = [], x = "", i;
  for (i = 0; i < 5; i++) if (f[i]) {
    var part = f[i] + " " + KINDS[i][brief ? 2 : f[i] === 1 ? 0 : 1];
    if (x && wide(x + ", " + part) > room) { out.push(x + ","); x = part; } else x = x ? x + ", " + part : part;
  }
  return x ? out.concat([x]) : out;
}
function wide(t) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(10); return mgraphics.text_measure(t)[0]; }
function roll(x, y, w, h) {
  var l = V.notes || [4], lo = 127, hi = 0, i, k;
  for (i = 1; i + 4 < l.length; i += 5) for (k = 2; k < 4; k++) if (l[i + k] >= 0) { lo = Math.min(lo, l[i + k]); hi = Math.max(hi, l[i + k]); }
  var span = Math.max(12, hi - lo), mid = (lo + hi) / 2, t = 3, across = function (b) { return x + limit(b / l[0], 0, 1) * w; }, down = function (p) { return y + (h - t) * (0.5 - (p - mid) / span); };
  for (i = l.length - 5; i >= 1; i -= 5) {
    var a = across(l[i]), b = Math.max(a + 2, across(l[i] + l[i + 1]) - 1), sick = l[i + 4];
    if (sick && l[i + 3] !== l[i + 2]) { frame(a, down(l[i + 2]), b - a, t); if (l[i + 3] >= 0) { path([[a + 1, down(l[i + 2]) + t / 2], [a + 1, down(l[i + 3]) + t / 2]], 1, 0.7); bar(a, down(l[i + 3]), b - a, t, 1); } }
    else bar(a, down(l[i + 2]), b - a, t, sick ? 1 : 0.32);
  }
}
function frame(x, y, w, h) { ink(0.8); mgraphics.set_line_width(1); mgraphics.rectangle(x + 0.5, y, Math.max(1, w - 1), h); mgraphics.stroke(); }
function limit(v, a, b) { return v < a ? a : v > b ? b : v; }
