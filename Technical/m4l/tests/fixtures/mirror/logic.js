function onNote(pitch, velocity) {
  if (P.delay > 0) { send(pitch, velocity); send(2 * P.centre - pitch, velocity, P.delay); } else follow(pitch, velocity, [pitch, 2 * P.centre - pitch]);
}
function tick(beats) { show("beat", [beats]); }
