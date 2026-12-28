function draw(w, h) {
  if (P.mode !== 5) return classic(w, h);
  var v = V.pads || [], i, j, x, y, active;
  label("Effect pads", 10, 19, 15);
  label(P.first + " - " + (P.first + 15), w - 10, 18, 11, 1);
  for (i = 0; i < 16; i++) {
    j = i * 5;
    x = 9 + 49 * (i % 4);
    y = 26 + 23 * (3 - Math.floor(i / 4));
    active = v[j + 2];
    bar(x, y, 46, 20, P.pad === i + 1 ? 0.24 : 0.08);
    label(i + 1, x + 4, y + 13, 11);
    dot(x + 25, y + 7, 2.5, v[j] ? 1 : 0.15);
    dot(x + 35, y + 7, 2.5, v[j + 1] ? 1 : 0.15);
    if (active) {
      bar(x + 2, y + 17, 42 * v[j + 3], 2);
      dot(x + 23 + v[j + 4] * 18, y + 13, 1.7);
      if (active === 2) ring(x + 25, y + 7, 4.5, 1.5);
    }
  }
  label("Pad " + P.pad + (P.axis ? "   Slide" : "   Press"), 10, 131, 11);
  label((V.target || ["Choose Map"])[0], 10, 146, 11);
}
