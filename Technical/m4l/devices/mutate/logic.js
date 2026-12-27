// Variation as a walk: notes are ranked once per Seed, and Distance says how many steps of the walk are taken. Every step sees
// the result of the steps before it, so a larger Distance always contains the smaller one.
// Ranking: weighted sampling without replacement with exponential keys, Efraimidis and Spirakis, "Weighted random sampling
// with a reservoir", Information Processing Letters 97 (2006). Keeping the contour while changing the intervals follows
// W. J. Dowling, "Scale and contour", Psychological Review 85 (1978): listeners recognise a melody by its ups and downs.
var ANCHOR = [0, 4, 2, 1], TOGETHER = 1 / 64, SHORTEST = 0.125;

function run(notes, ctx, P) {
  var line = events(notes, P), all = line.slice(), free = line.filter(function (e) { return !e.held; });
  var seed = (P.seed || ctx.seed) % 1024, order = random(seed * 3001 + 3000), from = ctx.start, span = Math.max(1e-9, ctx.end - from);
  if (line.length) span = Math.max(span, line[line.length - 1].start - from);
  var env = { P: P, ctx: ctx, step: limit(ctx.grid, SHORTEST, 1), allowed: material(all, ctx, P), left: line.length };
  var view = all.slice(0, 96).map(function (e) { return e.notes.map(function (n) { return [n.start_time - from, n.duration, n.pitch]; }); });
  free.forEach(function (e) {
    var x = limit((e.start - from) / span, 0, 1);
    e.key = -Math.log(1 - order()) / Math.exp(12 * P.build / 100 * (x - 1));
  });
  free.sort(function (a, b) { return a.key - b.key || a.start - b.start; });
  var want = Math.round(P.distance / 100 * free.length), done = 0;
  for (var i = 0; i < free.length && done < want; i++) if (mutate(free[i], env, random(seed * 3001 + free[i].index % 3000))) done++;

  var out = notes.filter(function (n) { return n.mute; }), e = all[0];                              // the first event never goes away
  for (; e; e = e.next) out = push(out, e.notes);
  if (done) lift(out);
  draw_(view, all, from, span, done, free.length);
  return out;
}
function push(list, more) { for (var i = 0; i < more.length; i++) list.push(more[i]); return list; }

// Notes that start together change together. Muted notes are left out and returned as they are.
function events(notes, P) {
  var list = [], every = ANCHOR[P.anchor], e = null;
  notes.filter(function (n) { return !n.mute; }).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }).forEach(function (n) {
    if (e && n.start_time - e.start < TOGETHER) return e.notes.push(n);
    var t = n.start_time, p = e;
    e = { notes: [n], start: t, index: list.length, prev: p, next: null, held: every > 0 && Math.abs(t / every - Math.round(t / every)) * every < 0.07 };
    if (p) p.next = e;
    list.push(e);
  });
  // Whole-bar chords would leave nothing to change, so then only the first event is held.
  if (list.filter(function (e) { return !e.held; }).length * 3 < list.length) list.forEach(function (e, i) { e.held = i === 0; });
  list.forEach(function (e) { e.notes.sort(function (a, b) { return a.pitch - b.pitch; }); });
  return list;
}
// The ladder of pitches that a changed note may land on, up to a fourth outside the clip's own range.
function material(all, ctx, P) {
  var low = 127, high = 0, exact = {}, names = {}, out = [], p;
  all.forEach(function (e) { e.notes.forEach(function (n) { low = Math.min(low, n.pitch); high = Math.max(high, n.pitch); exact[n.pitch] = names[n.pitch % 12] = 1; }); });
  for (p = Math.max(0, low - 5); p <= Math.min(127, high + 5); p++)
    if (P.notes === 2 || (P.notes === 1 ? exact[p] === 1 && p >= low : ctx.scaleOn ? toScale(p, ctx) === p : names[p % 12])) out.push(p);
  return out;
}

