// Where a ghost note fits is a score per 1/16 step: weak places in the beat score high, as in the metrical hierarchy of
// F. Lerdahl and R. Jackendoff, "A Generative Theory of Tonal Music" (1983), a step just after a main hit scores higher and one
// with a kick lower. The weights are our own. Flam and roll follow their usual meaning among drum rudiments.
var S16 = 0.25, WEIGHT = [0.12, 0.8, 0.45, 1], ROLL = [0, 0.5, 1, 2, 4], EVERY = [1, 2, 4, 8], SPEED = [0.25, 1 / 6, 0.125, 1 / 12];

function run(notes, ctx, P) {
  var hits = notes.filter(function (n) { return !n.mute; }), pad = drum(hits, P.pad), added = [];
  if (!hits.length) return notes;
  var own = notes.filter(function (n) { return n.pitch === pad; }).sort(function (a, b) { return a.start_time - b.start_time; });
  var loudest = own.reduce(function (m, n) { return Math.max(m, n.velocity); }, 1);
  var main = own.filter(function (n) { return !n.mute && n.velocity >= loudest * 0.6; });      // softer ones are ghosts already
  var usual = main.length ? main.reduce(function (s, n) { return s + n.velocity; }, 0) / main.length : 100;
  var from = ctx.start, to = hits.reduce(function (m, n) { return Math.max(m, Math.ceil(n.start_time + 1e-6)); }, ctx.end), feel = groove(hits);
  var barLength = barBeats(P.meter), perBar = Math.max(1, Math.round(barLength / S16));
  var level = P.level / 100, seed = (P.seed || ctx.seed) % 1024, noise = places(seed, P.vary / 100, perBar);
  var near = finder(own), rolls = P.roll ? phrases(from, to, barLength * EVERY[P.every], P.roll === 4 ? barLength : ROLL[P.roll]) : [];
  var rolling = function (t) { return rolls.some(function (r) { return t > r[0] - 0.13 && t < r[1] - 1e-6; }); };
  var add = function (t, length, velocity, kind) { added.push({ pitch: pad, start_time: t, duration: length, velocity: limit(velocity, 1, 127), mute: 0, kind: kind }); };

  steps(hits, pad, near, from, to, feel, noise, rolling, perBar).forEach(function (bar) {
    bar.sort(function (a, b) { return b.score - a.score || a.t - b.t; });
    bar.slice(0, Math.round(P.ghosts / 100 * bar.length)).forEach(function (s) { add(s.t, 0.125, usual * level * (0.85 + 0.3 * s.touch), 0); });
  });

  var gap = P.gap / 100 * S16, able = main.filter(function (n) { return n.start_time - gap >= from && !near(n.start_time - gap, gap * 0.9, n) && !rolling(n.start_time); });
  able.map(function (n) { return { n: n, score: n.velocity / 127 + 0.3 * noise(Math.round(n.start_time / S16), 2) }; })
    .sort(function (a, b) { return b.score - a.score || a.n.start_time - b.n.start_time; })
    .slice(0, Math.round(P.flams / 100 * able.length)).forEach(function (f) { add(f.n.start_time - gap, gap * 0.9, f.n.velocity * level, 1); });

  rolls.forEach(function (r) {
    var by = SPEED[P.speed], count = Math.round((r[1] - r[0]) / by);
    for (var i = 0; i < count; i++) {
      var t = r[0] + i * by;
      if (!near(t, by * 0.6)) add(t, by * 0.9, usual * (level + (1 - level) * 0.95 * i / Math.max(1, count - 1)), 2);
    }
  });
  added = apart(added, near);
  picture(notes, added, pad, from, to);
  added.forEach(function (n) { delete n.kind; });
  return lift(notes.concat(added), pad);
}

