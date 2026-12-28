// Every key, finger and control passes through here on its way to the sound. The script gives each note a voice, so that pressure, slide
// and bend reach that note alone, holds notes for the pedal, and recalls the presets.
//
// MIDI: with MPE each note has a channel of its own from 2 up (bend to 48 semitones, slide on controller 74, pressure for the channel), and
// channel 1 speaks for all notes. Without MPE everything is on channel 1; pressure per key (0xA0) works there too. MIDI 1.0 Detailed
// Specification, 1996; MPE specification RP-053, 2018.
// Outlets: 0 poly~, 1 bus, 2 controls (set only), 3 display.
inlets = 1; outlets = 4;
var ready = false, awake = true, running_ = 0, first_ = -1, clock = 0, pedal = false, wheel = 0, shaken = 0, painted = -1e9;
var voices = [], channels = [], chosen = {}, i_;
for (i_ = 0; i_ < VOICES; i_++) voices.push({ key: -1, channel: -1, state: 0, at: 0, press: 0, push: 0, reach: 0, lift: 0 });    // state: 0 let go, 1 held, 2 kept by the pedal
for (i_ = 0; i_ < 16; i_++) channels.push({ press: 0, slide: 0, bend: 0 });
for (i_ in PRESETS) chosen[i_] = 0;

midi.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters
function midi(byte_) {
  var status, a;
  if (!(byte_ >= 0 && byte_ < 248)) return;                                          // clock and the like, or no byte at all
  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }
  if (!running_) return;
  status = running_ & 240;
  if (status === 192 || status === 208) heard(status, running_ & 15, byte_, 0);
  else if (first_ < 0) first_ = byte_;
  else { a = first_; first_ = -1; heard(status, running_ & 15, a, byte_); }
}
function heard(status, ch, a, b) {
  if (!awake) return;
  if (status === 144 && b > 0) strike(ch, a, b);
  else if (status === 144 || status === 128) lift(ch, a);
  else if (status === 160) each(function (v) { if (v.key === a && v.channel === ch) v.press = b / 127; });
  else if (status === 208) { channels[ch].press = a / 127; fingers(ch); }
  else if (status === 224) { channels[ch].bend = (a + 128 * b - 8192) / 8192 * (ch ? 48 : 2); fingers(ch); }
  else if (status === 176) {
    if (a === 74) { channels[ch].slide = b / 127; fingers(ch); }
    else if (a === 1) { wheel = b / 127; shake(); }
    else if (a === 64) hold(b >= 64);
    else if (a === 120 || a === 123) release();
  }
}

// ---- voices
function tell(v, name, value) { if (v[name] !== value) { v[name] = value; outlet(0, "target", voices.indexOf(v) + 1); outlet(0, "param", name, value); } }
/** What the finger on a note says right now: its own channel and the one for all. */
function finger(v) {
  var own = channels[v.channel], all = channels[0], touching = v.state === 1;
  tell(v, "lift", own.bend + (v.channel ? all.bend : 0));
  tell(v, "reach", Math.max(own.slide, all.slide));
  tell(v, "push", touching ? Math.max(v.press, own.press, all.press) : 0);
}
function each(f) { for (var i = 0; i < voices.length; i++) if (voices[i].state) { f(voices[i]); finger(voices[i]); } shake(); look(); }
function fingers(ch) { each(function () {}); }
/** The voice for a new note: the one where this key still rings, else the one let go longest ago, else the oldest kept by the pedal, else
    the oldest held, but not the lowest key, because a bass that drops out is heard first. */