// One step of the walk. True if anything changed.
function mutate(e, env, rnd) {
  var P = env.P, rhythmFirst = rnd() * 100 < P.rhythm, can = function (rhythm) { return rhythm ? P.rhythm > 0 && rhythmChange(e, env, rnd) : P.reach > 0 && pitchChange(e, env, rnd); };
  var hit = can(rhythmFirst) || can(!rhythmFirst), by = (rnd() < 0.5 ? -1 : 1) * (0.4 + 0.6 * rnd()) * 0.5 * P.touch;
  if (P.touch > 0) e.notes.forEach(function (n) {
    var v = limit(n.velocity + by, 1, 127); if (v === n.velocity) v = limit(n.velocity - by, 1, 127);
    n.velocity = v; hit = true;
  });
  if (hit) e.changed = true;
  return hit;
}
function sign(x) { return x > 0 ? 1 : x < 0 ? -1 : 0; }
// The note `d` places up or down the ladder, also for a pitch that is not on it.
function step(list, pitch, d) {
  var i = 0;
  while (i < list.length && list[i] < pitch) i++;
  return list[i === list.length || list[i] !== pitch ? (d > 0 ? i + d - 1 : i + d) : i + d];
}
function pitchChange(e, env, rnd) {
  var size = e.notes.length, turn = Math.floor(rnd() * size);
  for (var k = 0; k < size; k++) {
    var i = (turn + k) % size, p = choosePitch(e, i, env, rnd);
    if (p !== null) { e.notes[i].pitch = p; return true; }
  }
  return false;
}
// Small moves are likelier than large ones. A chord never crosses itself.
function choosePitch(e, i, env, rnd) {
  var n = e.notes[i], options = [], total = 0, reach = env.P.reach;
  for (var d = -reach; d <= reach; d++) {
    var p = d && step(env.allowed, n.pitch, d);
    if (!d || p === undefined) continue;
    if (i > 0 && p <= e.notes[i - 1].pitch || i < e.notes.length - 1 && p >= e.notes[i + 1].pitch) continue;
    if (env.P.contour && !(sameShape(e, i, p, e.prev) && sameShape(e, i, p, e.next)) || busy(e, n, p)) continue;
    total += 1 / Math.abs(d); options.push([p, total]);
  }
  for (var r = rnd() * total, j = 0; j < options.length; j++) if (r < options[j][1]) return options[j][0];
  return null;
}
// Compares with the note in the same place, counted from the top, of the chord before or after.
function sameShape(e, i, p, other) {
  if (!other) return true;
  var o = other.notes[Math.max(0, other.notes.length - e.notes.length + i)].pitch, was = sign(e.notes[i].pitch - o);
  return !was || sign(p - o) === was;
}
// Would this pitch run into another note of the same pitch?
function busy(e, n, p) {
  var o, k, same = function (x) { return x.notes.some(function (m) { return m.pitch === p && m.start_time < n.start_time + n.duration - 1e-9 && m.start_time + m.duration > n.start_time + 1e-9; }); };
  for (o = e.next; o && o.start < n.start_time + n.duration; o = o.next) if (same(o)) return true;
  for (o = e.prev, k = 0; o && k < 32; o = o.prev, k++) if (same(o)) return true;
  return false;
}

function rhythmChange(e, env, rnd) {
  var d = env.P.density / 100, ways = [[(1 - Math.abs(d)) * 1.5, move], [(1 + d) / 2, split], [(1 - d) / 2, drop]];
  while (ways.length) {
    var total = ways.reduce(function (s, w) { return s + w[0]; }, 0), r = rnd() * total, i = 0;
    if (total <= 0) return false;
    while (i < ways.length - 1 && r >= ways[i][0]) r -= ways[i++][0];
    if (ways[i][0] > 0 && ways[i][1](e, env, rnd)) return true;
    ways.splice(i, 1);
  }
  return false;
}
function end(e) { return e.notes.reduce(function (m, n) { return Math.max(m, n.start_time + n.duration); }, 0); }
// Cuts notes that would now run into time `t`, if they did not do so before (`was` is the old limit).
function cut(e, t, was) { e.notes.forEach(function (n) { var x = n.start_time + n.duration; if (x > t && x <= was + 1e-6) n.duration = t - n.start_time; }); }

