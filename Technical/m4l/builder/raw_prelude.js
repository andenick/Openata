// Prelude of a MIDI effect that needs every message, not only notes (raw=True in device.py).
// The device defines onMidi(status, a, b); status includes the channel, and b is 0 for messages of two bytes.
inlets = 1; outlets = 4;
var ready = false, running_ = 0, first_ = -1;
midi.immediate = 1;               // as in midi_prelude.js
function midi(byte_) {
  var status;
  if (byte_ >= 248) return;                                                         // clock and the like do not belong to a track
  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }     // system messages are skipped up to the next status
  if (!running_) return;
  status = running_ & 240;
  if (status === 192 || status === 208) onMidi(running_, byte_, 0);
  else if (first_ < 0) first_ = byte_;
  else { var a = first_; first_ = -1; onMidi(running_, a, byte_); }
}
// Sends one message, now or after delayMs. A pipe holds it, and pipes send their right outlet first, so the status goes last here.
function put(status, a, b, delayMs) {
  var two = (status & 240) === 192 || (status & 240) === 208;
  if (two) outlet(1, [a, status, delayMs || 0]); else outlet(0, [b, a, status, delayMs || 0]);
}
function show(name, list) { outlet(2, ["show", name].concat(list)); }
// Turns a control listed in writes=[...]. "set" keeps the control from answering, so P is changed here.
function turn(id, value) { P[id] = value; outlet(3, [id, value]); }
// live.thisdevice: the controls have sent their stored values, and the Live API may be used from now on.
function bang() { ready = true; if (typeof start === "function") start(); }
