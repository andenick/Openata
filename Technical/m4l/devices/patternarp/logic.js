// An arpeggiator with a written order. The pattern, the octaves and the accents are cycles of independent length, all read from
// one step number, so they drift against each other and always find their place again: polymeter, as in Toussaint,
// The Geometry of Musical Rhythm, 2013, chapter 4 on cyclic patterns.
// Random numbers: a hash of the step, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var RATE = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125], LETTER = "abcdefghijklmnop";
var fingers = [], pool = [], origin = null;                     // keys down; the chord, sorted by pitch; the beat Restart counts from
// @use dice steps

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
function begun() { origin = null; }                              // Play starts the pattern anew, with Restart
function forget() { fingers = []; pool = []; origin = null; calm(); picture(-1); }
