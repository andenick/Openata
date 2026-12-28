// Openata Granular FX Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"position": 150, "grain": 180, "density": 5, "transpose": 0, "spray": 140, "octaves": 25, "reverse": 0, "spread": 60, "freeze": 0, "low_cut": 120, "high_cut": 9000, "dry_wet": 45, "level": 0, "seed": 1};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.3176, 0.6706, 1.0], "hi": [0.5373, 0.7765, 1.0], "lo": [0.2863, 0.6039, 0.8941], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Granular FX Lite", CANVAS = false;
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
// A strip of the last seconds, newest at the right, stretched near the present. The shape is the level of your input. Each dot is a
// grain, placed where it reads: Position and Spray move them back, Pitch and Octaves move them up and down. Freeze puts a frame around the strip and stops it.
var past = [], held = 0, SPAN = 4200;
function draw(w, h) {
  var left = 12, right = w - 12, wide = right - left, mid = h * 0.54, half = 40, now = new Date().getTime(), k, x, y, s = 9301;
  function chance() { s = (s * 16807) % 2147483647; return s / 2147483647; }
  function at(ms) { return right - wide * Math.pow(Math.min(1, ms / SPAN), 0.36); }
  if (!P.freeze) { held = 0; if (M.input !== undefined && (!past.length || past[past.length - 1][1] !== M.input)) past.push([now, M.input]); while (past.length > 160) past.shift(); } else if (!held) held = now;
  function y0(v) { return mid - Math.min(1, Math.sqrt(v)) * half; }
  label("Cloud", 12, 24, 18);
  label(P.freeze ? "held" : P.transpose ? (P.transpose > 0 ? "+" : "") + P.transpose + " st" : "", w - 12, 24, 18, 1);
  // What was recorded.
  var up = [], down = [], t = held || now;
  for (k = 0; k < past.length; k++) { x = at(t - past[k][0]); y = y0(past[k][1]); up.push([x, y]); down.unshift([x, 2 * mid - y]); }
  if (past.length && !P.freeze) { up.push([right, y0(past[past.length - 1][1])]); down.unshift([right, 2 * mid - y0(past[past.length - 1][1])]); }
  if (up.length > 1) area(up.concat(down), 0.2);
  bar(left, mid - 0.5, wide, 1, 0.35);
  // Where grains may start.
  var near = at(P.position), far = at(P.position + P.spray);
  bar(far, mid - half, Math.max(2, near - far), 2 * half, 0.12);
  bar(near - 1, mid - half, 2, 2 * half, 0.9);
  // The grains. Density sets how many, size their length.
  var count = Math.round(5 + P.density * 5), size = 1.8 + Math.sqrt(P.grain / 400) * 7.5;
  s = 9301 + P.seed * 77;
  for (k = 0; k < count; k++) {
    var where = P.position + chance() * P.spray, oct = chance() * 100, back = chance() * 100 < P.reverse, r = size * (0.55 + 0.45 * chance());
    x = at(where) - (chance() - 0.2) * P.grain * 0.09;
    y = mid - P.transpose / 36 * half - (oct < P.octaves ? (oct * 2 < P.octaves ? 1 : -1) * half * 0.5 : 0) + (chance() - 0.5) * half * 0.55;
    y = Math.max(mid - half + r, Math.min(mid + half - r, y)); x = Math.max(left + r, Math.min(right - r, x));
    if (back) ring(x, y, r - 0.6, 1.4, 0.9); else dot(x, y, r, 0.3 + 0.5 * chance());
  }
  if (P.freeze) path([[left, mid - half - 3], [right, mid - half - 3], [right, mid + half + 3], [left, mid + half + 3], [left, mid - half - 3], [right, mid - half - 3]], 2, 1);
  else path([[right, mid - half - 3], [right, mid + half + 3]], 1.5, 0.6);
  bar(12, h - 22, w - 24, 6, 0.16); bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.level || 0)), 6, 1);
  label("grain level", 12, h - 5, 10, 0, 0.8); label(P.freeze ? "tape stopped" : "recording", w - 12, h - 5, 10, 1, 0.8);
}
