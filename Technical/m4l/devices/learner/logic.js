// A Markov model of variable order. The next note is guessed from the longest remembered context, and each context passes part of
// the probability down to the next shorter one: "escape method C" of A. Moffat, "Implementing the PPM data compression scheme",
// IEEE Trans. Communications 38 (1990), after J. Cleary and I. Witten (1984). Pitch and rhythm are separate viewpoints that know the
// place in the bar: D. Conklin and I. Witten, "Multiple viewpoint systems for music prediction", J. New Music Research 24 (1995).
// Below all contexts lies a preference for small steps. The bound on literal quotation is the idea of A. Papadopoulos, P. Roy and
// F. Pachet, "Avoiding plagiarism in Markov sequence generation", AAAI 2014, done here step by step instead of with an automaton.
var TICKS = 24, MOST = 4000;                                 // ticks per beat: 1/32 notes and 1/16 triplets both fall on whole ticks

function run(notes, ctx, P) {
  var src = listen(notes, ctx), rnd = random((P.seed || ctx.seed) % 1024);
  if (!src) { show("info", [0, 0]); return notes; }
  var from = ctx.start, to = Math.max(ctx.end, Math.ceil(src.list[src.n - 1].at / TICKS + 1e-6));
  var cut = P.keep ? from + Math.round((to - from) * P.keep / 100 * (to - from < 4 ? 4 : 1)) / (to - from < 4 ? 4 : 1) : from;
  var first = src.list.filter(function (e) { return e.at >= cut * TICKS - 1; })[0];
  var out = src.list.filter(function (e) { return e.at < cut * TICKS - 1; }).map(function (e) { return { at: e.at, token: e.token, kept: true }; }), kept = out.length;
  var longest = cut < to - 1e-6 ? write(out, src, first ? first.at : Math.round(cut * TICKS), Math.round(to * TICKS), P, ctx, rnd) : 0;
  picture(src, out, kept, longest);
  return play(out.slice(kept), src, from, to, notes.filter(function (n) { return n.mute || snap(n.start_time) < cut * TICKS - 1; }), rnd);
}

// ---------------------------------------------------------------- what the clip says
// The nearest 1/32 or 1/16-triplet place. How far off it was played is kept, and given back when the note is written.
function snap(t) { var a = Math.round(t * 8) / 8, b = Math.round(t * 6) / 6; return Math.round((Math.abs(t - a) <= Math.abs(t - b) + 1e-9 ? a : b) * TICKS); }
function listen(notes, ctx) {
  var list = [], names = {}, low = 127, high = 0, single = true, apart = true, last = 0, i;
  notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {
    var e = list[list.length - 1], at = snap(n.start_time);
    if (e && e.at === at) { if (e.pitches.indexOf(n.pitch) < 0) { e.notes.push(n); e.pitches.push(n.pitch); } } else list.push({ at: at, notes: [n], pitches: [n.pitch] });
    low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); last = Math.max(last, n.start_time + n.duration);
    names[n.pitch % 12] = (names[n.pitch % 12] || 0) + n.duration;
  });
  if (list.length < 2) return null;
  // Where is home? The note names that last longest, with extra weight for the first note and some for the last.
  var all = 0, name; for (name in names) all += names[name];
  names[list[0].pitches[0] % 12] += all / 4; names[list[list.length - 1].pitches[0] % 12] += all / 8;
  // The clip is heard as a loop, so its last note leads to its first. This matters most in short clips.
  var body = Math.max(last, list[list.length - 1].at / TICKS + 0.01) - ctx.start, loop = body <= 1.05 ? 1 : body <= 2.05 ? 2 : Math.ceil((body - 0.05) / barBeats(P.meter)) * barBeats(P.meter);
  list.forEach(function (e, i) {
    e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); e.pitches.sort(function (a, b) { return a - b; });
    e.token = e.pitches.join(); e.beat = mod(e.at, TICKS); e.bar = mod(e.at, barBeats(P.meter) * TICKS);
    e.gap = i + 1 < list.length ? list[i + 1].at - e.at : Math.max(3, Math.round((ctx.start + loop) * TICKS) + list[0].at - Math.round(ctx.start * TICKS) - e.at);
    if (e.pitches.length > 1) single = false;
    if (i + 1 < list.length) e.notes.forEach(function (n) { if (n.start_time + n.duration > list[i + 1].notes[0].start_time + 0.06) apart = false; });
  });
  return { list: list, n: list.length, low: low, high: high, names: names, single: single, apart: apart };
}
function mod(a, b) { return ((a % b) + b) % b; }

