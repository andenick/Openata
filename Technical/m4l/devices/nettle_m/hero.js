// The filter as each note moves it: closed at rest, opened by a note, further by one accent and by several in a row.
// Drawn from the ladder's own equation.
var LOW = 30, HIGH = 12000;
function gain(hz, fc, k) {
  // H = 2 / (a^4 - 4 a^2 + 2 + 2 k) with a = 2 + jw and the ring at w = sqrt(2).
  var v = Math.SQRT2 * hz / fc, re = 4 - v * v, im = 4 * v, r4 = re * re - im * im - 4 * re + 2 + 2 * k, i4 = 2 * re * im - 4 * im;
  return 20 * Math.log(2 * (1 + 0.3 * k) / Math.sqrt(r4 * r4 + i4 * i4)) / Math.LN10;
}
function draw(w, h) {
  var left = 12, wide = w - 24, top = 52, low = h - 24, k = 16.6 * P.resonance / 100, i;
  var open = Math.min(P.cutoff * Math.pow(2, P.env_mod / 20), 17000), hard = Math.min(open * Math.pow(2, 0.0102 * P.accent), 17000), row = Math.min(open * Math.pow(2, 0.024 * P.accent), 17000);
  function y(db) { return Math.min(low, Math.max(top, low - (db + 42) / 62 * (low - top))); }
  function line(fc) { var p = []; for (var i = 0; i <= 150; i++) p.push([left + wide * i / 150, y(gain(LOW * Math.pow(HIGH / LOW, i / 150), fc, k))]); return p; }
  function x(hz) { return left + wide * Math.log(hz / LOW) / Math.log(HIGH / LOW); }
  var rest = line(P.cutoff), note = line(open), swept = note.slice();
  for (i = rest.length - 1; i >= 0; i--) swept.push([rest[i][0], Math.max(rest[i][1], note[i][1])]);
  area(swept, 0.2);
  if (P.accent > 1) { path(line(hard), 1.2, 0.6); path(line(row), 1.2, 0.35); }
  path(rest, 1.4, 0.75);
  path(note, 2.8, 1);
  function tag(text, fc) { if (x(fc) < w - 24) label(text, x(fc), Math.max(top, y(gain(fc * 0.97, fc, k)) - 9), 10, 0.5, 0.85); }
  if (P.env_mod > 25) tag("rest", P.cutoff);
  if (P.accent > 45) tag("accents", row);
  bar(left, low, wide, 0.8, 0.5);
  var marks = [100, 1000, 10000];
  for (i = 0; i < 3; i++) { bar(x(marks[i]) - 0.5, low, 1, 4, 0.7); label(["100 Hz", "1 kHz", "10 kHz"][i], x(marks[i]), h - 8, 10, i === 2 ? 0.7 : 0.5, 0.85); }
  label("Nettle M", 12, 24, 18);
  label(open < 1000 ? open.toFixed(0) + " Hz" : (open / 1000).toFixed(1) + " kHz", w - 12, 24, 18, 1);
  label("note opens to", w - 12, 37, 10, 1, 0.85);
  label(["soft slides, hard accents", "overlap slides, hard accents", "soft or overlap slides", "hard accents, no slides"][P.slide_by], 12, 37, 10, 0, 0.85);
}
