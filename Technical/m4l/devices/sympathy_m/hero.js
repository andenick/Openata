// Twelve strings, the lowest at the bottom, each on its side of the field. A string swells with its real energy and shows its note.
var NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
var SCALES = [["Major", [0, 2, 4, 5, 7, 9, 11]], ["Minor", [0, 2, 3, 5, 7, 8, 10]], ["Dorian", [0, 2, 3, 5, 7, 9, 10]], ["Mixolydian", [0, 2, 4, 5, 7, 9, 10]], ["Lydian", [0, 2, 4, 6, 7, 9, 11]], ["Phrygian", [0, 1, 3, 5, 7, 8, 10]],
  ["Harm Minor", [0, 2, 3, 5, 7, 8, 11]], ["Major Pent", [0, 2, 4, 7, 9]], ["Minor Pent", [0, 3, 5, 7, 10]], ["Whole Tone", [0, 2, 4, 6, 8, 10]], ["Fifths", [0, 7]], ["Chromatic", [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]]];
function draw(w, h) {
  var s = SCALES[P.key_scale], left = 34, right = w - 12, top = 40, bottom = h - 12, gap = (bottom - top) / 11, i, k;
  label(NOTES[P.root] + " " + s[0], 12, 24, 18);
  for (i = 0; i < 12; i++) {
    var y = bottom - i * gap, d = i * P.spacing, midi = 24 + 12 * P.register + P.root + s[1][d % s[1].length] + 12 * Math.floor(d / s[1].length);
    if (midi > 103) midi -= 12 * Math.ceil((midi - 103) / 12);
    var on = i < P.strings, loud = Math.min(1, Math.sqrt((M["s" + (i + 1)] || 0) * 1.4)), swing = on ? 0.9 + loud * gap * 0.85 : 0, len = (right - left) * (1 - i * 0.035), up = [], down = [];
    if (on && (i % 2 === 0)) label(NOTES[midi % 12] + (Math.floor(midi / 12) - 2), 12, y + 3.5, 10, 0, 0.85);
    // Bright adds bends, the overtones.
    var bends = 1 + Math.round(P.bright / 34);
    for (k = 0; k <= 36; k++) {
      var u = k / 36, a = Math.sin(Math.PI * u) * (0.66 - 0.34 * Math.cos(2 * Math.PI * u * bends));
      up.push([left + u * len, y - 0.4 - swing * a]); down.unshift([left + u * len, y + 0.4 + swing * a]);
    }
    area(up.concat(down), on ? 0.45 + 0.5 * loud : 0.2);
    dot(left, y, on ? 1.8 : 1, on ? 1 : 0.3); dot(left + len, y, on ? 1.8 : 1, on ? 1 : 0.3);
  }
}
