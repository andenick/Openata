// Openata Ducker Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"amount": 75, "span": 70, "shape": 25, "offset": 0, "note": 3, "trigger": 0, "highs": 100, "split": 180, "sense": -30, "level": 0, "follow_live": 1, "manual_bpm": 120};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [1.0, 0.4078, 0.1137], "hi": [1.0, 0.5961, 0.3961], "lo": [0.8902, 0.3725, 0.1137], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Ducker Lite", CANVAS = false;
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
// Two cycles from left to right. The filled shape is the sound that remains; the dip is the space the kick gets.
// The thin line is the treble, where it differs. The dot below is the place in the cycle.
var RATE = ["1/16", "1/8T", "1/8", "1/4", "1/2", "1/1"];
function left(p) {                       // volume at a place in the cycle, 0 to 1
  p -= Math.floor(p);
  return 1 - (P.amount / 100) * (1 - Math.pow(Math.min(1, p / (P.span / 100)), Math.pow(2, P.shape / 50)));
}
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 40, base = h - 24, tall = base - top, i, x, p, body = [[x0, base]], treble = [], off = P.offset / 100;
  label("Pump M", 12, 24, 18);
  label(RATE[P.note], w - 12, 24, 18, 1);
  if (P.trigger === 2) off = Math.max(0, off);
  // Half a cycle of lead-in, so that a dip that starts early is seen whole.
  for (i = 0; i <= 128; i++) {
    p = i / 128 * 2 - 0.5; x = x0 + (x1 - x0) * i / 128;
    var v = left(p - off);
    body.push([x, base - tall * v]);
    treble.push([x, base - tall * (1 - (1 - v) * P.highs / 100)]);
  }
  body.push([x1, base]);
  area(body, 0.88);
  if (P.highs < 99.5) path(treble, 1.5, 0.75);
  // The kick on each beat hangs from the top and dies away in the space the dip leaves. With Input the dip starts just behind it.
  for (i = 0; i < 2; i++) {
    x = x0 + (x1 - x0) * (0.25 + i * 0.5);
    for (var k = 0; k < 8; k++) bar(x + k * 4, top - 4, 2, 4 + tall * 0.72 * Math.exp(-k * 0.42), 0.7 - k * 0.05);
  }
  bar(x0, base + 3, (x1 - x0), 1, 0.35);
  if (M.phase !== undefined) dot(x0 + (x1 - x0) * (0.25 + (((M.phase + off) % 1 + 1) % 1) * 0.5), base + 3.5, 3, 1);
  label(P.trigger === 2 ? "waits for hits" : P.trigger === 1 ? "tempo only" : !P.follow_live ? P.manual_bpm + " BPM" : M.locked ? "on Live's beat" : "at Live's tempo", 12, h - 6, 10, 0, 0.85);
  label("down " + Math.round(P.amount) + " %", w - 12, h - 6, 10, 1, 0.85);
}
