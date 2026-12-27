// Voice leading: the distance between two chords is the sum of the steps of their voices, and pairing the voices in order of
// pitch gives the smallest sum (Tymoczko, "The Geometry of Musical Chords", Science 313, 2006). All voicings near Centre are compared.
// Keys outside the scale: secondary dominants, as in any harmony textbook. The key is the third of the seventh chord, its leading note.
//
// No stuck notes: `now_` holds exactly what is sounding; the newest key replaces it, and only that key's release ends it.
var SCALES = [null, [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 1, 3, 5, 7, 8, 10], [0, 2, 4, 6, 7, 9, 11], [0, 2, 4, 5, 7, 9, 10], [0, 2, 3, 5, 7, 8, 11], [0, 2, 3, 5, 7, 9, 11]];
var STACKS = [[0, 2, 4, 6, 8, 10], [0, 3, 6, 9, 12, 15], [0, 1, 4, 6, 10, 12], [0, 3, 4, 6, 8, 12], [0, 2, 4, 5, 8, 10]], DOMINANT = [0, 4, 10, 7, 14, 21];
var FLOORS = [0, 48, 36, 24], NAMES = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"], ROMAN = ["I", "II", "III", "IV", "V", "VI", "VII"];
var live = { root: 0, steps: SCALES[1] }, now_ = null, last = null, endedAt = -1e9, history = [];

function clockMs() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function mod(a, b) { return ((a % b) + b) % b; }
function up(a, b) { return a - b; }

// ---- the Set's scale. LiveAPI only works in Max's low priority queue once the device has loaded, so a task starts it and tries again if needed.
var observers = [], tries = 0, starter = new Task(observe);
function observe() {
  if (observers.length || ++tries > 30) return;
  var root = new LiveAPI(heard, "live_set"), steps = new LiveAPI(heard, "live_set");
  if (!Number(root.id)) return starter.schedule(1000);
  observers = [root, steps];
  root.property = "root_note"; steps.property = "scale_intervals";
}
function heard(args) {
  var a = args, v = [], i;
  if (a[0] === "root_note" && a[1] >= 0 && a[1] < 12) live.root = Math.round(a[1]);
  if (a[0] === "scale_intervals") {
    for (i = 1; i < a.length; i++) if (typeof a[i] === "number" && a[i] >= 0 && a[i] < 12) v.push(a[i]);
    if (v.length > 1) live.steps = v.sort(up);
  }
}
function changed() { if (!observers.length && !tries) starter.schedule(300); }   // the first control arrives when the device loads

// ---- the chord of a key: its root and its notes stacked upwards
function chordOf(p, notes) {
  var steps = P.scale ? SCALES[P.scale] : live.steps, root = P.scale ? P.key : live.root, size = steps.length;
  var c = mod(p - root, 12), degree = steps.indexOf(c), list = [], i, d;
  if (degree < 0 && P.outside === 0) {
    for (i = 0; i < notes; i++) list.push(p - 4 + DOMINANT[i]);
    return { root: p - 4, notes: list.sort(up), degree: -1, key: p };
  }
  for (i = 1; degree < 0; i++) { if ((d = steps.indexOf(mod(c - i, 12))) >= 0) { degree = d; p -= i; } else if ((d = steps.indexOf(mod(c + i, 12))) >= 0) { degree = d; p += i; } }
  for (i = 0; i < notes; i++) { d = degree + STACKS[P.stack][i]; list.push(p - steps[degree] + steps[d % size] + 12 * Math.floor(d / size)); }
  return { root: p, notes: list.sort(up), degree: size === 7 ? degree : -1, key: p };
}
function hits(v) { var t = P.touch > 0 ? 127 - 0.64 * P.touch : 999; return P.notes + (v > t ? 1 : 0) + (v > (t + 127) / 2 ? 1 : 0); }

