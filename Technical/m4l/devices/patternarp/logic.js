// An arpeggiator with a written order. The pattern, the octaves and the accents are cycles of independent length, all read from
// one step number, so they drift against each other and always find their place again: polymeter, as in Toussaint,
// The Geometry of Musical Rhythm, 2013, chapter 4 on cyclic patterns.
// Random numbers: a hash of the step, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var RATE = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125], LETTER = "abcdefghijklmnop";
var fingers = [], pool = [], origin = null;                     // keys down; the chord, sorted by pitch; the beat Restart counts from

function mod(a, b) { return ((a % b) + b) % b; }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
// 0 to 1, the same every time for the same three whole numbers.
function dice(kind, slot, take) {
  var x = 1 + P.seed * 8 + kind, more = [slot, take, 0], i;
  for (i = 0; i < 3; i++) {
    x = (x * 48271 + (more[i] & 0xffffff) * 16807 + 11) % 2147483647;
    x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0;
  }
  return x / 4294967296;
}

// ---- what one step plays
function place(n) { return n - (P.restart && origin !== null ? Math.round(origin / RATE[P.rate]) : 0); }
// The notes of step n, [] for a rest, null if no chord is held.
function pick(n) {
  if (!pool.length) return null;
  if (origin === null) origin = n * RATE[P.rate];
  var k = place(n), v = P["step_" + LETTER.charAt(mod(k + P.shift, P.length))], up = 12 * mod(Math.floor(k / P.length), P.octaves), list = [], i;
  if (!v || dice(0, k, 0) >= P.chance / 100) return [];
  for (i = v > 8 ? 0 : v - 1; i < (v > 8 ? pool.length : v); i++) add(list, pool[i % pool.length], 12 * Math.floor(i / pool.length) + up, k);
  return list;
}
function add(list, key, up, k) {
  var p = key.pitch + up, a = P.accent / 100, v = key.velocity;
  while (p > 127) p -= 12;
  if (P.accent_len) v = mod(k, P.accent_len) ? v * (1 - 0.5 * a) : v + (127 - v) * a;
  if (!has(list, p)) list.push({ pitch: p, velocity: limit(Math.round(v), 1, 127), length: RATE[P.rate] * P.gate / 100 });
}
function wanted() { return pool.length > 0; }
function onStep(n) { if (pool.length && origin === null) origin = n * RATE[P.rate]; if (pool.length) picture(n); }

// ---- the display: place in the pattern, how far the accents have drifted against it, size of the chord
function picture(n) {
  var k = n < 0 ? 0 : place(n), at = mod(k, P.length);
  show("now", [n < 0 ? -1 : at, P.accent_len ? mod(k - at, P.accent_len) : 0, pool.length]);
}

// ---- keys
function onNote(pitch, velocity) {
  var i = fingers.indexOf(pitch), j = 0;
  if (i >= 0) fingers.splice(i, 1);
  if (velocity > 0) {
    if (!fingers.length) { origin = null; if (P.latch) pool = []; }
    fingers.push(pitch); drop(pitch);
    while (j < pool.length && pool[j].pitch < pitch) j++;
    pool.splice(j, 0, { pitch: pitch, velocity: velocity });
  } else if (!P.latch) drop(pitch);
  keysMoved();
}
function drop(pitch) { for (var i = pool.length - 1; i >= 0; i--) if (pool[i].pitch === pitch) pool.splice(i, 1); }
function changed(id) {
  if (id === "latch" && !P.latch) pool = pool.filter(function (x) { return fingers.indexOf(x.pitch) >= 0; });
  if (!running && !freeing) picture(-1);
}

// ---- clock and voices, the same in Deja and Rungs
// Each tick plans the notes of the next 1/16 beat and hands them to Max's scheduler with their delay, so steps between ticks
// stay exact. A note ends by the same clock; if the clock stops, a watchdog ends everything that sounds.
var CLOCK = 1 / 16, RACE = 4, SLACK = 12;
var bpm = 120, known = false, heard = null;
var running = false, freeing = false, freeBeat = 0, freeDue = 0, until = null, here = 0, lag = 0, out = {}, struck = null, watching = [], tries = 0;
var dog = new Task(stopped, this), freer = new Task(freeStep, this), settle = new Task(settled, this), asker = new Task(ask, this);
asker.schedule(500);
function now() { return typeof max.time === "number" ? max.time : Date.now(); }
function ms(beats) { return beats * 60000 / bpm; }
function delayOf(beat) { return lag + ms(Math.max(0, beat - here)); }