// The chosen pad if it plays, else the one that plays most on beats 2 and 4, else the one that plays most.
function drum(hits, wanted) {
  var score = {}, best = wanted;
  hits.forEach(function (n) { var b = ((n.start_time % 4) + 4) % 4, back = Math.abs(b - 1) < 0.1 || Math.abs(b - 3) < 0.1; score[n.pitch] = (score[n.pitch] || 0) + (back ? 1 : -0.5) + n.velocity / 1e5; });
  if (score[wanted] !== undefined) return wanted;
  for (var p in score) if (score[best] === undefined || score[p] > score[best]) best = +p;
  return best;
}
// How early or late the clip plays each quarter of a beat, so that new notes swing along. Third-notes ("triplets") sit on
// steps 1 and 3 with opposite signs, and then step 2 does not exist.
function groove(hits) {
  var late = [[], [], [], []], out;
  hits.forEach(function (n) { var s = Math.round(n.start_time / S16); late[((s % 4) + 4) % 4].push(n.start_time - s * S16); });
  out = late.map(function (l) { l.sort(function (a, b) { return a - b; }); return l.length ? l[l.length >> 1] : null; });
  var triplet = out[2] === null && out[3] !== null && out[3] < -0.05 && (out[1] === null || out[1] > 0.05);
  if (out[1] === null) out[1] = triplet ? -out[3] : out[3] || 0;
  if (out[3] === null) out[3] = out[1];
  return { late: [out[0] || 0, out[1], out[2] || 0, out[3]], skip: triplet ? 2 : -1 };
}
// A random number for each step: a pattern of one bar, mixed with values that never repeat.
function places(seed, vary, perBar) {
  var bar = [], rnd = random(seed * 5 + 1), i;
  for (i = 0; i < 3 * perBar; i++) bar.push(rnd());
  return function (step, use) { var at = ((step % perBar) + perBar) % perBar + perBar * use; return (1 - vary) * bar[at] + vary * random((seed * 5 + 2) * 1009 + (step & 0x3ffff) * 3 + use)(); };
}
// Says whether a sorted list has a note closer to t than `room`, apart from one that may be ignored.
function finder(list) {
  return function (t, room, except) {
    var lo = 0, hi = list.length;
    while (lo < hi) { var mid = (lo + hi) >> 1; if (list[mid].start_time <= t - room) lo = mid + 1; else hi = mid; }
    for (; lo < list.length && list[lo].start_time < t + room; lo++) if (list[lo] !== except) return true;
    return false;
  };
}
// The free steps, bar by bar, each with its score.
function steps(hits, pad, near, from, to, feel, noise, rolling, perBar) {
  var bars = {}, out = [], beats = Math.max(1, to - from), count = {}, s, k;
  hits.forEach(function (n) { count[n.pitch] = (count[n.pitch] || 0) + 1; });
  // Pads that play more than once and a half per beat keep time (hats), so they do not get in the way.
  var others = finder(hits.filter(function (n) { return n.pitch !== pad && count[n.pitch] / beats <= 1.5; }).sort(function (a, b) { return a.start_time - b.start_time; }));
  for (s = Math.ceil(from / S16 - 1e-6); s * S16 < to - 1e-6; s++) {
    var place = ((s % 4) + 4) % 4, t = s * S16 + feel.late[place];
    if (place === feel.skip || t < from || t > to - 0.05 || near(t, 0.15) || rolling(t)) continue;
    var fit = WEIGHT[place] * (near(t - S16, 0.12) ? 1.25 : 1) * (near(t + S16, 0.12) ? 0.75 : 1) * (others(t, 0.1) ? 0.3 : 1);
    (bars[Math.floor(s / perBar)] = bars[Math.floor(s / perBar)] || []).push({ t: t, score: fit * (0.4 + 0.6 * noise(s, 0)), touch: noise(s, 1) });
  }
  for (k in bars) out.push(bars[k]);
  return out;
}
// Start and end of every roll. A selection without a phrase end inside gets one roll, at its end.
function phrases(from, to, every, length) {
  var out = [], t;
  for (t = from + every; t < to + 1e-6; t += every) out.push([Math.max(from, t - length), t]);
  if (!out.length) out.push([Math.max(from, to - length), to]);
  return out;
}
// Rolls win over flams, flams over ghosts, and nothing lands on top of a written note.
function apart(added) {
  var kept = [];
  added.sort(function (a, b) { return a.start_time - b.start_time || b.kind - a.kind; }).forEach(function (n) {
    var p = kept[kept.length - 1];
    if (p && n.start_time - p.start_time < 0.045) { if (n.kind > p.kind) kept[kept.length - 1] = n; } else kept.push(n);
  });
  return kept;
}
// Ends each note of the pad before it plays again.
function lift(notes, pad) {
  var next = null;
  notes.filter(function (n) { return n.pitch === pad; }).sort(function (a, b) { return b.start_time - a.start_time; }).forEach(function (n) {
    if (next !== null && n.start_time + n.duration > next) n.duration = Math.max(1 / 256, next - n.start_time);
    next = n.start_time;
  });
  return notes;
}
// For the display: time, velocity and kind (0 ghost, 1 flam, 2 roll, 3 main, 4 another drum) from the first four bars.
function picture(notes, added, pad, from, to) {
  var out = [], tally = [0, 0, 0];
  notes.forEach(function (n) { if (!n.mute && n.start_time - from < 16 && out.length < 360) out.push(n.start_time - from, n.velocity, n.pitch === pad ? 3 : 4); });
  added.forEach(function (n) { tally[n.kind]++; if (n.start_time - from < 16 && out.length < 720) out.push(n.start_time - from, n.velocity, n.kind); });
  show("hits", out); show("info", [pad, to - from].concat(tally));
}
