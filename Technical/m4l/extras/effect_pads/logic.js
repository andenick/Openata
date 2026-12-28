// Slots 0..15 are pressure, 16..31 are MPE slide. Mapping is opt-in and session-only.
// The MIDI thread sends only ramp values. A short-lived low priority Task reads LiveAPI.
var targets = [], fingers = [], taps = [], previousMode = 5;
var polling = new Task(pick, this), deadline = 0, before = -1, statusText = "";
var refresh = new Task(paintPads, this), lastPaint = -100;

function selectedSlot() { return P.pad - 1 + 16 * P.axis; }
function paintPads() {
  var i, f, list = [], selected = targets[selectedSlot()];
  for (i = 0; i < 16; i++) {
    f = fingers[i];
    list.push(targets[i] ? 1 : 0, targets[i + 16] ? 1 : 0, f ? (f.latched ? 2 : 1) : 0,
              f ? f.pressure : 0, f ? f.slide : 0);
  }
  show("pads", list);
  show("target", [statusText || (selected ? selected.label : "Choose Map")]);
  lastPaint = now();
}
function redrawPads() {
  if (now() - lastPaint >= 30) { refresh.cancel(); paintPads(); }
  else refresh.schedule(Math.max(1, lastPaint + 30 - now()));
}
function writeSlot(i, fraction, time) {
  var t = targets[i];
  if (!t) return;
  var amount = fraction * P.depth / 100;
  var value = t.home + amount * (amount < 0 ? t.home : 1 - t.home);
  outlet(3, "glide", i, limit(value, 0, 1), time);
}
function releasePad(i, time) {
  delete fingers[i];
  writeSlot(i, 0, time);
  writeSlot(i + 16, 0, time);
}
function restAll(time) {
  for (var i = 0; i < 16; i++) releasePad(i, time);
  taps = [];
  redrawPads();
}
function unbind(i) {
  if (!targets[i]) return;
  writeSlot(i, 0, 0);
  outlet(3, "bind", i, "id", 0);
  delete targets[i];
}
function cancelPick(message) {
  polling.cancel();
  if (P.assign) turn("assign", 0);
  statusText = message || "";
  redrawPads();
}
function pick() {
  if (!P.assign || P.mode !== 5 || !awake) return;
  if (now() >= deadline) return cancelPick("Map timed out");
  try {
    var obj = new LiveAPI(null, "live_set view selected_parameter"), id = Number(obj.id);
    var self = new LiveAPI(null, "this_device");
    // Resolve the two aliases to their canonical device paths before checking ownership.
    if (id) obj.id = id;
    if (Number(self.id)) self.id = Number(self.id);
    var path = String(obj.path).replace(/"/g, "");
    var ownPath = String(self.path).replace(/"/g, ""), slot = selectedSlot(), k;
    // Snapshot on the first poll so a previously selected knob is never taken by surprise.
    if (before < 0 || !id || !Number(self.id) || !ownPath || path.indexOf(ownPath + " ") === 0) {
      before = id || 0;
    } else if (id !== before) {
      before = id;
      if (!/ devices [0-9]+ parameters [0-9]+$/.test(path)) return cancelPick("Choose a device knob");
      for (k = 0; k < 32; k++) {
        if (targets[k] && targets[k].id === id) return cancelPick("Already mapped");
      }
      function number(key) { return Number(obj.get(key)[0]); }
      var lo = number("min"), hi = number("max"), value = number("value");
      if (number("is_enabled") !== 1 || number("is_quantized") !== 0 || number("automation_state") !== 0 ||
          !isFinite(lo) || !isFinite(hi) || !(hi > lo && value >= lo && value <= hi))
        return cancelPick("Busy or stepped knob");
      var label = obj.get("name").join(" ").slice(0, 23);
      unbind(slot);
      targets[slot] = { id: id, home: (value - lo) / (hi - lo), label: label };
      writeSlot(slot, 0, 0);
      outlet(3, "bind", slot, "id", id);
      return cancelPick("");
    }
  } catch (e) { return cancelPick("Check Live selection"); }
  polling.schedule(80);
}

function express(i, p, slide) {
  var f = fingers[i];
  if (!f || f.latched) return;
  if (p !== null) {
    f.pressure = original.shape(p);
    f.peak = Math.max(f.peak, f.pressure);
    writeSlot(i, f.pressure, P.smooth);
  }
  if (slide !== null) {
    f.slide = (slide - 64) / (slide < 64 ? 64 : 63);
    if (f.slide) f.lastSlide = f.slide;
    writeSlot(i + 16, f.slide, P.smooth);
  }
  redrawPads();
}
function onMidi(status, key, value) {
  if (P.mode !== 5) return original.input(status, key, value);
  var type = status & 240, ch = status & 15, i = key - P.first, f = fingers[i], t = now(), k;
  if (type === 176 && (key === 120 || key === 121 || key === 123)) return restAll(0);
  if (type === 208 || (type === 176 && key === 74)) {
    for (k = 0; k < 16; k++) if (fingers[k] && fingers[k].channel === ch)
      express(k, type === 208 ? key : null, type === 176 ? value : null);
    return;
  }
  if (i < 0 || i > 15) return;
  if (type === 144 && value > 0) {
    if (f && f.latched) { releasePad(i, P.back); delete taps[i]; return redrawPads(); }
    // A second strike must follow a lift. An overlapping repeated key changes owner.
    var hold = !f && P.twice > 0 && taps[i] !== undefined && t - taps[i] <= P.twice;
    delete taps[i];
    fingers[i] = { channel: ch, down: t, hold: hold, latched: false, pressure: 0, slide: 0, peak: 0, lastSlide: 0 };
    writeSlot(i + 16, 0, P.smooth);
    express(i, value, null);
  } else if (f && !f.latched && ch === f.channel) {
    if (type === 160) return express(i, value, null);
    if (type !== 128 && type !== 144) return;
    if (f.hold) {
      // Many controllers send pressure zero and centred slide just before note-off.
      f.latched = true; f.pressure = f.peak; f.slide = f.lastSlide;
      writeSlot(i, f.pressure, P.smooth);
      writeSlot(i + 16, f.slide, P.smooth);
    } else {
      taps[i] = f.down;
      releasePad(i, P.back);
    }
    redrawPads();
  }
}

function start() {
  original.start();
  turn("unlink", 0);
  cancelPick("");
}
function changed(id, value) {
  if (id === "mode" && previousMode !== value) {
    if (ready && awake && (previousMode === 5 || value === 5)) {
      // Clear queued rolls and send their note-offs before changing MIDI routing.
      power(0); power(1); since = null;
    }
    previousMode = value;
  }
  original.changed(id, value);
  if (!ready || !awake) return;
  if (id === "assign") {
    if (value && P.mode === 5) {
      deadline = now() + 15000; before = -1; statusText = "Click a knob in Live";
      polling.schedule(1);
    } else cancelPick("");
  } else if (id === "unlink" && value) {
    cancelPick(""); unbind(selectedSlot()); turn("unlink", 0);
  } else if (id === "axis" || id === "pad") cancelPick("");
  else if (id === "let_go" || id === "first") restAll(P.back);
  else if (id === "depth") {
    for (var i = 0; i < 16; i++) if (fingers[i]) {
      writeSlot(i, fingers[i].pressure, P.smooth);
      writeSlot(i + 16, fingers[i].slide, P.smooth);
    }
  }
  redrawPads();
}
function tick(beats) { if (P.mode !== 5) original.tick(beats); }
function stopped() { original.stopped(); restAll(P.back); }
function forget() {
  original.forget();
  cancelPick("");
  restAll(0);
  for (var i = 0; i < 32; i++) unbind(i);
  refresh.cancel(); paintPads();
}