// Live's tempo. The Live API answers only once the device has loaded, so ask until it does.
function ask() {
  if (Number(new LiveAPI(null, "live_set").id)) {
    watch("tempo", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; } });
  } else if (++tries < 60) asker.schedule(1000);
}
function watch(name, got) {
  var api = new LiveAPI(function (a) { if (a[0] === name) got([].slice.call(a, 1)); }, "live_set");
  api.property = name; watching.push(api);
}

tick.immediate = 1;
function tick(beats) {
  var t = now(), b;
  if (!known && heard && typeof max.time === "number") { b = (beats - heard[0]) * 60000 / (t - heard[1]); if (b >= 20 && b <= 999) bpm = b; }
  heard = [beats, t];
  if (freeing) { freer.cancel(); freeing = false; }
  if (!running) origin = null;                                                     // Play starts the pattern anew, with Restart
  running = true;
  dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK)));
  advance(beats, 0);
}
function advance(beats, base) {
  var from = beats, p;
  if (until === null) from = beats - CLOCK - 0.001;                               // the first tick after Play may come one late
  else if (beats > until - CLOCK / 2 && beats < until + 0.5) from = until;
  else for (p in out) out[p].end += beats - until;                                    // a jump: notes keep the length they have left
  until = beats + CLOCK; here = beats; lag = base;
  var size = RATE[P.rate], n, beat;
  for (n = Math.floor(from / size) - 1; n * size < until; n++) {
    beat = (n + (mod(n, 2) ? (P.swing - 50) / 50 : 0)) * size;
    if (beat < from - 1e-6 || beat >= until - 1e-6) continue;
    onStep(n);
    struck = { n: n, beat: beat, at: now() + delayOf(beat), notes: pick(n) };
    for (var i = 0; struck.notes && i < struck.notes.length; i++) strike(struck.notes[i], beat, delayOf(beat));
  }
  release(until - 1e-6);
}
function strike(x, beat, delay) {
  release(beat + 1e-6);
  if (out[x.pitch]) end(x.pitch, delay - 1);
  send(x.pitch, x.velocity, delay); out[x.pitch] = { end: beat + Math.max(0.01, x.length), at: now() + delay };
}
// An end can never overtake its own start, which may still be waiting in Max's scheduler.
function end(pitch, delay) { send(pitch, 0, Math.max(0, delay, out[pitch].at - now() + 1)); delete out[pitch]; }
function release(limit) { for (var p in out) if (out[p].end <= limit) end(+p, delayOf(out[p].end)); }
function silence() { for (var p in out) end(+p, 0); }
function stopped() { running = false; until = null; struck = null; silence(); picture(-1); if (fingers.length) startFree(); }

// A key and a tick at the same instant can arrive in either order. If the key comes second, play its step again.
function keysMoved() {
  if (running || freeing) {
    if (struck && now() - struck.at <= (struck.notes ? RACE : Math.min(60, 0.4 * ms(RATE[P.rate])))) { settle.cancel(); settle.schedule(1); }
  } else startFree();
}
function settled() {
  if (!struck) return;
  var old = struck.notes || [], fresh = pick(struck.n) || [], wait = Math.max(0, struck.at - now()), i;
  for (i = 0; i < old.length; i++) if (!has(fresh, old[i].pitch) && out[old[i].pitch]) end(old[i].pitch, wait);
  for (i = 0; i < fresh.length; i++) if (!has(old, fresh[i].pitch)) strike(fresh[i], struck.beat, wait);
  struck.notes = fresh;
}
function has(list, pitch) { for (var i = 0; i < list.length; i++) if (list[i].pitch === pitch) return true; return false; }

// With Live stopped there are no ticks, so keys start a clock of our own. Tasks are late by a few ms; SLACK hides that.
function startFree() {
  if (running || freeing || !wanted()) return;
  freeing = true; until = null; freeBeat = 0; freeDue = now() + 10; freer.schedule(10);
}
function freeStep() {
  var p, left = false;
  for (p in out) left = true;
  if (running || (!wanted() && !left)) { freeing = false; until = null; return; }
  if (now() - freeDue > 100) freeDue = now();
  advance(freeBeat, Math.max(0, freeDue + SLACK - now()));
  freeBeat += CLOCK; freeDue += ms(CLOCK);
  freer.schedule(Math.max(1, freeDue - now()));
}
