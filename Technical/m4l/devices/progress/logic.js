// Chord phrases from functional harmony. The code and all weights are our own; the ideas come from:
// - Functions and phrase order (tonic, predominant, dominant, recursive prolongation): M. Rohrmeier, "Towards a generative
//   syntax of tonal harmony", Journal of Mathematics and Music 5(1), 2011.
// - Which root movements are strong, applied dominants, borrowed chords, roman numerals: S. Kostka and D. Payne, "Tonal Harmony".
// - Cadences and the asking and answering half of a period: W. Caplin, "Classical Form", 1998.
// - Smallest total voice movement: D. Tymoczko, "The Geometry of Musical Chords", Science 313, 2006.
//
// A chord is { r: semitones above the key note, q: "M" "m" or "d", sev: semitones of its seventh or 0, f: function, home: main
// chord of its function, borrowed, of: the chord it is a dominant of }.
var T = 0, S = 1, D = 2, NUMERALS = ["i", "ii", "iii", "iv", "v", "vi", "vii"];
var LETTERS = "CDEFGAB", NATURAL = [0, 2, 4, 5, 7, 9, 11], HOME = [0, 1, 1, 2, 2, 3, 4, 4, 5, 5, 6, 6], FLAT = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
var MAJOR = [0, 2, 4, 5, 7, 9, 11], MINOR = [0, 2, 3, 5, 7, 8, 10], TRIAD = { M: [0, 4, 7], m: [0, 3, 7], d: [0, 3, 6] };
function mod(a, n) { return ((a % n) + n) % n; }
function has(list, v) { return list.indexOf(v) >= 0; }

