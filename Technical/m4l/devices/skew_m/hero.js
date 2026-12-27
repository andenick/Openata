// Partials of a low note on a log ruler, low at the bottom. Every step to the right is one repeat: all partials move by the
// same number of hertz, so low ones run away from high ones. Lines thin out with Feedback and stop where the cuts take over.
var BEATS = [0, 0.125, 1 / 6, 0.25, 0.375, 1 / 3, 0.5, 0.75, 2 / 3, 1, 1.5, 2, 4], NAMES = ["", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1"];
var PARTIALS = [110, 220, 440, 880, 1650, 3080, 5500];
var TURNS = ["", "4 bars", "2 bars", "1/1", "1/2", "1/4", "1/8", "1/16"];
function draw(w, h) {
  var left = 14, right = w - 12, top = 36, bottom = h - 34, k, n, side;
  var hz = P.beat ? 2 / Math.pow(2, 5 - P.beat) : P.shift, fb = P.feedback / 100, ms = P.sync ? BEATS[P.sync] * 500 : P.time;
  function y(f) { return bottom - (bottom - top) * Math.log(f / 50) / Math.log(200); }
  label("Skew", 12, 24, 18);
  label(P.beat ? TURNS[P.beat] : (hz < 10 ? hz.toFixed(1) : hz.toFixed(0)) + " Hz", w - 12, 24, 18, 1);
  // Ruler: 100 Hz, 1 kHz, 10 kHz.
  for (k = 100; k <= 10000; k *= 10) bar(left, y(k), right - left, 1, 0.16);
  // Repeats: closer together when the time is short.
  var step = 7 + 26 * Math.sqrt(ms / 1500), ways = [[1], [-1], [1, -1], [1, -1]][P.direction];
  // Small shifts are drawn larger than life, or they would look like nothing.
  var seen = 60 * Math.pow(hz / 60, 0.55);
  for (side = 0; side < ways.length; side++) for (n = 1; n <= 7; n++) {
    var f0 = PARTIALS[n - 1], last = [left, y(f0)], a = 1;
    for (k = 1; k < 40; k++) {
      var f = Math.abs(f0 + ways[side] * seen * k), x = left + k * step, cut = 1 / Math.sqrt(1 + Math.pow(f / P.high_cut, 2) * k) / Math.sqrt(1 + Math.pow(P.low_cut / Math.max(f, 1), 2) * k), at = a * cut;
      if (x > right || at < 0.04 || f < 50 || f > 10000) break;
      path([last, [x, y(f)]], 0.6 + 2.2 * at / Math.sqrt(n), 0.25 + 0.7 * at); dot(x, y(f), 0.7 + 2.1 * at / Math.sqrt(n), 0.3 + 0.7 * at);
      last = [x, y(f)]; a *= fb;
    }
    if (!side) dot(left, y(f0), 2.6 / Math.sqrt(n) + 0.8, 1);
  }
  var press = Math.min(1, (M.duck || 0) / 36);
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.echo || 0)), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 29, (w - 24) * press, 4, 0.6);
  label("echo level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + M.duck.toFixed(0) + " dB" : P.sync ? NAMES[P.sync] : Math.round(P.time) + " ms", w - 12, h - 5, 10, 1, 0.8);
}
