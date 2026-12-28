// Prelude of a MIDI effect that needs every message, not only notes (raw=True in device.py).
// The device defines onMidi(status, a, b); status includes the channel, and b is 0 for messages of two bytes. As in
// midi_prelude.js it may define tick(beats) and stopped(). It must define forget(): put pressure and controllers back to rest
// with put(), then clear every memory of keys and notes. put() then sends at once, and all notes are ended after it.
inlets = 1; outlets = 5;
var ready = false, running_ = 0, first_ = -1, awake = true, direct = false, since = null, rolling = false, notes_ = {};
midi.immediate = 1;               // as in midi_prelude.js
if (typeof tick === "function") tick.immediate = 1;
function midi(byte_) {
  var status, a;
  if (byte_ >= 248) return;                                                         // clock and the like do not belong to a track
  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }     // system messages are skipped up to the next status
  if (!running_) return;
  status = running_ & 240;
  if (status === 192 || status === 208) heard_(running_, byte_, 0);
  else if (first_ < 0) first_ = byte_;
  else { a = first_; first_ = -1; heard_(running_, a, byte_); }
}
function heard_(status, a, b) {
  var kind = status & 240, key = (status & 15) * 128 + a;
  if (!awake) return;
  // A key that went down while the device was off reached the instrument without us, so its release must get there too.
  if (since && kind === 144 && b > 0) since[key] = 1;
  else if (since && (kind === 128 || kind === 144) && !since[key]) { put(status, a, b); return; }
  onMidi(status, a, b);
}
// Sends one message, now or after delayMs. A pipe holds it, and pipes send their right outlet first, so the status goes last here.
function put(status, a, b, delayMs) {
  var kind = status & 240, two = kind === 192 || kind === 208, key = (status & 15) * 128 + a, on = kind === 144 && b > 0, n, t;
  if (direct) { outlet(4, status); outlet(4, a); if (!two) outlet(4, b); return; }
  if (!awake) return;
  if (on || kind === 128 || kind === 144) {                                          // when the last start and the last end of each note leave the pipe
    t = now() + (delayMs || 0); n = notes_[key] || (notes_[key] = { on: -1e12, off: -1e12 });
    if (on) n.on = Math.max(n.on, t); else n.off = Math.max(n.off, t);
  }
  if (two) outlet(1, [a, status, delayMs || 0]); else outlet(0, [b, a, status, delayMs || 0]);
}
function now() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function mod(a, b) { return ((a % b) + b) % b; }
// 0 when the device is switched off or about to be deleted, 1 when it is on again. What waits in the pipes is thrown away, so an end
// that has not certainly left by now is sent again: one end too many is harmless.
function power(on) {
  var k, n, t = now() - 50;
  on = !!on;
  if (on === awake) return;
  if (!on) {
    outlet(0, "clear"); outlet(1, "clear"); direct = true; forget();
    for (k in notes_) { n = notes_[k]; if (n.on >= n.off || n.off > t) put(128 | Math.floor(k / 128), k % 128, 64); }
    direct = false; notes_ = {}; awake = false;
  } else { forget(); awake = true; since = {}; }
}
// Live's transport. The clock's own watchdog would notice too, but later.
function playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === "function") stopped(); }
function show(name, list) { outlet(2, ["show", name].concat(list)); }
// Turns a control listed in writes=[...]. "set" keeps the control from answering, so P is changed here.
function turn(id, value) { P[id] = value; outlet(3, [id, value]); }
// live.thisdevice: the controls have sent their stored values, and the Live API may be used from now on.
function bang() { ready = true; if (typeof start === "function") start(); }
