// Per-note conditions. Each pitch counts its own notes; a decision is a hash of seed, pitch and count, so it repeats.
// Random numbers: Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var SPAN = [0.125, 0.25, 1 / 3, 0.5, 1], TURN = [0, 4, 8, 16], CLOCK = 1 / 16;
var counts = {}, burst = {}, held = {}, last = 42, lastAt = 0, running = false, song = 0, songAt = 0, waiting = [], asked = false, later = new Task(flush, this);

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

// ---- the decision, without any side effect
// The turn a note belongs to, or -1 if nothing counts turns now. A note up to 1/24 beat early belongs to the turn it leads into.
function turnOf(count) {
  if (!P.count) return count;
  if (!running) return -1;
  return Math.floor((song + limit((now() - songAt) / ms(1), 0, CLOCK) + 1 / 24) / TURN[P.count]);
}
function open(turn) { return P.cycle < 2 || turn < 0 || (mod(turn, P.cycle) === mod(P.turn - 1, P.cycle)) !== !!P.flip; }
// Returns [plays as written, number of hits].
function decide(pitch, velocity, count, turn) {
  var plays = P.fill || (open(turn) && (velocity >= P.safe || dice(0, pitch, count) < P.chance / 100));
  return [plays ? 1 : 0, plays && (P.fill || dice(1, pitch, count) < P.roll / 100) ? P.hits : 1];
}

function onNote(pitch, velocity) {
  var old = held[pitch], i, count, d, gap, v;
  if (old) { finish(old, 0); delete held[pitch]; }
  if (!velocity) { for (i = 0; i < waiting.length; i++) if (waiting[i][0] === pitch) { flush(); onNote(pitch, 0); } return; }
  // The first note after Play can arrive just before the first tick tells the position. Give the tick 3 ms to come.
  if (!running && !asked && P.count && P.cycle > 1) { waiting.push([pitch, velocity]); later.schedule(3); return; }
  if (pitch < P.low || pitch > P.high) { held[pitch] = begin(pitch, velocity, 0); return; }
  count = counts[pitch] || 0; counts[pitch] = count + 1; last = pitch;
  if (now() - lastAt > 60) burst = {};
  burst[pitch] = (burst[pitch] || 0) + 1; lastAt = now();
  d = decide(pitch, velocity, count, turnOf(count));
  picture(count, d);
  if (!d[0]) {
    if (P.other === 1) velocity = Math.max(1, Math.round(velocity / 3));
    v = pitch + [0, 0, 12, -12][P.other];
    held[pitch] = P.other ? begin(v < 0 || v > 127 ? pitch : v, velocity, 0) : null;
    return;
  }
  gap = ms(SPAN[P.span]) / d[1];
  for (i = 0; i < d[1]; i++) {
    v = begin(pitch, hitVelocity(velocity, i, d[1]), i * gap);
    if (i < d[1] - 1) finish(v, (i + 0.6) * gap); else { v.least = d[1] > 1 ? 0.6 * gap : 1; held[pitch] = v; }
  }
}
function flush() { var list = waiting, i; waiting = []; asked = true; for (i = 0; i < list.length; i++) onNote(list[i][0], list[i][1]); asked = false; }
function hitVelocity(v, i, n) {
  if (n < 2) return v;
  var x = i / (n - 1), s = P.shape / 100;
  return limit(Math.round(v * (1 - 0.8 * (s < 0 ? -s * x : s * (1 - x)))), 1, 127);
}

// ---- clock: only the position and whether Live plays
tick.immediate = 1;
function tick(beats) {
  var t = now(), b;
  if (!known && running && typeof max.time === "number") { b = (beats - song) * 60000 / (t - songAt); if (b >= 20 && b <= 999) bpm = b; }
  if (!running) counts = t - lastAt > 60 ? {} : burst;          // notes that came with Play itself have been counted already
  running = true; song = beats; songAt = t;
  if (waiting.length) flush();
  dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK)));
}
function stopped() { running = false; counts = {}; picture(-1); }

// ---- the display: the turns of the cycle, and what the next notes of the last pitch will do
function picture(count, now_) {
  var list = [count < 0 ? -1 : mod(turnOf(count), P.cycle)], from = count < 0 ? counts[last] || 0 : count, i, d;
  for (i = 0; i < P.cycle; i++) list.push(open(i) || P.fill ? 1 : 0);
  show("cycle", list); list = [];
  for (i = 0; i < 12; i++) { d = !i && now_ ? now_ : decide(last, 90, from + i, P.count ? -1 : from + i); list.push(d[0], d[1]); }
  show("ahead", list);
}
function changed() { picture(-1); }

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

// ---- Live's tempo. The Live API answers only once the device has loaded, so ask until it does.
var bpm = 120, known = false, watching = [], tries = 0, dog = new Task(stopped, this), asker = new Task(ask, this);
asker.schedule(500);
function now() { return typeof max.time === "number" ? max.time : Date.now(); }
function ms(beats) { return beats * 60000 / bpm; }
function ask() {
  if (Number(new LiveAPI(null, "live_set").id)) watch("tempo", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; } });
  else if (++tries < 60) asker.schedule(1000);
}
function watch(name, got) {
  var api = new LiveAPI(function (a) { if (a[0] === name) got([].slice.call(a, 1)); }, "live_set");
  api.property = name; watching.push(api);
}
