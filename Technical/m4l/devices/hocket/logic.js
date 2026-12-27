// Hocket is the medieval practice of splitting one melody between voices (Sanders, "Hocket", New Grove Dictionary of Music, 1980).
// Shuffle: Fisher and Yates' method. Chance: Jenkins' one-at-a-time hash of seed and note number (Dr. Dobb's Journal, 1997).
// Every choice depends only on the settings and on how many notes came before, so copies in different Rack chains agree.
//
// No stuck notes: `voices` remembers what each key started, `sounding_` counts how many of them share a pitch.
var voices = {}, tails = [], sounding_ = {}, count = 0, recent = [];
var lastTick = -1e9, lastBeats = 0, anchor = [0, 0], beatMs = 500, round = -1, lastNote = -1e9, BARS = [0, 1, 2, 4, 8];
var fade = new Task(endFirst);

function now() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function chance(a, b) {
  var bytes = [P.seed, a & 255, a >> 8 & 255, b & 255], h = 0, i;
  for (i = 0; i < 4; i++) { h = h + bytes[i] | 0; h = h + (h << 10) | 0; h ^= h >>> 6; }
  h = h + (h << 3) | 0; h ^= h >>> 11; h = h + (h << 15) | 0;
  return (h >>> 0) / 4294967296;
}

// ---- which part
function taken(i) {                                                // the part of turn i
  var n = P.parts, r = Math.floor(i / n), k = i % n, order, j, swap;
  if (P.turn === 1) return n - 1 - k;
  if (P.turn === 2) { k = i % (2 * n - 2); return k < n ? k : 2 * n - 2 - k; }
  if (P.turn === 3) {
    order = []; for (j = 0; j < n; j++) order.push(j);
    for (j = n - 1; j > 0; j--) { k = Math.floor(chance(r, 100 + j) * (j + 1)); swap = order[j]; order[j] = order[k]; order[k] = swap; }
    return order[i % n];
  }
  return k;
}
function drawn(r) {                                                // weights rise evenly from part to part, by up to 6 to 1 between neighbours
  var n = P.parts, w = Math.pow(6, P.favour / 100), sum = 0, k, x = 1;
  for (k = 0; k < n; k++) { sum += x; x *= w; }
  for (r *= sum, k = 0, x = 1; k < n - 1; k++) { if (r < x) return k; r -= x; x *= w; }
  return n - 1;
}
function deal(p, v, beat) {
  var i = Math.floor(count / P.run), n = P.parts;
  if (P.rule === 1) return drawn(chance(i, 1));
  if (P.rule === 2) return limit(Math.floor((p - P.middle) / P.band + n / 2), 0, n - 1);
  if (P.rule === 3) return Math.floor((v - 1) * n / 127);
  if (P.rule === 4 && beat !== null) return taken(Math.floor(stepOf(beat) / P.run));
  return taken(i);
}
function stepOf(beat) { var bars = BARS[P.restart], s = Math.max(0, Math.round(beat * 4)); return bars ? s % (bars * 16) : s; }

// ---- where Live is. A note on the beat may arrive just before the tick, so its place is worked out from the time.
function tick(beats) {
  var n = now();
  if (Math.abs(n - lastTick) > 1000 || beats <= lastBeats) {
    anchor = [beats, n];
    if (Math.abs(n - lastNote) > 60) { count = 0; round = -1; } else round = roundOf(beats);        // a note at the very start may be a little ahead of the tick
  }
  else { beatMs = limit((n - anchor[1]) / (beats - anchor[0]), 60, 3000); if (beats - anchor[0] >= 1) anchor = [beats, n]; }
  lastTick = n; lastBeats = beats;
}
function place() { var d = now() - lastTick; return Math.abs(d) < 1000 ? lastBeats + limit(d / beatMs, 0, 0.5) : null; }
function roundOf(beat) { return P.restart ? Math.floor((beat + 0.06) / (BARS[P.restart] * 4)) : 0; }
function restart(beat) {
  var n = now(), r;
  if (beat === null) { if (Math.abs(n - lastNote) > 2000) count = 0; }
  else { r = roundOf(beat); if (r !== round) { count = 0; round = r; } }
  lastNote = n;
}

// ---- playing
function on(p, v) { if (sounding_[p]) send(p, 0); sounding_[p] = (sounding_[p] || 0) + 1; send(p, v); }
function off(list) { for (var i = 0; i < list.length; i++) if (sounding_[list[i]] && !--sounding_[list[i]]) send(list[i], 0); }
function onNote(p, v) {
  var old = voices[p], beat, first, list = [], keep = [], i;
  if (old) { delete voices[p]; v > 0 || P.ring <= 0 ? off(old.outs) : linger(old); }
  if (v <= 0) return;
  beat = place(); restart(beat); first = deal(p, v, beat);
  var parts = [first];
  if (chance(count, 2) * 100 < P.double) parts.push((first + 1) % P.parts);
  for (i = 0; i < parts.length; i++) {
    if (P.part && P.part - 1 !== parts[i]) continue;
    for (var j = 0; j < tails.length; j++) if (tails[j].parts.indexOf(parts[i]) >= 0) off(tails[j].outs); else keep.push(tails[j]);
    tails = keep; keep = [];
    var q = inside(p + (P.part ? 0 : P.spread * (parts[i] - Math.floor((P.parts - 1) / 2))));
    if (list.indexOf(q) < 0) { list.push(q); on(q, level(v, parts[i])); }
  }
  if (list.length) voices[p] = { outs: list, parts: parts };
  count = (count + 1) % 100800;                                    // a multiple of every cycle: runs of 1 to 8, rounds of 2 to 10 turns
  recent.push(parts[0], parts.length > 1 ? parts[1] : -1, v); if (recent.length > 48) recent = recent.slice(3);
  show("deal", recent);
}
function inside(p) { while (p > 127) p -= 12; while (p < 0) p += 12; return p; }
function level(v, k) { var x = k / (P.parts - 1); return limit(Math.round(v * (1 - Math.abs(P.depth) / 100 * 0.7 * (P.depth > 0 ? x : 1 - x))), 1, 127); }
function linger(voice) {
  voice.until = now() + P.ring; tails.push(voice);
  tails.sort(function (a, b) { return a.until - b.until; });
  again();
}
function again() { if (tails.length) fade.schedule(Math.max(1, tails[0].until - now())); }
// Ends the first tail that is due, without asking the clock, so that a tail ends even if the clock misbehaves.
function endFirst() { var t = tails.shift(); if (t) off(t.outs); again(); }
function changed(id) { if (id === "seed") count = 0; }
// Max calls this when the device is deleted.
function notifydeleted() { for (var p in sounding_) if (sounding_[p]) send(p, 0); }
