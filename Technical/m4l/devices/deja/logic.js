// A looped random sequence: each step of a ring is kept or drawn again as it comes round.
// Methods: chance operations and looped random registers, Dodge and Jerse, Computer Music, 2nd ed. 1997, chapter 11.
// Pitches: inverse of the triangular distribution, Devroye, Non-Uniform Random Variate Generation, 1986, II.2.
// Random numbers: a hash of the place in the loop, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var RATE = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125];
var SCALES = [null, [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 3, 5, 6, 7, 10]];
var fingers = [], centre = P.root, age = [], visits = [], ring = [], current = { slot: 0, take: 0, fresh: 0 };
var songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11];
// @use dice steps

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
function songMoved(name) { if (name !== "tempo") changed(); }
function forget() { fingers = []; calm(); picture(-1); }
refill();
