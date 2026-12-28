// Openata Transient Shaper Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"attack": 6, "sustain": -4, "hit_ms": 20, "focus": 0, "split": 250, "ceiling": 0, "level": 0, "dry_wet": 100, "tail": 400, "listen": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [1.0, 0.4078, 0.1137], "hi": [1.0, 0.5961, 0.3961], "lo": [0.8902, 0.3725, 0.1137], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Transient Shaper Lite", CANVAS = false;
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
// One drum hit as an envelope: the filled shape is what comes out, the line is what went in. The same rules as in dsp.genexpr run here on a made-up hit.
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 40, base = h - 34, tall = base - top, n = 240, i, x, ms = 1.25, a = [[x0, base]], b = [];
  var quick = 0.001, slow = 0.001, held = 0.001, sway, y;
  function db(v) { return 20 * Math.log(v) / Math.LN10; }
  function height(v) { return base - tall * Math.max(0, Math.min(1, (db(Math.max(v, 1e-5)) + 34) / 42)); }
  function glide(from, to, t) { return to + (from - to) * Math.exp(-ms / t); }
  label("Snap M", 12, 24, 18);
  label(P.listen ? ["", "Hit only", "Body only"][P.listen] : (P.attack >= 0 ? "+" : "") + P.attack.toFixed(0) + " / " + (P.sustain >= 0 ? "+" : "") + P.sustain.toFixed(0), w - 12, 24, 18, 1);
  for (i = 0; i <= n; i++) {
    var t = i * ms - 18, v = t < 0 ? 0.001 : 0.5 * Math.exp(-t / 60) + 0.12 * Math.exp(-t / 160);
    quick = glide(quick, v, v > quick ? 0.3 : 50); slow = glide(slow, quick, quick > slow ? P.hit_ms : 50); held = glide(held, quick, quick > held ? 0.01 : P.tail);
    var hit = Math.max(0, Math.min(1, (db(quick / slow) - 1) / 7)), fall = Math.max(0, Math.min(1, (db(held / quick) - 1) / 11)), out = v;
    if (P.listen === 1) out = v * hit; else if (P.listen === 2) out = v * (1 - hit);
    else { out = v * Math.pow(10, (P.attack * hit + P.sustain * fall) / 20); y = Math.pow(10, P.ceiling / 20); if (P.ceiling < 0) out = Math.min(out, y); out = v + (out - v) * P.dry_wet / 100; }
    // Time is stretched at the start, where the hit is.
    x = t < 0 ? x0 + 14 * i * ms / 18 : x0 + 14 + (x1 - x0 - 14) * Math.pow(t / (n * ms - 18), 0.55);
    a.push([x, height(out)]); b.push([x, height(v)]);
  }
  a.push([x1, base]);
  area(a, 0.88);
  // The input: ink on the field, field colour on the shape.
  colour(T.field); mgraphics.set_line_width(4); for (i = 0; i <= n; i++) i ? mgraphics.line_to(b[i][0], b[i][1]) : mgraphics.move_to(b[i][0], b[i][1]); mgraphics.stroke();
  path(b, 1.5, 1);
  bar(x0, base, x1 - x0, 1, 0.8);
  var half = (x1 - x0 - 8) / 2, hot = Math.min(1, M.hit || 0), rest = Math.min(1, M.body || 0);
  bar(x0, h - 26, half, 5, 0.16); bar(x0, h - 26, half * hot, 5, 1); bar(x0 + half + 8, h - 26, half, 5, 0.16); bar(x0 + half + 8, h - 26, half * rest, 5, 1);
  label("hit", x0, h - 8, 10, 0, 0.85); label("dying away", x0 + half + 8, h - 8, 10, 0, 0.85);
}
