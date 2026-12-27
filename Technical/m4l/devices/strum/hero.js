// Lines are the notes of the chord, dots the moments the pick reaches them, dot size is loudness. In Pattern the row below is the hand.
function draw(w, h) {
  var s = V.stroke || demo(), up = s[0], n = Math.max(1, s[1]), rhythm = P.play === 1, top = 38, foot = rhythm ? h - 34 : h - 14, i, pick = [], last = 0;
  for (i = 2; i + 2 < s.length; i += 3) last = Math.max(last, s[i + 1]);
  label(up ? "Up" : "Down", 12, 24, 18);
  label(Math.round(last) + " ms", w - 12, 24, 18, 1);
  var far = Math.max(60, last), left = 16, wide = w - 32, gap = n > 1 ? Math.min(20, (foot - top) / (n - 1)) : 0, y0 = (top + foot + gap * (n - 1)) / 2;
  for (i = 0; i < n; i++) bar(8, y0 - i * gap - 0.5, w - 16, 1, 0.35);
  for (i = 2; i + 2 < s.length; i += 3) pick.push([left + s[i + 1] / far * wide, y0 - s[i] * gap, s[i + 2]]);
  if (pick.length > 1) path(pick, 1.5, 0.6);
  for (i = 0; i < pick.length; i++) dot(pick[i][0], pick[i][1], 1.5 + pick[i][2] / 127 * 5.5, 1);
  if (rhythm) hand(w, h - 16);
}
function hand(w, y) {
  var i, x, step = (w - 20) / 8, at = V.step ? V.step[0] : -1;
  for (i = 0; i < 8; i++) {
    x = 10 + (i + 0.5) * step;
    var up = P.way === 1 ? 0 : P.way === 2 ? 1 : i % 2, on = ((i - P.shift + 8) % 8) * P.strokes % 8 < P.strokes, s = up ? -1 : 1;
    if (on) area([[x - 5, y - 4 * s], [x + 5, y - 4 * s], [x, y + 5 * s]], 1); else bar(x - 1.5, y - 1.5, 3, 3, 0.6);
    if (i === at) bar(x - 6, y + 8, 12, 2, 1);
  }
}
// Before the first chord: how the controls would strum six strings.
function demo() {
  var l = [P.way === 2 ? 1 : 0, 6], i, x;
  for (i = 0; i < 6; i++) { x = i / 5; l.push(l[0] ? 5 - i : i, P.sweep * Math.pow(x, Math.pow(2, -P.curve / 50)), 105 * (1 - Math.abs(P.fade) / 100 * 0.7 * (P.fade < 0 ? x : 1 - x))); }
  return l;
}
