// The root of a chord: every note of the chord is tried, and scored by how strongly the others support it as a root. The weights for
// octave, fifth, major third, minor seventh and major second are 10, 5, 3, 2, 1, after Parncutt, "Revision of Terhardt's psychoacoustical
// model of the root(s) of a musical chord", Music Perception 6 (1988). Two additions of our own settle what the model leaves open:
// 1.5 for the lowest note, and 3 for the diminished fifth of a chord with a minor third and no perfect fifth.
//
// No stuck notes: `on_` lists for each part the pitches it started, `count_` how many parts share a pitch. Only those are ever released.
var W = [10, 0, 1, 0, 3, 0, 0, 5, 0, 0, 2, 0], NAMES = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
var CHORD = 1, BASS = 2, DRONE = 3, LEGATO = 120, SAME = 60;
var keys = {}, chord = {}, on_ = [null, [], [], []], count_ = {}, root = -1, loud = 100, liveKey = 0, lastTick = -1e9;
var settle = new Task(playBass), tail = new Task(endDrone), watchdog = new Task(stopped);

function now() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function size(o) { var n = 0, k; for (k in o) n++; return n; }

// ---- sending
function start(part, p, v) {
  if (P.part && P.part !== part || on_[part].indexOf(p) >= 0) return;
  if (count_[p]) send(p, 0);
  count_[p] = (count_[p] || 0) + 1; on_[part].push(p); send(p, limit(Math.round(v), 1, 127));
}
function end(part, p) {
  var i = on_[part].indexOf(p);
  if (i < 0) return;
  on_[part].splice(i, 1);
  if (!--count_[p]) send(p, 0);
}
function endAll(part) { while (on_[part].length) end(part, on_[part][0]); }

// ---- keys. `keys` is what the fingers hold, `chord` what the device treats as the chord.
function onNote(p, v) {
  var n = now(), k;
  if (v > 0) {
    var alone = !size(keys);
    keys[p] = { at: n };
    if (P.latch === 2 && chord[p]) { drop(p); if (size(chord)) later(); else silence(false); return look(); }
    if (P.latch === 1 && alone) for (k in chord) if (+k !== p) drop(+k);
    if (chord[p]) drop(p);
    chord[p] = v; start(CHORD, p, v);
    tail.cancel(); playDrone(); later(); return look();
  }
  var key = keys[p];
  if (!key) return;
  delete keys[p];
  if (!chord[p] || P.latch && !(P.latch === 1 && replaced(key, n))) return;
  drop(p); if (!size(chord)) silence(false);
  look();
}
function drop(p) { delete chord[p]; end(CHORD, p); }
// Hold with overlapping chords: a key let go just after a later chord began belongs to the chord before.
function replaced(key, n) { for (var k in keys) if (keys[k].at > key.at + SAME && n - keys[k].at < LEGATO) return true; return false; }
function silence(atOnce) {
  settle.cancel(); endAll(BASS); root = -1;
  if (atOnce || P.linger <= 0) { tail.cancel(); endAll(DRONE); } else if (on_[DRONE].length) tail.schedule(P.linger);
}
function letGo() { if (!size(chord)) return; for (var k in chord) if (!keys[k]) drop(+k); if (!size(chord)) silence(true); look(); }        // ends what only the latch holds

// ---- bass
function later() { settle.cancel(); if (P.wait > 0) settle.schedule(P.wait); else playBass(); }
function playBass() {
  var list = sorted(), i, sum = 0, want = [], r;
  if (!list.length) return;
  for (i = 0; i < list.length; i++) sum += chord[list[i]];
  loud = sum / list.length; r = rootOf(list); root = r;
  if (P.bass) want.push(within(P.bass === 2 ? list[0] : r, P.bass_low));
  if (P.bass === 3) want.push(want[0] + fifthOf(list, r));
  if (P.again || String(want) !== String(on_[BASS])) { endAll(BASS); for (i = 0; i < want.length; i++) start(BASS, want[i], loud * P.bass_level / 100); }
  look();
}
function sorted() { var l = [], k; for (k in chord) l.push(+k); return l.sort(function (a, b) { return a - b; }); }
function within(p, low) { return low + ((p - low) % 12 + 12) % 12; }
function above(list, r) { var has = {}, i; for (i = 0; i < list.length; i++) has[((list[i] - r) % 12 + 12) % 12] = 1; return has; }
function fifthOf(list, r) { var has = above(list, r); return has[7] ? 7 : has[6] ? 6 : has[8] ? 8 : 7; }
function rootOf(list) {
  var best = 0, most = -1, i, d, s, has;
  for (i = 0; i < list.length; i++) {
    has = above(list, list[i]); s = i ? 0 : 1.5;
    for (d in has) s += W[d];
    if (has[3] && has[6] && !has[7]) s += 3;
    if (s > most) { most = s; best = list[i]; }
  }
  return best % 12;
}

// ---- drone
function playDrone() {
  var key = P.drone_key ? P.drone_key - 1 : liveKey, want = [], i, old;
  if (P.drone === 1 || P.drone === 3) want.push(within(key, P.drone_low));
  if (P.drone === 2 || P.drone === 3) want.push(within(key + 7, P.drone_low));
  old = on_[DRONE].slice();
  for (i = 0; i < old.length; i++) if (want.indexOf(old[i]) < 0) end(DRONE, old[i]);
  for (i = 0; i < want.length; i++) start(DRONE, want[i], P.drone_level * 1.27);
}
function endDrone() { endAll(DRONE); look(); }

// ---- Live: a latched chord ends when the ticks stop coming
function tick() {
  var n = now(), gap = limit(n - lastTick, 100, 800);
  lastTick = n;
  if (P.latch && P.stop && size(chord)) watchdog.schedule(3 * gap); else watchdog.cancel();
}
function stopped() { if (P.latch && P.stop) letGo(); }
// LiveAPI works only in Max's low priority queue once the device has loaded, so a task starts it and tries again if needed.
var observer = null, tries = 0, starter = new Task(observe);
function observe() {
  if (observer || ++tries > 30) return;
  var api = new LiveAPI(heard, "live_set");
  if (!Number(api.id)) return starter.schedule(1000);
  observer = api; api.property = "root_note";
}
function heard(args) { if (args[0] === "root_note" && args[1] >= 0 && args[1] < 12) { liveKey = Math.round(args[1]); if (on_[DRONE].length && !P.drone_key) playDrone(); } }

// ---- controls act at once on what they switch off; new settings of the bass start with the next chord
function changed(id) {
  if (!observer && !tries) starter.schedule(300);                  // the first control arrives when the device loads
  if (id === "latch" && !P.latch) letGo();
  if (id === "bass" && !P.bass) endAll(BASS);
  if (id.indexOf("drone") === 0 && id !== "drone_level" && (on_[DRONE].length || size(chord))) playDrone();
  if (id === "part" && P.part) for (var i = CHORD; i <= DRONE; i++) if (i !== P.part) endAll(i);
}
// Max calls this when the device is deleted.
function notifydeleted() { for (var i = CHORD; i <= DRONE; i++) endAll(i); }
function look() {
  var list = sorted();
  show("notes", [root, list.length].concat(list, [on_[BASS].length], on_[BASS], [on_[DRONE].length], on_[DRONE]));
}
