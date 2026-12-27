// Strokes are spread evenly over 8 hand movements: Toussaint, "The Euclidean Algorithm Generates Traditional Musical Rhythms" (2005).
// Variations: Jenkins' one-at-a-time hash of seed, stroke and string (Dr. Dobb's Journal, 1997), so nothing depends on history.
//
// No stuck notes: what is in [pipe] cannot be taken back. So `out` keeps the time of the last message sent for each pitch,
// and every later message for that pitch is placed after it. Each note-on is therefore followed by its own note-off.
var held = {}, pads = {}, out = {}, fresh = [], fromFirst = 0, firstAt = -1e9, flushedAt = -1e9;
var swaps = 0, strokeAt = -1e9, count = 0, lastTick = -1e9, lastBeats = 0, anchor = [0, 0], beatMs = 500, next = null, latest = null;
var SHORTEST = 100, LATE = 90, STRAGGLER = 40, SIZE = [4, 2, 1];
var gather = new Task(flush), hand = new Task(swingHand);        // tasks run in Max's low priority queue; times are planned, so only real lateness is heard

function now() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function chance(a, b) {
  var bytes = [P.seed, a & 255, a >> 8 & 255, b & 255], h = 0, i;
  for (i = 0; i < 4; i++) { h = h + bytes[i] | 0; h = h + (h << 10) | 0; h ^= h >>> 6; }
  h = h + (h << 3) | 0; h ^= h >>> 11; h = h + (h << 15) | 0;
  return (h >>> 0) / 4294967296;
}

// ---- sending
function slot(p) { var o = out[p] || (out[p] = { on: 0, at: -1e9 }), n = now(); if (o.at > n + 5000) o.at = n; return o; }   // the clock was set back
function post(p, v, t) { var o = slot(p), n = now(); t = Math.max(t, n, o.at + 1); send(p, v, t - n); o.at = t; o.on = v; }
function strike(p, v, t) { var o = slot(p); if (o.on) { t = Math.max(t, o.at + 12, now() + 1); post(p, 0, t - 1); } post(p, v, t); }
// A key let go during its own strum still gives its note the length it was held, up to 100 ms, instead of a click.
function mute(p, length) { var o = slot(p); if (o.on) post(p, 0, Math.max(now(), o.at + Math.min(length, SHORTEST))); }

// ---- one stroke over the given pitches. `loud` replaces the velocity they were played with.
function stroke(pitches, up, t, longest, loud, reach) {
  pitches = pitches.slice().sort(function (a, b) { return up ? b - a : a - b; });
  var all = pitches.length, i, view = [up ? 1 : 0, all];
  if (up && reach) pitches = pitches.slice(0, reach);
  var n = pitches.length, sweep = Math.min(P.sweep, longest), gap = n > 1 ? sweep / (n - 1) : 0;
  t += chance(count, 99) * P.loose / 100 * 8;
  for (i = 0; i < n; i++) {
    var x = n > 1 ? i / (n - 1) : 0, d = sweep * bend(x), p = pitches[i];
    d = Math.max(0, d + (chance(count, i) - 0.5) * Math.min(gap, 24) * P.loose / 100);
    var v = velocityAt(x, loud || held[p].v, up, chance(count, 40 + i));
    strike(p, v, t + d);
    view.push(up ? all - 1 - i : i, d, v);
  }
  count++; strokeAt = now();
  if (n) show("stroke", view);
}
function bend(x) { return Math.pow(x, Math.pow(2, -P.curve / 50)); }
function velocityAt(x, v, up, r) {
  v *= 1 - Math.abs(P.fade) / 100 * 0.7 * (P.fade < 0 ? x : 1 - x);
  return limit(Math.round(v * (up ? P.up_level / 100 : 1) * (1 + (r - 0.5) * 0.4 * P.loose / 100)), 1, 127);
}
function goesUp(alternate) {
  if (P.way === 1 || P.way === 2) return P.way === 2;
  if (!alternate && P.way === 0) return false;
  if (now() - strokeAt > 1000) swaps = 0;                          // after a rest the hand starts down again
  return swaps++ % 2 === 1;
}

