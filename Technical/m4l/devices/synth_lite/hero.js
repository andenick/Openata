// Above, the filter from 30 Hz to 18 kHz: filled as it rests for a middle C, the thin line how far Filter Env opens it. Every sounding note is a dot
// at its own cutoff: a finger on Bright pushes it to the right, one on Reson lifts it, Shake lets it
// tremble, and everything else a finger does draws a ring around it. Below, one pad for each sounding note, lowest first: the fill is
// the pressure, the bar the slide, and the pad leans left or right with the bend. At the top the chord. When nothing sounds, the pads say what fingers do.
var NAMES = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"], GOAL = ["Off", "Pitch", "Bright", "Level", "Shake", "Reson", "Detune", "Pulse", "Drive", "Wobble"];
// Steps above the root as bits, and what such a chord is called.
var KIND = { 145: "", 137: "m", 1169: "7", 2193: "maj7", 1161: "m7", 133: "sus2", 161: "sus4", 73: "dim", 273: "aug", 657: "6", 661: "6/9", 653: "m6/9", 649: "m6", 1097: "m7b5", 585: "dim7", 149: "add9", 141: "m add9", 1173: "9",
  2197: "maj9", 1165: "m9", 129: "5", 1185: "7sus4", 2185: "m maj7", 1189: "9sus4", 1041: "7", 1033: "m7", 2065: "maj7", 1197: "m11", 1193: "m7 11" };
