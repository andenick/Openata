// Echoes over time as standing bars: height is loudness, the side shows left or right. Ducking presses the field's top edge down.
var NAMES = ["", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1"];
var BEATS = [0, 0.125, 1 / 6, 0.25, 0.375, 1 / 3, 0.5, 0.75, 2 / 3, 1, 1.5, 2, 4];
function draw(w, h) {
  var ms = P.sync ? BEATS[P.sync] * 500 : P.time, mid = h * 0.56, half = h * 0.27, k, x, a, up, down;
  // About two seconds fit the width, on a scale that keeps short times readable.
  var step = Math.max(5, 10 + 58 * Math.sqrt(ms / 2000)), fb = P.feedback / 100, side = P.bounce / 100;
  label("Ebb", 12, 24, 18);
  label(P.sync ? NAMES[P.sync] : Math.round(P.time) + " ms", w - 12, 24, 18, 1);
  bar(12, mid - 0.5, w - 24, 1, 0.35);
  bar(14, mid - half, 4, 2 * half, 1);
  for (k = 1, a = 1; k < 60; k++, a *= fb) {
    x = 16 + k * step;
    if (x > w - 14 || a < 0.02) break;
    var tall = half * Math.min(1, Math.sqrt(a)), sway = P.wobble / 100 * 3 * Math.sin(k * 1.9);
    up = k % 2 ? 1 : 1 - side; down = k % 2 ? 1 - side : 1;
    var strength = 0.35 + 0.65 * Math.min(1, (P.high_cut / 20000) * 2.2) / (1 + k * 0.12), thick = 3 + P.drive / 100 * 3;
    bar(x - thick / 2 + sway, mid - tall * up, thick, tall * up, strength);
    bar(x - thick / 2 + sway, mid, thick, tall * down, strength);
  }
  var press = Math.min(1, (M.duck || 0) / 36), level = Math.min(1, M.echo || 0);
  bar(12, h - 22, w - 24, 6, 0.16);
  bar(12, h - 22, (w - 24) * Math.sqrt(level), 6, 1);
  if (press > 0.01) bar(w - 12 - (w - 24) * press, h - 30, (w - 24) * press, 4, 0.6);
  label("echo level", 12, h - 5, 10, 0, 0.8);
  label(press > 0.01 ? "ducking " + (M.duck).toFixed(0) + " dB" : "duck " + P.duck.toFixed(0) + " dB", w - 12, h - 5, 10, 1, 0.8);
}
