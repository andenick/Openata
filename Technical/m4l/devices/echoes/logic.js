// Echoes of notes. Spacing with Bounce is a geometric series, as the times between impacts of a ball that keeps the same share of
// its speed at every bounce (any mechanics textbook, coefficient of restitution).
// Random numbers: a hash of note and echo, from Park and Miller's multiplier (1988) and Marsaglia's xorshift (2003).
var BEATS = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 2 / 3, 0.75, 1, 1.5, 2], SHARE = [0, 0.25, 0.5, 1], LONGEST = 20000, CLOSEST = 12, SAME = 6;
var held = {}, count = 0, burst = 0, last = 60, lastAt = 0, running = false, heard = null, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11], dog = new Task(stopped, this);
// @use dice overlap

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
function tick(beats) {
  var t = now(), b;
  if (!known && heard && typeof max.time === "number") { b = (beats - heard[0]) * 60000 / (t - heard[1]); if (b >= 20 && b <= 999) bpm = b; }
  if (!running) count = t - lastAt > 60 ? 0 : burst;            // notes that came with Play itself have been counted already
  running = true; heard = [beats, t];
  dog.cancel(); dog.schedule(Math.max(400, 3 * ms(0.5)));
}
function stopped() { running = false; heard = null; count = 0; }
function songMoved() { changed(); }
function forget() { held = {}; plan = {}; burst = 0; dog.cancel(); stopped(); }

// ---- the display: the trail of the last note
function picture(list) { var flat = [last], i; for (i = 0; i < list.length; i++) flat.push(list[i][0], list[i][1] - last, list[i][2] / 127); show("trail", flat); }
function changed() { picture(trail(last, 100, count)); }

