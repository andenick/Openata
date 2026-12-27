// Echoes of notes. Spacing with Bounce is a geometric series, as the times between impacts of a ball that keeps the same share of
// its speed at every bounce (any mechanics textbook, coefficient of restitution).
// Random numbers: a hash of note and echo, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var BEATS = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 2 / 3, 0.75, 1, 1.5, 2], SHARE = [0, 0.25, 0.5, 1], LONGEST = 20000, CLOSEST = 12, SAME = 6;
var held = {}, count = 0, burst = 0, last = 60, lastAt = 0, running = false, heard = null, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11];

function mod(a, b) { return ((a % b) + b) % b; }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function dice(kind, slot, take) {
  var x = 1 + P.seed * 8 + kind, more = [slot, take, 0], i;
  for (i = 0; i < 3; i++) {
    x = (x * 48271 + (more[i] & 0xffffff) * 16807 + 11) % 2147483647;
    x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0;
  }
  return x / 4294967296;
}

// ---- the trail of one note: a list of [delay in ms, pitch, velocity, time to the next echo], without side effects
function trail(pitch, velocity, number) {
  var list = [], gap = P.time ? ms(BEATS[P.time]) : P.free, ratio = Math.pow(1 / 0.6, P.bounce / 100), at = 0, k, p, v = velocity, walk;
  for (k = 1; k <= P.repeats; k++) {
    at += gap; gap *= ratio; v *= P.feedback / 100;
    if (at > LONGEST || gap / ratio < CLOSEST || v < 0.5) break;
    walk = P.turn - Math.abs(mod(k, 2 * P.turn) - P.turn);
    p = P.unit ? pitch + walk * P.step : climb(pitch, walk * P.step);
    if (p < 0 || p > 127 || dice(0, number, k) >= P.chance / 100) continue;
    list.push([at, p, limit(Math.round(P.accent && k % P.accent === 0 ? velocity : v), 1, 127), gap]);
  }
  return list;
}
// Moves by notes of Live's scale. A note outside the scale sets out from the scale note below it.
function climb(pitch, steps) {
  if (!steps) return pitch;
  var set = songScale, n = set.length, from = mod(pitch - songRoot, 12), i = n - 1, base = pitch - from;
  while (i > 0 && set[i] > from) i--;
  if (set[i] > from) { i = n - 1; base -= 12; }
  i += steps;
  return base + set[mod(i, n)] + 12 * Math.floor(i / n);
}

function onNote(pitch, velocity) {
  var old = held[pitch], i, list, x, mine = [];
  // Echoes that last as played end after the same delay with which they began, so moving Time under a held key is safe. They end
  // 1 ms early, so that a repeated note never leaves an end and a start on one instant for Max to order.
  if (old) { for (i = 0; i < old.length; i++) finish(old[i][0], old[i][1] ? old[i][1] - 1 : 0); delete held[pitch]; }
  if (!velocity) return;
  if (now() - lastAt > 60) burst = 0;
  burst++; list = trail(pitch, velocity, count++); last = pitch; lastAt = now();
  if (P.dry) mine.push([begin(pitch, velocity, 0), 0]);
  for (i = 0; i < list.length; i++) {
    if (taken(list[i][1], lastAt + list[i][0])) continue;       // another echo of this pitch falls on the same moment
    x = begin(list[i][1], list[i][2], list[i][0]);
    if (P.length) finish(x, list[i][0] + list[i][3] * SHARE[P.length] - 1); else mine.push([x, list[i][0]]);
  }
  held[pitch] = mine;
  picture(list);
}
function taken(pitch, at) { for (var l = plan[pitch] || [], i = 0; i < l.length; i++) if (Math.abs(l[i].at - at) < SAME) return true; return false; }

// ---- clock: tells when Live starts, and the tempo if Live's own report is missing
tick.immediate = 1;
function tick(beats) {
  var t = now(), b;
  if (!known && heard && typeof max.time === "number") { b = (beats - heard[0]) * 60000 / (t - heard[1]); if (b >= 20 && b <= 999) bpm = b; }
  if (!running) count = t - lastAt > 60 ? 0 : burst;            // notes that came with Play itself have been counted already
  running = true; heard = [beats, t];
  dog.cancel(); dog.schedule(Math.max(400, 3 * ms(0.5)));
}
function stopped() { running = false; heard = null; count = 0; }

// ---- the display: the trail of the last note
function picture(list) { var flat = [last], i; for (i = 0; i < list.length; i++) flat.push(list[i][0], list[i][1] - last, list[i][2] / 127); show("trail", flat); }
function changed() { picture(trail(last, 100, count)); }

// ---- voices, the same in Condition and Ripple
// Everything goes to Max's scheduler at once with its delay, so timing does not depend on this script being quick. Every planned
// start is remembered: before each start on a pitch that may still sound goes an end, and an end is left out if a newer start
// has taken over by then. So starts and ends of one pitch always alternate, whatever overlaps.
var plan = {};
function begin(pitch, velocity, delay) {
  var from = now(), t = from + delay, list = plan[pitch] || [], keep = [], next = null, prior = 0, x = { pitch: pitch, at: t, end: null, least: 1, cut: false }, i, o;
  for (i = 0; i < list.length; i++) {
    o = list[i]; if (o.end !== null && o.end < from) continue;
    keep.push(o);
    if (o.at > t) { if (!next || o.at < next.at) next = o; } else { prior = Math.max(prior, o.at - from + 0.01); if (o.end === null || o.end >= t - 1) x.cut = true; }
  }
  if (x.cut) send(pitch, 0, Math.min(delay, Math.max(0, delay - 1, prior)));
  send(pitch, velocity, delay);
  if (next && (!next.cut || next.at - t <= 1)) { next.cut = true; send(pitch, 0, Math.max(delay, next.at - from - 1)); }
  keep.push(x); plan[pitch] = keep;
  return x;
}
function finish(x, delay) {
  if (x.end !== null) return;
  var t = Math.max(now() + delay, x.at + x.least), list = plan[x.pitch], mine = list.indexOf(x), i;
  x.end = t;
  for (i = 0; i < list.length; i++) if (list[i].at <= t && (list[i].at > x.at || (list[i].at === x.at && i > mine))) return;
  send(x.pitch, 0, t - now());
}

// ---- Live's tempo and scale. The Live API answers only once the device has loaded, so ask until it does.
var bpm = 120, known = false, watching = [], tries = 0, dog = new Task(stopped, this), asker = new Task(ask, this);
asker.schedule(500);
function now() { return typeof max.time === "number" ? max.time : Date.now(); }
function ms(beats) { return beats * 60000 / bpm; }
function ask() {
  if (Number(new LiveAPI(null, "live_set").id)) {
    watch("tempo", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; changed(); } });
    watch("root_note", function (v) { if (v[0] >= 0) { songRoot = v[0]; changed(); } });
    watch("scale_intervals", function (v) { if (v.length) { songScale = v; changed(); } });
  } else if (++tries < 60) asker.schedule(1000);
}
function watch(name, got) {
  var api = new LiveAPI(function (a) { if (a[0] === name) got([].slice.call(a, 1)); }, "live_set");
  api.property = name; watching.push(api);
}
