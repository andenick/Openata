// Per-note conditions. Each pitch counts its own notes; a decision is a hash of seed, pitch and count, so it repeats.
// Random numbers: Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var SPAN = [0.125, 0.25, 1 / 3, 0.5, 1], TURN = [0, 4, 8, 16], CLOCK = 1 / 16;
var counts = {}, burst = {}, held = {}, last = 42, lastAt = 0, running = false, song = 0, songAt = 0, waiting = [], asked = false, later = new Task(flush, this), dog = new Task(stopped, this);
// @use dice overlap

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
function tick(beats) {
  var t = now(), b;
  if (!known && running && typeof max.time === "number") { b = (beats - song) * 60000 / (t - songAt); if (b >= 20 && b <= 999) bpm = b; }
  if (!running) counts = t - lastAt > 60 ? {} : burst;          // notes that came with Play itself have been counted already
  running = true; song = beats; songAt = t;
  if (waiting.length) flush();
  dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK)));
}
function stopped() { running = false; counts = {}; picture(-1); }
function forget() { held = {}; plan = {}; burst = {}; waiting = []; later.cancel(); dog.cancel(); stopped(); }

// ---- the display: the turns of the cycle, and what the next notes of the last pitch will do
function picture(count, now_) {
  var list = [count < 0 ? -1 : mod(turnOf(count), P.cycle)], from = count < 0 ? counts[last] || 0 : count, i, d;
  for (i = 0; i < P.cycle; i++) list.push(open(i) || P.fill ? 1 : 0);
  show("cycle", list); list = [];
  for (i = 0; i < 12; i++) { d = !i && now_ ? now_ : decide(last, 90, from + i, P.count ? -1 : from + i); list.push(d[0], d[1]); }
  show("ahead", list);
}
function changed() { picture(-1); }