function pick(ch, key) {
  var i, v, best = null, low = 128, rank;
  for (i = 0; i < voices.length; i++) { v = voices[i]; if (v.key === key && (v.channel === ch || v.state !== 1)) return v; if (v.state === 1) low = Math.min(low, v.key); }
  function order(v) { return (v.state === 0 ? 0 : v.state === 2 ? 1e9 : v.key === low ? 3e9 : 2e9) + v.at; }
  for (i = 0; i < voices.length; i++) { v = voices[i]; rank = order(v); if (!best || rank < order(best)) best = v; }
  return best;
}
function strike(ch, key, velocity) {
  var v = pick(ch, key);
  v.key = key; v.channel = ch; v.state = 1; v.at = ++clock; v.press = 0; v.velocity = velocity;
  finger(v);
  outlet(0, "target", voices.indexOf(v) + 1); outlet(0, [key, velocity]);
  shake(); look(v);
}
function lift(ch, key) {
  for (var i = 0; i < voices.length; i++) if (voices[i].key === key && voices[i].channel === ch && voices[i].state === 1) { pedal ? keep(voices[i]) : end(voices[i]); }
  shake(); look();
}
function keep(v) { v.state = 2; finger(v); }
function end(v) { v.state = 0; v.at = ++clock; v.press = 0; outlet(0, "target", voices.indexOf(v) + 1); outlet(0, [v.key, 0]); }
function hold(on) { var i; pedal = on; if (!on) for (i = 0; i < voices.length; i++) if (voices[i].state === 2) end(voices[i]); }
function release() { var i; pedal = false; for (i = 0; i < voices.length; i++) if (voices[i].state) end(voices[i]); for (i = 0; i < 16; i++) channels[i] = { press: 0, slide: 0, bend: 0 }; wheel = 0; shake(); }
/** Tremolo is one for all keys, as on the originals, so the strongest finger decides. */
function shake() {
  var s = wheel, i, v;
  for (i = 0; i < voices.length; i++) { v = voices[i]; if (v.state === 1) s = Math.max(s, P.press_to === 2 ? v.push * Math.abs(P.press_amt) / 100 : 0, P.slide_to === 2 ? v.reach * Math.abs(P.slide_amt) / 100 : 0); }
  if (s !== shaken) { shaken = s; outlet(1, "shake", s); }
}
/** Shows the latest note, at most 30 times a second while fingers move. */
function look(v) {
  var t = max.time, i;
  if (!v && !(t - painted >= 33)) return;
  for (i = 0; i < voices.length; i++) if (!v && voices[i].at === clock) v = voices[i];
  if (!v || v.key < 0) return;
  painted = t; outlet(3, ["show", "note", v.key, v.velocity || 0, v.push, v.reach]);
}
// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.
function power(on) { on = !!on; if (on === awake) return; awake = on; release(); }

// ---- controls and presets
function param(id, value) {
  P[id] = value;
  if (id in PRESETS) recall(id, value); else send(id, value);
}
function send(id, value) {
  if (VOICE[id]) { outlet(0, "target", 0); outlet(0, "param", id, value); }
  if (BUS[id]) outlet(1, id, value);
  if (id === "press_to" || id === "press_amt" || id === "slide_to" || id === "slide_amt") shake();
}
/** Turning one of the preset menus sets every other control. Live also sends the menus when a Set opens; those must leave the sound as it was saved,
    so nothing happens before the device is ready, and nothing if the menu stands where it stood. */
function recall(menu, value) {
  var was = chosen[menu], id, i, sound;
  chosen[menu] = value;
  if (!ready || value === was || !value) return;
  sound = {}; for (i = 0; i < SOUND.length; i++) sound[SOUND[i]] = PRESETS[menu][value - 1][i];
  for (id in PRESETS) if (id !== menu && chosen[id]) { chosen[id] = P[id] = 0; outlet(2, [id, 0]); outlet(3, ["param", id, 0]); }
  for (id in sound) { P[id] = sound[id]; outlet(2, [id, sound[id]]); outlet(3, ["param", id, sound[id]]); send(id, sound[id]); }
}
// live.thisdevice: the controls have sent their stored values. Send them once more, in case the sound was not there yet.
function bang() { var id; for (id in P) if (!(id in PRESETS)) send(id, P[id]); ready = true; }