// ---------------------------------------------------------------- the model
function build(src, P, ctx) {
  var m = { after: {}, gaps: {}, places: {}, options: [], index: {}, prior: {}, base: {}, rhythm: {} }, list = src.list, n = src.n, i, k, p;
  var option = function (token, pitches) { if (m.index[token] === undefined) { m.index[token] = m.options.length; m.options.push(pitches); } };
  var file = function (table, key, i) { (table[key] = table[key] || []).push(i); };
  src.positions = [];
  for (i = 0; i < n; i++) {
    var e = list[i], key = "", before = list[(i + n - 1) % n].gap;
    option(e.token, e.pitches); e.option = m.index[e.token]; file(src.positions, e.option, i);
    for (k = 1; k <= P.memory; k++) { key = list[(i + k * n - k) % n].token + "|" + key; file(m.after, key, i); }
    file(m.gaps, "", i);
    file(m.gaps, "b" + e.beat, i); file(m.gaps, "bg" + e.beat + "_" + before, i);
    file(m.gaps, "m" + e.bar, i); file(m.gaps, "mg" + e.bar + "_" + before, i);
    m.places[e.beat] = true;
  }
  // A line of single notes may also use notes that the clip does not have. Chords and drums keep to what they heard.
  if (src.single) for (p = Math.max(0, src.low - P.range); p <= Math.min(127, src.high + P.range); p++) if (ctx.scaleOn ? toScale(p, ctx) === p : src.names[p % 12]) option(String(p), [p]);
  m.counts = []; m.seen = {}; m.steps = []; m.usual = [];
  list.forEach(function (e) { if (m.seen[e.gap] === undefined) { m.seen[e.gap] = m.steps.length; m.steps.push(e.gap); m.usual.push(0); } m.usual[m.seen[e.gap]] += 1 / n; });
  return m;
}
// Adds one context's counts to a distribution. Novelty bends the share that is passed down. Method C counts how many different
// notes followed; because ours are weighted by place, we take their effective number, 1 / sum of squared shares.
function blend(p, counts, total, seen, bend) {
  var squared = 0, i;
  for (i = 0; i < counts.length; i++) squared += counts[i] * counts[i];
  var kinds = total * total / squared, escape = Math.pow(kinds / (seen + kinds), bend);
  for (i = 0; i < p.length; i++) p[i] = escape * p[i] + (1 - escape) * counts[i] / total;
}
function even(p) { var s = p.reduce(function (a, b) { return a + b; }, 0) || 1; return p.map(function (v) { return v / s; }); }
function pick(p, rnd) {
  var r = rnd() * p.reduce(function (a, b) { return a + b; }, 0), i;
  for (i = 0; i < p.length; i++) if (p[i] > 0 && (r -= p[i]) <= 0) return i;
  for (i = p.length - 1; i >= 0; i--) if (p[i] > 0) return i;
  return -1;
}
function pitchOdds(m, src, past, at, P, bend) {
  var prev = past.length ? m.options[m.index[past[past.length - 1]]] : null, top = prev && prev[prev.length - 1], link = P.link / 100, beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), key = "", k, i;
  if (!m.prior[top]) m.prior[top] = even(m.options.map(function (o) { var d = top === null ? 0 : Math.abs(o[o.length - 1] - top); return d ? Math.exp(-d / 4) : 0.4; }));
  var p = m.prior[top].slice();
  for (k = 0; k <= P.memory && k <= past.length; k++) {
    if (k) key = past[past.length - k] + "|" + key;
    // The counts without a preceding note depend only on the place in the bar.
    var base = m.base[bar];
    if (!k && base) { blend(p, base.counts, base.total, base.seen, bend); continue; }
    var list = k ? m.after[key] : m.gaps[""], total = 0, there = 0;
    if (!list) break;
    var counts = k ? m.counts : [];
    for (i = 0; i < p.length; i++) counts[i] = 0;
    for (i = 0; i < list.length; i++) {
      var e = src.list[list[i]], fit = (e.beat === beat ? 0.4 : 0) + (e.bar === bar ? 0.6 : 0), w = 1 + link * (10 * fit - 0.8), o = e.option;
      counts[o] += w; total += w; there += fit;
    }
    // A context that was heard elsewhere in the bar says less, by as much as Link asks.
    var seen = list.length * (1 - 0.9 * link) + 0.9 * link * there;
    if (!k) m.base[bar] = { counts: counts, total: total, seen: seen };
    blend(p, counts, total, seen, bend);
  }
  return p;
}
function gapOdds(m, src, at, before, P, bend) {
  var beat = mod(at, TICKS), bar = mod(at, barBeats(P.meter) * TICKS), seen = m.seen, gaps = m.steps, last = m.rhythm[bar];
  if (last && last.before === before) return last;
  var p = m.usual.slice();
  ["b" + beat, "bg" + beat + "_" + before, "m" + bar, "mg" + bar + "_" + before].forEach(function (key) {
    var list = m.gaps[key], counts;
    if (!list) return;
    counts = gaps.map(function () { return 0; });
    list.forEach(function (i) { counts[seen[src.list[i].gap]]++; });
    blend(p, counts, list.length, list.length, bend);
  });
  // Density tilts towards short or long steps. Landing where the clip never plays is unlikely.
  return m.rhythm[bar] = { before: before, gaps: gaps, p: p.map(function (v, i) { return v * Math.pow(gaps[i] / TICKS, -P.density / 100 * 2) * (m.places[mod(at + gaps[i], TICKS)] ? 1 : 0.05); }) };
}

