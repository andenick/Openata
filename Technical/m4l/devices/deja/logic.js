// A looped random sequence: each step of a ring is kept or drawn again as it comes round.
// Methods: chance operations and looped random registers, Dodge and Jerse, Computer Music, 2nd ed. 1997, chapter 11.
// Pitches: inverse of the triangular distribution, Devroye, Non-Uniform Random Variate Generation, 1986, II.2.
// Random numbers: a hash of the place in the loop, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var RATE = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125];
var SCALES = [null, [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 3, 5, 6, 7, 10]];
var fingers = [], centre = P.root, age = [], visits = [], ring = [], current = { slot: 0, take: 0, fresh: 0 };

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
// take 0 is the melody of Seed. Without Evolve every pass is worked out from its place in the song alone.
function renew(n) {
  var slot = mod(n, P.length), pass = Math.floor(n / P.length), keep = P.lock / 100, fresh;
  if (P.evolve) {
    fresh = dice(4, slot, visits[slot] = (visits[slot] || 0) + 1) >= keep;
    if (fresh) age[slot] = (age[slot] || 0) + 1;
    return { slot: slot, take: age[slot] ? 1000 + age[slot] : 0, fresh: fresh ? 1 : 0 };
  }
  fresh = dice(5, slot, pass) >= keep;
  return { slot: slot, take: fresh ? 100000 + mod(pass, 1000000) : 0, fresh: fresh ? 1 : 0 };
}
function offset(slot, take) {                                   // triangle from -1 to 1 with its peak at Bias
  var u = dice(1, slot, take), c = P.bias / 100, x = u < (c + 1) / 2 ? -1 + Math.sqrt(u * 2 * (c + 1)) : 1 - Math.sqrt((1 - u) * 2 * (1 - c));
  return x * P.spread;
}
function pitchOf(slot, take) {
  var p = Math.round(centre + offset(slot, take)), set = P.tones ? SCALES[P.tones] : songScale, tonic = P.tones ? centre : songRoot, d, s;
  if (dice(3, slot, take) < P.pull / 100) for (d = 0; d < 12; d++) for (s = -1; s <= 1; s += 2) if (set.indexOf(mod(p + s * d - tonic, 12)) >= 0) return p + s * d;
  return p;
}
function plays(slot, take) { return dice(0, slot, take) < P.density / 100; }
// The notes of step n, [] for a rest, null if nobody asks for music.
function pick() {
  var s = current.slot, t = current.take, p = pitchOf(s, t);
  if (!fingers.length && (P.play || !running)) return null;
  if (!plays(s, t) || p < 0 || p > 127) return [];
  return [{ pitch: p, velocity: limit(Math.round(P.level * (1 - 0.7 * P.vary / 100 * dice(2, s, t))), 1, 127), length: RATE[P.rate] * P.gate / 100 }];
}
function wanted() { return fingers.length > 0; }
function onStep(n) { current = renew(n); ring[current.slot] = entry(current.slot, current.take, current.fresh); picture(current.slot); }

// ---- the display
function entry(slot, take, fresh) { return [plays(slot, take) ? limit(pitchOf(slot, take) - centre, -30, 30) : 99, fresh]; }
function picture(at) { var list = [at], i; for (i = 0; i < P.length; i++) list.push(ring[i][0], ring[i][1]); show("ring", list); }
function refill() { for (var i = 0; i < 32; i++) ring[i] = entry(i, P.evolve && age[i] ? 1000 + age[i] : 0, 0); }
function changed(id) {
  if (id === "seed" || id === "evolve") { age = []; visits = []; }
  if (id === "root") centre = P.root;
  refill(); picture(-1);
}

// ---- keys
function onNote(pitch, velocity) {
  var i = fingers.indexOf(pitch);
  if (i >= 0) fingers.splice(i, 1);
  if (velocity > 0) fingers.push(pitch);
  if (fingers.length) centre = fingers[fingers.length - 1];
  keysMoved();
}

// ---- clock and voices, the same in Deja and Rungs
// Each tick plans the notes of the next 1/16 beat and hands them to Max's scheduler with their delay, so steps between ticks
// stay exact. A note ends by the same clock; if the clock stops, a watchdog ends everything that sounds.
var CLOCK = 1 / 16, RACE = 4, SLACK = 12;
var bpm = 120, known = false, heard = null, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11];
var running = false, freeing = false, freeBeat = 0, freeDue = 0, until = null, here = 0, lag = 0, out = {}, struck = null, watching = [], tries = 0;
var dog = new Task(stopped, this), freer = new Task(freeStep, this), settle = new Task(settled, this), asker = new Task(ask, this);
asker.schedule(500);
function now() { return typeof max.time === "number" ? max.time : Date.now(); }
function ms(beats) { return beats * 60000 / bpm; }
function delayOf(beat) { return lag + ms(Math.max(0, beat - here)); }

// Live's tempo and scale. The Live API answers only once the device has loaded, so ask until it does.
function ask() {
  if (Number(new LiveAPI(null, "live_set").id)) {
    watch("tempo", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; } });
    watch("root_note", function (v) { if (v[0] >= 0) { songRoot = v[0]; changed(); } });
    watch("scale_intervals", function (v) { if (v.length) { songScale = v; changed(); } });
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
refill();
