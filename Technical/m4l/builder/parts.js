// Pieces that several device scripts share. A script asks for them with a line "// @use name name", and the builder puts them in
// front of it, with the pieces they need themselves (after the colon). Plain ES5, because the js engine of Live 12.0 has no more.

// ==== dice
// 0 to 1, the same every time for the same three whole numbers. P.seed chooses the row. Park and Miller's multiplier (1988) and
// Marsaglia's xorshift (2003).
function dice(kind, slot, take) {
  var x = 1 + P.seed * 8 + kind, more = [slot, take, 0], i;
  for (i = 0; i < 3; i++) {
    x = (x * 48271 + (more[i] & 0xffffff) * 16807 + 11) % 2147483647;
    x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0;
  }
  return x / 4294967296;
}

// ==== chance
// 0 to 1 from P.seed and two whole numbers: Jenkins' one-at-a-time hash (Dr. Dobb's Journal, 1997).
function chance(a, b) {
  var bytes = [P.seed, a & 255, a >> 8 & 255, b & 255], h = 0, i;
  for (i = 0; i < 4; i++) { h = h + bytes[i] | 0; h = h + (h << 10) | 0; h ^= h >>> 6; }
  h = h + (h << 3) | 0; h ^= h >>> 11; h = h + (h << 15) | 0;
  return (h >>> 0) / 4294967296;
}

// ==== tempo
// Live's tempo, and its scale if the device has a variable songScale. The Live API answers only once the device has loaded, so ask
// until it does. A device that must act on a change defines songMoved(name).
var bpm = 120, known = false, watching = [], tries = 0, asker = new Task(ask, this);
asker.schedule(500);
function ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }
function ask() {
  if (!Number(new LiveAPI(null, "live_set").id)) { if (++tries < 60) asker.schedule(1000); return; }
  watch("tempo", function (v) { if (v[0] > 0) { bpm = v[0]; known = true; return true; } });
  if (typeof songScale === "undefined") return;
  watch("root_note", function (v) { if (v[0] >= 0) { songRoot = v[0]; return true; } });
  watch("scale_intervals", function (v) { if (v.length) { songScale = v; return true; } });
}
function watch(name, got) {
  var api = new LiveAPI(function (a) { if (a[0] === name && got([].slice.call(a, 1)) && typeof songMoved === "function") songMoved(name); }, "live_set");
  api.property = name; watching.push(api);
}

// ==== steps: tempo
// A step clock and its voices. The device defines RATE and P.rate, P.swing, onStep(n), pick(n), wanted(), fingers and picture(n);
// keysMoved() says that keys changed.
// Each tick plans the notes of the next 1/16 beat and hands them to Max's scheduler with their delay, so steps between ticks
// stay exact. A note ends by the same clock; if the clock stops, a watchdog ends everything that sounds.
var CLOCK = 1 / 16, RACE = 4, SLACK = 12;
var running = false, freeing = false, freeBeat = 0, freeDue = 0, until = null, here = 0, lag = 0, out = {}, struck = null, heard = null;
var dog = new Task(stopped, this), freer = new Task(freeStep, this), settle = new Task(settled, this);
function delayOf(beat) { return lag + ms(Math.max(0, beat - here)); }

