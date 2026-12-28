// Lens: numbers from the camera program move parameters anywhere in the Set, and a pinch plays notes.
// In:  /ct/<id> <0 to 1> per channel, "direct" when this Lens itself holds the port, "kept" with a stored target, "bang" once Live has loaded the device.
// Out: 0 notes. 1 remote <slot> <0 to 1> <ms>, attach <slot> id <n>, keep <slot> <1 target | 0>, cc <bytes>, rebind, or show ... for the display.
var IDS = ["right_height", "right_side", "right_open", "right_pinch", "right_tilt", "right_near", "left_height", "left_side", "left_open", "left_pinch", "left_tilt", "left_near", "spread", "motion", "motion_side", "motion_height", "light", "warmth"];
var SLOTS = 8, STALE = 500, TICK = 15, RAMP = 20, SETTLE = 45, FRESH = 20000;
var seen = [], stamp = [], heard = -1e9, live = false, ever = false, last = 0, started = false, slot = [null];
while (slot.length <= SLOTS) slot.push({ want: 0, kept: "", id: 0, on: 0, state: "free", label: "-" });

function say(list) { outlet(1, list); }

// ---- the camera
function anything(v) {
  var c = messagename.indexOf("/ct/") === 0 ? IDS.indexOf(messagename.slice(4)) : -1, t = now(), speed;
  if (c < 0 || typeof v !== "number" || v !== v) return;
  v = limit(v, 0, 1);
  speed = stamp[c] === undefined ? 0 : (v - seen[c]) / Math.max(10, t - stamp[c]);
  seen[c] = v; stamp[c] = t; heard = t;
  if (!live) { live = ever = true; pause = 2000; }
  if (c === P.play_from && awake) { pinched(v, speed); steady(v, t); }
}
function lose() { live = false; retry = now() + pause; primed = false; if (!P.freeze) letGo(); }

// Only one device in Live can hold the port; it passes everything on to the others. If it was removed, another one takes over.
var holder = false, pause = 2000, retry = 2000;
function direct() { holder = true; }
function reclaim(t) {
  if (live || holder || t < retry) return;
  pause = Math.min(60000, pause * 2); retry = t + pause; say(["rebind"]);
}

// ---- playing
var held = null, primed = false, scale = [0, 2, 4, 5, 7, 9, 11], root = 0;
function heightOf() { return P.play_from < 6 ? 0 : P.play_from < 12 ? 6 : P.play_from === 12 ? 0 : 15; }
function pinched(v, speed) {
  var up = P.level / 100, down = up - Math.min(0.1, up / 2);
  if (P.freeze) { if (!held && v >= down) primed = false; return; }
  if (v < down) { letGo(); primed = true; }
  else if (v >= up && primed && !held && P.play) {
    primed = false;
    if (P.play === 2) { held = { cc: P.cc }; say(["cc", 176, P.cc, 127]); return; }
    held = { step: -1, velocity: Math.round(limit(100 + (30 + 97 * Math.sqrt(limit(speed * 100, 0, 1)) - 100) * P.touch / 100, 1, 127)) };
    glide();
  }
}
function ladder() {
  var list = [], p;
  if (P.reach > 0) for (p = P.note; p <= Math.min(127, P.note + P.reach); p++) if (scale.indexOf(((p - root) % 12 + 12) % 12) >= 0) list.push(p);
  return list.length ? list : [P.note];
}
// A hand that opens or leaves the picture must not run down the scale on its way, so the pitch moves only while the pinch is firm:
// within a tenth of its strongest value, which fades by a tenth a second for a pinch that has become lighter.
var firm = 0, firmAt = 0;
function steady(v, t) {
  firm = held ? Math.max(v, firm - (t - firmAt) / 10000) : 0; firmAt = t;
  if (held && v > firm - 0.1) glide();
}
// The note for the height of the hand. A held note changes only when the hand has clearly left its step.
function glide() {
  if (held.cc !== undefined || P.freeze) return;
  var list = ladder(), h = (seen[heightOf()] || 0) * list.length, step = limit(Math.floor(h), 0, list.length - 1), old = held.pitch;
  if (held.step >= 0 && h > held.step - 0.25 && h < held.step + 1.25) step = Math.min(held.step, list.length - 1);
  held.step = step;
  if (list[step] === old) return;
  held.pitch = list[step]; send(held.pitch, held.velocity);
  if (old !== undefined) send(old, 0);
}
function letGo() {
  if (!held) return;
  if (held.cc !== undefined) say(["cc", 176, held.cc, 0]); else send(held.pitch, 0);
  held = null;
}

