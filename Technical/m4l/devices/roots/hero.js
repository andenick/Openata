// From left to right is low to high. Above the ground line: the chord. Below it: the bass its notes lead to, and the drone as a bar.
var NOTE = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
function draw(w, h) {
  var l = V.notes || demo(), root = l[0], at = 1, chord = take(), bass = take(), drone = take(), all = chord.concat(bass, drone), lo = 127, hi = 0, i, j;
  function take() { var n = l[at], r = l.slice(at + 1, at + 1 + n); at += n + 1; return r; }
  for (i = 0; i < all.length; i++) { lo = Math.min(lo, all[i]); hi = Math.max(hi, all[i]); }
  if (hi - lo < 36) { lo = Math.min(lo, hi - 18); hi = lo + 36; }
  function x(p) { return 18 + (p - lo) / (hi - lo) * (w - 36); }
  label(root < 0 ? "Roots" : "Root " + NOTE[root], 12, 24, 18);
  label(["", "hold", "add"][P.latch], w - 12, 24, 12, 1);
  var sky = 52, ground = 76, deep = 104, floor = 134;
  bar(8, ground - 0.5, w - 16, 1, 0.5);
  for (i = 0; i < chord.length; i++) for (j = 0; j < Math.min(1, bass.length); j++) path([[x(chord[i]), sky], [x(chord[i]), ground - 6], [x(bass[j]), ground + 8], [x(bass[j]), deep]], 1.5, 0.45);
  for (i = 0; i < chord.length; i++) dot(x(chord[i]), sky, 4.5, 1);
  for (i = 0; i < bass.length; i++) { dot(x(bass[i]), deep, 6, 1); label(NOTE[bass[i] % 12], x(bass[i]), deep + 20, 11, 0.5); }
  for (i = 0; i < drone.length; i++) { bar(8, floor + 7 * i, w - 16, 3, 0.8); dot(x(drone[i]), floor + 7 * i + 1.5, 4, 1); }
}
// Before the first chord: C major over E, whose root is C.
function demo() {
  var b = P.bass_low + ((60 - P.bass_low) % 12 + 12) % 12, bass = P.bass === 0 ? [] : P.bass === 3 ? [b, b + 7] : [P.bass === 2 ? P.bass_low + ((64 - P.bass_low) % 12 + 12) % 12 : b];
  return [0, 3, 64, 67, 72, bass.length].concat(bass, P.drone ? [1, P.drone_low + ((60 - P.drone_low) % 12 + 12) % 12] : [0]);
}
