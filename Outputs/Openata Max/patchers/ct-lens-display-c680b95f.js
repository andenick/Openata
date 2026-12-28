// Openata Camera Control, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"play": 1, "play_from": 3, "level": 60, "note": 60, "reach": 12, "touch": 60, "cc": 20, "lost": 0, "freeze": 0, "source_1": 0, "map_1": 0, "low_1": 0, "high_1": 100, "smooth_1": 60, "curve_1": 0, "source_2": 1, "map_2": 0, "low_2": 0, "high_2": 100, "smooth_2": 60, "curve_2": 0, "source_3": 2, "map_3": 0, "low_3": 0, "high_3": 100, "smooth_3": 60, "curve_3": 0, "source_4": 6, "map_4": 0, "low_4": 0, "high_4": 100, "smooth_4": 60, "curve_4": 0, "source_5": 7, "map_5": 0, "low_5": 0, "high_5": 100, "smooth_5": 60, "curve_5": 0, "source_6": 8, "map_6": 0, "low_6": 0, "high_6": 100, "smooth_6": 60, "curve_6": 0, "source_7": 12, "map_7": 0, "low_7": 0, "high_7": 100, "smooth_7": 60, "curve_7": 0, "source_8": 13, "map_8": 0, "low_8": 0, "high_8": 100, "smooth_8": 60, "curve_8": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.6118, 0.9765, 0.851], "hi": [0.7373, 0.9843, 0.898], "lo": [0.5451, 0.8706, 0.7608], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Camera Control", CANVAS = false;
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
// All channels as live bars, the eight targets, and what the camera program is doing.
var ROWS = ["Height", "Side", "Open", "Pinch", "Tilt", "Near", "Height", "Side", "Open", "Pinch", "Tilt", "Near", "Apart", "Motion", "Side", "Height", "Light", "Warmth"];
var HEADS = ["Right hand", "Left hand", "Picture"];
function fit(text, width, size) {
  mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(size);
  if (mgraphics.text_measure(text)[0] <= width) return text;
  while (text.length > 1 && mgraphics.text_measure(text + "..")[0] > width) text = text.slice(0, -1);
  return text + "..";
}
function status(slots) {
  var i, camera = V.camera ? V.camera[0] : "none";
  for (i = 0; i < 16; i += 2) if (slots[i] === "busy") return "Slot " + (i / 2 + 1) + ": a macro or device already moves this";
  for (i = 0; i < 16; i += 2) if (slots[i] === "waiting") return "Slot " + (i / 2 + 1) + ": now turn or click any control";
  if (P.freeze) return "Frozen";
  return camera === "live" ? "Camera is live" : camera === "lost" ? "Camera lost, parameters " + (P.lost ? "return" : "hold") : "Switch on OSC in Common Tone Camera";
}
function draw(w, h) {
  var seen = V.seen || [], slots = V.slots || [], at = V.at || [], held = V.held || [0, -1], live = V.camera && V.camera[0] === "live", col = (w - 12) / 3, uses = [], i, x, y, v, wide, tall, full, s, name;
  label(NAME, 8, 18, 14); label(status(slots), w - 8, 17, 10, 1);
  for (i = 0; i < 18; i++) uses.push("");
  for (i = 1; i <= 8; i++) if (slots[2 * i - 2] === "mapped") uses[P["source_" + i]] += i;      // the slot numbers stand beside the channel they follow
  for (i = 0; i < 18; i++) {
    x = 8 + Math.floor(i / 6) * col; y = 45 + i % 6 * 11; wide = col - 59; v = seen[i] || 0;
    if (i % 6 === 0) label(HEADS[i / 6], x, 32, 10);
    label(ROWS[i], x, y, 10);
    bar(x + 41, y - 7, wide, 7, 0.14); 
    tall = P.play && i === P.play_from && held[0] ? 11 : 7; bar(x + 41, y - 3.5 - tall / 2, wide * v, tall, live ? 0.85 : 0.35);
    label(uses[i].slice(0, 2), x + 43 + wide, y, 10);
    if (P.play && i === P.play_from) { colour(held[0] ? T.field : T.ink); mgraphics.rectangle(x + 40 + wide * P.level / 100, y - 9, 2, 11); mgraphics.fill(); }
  }
  bar(8, 107, w - 16, 1, 0.3);
  full = (w - 24) / 2;
  for (i = 0; i < 8; i++) {
    x = 8 + Math.floor(i / 4) * (full + 8); y = 119 + i % 4 * 10.7; s = slots[2 * i] || "free"; name = slots[2 * i + 1] || "-";
    name = s === "free" ? "Off" : s === "waiting" || s === "busy" ? "Waiting" : s === "gone" ? "Lost: " + name : name;
    label(i + 1, x, y, 10, 0, s === "free" ? 0.75 : 1); label(fit(String(name), full - 52, 10), x + 11, y, 10, 0, s === "free" ? 0.75 : 1);
    if (s === "mapped") { bar(x + full - 36, y - 6, 36, 6, 0.14); if (at[i] >= 0) bar(x + full - 36, y - 6, 36 * at[i], 6, 0.85); }
  }
}