// The key: its home note, whether its third is minor, and seven scale notes.
function keyOf(ctx, P) {
  var third = has(ctx.intervals, 3) && !has(ctx.intervals, 4), minor = P.mode === 2 || (P.mode === 0 && third);
  var usable = P.mode === 0 && ctx.intervals.length === 7 && has(ctx.intervals, 0) && has(ctx.intervals, 7) && has(ctx.intervals, minor ? 3 : 4);
  return { root: P.key ? P.key - 1 : mod(ctx.root, 12), minor: minor, scale: usable ? ctx.intervals : minor ? MINOR : MAJOR };
}
// Every chord of the key, stacked in thirds on its scale, plus the chords that Borrowing may bring in.
function chordsOf(key, leading) {
  var s = key.scale, list = [], i, FUNCTION = [T, S, T, S, D, T, D], WEIGHT = [1, 1, 0.5, 1, 1, 1, 0.3];
  function add(r, q, sev, f, home, weight, borrowed) {
    for (var k = 0; k < list.length; k++) if (list[k].r === r && list[k].q === q && list[k].f === f) return;
    list.push({ r: r, q: q, sev: sev, f: f, home: home, w: weight, borrowed: !!borrowed });
  }
  for (i = 0; i < 7; i++) {
    var up = function (n) { return mod(s[(i + n) % 7] - s[i], 12); }, a = up(2), b = up(4), c = up(6), q = a === 4 && b === 7 ? "M" : a === 3 && b === 7 ? "m" : a === 3 && b === 6 ? "d" : "";
    if (!q || (q === "d" && (i === 0 || i === 4))) continue;
    if (i === 4 && leading && q !== "M") continue;                            // v becomes V below
    add(s[i], q, (c === 11 && q !== "M") || c === 8 ? 0 : c, FUNCTION[i], i === 0 || i === 3 || i === 4, WEIGHT[i] * (q !== "d" || i === 1 ? 1 : i === 6 ? 0.3 : 0.05));
    if (i === 5 && q !== "d") add(s[i], q, c, S, false, 0.3);                  // vi also leads on to ii or V
  }
  if (leading) { add(7, "M", 10, D, true, 1); add(11, "d", key.minor ? 9 : 10, D, false, 0.15); }
  if (!has(list.map(function (x) { return x.f === D; }), true)) add(7, "M", 10, D, true, 1);
  if (!has(list.map(function (x) { return x.f === S; }), true)) add(5, key.minor ? "m" : "M", key.minor ? 10 : 11, S, true, 1);
  if (key.minor) { add(5, "M", 10, S, false, 1, 1); add(1, "M", 11, S, false, 0.6, 1); add(2, "m", 10, S, false, 0.4, 1); }
  else { add(5, "m", 10, S, false, 1, 1); add(2, "d", 10, S, false, 0.5, 1); add(8, "M", 11, S, false, 0.7, 1); add(1, "M", 11, S, false, 0.25, 1); add(8, "M", 11, T, false, 0.7, 1); add(3, "M", 11, T, false, 0.6, 1); add(10, "M", 10, D, false, 0.8, 1); }
  return list;
}
// Numbers from 0 to 1 that differ as much as possible between neighbouring seeds (a Kronecker sequence: multiples of the
// square roots of primes). With so few good phrases, plain random numbers would often give the same one twice in a row.
function draws(seed) {
  var k = 0, PRIMES = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89];
  return function () { var x = seed * Math.sqrt(PRIMES[k++ % PRIMES.length]) + 0.2 * k; return x - Math.floor(x); };
}
// Which function each place in the phrase has. Spare places lengthen the tonic or the predominant region, or step out to
// another function and return. Cadences: 0 open on V, 1 open on IV, 2 V-I, 3 IV-I, 4 V-vi.
function plan(n, cadence, rnd) {
  if (n >= 6) { var half = Math.floor(n / 2); return plan(half, 0, rnd).concat(plan(n - half, cadence, rnd)); }
  var tail = [[S, D], [S], [S, D, T], [S, T], [S, D, T]][cadence].slice(), out = [T], pre = 0, spare, x;
  if (tail.length > 1 && has(tail, D) && (n <= tail.length || n > 3 && rnd() < 0.25)) tail.shift();
  if (n <= tail.length) return tail.slice(-n);
  for (spare = n - 1 - tail.length; spare > 0;) {
    x = rnd() * 3;
    if (spare > 1 && x < 1.5) { out.push(x < 1.1 ? D : S, T); spare -= 2; }
    else if (x < 2.3 || pre || tail[0] !== S) { out.push(T); spare--; }
    else { pre = 1; spare--; }
  }
  return out.concat(pre ? [S] : [], tail);
}
// How well one root follows another. Falling fifths are strongest, then falling thirds and rising steps.
function follows(a, b) {
  if (a.r === 11 && a.q === "d" && b.r !== 0) return 0.05;                     // vii° wants to go home
  if (a.r === b.r) return a.q === b.q ? 0.001 : 0.5;
  return [0, 0.8, 0.8, 0.3, 0.3, 1, 0.3, 0.45, 0.8, 0.8, 0.35, 0.35][mod(b.r - a.r, 12)];
}
// Draws one phrase from all phrases the rules allow. A backward pass adds up what each choice leads to, so the
// phrase never walks into a corner and each phrase is drawn in proportion to its weight.
function phrase(n, key, P, rnd) {
  var all = chordsOf(key, P.leading), t = P.tension / 100, b = P.borrow / 100, functions = plan(n, P.cadence, rnd), half = n >= 6 ? Math.floor(n / 2) : -1, sets = [], sums = [], out = [], i, j, k;
  var share = Math.min(1, 2 * t);
  for (i = 0; i < n; i++) {
    var last = i === n - 1, set = [];
    for (j = 0; j < all.length; j++) {
      var c = all[j], w = c.w * (c.home ? 1 : share), first = i === 0 || i === half;
      if (c.f !== functions[i]) continue;
      if (c.borrowed) w = c.w * 4 * b / (1.02 - b); else if (functions[i] === S || functions[i] === T && !first && !last) w *= 1.02 - b;
      if (functions[i] === T) {
        if (first && c.r !== 0) w *= i && !c.borrowed ? 0.6 : 0;
        if (last) w = P.cadence === 4 ? (has([8, 9], c.r) ? (c.borrowed ? c.w * 4 * b : 1) : 0) : +(c.r === 0);
        else if (!first && c.r === 0) w *= 0.4;
      }
      if ((last || i === half - 1) && c.f === D && c.r !== 7) w = 0;           // an open cadence rests on V itself
      if ((P.cadence === 2 || P.cadence === 4) && i === n - 2 && c.r !== 7) w *= 0.1; // the last step home is V to I, seldom another
      if ((P.cadence === 3 && i === n - 2 || P.cadence === 1 && last) && c.r !== 5) w = 0; // the plagal chord is IV or iv
      if (w > 0) set.push({ c: c, w: w });
    }
    if (!set.length) for (j = 0; j < all.length; j++) if (all[j].f === functions[i]) set.push({ c: all[j], w: 0.01 });
    sets.push(set);
  }
  for (i = n - 1; i >= 0; i--) {
    sums[i] = sets[i].map(function () { return 1; });
    if (i < n - 1) for (j = 0; j < sets[i].length; j++) { sums[i][j] = 0; for (k = 0; k < sets[i + 1].length; k++) sums[i][j] += follows(sets[i][j].c, sets[i + 1][k].c) * sets[i + 1][k].w * sums[i + 1][k]; }
  }
  for (i = 0; i < n; i++) {
    var weights = sets[i].map(function (x, m) { return x.w * sums[i][m] * (i ? follows(out[i - 1], x.c) : 1); }), total = weights.reduce(function (x, y) { return x + y; }, 0), at = rnd() * total;
    for (j = 0; j < weights.length - 1 && at >= weights[j]; j++) at -= weights[j];
    out.push(sets[i][j].c);
  }
  // Applied dominants: a chord between two others may become the dominant of the one it leads to. V/V stands where a
  // predominant would, so it is drawn and counted as one.
  for (i = n - 2; i > 0; i--) {
    var next = out[i + 1], lean = rnd() < (t - 0.5) * 1.8, borrowed = out[i].borrowed;
    if (lean && !borrowed && !next.of && i !== half && i !== half - 1 && next.r !== 0 && next.q !== "d" && !(next.r === 5 && key.minor)) out[i] = { r: mod(next.r + 7, 12), q: "M", sev: 10, f: next.f === D ? S : D, of: next };
  }
  // A borrowed major tonic to end a minor phrase.
  if (key.minor && P.cadence === 2 && rnd() < b) out[n - 1] = { r: 0, q: "M", sev: 0, f: T, home: true, borrowed: true };
  return out;
}
// Which of the seven degrees a root is, and by how much it is altered. Raised degrees of a minor key get no sign, as in vii°.
function degree(r, minor) {
  var ref = minor ? MINOR : MAJOR, at = ref.indexOf(r);
  if (at >= 0) return { at: at, sign: "" };
  if (minor && (r === 9 || r === 11)) return { at: r === 9 ? 5 : 6, sign: "" };
  at = ref.indexOf(r + 1);
  return at >= 0 ? { at: at, sign: "b" } : { at: ref.indexOf(r - 1), sign: "#" };
}
function numeral(c, minor) {
  var d = degree(c.r, minor), text = NUMERALS[d.at];
  return d.sign + (c.q === "M" ? text.toUpperCase() : text);
}
// The figure after a numeral or a chord name.
function figure(c, size) {
  var seventh = size && c.sev, nine = size === 2 && c.nine;
  if (c.q === "d") return !seventh ? "°" : c.sev === 9 ? "°7" : "ø7";
  return !seventh ? "" : (c.sev === 11 ? "M" : "") + (nine ? 9 : 7);
}
function roman(c, size, minor) { return c.of ? "V" + figure(c, size) + "/" + numeral(c.of, minor) : numeral(c, minor) + figure(c, size); }
// The plain name, with the letter that belongs to the degree: G# in A minor, not Ab.
function chordName(c, size, key) {
  var at = c.of ? degree(c.of.r, key.minor).at + 4 : degree(c.r, key.minor).at, letter = (HOME[key.root] + at) % 7, pc = mod(key.root + c.r, 12), bend = mod(pc - NATURAL[letter] + 6, 12) - 6;
  return (Math.abs(bend) > 1 ? FLAT[pc] : LETTERS.charAt(letter) + ["b", "", "#"][bend + 1]) + (c.q === "m" ? "m" : "") + figure(c, size);
}

