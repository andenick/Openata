// Openata Step Sequencer, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"write": 0, "grid": 0, "kind": 0, "lane": 1, "step": 1, "vel": 112, "chance": 100, "ratchet": 1, "length": 1, "note": 36, "steps": 16, "rate": 3, "swing": 50, "press": 100, "send": 0, "inkey": 1, "seed": 1, "view": 0, "page": 1, "clear": 0, "follow_live": 1, "manual_bpm": 120};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.4784, 0.8275, 0.9804], "hi": [0.6471, 0.8824, 0.9882], "lo": [0.4314, 0.7412, 0.8745], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Step Sequencer", CANVAS = false;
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
// The pattern: across are the steps, up are the lanes, or the pitch in Melody. A bar is as tall as the step is loud. A split bar is a
// ratchet, a hollow one plays by chance, and a line under it says that it remembers your pressure. The band below draws that pressure for the chosen step.
function draw(w, h) {
  var lane = V.chosen ? V.chosen[0] : P.lane, step = V.chosen ? V.chosen[1] : P.step;
  var rows = V.rows || [], n = P.steps, x0 = 12, top = 34, low = h - 36, wide = (w - 24) / n, gap = n > 32 ? 1 : 2, at = V.at ? V.at[0] : -1, i, j, tall, lo = 127, hi = 0, tune = V.tune || [], k = V.press || [-1], pts = [], s, parts, each, pads = V.pads ? V.pads[0] : "off";
  label(P.kind ? "Melody" : "Lane " + lane, 12, 24, 18);
  label(P.write ? "writing" : pads === "ours" ? "on the pads" : pads === "none" && P.grid ? "no Push found" : step ? "step " + step : "all steps", w - 12, 24, 11, 1);
  if (P.write) dot(w - 62, 20, 4, 1);
  for (j = 0; j < n; j += 4) bar(x0 + j * wide, top, 1, low - top, j % 16 ? 0.18 : 0.45);
  if (at >= 0 && at < n) bar(x0 + at * wide, top, wide, low - top, 0.18);
  for (j = 0; j < tune.length && P.kind; j++) if (tune[j] >= 0) { lo = Math.min(lo, tune[j]); hi = Math.max(hi, tune[j]); }
  tall = (low - top) / (P.kind ? 1 : 8);
  for (i = 0; i < rows.length; i++) {
    var base = low - i * tall, mine = P.kind || i === lane - 1;
    if (!P.kind && mine) bar(x0, base - tall, w - 24, tall, 0.12);
    for (j = 0; j < n; j++) {
      var c = rows[i].charAt(1 + 5 * j), v, x = x0 + j * wide + gap / 2, ww = Math.max(1.5, wide - gap), y = base - 1, hh, r;
      if (c === "." || !c) { if (mine && !P.kind) bar(x + ww / 2 - 0.5, base - 3, 1, 1.5, 0.5); continue; }
      v = (c.charCodeAt(0) - 65) / 25; r = Number(rows[i].charAt(3 + 5 * j));
      hh = P.kind ? 4 + 5 * v : Math.max(2, (tall - 3) * v); if (P.kind) y = low - 6 - (low - top - 20) * (hi > lo ? (tune[j] - lo) / (hi - lo) : 0.5);
      if (P.kind) ww = Math.min(wide * (rows[i].charCodeAt(5 + 5 * j) - 65) - gap, w - 12 - x);           // a melody note is as long as it sounds
      parts = ww > 3 * r ? r : 1; each = (ww + 1) / parts;
      for (s = 0; s < parts; s++) {
        if (rows[i].charAt(4 + 5 * j) === "?" && each > 3) { ink(1); mgraphics.set_line_width(1); mgraphics.rectangle(x + s * each + 0.5, y - hh + 0.5, each - 2, Math.max(1, hh - 1)); mgraphics.stroke(); }
        else bar(x + s * each, y - hh, each - 1, hh, mine ? 1 : 0.72);
      }
      if (rows[i].charAt(2 + 5 * j) === "k") bar(x, y + 0.6, ww, 1, 1);
    }
  }
  if (step && step <= n) { ink(1); mgraphics.set_line_width(1.5); mgraphics.rectangle(x0 + (step - 1) * wide, P.kind ? top : low - lane * tall, wide, P.kind ? low - top : tall); mgraphics.stroke(); }
  bar(x0, h - 10, w - 24, 1, 0.5);
  if (k.length < 8) label(step ? "no pressure on this step" : "choose a step to see its pressure", x0, h - 14, 10);
  else { for (i = 0; i < 8; i++) pts.push([x0 + (w - 24) * (i + 0.5) / 8, h - 10 - 20 * k[i] / 127]); area([[x0, h - 10], [x0, pts[0][1]]].concat(pts, [[w - 12, pts[7][1]], [w - 12, h - 10]]), 0.85); }
}
