// The written pattern as a climb over rungs. Each rung is a note of the chord; the strong ones are the keys held now, the faint ones
// repeat them higher. The row below shows the accents as they fall in this pass: with another length they wander against the pattern.
var LETTER = "abcdefghijklmnop";
function draw(w, h) {
  var now = V.now || [-1, 0, 0], n = P.length, held = now[2] || 3, i, v, x, y, top = 5, line = [], wide = (w - 24) / n, high = 36, low = h - 34, gap, r = n > 12 ? 3 : 4.2;
  function step(c) { return P["step_" + LETTER.charAt((c + P.shift) % n)]; }
  for (i = 0; i < n; i++) if (step(i) < 9) top = Math.max(top, step(i));
  gap = (low - high) / (top - 1);
  label(NAME, 11, 23, 18);
  if (P.accent_len) label(n + " : " + P.accent_len, w - 12, 23, 14, 1);
  if (now[0] >= 0 && now[0] < n) bar(12 + now[0] * wide, high - 7, wide, h - high - 3, 0.2);
  for (v = 1; v <= top; v++) bar(12, low - (v - 1) * gap - 0.5, w - 24, 1, v <= held ? 0.5 : 0.18);
  for (i = 0; i < n; i++) { v = step(i); x = 12 + (i + 0.5) * wide; if (v && v < 9) line.push([x, low - (v - 1) * gap]); }
  if (line.length > 1) path(line, 1.4, 0.5);
  for (i = 0; i < line.length; i++) dot(line[i][0], line[i][1], r);
  for (i = 0; i < n; i++) {
    x = 12 + (i + 0.5) * wide;
    if (step(i) === 9) for (v = 1; v <= Math.min(held, top); v++) dot(x, low - (v - 1) * gap, r);
    y = P.accent_len && (i + now[1]) % P.accent_len === 0;
    if (y) bar(x - Math.min(5, wide / 2 - 1), h - 20, Math.min(10, wide - 2), 8, 1); else bar(x - 1, h - 17, 2, 2, 0.6);
  }
}
