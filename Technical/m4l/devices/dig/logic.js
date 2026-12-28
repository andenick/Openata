// Pressure arrives in three forms: for one key (0xA0), for a channel (0xD0), and for a channel that belongs to one note (0xD0 with
// MPE, where channel 1 speaks for all notes). MIDI 1.0 Detailed Specification, 1996; MPE specification RP-053, 2018.
// Each such stream is one `source`. A pad's pressure is the strongest source that reaches it.
//
// No stuck notes: a pad owns exactly the note it started, its end is sent on the same channel and pitch, and never before its start.
var RATE = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125, 1 / 12], CLOCK = 1 / 32;
var pads = [], held = [], byKey = {}, byChannel = [], sent = {}, turnOf = 0, presses = [], learning = false, shownAt = -1e9;
var glider = new Task(glide, this), painter = new Task(picture, this);

function ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }

// ---- the hand: from raw pressure to 0..1, then smoothed towards that
function shape(raw) { return raw <= P.soft ? 0 : Math.pow(Math.min(1, (raw - P.soft) / Math.max(1, P.firm - P.soft)), Math.pow(2, -P.curve / 50)); }
function source(status, key) { return { status: status, key: key, raw: 0, from: 0, to: 0, at: 0 }; }
function level(s) {                                                                 // 95 % of the way after Smooth
  if (!s) return 0;
  var x = P.smooth > 0 ? Math.exp(-3 * (now() - s.at) / P.smooth) : 0;
  return x < 0.01 ? s.to : s.to + (s.from - s.to) * x;
}
function aim(s, raw) { s.from = level(s); s.at = now(); s.raw = raw; s.to = shape(raw); }
function moving(s) { return s && s.from !== s.to && now() - s.at < 1.6 * P.smooth; }
function rawOf(p) { return Math.max(p.source ? p.source.raw : 0, byChannel[p.channel] ? byChannel[p.channel].raw : 0, byChannel[0] ? byChannel[0].raw : 0); }
function press(p) { return Math.max(level(p.source), level(byChannel[p.channel]), level(byChannel[0])); }

// ---- MIDI in
function onMidi(status, a, b) {
  var kind = status & 240, channel = status & 15;
  if (kind === 144 && b > 0) strike(channel, a, b);
  else if (kind === 144 || kind === 128) lift(channel, a, kind === 128 ? b : 64);
  else if (kind === 160) { if (find(pads, channel, a)) pressed(byKey[channel * 128 + a], b); }                 // pressure without a pad would never end
  else if (kind === 208) pressed(byChannel[channel] || (byChannel[channel] = source(status, -1)), a);
  else {
    if (kind === 176 && (a === 120 || a === 123)) release(true);
    put(status, a, b);
  }
}
function find(list, channel, pitch) { for (var i = 0; i < list.length; i++) if (list[i].channel === channel && list[i].pitch === pitch) return list[i]; return null; }
function drop(list, p) { var i = list.indexOf(p); if (i >= 0) list.splice(i, 1); }

function strike(channel, pitch, velocity) {
  var old = find(pads, channel, pitch), p, i;
  if (old) { drop(pads, old); end(old, 0); }
  for (i = held.length - 1; i >= 0; i--) if (held[i].pitch === pitch) end(held.splice(i, 1)[0], 0);        // striking a held note frees it
  p = { channel: channel, out: channel, pitch: pitch, velocity: velocity, at: now(), on: null, stop: null, source: byKey[channel * 128 + pitch] || (byKey[channel * 128 + pitch] = source(160 | channel, pitch)), peak: rawOf({ channel: channel }), hard: false };
  if (perNote() && P.send && !channel) p.out = freeChannel();
  pads.push(p);
  if (perNote() && P.send) controller(p, 0);                                         // MPE wants the pressure before the note
  sound(p, P.mode === 1 ? Math.min(velocity, P.floor) : velocity, 0);
  moved(); startFree();
}
function lift(channel, pitch, velocity) {
  var p = find(pads, channel, pitch), i, last = true;
  if (!p) return;                                                                    // its note has ended already
  drop(pads, p);
  if (learning && p.peak > 0) learnt(p.peak);
  if (P.mode === 4 && p.hard) { p.stop = null; held.push(p); } else end(p, velocity);
  p.source.raw = p.source.from = p.source.to = 0; pass(p.source, 0);
  for (i = 0; i < pads.length; i++) if (pads[i].channel === channel) last = false;
  if (last && byChannel[channel] && byChannel[channel].raw) { var s = byChannel[channel]; s.raw = s.from = s.to = 0; pass(s, 0); }     // the next note starts from rest
  if (perNote()) controller(p, 0);
  moved();
}
function pressed(s, raw) {
  var i, r;
  aim(s, raw);
  for (i = 0; i < pads.length; i++) if ((r = rawOf(pads[i])) > pads[i].peak) pads[i].peak = r;
  moved();
}
function moved() {
  var i, more = false, k;
  for (i = 0; i < pads.length; i++) if (P.mode === 4 && shape(pads[i].peak) >= P.hard / 100) pads[i].hard = true;      // the peak, so that Smooth cannot hide a quick press
  for (k in byKey) { pass(byKey[k], level(byKey[k])); more = more || moving(byKey[k]); }
  for (i = 0; i < 16; i++) if (byChannel[i]) { pass(byChannel[i], level(byChannel[i])); more = more || moving(byChannel[i]); }
  stream();
  if (more) { glider.cancel(); glider.schedule(8); }
  if (now() - shownAt > 33) picture(); else { painter.cancel(); painter.schedule(34); }
}
function glide() { moved(); }

