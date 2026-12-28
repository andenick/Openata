// The part of Bridge that touches Live. Everything an agent asks for is checked here, right before it happens: the Access
// switch, the other switches, and every argument. The socket (server.js) is only the messenger and is not trusted with any of it.
// TOOLS comes from tools.json. Live works in its own low priority queue, one request at a time.
inlets = 1; outlets = 3;           // to node.script, to the display, to the Access control
var LEVELS = ["off", "read", "control"], AUTO_OFF = [0, 15, 60, 240];
var MAX_TEXT = 128, MAX_READS = 1500, MAX_ROWS = 500, KEEP = 100, LOUDER = 12, FAR = 200000;
var ready = false, level = 0, link = "off", client = "", changes = [], counter = 0, ops = {}, opOrder = [], parts = null;
var settle = new Task(settled), patience = new Task(noAnswer), idle = new Task(timeUp), away = new Task(gone);

// ---------------------------------------------------------------- the Access switch
// A Set must never switch access on: not by its stored value, and not by automation or a macro. Only a person's hand does.
function bang() { ready = false; level = 0; if (P.access) outlet(2, 0); settle.schedule(700); state(); }
function settled() { if (P.access) outlet(2, 0); ready = true; }
function enabled(on) { if (!on && P.access) outlet(2, 0); }     // the device's own on/off button also ends access
function changed(id, value) {
  if (id === "access") access(value); else if (id === "auto_off") used();
}
function access(wanted) {
  if (!ready) return;
  if (wanted > level) {
    var no = steered();
    if (no) { trouble(no); level = 0; outlet(2, 0); close(); return; }
  }
  if (wanted === level) return;
  level = wanted;
  if (!level) { close(); return; }
  trouble("");
  used();
  if (link === "off") { link = "starting"; patience.cancel(); patience.schedule(20000); outlet(0, "script", "start"); }
  else if (link === "on") outlet(0, "access", level);
  state();                          // while "closing", n_closed starts it again
}
function close() {
  idle.cancel(); client = "";
  if (link === "on") { link = "closing"; patience.cancel(); patience.schedule(3000); outlet(0, "access", 0); }
  else if (link === "starting") { link = "off"; patience.cancel(); outlet(0, "script", "stop"); }
  state();
}
// Is the Access parameter moved by the Set instead of a person?
function steered() {
  var me = at("this_device"), all = ids(me, "parameters"), i, p, own = null;
  if (!exists(me)) return "Live is not ready yet. Try again.";
  for (i = 0; i < all.length; i++) { p = at("id " + all[i]); if (text(p, "name") === "Access") { own = p; break; } }
  if (!own) return "";
  if (Number(one(own, "automation_state"))) return "Access is automated in this Set. Delete that automation first.";
  if (!Number(one(own, "is_enabled"))) return "Access is mapped to a macro. Remove that mapping first.";
  return "";
}
function used() { idle.cancel(); if (level && AUTO_OFF[P.auto_off]) idle.schedule(AUTO_OFF[P.auto_off] * 60000); }
function timeUp() { trouble("Switched off after a quiet time."); outlet(2, 0); }
function noAnswer() {
  if (link === "closing") { link = "off"; outlet(0, "script", "stop"); if (level) { level = 0; access(P.access); } return; }
  link = "off"; outlet(0, "script", "stop"); trouble("Node for Max did not start."); outlet(2, 0);
}

// ---------------------------------------------------------------- messages from server.js
function n_up() { if (link !== "starting") return; patience.cancel(); link = "on"; outlet(0, "access", level); state(); }
function n_closed() {
  if (link !== "closing") return;
  patience.cancel(); link = "off"; outlet(0, "script", "stop");
  if (level) { var back = level; level = 0; access(back); } else state();
}
function n_failed(why) { trouble(clean(why, 160)); link = "off"; patience.cancel(); outlet(0, "script", "stop"); if (P.access) outlet(2, 0); else state(); }
// Connections are short, so the name stays on the display for two minutes after the last one.
function n_client(name) { if (name) client = clean(name, 40); away.cancel(); away.schedule(120000); state(); }
function gone() { client = ""; state(); }
// Requests arrive in pieces, because Max cuts long symbols. Each piece starts with a letter, so Max cannot take it for a number.
function n_ask(id, i, n, piece) {
  if (i === 0) parts = { id: id, text: "" };
  if (!parts || parts.id !== id) return;
  parts.text += String(piece).slice(1);
  if (i < n - 1) return;
  var job = parts.text, answer; parts = null;
  try { answer = { result: work(JSON.parse(job)) }; }
  catch (e) { answer = { error: e && e.code ? { code: e.code, message: e.message } : { code: "internal", message: "Bridge failed while working on this, so read before you try again: " + clean(e, 200) } }; }
  var out = ascii(JSON.stringify(answer)), size = 16000, count = Math.ceil(out.length / size);
  for (var k = 0; k < count; k++) outlet(0, "answer", id, k, count, "c" + out.substr(k * size, size));
}
function ascii(s) { return s.replace(/[\u007f-\uffff]/g, function (c) { return "\\u" + ("000" + c.charCodeAt(0).toString(16)).slice(-4); }); }

