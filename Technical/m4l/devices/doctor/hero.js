// Above, the clip as a piano roll: healthy notes are faint, notes with a problem are solid, an outline marks where a moved note was.
// Below, in words, what was found.
var KINDS = [["overlap", "overlaps", "overlaps"], ["stuck note", "stuck notes", "stuck"], ["tiny note", "tiny notes", "tiny"], ["wide chord", "wide chords", "wide"], ["off scale", "off scale", "off scale"]];
var KEYS = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], DONE = ["repaired", "muted", "found"];
function draw(w, h) {
  var f = V.found, lines = [], i;
  if (!f || !f[7]) lines = ["Select some notes"];
  else {
    var key = f[8] < 0 ? "" : (f[10] ? "In " : "Sounds like ") + KEYS[f[8]] + ["", " minor", ""][f[9]] + (f[9] ? "" : " major");
    lines.push(!f[5] ? "Nothing wrong found" : f[6] && !P.treat ? (f[5] - f[6]) + " of " + f[5] + " repaired" : f[5] + (f[5] === 1 ? " note " : " notes ") + DONE[P.treat]);
    var parts = listed(f, w - 14, false);
    if (parts.length > 2) parts = listed(f, w - 14, true);
    lines = lines.concat(parts);
    if (lines.length < 3 && key) lines.push(key);
  }
  var top = h - 4 - 12 * lines.length;
  for (i = 0; i < lines.length; i++) label(lines[i], 7, top + 11 + 12 * i, i ? 10 : 11, 0, 1);
  roll(5, 5, w - 10, top - 6);
}
// The problems in words, broken into lines that fit.
function listed(f, room, brief) {
  var out = [], x = "", i;
  for (i = 0; i < 5; i++) if (f[i]) {
    var part = f[i] + " " + KINDS[i][brief ? 2 : f[i] === 1 ? 0 : 1];
    if (x && wide(x + ", " + part) > room) { out.push(x + ","); x = part; } else x = x ? x + ", " + part : part;
  }
  return x ? out.concat([x]) : out;
}
function wide(t) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(10); return mgraphics.text_measure(t)[0]; }
function roll(x, y, w, h) {
  var l = V.notes || [4], lo = 127, hi = 0, i, k;
  for (i = 1; i + 4 < l.length; i += 5) for (k = 2; k < 4; k++) if (l[i + k] >= 0) { lo = Math.min(lo, l[i + k]); hi = Math.max(hi, l[i + k]); }
  var span = Math.max(12, hi - lo), mid = (lo + hi) / 2, t = 3, across = function (b) { return x + limit(b / l[0], 0, 1) * w; }, down = function (p) { return y + (h - t) * (0.5 - (p - mid) / span); };
  for (i = l.length - 5; i >= 1; i -= 5) {
    var a = across(l[i]), b = Math.max(a + 2, across(l[i] + l[i + 1]) - 1), sick = l[i + 4];
    if (sick && l[i + 3] !== l[i + 2]) { frame(a, down(l[i + 2]), b - a, t); if (l[i + 3] >= 0) { path([[a + 1, down(l[i + 2]) + t / 2], [a + 1, down(l[i + 3]) + t / 2]], 1, 0.7); bar(a, down(l[i + 3]), b - a, t, 1); } }
    else bar(a, down(l[i + 2]), b - a, t, sick ? 1 : 0.32);
  }
}
function frame(x, y, w, h) { ink(0.8); mgraphics.set_line_width(1); mgraphics.rectangle(x + 0.5, y, Math.max(1, w - 1), h); mgraphics.stroke(); }
function limit(v, a, b) { return v < a ? a : v > b ? b : v; }