// ---------------------------------------------------------------- writing
// Only positions with the same pitch or chord can end a matching run. Alternate two rows and clear only the entries used last time.
function runs(src) { return { lengths: src.list.map(function () { return 0; }), positions: [], longest: 0 }; }
function follow_(src, run_, gap, option, next) {
  var i, j, prev, n;
  for (i = 0; i < next.positions.length; i++) next.lengths[next.positions[i]] = 0;
  next.positions = src.positions[option] || []; next.longest = 0;
  for (i = 0; i < next.positions.length; i++) {
    j = next.positions[i]; prev = j ? j - 1 : src.n - 1;
    n = 1 + (gap === src.list[prev].gap ? run_.lengths[prev] : 0);
    next.lengths[j] = n;
    if (n > next.longest) next.longest = n;
  }
}
// Options that would make a run longer than the limit.
function barred(src, run_, gap, limit_) {
  var out = {}, j;
  if (run_.longest < limit_) return out;
  for (var i = 0; i < run_.positions.length; i++) {
    j = run_.positions[i];
    if (run_.lengths[j] >= limit_ && src.list[j].gap === gap) out[src.list[(j + 1) % src.n].option] = true;
  }
  return out;
}
function write(out, src, start, stop, P, ctx, rnd) {
  var m = build(src, P, ctx), bend = Math.pow(2, 1 - P.novelty / 25), run_ = runs(src), most = 0, kept = out.length, form = [0, 4, 8, 16][P.phrase] * TICKS, origin = Math.round(ctx.start * TICKS);
  var past = (kept ? out : src.list).slice(-P.memory).map(function (e) { return e.token; }), at = start, gap = kept ? start - out[kept - 1].at : 0, before = src.list[src.n - 1].gap, forced = null, older = 0, back = runs(src);
  while (at < stop && out.length < MOST) {
    var bar = barred(src, run_, gap, P.copies), option = forced && !bar[m.index[forced]] ? m.index[forced] : -1;
    if (option < 0) {
      var p = pitchOdds(m, src, past, at, P, bend), any = p.map(function (v, i) { return bar[i] ? 0 : v; }), i = pick(any, rnd);
      if (i < 0) {
        // Every note here would extend a copy, as in a line on one pitch: rest once instead.
        if (out.length > kept && at + gap < stop) { at += gap; gap *= 2; forced = null; continue; }
        i = pick(p, rnd);
      }
      option = i;
    }
    var token = m.options[option].join();
    out.push({ at: at, token: token, option: option, gap: gap });
    if (run_.longest > most) most = run_.longest;
    follow_(src, run_, gap, option, back);
    var swap = back; back = run_; run_ = swap;
    past.push(token); if (past.length > P.memory) past.shift();
    // The next time: from the phrase before, if this phrase repeats it, or from the model.
    forced = null;
    var next = 0, phrase = form && Math.floor((at - origin) / form);
    if (form && (phrase % 2 || mod(at - origin, form) + TICKS >= form)) {
      while (older < out.length && out[older].at + form <= at) older++;
      var o = out[older], t = o && o.at + form;
      if (o && Math.floor((t - origin) / form) % 2 && mod(t - origin, form) < form / 2 && older < out.length - 1) { next = t - at; forced = o.token; }
    }
    if (!next) { var g = gapOdds(m, src, at, before, P, bend); next = g.gaps[pick(g.p, rnd)]; }
    before = gap = next; at += next;
  }
  // Home can change the last note. Only its row needs to be checked again for the display.
  if (P.ending && out.length > kept) {
    home(out, src, P, ctx, m, back, stop);
    var last = out[out.length - 1];
    follow_(src, back, last.gap, last.option, run_);
  }
  return Math.max(most, run_.longest);
}
// Ends on the root (or the first chord, if there is a beat of room; a drum loop has none), in the nearest place that the limit on copies allows.
function home(out, src, P, ctx, m, back, stop) {
  var last = out[out.length - 1], bar = barred(src, back, last.gap, P.copies), names = src.names, want = ctx.scaleOn ? mod(ctx.root, 12) : 0, best = null, p;
  if (!src.single) { if (stop - last.at >= TICKS && !bar[src.list[0].option]) { last.token = src.list[0].token; last.option = src.list[0].option; } return; }
  if (!ctx.scaleOn) for (p in names) if (!names[want] || names[p] > names[want]) want = +p;
  for (p = Math.max(0, src.low - 11); p <= Math.min(127, src.high + 11); p++) if (p % 12 === want && !bar[m.index[p]]) {
    var outside = Math.max(0, src.low - p, p - src.high), cost = Math.abs(p - last.token) + 3 * outside;
    if (best === null || cost < best[1]) best = [p, cost];
  }
  if (best) { last.token = String(best[0]); last.option = m.index[last.token]; }
}