// ---------------------------------------------------------------- one request
function refuse(code, message) { throw { code: code, message: message }; }
function work(job) {
  if (!level) refuse("off", "The user has switched agent access off on Bridge. Only they can turn it on again.");
  var tool = null, a = job.args, key, old, answer;
  for (var i = 0; i < TOOLS.length; i++) if (TOOLS[i].name === job.tool) tool = TOOLS[i];
  if (!tool) refuse("unknown_tool", "Bridge has no tool \"" + clean(job.tool, 64) + "\". It has " + TOOLS.map(function (t) { return t.name; }).join(", ") + ". If the name looks right, update the Bridge device and its program together.");
  check(tool.inputSchema, a, "");
  n_client(clean(job.client, 40) || "Agent");
  used();
  if (tool.writes && level < 2) refuse("read_only", "The user allows reading only. Ask them to turn Access to Control on Bridge.");
  key = a.op_id === undefined ? "" : "op " + a.op_id;
  if (key && ops[key]) {
    old = ops[key];
    if (old.job !== job.tool + JSON.stringify(a)) refuse("op_reused", "This op_id was used for a different call. Choose a new one.");
    return old.answer;
  }
  answer = DO[tool.name](a);
  if (key) { ops[key] = { job: job.tool + JSON.stringify(a), answer: answer }; opOrder.push(key); if (opOrder.length > KEEP) delete ops[opOrder.shift()]; }
  return answer;
}
function may(id, name, what) { if (!P[id]) refuse("not_allowed", "The user has switched " + name + " off on Bridge, so agents may not " + what + ". Ask them if you need it."); }
function home() { return (/^live_set (?:tracks \d+|return_tracks \d+|master_track)/.exec(path(at("this_device"))) || [""])[0]; }
function within(p) { if (P.reach === 1 && (p + " ").indexOf(home() + " ") !== 0) refuse("out_of_reach", "The user lets agents change only the track that Bridge is on (Reach is This Track)."); }
// The part of JSON Schema that tools.json uses.
function check(s, v, where) {
  var types = [].concat(s.type), at_ = where || "The arguments", kind = v === null ? "null" : Array.isArray(v) ? "array" : typeof v, k, ok = false;
  for (k = 0; k < types.length; k++) if (types[k] === kind || types[k] === "integer" && kind === "number" && Math.floor(v) === v) ok = true;
  if (!ok) refuse("bad_argument", at_ + " must be " + types.join(" or ") + ", not " + kind + ".");
  if (kind === "object") {
    for (k in v) if (!own(s.properties, k)) refuse("bad_argument", "There is no \"" + clean(k, 40) + "\"" + (where ? " in " + where : "") + ". Known: " + (Object.keys(s.properties).join(", ") || "nothing") + ".");
    (s.required || []).forEach(function (r) { if (!own(v, r)) refuse("bad_argument", (where ? where + "." : "") + r + " is missing."); });
    for (k in v) check(s.properties[k], v[k], (where ? where + "." : "") + k);
  } else if (kind === "array") {
    if (v.length < (s.minItems || 0) || v.length > s.maxItems) refuse("bad_argument", at_ + " has " + v.length + " entries; allowed are " + (s.minItems || 0) + " to " + s.maxItems + ".");
    for (k = 0; k < v.length; k++) check(s.items, v[k], where + "[" + k + "]");
  } else if (kind === "string") {
    if (v.length > (s.maxLength || 200) || v.length < (s.minLength || 0)) refuse("bad_argument", at_ + " must have " + (s.minLength || 0) + " to " + (s.maxLength || 200) + " characters.");
    if (s.enum && s.enum.indexOf(v) < 0) refuse("bad_argument", at_ + " must be one of " + s.enum.join(", ") + ".");
    if (s.pattern && !new RegExp(s.pattern).test(v)) refuse("bad_argument", at_ + " is not a handle of the right kind. Copy one from live_overview, for example " + sample(s.pattern) + ".");
  } else if (kind === "number" && !(v >= (s.minimum === undefined ? -1e9 : s.minimum) && v <= (s.maximum === undefined ? 1e9 : s.maximum))) refuse("bad_argument", at_ + " = " + v + " is outside " + s.minimum + " to " + s.maximum + ".");
}
function sample(pattern) { return /\(?([a-z]+)/.exec(pattern)[1] + "-12"; }
function own(o, k) { return Object.prototype.hasOwnProperty.call(o || {}, k); }
// Names come from the project. They are shown as data: no control or direction characters, and not endless.
function clean(s, max) { return String(s === undefined || s === null ? "" : s).replace(/[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]/g, "").trim().slice(0, max || MAX_TEXT); }
function many(n, word) { return n + " " + word + (n === 1 ? "" : "s"); }
// Some clip types or older Live versions may hide signature properties.
function readMeter(o, into) {
  try {
    var beats = Number(one(o, "signature_numerator")), unit = Number(one(o, "signature_denominator"));
    if (beats > 0 && beats <= 99 && beats % 1 === 0 && [1, 2, 4, 8, 16, 32, 64].indexOf(unit) >= 0) into.meter = beats + "/" + unit;
  } catch (_) {}
}
function tidy(v) { return Math.round(v * 10000) / 10000; }

// ---------------------------------------------------------------- Live objects
function at(p) { return new LiveAPI(null, p); }
function exists(o) { return Number(o.id) > 0; }
function path(o) { return String(o.unquotedpath || o.path).replace(/"/g, ""); }
function one(o, k) { var v = o.get(k); return v !== null && typeof v === "object" ? v[0] : v; }
function text(o, k) { return clean([].concat(o.get(k)).join(" ")); }
function flag(o, k) { return Number(one(o, k)) === 1; }
function ids(o, k) { return [].concat(o.get(k) || []).filter(function (x) { return x !== "id" && Number(x) > 0; }); }
var PLACES = {
  track: /^live_set (tracks \d+|return_tracks \d+|master_track)$/, scene: /^live_set scenes \d+$/,
  clip: /^live_set tracks \d+ (clip_slots \d+ clip|arrangement_clips \d+)$/,
  device: /^live_set (tracks \d+|return_tracks \d+|master_track) devices \d+( (chains|return_chains) \d+ devices \d+)*$/
};
// A handle is a word and Live's own id, so it can go stale but never points to something else.
function find(handle, kind) {
  var o = at("id " + handle.split("-")[1]);
  if (!exists(o)) refuse("gone", "There is no " + handle + " any more. It was deleted, or the handle is from another session. Call live_overview.");
  if (!PLACES[kind].test(path(o))) refuse("wrong_kind", handle + " is not a " + kind + " of this Set. Copy the handle from live_overview.");
  return o;
}
function number(p) { return Number(/(\d+)$/.exec(p)[1]) + 1; }
// One step in Live's undo history for one change, where this version of Live offers that to devices.
function step(f) {
  var s = at("live_set"), can = String(s.info || "").indexOf("begin_undo_step") >= 0;
  if (can) s.call("begin_undo_step");
  try { return f(); } finally { if (can) s.call("end_undo_step"); }
}
// undo is a function, or null for what nobody can take back, or false for an undo itself: Live can take that back, this list cannot.
function remember(why, what, undo) {
  var c = { id: "tx-" + (++counter), who: client, why: clean(why, 120), what: what, undo: undo, undone: false };
  changes.push(c); if (changes.length > KEEP) changes.shift();
  outlet(1, "show", "last", c.id, c.why, c.what, undo === null ? 0 : 1); state();
  return c.id;
}

// ---------------------------------------------------------------- notes
function midiClip(handle, write) {
  var c = find(handle, "clip");
  if (!flag(c, "is_midi_clip")) refuse("audio_clip", handle + " is an audio clip. It has no notes.");
  if (write) { within(path(c)); if (flag(c, "is_recording")) refuse("recording", "The user is recording into " + handle + ". Wait until they stop."); }
  return c;
}
function span(c) {
  var n = function (k) { return Number(one(c, k)) || 0; }, from = Math.min(0, n("start_marker"), n("loop_start"));
  return { from: from, to: Math.max(n("end_marker"), n("loop_end"), from + n("length")) };
}
// All of them, also those behind the end of the clip: they are there when the user makes it longer.
function readNotes(c) {
  var got = c.call("get_notes_extended", 0, 128, span(c).from, FAR), list;
  try { list = (typeof got === "string" ? JSON.parse(got) : got).notes; } catch (e) { refuse("unreadable", "Live did not hand over the notes of this clip."); }
  return [].concat(list || []).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; });
}
function chance(n) { return n.probability === undefined ? 1 : n.probability; }
function row(n) { var r = [n.pitch, tidy(n.start_time), tidy(n.duration), tidy(n.velocity)]; if (chance(n) < 1) r.push(tidy(chance(n))); return r; }
function like(n, r) { return n.pitch === r[0] && near(n.start_time, r[1]) && near(n.duration, r[2]) && Math.abs(n.velocity - r[3]) < 0.01 && near(chance(n), r.length > 4 ? r[4] : 1); }
function near(a, b) { return Math.abs(a - b) < 0.001; }
function version(list) {
  var s = list.map(function (n) { return row(n).join() + (n.mute ? "m" : ""); }).join(";"), h = 2166136261;
  for (var i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
  return "v" + (h >>> 0).toString(16) + "-" + list.length;
}
function rows(given, first) {
  given.forEach(function (r, i) {
    var bad = Math.floor(r[0]) !== r[0] || r[0] < 0 || r[0] > 127 ? "pitch " + r[0] + " must be a whole number from 0 to 127" : !(r[1] >= first && r[1] <= FAR / 2) ? "start " + r[1] + " must be from " + tidy(first) + " to " + FAR / 2 :
      !(r[2] >= 0.001 && r[2] <= 10000) ? "length " + r[2] + " must be above 0 beats" : !(r[3] >= 1 && r[3] <= 127) ? "velocity " + r[3] + " must be from 1 to 127" : r.length > 4 && !(r[4] >= 0 && r[4] <= 1) ? "chance " + r[4] + " must be from 0 to 1" : "";
    if (bad) refuse("bad_note", "notes[" + i + "]: " + bad + ". A row is [pitch, start, length, velocity]. Nothing was changed.");
  });
  return given;
}
// Live shortens a note when another one starts on the same pitch. That would quietly change what the user has, so say no first.
function noOverlap(fresh, there) {
  var all = fresh.map(function (r, i) { return { p: r[0], a: r[1], b: r[1] + r[2], i: i }; }).concat(there.map(function (n) { return { p: n.pitch, a: n.start_time, b: n.start_time + n.duration, i: -1 }; }));
  all.sort(function (x, y) { return x.p - y.p || x.a - y.a; });
  for (var k = 1, last = all[0]; k < all.length; k++) {
    var n = all[k];
    if (n.p === last.p && n.a < last.b - 0.0005 && (n.i >= 0 || last.i >= 0)) {
      var both = n.i >= 0 && last.i >= 0;
      refuse("overlap", "notes[" + (n.i >= 0 ? n.i : last.i) + "] overlaps " + (both ? "notes[" + last.i + "]" : "a note already in the clip") + " on pitch " + n.p + " at beat " + tidy(n.a) + ". Shorten or move it" + (both ? "" : ", or use replace") + ". Nothing was changed.");
    }
    if (n.p !== last.p || n.b > last.b) last = n;
  }
}
function toLive(r) { var n = { pitch: r[0], start_time: r[1], duration: r[2], velocity: r[3] }; if (r.length > 4) n.probability = r[4]; return n; }
function put(c, list) { if (list.length) c.call("add_new_notes", { notes: list }); }
function takeOut(c, list) {
  if (!list.length) return;
  c.call.apply(c, ["remove_notes_by_id"].concat(list.map(function (n) { return n.note_id; })));
  var gone = {}; list.forEach(function (n) { gone[n.note_id] = true; });
  if (readNotes(c).some(function (n) { return gone[n.note_id]; })) refuse("not_landed", "Live did not remove the old notes, so no new ones were written. Read the clip again.");
}
function landed(c, fresh) { var now = readNotes(c), left = now.slice(), n = 0; fresh.forEach(function (r) { for (var i = 0; i < left.length; i++) if (like(left[i], r)) { left.splice(i, 1); n++; return; } }); return { n: n, now: now }; }
function takeBackNotes(handle, added, removed) {
  return function () {
    var c, kept = [], out = [], back = [], now;
    may("notes", "Notes", "write notes");
    c = midiClip(handle, true); now = readNotes(c);
    added.forEach(function (r) { for (var i = 0; i < now.length; i++) if (like(now[i], r)) { out.push(now[i]); now.splice(i, 1); return; } kept.push("note " + r[0] + " at beat " + r[1] + ": changed since"); });
    removed.forEach(function (n) {
      var free = !now.some(function (m) { return m.pitch === n.pitch && m.start_time < n.start_time + n.duration - 0.0005 && n.start_time < m.start_time + m.duration - 0.0005; });
      if (free) { var copy = {}, k; for (k in n) if (k !== "note_id") copy[k] = n[k]; back.push(copy); } else kept.push("note " + n.pitch + " at beat " + tidy(n.start_time) + ": something else is there now");
    });
    takeOut(c, out); put(c, back);
    return { done: out.length + back.length, what: many(out.length, "note") + " taken out, " + back.length + " put back in " + handle, kept: kept };
  };
}
function silent(c, fresh) {
  var end = Number(one(c, flag(c, "looping") ? "loop_end" : "end_marker")), n = fresh.filter(function (r) { return r[1] >= end; }).length;
  return n ? n + " of the notes start after the clip ends at beat " + tidy(end) + " and will not sound." : undefined;
}

// ---------------------------------------------------------------- parameters
function unit(p, v) { return clean([].concat(p.call("str_for_value", v)).join(" "), 40); }
// "-6.0 dB" -> { n: -6, u: "db" }. Kilohertz and seconds become hertz and milliseconds, so that "2 kHz" finds "2000 Hz".
function measure(s) {
  s = String(s).trim();
  var pan = /^(\d+(?:\.\d+)?)\s*([lr])$/i.exec(s), m;
  if (pan) return { n: Number(pan[1]) * (/l/i.test(pan[2]) ? -1 : 1), u: "pan" };
  if (/^c(entre|enter)?$/i.test(s)) return { n: 0, u: "pan" };
  m = /^([+\-\u2212]?)\s*(inf|\u221e|\d+(?:\.\d+)?|\.\d+)\s*([^\d\s]{0,8})$/i.exec(s);
  if (!m) return null;
  var n = (/^(inf|\u221e)$/i.test(m[2]) ? Infinity : Number(m[2])) * (m[1] && m[1] !== "+" ? -1 : 1), u = m[3].toLowerCase();
  return u === "khz" ? { n: n * 1000, u: "hz" } : u === "s" || u === "sec" ? { n: n * 1000, u: "ms" } : { n: n, u: u };
}
function parameters(handle) {
  var out = [], count = {}, k = 0, add = function (o, name) { if (exists(o)) { count[name] = (count[name] || 0) + 1; out.push({ o: o, name: count[name] > 1 ? name + " #" + count[name] : name }); } };
  if (handle.indexOf("mixer-") === 0) {
    var m = path(find("track" + handle.slice(5), "track")) + " mixer_device";
    add(at(m + " volume"), "Volume"); add(at(m + " panning"), "Pan");
    ids(at(m), "sends").forEach(function (id) { add(at("id " + id), "Send " + String.fromCharCode(65 + k++)); });
  } else ids(find(handle, "device"), "parameters").slice(0, 2000).forEach(function (id) { var o = at("id " + id); add(o, text(o, "name")); });
  return out;
}
function pick(list, name) {
  var i, low = name.toLowerCase(), close = [];
  for (i = 0; i < list.length; i++) if (list[i].name === name) return list[i];
  for (i = 0; i < list.length && close.length < 6; i++) if (list[i].name.toLowerCase().indexOf(low) >= 0 || low.indexOf(list[i].name.toLowerCase()) >= 0) close.push(list[i].name);
  refuse("unknown_param", "There is no parameter \"" + clean(name, 64) + "\"." + (close.length ? " Close: " + close.join(", ") + "." : " live_get_device lists them.") + " Nothing was changed.");
}
function choices(p) { return Number(one(p.o, "is_quantized")) ? [].concat(p.o.get("value_items") || []).map(function (x) { return clean(x, 64); }) : []; }
function look(p) {
  var now = Number(one(p.o, "value")), items = choices(p), r = { name: p.name, now: items.length ? items[now - Number(one(p.o, "min"))] || unit(p.o, now) : unit(p.o, now) };
  if (items.length) { r.choices = items.slice(0, 40); if (items.length > 40) r.more_choices = items.length - 40; }
  else r.range = unit(p.o, Number(one(p.o, "min"))) + " to " + unit(p.o, Number(one(p.o, "max")));
  if (Number(one(p.o, "automation_state")) === 1) r.automated = true;
  if (!flag(p.o, "is_enabled")) r.locked = true;
  return r;
}
// Turns what the agent wrote into Live's internal value, or refuses and says what would work.
function valueFor(p, want) {
  var o = p.o, lo = Number(one(o, "min")), hi = Number(one(o, "max")), items = choices(p), i, m, end = " Nothing was changed.";
  if (!flag(o, "is_enabled")) refuse("locked", p.name + " is controlled by a macro or another device, so it cannot be set here." + end);
  if (typeof want === "boolean") { if (items.length !== 2) refuse("wrong_unit", p.name + " is not a switch." + end); return want ? hi : lo; }
  if (typeof want === "number") {
    if (want < lo || want > hi) refuse("out_of_range", p.name + " = " + want + ": a bare number is Live's internal value, here " + tidy(lo) + " to " + tidy(hi) + ". Give text as Live shows it, from \"" + unit(o, lo) + "\" to \"" + unit(o, hi) + "\"." + end);
    if (Number(one(o, "is_quantized")) && Math.floor(want) !== want) refuse("out_of_range", p.name + " takes whole numbers only." + end);
    return want;
  }
  if (items.length) {
    for (i = 0; i < items.length; i++) if (items[i].toLowerCase() === want.trim().toLowerCase()) return lo + i;
    m = measure(want);
    for (i = 0; m && i < items.length; i++) { var x = measure(items[i]); if (x && x.u === m.u && x.n === m.n) return lo + i; }
    refuse("unknown_choice", p.name + " has no choice \"" + clean(want, 40) + "\". Choices: " + items.slice(0, 20).join(", ") + (items.length > 20 ? ", ..." : "") + "." + end);
  }
  m = measure(want);
  var a = measure(unit(o, lo)), b = measure(unit(o, hi)), mid = measure(unit(o, (lo + hi) / 2)), f = function (v) { var q = measure(unit(o, v)); return q ? q.n : NaN; };
  if (!a || !b || !mid) refuse("no_text", "Live does not show " + p.name + " as a plain number. Use its internal value, " + tidy(lo) + " to " + tidy(hi) + "." + end);
  if (!m || m.u !== mid.u) refuse("wrong_unit", p.name + " is shown as \"" + unit(o, Number(one(o, "value"))) + "\". Write the value the same way, with its unit." + end);
  var up = b.n > a.n;
  if (m.n < Math.min(a.n, b.n) || m.n > Math.max(a.n, b.n)) refuse("out_of_range", p.name + " = " + clean(want, 40) + " is outside " + unit(o, lo) + " to " + unit(o, hi) + "." + end);
  // The display is rounded, so many internal values look the same. Take the middle of those that show the wanted number.
  var edge = function (strict) { var l = lo, h = hi, c, q; for (var n = 0; n < 40; n++) { c = (l + h) / 2; q = f(c); if (up ? (strict ? q > m.n : q >= m.n) : (strict ? q < m.n : q <= m.n)) h = c; else l = c; } return (l + h) / 2; };
  var v = f(lo) === m.n ? lo : f(hi) === m.n ? hi : (edge(false) + edge(true)) / 2, off = Math.abs(f(v) - m.n);
  if (!(f(v) === m.n || off <= Math.max(0.05, Math.abs(m.n) * 0.01))) refuse("out_of_range", p.name + " cannot be set to " + clean(want, 40) + ". The nearest value is " + unit(o, v) + "." + end);
  return v;
}
function notTooLoud(p, handle, from, to) {
  var a = measure(unit(p.o, from)), b = measure(unit(p.o, to));
  if (!a || !b || b.u !== "db" || !(b.n > a.n) || !/gain|volume|output|level|drive|makeup|send/i.test(p.name) || /thresh/i.test(p.name)) return;
  if (b.n > -12 && b.n - a.n > LOUDER) refuse("level_jump", p.name + " would go up from " + unit(p.o, from) + " to " + unit(p.o, to) + ". Protect the user's ears: at most " + LOUDER + " dB louder in one step, and let them listen. Nothing was changed.");
  if (handle.indexOf("mixer-") === 0 && p.name === "Volume" && b.n > 0) refuse("level_jump", "Agents may not raise a track above 0 dB. Lower other tracks instead. Nothing was changed.");
}
// An agent must not be able to change its own permissions, on this Bridge or another.
function notMine(handle, list) {
  var me = handle.indexOf("device-") === 0 && Number(at("this_device").id) === Number(handle.slice(7));
  if (me || list.some(function (p) { return p.name === "Access" && choices(p).join() === "Off,Read,Control"; })) refuse("protected", "Agents cannot change the settings of Bridge. Only the user can.");
}

// ---------------------------------------------------------------- the tools
var DO = {
  live_overview: function (a) {
    var s = at("live_set"), all = ids(s, "tracks"), scenes = ids(s, "scenes"), first = (a.from_track || 1) - 1, row1 = (a.from_scene || 1) - 1, reads = 0, more = [], here = all.slice(first, first + 24), i;
    if (a.tracks) here = a.tracks.map(function (h) { return find(h, "track").id; });
    else if (first + 24 < all.length) more.push("from_track " + (first + 25) + " of " + all.length);
    var rowIds = scenes.slice(row1, row1 + 32);
    if (row1 + 32 < scenes.length) more.push("from_scene " + (row1 + 33) + " of " + scenes.length);
    var root = Number(one(s, "root_note")), names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], out = {
      tempo: tidy(Number(one(s, "tempo"))), meter: one(s, "signature_numerator") + "/" + one(s, "signature_denominator"), playing: flag(s, "is_playing"),
      scale: { name: names[root] + " " + text(s, "scale_name"), on: flag(s, "scale_mode"), pitch_classes: [].concat(s.get("scale_intervals") || []).map(function (x) { return (Number(x) + root) % 12; }) },
      access: { level: LEVELS[level], change: P.reach ? "only " + handleAt(home(), "track") : "whole Set", allowed: [["notes", P.notes], ["devices", P.devices], ["launch", P.launch], ["create", P.create]].filter(function (x) { return x[1]; }).map(function (x) { return x[0]; }), keep_user_notes: !!P.protect },
      tracks: here.map(function (id) { return track(at("id " + id), true); })
    };
    function track(t, clips) {
      var p = path(t), r = { track: "track-" + t.id, number: /tracks \d+$/.test(p) ? number(p) : undefined, name: text(t, "name") };
      if (/ tracks/.test(p)) {
        r.kind = flag(t, "is_foldable") ? "group" : flag(t, "has_midi_input") ? "midi" : "audio";
        if (flag(t, "mute")) r.muted = true;
        if (flag(t, "solo")) r.solo = true;
        if (flag(t, "can_be_armed") && flag(t, "arm")) r.armed = true;
      }
      r.devices = ids(t, "devices").slice(0, 32).map(device);
      if (clips && r.kind && r.kind !== "group") {
        r.clips = [];
        ids(t, "clip_slots").slice(row1, row1 + 32).forEach(function (id, n) {
          if (++reads > MAX_READS) return;
          var slot = at("id " + id); if (!flag(slot, "has_clip")) return;
          var c = at(path(slot) + " clip"), e = { clip: "clip-" + c.id, scene: row1 + n + 1, name: text(c, "name"), beats: tidy(Number(one(c, "length"))) };
          if (flag(c, "is_playing")) e.playing = true;
          if (flag(c, "is_audio_clip")) e.audio = true;
          r.clips.push(e);
        });
      }
      return r;
    }
    function device(id) { var d = at("id " + id), r = { device: "device-" + id, name: text(d, "name") }, kind = text(d, "class_display_name"); if (kind && kind !== r.name) r.kind = kind; if (!flag(d, "is_active")) r.off = true; return r; }
    if (!a.tracks) {
      out.scenes = rowIds.map(function (id, n) { var r = { scene: "scene-" + id, number: row1 + n + 1 }, name = text(at("id " + id), "name"); if (name) r.name = name; return r; });
      if (!first) { out.returns = ids(s, "return_tracks").map(function (id) { return track(at("id " + id)); }); out.main = track(at("live_set master_track")); }
    }
    if (reads > MAX_READS) more.push("clips were left out; ask with tracks");
    if (changes.length) out.last_changes = changes.slice(-5).reverse().map(function (c) { var r = { change: c.id, by: c.who, reason: c.why, what: c.what }; if (c.undone) r.undone = true; return r; });
    if (more.length) out.more = more;
    return out;
  },

  live_selection: function () {
    var out = {}, seen = function (p, f) { var o = at(p); if (exists(o)) f(at("id " + o.id)); };
    seen("live_set view selected_track", function (t) { out.track = { track: "track-" + t.id, name: text(t, "name") }; });
    seen("live_set view selected_scene", function (s) { out.scene = { scene: "scene-" + s.id, number: number(path(s)) }; });
    seen("live_set view highlighted_clip_slot", function (s) { out.slot = flag(s, "has_clip") ? "clip-" + at(path(s) + " clip").id : "empty"; });
    seen("live_set view detail_clip", function (c) {
      var song = at("live_set"), tempo = Number(one(song, "tempo"));
      out.clip = { clip: "clip-" + c.id, name: text(c, "name"), kind: flag(c, "is_midi_clip") ? "midi" : "audio", beats: tidy(Number(one(c, "length"))) };
      if (isFinite(tempo) && tempo > 0) out.tempo = tidy(tempo);
      readMeter(song, out);
      readMeter(c, out.clip);
    });
    seen("live_set view selected_track view selected_device", function (d) { out.device = { device: "device-" + d.id, name: text(d, "name") }; });
    seen("live_set view selected_parameter", function (p) { out.parameter = { name: text(p, "name"), now: unit(p, Number(one(p, "value"))) }; });
    return out;
  },

  live_get_notes: function (a) {
    var c = midiClip(a.clip), all = readNotes(c), s = span(c), from = a.from === undefined ? s.from : a.from, to = a.to === undefined ? FAR : a.to;
    var list = all.filter(function (n) { return n.start_time >= from - 0.0005 && n.start_time < to - 0.0005; }), out = { clip: a.clip, name: text(c, "name"), from: tidy(from), to: tidy(a.to === undefined ? s.to : to), loop: flag(c, "looping") ? [tidy(Number(one(c, "loop_start"))), tidy(Number(one(c, "loop_end")))] : undefined };
    if (list.length > MAX_ROWS) {                       // cut between beats, so that the next page starts cleanly
      var cut = MAX_ROWS; while (cut > 1 && near(list[cut - 1].start_time, list[cut].start_time)) cut--;
      if (cut > 1) { out.to = tidy(list[cut].start_time); out.more = "Read on with from " + out.to; list = list.slice(0, cut); }
    }
    out.columns = "pitch, start, length, velocity, chance if below 1";
    out.notes = list.map(row);
    var off = list.filter(function (n) { return n.mute; }).length; if (off) out.switched_off = off + " of these notes are deactivated in Live";
    out.version = version(all);
    return out;
  },

  live_set_notes: function (a) {
    may("notes", "Notes", "write notes");
    var c = midiClip(a.clip, true), now = readNotes(c), s = span(c), fresh = rows(a.notes, s.from), out = [], keep = [], where = " Call live_get_notes again and repeat your change on the new notes.";
    if (a.mode === "add") {
      if (a.from !== undefined || a.to !== undefined) refuse("bad_argument", "from and to belong to replace. add uses the start of each note.");
      if (!fresh.length) refuse("bad_argument", "add needs at least one note.");
      if (a.version !== undefined && a.version !== version(now)) refuse("conflict", "The clip has changed since you read it." + where);
      keep = now;
    } else {
      if (a.version === undefined) refuse("bad_argument", "replace needs version from live_get_notes.");
      if (a.version !== version(now)) refuse("conflict", "The clip has changed since you read it." + where);
      var from = a.from === undefined ? s.from : a.from, to = a.to === undefined ? FAR : a.to;
      if (!(to > from)) refuse("bad_argument", "to must be later than from.");
      fresh.forEach(function (r, i) { if (a.from !== undefined && r[1] < from - 0.0005 || a.to !== undefined && r[1] >= to - 0.0005) refuse("bad_note", "notes[" + i + "] starts at beat " + r[1] + ", outside the range from..to. Nothing was changed."); });
      now.forEach(function (n) {
        if (n.start_time < from - 0.0005 || n.start_time >= to - 0.0005) { keep.push(n); return; }
        for (var i = 0; i < fresh.length; i++) if (like(n, fresh[i])) { fresh = fresh.slice(0, i).concat(fresh.slice(i + 1)); keep.push(n); return; }
        out.push(n);
      });
      if (P.protect && out.some(function (n) { return !mine(a.clip, n); })) refuse("not_allowed", "The user has switched Protect on, so agents may not remove or change the notes they made. Use add, or ask them.");
    }
    noOverlap(fresh, keep);
    if (!fresh.length && !out.length) return { status: "unchanged", version: version(now) };
    var got;
    step(function () { takeOut(c, out); put(c, fresh.map(toLive)); got = landed(c, fresh); });
    var id = remember(a.reason, many(fresh.length, "note") + " in, " + out.length + " out in " + (text(c, "name") || a.clip), takeBackNotes(a.clip, fresh, out));
    changes[changes.length - 1].notes = { clip: a.clip, rows: fresh };
    return { status: got.n === fresh.length ? "landed" : "partly landed", change: id, written: got.n, of: fresh.length, removed: out.length, untouched: keep.length, version: version(got.now), note: silent(c, fresh) };
  },

  live_get_device: function (a) {
    var list = parameters(a.device), first = (a.from || 1) - 1, out = { device: a.device }, o;
    if (a.device.indexOf("device-") === 0) {
      o = find(a.device, "device"); out.name = text(o, "name"); out.kind = text(o, "class_display_name");
      if (flag(o, "can_have_chains")) out.inside = ids(o, "chains").slice(0, 32).map(function (id) { var ch = at("id " + id); return { chain: text(ch, "name"), devices: ids(ch, "devices").slice(0, 16).map(function (d) { return { device: "device-" + d, name: text(at("id " + d), "name") }; }) }; });
    } else out.name = text(find("track" + a.device.slice(5), "track"), "name");
    var some = a.params ? a.params.map(function (n) { return pick(list, n); }) : list.slice(first, first + 64);
    out.params = some.map(look);
    if (!a.params && first + 64 < list.length) out.more = "Read on with from " + (first + 65) + " of " + list.length;
    return out;
  },

  live_set_device: function (a) {
    may("devices", "Devices", "change devices or the mixer");
    var list = parameters(a.device), seen = {}, todo;
    notMine(a.device, list);
    within(path(a.device.indexOf("mixer-") === 0 ? find("track" + a.device.slice(5), "track") : find(a.device, "device")));
    todo = a.changes.map(function (c) {
      var p = pick(list, c.name), from = Number(one(p.o, "value")), to = valueFor(p, c.value);
      if (seen["p " + p.name]) refuse("bad_argument", p.name + " is in the list twice. Nothing was changed.");
      seen["p " + p.name] = true;
      notTooLoud(p, a.device, from, to);
      return { p: p, id: p.o.id, from: from, to: to, was: look(p).now };
    });
    step(function () { todo.forEach(function (t) { t.p.o.set("value", t.to); }); });
    var fine = true, out = todo.map(function (t) {
      var now = Number(one(t.p.o, "value")), r = { name: t.p.name, from: t.was, to: look(t.p).now };
      if (Math.abs(now - t.to) > 1e-4 * Math.max(1, Math.abs(t.to))) { r.problem = "Live kept another value"; fine = false; }
      if (Number(one(t.p.o, "automation_state"))) r.automated = "This has automation. The user can bring it back with Re-Enable Automation.";
      t.to = now; return r;
    });
    var id = remember(a.reason, out.slice(0, 3).map(function (r) { return r.name + " " + r.to; }).join(", ") + (out.length > 3 ? " and " + (out.length - 3) + " more" : ""), function () {
      var kept = [], n = 0;
      may("devices", "Devices", "change devices or the mixer");
      todo.slice().reverse().forEach(function (t) {
        var o = at("id " + t.id);
        if (!exists(o)) kept.push(t.p.name + ": the device is gone"); else if (Math.abs(Number(one(o, "value")) - t.to) > 1e-4 * Math.max(1, Math.abs(t.to))) kept.push(t.p.name + ": the user has moved it since");
        else { within(path(o)); o.set("value", t.from); n++; }
      });
      return { done: n, what: many(n, "value") + " put back", kept: kept };
    });
    return { status: fine ? "landed" : "partly landed", change: id, changes: out };
  },

  live_launch: function (a) {
    may("launch", "Launch", "start or stop clips");
    var kind = a.target.split("-")[0], go = a.action === "launch", o, now = {};
    if (go && kind !== "clip" && kind !== "scene") refuse("bad_argument", "launch takes a clip or a scene.");
    if (!go && kind === "scene") refuse("bad_argument", "A scene cannot be stopped. Stop a clip, a track, or all.");
    if (kind === "all") { if (P.reach) within("live_set"); at("live_set").call("stop_all_clips"); }
    else {
      o = find(a.target, kind); within(path(o));
      if (kind === "clip" && !/ clip_slots /.test(path(o))) refuse("wrong_kind", a.target + " is in the arrangement. Only session clips can be launched.");
      o.call(go ? "fire" : kind === "clip" ? "stop" : "stop_all_clips");
      if (kind === "clip") now = { playing: flag(o, "is_playing"), waiting: flag(o, "is_triggered") };
    }
    remember(a.reason, (go ? "Launched " : "Stopped ") + (kind === "all" ? "all clips" : text(o, "name") || a.target), null);
    return { status: "sent", now: kind === "clip" ? now : undefined, note: "Live starts and stops clips at its next launch point. This cannot be undone." };
  },

  live_create: function (a) {
    may("create", "Create", "add clips or scenes");
    var s = at("live_set"), id, o, handle;
    if (a.kind === "scene") {
      ["track", "beats", "notes"].forEach(function (k) { if (a[k] !== undefined) refuse("bad_argument", k + " belongs to a clip, not to a scene."); });
      if (P.reach) within("live_set");
      var before = ids(s, "scenes"), index = a.scene === undefined ? -1 : number(path(find(a.scene, "scene")));
      step(function () {
        s.call("create_scene", index);
        id = ids(at("live_set"), "scenes").filter(function (x) { return before.indexOf(x) < 0; })[0];
        if (id && a.name) at("id " + id).set("name", clean(a.name, 64));
      });
      if (!id) refuse("not_landed", "Live did not add a scene. Some editions of Live allow only a few scenes.");
      handle = "scene-" + id;
      return { status: "landed", change: remember(a.reason, "New scene " + (clean(a.name, 64) || number(path(at("id " + id)))), function () {
        var x = at("id " + id);
        may("create", "Create", "add or remove clips and scenes");
        if (!exists(x)) return { done: 0, what: "", kept: ["the scene is already gone"] };
        if (!flag(x, "is_empty")) return { done: 0, what: "", kept: ["the scene has clips in it now"] };
        at("live_set").call("delete_scene", number(path(x)) - 1);
        return { done: 1, what: "the new scene removed", kept: [] };
      }), scene: handle, number: number(path(at("id " + id))) };
    }
    if (a.track === undefined || a.scene === undefined) refuse("bad_argument", "A clip needs a track and a scene.");
    var t = find(a.track, "track"), fresh = rows(a.notes || [], 0), slotPath = path(t) + " clip_slots " + (number(path(find(a.scene, "scene"))) - 1), slot = at(slotPath), got;
    if (fresh.length) may("notes", "Notes", "write notes");
    within(path(t));
    if (!/ tracks/.test(path(t)) || !flag(t, "has_midi_input") || flag(t, "is_foldable")) refuse("wrong_kind", a.track + " is not a MIDI track.");
    if (flag(slot, "has_clip")) refuse("occupied", "There is already a clip in that slot. Bridge never replaces a clip. Choose an empty slot or add a scene.");
    noOverlap(fresh, []);
    var beats = a.beats || Number(one(s, "signature_numerator")) * 4 / Number(one(s, "signature_denominator")) || 4;
    step(function () {
      slot.call("create_clip", beats);
      o = at(slotPath + " clip");
      if (!exists(o)) refuse("not_landed", "Live did not make the clip.");
      if (a.name) o.set("name", clean(a.name, 64));
      put(o, fresh.map(toLive)); got = landed(o, fresh);
    });
    id = o.id; handle = "clip-" + id;
    var left = version(got.now), called = text(o, "name");
    var tx = remember(a.reason, "New clip " + (called || handle) + ", " + many(got.n, "note"), function () {
      var c = at("id " + id);
      may("create", "Create", "add or remove clips and scenes");
      if (!exists(c)) return { done: 0, what: "", kept: ["the clip is already gone"] };
      if (version(readNotes(c)) !== left || text(c, "name") !== called) return { done: 0, what: "", kept: ["the clip has been edited since"] };
      within(path(c));
      at(path(c).replace(/ clip$/, "")).call("delete_clip");
      return { done: 1, what: "the new clip removed", kept: [] };
    });
    changes[changes.length - 1].notes = { clip: handle, rows: fresh };
    return { status: got.n === fresh.length ? "landed" : "partly landed", change: tx, clip: handle, written: got.n, of: fresh.length, version: left, note: silent(o, fresh) };
  },

  live_undo: function (a) {
    var c = null, i, r;
    for (i = changes.length - 1; i >= 0 && !c; i--) if (a.change ? changes[i].id === a.change : changes[i].undo && !changes[i].undone) c = changes[i];
    if (!c) refuse("nothing", a.change ? "There is no change " + a.change + " in this session." : "There is no change by an agent left to take back.");
    if (c.undone) refuse("nothing", c.id + " has already been taken back.");
    if (!c.undo) refuse("nothing", c.id + " (" + c.what + ") cannot be taken back.");
    step(function () { r = c.undo(); });
    if (r.done) c.undone = true;
    return { status: r.done ? "landed" : "unchanged", undone: c.id, change: r.done ? remember("undo " + c.id, r.what, false) : undefined, did: r.what || undefined, kept: r.kept.length ? r.kept.slice(0, 20) : undefined };
  }
};
function mine(clip, n) { return changes.some(function (c) { return !c.undone && c.notes && c.notes.clip === clip && c.notes.rows.some(function (r) { return like(n, r); }); }); }
function handleAt(p, kind) { var o = at(p); return exists(o) ? kind + "-" + o.id : "nothing"; }

// ---------------------------------------------------------------- the display
function state() { outlet(1, "show", "state", level, link, client); }
function trouble(why) { outlet(1, "show", "trouble", why); }