// Switched off, deleted or on again: the prelude has ended the note, and the parameters go back to the user where they stand.
function forget() {
  if (held && held.cc !== undefined) say(["cc", 176, held.cc, 0]);
  held = null; primed = false;
  for (var i = 1; i <= SLOTS; i++) letFree(i);
}

// ---- moving the eight parameters
function shape(i, v) {
  var a = P["low_" + i], b = P["high_" + i];
  return (a + (b - a) * Math.pow(v, Math.pow(4, P["curve_" + i] / 100))) / 100;
}
function steer(i, dt, t) {
  var s = slot[i], aim, out, ms = P["smooth_" + i];
  if (!s.id || P.freeze || !awake) return;
  if (live) { aim = seen[P["source_" + i]]; if (aim === undefined) return; aim = shape(i, aim); }
  else if (s.on && P.lost === 1) { aim = s.rest; ms = Math.max(100, ms); }
  else return;
  if (!s.on) {                                                    // start from where the parameter stands, so that nothing jumps
    s.now = s.sent = s.rest = where(s); s.on = 1; s.since = s.moved = t; say(["remote", i, s.now, 0]); return;
  }
  if (s.on === 1) { if (t - s.since < SETTLE) return; s.on = 2; say(["attach", i, "id", s.id]); }
  s.now += (aim - s.now) * (ms > 0 ? 1 - Math.exp(-dt / ms) : 1);
  if (Math.abs(aim - s.now) < 1e-4) s.now = aim;
  out = s.steps ? Math.round(s.now * s.steps) / s.steps : s.now;
  if (out !== s.sent) { s.sent = out; s.moved = t; say(["remote", i, out, s.steps ? 0 : RAMP]); }
  if (!live && s.now === aim && t - s.moved > SETTLE) letFree(i);
}
function letFree(i) { if (slot[i].on === 2) say(["attach", i, "id", 0]); slot[i].on = 0; }