// Pitch classes above the root for the upper voices. The number of voices stays the same through the phrase.
function tones(c, size, bass) {
  var t = TRIAD[c.q];
  if (!size) return t;
  if (size === 1 || !c.nine) return c.sev ? t.concat(c.sev) : t.concat(12);   // no usable seventh: double the root
  return bass ? [t[1], t[2], c.sev, 14] : [0, t[1], c.sev, 14];
}
// All voicings of one chord near the centre, as rising pitches.
function voicings(pcs, open, centre) {
  var out = [], n = pcs.length, sorted = pcs.map(function (p) { return mod(p, 12); }).sort(function (a, b) { return a - b; }), i, o, k;
  for (i = 0; i < n; i++) for (o = 2; o < 9; o++) {
    var v = [];
    for (k = 0; k < n; k++) v.push(sorted[(i + k) % n] + 12 * (o + Math.floor((i + k) / n)));
    for (k = 1; k < n; k++) while (v[k] <= v[k - 1]) v[k] += 12;
    if (open) { v[n - 2] -= 12; v.sort(function (a, b) { return a - b; }); }
    var mean = v.reduce(function (a, b) { return a + b; }, 0) / n;
    if (Math.abs(mean - centre) <= 7 && v[0] >= 0 && v[n - 1] <= 127) out.push({ v: v, off: Math.abs(mean - centre) });
  }
  return out;
}
// Pairs of voices, bass included, that move in the same direction and stay a fifth or an octave apart.
function parallels(a, b) {
  var n = 0;
  for (var i = 0; i < a.length; i++) for (var j = i + 1; j < a.length; j++) if (a[i] !== b[i] && b[i] - a[i] === b[j] - a[j] && (mod(b[j] - b[i], 12) === 7 || mod(b[j] - b[i], 12) === 0)) n++;
  return n;
}
function voice(list, key, P) {
  var last = null, low = null;
  for (var i = 0; i < list.length; i++) {
    var c = list[i], root = key.root + c.r, ninth = mod(c.r + 2, 12);
    c = list[i] = { r: c.r, q: c.q, sev: c.sev, f: c.f, of: c.of, borrowed: c.borrowed };
    c.nine = c.q !== "d" && c.sev > 0 && (c.borrowed || has(key.scale, ninth) || (P.leading && ninth === 11));
    var set = voicings(tones(c, P.size, P.bass).map(function (x) { return x + root; }), P.voicing === 1, P.centre), best = null, cost = 1e9, bass = 36 + mod(root, 12);
    if (low !== null && bass - low > 6 && bass > 40) bass -= 12;
    if (P.voicing === 2) {                                                    // one shape, moved with the root
      var home = P.centre - 4, near = home + mod(root - home + 5, 12) - 5;
      c.v = tones(c, P.size, P.bass).map(function (x) { return limit(near + x, 0, 127); }).sort(function (a, b) { return a - b; });
    } else {
      for (var k = 0; k < set.length; k++) {
        var x = set[k], move = 0;
        if (last) { for (var m = 0; m < x.v.length; m++) move += Math.abs(x.v[m] - last[m]); move += 1.5 * parallels([low].concat(last), [bass].concat(x.v)); }
        move += (last ? 0.25 : 1) * x.off;
        if (move < cost) { cost = move; best = x.v; }
      }
      c.v = best;
    }
    c.low = bass; last = c.v; low = bass;
  }
  return list;
}
// Start times of the hits inside one chord of `len` beats.
function hits(style, len) {
  var out = [], t;
  if (style === 1) for (t = 0; t < len - 1e-6; t += 1) out.push(t);
  else if (style === 2) for (t = 0.5; t < len - 1e-6; t += 1) out.push(t);
  else if (style === 3) for (t = 0; t < len - 1e-6; t += 4) { out.push(t); if (t + 1.5 < len - 1e-6) out.push(t + 1.5); }
  return out.length ? out : [0];
}
function run(notes, ctx, P) {
  var key = keyOf(ctx, P), seed = P.seed || ctx.seed, total = ctx.end - ctx.start, unit = [0, 2, 4, 8][P.pace], count = unit ? Math.max(1, Math.min(2048, Math.ceil(total / unit - 1e-6))) : P.chords;
  var list = [], view = [], out = [], i, k;
  // Whole phrases repeat. A shorter last one is planned for its own length, so that it still reaches the cadence.
  while (list.length < count) { var n = Math.min(P.chords, count - list.length); list = list.concat(phrase(n, key, P, draws(seed))); }
  voice(list, key, P);
  var at = function (i) { var t = i * total / count; return unit ? Math.min(total, i * unit) : total >= count && i < count ? Math.round(t) : t; };
  for (i = 0; i < count; i++) {
    var c = list[i], early = P.rhythm === 4 ? 0.5 : 0, a = at(i), b = at(i + 1), push = function (x) { return x > 0 && x < total ? x - Math.min(early, total / count / 2) : x; };
    a = ctx.start + push(a); b = ctx.start + push(b);
    if (i < P.chords) view.push(c.f, roman(c, P.size, key.minor), chordName(c, P.size, key));
    if (P.bass) out.push({ pitch: c.low, start_time: a, duration: (b - a) * P.gate / 100, velocity: limit(P.level - 2, 1, 127) });
    if (P.rhythm === 5) {
      var up = c.v.concat(c.v.slice(1, -1).reverse()), steps = Math.max(1, Math.round((b - a) / 0.5));
      for (k = 0; k < steps; k++) out.push({ pitch: up[k % up.length], start_time: a + k * (b - a) / steps, duration: (b - a) / steps * P.gate / 100, velocity: limit(P.level - (k ? 10 : 0), 1, 127) });
      continue;
    }
    var h = hits(P.rhythm, b - a);
    if (h[0] === 0.5 && b - a <= 0.5) h = [0];
    for (k = 0; k < h.length; k++) for (var v = 0; v < c.v.length; v++) {
      var end = k + 1 < h.length ? h[k + 1] : b - a, length = P.rhythm === 2 ? Math.min(0.5, end - h[k]) : end - h[k];
      out.push({ pitch: c.v[v], start_time: a + h[k], duration: length * P.gate / 100, velocity: limit(P.level - (v === c.v.length - 1 ? 0 : 10) - (k ? 6 : 0), 1, 127) });
    }
  }
  show("path", view);
  return noOverlap(out);
}
// The bass and an upper voice may meet on one pitch; it must sound only once.
function noOverlap(list) {
  var last = {}, out = [];
  list.sort(function (a, b) { return a.start_time - b.start_time || b.duration - a.duration; });
  for (var i = 0; i < list.length; i++) {
    var n = list[i], p = last[n.pitch];
    if (p && n.start_time - p.start_time < 1e-6) continue;
    if (p) p.duration = Math.min(p.duration, n.start_time - p.start_time);
    last[n.pitch] = n; out.push(n);
  }
  return out;
}
