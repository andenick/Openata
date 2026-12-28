// The sound as a sonogram drawn with the formulas of the voice: each partial is a wedge at its pitch that thins out as it dies. It shows the latest
// key, and what its finger does: Shape moves the partials, Ring stretches or chokes them, Rub keeps them from dying.
var OBJECTS = ["String", "Marimba", "Bar", "Bell", "Drumhead"], NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var BELL = [1, 1.183, 1.506, 2, 2.514, 2.662, 3.011, 4.166, 5.433, 6.796, 8.215], SKIN = [2.4048, 3.8317, 5.1356, 5.5201, 6.3802, 7.0156, 7.5883, 8.4172, 8.6537, 8.7715, 9.761, 9.9361, 10.1735, 11.0647, 11.0864, 11.6198];
function octaves(s, k) {
  var r = k === 1 ? 4.73004 : (k + 0.5) * Math.PI, v = s === 0 ? k * Math.sqrt((1 + 0.0002 * k * k) / 1.0002) : s === 1 ? (k === 1 ? 1 : k === 2 ? 4 : 10 * Math.pow(r / 10.9956, 2)) : s === 2 ? Math.pow(r / 4.73004, 2) : s === 3 ? (k < 12 ? BELL[k - 1] : 8.215 * Math.pow(1.19, k - 11)) : SKIN[k - 1] / SKIN[0];
  return Math.log(v) / Math.LN2;
}
function draw(w, h) {
  // Key, Rub, Shape and Ring as logic.js reports them.
  var n = V.finger || [60, 0, 0, 0], rub = Math.max(0, Math.min(100, P.rub + 100 * n[1])), hz = 440 * Math.pow(2, (n[0] - 69 + P.tune) / 12);
  var decay = P.decay / Math.sqrt(hz / 261.6256) * Math.pow(2, (n[3] > 0 ? 3 : 7) * n[3]);
  var pos = Math.max(0, Math.min(4, P.shape / 25 + 4 * n[2])), s = Math.min(Math.floor(pos), 3), f = pos - s, near = Math.round(pos), i, j, left = 32, wide = w - left - 12, low = h - 24, tall = low - 40;
  label(Math.abs(pos - near) < 0.12 ? OBJECTS[near] : OBJECTS[s] + " > " + OBJECTS[s + 1], 12, 24, 18);
  var span = Math.max(P.decay / Math.sqrt(hz / 261.6256) * 0.75, 0.1), contact = Math.min(8 * Math.pow(0.00625, P.hard / 100 * (1 - 0.65 * P.touch / 100 * 0.21)), 700 / hz), amps = [], tops = [], most = 0;
  for (i = 0; i < 16; i++) {
    tops[i] = octaves(s, i + 1) * (1 - f) + octaves(s + 1, i + 1) * f;
    var f16 = hz * Math.pow(2, tops[i]), u = f16 * contact / 1000;
    amps[i] = Math.abs(Math.sin(Math.PI * (i + 1) * P.place / 100)) * Math.pow(2, -0.3 * tops[i]) / (1 + 1.5 * u * u) * Math.max(0, Math.min(1, (19000 - f16) / 4000)); most = Math.max(most, amps[i]);
  }
  var marks = [1, 2, 4, 8, 16, 32, 64];
  for (i = 0; i < 6; i++) { var y = low - i / 5.6 * tall; bar(left, y - 0.35, wide, 0.7, 0.22); if (i % 2 === 0) label("x" + marks[i], 12, y + 3.5, 10, 0, 0.85); }
  for (i = 15; i >= 0; i--) {
    var up = [], down = [], steep = 2 - P.material / 50, rate = 6.9078 / decay * Math.pow(2, steep * tops[i]), dB = 20 * Math.log(Math.max(amps[i] / most, 0.0001)) / Math.LN10, mid = low - Math.min(tops[i] / 5.6, 1.04) * tall;
    if (tops[i] > 5.8) continue;
    for (j = 0; j <= 40; j++) {
      var t = span * j / 40, level = Math.max(0, 1 + (dB - 8.6859 * rate * t) / 60), fat = 6.5 * level * level + (rub > 0 ? rub / 100 * 2.2 * Math.max(0, 1 + dB / 40) : 0), bent = P.slack / 12 * 0.18 * tall * Math.exp(-14 * t);
      if (fat < 0.12) break;
      up.push([left + wide * j / 40, mid - bent - fat]); down.unshift([left + wide * j / 40, mid - bent + fat]);
    }
    if (up.length === 1) { bar(left, up[0][1], 1.5, down[0][1] - up[0][1], 0.8); continue; }
    if (up.length > 1) area(up.concat(down), i ? 0.62 : 0.95);
  }
  label("0", left, h - 8, 10, 0, 0.85);
  label((span < 1 ? (span * 1000).toFixed(0) + " ms" : span.toFixed(1) + " s"), w - 12, h - 8, 10, 1, 0.85);
  label("partials of " + NOTES[n[0] % 12] + (Math.floor(n[0] / 12) - 2), left + wide / 2, h - 8, 10, 0.5, 0.85);
}