// ---- Live's objects. One probe moves about, because thrown-away LiveAPI objects are reported to keep logging errors.
var probe = null, me = 0;
function goId(id) { probe.id = Number(id); return Number(probe.id); }
function goPath(path) { probe.path = path; return Number(probe.id); }
function get(k) { var v = probe.get(k); return v === undefined || v === null ? [] : [].concat(v); }
function num(k) { return Number(get(k)[0]) || 0; }
function text(k) { return get(k).join(" "); }                          // a name with spaces comes as a list
function path() { return String(probe.path).replace(/"/g, ""); }
function kids(k) { var a = get(k), out = [], i; for (i = 0; i + 1 < a.length; i += 2) if (a[i] === "id" && Number(a[i + 1])) out.push(Number(a[i + 1])); return out; }
function where(s) { goId(s.id); return limit((num("value") - s.min) / (s.max - s.min), 0, 1); }

function describe(id) {
  if (!id || goId(id) !== id) return null;
  var d = { id: id, path: path(), name: text("name"), min: num("min"), max: num("max"), free: num("is_enabled") }, m = /^(live_set (?:tracks \d+|return_tracks \d+|master_track))(.*?)( parameters \d+)?$/.exec(d.path);
  if (!(d.max > d.min)) return null;
  d.steps = num("is_quantized") ? d.max - d.min : 0;
  d.tail = m ? m[2] : ""; d.owner = "Mixer"; d.track = "";
  if (m) { if (m[3]) { goPath(m[1] + m[2]); d.owner = text("name"); } goPath(m[1]); d.track = text("name"); }
  return d;
}
function ours(p) { return me && (p + " ").indexOf(me + " ") === 0; }
function pack(d) { return [d.path, d.name, d.owner, d.track].join("\n").replace(/[^A-Za-z0-9]/g, function (c) { return "_" + ("000" + c.charCodeAt(0).toString(16)).slice(-4); }); }
function unpack(s) {
  var a = String(s).replace(/_([0-9a-f]{4})/g, function (m, h) { return String.fromCharCode(parseInt(h, 16)); }).split("\n");
  return a.length === 4 ? { path: a[0], name: a[1], owner: a[2], track: a[3] } : null;
}

// ---- mapping
var waiting = [], selected = 0, pointed = 0, recent = null, watched = "", watch = [], turn = 0, mapper = false;
function changed(id, v) {
  if (id.indexOf("map_") === 0) switched(Number(id.slice(4)), v);
  else if (id === "play" || id === "freeze" && !v && !live) letGo();
}
function switched(i, on) {
  var s = slot[i];
  if (s.want === on) return;
  s.want = on;
  if (!started) return;
  if (on) s.ask = now() + 60;                                     // a preset may still be handing over its target
  else { s.ask = 0; drop(i); keep(i, ""); }
}
function keep(i, packed) { if (slot[i].kept !== packed) { slot[i].kept = packed; say(packed ? ["keep", i, 1, packed] : ["keep", i, 0]); } }
function kept(i, has, packed) {                                        // from the Set, a preset, or undo; also the echo of our own keep
  packed = has === 1 ? String(packed) : "";
  if (slot[i].kept === packed) return;
  slot[i].kept = packed;
  if (started) { drop(i); if (packed && slot[i].want) look(i); }
}
function drop(i) {
  letFree(i); slot[i].id = 0; slot[i].state = "free"; slot[i].label = "-";
  var k = waiting.indexOf(i); if (k >= 0) { waiting.splice(k, 1); listen(); }
}
function bind(i, d) {
  var s = slot[i], k;
  if (d.id !== s.id) letFree(i);
  s.id = d.id; s.min = d.min; s.max = d.max; s.steps = d.steps; s.label = d.name || "?"; s.state = "mapped"; keep(i, pack(d));
  k = waiting.indexOf(i); if (k >= 0) { waiting.splice(k, 1); listen(); }
}
function used(id) { for (var i = 1; i <= SLOTS; i++) if (slot[i].id === id) return true; return false; }
function offer(id) {                                                   // true if the first waiting slot takes this parameter
  if (used(id)) return false;
  var d = describe(id);
  if (!d || ours(d.path)) return false;
  if (!d.free) { slot[waiting[0]].state = "busy"; return false; }          // a macro or another device already moves it
  bind(waiting[0], d); return true;
}
function ask(i, t) {
  slot[i].ask = 0;
  if (slot[i].kept) return look(i);
  if (slot[i].id || waiting.indexOf(i) >= 0) return;
  waiting.push(i); slot[i].state = "waiting";
  if (waiting.length === 1 && recent && t - recent.t < FRESH && offer(recent.id)) { recent = null; return; }
  watched = ""; if (mapper && waiting.length === 1) pointed = goPath("live_set view mod_mapping_parameter");
  listen();
}
// Live's own mapping mode, where Live has it: a click or Push's mapping gesture then names the parameter.
function listen() {
  if (!mapper) return;
  var on = waiting.length > 0;
  goPath("this_device"); var id = Number(probe.id);
  goPath("live_set view"); probe.set("mod_mapping_device", "id", on ? id : 0);
}
function selection(t) {
  var id = goPath("live_set view selected_parameter"), was = selected;
  if (id && id !== was) {
    selected = id;
    if (!ours(path())) { if (waiting.length) { offer(id); return; } recent = { id: id, t: t }; }
  }
  if (waiting.length && mapper) { id = goPath("live_set view mod_mapping_parameter"); if (id !== pointed) { pointed = id; if (id) offer(id); } }
}
// While a slot waits, the parameter that moves is the one that is meant: of the selected device, or of the selected track's mixer.
function moves() {
  var dev = goPath("live_set view selected_track view selected_device"), devPath = path(), list = [], id, i, w, v;
  if (dev && !ours(devPath)) list = kids("parameters");
  goPath("live_set view selected_track mixer_device"); id = kids("volume").concat(kids("panning"), kids("sends"));
  var key = dev + "/" + id[0] + "/" + list.length;
  if (key !== watched) { watched = key; turn = 0; watch = list.concat(id).slice(0, 300).map(function (x) { goId(x); return { id: x, v: num("value") }; }); return; }
  for (i = 0; i < Math.min(50, watch.length); i++) {
    w = watch[turn = (turn + 1) % watch.length]; goId(w.id); v = num("value");
    if (v === w.v || Math.abs(v - w.v) < 0.004 * (num("max") - num("min"))) continue;
    if (num("automation_state") === 1) { w.v = v; continue; }                      // moved by the arrangement, not by a hand
    w.v = v;
    if (offer(w.id)) return;
  }
}

// ---- finding a stored target again. The place in the Set comes first; if something else is there now, the names decide.
function look(i) {
  var s = slot[i], t = unpack(s.kept), id, d;
  if (!t) { s.state = "free"; return; }
  s.label = t.name; if (s.state !== "gone") s.state = "looking";
  id = goPath(t.path); d = id ? describe(id) : null;
  if (!d || d.name !== t.name || d.owner !== t.owner || d.track !== t.track) { id = search(t); if (id) d = describe(id); else if (d && (d.owner !== t.owner || d.track !== t.track)) d = null; }
  if (d) bind(i, d); else s.state = "gone";
}
function search(t) {
  goPath("live_set"); var list = kids("tracks").concat(kids("return_tracks"), kids("master_track")), i, m, found;
  for (i = 0; i < list.length; i++) {
    goId(list[i]); if (text("name") !== t.track) continue;
    m = / mixer_device .*$/.exec(t.path);
    found = m ? goPath(path() + m[0]) : inside(kids("devices"), t, 0);
    if (found) return found;
  }
  return 0;
}
function inside(devices, t, depth) {
  var i, k, list, found;
  for (i = 0; i < devices.length; i++) {
    goId(devices[i]);
    if (text("name") === t.owner) { list = kids("parameters"); for (k = 0; k < list.length; k++) { goId(list[k]); if (text("name") === t.name) return list[k]; } }
    goId(devices[i]);
    if (depth < 6 && num("can_have_chains")) { list = kids("chains"); for (k = 0; k < list.length; k++) { goId(list[k]); found = inside(kids("devices"), t, depth + 1); if (found) return found; } }
  }
  return 0;
}
// Every second: a moved or renamed track or device changes the stored place, a deleted one is reported and looked for, because undo may bring it back.
function upkeep() {
  var i, s, p;
  for (i = 1; i <= SLOTS; i++) {
    s = slot[i];
    if (s.id) {
      p = describe(s.id);
      if (p) { s.label = p.name || "?"; keep(i, pack(p)); } else { s.id = 0; s.on = 0; s.state = "gone"; }
    } else if (P["map_" + i] && s.kept) look(i);
  }
  goPath("live_set"); p = get("scale_intervals"); if (p.length) { scale = p; root = num("root_note"); }
  goPath("this_device"); me = path();
}

// ---- time
var beat = 0, begin = new Task(start, this), timer = new Task(pulse, this), tries = 0, asked = false;
timer.interval = TICK; timer.repeat();
function bang() { begin.schedule(300); }                                 // Live has loaded the device; stored values arrive around now
function start() {
  if (started) return;
  probe = probe || new LiveAPI(null, "live_set");
  if (!goPath("live_set")) { if (++tries < 60) begin.schedule(1000); return; }
  if (!asked) { asked = true; for (var k = 1; k <= SLOTS; k++) say(["keep", k, "bang"]); begin.schedule(100); return; }   // whatever the order Live restores in, read the targets now
  started = true; retry = now() + 2000;
  selected = goPath("live_set view selected_parameter");                 // chosen before we were here
  goPath("live_set view"); mapper = String(probe.info).indexOf("mod_mapping_device") >= 0;
  upkeep();
}
function pulse() {
  var t = now(), dt = limit(t - last, 1, 200), i; last = t; beat++;
  if (live && t - heard >= STALE) lose();
  if (started) {
    reclaim(t);
    for (i = 1; i <= SLOTS; i++) { if (slot[i].ask && t >= slot[i].ask) ask(i, t); steer(i, dt, t); }
    if (beat % 7 === 0) { selection(t); if (waiting.length) moves(); }
    if (beat % 67 === 0) upkeep();
  }
  if (beat % 3 === 0) picture();
}

// ---- the display
var shown = {};
function tell(name, list) { var k = list.join("|"); if (shown[name] !== k) { shown[name] = k; show(name, list); } }
function picture() {
  var ch = [], names = [], at = [], i;
  for (i = 0; i < IDS.length; i++) ch.push(seen[i] === undefined ? 0 : Math.round(seen[i] * 200) / 200);
  for (i = 1; i <= SLOTS; i++) { names.push(slot[i].state, slot[i].label); at.push(slot[i].on ? Math.round(slot[i].sent * 100) / 100 : -1); }
  tell("camera", [live ? "live" : ever ? "lost" : "none"]); tell("seen", ch); tell("slots", names); tell("at", at);
  tell("held", [held ? 1 : 0, held && held.pitch !== undefined ? held.pitch : -1]);
}
