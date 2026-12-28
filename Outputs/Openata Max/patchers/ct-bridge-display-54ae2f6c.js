// Openata Agent Access, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"access": 0, "reach": 0, "notes": 1, "devices": 1, "launch": 1, "create": 1, "protect": 0, "auto_off": 2};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.7216, 0.7569, 0.7176], "hi": [0.8118, 0.8353, 0.8078], "lo": [0.6431, 0.6784, 0.6431], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Agent Access", CANVAS = false;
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
// A bridge between Live and the agent. Off: the span is missing. Read: one arrow, out of Live. Control: arrows both ways.
function draw(w, h) {
  var s = V.state || [0, "off", ""], level = s[0], on = level > 0 && s[1] === "on", trouble = V.trouble && V.trouble[0], y = 60, a = 44, b = w - 44, m = w / 2, near_ = on ? 1 : 0.35;
  label(["Off", "Read", "Control"][level], 12, 30, 22);
  label(level ? (on ? (s[2] ? "in use" : "ready") : "starting") : "", w - 12, 30, 11, 1);
  bar(0, y, a, 4); bar(b, y, w - b, 4); bar(a - 1.5, y - 19, 3, 34); bar(b - 1.5, y - 19, 3, 34);
  if (level) {
    bar(a, y, b - a, 4, near_); cable(a, b, y - 18, 14, near_);
    if (on) { arrow(m + (level > 1 ? 15 : 0), y + 13, 1); if (level > 1) arrow(m - 15, y + 13, -1); }
  } else { bar(a, y, 14, 4, 0.35); bar(b - 14, y, 14, 4, 0.35); }
  label("Live", 12, y + 32, 11); label(s[2] ? fit(s[2], 120, 11) : "Agent", w - 12, y + 32, 11, 1);
  if (trouble) lines(trouble, w);
  else if (level && V.last) { label(fit(V.last[1], w - 24, 11), 12, 117, 11); label(fit(V.last[2], w - 24, 10), 12, 132, 10); label(V.last[0] + (V.last[3] ? ". Undo takes it back." : ". This cannot be undone."), 12, 147, 10); }
  else lines(level === 0 ? "Turn Access to Read to let an agent look at this Set." : level === 1 ? "Agents can look, not change anything." : "Agents can change this Set. Undo works as always.", w);
}
function cable(a, b, y, sag, alpha) { var p = [], i, t; for (i = 0; i <= 16; i++) { t = i / 8 - 1; p.push([a + (t + 1) / 2 * (b - a), y + sag * (1 - t * t)]); } path(p, 1.5, alpha); }
function arrow(x, y, way) { path([[x - 9 * way, y], [x + 9 * way, y]], 2); path([[x + 4 * way, y - 5], [x + 9 * way, y], [x + 4 * way, y + 5]], 2); }
function lines(t, w) {
  var words = String(t).split(" "), row = "", y = 117, i;
  for (i = 0; i < words.length; i++) {
    if (row && wide(row + " " + words[i], 11) > w - 24) { label(row, 12, y, 11); row = words[i]; y += 15; } else row += (row ? " " : "") + words[i];
  }
  label(row, 12, y, 11);
}
function wide(t, size) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(size); return mgraphics.text_measure(String(t))[0]; }
function fit(t, room, size) { t = String(t); if (wide(t, size) <= room) return t; while (t.length > 1 && wide(t + "...", size) > room) t = t.slice(0, -1); return t + "..."; }