function tick(beats) {
  var t = now(), b;
  if (!known && heard && typeof max.time === "number") { b = (beats - heard[0]) * 60000 / (t - heard[1]); if (b >= 20 && b <= 999) bpm = b; }
  heard = [beats, t];
  if (freeing) { freer.cancel(); freeing = false; }
  if (!running && typeof begun === "function") begun();                              // Play was pressed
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
// Everything back to rest, without sending: the device is off, and what sounded has been ended already.
function calm() { running = freeing = false; until = struck = heard = null; out = {}; dog.cancel(); freer.cancel(); settle.cancel(); }

// ==== overlap: tempo
// Voices that are planned ahead and may overlap.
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

// ==== chords
// For MIDI tools: pitch class, order in time, and notes that start together (within 0.06 beats: a played chord). `notes` are in order.
var TOGETHER = 0.06;
function pc(v) { return ((v % 12) + 12) % 12; }
function byStart(a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; }
function chords(notes) {
  var out = [], i, g;
  for (i = 0; i < notes.length; i++) { g = out[out.length - 1]; if (g && notes[i].start_time - g[0].start_time < TOGETHER) g.push(notes[i]); else out.push([notes[i]]); }
  return out;
}

// ==== key: chords
// The key guess correlates how long each pitch class sounds with a profile per key, after Krumhansl and Schmuckler (Krumhansl,
// "Cognitive Foundations of Musical Pitch", 1990). The profile is our own plain ranking of tonic, fifth, third, other scale notes, outside notes.
var MAJOR_KEY = [6, 0, 2.5, 0, 4, 2.5, 0, 5, 0, 2.5, 0, 2.5], MINOR_KEY = [6, 0, 2.5, 4, 0, 2.5, 0, 5, 2.5, 0, 2.5, 1.5];
// Returns { root, minor (0 or 1), inside: the pitch classes that fit }, or null if there are fewer than three pitch classes. `notes` are in order.
function guessKey(notes) {
  var groups = chords(notes), w = [], best = null, k, m, r, i, j, total = 0;
  for (k = 0; k < 12; k++) w.push(0);
  for (i = 0; i < groups.length; i++) for (j = 0; j < groups[i].length; j++) { var d = Math.min(4, groups[i][j].duration); w[pc(groups[i][j].pitch)] += d; total += d; }
  if (w.filter(function (x) { return x > 0; }).length < 3) return null;
  w[pc(groups[0][0].pitch)] += total / 24; w[pc(groups[groups.length - 1][0].pitch)] += total / 12;     // the first and last lowest note hint at the tonic
  for (m = 0; m < 2; m++) for (r = 0; r < 12; r++) {
    var p = m ? MINOR_KEY : MAJOR_KEY, a = 0, b = 0, ab = 0, aa = 0, bb = 0;
    for (k = 0; k < 12; k++) { a += w[k] / 12; b += p[k] / 12; }
    for (k = 0; k < 12; k++) { var x = w[k] - a, y = p[pc(k - r)] - b; ab += x * y; aa += x * x; bb += y * y; }
    var score = aa > 0 ? ab / Math.sqrt(aa * bb) : 0;
    if (!best || score > best.score + 1e-9) best = { root: r, minor: m, score: score };
  }
  best.inside = (best.minor ? [0, 2, 3, 5, 7, 8, 9, 10, 11] : [0, 2, 4, 5, 7, 9, 11]).map(function (v) { return pc(v + best.root); });
  return best;
}

// ==== single
// Two notes that land on one pitch at the same time become one, and each note ends before its pitch starts again.
function single(notes) {
  var last = {}, gone = [];
  notes.forEach(function (n, i) {
    var p = n.mute ? null : last[n.pitch];
    if (p && n.start_time - p.start_time < 1 / 64) { p.duration = Math.max(p.duration, n.duration); p.velocity = Math.max(p.velocity, n.velocity); gone[i] = true; return; }
    if (p && p.start_time + p.duration > n.start_time) p.duration = n.start_time - p.start_time;
    if (!n.mute) last[n.pitch] = n;
  });
  return notes.filter(function (n, i) { return !gone[i]; });
}

// ==== stack
// Generated notes: the same pitch must not sound twice at once. Of two that start together the one with more `by` stays, "velocity" or "duration".
function noOverlap(list, by) {
  var last = {}, out = [];
  list.sort(function (a, b) { return a.start_time - b.start_time || b[by] - a[by]; });
  for (var i = 0; i < list.length; i++) {
    var n = list[i], p = last[n.pitch];
    if (p && n.start_time - p.start_time < 1e-6) continue;
    if (p) p.duration = Math.min(p.duration, n.start_time - p.start_time);
    last[n.pitch] = n; out.push(n);
  }
  return out;
}

// ==== lift
// Ends each note before the same pitch starts again.
function lift(notes) {
  var next = {}, late = notes.slice().sort(function (a, b) { return b.start_time - a.start_time; });
  for (var i = 0; i < late.length; i++) {
    var n = late[i], s = next[n.pitch];
    if (s !== undefined && n.start_time + n.duration > s) n.duration = Math.max(1 / 256, s - n.start_time);
    next[n.pitch] = n.start_time;
  }
}
