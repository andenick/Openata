// Openata Bass Synth Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"electronic": 0, "hiphop": 0, "ambient": 0, "songs": 0, "bands": 0, "cutoff": 260, "resonance": 76, "env_mod": 52, "decay": 420, "accent": 65, "glide": 65, "form": 0, "drive": 8, "slide_by": 0, "priority": 0, "tune": 0, "fall": 35, "level": 0, "press_to": 2, "press_amt": 50, "press_curve": 0, "slide_to": 3, "slide_amt": 100, "slide_curve": 0, "side_to": 1, "side_amt": 100, "strip_to": 1, "strip_amt": 100, "wheel_to": 4, "wheel_amt": 60};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.8353, 0.9686, 0.5569], "hi": [0.8863, 0.9804, 0.698], "lo": [0.7451, 0.8667, 0.502], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Bass Synth Lite", CANVAS = false;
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
// The filter as each note moves it: closed at rest, opened by a note, further by one accent and by several in a row.
// Drawn from the ladder's own equation. The finger on the key that sounds moves the curves: Cutoff and Resonance. What else it does is written on the left.
// At the bottom where finger, strip and wheel are.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var LOW = 30, HIGH = 12000;
function gain(hz, fc, k) {
  // H = 2 / (a^4 - 4 a^2 + 2 + 2 k) with a = 2 + jw and the ring at w = sqrt(2).
  var v = Math.SQRT2 * hz / fc, re = 4 - v * v, im = 4 * v, r4 = re * re - im * im - 4 * re + 2 + 2 * k, i4 = 2 * re * im - 4 * im;
  return 20 * Math.log(2 * (1 + 0.3 * k) / Math.sqrt(r4 * r4 + i4 * i4)) / Math.LN10;
}
/** Five scales: how far the finger presses, has slid from where it landed and leans to the side, and where the strip and the wheel are. */
function hand(left, y, wide) {
  var f = V.hand || [0, 0, 0, 0], names = ["press", "slide", "side", "strip", "wheel"], room = (wide + 6) / 5, long = room - 6, i, v, x;
  for (i = 0; i < 5; i++) {
    x = left + room * i; v = Math.max(-1, Math.min(1, i < 4 ? f[i] : (V.wheel || [0])[0]));
    label(names[i], x + long / 2, y - 4, 10, 0.5, 0.85);
    bar(x, y, long, 4, 0.25);
    if (i === 0 || i === 4) bar(x, y, long * v, 4, 1); else bar(x + long / 2 + Math.min(v, 0) * long / 2 - 1, y, Math.abs(v) * long / 2 + 2, 4, 1);
  }
}
function draw(w, h) {
  // Key, Cutoff, Resonance and Drive, then bend, Decay and Shake, as logic.js reports them.
  var n = V.finger || [-1, 0, 0, 0], m = V.more || [0, 0, 0, 0], ring = n[2] * (2 - Math.abs(n[2])), base = P.cutoff * Math.pow(2, 4 * n[1] + 0.5 * Math.min(ring, 0));
  var left = 12, wide = w - 24, top = 50, low = h - 40, own = P.resonance / 100, k = 16.6 * (ring > 0 ? own + ring * (1 - own) : own * (1 + ring)), i;
  var open = Math.min(base * Math.pow(2, P.env_mod / 20), 17000), hard = Math.min(open * Math.pow(2, 0.0102 * P.accent), 17000), row = Math.min(open * Math.pow(2, 0.024 * P.accent), 17000);
  function y(db) { return Math.min(low, Math.max(top, low - (db + 42) / 62 * (low - top))); }
  function line(fc) { var p = []; for (var i = 0; i <= 150; i++) p.push([left + wide * i / 150, y(gain(LOW * Math.pow(HIGH / LOW, i / 150), fc, k))]); return p; }
  function x(hz) { return left + wide * Math.log(hz / LOW) / Math.log(HIGH / LOW); }
  var rest = line(base), note = line(open), swept = note.slice();
  for (i = rest.length - 1; i >= 0; i--) swept.push([rest[i][0], Math.max(rest[i][1], note[i][1])]);
  area(swept, 0.2);
  if (P.accent > 1) { path(line(hard), 1.2, 0.6); path(line(row), 1.2, 0.35); }
  path(rest, 1.4, 0.75);
  path(note, 2.8, 1);
  bar(left, low, wide, 0.8, 0.5);
  var marks = [100, 1000, 10000];
  for (i = 0; i < 3; i++) { bar(x(marks[i]) - 0.5, low, 1, 3, 0.7); label(["100", "1k", "10k"][i], x(marks[i]) + (i < 2 ? 3 : -3), low - 3, 10, i < 2 ? 0 : 1, 0.85); }
  // The pitch that sounds, with Tune and bend, to the cent.
  var heard = n[0] + P.tune + m[0], nearest = Math.round(heard), off = Math.round(100 * (heard - nearest));
  label(n[0] < 0 ? (P.form < 1 ? "Saw" : P.form > 99 ? "Square" : "Saw + Square") : NOTES[(nearest + 120) % 12] + (Math.floor(nearest / 12) - 2) + (off ? (off > 0 ? " +" : " ") + off + " ct" : ""), 12, 24, 18);
  label(open < 1000 ? open.toFixed(0) + " Hz" : (open / 1000).toFixed(1) + " kHz", w - 12, 24, 18, 1);
  label("note opens to", w - 12, 37, 10, 1, 0.85);
  var does = [], decay = P.decay * Math.pow(2, 3 * m[1]);
  if (n[3]) does.push("drive " + Math.max(0, P.drive + 24 * n[3]).toFixed(0) + " dB");
  if (m[1]) does.push("closes in " + (decay < 1000 ? decay.toFixed(0) + " ms" : (decay / 1000).toFixed(1) + " s"));
  if (m[2]) does.push("shake " + (100 * m[2]).toFixed(0) + " %");
  label(does.length ? does.slice(0, 2).join(", ") : ["soft slides, hard accents", "overlap slides, hard accents", "soft or overlap slides", "hard accents, no slides"][P.slide_by], 12, 37, 10, 0, 0.85);
  hand(left, h - 14, wide);
}
