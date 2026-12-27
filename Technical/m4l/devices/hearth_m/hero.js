// The three ensemble lines over four seconds: how far each is behind, slow swing and fast shimmer together. Left are the registers.
function draw(w, h) {
  var left = 68, wide = w - 80, top = 46, low = h - 24, mid = (top + low) / 2, amp = (low - top) / 2, r = P.stops / 50, i, k, t;
  var bars = [Math.max(0, Math.min(1, 1.5 - r)), 0.65 + 0.35 * (1 - Math.abs(r - 1)), Math.max(0, Math.min(1, r - 0.4))], names = ["16'", "8'", "4'"];
  for (i = 0; i < 3; i++) {
    bar(12 + i * 16, low - (low - top) * bars[i], 11, (low - top) * bars[i] + 1, 0.85);
    label(names[i], 17.5 + i * 16, h - 8, 10, 0.5, 0.85);
  }
  bar(left, low, wide, 0.8, 0.5);
  for (k = 0; k < 3; k++) {
    var line = [], turn = [0, 1, -1][k] * 2 * Math.PI / 3, fast = 7.7 * Math.sqrt(P.speed);
    for (i = 0; i <= 240; i++) {
      t = i / 60;
      line.push([left + wide * i / 240, mid - amp * P.depth / 100 * (0.88 * Math.sin(2 * Math.PI * P.speed * t + turn) + 0.12 * Math.sin(2 * Math.PI * fast * t + turn))]);
    }
    path(line, [2.6, 1.9, 1.9][k], [1, 0.72, 0.5][k]);
  }
  for (i = 0; i <= 4; i += 2) label(i + (i ? " s" : ""), left + wide * i / 4, h - 8, 10, i / 4, 0.85);
  label("Hearth M", 12, 24, 18);
  label("three delay lines", w - 12, 24, 10, 1, 0.85);
}
