// The first seconds of C3: every dot is a drop the voice really plays, at its time and pitch, as large as it is loud, with its tail.
// The band behind is the wind, as wide as it is unfocused and as dark as it is strong.
function next(s) { return (s * 16807) % 2147483647; }
function draw(w, h) {
  var left = 30, wide = w - left - 10, low = h - 24, tall = low - 36, clear = P.focus / 100, i, j, span = P.density > 90 ? 1 : 4;
  function y(oct) { return low - 6 - oct / 5.2 * (tall - 6); }
  var number = (1 + P.seed * 7919 + 60 * 104729) * 16807 % 2147483647;
  // The path of the gusts, as in the voice.
  function walk(start, rate) { var a = start / 1073741823.5 - 1, s = next(start), b = s / 1073741823.5 - 1, turn = 0; return function (t) { var k = Math.floor(t * rate); while (turn < k) { a = b; s = next(s); b = s / 1073741823.5 - 1; turn++; } var p = t * rate - k; return a + (b - a) * p * p * (3 - 2 * p); }; }
  if (P.wind > 0) {
    for (i = 0; i < 3; i++) {
      var speed = walk(number, 1 / P.pace), flutter = walk(number + 1, 2.7 / P.pace), up = [], down = [], loud = [1, 0.45, 0.3][i] * P.wind / 100;
      for (j = 0; j <= 80; j++) {
        var t = span * j / 80, blow = P.gusts / 100 * (0.75 * speed(t) + 0.25 * flutter(t)), swell = 1 - Math.exp(-2.3026 * t / P.attack);
        var mid = Math.max(0, Math.min(5, Math.log(i + 1) / Math.LN2 + 2 * blow * (1 - clear))), half = (2.5 + 34 * Math.pow(1 - clear, 1.5)) * loud * swell * Math.pow(2, blow);
        up.push([left + wide * j / 80, Math.max(36, y(mid) - half)]); down.unshift([left + wide * j / 80, Math.min(low, y(mid) + half)]);
      }
      area(up.concat(down), 0.3 + 0.25 * loud);
    }
  }
  if (P.rain > 0) {
    var s = number, wait = 0, t0 = 0, drops = 0, even = Math.pow(P.rain / 100, 0.5);
    while (t0 < span && drops < 900) {
      s = next(s); var gap = -Math.log(s / 2147483647) / P.density;
      s = next(s); var u = drops ? s / 2147483647 * P.scatter : 0, step = Math.floor(u * 2 + 0.5) / 2, tuned = Math.min(Math.floor(step) + (step > Math.floor(step) ? 0.58496 : 0), P.scatter), oct = u + (tuned - u) * clear;
      s = next(s); s = next(s); var force = drops ? 0.12 + 0.88 * Math.pow(s / 2147483647, 2.5) : 1, x = left + wide * t0 / span;
      var tail = Math.min(P.ring / 1000 * 0.5 / span * wide, left + wide - x);
      if (tail > 2 && P.density * P.ring < 60000) area([[x, y(oct) - 2.2 * force * even], [x + tail, y(oct + P.rise / 12)], [x, y(oct) + 2.2 * force * even]], 0.4);
      dot(x, Math.max(38, y(oct)), (1 + 3.4 * force) * even, P.density > 120 ? 0.6 : 0.95);
      t0 += gap; drops++;
    }
  }
  for (i = 0; i <= 4; i += 2) label("C" + (3 + i), 10, y(i) + 3.5, 10, 0, 0.85);
  label(P.wind > 0 && P.rain > 0 ? "Wind and rain" : P.rain > 0 ? "Rain" : P.wind > 0 ? "Wind" : "Calm", 10, 24, 18);
  label("0", left, h - 8, 10, 0, 0.85); label(span + " s", w - 10, h - 8, 10, 1, 0.85);
}
