// What passes at each pitch, from 40 Hz to 16 kHz: the left side as a filled shape, the right side as a line. The notches move as you listen.
var NAMES = ["Rise", "Fall", "Sweep"];
function gain(hz, side) {                // the size of (1 + T) / (1 - fb T), scaled as in dsp.genexpr
  var turn = (M.turn || 0) + side * P.spread / 200, wave = Math.sin(2 * Math.PI * turn), fb = P.feedback / 100;
  var middle = M.middle === undefined ? Math.log(P.centre) / Math.LN2 : M.middle - (P.motion === 2 ? P.sweep * Math.sin(2 * Math.PI * (M.turn || 0)) : 0);
  if (P.motion === 2) middle += P.sweep * wave;
  var t = -4 * P.notches * Math.atan(hz / Math.pow(2, middle)) + (P.motion === 2 ? 0 : (P.motion ? -1 : 1) * 2 * Math.PI * turn);
  var c = Math.cos(t), s = Math.sin(t), m = P.dry_wet / 100;
  var wet = Math.sqrt(0.5 * (1 - fb) * ((1 + c) * (1 + c) + s * s) / ((1 - fb * c) * (1 - fb * c) + fb * fb * s * s));
  return 1 - m + m * wet;
}
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 42, base = h - 26, tall = base - top, i, hz, y, a = [[x0, base]], b = [], n = 180;
  label("Spiral M", 12, 24, 18); label(NAMES[P.motion], w - 12, 24, 18, 1);
  function height(v) { return Math.max(0, Math.min(1, (20 * Math.log(Math.max(v, 1e-4)) / Math.LN10 + 30) / 38)); }
  for (i = 0; i <= n; i++) {
    hz = 40 * Math.pow(400, i / n); y = x0 + (x1 - x0) * i / n;
    a.push([y, base - tall * height(gain(hz, 0))]); b.push([y, base - tall * height(gain(hz, 1))]);
  }
  a.push([x1, base]);
  area(a, 0.82);
  if (P.spread > 1) { colour(T.field, 1); mgraphics.set_line_width(3.5); for (i = 0; i <= n; i++) i ? mgraphics.line_to(b[i][0], b[i][1]) : mgraphics.move_to(b[i][0], b[i][1]); mgraphics.stroke(); path(b, 1.5, 0.9); }
  // An arrow shows which way the notches go.
  if (P.motion < 2) { var tip = P.motion ? x0 + 4 : x1 - 4, d = P.motion ? 7 : -7; bar(x0 + 4, top - 2, x1 - x0 - 8, 1, 0.5); area([[tip, top - 1.5], [tip + d, top - 5], [tip + d, top + 2]], 1); }
  bar(x0, base, x1 - x0, 1, 1);
  for (i = 0; i < 3; i++) { hz = [100, 1000, 10000][i]; y = x0 + (x1 - x0) * Math.log(hz / 40) / Math.log(400); bar(y - 0.5, base, 1, 4, 0.8); label(["100", "1k", "10k"][i], y, h - 8, 10, 0.5, 0.85); }
}
