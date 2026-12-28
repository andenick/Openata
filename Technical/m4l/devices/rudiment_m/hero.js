// The kit as eight small sonograms on one pitch scale and one time scale, drawn with the pitches and decay times of the voice.
// Below each stands the name of the number that shapes this drum alone; the table under the picture continues the columns.
var DRUMS = ["Kick", "Snare", "Rim", "Clap", "Toms", "Hats", "Cymbals", "Perc"], TRAIT = ["Punch", "Wires", "Wood", "Hands", "Drop", "Metal", "Ping", "Body"];
var IDS = ["kick", "snare", "rim", "clap", "tom", "hat", "cym", "perc"], ALONE = [-1, 0, 1, 2, 3, 4, 4, 5, 5, 6, 6, 7, 7];
var LONGEST = 2000, LEFT = 44, WIDE = 52;
/** What sounds in a drum: sines [Hz, level, ms, fall, ms of the fall] and noise [from Hz, to Hz, level, ms, start]. */
function parts(i) {
  var skin = Math.min(P.material / 50, 1), steel = Math.max(P.material / 50 - 1, 0), snap = P.snap / 100, sines = [], noise = [], k, m, gap;
  function skins(hz, high, amps, times, fall, sink) { for (k = 0; k < amps.length; k++) sines.push([hz * high[k], amps[k], times[k], fall, sink]); if (steel > 0) sines.push([hz * 2.71, 0.6 * steel, times[1], fall, sink], [hz * 4.42, 0.3 * steel, times[1], fall, sink]); }
  if (i === 0) { skins(47, [1, 1.593, 2.136], [1, 0.3 * skin, 0.3 * skin], [490, 115, 115], 0.065 * P.punch, 9); noise.push([900, 6000, 0.7 * snap, 12, 0]); }
  if (i === 1) { skins(182, [1, 1.78, 2.42], [0.85, 0.45, 0.36 * skin], [195, 120, 120], 0.6, 10); noise.push([1500, 11000, P.wires / 100, 120 + 2 * P.wires, 0], [1500, 14000, snap, 28, 0]); }
  if (i === 2) { m = P.wood / 100; skins(455 * (1 + 0.25 * m), [1, 2.22, 3.67], [0.35 + 0.65 * m, 0.45 * skin, 1 - 0.6 * m], [74, 42, 42], 0, 1); noise.push([1500, 12000, 0.6 * snap, 8, 0]); }
  if (i === 3) { gap = 6 + 0.13 * P.hands; for (k = 0; k < 3; k++) noise.push([900, 9000, 0.9, 20, k * gap]); noise.push([900, 7000, 0.8, 200, 3 * gap]); }
  if (i === 4) for (k = 0; k < 2; k++) skins(k ? 131 * 1.26 : 78, [1, 1.593, 2.136], [1, 0.42 * skin, 0.34 * skin], [580, 175, 175], 0.009 * P.drop + 0.0022 * P.drop, 40);
  if (i === 5) { m = Math.max(0, Math.min(1, P.metal / 100 + 0.8 * (P.material / 100 - 0.25))); noise.push([6500, 16000, 1, 85, 0], [6500, 16000, 0.4, 5.8 * P.open_ring, 0]); for (k = 0; k < 4; k++) sines.push([[5600, 7300, 9400, 12400][k], 0.7 * m, 85, 0, 1]); }
  if (i === 6) { noise.push([2700, 15000, 0.7, 1500, 0]); for (k = 0; k < 4; k++) sines.push([[719, 1181, 2110, 4590][k], 0.1 + 0.006 * P.ping, 1700, 0, 1]); }
  if (i === 7) { m = Math.max(0, Math.min(1, 0.5 + P.body / 100)); k = Math.abs(2 * m - 1); skins(392, [1, 1.5 + (m < 0.5 ? k : 0), 2.4 + (m < 0.5 ? 1.7 * k : 0.3 * k)], [1, 0.4 + (m > 0.5 ? 0.6 * k : 0), 0.25], [310 * (m < 0.5 ? 1 - 0.75 * k : 1 + 0.25 * k), 125 * (m < 0.5 ? 1 - 0.7 * k : 1 + 1.8 * k), 110], 0.15 * (1 - k), 14); noise.push([900, 9000, 0.5 * snap, 8, 0]); }
  return [sines, noise];
}
function loudness(level, ms, t) { return level <= 0.001 ? 0 : Math.max(0, 1 + (20 * Math.log(level) / Math.LN10 - 60 * t / ms) / 60); }
function draw(w, h) {
  var top = 18, low = h - 19, steps = 24, i, j, k, wide = WIDE - 8;
  function y(hz) { return low - Math.max(0, Math.min(1, Math.log(hz / 35) / Math.log(16000 / 35))) * (low - top); }
  label("10k", 8, y(10000) + 3.5, 10, 0, 0.85); label("1k", 8, y(1000) + 3.5, 10, 0, 0.85); label("100", 8, y(100) + 3.5, 10, 0, 0.85); label("0 - 2 s", 8, h - 5, 10, 0, 0.85);
  for (i = 0; i < 8; i++) {
    var x = LEFT + i * WIDE + 4, id = IDS[i], what = parts(i), alone = ALONE[P.drum], fade = P.drum > 0 && alone !== i ? 0.25 : 1;
    var pitch = Math.pow(2, (P.tune + P[id + "_tune"]) / 12), last = P.ring / 100 * P[id + "_ring"] / 100, gain = Math.pow(10, P[id + "_level"] / 20);
    if (P.drum > 0 && alone === i) { colour(T.hi); mgraphics.rectangle_rounded(x - 3, 3, WIDE - 2, h - 6, 5, 5); mgraphics.fill(); }
    [100, 1000, 10000].forEach(function (hz) { bar(x, y(hz) - 0.25, wide, 0.5, 0.25); });
    what[1].forEach(function (n) {
      for (j = 0; j < 2 * steps; j++) {
        var t = LONGEST * Math.pow((j + 0.5) / (2 * steps), 2) - n[4], a = t < -8 ? 0 : loudness(Math.min(n[2] * gain, 1.5), n[3] * last, Math.max(t, 0));
        if (a <= 0) continue;
        var from = y(n[0] * Math.sqrt(pitch)), to = y(Math.min(n[1] * Math.sqrt(pitch), 16000)), middle = (from + to) / 2, half = (from - to) / 2 * Math.min(1, 0.25 + 0.85 * a);
        bar(x + wide * j / (2 * steps), middle - half, 0.55 * wide / (2 * steps), 2 * half, fade * 0.75 * Math.min(1, a));
      }
    });
    what[0].forEach(function (s) {
      var up = [], down = [];
      for (j = 0; j <= steps; j++) {
        var t = LONGEST * Math.pow(j / steps, 2), a = loudness(Math.min(s[1] * gain, 1.5), s[2] * last, t);
        if (a <= 0.02) break;
        var at = y(s[0] * pitch * (1 + s[3] * Math.exp(-t / s[4]))), px = x + wide * j / steps;
        up.push([px, at - 2.6 * a]); down.unshift([px, at + 2.6 * a]);
      }
      if (up.length === 1) bar(x, up[0][1], 1.5, down[0][1] - up[0][1], fade * 0.9);
      if (up.length > 1) area(up.concat(down), fade * 0.9);
    });
    label(DRUMS[i], x, 13, 10, 0, fade < 1 ? 0.7 : 1); label(TRAIT[i], x, h - 5, 10, 0, fade < 1 ? 0.7 : 0.9);
  }
}
