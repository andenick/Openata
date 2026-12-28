// The first seconds of the latest key: every dot is a drop the voice really plays, at its time and pitch, as large as it is loud, with its tail.
// The band behind is the wind, as wide as it is unfocused and as strong as it blows. The finger on that key changes it: Wind, Rain and Focus.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
function next(s) { return (s * 16807) % 2147483647; }
function draw(w, h) {
  // Key, Wind, Rain and Focus as logic.js reports them.
  var n = V.finger || [60, 0, 0, 0], windy = Math.max(0, Math.min(130, P.wind + 60 * n[1])), rainy = Math.max(0, Math.min(100, P.rain + 30 * n[2])), falls = P.density * Math.pow(2, 4 * n[2]);
  var left = 30, wide = w - left - 10, low = h - 24, tall = low - 36, clear = Math.max(0, Math.min(1, P.focus / 100 + n[3])), i, j, span = falls > 90 ? 1 : 4;
  var reach = rainy > 0 ? Math.max(2.3, P.scatter + P.rise / 12 + 0.2) : 2.3;
  function y(oct) { return low - 6 - oct / reach * (tall - 6); }
  var number = (1 + P.seed * 7919 + n[0] * 104729) * 16807 % 2147483647;
  // The path of the gusts, as in the voice.
  function walk(start, rate) { var a = start / 1073741823.5 - 1, s = next(start), b = s / 1073741823.5 - 1, turn = 0; return function (t) { var k = Math.floor(t * rate); while (turn < k) { a = b; s = next(s); b = s / 1073741823.5 - 1; turn++; } var p = t * rate - k; return a + (b - a) * p * p * (3 - 2 * p); }; }
  if (windy > 0) {
    for (i = 0; i < 3; i++) {
      var speed = walk(number, 1 / P.pace), flutter = walk(number + 1, 2.7 / P.pace), up = [], down = [], loud = [1, 0.45, 0.3][i] * windy / 100;
      for (j = 0; j <= 80; j++) {
        var t = span * j / 80, blow = P.gusts / 100 * (0.75 * speed(t) + 0.25 * flutter(t)) + 0.5 * n[1], swell = 1 - Math.exp(-2.3026 * t / P.attack);
        var mid = Math.max(0, Math.min(reach, Math.log(i + 1) / Math.LN2 + 2 * blow * (1 - clear))), half = (2.5 + 34 * Math.pow(1 - clear, 1.5)) * loud * swell * Math.pow(2, blow);
        up.push([left + wide * j / 80, Math.max(36, y(mid) - half)]); down.unshift([left + wide * j / 80, Math.min(low, y(mid) + half)]);
      }
      area(up.concat(down), 0.3 + 0.25 * loud);
    }
  }
  if (rainy > 0) {
    var s = number, wait = 0, t0 = 0, drops = 0, even = Math.pow(rainy / 100, 0.5);
    while (t0 < span && drops < 900) {
      s = next(s); var gap = -Math.log(s / 2147483647) / falls;
      s = next(s); var u = drops ? s / 2147483647 * P.scatter : 0, step = Math.floor(u * 2 + 0.5) / 2, tuned = Math.min(Math.floor(step) + (step > Math.floor(step) ? 0.58496 : 0), P.scatter), oct = u + (tuned - u) * clear;
      s = next(s); s = next(s); var force = drops ? 0.12 + 0.88 * Math.pow(s / 2147483647, 2.5) : 1, x = left + wide * t0 / span;
      var tail = Math.min(P.ring / 1000 * 0.5 / span * wide, left + wide - x);
      if (tail > 2 && falls * P.ring < 60000) area([[x, y(oct) - 2.2 * force * even], [x + tail, y(oct + P.rise / 12)], [x, y(oct) + 2.2 * force * even]], 0.4);
      dot(x, Math.max(38, y(oct)), (1 + 3.4 * force) * even, falls > 120 ? 0.6 : 0.95);
      t0 += gap; drops++;
    }
  }
  for (i = 0; i < reach - 0.1; i += reach > 3.4 ? 2 : 1) label(NOTES[n[0] % 12] + (Math.floor(n[0] / 12) - 2 + i), 8, y(i) + 3.5, 10, 0, 0.85);
  label(windy > 0 && rainy > 0 ? "Wind and rain" : rainy > 0 ? "Rain" : windy > 0 ? "Wind" : "Calm", 10, 24, 18);
  label("0", left, h - 8, 10, 0, 0.85); label(span + " s", w - 10, h - 8, 10, 1, 0.85);
}