function chord(notes) {
  var set = 0, i, r, root, bits;
  for (i = 0; i < notes.length; i++) set |= 1 << (notes[i] % 12);
  for (r = 0; r < 12; r++) {
    root = (notes[0] + r) % 12;
    if (!(set >> root & 1)) continue;
    bits = (set >> root | set << (12 - root)) & 4095;
    if (bits in KIND) return NAMES[root] + KIND[bits] + (r ? "/" + NAMES[notes[0] % 12] : "");
  }
  return notes.length + " notes";
}
/** What the filter does at one frequency, in dB. loop: 4 sings. */
function response(ratio, loop) {
  var m = 1 + ratio * ratio, a = 4 * Math.atan(ratio), x = m * m * Math.cos(a) + loop, y = m * m * Math.sin(a);
  return 8.686 * Math.log((1 + 0.5 * loop) * (P.slope ? m : 1) / Math.max(Math.sqrt(x * x + y * y), 0.02));
}
function draw(w, h) {
  var left = 12, wide = w - 24, top = 34, base = 88, i, n = 0, v, t, r, lean, py, list = [], notes = [], text;
  function x(hz) { return left + wide * Math.max(0, Math.min(1, Math.log(hz / 30) / Math.log(600))); }
  function y(dB) { return Math.max(top - 4, Math.min(base, 53 - dB * 0.95)); }
  function loop(more) { return Math.min(4.35 * Math.max(0, Math.min(1, P.resonance / 100 + 0.85 * more)), 3.9); }
  function opened(key, hard) { return 0.01 * P.key_follow * (key - 60) / 12 + 0.07 * P.filter_env * (1 - 0.0135 * P.touch * (1 - hard)); }
  function curve(hz, k) { var out = [], j, f; for (j = 0; j <= 84; j++) { f = 30 * Math.pow(600, j / 84); out.push([left + wide * j / 84, y(response(f / hz, k))]); if (out[j][1] === base) break; } return out; }
  for (i = 0; i < 24; i++) { v = V["v" + i]; if (v && v[0]) { t = V["c" + i] || [0, 0, 0, 0]; list.push([Math.floor(Math.abs(v[0])) - 1, Math.abs(v[0]) % 1 * 128 / 127, v[0] > 0, v[1], v[2], v[3], t[0], t[1], t[2], t[3]]); } }
  list.sort(function (a, b) { return a[0] - b[0]; });
  n = list.length;
  for (i = 0; i < n; i++) notes.push(Math.max(0, list[i][0] + P.tune));

  // Filter.
  for (i = 0; i < 3; i++) { v = x([100, 1000, 10000][i]); bar(v - 0.25, top, 0.5, base - top, 0.3); label(["100", "1k", "10k"][i], v + 3, top + 5, 9, 0, 0.75); }
  t = curve(P.cutoff, loop(0)); area(t.concat([[t[t.length - 1][0], base], [left, base]]), 0.22); path(t, 2, 1);
  if (P.filter_env) path(curve(Math.min(22000, Math.max(16, P.cutoff * Math.pow(2, opened(60, 1)))), loop(0)), 0.8, 0.75);
  for (i = 0; i < n; i++) {
    v = list[i]; t = P.cutoff * Math.pow(2, opened(v[0] + P.tune + v[3], v[1]) * 1 - 0.07 * P.filter_env * (1 - 0.0135 * P.touch * (1 - v[1])) * (1 - P.filter_sustain / 100) + 4 * v[6]);
    t = x(t); r = y(response(1, loop(v[7]))); lean = v[2] ? 1 : 0.5;
    if (Math.abs(v[8]) > 0.02) for (py = -1; py < 2; py += 2) bar(t + py * (6 + 5 * Math.abs(v[8])) - 0.75, r - 4, 1.5, 8, lean);
    if (v[9] > 0.02) ring(t, r, 5 + 4 * v[9], 1.2, lean);
    dot(t, r, 3 + 2 * v[4], lean);
  }

  // Name of the chord, and how loud it is. What the limiter takes away is missing at the right end of the bar.
  text = !n ? "Synth" : n === 1 ? NAMES[notes[0] % 12] + (Math.floor(notes[0] / 12) - 2) : chord(notes);
  label(text, left, 24, 18);
  bar(w - 82, 15, 70, 5, 0.22); v = M.level > 0.001 ? Math.max(0, 1 + 8.686 * Math.log(M.level) / 48) : 0; bar(w - 82, 15, 70 * Math.min(1, v), 5, 1);
  if (M.limit > 0.01) label("limit", w - 86, 21, 10, 1, 0.9);

  // Pads.
  top = 96; base = h - 8;
  if (!n) {
    for (i = 0; i < 5; i++) {
      t = left + (wide + 4) * i / 5; v = ["press", "slide", "side", "strip", "wheel"][i];
      colour(T.ink, 0.12); mgraphics.rectangle_rounded(t, top, (wide + 4) / 5 - 4, base - top, 5, 5); mgraphics.fill();
      label(["Press", "Slide", "Side", "Strip", "Wheel"][i], t + 5, top + 15, 10, 0, 0.8); label(GOAL[P[v + "_to"]], t + 5, top + 29, 11);
      if (P[v + "_to"]) label(P[v + "_amt"].toFixed(0), t + 5, top + 42, 10, 0, 0.8);
    }
    return;
  }
  var room = Math.min(42, (wide + 3) / n), tall = base - top - 13;
  for (i = 0; i < n; i++) {
    v = list[i]; t = left + room * i; r = room - 3; lean = Math.max(-1, Math.min(1, v[3] / 2)) * Math.min(5, r / 3);
    area([[t + lean, top], [t + r + lean, top], [t + r, top + tall], [t, top + tall]], v[2] ? 0.18 : 0.09);
    py = tall * v[4]; if (py > 0.5) area([[t + lean * v[4], top + tall - py], [t + r + lean * v[4], top + tall - py], [t + r, top + tall], [t, top + tall]], v[2] ? 0.75 : 0.35);
    py = top + tall * (0.5 - 0.46 * Math.max(-1, Math.min(1, v[5]))); t += lean * (1 - (py - top) / tall);
    colour(v[4] * tall > base - 13 - py ? T.field : T.ink); mgraphics.rectangle(t + 2, py - 1.25, r - 4, 2.5); mgraphics.fill();
    if (n < 11) label(NAMES[notes[i] % 12], left + room * i + r / 2, h - 7, 10, 0.5, v[2] ? 1 : 0.6);
  }
}
