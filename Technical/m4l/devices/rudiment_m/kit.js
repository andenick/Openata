// Turns the controls when another kit is chosen. A stored Set also brings back the menu, but its other controls hold what the player
// made of the kit, so nothing may be turned then: the menu counts only after live.thisdevice has spoken and things have settled.
inlets = 1; outlets = 3;
var ready = -1, known = P.kit, START = JSON.parse(JSON.stringify(P));
function bang() { ready = max.time; known = P.kit; }
function changed(id, value) {
  if (id !== "kit") return;
  if (ready < 0 || max.time - ready < 300) { known = value; return; }
  if (value === known) return;
  known = value;
  apply(KITS[Math.round(value)]);
}
function apply(kit) {
  if (!kit) return;
  for (var i = 0; i < IDS.length; i++) {
    var id = IDS[i], v = id in kit ? kit[id] : START[id];
    if (v === P[id]) continue;
    P[id] = v;
    outlet(2, "target", 0);
    outlet(2, "param", id, v);
    outlet(1, "param", id, v);
    outlet(0, id, v);
  }
}