function move(e, env, rnd) {
  var dir = rnd() < 0.5 ? -1 : 1;
  return shift(e, env, dir) || shift(e, env, -dir);
}
function shift(e, env, dir) {
  var by = dir * env.step, t = e.start + by, was = e.start, p = e.prev, x = e.next, room = env.step / 2 - 1e-6;
  if (t < env.ctx.start - 1e-9 || p && t - p.start < room || (x ? x.start - t < room : t > Math.max(env.ctx.end, end(e)) - room)) return false;
  if (p && dir < 0 && p.held && end(p) > t + 1e-6) return false;
  if (p && dir < 0) cut(p, t, was);
  if (e.notes.some(function (n) { return busy(e, { start_time: n.start_time + by, duration: SHORTEST }, n.pitch); })) return false;
  var stop = x ? x.start : Math.max(env.ctx.end, end(e));
  e.notes.forEach(function (n) { var close = n.start_time + n.duration <= stop + 1e-6; n.start_time += by; if (close) n.duration = Math.min(n.duration, stop - n.start_time); });
  e.start = t;
  return true;
}
// Adds a second note, on the next grid step if there is room, else halfway to the next note.
function split(e, env, rnd) {
  var x = e.next, stop = x ? x.start : Math.max(env.ctx.end, end(e)), gap = stop - e.start, at = gap >= env.step * 1.5 ? env.step : gap / 2;
  if (at < SHORTEST - 1e-6) return false;
  var t = e.start + at, add = { start: t, index: e.index, prev: e, next: x, changed: true, fresh: true };
  add.notes = e.notes.map(function (n) {
    var c = copy(n), last = n.start_time + n.duration;
    delete c.note_id;
    c.start_time = n.start_time + at; c.duration = Math.max(SHORTEST / 2, last <= t + 1e-6 ? Math.min(n.duration, stop - t) : last - c.start_time); c.velocity = limit(n.velocity * 0.8, 1, 127);
    n.duration = Math.min(n.duration, at);
    return c;
  });
  e.next = add; if (x) x.prev = add;
  if (env.P.reach > 0 && e.notes.length === 1 && rnd() < 0.6) { var p = choosePitch(add, 0, env, rnd); if (p !== null) add.notes[0].pitch = p; }
  env.left++;
  return true;
}
// Takes a note out. The note before it holds on through the gap if it reached that far, unless it is an anchor.
function drop(e, env) {
  var p = e.prev, x = e.next, t = end(e);
  if (env.left < 3 || !p) return false;
  if (!p.held) p.notes.forEach(function (n) { var last = n.start_time + n.duration; if (last >= e.start - 0.06 && last < t) n.duration = (x ? Math.min(t, x.start) : t) - n.start_time; });
  p.next = x; if (x) x.prev = p;
  e.gone = true; env.left--;
  return true;
}
// Ends each note before the same pitch starts again.
function lift(notes) {
  var next = {}, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });
  for (var i = 0; i < late.length; i++) {
    var n = late[i], s = next[n.pitch];
    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);
    next[n.pitch] = n.start_time;
  }
}
// For the display: start, length, pitch and state (0 kept, 1 anchor, 2 moved or new, 3 what was there before). At most 120 notes.
function draw_(before, all, from, span, done, free) {
  var now = [], old = [], add = function (list, n, state) { if (now.length + old.length < 480) list.push(n[0], n[1], n[2], state); };
  for (var e = all[0]; e; e = e.next) e.notes.forEach(function (n, k) {
    var o = !e.fresh && before[e.index] && before[e.index][k], a = [n.start_time - from, n.duration, n.pitch], same = o ? o[2] === a[2] && Math.abs(o[0] - a[0]) < 1e-6 : !e.fresh;
    if (o && !same) add(old, o, 3);
    add(now, a, same ? (e.held ? 1 : 0) : 2);
  });
  all.forEach(function (e, i) { if (e.gone && before[i]) before[i].forEach(function (n) { add(old, n, 3); }); });
  show("notes", old.concat(now)); show("info", [span, done, free]);
}