// ---- pressure out. `sent` knows the last value of every controller, so nothing is sent twice and everything can be put back.
function say(status, number, value) {
  var key = status * 128 + Math.max(0, number), old = sent[key];
  if (old === value || (old === undefined && !value)) return;
  sent[key] = value;
  if ((status & 240) === 208) put(status, value, 0); else put(status, number, value);
}
function pass(s, value) { if (P.mode === 2 || P.mode === 4 || P.keep) say(s.status, s.key, Math.round(127 * value)); }
function streaming() { return P.mode === 1 || P.mode === 3; }
function perNote() { return streaming() && (P.send === 0 || P.send === 2 || P.follow === 0); }
function loudness() { return P.send === 4 && (P.cc === 7 || P.cc === 11); }
function controller(p, value) {
  var c = p ? p.out : 0, v = Math.round(loudness() ? P.floor + (127 - P.floor) * value : 127 * value);
  if (P.send === 0) say(160 | c, p.pitch, v);
  else if (P.send < 3) say(208 | c, -1, v);
  else say(176 | c, P.send === 3 ? 1 : P.cc, v);
}
function stream() {
  var i, best = null, x, top = -1;
  if (!streaming()) return;
  for (i = 0; i < pads.length; i++) { x = P.follow === 2 ? pads[i].pitch : press(pads[i]); if (x > top) { top = x; best = pads[i]; } }
  if (perNote()) for (i = 0; i < pads.length; i++) controller(pads[i], P.follow === 0 || pads[i] === best ? press(pads[i]) : 0);
  else if (best || touched()) controller(null, best ? press(best) : 0);
}
function touched() { for (var k in sent) return true; return false; }
function freeChannel() {                                                             // the MPE channel that has been quiet the longest
  var used = {}, i;
  for (i = 0; i < pads.length; i++) used[pads[i].out] = 1;
  for (i = 0; i < held.length; i++) used[held[i].out] = 1;
  for (i = 0; i < 15; i++) { turnOf = turnOf % 15 + 1; if (!used[turnOf]) return turnOf; }
  return turnOf;
}
// Loudness rests at full and pan in the middle, everything else at 0, so that no controller is left behind in a bad place.
function rest() {
  var k, status, number, v;
  for (k in sent) {
    status = Math.floor(k / 128); number = k % 128;
    v = (status & 240) !== 176 ? 0 : number === 7 || number === 11 ? 127 : number === 8 || number === 10 ? 64 : 0;
    if (sent[k] !== v) { if ((status & 240) === 208) put(status, v, 0); else put(status, number, v); }
  }
  sent = {};
}

// ---- notes out. `on` is when the note starts (it may still wait in the pipe), `stop` the beat where Roll ends it, or null.
// `ends` knows when a pitch falls silent, because its end may still be in the pipe when it is struck again.
var ends = {};
function sound(p, velocity, delay) {
  // An incoming MPE channel can also have been assigned to a plain pad.
  // End an earlier copy before a repeat or strike reuses that output.
  for (var i = 0; i < pads.length; i++) {
    var other = pads[i];
    if (other.out === p.out && other.pitch === p.pitch && other.on !== null) silence(other, delay - 1);
  }
  delay = Math.max(delay, (ends[p.out * 128 + p.pitch] || 0) - now());
  put(144 | p.out, p.pitch, velocity, delay); p.on = now() + delay; p.stop = null;
}
function silence(p, delay, velocity) {
  if (p.on === null) return;
  delay = Math.max(0, delay, p.on - now() + 1); ends[p.out * 128 + p.pitch] = now() + delay;
  put(128 | p.out, p.pitch, velocity === undefined ? 64 : velocity, delay); p.on = null;
}
function end(p, velocity) { silence(p, 0, velocity); }
function release(all) {
  while (held.length) end(held.pop(), 0);
  if (all) { while (pads.length) end(pads.pop(), 0); byKey = {}; byChannel = []; rest(); }
}

function forget() {                                                                  // the prelude ends the notes
  rest(); pads = []; held = []; byKey = {}; byChannel = []; ends = {}; running = freeing = false; until = null;
  dog.cancel(); freer.cancel(); glider.cancel(); moved();
}

