// The echoes of the last note: time runs to the right, height is pitch, size is velocity. The first dot is the note itself.
function draw(w, h) {
  var t = V.trail || [60], n = (t.length - 1) / 3, i, x, y, high = 0, low = 0, end = 1, left = 20, right = w - 16, top = 42, floor = h - 32, span, line = [], r;
  label(NAME, 11, 23, 18);
  for (i = 0; i < n; i++) { end = Math.max(end, t[1 + 3 * i]); high = Math.max(high, t[2 + 3 * i]); low = Math.min(low, t[2 + 3 * i]); }
  span = Math.max(12, high - low); i = (high + low) / 2; high = i + span / 2; low = i - span / 2;
  function up(p) { return floor - (p - low) / span * (floor - top); }
  bar(11, up(0) - 0.5, w - 22, 1, 0.35);
  line.push([left, up(0), P.dry ? 0.8 : 0]);
  for (i = 0; i < n; i++) line.push([left + t[1 + 3 * i] / end * (right - left), up(t[2 + 3 * i]), t[3 + 3 * i]]);
  if (line.length > 1) path(line, 1.4, 0.45);
  for (i = 0; i < line.length; i++) {
    x = line[i][0]; y = line[i][1]; r = 2 + 5.5 * Math.sqrt(line[i][2]);
    bar(x - 0.5, y, 1, floor + 6 - y, 0.3);
    if (i || P.dry) dot(x, y, i ? r * 0.8 : r, 1); else ring(x, y, 5, 1.6, 1);
  }
  label(n ? n + (n > 1 ? " echoes in " : " echo in ") + (end >= 1000 ? (end / 1000).toFixed(1) + " s" : Math.round(end) + " ms") : "no echoes", 11, h - 8, 10);
}
