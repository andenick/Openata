// MIDI effect prelude. The device defines onNote(pitch, velocity). It also defines tick(beats) if it has a clock, stopped() if
// something must end when Live stops, and forget() if it remembers keys or notes: forget() clears that memory and sends nothing.
// No stuck notes, whatever the script does: a [flush] after the [pipe] knows what really sounds and ends it when the device is
// switched off or deleted (see midi_effect in device.py).
inlets = 1; outlets = 2;
var awake = true, since = null, rolling = false, follows = {}, shares = {};
note.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters
if (typeof tick === "function") tick.immediate = 1;
function note(pitch, velocity) {
  if (!awake) return;
  // A key that went down while the device was off reached the instrument without us, so its release must get there too.
  if (since) { if (velocity > 0) since[pitch] = 1; else if (!since[pitch]) { outlet(0, [pitch, 0, 0]); return; } }
  onNote(pitch, velocity);
}
function send(pitch, velocity, delayMs) { if (awake) outlet(0, [Math.round(pitch), Math.round(velocity), delayMs || 0]); }
function show(name, list) { outlet(1, ["show", name].concat(list)); }
// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.
function power(on) {
  on = !!on;
  if (on === awake) return;
  awake = on; follows = {}; shares = {};
  if (on) since = {};
  if (typeof forget === "function") forget();
}
// Live's transport. The clock's own watchdog would notice too, but later.
function playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === "function") stopped(); }
function now() { var t = max.time; return typeof t === "number" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
function mod(a, b) { return ((a % b) + b) % b; }
// Plays `pitches` for one held input note and releases exactly those, even if a control moved in between. A pitch that several
// keys share sounds until the last of them is up, and is struck again by each.
function follow(input, velocity, pitches) {
  var old = follows[input] || [], list = [], i, p;
  delete follows[input];
  for (i = 0; i < old.length; i++) if (!--shares[old[i]]) { delete shares[old[i]]; send(old[i], 0); }
  if (!(velocity > 0)) return;
  for (i = 0; i < pitches.length; i++) {
    p = Math.round(pitches[i]); if (p < 0 || p > 127 || list.indexOf(p) >= 0) continue;
    if (shares[p]) send(p, 0);
    shares[p] = (shares[p] || 0) + 1; list.push(p); send(p, velocity);
  }
  follows[input] = list;
}
