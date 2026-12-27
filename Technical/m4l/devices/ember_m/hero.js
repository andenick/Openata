// Left: the curve, with the part the sound reaches drawn bold. Right: the harmonics it makes from one tone, 60 dB from top to bottom.
var NAMES = ["Soft", "Tape", "Tube", "Clip", "Fold"];
function bend(x) {
  if (P.character === 1) return x / Math.sqrt(1 + x * x);
  if (P.character === 3) return Math.max(-1, Math.min(1, x));
  if (P.character === 4) return Math.sin(x);
  var e = Math.exp(2 * Math.max(-20, Math.min(20, x)));
  return (e - 1) / (e + 1);
}
function draw(w, h) {
  var k = Math.max(0.001, Math.pow(10, P.drive / 20) - 1), b = (P.bias / 100 + (P.character === 2 ? 0.45 : 0)) * Math.min(1, k);
  // Without sound the display assumes a peak of -12 dB.
  var reach = Math.min(12, Math.max(0.15, M.push > 0.02 ? M.push : k * 0.25)), i, n, x, s = 84, x0 = 12, y0 = 42, span = Math.max(3, reach * 1.25);
  label("Ember M", 12, 24, 18); label(NAMES[P.character], w - 12, 24, 18, 1);
  bar(x0, y0 + s / 2, s, 1, 0.35); bar(x0 + s / 2, y0, 1, s, 0.35);
  function at(v) { return [x0 + s / 2 * (1 + v / span), y0 + s / 2 * (1 - 0.92 * bend(v + b))]; }
  var all = [], used = [];
  for (i = -48; i <= 48; i++) all.push(at(i / 48 * span));
  for (i = -32; i <= 32; i++) used.push(at(i / 32 * reach));
  path(all, 1.5, 0.5); path(used, 5, 1);
  // Harmonics of a sine that reaches that far.
  var h0 = x0 + s + 18, step = (w - 12 - h0) / 9, wave = [], first = 1;
  for (i = 0; i < 64; i++) wave.push(bend(reach * Math.sin(2 * Math.PI * i / 64) + b));
  for (n = 1; n <= 9; n++) {
    var re = 0, im = 0, a;
    for (i = 0; i < 64; i++) { re += wave[i] * Math.cos(2 * Math.PI * n * i / 64); im += wave[i] * Math.sin(2 * Math.PI * n * i / 64); }
    a = Math.sqrt(re * re + im * im); if (n === 1) first = Math.max(a, 1e-9);
    x = Math.max(0, Math.min(1, 1 + 20 * Math.log(Math.max(a / first, 1e-6)) / Math.LN10 / 60));
    bar(h0 + (n - 1) * step, y0 + s + 1, step - 3, 2, 0.35);
    if (x > 0) bar(h0 + (n - 1) * step, y0 + s - s * x, step - 3, s * x, n % 2 ? 1 : 0.62);
    if (n % 2) label(n, h0 + (n - 1) * step + (step - 3) / 2, y0 + s + 14, 10, 0.5, 0.85);
  }
  label("harmonics", w - 12, h - 6, 10, 1, 0.85);
  label("match " + ((M.match || 0) >= 0 ? "+" : "-") + Math.abs(M.match || 0).toFixed(1) + " dB", 12, h - 6, 10, 0, 0.85);
}
