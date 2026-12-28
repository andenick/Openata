// The filter as each note moves it: closed at rest, opened by a note, further by one accent and by several in a row.
// Drawn from the ladder's own equation. The finger on the key that sounds moves the curves: Cutoff and Resonance. What else it does is written on the left.
// At the bottom where finger, strip and wheel are.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var LOW = 30, HIGH = 12000;
function gain(hz, fc, k) {
  // H = 2 / (a^4 - 4 a^2 + 2 + 2 k) with a = 2 + jw and the ring at w = sqrt(2).
  var v = Math.SQRT2 * hz / fc, re = 4 - v * v, im = 4 * v, r4 = re * re - im * im - 4 * re + 2 + 2 * k, i4 = 2 * re * im - 4 * im;
  return 20 * Math.log(2 * (1 + 0.3 * k) / Math.sqrt(r4 * r4 + i4 * i4)) / Math.LN10;
}
/** Five scales: how far the finger presses, has slid from where it landed and leans to the side, and where the strip and the wheel are. */
function hand(left, y, wide) {
  var f = V.hand || [0, 0, 0, 0], names = ["press", "slide", "side", "strip", "wheel"], room = (wide + 6) / 5, long = room - 6, i, v, x;
  for (i = 0; i < 5; i++) {
    x = left + room * i; v = Math.max(-1, Math.min(1, i < 4 ? f[i] : (V.wheel || [0])[0]));
    label(names[i], x + long / 2, y - 4, 10, 0.5, 0.85);
    bar(x, y, long, 4, 0.25);
    if (i === 0 || i === 4) bar(x, y, long * v, 4, 1); else bar(x + long / 2 + Math.min(v, 0) * long / 2 - 1, y, Math.abs(v) * long / 2 + 2, 4, 1);
  }
}
function draw(w, h) {
  // Key, Cutoff, Resonance and Drive, then bend, Decay and Shake, as logic.js reports them.
  var n = V.finger || [-1, 0, 0, 0], m = V.more || [0, 0, 0, 0], ring = n[2] * (2 - Math.abs(n[2])), base = P.cutoff * Math.pow(2, 4 * n[1] + 0.5 * Math.min(ring, 0));
  var left = 12, wide = w - 24, top = 50, low = h - 40, own = P.resonance / 100, k = 16.6 * (ring > 0 ? own + ring * (1 - own) : own * (1 + ring)), i;
  var open = Math.min(base * Math.pow(2, P.env_mod / 20), 17000), hard = Math.min(open * Math.pow(2, 0.0102 * P.accent), 17000), row = Math.min(open * Math.pow(2, 0.024 * P.accent), 17000);
  function y(db) { return Math.min(low, Math.max(top, low - (db + 42) / 62 * (low - top))); }
  function line(fc) { var p = []; for (var i = 0; i <= 150; i++) p.push([left + wide * i / 150, y(gain(LOW * Math.pow(HIGH / LOW, i / 150), fc, k))]); return p; }
  function x(hz) { return left + wide * Math.log(hz / LOW) / Math.log(HIGH / LOW); }
  var rest = line(base), note = line(open), swept = note.slice();
  for (i = rest.length - 1; i >= 0; i--) swept.push([rest[i][0], Math.max(rest[i][1], note[i][1])]);
  area(swept, 0.2);
  if (P.accent > 1) { path(line(hard), 1.2, 0.6); path(line(row), 1.2, 0.35); }
  path(rest, 1.4, 0.75);
  path(note, 2.8, 1);
  bar(left, low, wide, 0.8, 0.5);
  var marks = [100, 1000, 10000];
  for (i = 0; i < 3; i++) { bar(x(marks[i]) - 0.5, low, 1, 3, 0.7); label(["100", "1k", "10k"][i], x(marks[i]) + (i < 2 ? 3 : -3), low - 3, 10, i < 2 ? 0 : 1, 0.85); }
  // The pitch that sounds, with Tune and bend, to the cent.
  var heard = n[0] + P.tune + m[0], nearest = Math.round(heard), off = Math.round(100 * (heard - nearest));
  label(n[0] < 0 ? (P.form < 1 ? "Saw" : P.form > 99 ? "Square" : "Saw + Square") : NOTES[(nearest + 120) % 12] + (Math.floor(nearest / 12) - 2) + (off ? (off > 0 ? " +" : " ") + off + " ct" : ""), 12, 24, 18);
  label(open < 1000 ? open.toFixed(0) + " Hz" : (open / 1000).toFixed(1) + " kHz", w - 12, 24, 18, 1);
  label("note opens to", w - 12, 37, 10, 1, 0.85);
  var does = [], decay = P.decay * Math.pow(2, 3 * m[1]);
  if (n[3]) does.push("drive " + Math.max(0, P.drive + 24 * n[3]).toFixed(0) + " dB");
  if (m[1]) does.push("closes in " + (decay < 1000 ? decay.toFixed(0) + " ms" : (decay / 1000).toFixed(1) + " s"));
  if (m[2]) does.push("shake " + (100 * m[2]).toFixed(0) + " %");
  label(does.length ? does.slice(0, 2).join(", ") : ["soft slides, hard accents", "overlap slides, hard accents", "soft or overlap slides", "hard accents, no slides"][P.slide_by], 12, 37, 10, 0, 0.85);
  hand(left, h - 14, wide);
}
