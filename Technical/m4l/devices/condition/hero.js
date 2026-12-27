// Above: the turns of the cycle. Filled ones play, the bar under one marks the turn that runs now.
// Below: what will really happen to the next 12 notes of the pitch played last, worked out from Seed. Tall is played, low or short
// is what Skipped makes of a note, and split columns are rolls.
function draw(w, h) {
  var c = V.cycle || [-1, 1], a = V.ahead || [], n = c.length - 1, i, k, x, y, base = h - 24, tall = 56, wide = (w - 19) / 12, plays, hits, s = P.shape / 100, v;
  label(NAME, 11, 23, 18);
  if (n < 2) label("plays on every turn", 11, 45, 10);
  else for (i = 0; i < n; i++) {
    x = 11 + i * 18.4; y = 34;
    if (c[1 + i]) bar(x, y, 15, 15, 1); else { ink(0.7); mgraphics.set_line_width(1.4); mgraphics.rectangle(x + 0.7, y + 0.7, 13.6, 13.6); mgraphics.stroke(); }
    if (i === c[0]) bar(x, y + 18, 15, 3, 1);
  }
  bar(11, base, w - 22, 1, 0.4);
  for (i = 0; i < a.length / 2; i++) {
    x = 11 + i * wide; plays = a[2 * i]; hits = a[2 * i + 1];
    if (plays) for (k = 0; k < hits; k++) {
      v = hits < 2 ? 1 : 1 - 0.8 * (s < 0 ? -s * k / (hits - 1) : s * (1 - k / (hits - 1)));
      bar(x + k * (wide - 3) / hits, base - tall * v, Math.max(0.8, (wide - 3) / hits - (hits > 1 ? 0.8 : 0)), tall * v, 1);
    }
    else if (P.other === 1) bar(x, base - tall / 3, wide - 3, tall / 3, 0.55);
    else if (P.other) label(P.other === 2 ? "+" : "-", x + wide / 2 - 1.5, base - (P.other === 2 ? 34 : 6), 12, 0.5);
    else dot(x + wide / 2 - 1.5, base - 5, 1.6, 0.7);
  }
  label("next 12 notes", 11, h - 9, 10);
}
