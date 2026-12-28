// Openata Drum Kit Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.
var P = {"tune": 0, "kit": 0, "ring": 100, "snap": 50, "material": 30, "tone": 0, "drive": 6, "room": 16, "drum": 0, "level": -5, "touch": 75, "human": 30, "press": 50, "press_to": 0, "move": 40, "move_to": 0, "punch": 50, "wires": 55, "wood": 30, "hands": 40, "drop": 40, "metal": 60, "ping": 40, "body": 0, "kick_tune": 0, "snare_tune": 0, "rim_tune": 0, "clap_tune": 0, "tom_tune": 0, "hat_tune": 0, "cym_tune": 0, "perc_tune": 0, "kick_ring": 100, "snare_ring": 100, "rim_ring": 100, "clap_ring": 100, "tom_ring": 100, "hat_ring": 100, "cym_ring": 100, "perc_ring": 100, "kick_level": 0, "snare_level": 0, "rim_level": 0, "clap_level": 0, "tom_level": 0, "hat_level": 0, "cym_level": 0, "perc_level": 0, "size": 35, "width": 60, "open_ring": 100, "keys": 0};
function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }
var T = {"field": [0.949, 0.6667, 0.3725], "hi": [0.9647, 0.7725, 0.5725], "lo": [0.8431, 0.6, 0.3412], "ink": [0.0706, 0.1098, 0.102], "paper": [0.9569, 0.9686, 0.9608]};
var NAME = "Openata Drum Kit Lite", CANVAS = false;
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
// The kit as eight small sonograms on one pitch scale and one time scale, drawn with the pitches and decay times of the voice.
// Below each stands the name of the number that shapes this drum alone; the table under the picture continues the columns.
var DRUMS = ["Kick", "Snare", "Rim", "Clap", "Toms", "Hats", "Cymbals", "Perc"], TRAIT = ["Punch", "Wires", "Wood", "Hands", "Drop", "Metal", "Ping", "Body"];
var IDS = ["kick", "snare", "rim", "clap", "tom", "hat", "cym", "perc"], ALONE = [-1, 0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 7, 7];
var LONGEST = 2000, LEFT = 44, WIDE = 52;
/** What sounds in a drum: sines [Hz, level, ms, fall, ms of the fall] and noise [from Hz, to Hz, level, ms, start]. */
function parts(i) {
  var skin = Math.min(P.material / 50, 1), steel = Math.max(P.material / 50 - 1, 0), snap = P.snap / 100, sines = [], noise = [], k, m, gap;
  function skins(hz, high, amps, times, fall, sink) { for (k = 0; k < amps.length; k++) sines.push([hz * high[k], amps[k], times[k], fall, sink]); if (steel > 0) sines.push([hz * 2.71, 0.6 * steel, times[1], fall, sink], [hz * 4.42, 0.3 * steel, times[1], fall, sink]); }
  if (i === 0) { skins(47, [1, 1.593, 2.136], [1, 0.3 * skin, 0.3 * skin], [490, 115, 115], 0.065 * P.punch, 9); noise.push([900, 6000, 0.7 * snap, 12, 0]); }
  if (i === 1) { skins(182, [1, 1.78, 2.42], [0.85, 0.45, 0.36 * skin], [195, 120, 120], 0.6, 10); noise.push([1500, 11000, P.wires / 100, 120 + 2 * P.wires, 0], [1500, 14000, snap, 28, 0]); }
  if (i === 2) { m = P.wood / 100; skins(455 * (1 + 0.25 * m), [1, 2.22, 3.67], [0.35 + 0.65 * m, 0.45 * skin, 1 - 0.6 * m], [74, 42, 42], 0, 1); noise.push([1500, 12000, 0.6 * snap, 8, 0]); }
  if (i === 3) { gap = 6 + 0.13 * P.hands; for (k = 0; k < 3; k++) noise.push([900, 9000, 0.9, 20, k * gap]); noise.push([900, 7000, 0.8, 200, 3 * gap]); }
  if (i === 4) for (k = 0; k < 2; k++) skins(k ? 131 * 1.26 : 78, [1, 1.593, 2.136], [1, 0.42 * skin, 0.34 * skin], [580, 175, 175], 0.009 * P.drop + 0.0022 * P.drop, 40);
  if (i === 5) { m = Math.max(0, Math.min(1, P.metal / 100 + 0.8 * (P.material / 100 - 0.25))); noise.push([6500, 16000, 1, 85, 0], [6500, 16000, 0.4, 5.8 * P.open_ring, 0]); for (k = 0; k < 4; k++) sines.push([[5600, 7300, 9400, 12400][k], 0.7 * m, 85, 0, 1]); }
  if (i === 6) { noise.push([2700, 15000, 0.7, 1500, 0]); for (k = 0; k < 4; k++) sines.push([[719, 1181, 2110, 4590][k], 0.1 + 0.006 * P.ping, 1700, 0, 1]); }
  if (i === 7) { m = Math.max(0, Math.min(1, 0.5 + P.body / 100)); k = Math.abs(2 * m - 1); skins(392, [1, 1.5 + (m < 0.5 ? k : 0), 2.4 + (m < 0.5 ? 1.7 * k : 0.3 * k)], [1, 0.4 + (m > 0.5 ? 0.6 * k : 0), 0.25], [310 * (m < 0.5 ? 1 - 0.75 * k : 1 + 0.25 * k), 125 * (m < 0.5 ? 1 - 0.7 * k : 1 + 1.8 * k), 110], 0.15 * (1 - k), 14); noise.push([900, 9000, 0.5 * snap, 8, 0]); }
  return [sines, noise];
}
function loudness(level, ms, t) { return level <= 0.001 ? 0 : Math.max(0, 1 + (20 * Math.log(level) / Math.LN10 - 60 * t / ms) / 60); }
function draw(w, h) {
  var top = 18, low = h - 19, steps = 24, i, j, k, wide = WIDE - 8;
  function y(hz) { return low - Math.max(0, Math.min(1, Math.log(hz / 35) / Math.log(16000 / 35))) * (low - top); }
  label("10k", 8, y(10000) + 3.5, 10, 0, 0.85); label("1k", 8, y(1000) + 3.5, 10, 0, 0.85); label("100", 8, y(100) + 3.5, 10, 0, 0.85); label("0 - 2 s", 8, h - 5, 10, 0, 0.85);
  for (i = 0; i < 8; i++) {
    var x = LEFT + i * WIDE + 4, id = IDS[i], what = parts(i), alone = ALONE[P.drum], fade = P.drum > 0 && alone !== i ? 0.25 : 1;
    var pitch = Math.pow(2, (P.tune + P[id + "_tune"]) / 12), last = P.ring / 100 * P[id + "_ring"] / 100, gain = Math.pow(10, P[id + "_level"] / 20);
    if (P.drum > 0 && alone === i) { colour(T.hi); mgraphics.rectangle_rounded(x - 3, 3, WIDE - 2, h - 6, 5, 5); mgraphics.fill(); }
    [100, 1000, 10000].forEach(function (hz) { bar(x, y(hz) - 0.25, wide, 0.5, 0.25); });
    what[1].forEach(function (n) {
      for (j = 0; j < 2 * steps; j++) {
        var t = LONGEST * Math.pow((j + 0.5) / (2 * steps), 2) - n[4], a = t < -8 ? 0 : loudness(Math.min(n[2] * gain, 1.5), n[3] * last, Math.max(t, 0));
        if (a <= 0) continue;
        var from = y(n[0] * Math.sqrt(pitch)), to = y(Math.min(n[1] * Math.sqrt(pitch), 16000)), middle = (from + to) / 2, half = (from - to) / 2 * Math.min(1, 0.25 + 0.85 * a);
        bar(x + wide * j / (2 * steps), middle - half, 0.55 * wide / (2 * steps), 2 * half, fade * 0.75 * Math.min(1, a));
      }
    });
    what[0].forEach(function (s) {
      var up = [], down = [];
      for (j = 0; j <= steps; j++) {
        var t = LONGEST * Math.pow(j / steps, 2), a = loudness(Math.min(s[1] * gain, 1.5), s[2] * last, t);
        if (a <= 0.02) break;
        var at = y(s[0] * pitch * (1 + s[3] * Math.exp(-t / s[4]))), px = x + wide * j / steps;
        up.push([px, at - 2.6 * a]); down.unshift([px, at + 2.6 * a]);
      }
      if (up.length === 1) bar(x, up[0][1], 1.5, down[0][1] - up[0][1], fade * 0.9);
      if (up.length > 1) area(up.concat(down), fade * 0.9);
    });
    label(DRUMS[i], x, 13, 10, 0, fade < 1 ? 0.7 : 1); label(TRAIT[i], x, h - 5, 10, 0, fade < 1 ? 0.7 : 0.9);
  }
}