// ---- Roll: the next stretch of repeats, exact to the beat although the ticks are not
function advance(beat, lag) {
  var from = until === null || beat < until - CLOCK / 2 || beat > until + 0.5 ? beat - 0.001 : until, i, j, p, size, x, n, at, delay, list;
  if (until !== null && from !== until) for (i = 0; i < pads.length; i++) if (pads[i].stop !== null) pads[i].stop += beat - until;       // the song jumped
  until = beat + CLOCK;
  for (i = 0; i < pads.length; i++) {
    p = pads[i]; list = [];
    if (P.mode === 0 && (x = press(p)) > 0) {
      size = RATE[P.rate] * (P.double && x >= P.hard / 100 ? 0.5 : 1);
      for (n = Math.floor(from / size) - 1; n * size < until; n++) {
        at = (n + (mod(n, 2) ? (P.swing - 50) / 50 : 0)) * size;
        if (at >= from - 1e-6 && at < until - 1e-6) list.push(at);
      }
    }
    for (j = 0; j < list.length; j++) {
      at = list[j]; delay = lag + ms(Math.max(0, at - beat));
      if (now() + delay - p.at < ms(size) / 2) continue;                            // the strike itself was this repeat
      if (p.stop !== null && p.stop <= at) silence(p, lag + ms(p.stop - beat));
      sound(p, limit(Math.round(P.floor + (127 - P.floor) * x), 1, 127), delay); p.stop = at + size * P.gate / 100;
    }
    if (p.stop !== null && p.stop < until - 1e-6) { silence(p, lag + ms(Math.max(0, p.stop - beat))); p.stop = null; }
  }
}

// ---- time: Live's beat, or our own while Live stands still and a pad is held
var bpm = 120, watching = null, running = false, freeing = false, freeBeat = 0, freeDue = 0, until = null, tries = 0;
var dog = new Task(stopped, this), freer = new Task(freeStep, this), asker = new Task(ask, this);
function tick(beats) {
  if (freeing) { freer.cancel(); freeing = false; until = null; }
  running = true; dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK)));
  advance(beats, 0);
}
function stopped() { running = false; quiet(); startFree(); }
function quiet() { until = null; for (var i = 0; i < pads.length; i++) if (pads[i].stop !== null) silence(pads[i], 0); }
function startFree() {
  if (running || freeing || !pads.length || P.mode) return;
  freeing = true; until = null; freeBeat = 0; freeDue = now(); freer.schedule(1);
}
function freeStep() {                                                                // Tasks come late, so each step carries 12 ms in hand
  if (running || !pads.length || P.mode) { freeing = false; quiet(); return; }
  if (now() - freeDue > 100) freeDue = now();
  advance(freeBeat, Math.max(0, freeDue + 12 - now()));
  freeBeat += CLOCK; freeDue += ms(CLOCK); freer.schedule(Math.max(1, freeDue - now()));
}
function start() { tries = 0; asker.schedule(200); picture(); }
function ask() {
  if (!Number(new LiveAPI(null, "live_set").id)) { if (++tries < 60) asker.schedule(1000); return; }
  watching = new LiveAPI(function (a) { if (a[0] === "tempo" && a[1] > 0) bpm = a[1]; }, "live_set");
  watching.property = "tempo";
}

// ---- controls
var last = {};
function changed(id, value) {
  if (last[id] === value) return;
  last[id] = value;
  if (id === "mode" || id === "send" || id === "cc" || id === "follow" || id === "keep") { rest(); quiet(); }
  if (id === "mode" || (id === "let_go" && ready)) release(false);
  if (id === "mode") for (var i = 0; i < pads.length; i++) pads[i].hard = false;
  if (id === "learn") { learning = ready && value > 0; presses = []; }
  if (id === "soft" || id === "firm" || id === "curve") reshape();
  moved(); startFree();
}
function reshape() { for (var k in byKey) aim(byKey[k], byKey[k].raw); for (var i = 0; i < 16; i++) if (byChannel[i]) aim(byChannel[i], byChannel[i].raw); }
// Learn: the gentlest and the firmest press since it was turned on. A gentle press should still do something, so Softest lies a little below it.
function learnt(peak) {
  presses.push(peak); presses.sort(function (a, b) { return a - b; });
  var low = Math.floor(presses[0] * 0.8), high = presses[presses.length - 1];
  if (presses.length < 2 || high < 8 || high - presses[0] < 10) return;
  low = Math.min(120, low);
  if (low !== P.soft) { turn("soft", low); last.soft = low; }
  if (high !== P.firm) { turn("firm", high); last.firm = high; }
  reshape();
}

// ---- the display: hand settings, whether Learn is on and what it has, then each pad as pressure, result and state
function picture() {
  var list = [P.soft, P.firm, learning ? 1 : 0, presses.length], i;
  for (i = 0; i < pads.length; i++) list.push(rawOf(pads[i]), press(pads[i]), pads[i].hard || (P.mode === 0 && P.double && press(pads[i]) >= P.hard / 100) ? 1 : 0);
  for (i = 0; i < held.length; i++) list.push(0, 0, 2);
  shownAt = now(); show("hand", list);
}
