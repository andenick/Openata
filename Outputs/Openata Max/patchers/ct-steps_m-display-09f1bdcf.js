// Openata Volume Shaper Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"pattern": 0, "depth": 85, "filter": 40, "sides": 30, "note": 2, "glide": 8, "hold": 100, "dry_wet": 100, "count": 16, "swing": 50, "shift": 0, "clock": 0, "cutoff": 250, "reso": 25, "filter_late": 0, "pan_late": 3, "seed": 1, "level": 0, "s1": 100, "s2": 20, "s3": 60, "s4": 0, "s5": 100, "s6": 20, "s7": 0, "s8": 70, "s9": 0, "s10": 40, "s11": 100, "s12": 0, "s13": 80, "s14": 20, "s15": 60, "s16": 30, "follow_live": 1, "manual_bpm": 120};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.6118, 0.9765, 0.851], "hi": [0.7373, 0.9843, 0.898], "lo": [0.5451, 0.8706, 0.7608], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Volume Shaper Lite", CANVAS = false;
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
// The pattern as columns: height is volume, the thin cap is how open the filter is, the dot below is the pan. The bold column is playing.
var RATE = ["1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"], NAMES = ["Drawn", "Pulse", "Offbeat", "3-3-2", "5 in 16", "Pluck", "Rise", "Wave", "Random"];
function height(i) {                     // the same rules as ready() in dsp.genexpr
  var q = i % 4, o = i % 8, since = o < 3 ? o : o < 6 ? o - 3 : o - 6, r;
  switch (P.pattern) {
    case 0: return P["s" + (i + 1)] / 100;
    case 1: return i % 2 ? 0.1 : 1;
    case 2: return q === 2 ? 1 : q === 3 ? 0.55 : 0.1;
    case 3: return since < 1 ? 1 : since < 2 ? 0.45 : 0.1;
    case 4: return i * 5 % 16 < 5 ? 1 : 0.12;
    case 5: return 1 - q * 0.3;
    case 6: return o / 7;
    case 7: return 0.5 - 0.5 * Math.cos(2 * Math.PI * i / 16);
  }
  r = Math.abs(Math.sin((i + 1) * 12.7 + P.seed * 41.3)) * 917.3; return r - Math.floor(r);
}
function draw(w, h) {
  var n = P.count, x0 = 12, step = (w - 24) / n, top = 40, base = h - 38, tall = base - top, i, x, line = [], at = M.place === undefined ? -1 : Math.floor(M.place);
  label("Steps M", 12, 24, 18); label(NAMES[P.pattern], w - 12, 24, 18, 1);
  for (i = 0; i < n; i++) {
    x = x0 + i * step;
    var v = 1 - P.depth / 100 * (1 - height(i)), open = 1 - P.filter / 100 * (1 - height((i + n * 8 - P.filter_late) % n)), pan = P.sides / 100 * (2 * height((i + n * 8 - P.pan_late) % n) - 1), wide = (step - 2) * P.hold / 100;
    bar(x, top, step - 2, tall, 0.1);
    bar(x, base - Math.max(2, tall * v), Math.max(1.5, wide), Math.max(2, tall * v), i === at ? 1 : 0.62);
    line.push(base - 2 - (tall - 2) * open);
    bar(x + step / 2 - 1.5, base + 5, 1, 13, 0.2);
    dot(x + step / 2 - 1 + pan * (step / 2 - 2), base + 11.5, 2, i === at ? 1 : 0.7);
  }
  if (P.filter > 0) for (i = 0; i < n; i++) {
    colour(T.field); mgraphics.rectangle(x0 + i * step, line[i] - 1.5, step - 2, 5); mgraphics.fill();
    bar(x0 + i * step, line[i], step - 2, 2, 1);
  }
  label(!P.follow_live ? P.manual_bpm + " BPM" : M.locked ? "on Live's beat" : P.clock ? "tempo only" : "at Live's tempo", 12, h - 6, 10, 0, 0.85);
  label(n + " x " + RATE[P.note], w - 12, h - 6, 10, 1, 0.85);
}
