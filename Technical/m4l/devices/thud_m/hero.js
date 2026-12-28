// The hit over time, drawn with the formulas the sound uses: the wave in the back, its pitch as the bold line.
// Time runs on a square-root axis, because the first 50 ms decide what a kick is. The finger on the key that sounds changes Ring and Drive.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
function tanh(x) { var a = Math.exp(Math.min(2 * Math.abs(x), 80)), y = (a - 1) / (a + 1); return x < 0 ? -y : y; }
function fall(t) { var k = 0.05 + 0.09 * P.curve, e = Math.exp(-k); return (Math.exp(-k * Math.min(t, 1)) - e) / (1 - e); }
function noteName(hz) {
  var m = 69 + 12 * Math.log(hz / 440) / Math.LN2, k = Math.round(m), c = Math.round((m - k) * 100);
  return NOTES[k % 12] + (Math.floor(k / 12) - 2) + (c ? (c > 0 ? " +" : " ") + c + " ct" : "");
}
function draw(w, h) {
  var left = 12, wide = w - 24, top = 46, low = h - 24, mid = (top + low) / 2, amp = (low - top) / 2, ms, v;
  // Key, Ring, Drive and Tone as logic.js reports them.
  var n = V.finger || [-1, 0, 0, 0], up = n[0] < 0 ? 0 : [0, n[0] % 12, n[0] - 36, n[0] - 60][P.keys], hz = Math.min(P.tune * Math.pow(2, up / 12), 10000), decay = P.decay * Math.pow(2, 3 * n[1]);
  var total = Math.max(P.hold + P.decay * 0.8, P.sweep * 1.3, 120), g = Math.max(Math.pow(10, Math.max(0, P.drive + 24 * n[2]) / 20) - 1, 0.001);
  function x(t) { return left + Math.sqrt(t / total) * wide; }
  // The wave: every sample where it is slow, the highest and lowest of each pixel column where it is fast.
  var wave = [], phase = 0, dt = Math.max(0.05, total / 12000), col = left, hi = 0, lo = 0;
  for (ms = 0; ms < total; ms += dt) {
    phase += hz * Math.pow(2, P.punch * fall(ms / P.sweep) / 12) * dt / 1000;
    v = Math.sin(2 * Math.PI * phase) * (ms < P.hold ? 1 : Math.exp(-6.9078 * (ms - P.hold) / decay));
    v = tanh(v * g) / tanh(g);
    if (x(ms) > col + 0.8) { if (hi - lo > 0.5) wave.push([col, mid - hi * amp]); wave.push([col, mid - lo * amp]); col = x(ms); hi = lo = v; }
    hi = Math.max(hi, v); lo = Math.min(lo, v);
  }
  path(wave, 1.6, 0.5);
  bar(left, mid - 0.4, wide, 0.8, 0.35);
  var line = [];
  for (var i = 0; i <= 120; i++) { ms = total * i * i / 14400; line.push([left + wide * i / 120, low - 3 - P.punch / 60 * fall(ms / P.sweep) * (low - top - 6)]); }
  path(line, 2.5, 1);
  dot(line[0][0] + 1, line[0][1], 4, 1);
  var start = hz * Math.pow(2, P.punch / 12);
  label("pitch from " + (start < 1000 ? start.toFixed(0) + " Hz" : (start / 1000).toFixed(1) + " kHz"), 12, 38, 10, 0, 0.85);
  label(decay < 1000 ? "Kick" : "Bass", 12, 24, 18);
  label(hz.toFixed(1) + " Hz", w - 12, 24, 18, 1);
  label(noteName(hz), w - 12, 38, 10, 1, 0.85);
  var marks = [10, 50, 100, 250, 500, 1000, 2000], end = 20;
  for (i = 0; i < marks.length; i++) {
    ms = x(marks[i]);
    if (marks[i] > total * 0.92 || ms < end + 22) continue;
    bar(ms - 0.5, low, 1, 4, 0.7); label(marks[i] < 1000 ? marks[i] : marks[i] / 1000 + " s", ms, h - 8, 10, 0.5, 0.85); end = ms;
  }
  label("ms", left, h - 8, 10, 0, 0.85);
}
