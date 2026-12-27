// MIDI effect prelude. The device defines onNote(pitch, velocity) and, if it has a clock, tick(beats).
inlets = 1; outlets = 2;
var sounding = {};
function note(pitch, velocity) { onNote(pitch, velocity); }
note.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters
function send(pitch, velocity, delayMs) { outlet(0, [Math.round(pitch), Math.round(velocity), delayMs || 0]); }
function show(name, list) { outlet(1, ["show", name].concat(list)); }
// Plays `pitches` for one held input note and releases exactly those, even if a control moved in between.
function follow(input, velocity, pitches) {
  var old = sounding[input], i;
  if (old) { for (i = 0; i < old.length; i++) send(old[i], 0); delete sounding[input]; }
  if (velocity > 0) { for (i = 0; i < pitches.length; i++) send(pitches[i], velocity); sounding[input] = pitches; }
}