// ---- voicings
function movement(a, b) {                                          // both sorted
  var s = 0, i;
  for (i = 0; i < a.length; i++) s += a.length === b.length ? Math.abs(a[i] - b[i]) : nearest(a[i], b);
  return s;
}
function nearest(q, l) { for (var m = 99, j = 0; j < l.length; j++) m = Math.min(m, Math.abs(q - l[j])); return m; }
function cost(v, from) {
  var n = v.length, sum = 0, i, off;
  for (i = 0; i < n; i++) sum += v[i];
  off = Math.abs(sum / n - P.centre);
  return (from ? movement(v, from) : 0) + n * Math.max(0, off - 4) + 0.1 * off + Math.max(0, Math.abs(v[n - 1] - v[0] - P.width) - 3);
}
function sorted(l) {                                               // by insertion: much faster than sort() for six numbers
  var v = l.slice(), i, j, x;
  for (i = 1; i < v.length; i++) { x = v[i]; for (j = i; j > 0 && v[j - 1] > x; j--) v[j] = v[j - 1]; v[j] = x; }
  return v;
}
function smooth(tones, from) {
  var reach = Math.min(18, 9 + P.width / 2), best = null, least = 1e9, pick = [];      // three octaves at most, so at most 729 voicings
  (function place(i, sure) {                                       // `sure`: no voicing with these notes can cost less, so hopeless ones are left early
    if (sure >= least) return;
    if (i === tones.length) { var v = sorted(pick), c = cost(v, from); if (c < least - 1e-9) { least = c; best = v; } return; }
    for (var q = Math.ceil((P.centre - reach - tones[i]) / 12) * 12 + tones[i]; q <= P.centre + reach; q += 12)
      if (pick.indexOf(q) < 0 && q >= 0 && q <= 127) { pick.push(q); place(i + 1, sure + (from ? nearest(q, from) : 0)); pick.pop(); }
  })(0, 0);
  return best || tones;
}
function below(tones, key) {                                       // the key on top, the other tones as close under it as they fit
  var v = [key], i, q, first = true;
  for (i = 0; i < tones.length; i++) {
    if (first && mod(tones[i] - key, 12) === 0) { first = false; continue; }
    q = key - (mod(key - tones[i], 12) || 12); while (v.indexOf(q) >= 0) q -= 12;
    v.push(q);
  }
  return v.sort(up);
}
function legal(v) {                                                // inside the keyboard, no pitch twice
  var out = [], i, q;
  for (i = 0; i < v.length; i++) { q = v[i]; while (q > 127) q -= 12; while (q < 0) q += 12; if (out.indexOf(q) < 0) out.push(q); }
  return out.sort(up);
}

// ---- playing
function onNote(p, v) {
  if (v <= 0) { if (now_ && now_.key === p) { stop([]); now_ = null; endedAt = clockMs(); } return; }
  if (!now_ && Math.abs(clockMs() - endedAt) > 2000) last = null;          // after a rest the next chord does not depend on what came before
  var chord = chordOf(p, Math.min(6, hits(v))), voices, outs, i, b, loud = [];
  voices = legal(P.voicing === 0 ? smooth(chord.notes, last) : P.voicing === 1 ? below(chord.notes, chord.key) : chord.notes);
  last = voices; outs = voices.slice();
  if (P.bass) { b = FLOORS[P.bass] + mod(chord.root, 12); if (outs.indexOf(b) < 0) outs.unshift(b); }
  for (i = 0; i < outs.length; i++) loud.push(limit(Math.round(outs[i] === voices[voices.length - 1] ? v : v * (1 - P.top / 100 * 0.6)), 1, 127));
  var ringing = now_ && P.tie ? now_.outs : [];
  stop(ringing.length ? outs : []);
  for (i = 0; i < outs.length; i++) if (ringing.indexOf(outs[i]) < 0) send(outs[i], loud[i]);
  now_ = { key: p, outs: outs };
  draw_(chord, voices, P.bass ? b : -1);
}
function stop(keep) { if (now_) for (var i = 0; i < now_.outs.length; i++) if (keep.indexOf(now_.outs[i]) < 0) send(now_.outs[i], 0); }

// ---- the display: a name, the degree and the last eight voicings as [size, bass, notes...]
function named(chord) {
  var has = {}, i, s;
  for (i = 0; i < chord.notes.length; i++) has[mod(chord.notes[i] - chord.root, 12)] = 1;
  var third = has[4] ? "" : has[3] ? "m" : null, seventh = has[11] ? "maj7" : has[10] ? "7" : "", nine = has[2] || has[1];
  if (third === "m" && has[6] && !has[7]) s = has[10] ? "m7b5" : has[9] ? "dim7" : "dim"; else if (third === "" && has[8] && !has[7]) s = "aug" + seventh;
  else if (third === null) s = seventh + (has[5] ? "sus4" : has[2] ? "sus2" : has[7] && !seventh ? "5" : "");
  else s = third + (seventh ? (has[2] ? seventh.replace("7", "9") : seventh) : has[9] ? "6" : nine && has[2] ? "add9" : "");
  return NAMES[mod(chord.root, 12)] + s;
}
function draw_(chord, voices, bass) {
  var r = chord.degree < 0 ? "" : ROMAN[chord.degree], minor = false, dim = false, i, l = [];
  for (i = 0; i < chord.notes.length; i++) { var d = mod(chord.notes[i] - chord.root, 12); if (d === 3) minor = true; if (d === 6) dim = true; }
  history.push([voices.length, bass].concat(voices)); if (history.length > 8) history.shift();
  for (i = 0; i < history.length; i++) l = l.concat(history[i]);
  show("name", [named(chord), r ? (minor ? r.toLowerCase() + (dim ? "o" : "") : r) : "V of next"]);
  show("lines", l);
}
// Max calls this when the device is deleted.
function notifydeleted() { stop([]); now_ = null; }