// ---- keys
function onNote(p, v) {
  var n = now(), h = held[p];
  if (v > 0) {
    if (P.play === 2 && p < P.split) { if (h) release(p); pads[p] = 1; stroke(heldNotes(), goesUp(true), n, 1e9, v, P.up_notes); return; }
    delete pads[p]; held[p] = { v: v, at: n };
    if (P.play !== 2) arrive(p, n);
  } else if (pads[p]) delete pads[p]; else if (h) release(p);
}
function release(p) {
  if (fresh.indexOf(p) >= 0) flush();                              // shorter than Wait: strum it now rather than never
  mute(p, now() - held[p].at); delete held[p];
}
function heldNotes() { var l = [], k; for (k in held) l.push(+k); return l; }
function arrive(p, n) {
  if (fresh.indexOf(p) >= 0) return;
  if (P.wait <= 0 && !following()) {                               // no waiting: the place in the strum is the order of arrival
    if (n - firstAt > 60) { firstAt = n; fromFirst = 0; swaps = 0; } else fromFirst++;
    var x = Math.min(fromFirst, 5) / 5; strike(p, velocityAt(x, held[p].v, false, chance(count, fromFirst)), firstAt + P.sweep * bend(x));
    if (!fromFirst) count++;
    return;
  }
  if (!fresh.length && n - flushedAt < STRAGGLER && !following()) return strike(p, held[p].v, n);
  if (!fresh.length) { firstAt = n; gather.schedule(P.wait); }
  fresh.push(p);
}
function flush() {
  var list = fresh, n = now(), t = Math.max(n, firstAt + P.wait);
  gather.cancel(); fresh = []; flushedAt = n;
  if (!list.length) return;
  if (!following()) return stroke(list, goesUp(false), t, 1e9, 0, 0);
  // In Pattern the next stroke plays the chord. A chord that came just after a stroke still gets that stroke, late.
  if (next || !latest || n - latest.t > LATE) return;
  stroke(list, latest.up, n, latest.longest, 0, P.up_notes);
}

// ---- rhythm
function following() { return P.play === 1 && Math.abs(now() - lastTick) < 1000; }
function hits(k) { return ((k - P.shift + 8) % 8) * P.strokes % 8 < P.strokes; }
function tick(beats) {
  var n = now(), size = SIZE[P.rate], at = Math.round(beats * 4), k = at / size;
  if (Math.abs(n - lastTick) > 1000 || beats <= lastBeats) { anchor = [beats, n]; latest = null; }
  else { beatMs = limit((n - anchor[1]) / (beats - anchor[0]), 60, 3000); if (beats - anchor[0] >= 1) anchor = [beats, n]; }
  lastTick = n; lastBeats = beats;
  if (P.play !== 1 || at % size) return;
  k = (k % 8 + 8) % 8;
  show("step", [k]);
  if (!hits(k)) return;
  if (next) swingHand();
  var step = beatMs * size / 4, late = k % 2 ? (P.swing / 50 - 1) * step : 0;
  next = { up: P.way === 1 ? false : P.way === 2 ? true : k % 2 === 1, t: n + P.wait + late, longest: step * 0.9, count: at % 64 };
  if (P.wait > 0) hand.schedule(P.wait); else swingHand();         // Wait lets a chord change on the beat arrive before the stroke
}
function swingHand() {
  var s = next, list = heldNotes();
  hand.cancel(); next = null; latest = s;
  if (!s || P.play !== 1) return;
  count = s.count; fresh = []; gather.cancel();
  if (list.length) stroke(list, s.up, s.t, s.longest, 0, P.up_notes);
}

// ---- controls
function changed(id) {
  if (id === "seed") count = 0;
  if (id === "play" && fresh.length && P.play === 2) { fresh = []; gather.cancel(); }
}
// Max calls this when the device is deleted.
function notifydeleted() { for (var p in out) if (out[p].on) send(p, 0, Math.max(0, out[p].at - now()) + 1); }