// ---------------------------------------------------------------- from tokens back to notes
// Length, velocity and the played offset come from a note of the clip: a chord from the same chord, a single note from one in the
// same place in the bar, or else on the same part of the beat, and there rather from one on the same pitch.
function play(out, src, from, to, result, rnd) {
  var like = {}, file = function (key, e) { (like[key] = like[key] || []).push(e); };
  src.list.forEach(function (e) { if (e.notes.length > 1) file(e.token, e); else { file("m" + e.bar, e); file("b" + e.beat, e); file("any", e); } });
  out.forEach(function (o, i) {
    var pitches = o.token.split(",").map(Number), beat = mod(o.at, TICKS), bar = mod(o.at, barBeats(P.meter) * TICKS), best = null, most = -1;
    (pitches.length > 1 ? like[o.token] : like["m" + bar] || like["b" + beat] || like.any).forEach(function (e) {
      var s = (e.token === o.token ? 2 : 0) + (e.bar === bar ? 2 : 0) + (e.beat === beat ? 2 : 0) + rnd();
      if (s > most) { most = s; best = e; }
    });
    var next = out[i + 1] ? out[i + 1].at / TICKS : to, start = o.at / TICKS;
    pitches.forEach(function (p, k) {
      var model = best.notes[Math.min(k, best.notes.length - 1)], n = copy(model), room = next - start, ratio = n.duration * TICKS / best.gap;
      delete n.note_id;
      n.pitch = p; n.start_time = Math.max(from, start + (best.beat === beat ? model.start_time - best.at / TICKS : 0));
      if (src.apart) n.duration = ratio > 0.8 ? Math.min(ratio, 1) * room : Math.min(n.duration, room);
      if (!out[i + 1] && src.single) n.duration = Math.max(n.duration, Math.min(room, 1) * 0.9);
      n.duration = Math.max(1 / 32, Math.min(n.duration, to - n.start_time));
      result.push(n);
    });
  });
  return lift(result, src.apart);
}
// Ends each note before the same pitch starts again. In a line, no note runs into the next.
function lift(notes, line) {
  var next = {}, group = Infinity, after = Infinity, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });
  for (var i = 0; i < late.length; i++) {
    var n = late[i], s = next[n.pitch];
    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);
    next[n.pitch] = n.start_time;
    if (!line || n.mute) continue;
    if (group - n.start_time > 0.06) after = group;            // notes closer than this are one chord
    group = n.start_time;
    if (n.start_time + n.duration > after) n.duration = Math.max(1 / 256, after - n.start_time);
  }
  return notes;
}
// For the display: how often each pair of notes follows each other, in the clip and in the new part, and the longest copy.
function picture(src, out, kept, most) {
  var tokens = {}, order = [];
  src.list.concat(out).forEach(function (e) { if (!tokens[e.token]) { tokens[e.token] = 1; order.push(e.token); } });
  order.sort(function (a, b) { var x = a.split(","), y = b.split(","); return x[x.length - 1] - y[y.length - 1] || x[0] - y[0]; });
  order.forEach(function (t, i) { tokens[t] = i; });
  var pairs = function (list) { var c = {}, l = []; for (var i = 1; i < list.length; i++) { var k = tokens[list[i - 1].token] * 1000 + tokens[list[i].token]; c[k] = (c[k] || 0) + 1; } for (var k in c) l.push([Math.floor(k / 1000), k % 1000, c[k]]); l.sort(function (a, b) { return b[2] - a[2]; }); return [].concat.apply([order.length], l.slice(0, 60)); };
  show("heard", pairs(src.list)); show("wrote", pairs(out.slice(kept))); show("info", [most, out.length - kept]);
}
