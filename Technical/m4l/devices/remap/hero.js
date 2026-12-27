// The old scale above, the new one below, by note name. A line per degree; solid where the clip uses it.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var SCALES = ["Major", "Minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Locrian", "Harm. Minor", "Mel. Minor", "Major Penta", "Minor Penta", "Blues", "Whole Tone", "Diminished"];
function draw(w, h) {
  var k = V.keys, live = k && k[4], m = live ? V.map : [0, 0, 1, 2, 2, 1, 4, 3, 1, 5, 5, 1, 7, 7, 1, 9, 8, 1, 11, 10, 1], i, top = 12, low = h - 17, far = 12;
  var from = live ? k[0] : 0, to = live ? k[2] : 0, name = function (i) { return i < 0 ? "Live's scale" : SCALES[i]; };
  for (i = 0; i < m.length; i += 3) far = Math.max(far, m[i], m[i + 1]);
  var at = function (v) { return 11 + v / (far > 12 ? far : 11) * (w - 22); };
  var above = [], below = [], letter = function (v, root) { return NOTES[(v + root) % 12]; };
  for (i = 0; i < m.length; i += 3) { above.push([at(m[i]), letter(m[i], from)]); below.push(i && m[i + 1] === m[i - 2] ? below[below.length - 1] : [at(m[i + 1]), letter(m[i + 1], to)]); }
  apart(above, w); apart(below, w);
  for (i = 0; i < above.length; i++) {
    var a = live && m[3 * i + 2] ? 1 : 0.6, p = above[i], q = below[i];
    path([[p[0], top + 3], [q[0], low - 10]], a === 1 ? 2 : 1, a);
    label(p[1], p[0], top, 10, 0.5, a);
    if (!q[2]) label(q[1], q[0], low, 10, 0.5, a);
    q[2] = true;
  }
  label(!live ? "Major to Minor" : k[7] ? "Live's scale is off" : name(k[1]) + " to " + name(k[3]), 7, h - 4, 10, 0, 1);
}
// Pushes neighbouring letters apart until they no longer touch, but not over the edge.
function apart(l, w) {
  for (var t = 0; t < 30; t++) {
    for (var i = 1; i < l.length; i++) if (l[i] !== l[i - 1]) {
      var more = (l[i][1].length + l[i - 1][1].length) * 3.5 + 3 - l[i][0] + l[i - 1][0];
      if (more > 0) { l[i][0] += more / 2; l[i - 1][0] -= more / 2; }
    }
    l[0][0] = Math.max(9, l[0][0]); l[l.length - 1][0] = Math.min(w - 9, l[l.length - 1][0]);
  }
}
