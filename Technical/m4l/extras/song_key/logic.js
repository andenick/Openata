// One sender per Max process. The message carries intervals relative to the root.
// Reading the Set happens only on the low-priority queue, never inside onMidi.
var scales = [
  [0,2,4,5,7,9,11], [0,2,3,5,7,8,10], [0,2,3,5,7,9,10], [0,1,3,5,7,8,10],
  [0,2,4,6,7,9,11], [0,2,4,5,7,9,10], [0,2,3,5,7,8,11],
  [0,2,4,7,9], [0,3,5,7,10], [0,1,2,3,4,5,6,7,8,9,10,11]
];
var scaleNames = ["Major","Minor","Dorian","Phrygian","Lydian","Mixolydian","Harm minor","Major pent","Minor pent","Chromatic"];
var song = null, remote = null, activeKey = null, sharing = false;
var reader = null, observers = [], poll = new Task(readSong), refresh = new Task(readSong);
var held = {}, counts = {}, sustain = {};

function keyData(root, enabled, intervals, name) {
  if (!Number.isInteger(root) || root < 0 || root > 11 || (enabled !== 0 && enabled !== 1)) return null;
  var mask = 0, steps = [], i;
  for (i = 0; i < intervals.length; ++i) {
    var n = intervals[i];
    if (!Number.isInteger(n) || n < 0 || n > 12) return null;
    if (n !== 12) mask |= 1 << n;
  }
  if (!(mask & 1) || mask === 1) return null;
  for (i = 0; i < 12; ++i) if (mask & (1 << i)) steps.push(i);
  if (!name) {
    for (i = 0; i < scales.length; ++i) if (steps.join() === scales[i].join()) name = scaleNames[i];
  }
  return {root:root, enabled:enabled, mask:mask, steps:steps, name:name || "Custom"};
}
function sendKey() {
  if (activeKey) outlet(3, ["songkey", activeKey.root, activeKey.enabled].concat(activeKey.steps));
  else outlet(3, "keygone");
}
function updateKey() {
  if (!ready || !awake) return;
  activeKey = P.source === 0 ? song : P.source === 1 ? keyData(P.root, 1, scales[P.scale], scaleNames[P.scale]) : remote;
  var was = sharing;
  sharing = !!P.share && P.source !== 2;
  if (sharing) sendKey();
  else if (was) outlet(3, "keygone");
  var k = activeKey;
  show("key", k ? [k.root, k.mask, k.enabled, k.name, Number(sharing)] : [-1, 0, 0, "Waiting", Number(sharing)]);
}
function bus(type, root, enabled) {
  if (!ready || !awake) return;
  if (type === "request" && sharing) sendKey();
  if (P.source !== 2) return;
  if (type === "songkey") {
    var k = keyData(root, enabled, arrayfromargs(arguments).slice(3), "");
    if (!k) return;
    remote = k;
  } else if (type === "keygone") remote = null;
  else return;
  updateKey();
}
function changed(id) {
  if (!ready || !awake) return;
  if (id === "source") remote = null;
  updateKey();
  if (id === "source" && P.source === 2) outlet(3, "request");
}
function notified() { if (awake && ready) refresh.schedule(0); }
function readOne(id) {
  var value = reader.get(id);
  return value !== null && typeof value === "object" ? value[0] : value;
}
function readSong() {
  if (!awake || !ready) return;
  var k = null;
  try {
    if (!reader || !Number(reader.id)) {
      reader = new LiveAPI(null, "live_set");
      if (Number(reader.id)) {
        observers = [];
        ["root_note", "scale_intervals", "scale_name", "scale_mode"].forEach(function (p) {
          try {
            var o = new LiveAPI(notified, "live_set");
            o.property = p; observers.push(o);
          } catch (e) {} // polling also covers properties that cannot be observed
        });
      }
    }
    if (Number(reader.id)) {
      var mode = 1, name = "";
      try { var a = readOne("scale_mode"); if (a != null) mode = Number(a); } catch (e) {}
      try { name = [].concat(reader.get("scale_name") || []).join(" "); } catch (e) {}
      k = keyData(readOne("root_note"), mode, reader.get("scale_intervals"), name);
    }
  } catch (e) { reader = null; }
  if (JSON.stringify(k) !== JSON.stringify(song)) {
    song = k;
    if (P.source === 0) updateKey();
  }
  poll.schedule(1000);
}
function start() {
  updateKey();
  if (P.source === 2) outlet(3, "request");
  refresh.schedule(0);
}

function pitchFor(p) {
  var k = activeKey;
  if (!k || !k.enabled || P.snap === 3) return p;
  p = limit(p + P.shift, 0, 127);
  for (var distance = 0; distance < 12; ++distance) {
    var down = p - distance, up = p + distance;
    var lower = down >= 0 && (k.mask & (1 << mod(down - k.root, 12)));
    var higher = up <= 127 && (k.mask & (1 << mod(up - k.root, 12)));
    if (lower && P.snap !== 2) return down;
    if (higher && P.snap !== 1) return up;
  }
  // At a MIDI boundary the requested direction can contain no scale tones.
  for (var d = 1; d < 12; d++) {
    var q = P.snap === 1 ? p + d : p - d;
    if (q >= 0 && q <= 127 && (k.mask & (1 << mod(q - k.root, 12)))) return q;
  }
  return p;
}

// Each channel has its own note space. Inputs that converge on one output share
// a gate until the last release. Repeated presses of one key release in order.
function onMidi(status, a, b) {
  var kind = status & 240, ch = status & 15, id = 128 * ch + a, keys = held[id], q, target;
  if (kind === 144 && b) {
    q = pitchFor(a);
    target = 128 * ch + q;
    if (!keys) keys = held[id] = [];
    keys.push(q);
    counts[target] = (counts[target] || 0) + 1;
    if (counts[target] === 1) put(status, q, b);
    show("last", [a, q]);
  } else if (kind === 128 || kind === 144) {
    if (!keys) return;
    q = keys.shift();
    if (!keys.length) delete held[id];
    target = 128 * ch + q;
    if (--counts[target] === 0) { delete counts[target]; put(status, q, b); }
  } else if (kind === 160) {
    if (keys) put(status, keys[keys.length - 1], b);
  } else {
    if (kind === 176) {
      if (a === 64) sustain[ch] = b >= 64;
      if (a === 121) sustain[ch] = false;
      if (a === 120 || a === 123) endChannel(ch);
    }
    put(status, a, b);
  }
}
function endChannel(ch) {
  if (sustain[ch]) put(176 | ch, 64, 0);
  sustain[ch] = false;
  for (var id in counts) if (Math.floor(id / 128) === ch) {
    put(128 | ch, id % 128, 64); delete counts[id];
  }
  for (var note in held) if (Math.floor(note / 128) === ch) delete held[note];
}
function stopped() {
  for (var ch = 0; ch < 16; ch++) endChannel(ch);
}
function forget() {
  // raw_prelude flushes sounding notes directly when the device leaves.
  if (direct) {
    for (var ch = 0; ch < 16; ++ch) if (sustain[ch]) put(176 | ch, 64, 0);
    if (sharing) outlet(3, "keygone");
    sharing = false; remote = null; song = null;
    refresh.cancel(); poll.cancel(); restart.cancel();
  } else restart.schedule(0);
  held = {}; counts = {}; sustain = {};
}
var restart = new Task(start);
