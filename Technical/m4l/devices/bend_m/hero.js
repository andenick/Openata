// Left: how the phase of line A runs, bent, against the straight line of a sine. Right: the two lines mixed, at the start of a note
// (bold) and where it settles. Both follow the finger on the latest note.
var NAMES = ["Saw", "Square", "Pulse", "Reso Saw", "Reso Tri", "Reso Wide"];
var peak = 14;
function reach(m) { return 1 + m * (peak - 1); }
function part(x) { return Math.max(0, Math.min(1, x)); }
function phase(p, s, m) {
  var k = Math.max(0.5 * (1 - m), 0.02), h = 2 * p;
  if (s === 0) return p < k ? 0.5 * p / k : 0.5 + 0.5 * (p - k) / (1 - k);
  if (s === 1) return 0.5 * (Math.floor(h) + Math.min(0.5 * (h - Math.floor(h)) / k, 1));
  if (s === 2) return Math.min(0.5 * p / Math.max(k, 0.04), 1);
  return p * reach(m);
}
function wave(p, s, m) {
  p -= Math.floor(p);
  var c = Math.cos(2 * Math.PI * phase(p, s, m)), k = Math.max(0.5 * (1 - m), 0.02);
  if (s < 3) return s === 1 ? -0.8 * c : s === 2 ? 1 - 2 * Math.max(k, 0.04) - c : -c;
  return 1.25 * ((s === 3 ? 1 - p : s === 4 ? 1 - Math.abs(2 * p - 1) : Math.min(2 - 2 * p, 1)) * (1 - c) - (s === 5 ? 0.75 : 0.5));
}
function draw(w, h) {
  var top = 48, low = h - 24, size = low - top, left = 12, x0 = left + size + 14, wide = w - 12 - x0, mid = (top + low) / 2, i, p;
  var f = V.finger || [0, 0, 0, 0], bend = P.warp / 100 + f[0], rest = part(bend), start = part(bend + P.sweep / 100), turn = part(P.balance / 100 + f[3]) * Math.PI / 2, wet = part(P.ring / 100 + f[2]) * Math.PI / 2;
  var a = Math.cos(turn), b = Math.sin(turn);
  peak = Math.max(1, Math.min(64, P.peak * Math.pow(2, 2 * f[1])));
  // The lines drift against each other; the picture shows them in step, with the interval but without the detune.
  var ratio = Math.pow(2, P.interval / 12);
  function mix(p, m) { var u = wave(p, P.shape_a, m), v = wave(p * ratio, P.shape_b, m); return Math.max(-1, Math.min(1, ((a * u + b * v) * Math.cos(wet) + u * v * Math.sin(wet)) / 1.9)); }
  bar(left, top, size, size, 0.1);
  path([[left, low], [left + size, top]], 1, 0.4);
  var curve = [], q, last = 0;
  for (i = 0; i <= 200; i++) {
    p = i / 200; q = phase(p, P.shape_a, start); q -= P.shape_a < 3 ? 0 : Math.floor(q);
    if (P.shape_a > 2 && q < last - 0.3) { path(curve, 2.4, 1); curve = []; }
    curve.push([left + p * size, low - q * size]); last = q;
  }
  path(curve, 2.4, 1);
  var faint = [], bold = [];
  for (i = 0; i <= 320; i++) { p = i / 160; faint.push([x0 + wide * i / 320, mid - size / 2 * mix(p, rest)]); bold.push([x0 + wide * i / 320, mid - size / 2 * mix(p, start)]); }
  bar(x0, mid - 0.4, wide, 0.8, 0.35);
  path(faint, 1.4, 0.5);
  path(bold, 2.4, 1);
  label("Phase", 12, 24, 18);
  label(NAMES[P.shape_a] + (wet > Math.PI / 4 ? " x " : " + ") + NAMES[P.shape_b], w - 12, 24, 10, 1, 0.85);
  label("phase of A", left, h - 8, 10, 0, 0.85);
  label("start bold, settled thin", w - 12, h - 8, 10, 1, 0.85);
}
