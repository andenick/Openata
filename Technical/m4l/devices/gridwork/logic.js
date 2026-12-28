// A step is {v velocity, c chance, r ratchet, l length in quarter steps, p pitch, k pressure}. k is null or eight values from 0 to 127,
// spread evenly over the time the pad was down. Lanes 0 to 7 are the drums, lane 8 is the melody.
//
// No stuck notes: `voices` lists what sounds, every voice is ended by the same clock that started it, and a watchdog ends all when Live stops.
var RATE = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125], CLOCK = 1 / 16, FINE = 1 / 32, MELODY = 8, POINTS = 8;
var lanes, notes, touched = false, form = 0, stash = null, last = {};
var saver = new Task(save, this), knobber = new Task(knobs, this);

function ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }
function lane() { return P.kind ? MELODY : P.lane - 1; }
function fresh(v, p) { return { v: v, c: 100, r: 1, l: 4, p: p, k: null, skip: null, until: 0 }; }
function used(i) { for (var s = 0; s < 64; s++) if (lanes[i][s]) return true; return false; }

function blank() { lanes = []; notes = []; for (var i = 0; i < 9; i++) { lanes.push([]); if (i < 8) notes.push(36 + i); } }
function starter() {
  var i, hat = [84, 0, 58, 0, 92, 0, 62, 0, 84, 0, 58, 0, 92, 0, 70, 0], line = [[0, 48, 6], [3, 60, 4], [6, 67, 4], [8, 55, 8], [11, 70, 4], [14, 72, 6]];
  blank();
  lanes[0][0] = fresh(112, 36); lanes[0][6] = fresh(88, 36); lanes[0][10] = fresh(104, 36);
  lanes[2][4] = fresh(110, 38); lanes[2][12] = fresh(114, 38); lanes[2][15] = fresh(48, 38); lanes[2][15].c = 50;
  for (i = 0; i < 16; i++) if (hat[i]) lanes[6][i] = fresh(hat[i], 42);
  lanes[6][14].r = 3; lanes[6][14].c = 60;
  for (i = 0; i < line.length; i++) { lanes[8][line[i][0]] = fresh(96, line[i][1]); lanes[8][line[i][0]].l = line[i][2]; }
  lanes[8][8].k = [0, 16, 40, 64, 88, 110, 90, 30];
}

// ---- the Set. Live stores what getvalueof returns and gives it back through setvalueof. One text per lane, so that no text grows long.
var ABC = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
function two(v) { return ABC.charAt(v >> 6) + ABC.charAt(v & 63); }
function pack(list) {
  var s = "", i, j, x;
  for (i = 0; i < 64; i++) {
    x = list[i];
    if (!x) { s += "."; continue; }
    s += (x.k ? "+" : "=") + two(x.v) + two(x.c) + ABC.charAt(x.r - 1) + ABC.charAt(x.l - 1) + two(x.p);
    for (j = 0; x.k && j < POINTS; j++) s += two(x.k[j]);
  }
  return "L" + s.replace(/\.+$/, "");
}
function unpack(text) {                                                              // null if it is damaged
  var list = [], at = 1, slot = 0, m, j, bad = text.charAt(0) !== "L";
  function num(n, lo, hi) { for (var v = 0, d; n--;) { d = ABC.indexOf(text.charAt(at++) || "?"); if (d < 0) bad = true; v = v * 64 + d; } if (v < lo || v > hi) bad = true; return v; }
  while (at < text.length && !bad) {
    m = text.charAt(at++);
    if (slot > 63 || (m !== "." && m !== "=" && m !== "+")) return null;
    if (m !== ".") {
      var x = fresh(num(2, 1, 127), 0); x.c = num(2, 0, 100); x.r = num(1, 0, 7) + 1; x.l = num(1, 0, 63) + 1; x.p = num(2, 0, 127);
      if (m === "+") { x.k = []; for (j = 0; j < POINTS; j++) x.k.push(num(2, 0, 127)); }
      list[slot] = x;
    }
    slot++;
  }
  return bad ? null : list;
}
function getvalueof() {
  if (!touched) return ["gridwork1", "S"];
  var out = ["gridwork1", "N" + ABC.charAt(form)], i;
  for (i = 0; i < 8; i++) out[1] += two(notes[i]);
  for (i = 0; i < 9; i++) out.push(pack(lanes[i]));
  return out;
}
function setvalueof() {
  var a = arrayfromargs(arguments), i, list = [], tune = [];
  if (a.length === 1 && typeof a[0] === "object") a = a[0];
  if (a[0] !== "gridwork1" || typeof a[1] !== "string") return;
  if (a[1] === "S") { touched = false; starter(); return after(); }
  for (i = 0; i < 8; i++) tune.push(ABC.indexOf(a[1].charAt(2 + 2 * i)) * 64 + ABC.indexOf(a[1].charAt(3 + 2 * i)));
  for (i = 0; i < 9; i++) { list.push(typeof a[2 + i] === "string" ? unpack(a[2 + i]) : null); if (!list[i] || !(tune[i] >= 0 && tune[i] < 128 || i === 8)) { post("Gridwork: the stored pattern is damaged and was not used\n"); return; } }
  lanes = list; notes = tune; form = Math.max(0, ABC.indexOf(a[1].charAt(1))); touched = true; stash = null;
  after();
}
function after() { recs = []; pressing = []; picture(); knobber.schedule(200); }
function save() { notifyclients(); }
function dirty() { touched = true; saver.cancel(); saver.schedule(200); picture(); }

// ---- editing. The dials show the chosen step, so choosing one turns them, but only after Step has rested.
function targets() {
  var list = [], i;
  for (i = 0; i < pressing.length; i++) { pressing[i].edited = true; list.push([pressing[i].lane, pressing[i].slot]); }
  if (list.length) return list;
  if (P.step) return [[lane(), P.step - 1]];
  for (i = 0; i < 64; i++) if (lanes[lane()][i]) list.push([lane(), i]);
  return list;
}
function edit(id, value) {
  var list = targets(), all = !pressing.length && !P.step, i, at, x, hit = false;
  if (id === "note" && !P.kind) { if (notes[P.lane - 1] !== value) { notes[P.lane - 1] = value; dirty(); } return; }
  if (id === "note" && all) return;                                                  // one note for the whole melody helps nobody
  for (i = 0; i < list.length; i++) {
    at = lanes[list[i][0]]; x = at[list[i][1]];
    if (id === "vel") {
      if (!x && value) { x = at[list[i][1]] = fresh(0, P.note); x.c = P.chance; x.r = P.ratchet; x.l = limit(Math.round(P.length * 4), 1, 64); }
      if (x && !value && !all) { delete at[list[i][1]]; hit = true; continue; }
      if (x && x.v !== Math.max(1, value)) { x.v = Math.max(1, value); hit = true; }
    } else if (x) {
      var key = { chance: "c", ratchet: "r", length: "l", note: "p" }[id], v = id === "length" ? limit(Math.round(value * 4), 1, 64) : value;
      if (x[key] !== v) { x[key] = v; hit = true; }
    }
  }
  if (hit) dirty();
}
function knobs() {
  if (!ready) return;
  var x = P.step ? lanes[lane()][P.step - 1] : null;
  if (!P.kind) set("note", notes[P.lane - 1]); else if (x) set("note", x.p);
  if (!P.step) return picture();
  set("vel", x ? x.v : 0);
  if (x) { set("chance", x.c); set("ratchet", x.r); if (Math.round(P.length * 4) !== x.l) set("length", x.l / 4); }
  picture();
}
function set(id, value) { if (P[id] !== value) { last[id] = value; turn(id, value); } }
function choose(slot) { set("step", slot + 1); knobber.cancel(); knobber.schedule(200); }

function changed(id, value) {
  if (last[id] === value) return;
  last[id] = value;
  if (id === "grid") wanting.schedule(0);
  if (!ready) return picture();
  if (id === "vel" || id === "chance" || id === "ratchet" || id === "length" || id === "note") edit(id, value);
  if (id === "lane" || id === "step" || id === "kind") { knobber.cancel(); knobber.schedule(200); }
  if (id === "kind" || id === "rate") silence();
  if (id === "clear") {
    if (value) { stash = { lane: lane(), list: lanes[lane()] }; lanes[lane()] = []; dirty(); }
    else if (stash && !used(stash.lane)) { lanes[stash.lane] = stash.list; stash = null; dirty(); }
    knobber.schedule(200);
  }
  picture();
}

// ---- writing by playing
var recs = [], channelPress = [], down = {}, entered = 0;
function onMidi(status, a, b) {
  var kind = status & 240, c = status & 15, i;
  put(status, a, b);                                                                 // what you play is always heard as it is
  if (kind === 144 && b > 0) { down[c * 128 + a] = 1; if (P.write && ready) begin(c, a, b); }
  else if (kind === 144 || kind === 128) { delete down[c * 128 + a]; for (i = recs.length - 1; i >= 0; i--) if (recs[i].c === c && recs[i].pitch === a) finish(recs.splice(i, 1)[0]); }
  else if (kind === 160) { form = 1; for (i = 0; i < recs.length; i++) if (recs[i].c === c && recs[i].pitch === a) sample(recs[i], b); }
  else if (kind === 208) { form = c ? 3 : 2; channelPress[c] = a; for (i = 0; i < recs.length; i++) if (!c || recs[i].c === c) sample(recs[i], a); }
}
function sample(r, v) { r.list.push([now(), v]); }
function laneFor(pitch) {
  var i = notes.indexOf(pitch);
  if (P.kind) return MELODY;
  if (i < 0) for (i = 7; i >= 0 && used(i); i--) {}
  if (i >= 0) notes[i] = pitch;
  return i;
}
function begin(c, pitch, velocity) {
  if (!touched) { blank(); touched = true; }
  var i = laneFor(pitch), x = fresh(velocity, pitch), size = RATE[P.rate], beat = beatNow(), n, best, slot, m;
  if (i < 0) return show("full", [pitch]);                                           // eight other notes have the lanes
  if (running) {
    m = Math.floor(beat / size); best = Math.max(0, m - 1);
    for (n = best + 1; n <= m + 2; n++) if (Math.abs(place(n) - beat) < Math.abs(place(best) - beat)) best = n;
    slot = mod(best, P.steps); x.skip = best; x.until = now() + 2 * ms(size);         // you have just played it yourself
  } else slot = mod(Math.max(1, P.step) - 1, P.steps);
  lanes[i][slot] = x;
  if (!running) entered++;
  recs.push({ c: c, pitch: pitch, x: x, at: now(), beat: beat, live: running, list: [[now(), channelPress[c] || 0]] });
  dirty();
}
function finish(r) {
  var span = Math.max(1, now() - r.at), top = 0, i, j, t;
  if (r.live) r.x.l = limit(Math.round(4 * span / ms(RATE[P.rate])), 1, Math.min(64, 4 * P.steps));
  for (i = 0; i < r.list.length; i++) top = Math.max(top, r.list[i][1]);
  if (top > 3) {                                                                     // less is a finger that only touched the pad
    r.x.k = [];
    for (i = 0; i < POINTS; i++) {
      t = r.at + span * (i + 0.5) / POINTS;
      for (j = 0; j + 1 < r.list.length && r.list[j + 1][0] <= t; j++) {}
      r.x.k.push(r.list[j][1]);
    }
  }
  if (!r.live && --entered <= 0) { entered = 0; if (!recs.length) choose(mod(Math.max(1, P.step), P.steps)); }
  dirty();
}
function curve(k, t) { t = limit(t * POINTS - 0.5, 0, POINTS - 1); var i = Math.min(POINTS - 2, Math.floor(t)); return k[i] + (k[i + 1] - k[i]) * (t - i); }

// ---- playing. Each tick hands the next 1/16 beat to Max's scheduler with exact delays.
var voices = [], sent = {}, sentAt = {}, ends = {}, channelTurn = 0, shown = -1;
var bpm = 120, songRoot = 0, songScale = [0, 2, 4, 5, 7, 9, 11], running = false, until = null, here = 0, hereAt = 0, slotNow = -1;
var dog = new Task(stopped, this);
function beatNow() { return here + limit((now() - hereAt) / ms(1), 0, 0.25); }
function place(n) { return (n + (mod(n, 2) ? (P.swing - 50) / 50 : 0)) * RATE[P.rate]; }
// 0 to 1, the same every time for the same seed, lane, step and round (Park and Miller 1988; Marsaglia 2003).
function dice(i, slot, round) {
  var x = 1 + P.seed, more = [i, slot, round & 0xffffff, 0], j;
  for (j = 0; j < 4; j++) { x = (x * 48271 + more[j] * 16807 + 11) % 2147483647; x = (x ^ (x << 13)) >>> 0; x = (x ^ (x >>> 17)) >>> 0; x = (x ^ (x << 5)) >>> 0; }
  return x / 4294967296;
}
function snap(p) { for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (songScale.indexOf(mod(p + s * d - songRoot, 12)) >= 0 && p + s * d >= 0 && p + s * d < 128) return p + s * d; return p; }
function pitchOf(i, x) { return i < MELODY ? notes[i] : P.inkey ? snap(x.p) : x.p; }

function tick(beats) { running = true; dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK))); here = beats; hereAt = now(); advance(beats); }
function advance(beat) {
  var from = until === null || beat < until - CLOCK / 2 || beat > until + 0.5 ? beat - 0.001 : until, size = RATE[P.rate], n, i, j, a, span, slot, x, at, first = P.kind ? MELODY : 0, end = P.kind ? 9 : 8;
  if (until !== null && from !== until) for (i = 0; i < voices.length; i++) { voices[i].at += beat - until; voices[i].stop += beat - until; }          // the song jumped
  until = beat + CLOCK;
  for (n = Math.max(0, Math.floor(from / size) - 2); (a = place(n)) < until - 1e-6; n++) {
    span = place(n + 1) - a; slot = mod(n, P.steps);
    if (a + span < from) continue;
    if (a >= from - 1e-6 && slot !== slotNow) { slotNow = slot; show("at", [slot]); }
    for (i = first; i < end; i++) {
      x = lanes[i][slot];
      if (!x || (x.skip === n && now() < x.until) || (x.c < 100 && dice(i, slot, Math.floor(n / P.steps)) * 100 >= x.c)) continue;
      for (j = 0; j < x.r; j++) {
        at = a + span * j / x.r;
        if (at >= from - 1e-6 && at < until - 1e-6) strike(x, pitchOf(i, x), at, x.r > 1 ? span / x.r * Math.min(1, x.l / 4) : size * x.l / 4, j / x.r, (j + 1) / x.r);
      }
    }
  }
  flow(from, until);
  for (i = voices.length - 1; i >= 0; i--) if (voices[i].stop < until - 1e-6) quiet(voices[i], delayOf(voices[i].stop));
  settle();
}
function delayOf(beat) { return ms(Math.max(0, beat - here)); }
function strike(x, pitch, beat, length, c0, c1) {
  var delay = delayOf(beat), as = P.send || form || 1, i, v;
  for (i = voices.length - 1; i >= 0; i--) if (voices[i].pitch === pitch) quiet(voices[i], Math.min(delay - 1, delayOf(voices[i].stop)));
  v = { pitch: pitch, c: as === 3 ? freeChannel() : 0, at: beat, stop: beat + length, len: length, k: P.press > 0 ? x.k : null, c0: c0, c1: c1, as: as, on: 0 };
  delay = Math.max(delay, (ends[v.c * 128 + pitch] || 0) - now()); v.on = now() + delay;
  if (v.k && as === 3) say(208 | v.c, 0, worth(v, beat), delay);                     // MPE wants the pressure before the note
  put(144 | v.c, pitch, x.v, delay); voices.push(v);
}
function quiet(v, delay) {
  delay = Math.max(0, delay, v.on - now() + 1); ends[v.c * 128 + v.pitch] = now() + delay;
  put(128 | v.c, v.pitch, 64, delay); voices.splice(voices.indexOf(v), 1);
  if (v.as === 1) say(160, v.pitch, 0, delay); if (v.as === 3) say(208 | v.c, 0, 0, delay);
}
function silence() { while (voices.length) quiet(voices[0], 0); settle(); }
function worth(v, beat) { return limit(Math.round(curve(v.k, v.c0 + (v.c1 - v.c0) * (beat - v.at) / v.len) * P.press / 100), 0, 127); }
// The pressure of everything that sounds, 32 values to the beat. Forms that belong to the whole track carry the strongest voice.
function flow(from, to) {
  var t, i, v, x, most;
  for (t = Math.ceil(from / FINE - 1e-6) * FINE; t < to - 1e-6; t += FINE) {
    most = [0, 0, 0, 0, 0];
    for (i = 0; i < voices.length; i++) {
      v = voices[i];
      if (!v.k || t < v.at - 1e-6 || t >= v.stop) continue;
      x = worth(v, t); most[v.as] = Math.max(most[v.as], x);
      if (v.as === 1) say(160, v.pitch, x, Math.max(delayOf(t), v.on - now())); if (v.as === 3) say(208 | v.c, 0, x, delayOf(t));
    }
    common(most, delayOf(t));
  }
}
function common(most, delay) { say(208, 0, most[2], delay); say(176, 1, most[4], delay); }
function settle() { for (var i = 0; i < voices.length; i++) if (voices[i].k && (voices[i].as === 2 || voices[i].as === 4)) return; common([0, 0, 0, 0, 0], running ? ms(CLOCK) - 0.5 : 0); }
function say(status, number, value, delay) {
  var key = status * 128 + number, old = sent[key] || 0;
  if (old === value) return;
  sent[key] = value; delay = Math.max(delay, (sentAt[key] || 0) - now()); sentAt[key] = now() + delay;       // never overtake a value that still waits in the pipe
  if ((status & 240) === 208) put(status, value, 0, delay); else put(status, number, value, delay);
}
function freeChannel() {                                                             // an MPE channel that neither you nor a voice is using
  var busy = {}, i, k;
  for (i = 0; i < voices.length; i++) busy[voices[i].c] = 1;
  for (k in down) busy[Math.floor(k / 128)] = 1;
  for (i = 0; i < 15; i++) { channelTurn = channelTurn % 15 + 1; if (!busy[channelTurn]) break; }
  return channelTurn;
}
function stopped() { running = false; until = null; slotNow = -1; silence(); show("at", [-1]); }

// ---- the Live API answers only once the device has loaded, and only outside the MIDI thread, so everything here runs from Tasks
var watching = [], tries = 0, asker = new Task(ask, this), wanting = new Task(want, this), grabber = new Task(grab, this), brush = new Task(paint, this);
var surface = null, matrix = null, observer = null, mine = 0, selected = -1, active = true, lit = [], pressing = [];
function start() { tries = 0; asker.schedule(200); knobber.schedule(400); picture(); }
function ask() {
  if (!Number(new LiveAPI(null, "live_set").id)) { if (++tries < 60) asker.schedule(1000); return; }
  if (watching.length) return;
  watch("live_set", "tempo", function (v) { if (v[0] > 0) bpm = v[0]; });
  watch("live_set", "root_note", function (v) { if (v[0] >= 0) { songRoot = v[0]; picture(); } });
  watch("live_set", "scale_intervals", function (v) { if (v.length) { songScale = v; picture(); } });
  watch("live_set view", "selected_track", function (v) { selected = Number(v[v.length - 1]); wanting.schedule(0); });
  watch("this_device", "is_active", function (v) { active = Number(v[0]) !== 0; wanting.schedule(0); });
}
function watch(where, name, got) { var api = new LiveAPI(function (a) { if (a[0] === name) got([].slice.call(a, 1)); }, where); watching.push(api); api.property = name; }

// ---- Push's pads. They are ours only while Grid Pads is on, the device is on and its track is selected. Observed by others on a Push 3:
// grabbing by name works, y counts from the top, presses carry a velocity and nothing else, and what is painted at once is lost.
function want() {
  var path = /^live_set (tracks \d+|return_tracks \d+|master_track)/.exec(String(new LiveAPI(null, "this_device").unquotedpath));        // inside a Rack too
  mine = path ? Number(new LiveAPI(null, path[0]).id) : 0;                           // tracks move, so ask each time
  if (P.grid && ready && active && mine && mine === selected) { if (!surface) grabber.schedule(60); }       // another Gridwork may have to let go first
  else { grabber.cancel(); letGo(); }
}
function idIn(a) { var i = a ? [].indexOf.call(a, "id") : -1; return i < 0 ? 0 : Number(a[i + 1]) || 0; }
function grab() {
  var list = [].slice.call(new LiveAPI(null, "live_app").get("control_surfaces")), i, api, id;
  if (surface) return;
  for (i = 0; i < list.length; i++) {
    if (list[i] === "id" || !Number(list[i])) continue;
    api = new LiveAPI(null, "id " + list[i]);
    if (/^Push/.test(String(api.type)) && (id = idIn(api.call("get_control", "Button_Matrix")))) { surface = api; break; }
  }
  if (!surface) return show("pads", ["none"]);
  surface.call("grab_control", "Button_Matrix");
  matrix = new LiveAPI(null, "id " + id); observer = new LiveAPI(pad, "id " + id); observer.property = "value";
  lit = []; show("pads", ["ours"]); brush.schedule(400);
}
function letGo() {
  brush.cancel(); if (!surface) return;
  if (observer) observer.property = "";
  surface.call("release_control", "Button_Matrix");
  surface = matrix = observer = null; pressing = []; lit = []; show("pads", ["off"]);
}
function cell(x, y) {                                                                // what a pad stands for
  var row = 7 - y;
  if (!P.view) return { lane: lane(), slot: 8 * y + x, p: null };
  return { lane: P.kind ? MELODY : row, slot: 8 * (P.page - 1) + x, p: P.kind ? rowPitch(row) : null };
}
function rowPitch(row) { var n = songScale.length; return 48 + songRoot + songScale[row % n] + 12 * Math.floor(row / n); }
function pad(a) {
  if (!surface || a[0] !== "value" || a.length < 4) return;                          // the first call only says that we are listening
  var velocity = Number(a[1]), x = Number(a[2]), y = Number(a[3]), at, q, i, t;
  if (velocity > 0) {
    q = cell(x, y); at = lanes[q.lane]; t = at[q.slot];
    q.x = x; q.y = y; q.t = now(); q.edited = false; q.made = !t || (q.p !== null && pitchOf(MELODY, t) !== q.p);
    if (q.made) { at[q.slot] = fresh(limit(velocity, 1, 127), q.p === null ? P.note : q.p); dirty(); }
    pressing.push(q);
    if (P.view && !P.kind) set("lane", q.lane + 1);
    choose(q.slot);
  } else for (i = pressing.length - 1; i >= 0; i--) if (pressing[i].x === x && pressing[i].y === y) {
    q = pressing.splice(i, 1)[0];
    if (!q.made && !q.edited && now() - q.t < 500) { delete lanes[q.lane][q.slot]; dirty(); choose(q.slot); }
  }
}
// Colours that Push 2 and Push 3 share: 0 off, 122 white, 123 dim, 125 blue, 126 green, 127 red.
function colourOf(x, y) {
  var q = cell(x, y), s = lanes[q.lane][q.slot], here_ = s && (q.p === null || pitchOf(MELODY, s) === q.p), i;
  for (i = 0; i < pressing.length; i++) if (pressing[i].x === x && pressing[i].y === y) return 127;
  if (running && q.slot === slotNow && (here_ || !P.view)) return 122;
  if (here_) return s.c < 100 || s.r > 1 ? 125 : 126;
  return q.slot < P.steps && q.slot % 4 === 0 ? 123 : 0;
}
function paint() {
  var x, y, c;
  if (!matrix) return;
  for (y = 0; y < 8; y++) for (x = 0; x < 8; x++) { c = colourOf(x, y); if (lit[8 * y + x] !== c) { lit[8 * y + x] = c; matrix.call("send_value", x, y, c); } }
  brush.schedule(30);
}
// Max calls this when the device is deleted. Live also frees the pads of a deleted device by itself.
function notifydeleted() { letGo(); }
function forget() {                                                                  // the prelude ends the notes
  for (var k in sent) if (sent[k]) { if ((k >> 7 & 240) === 208) put(k >> 7, 0, 0); else put(k >> 7, k & 127, 0); }
  voices = []; sent = {}; sentAt = {}; ends = {}; recs = []; down = {}; entered = 0; running = false; until = null; slotNow = -1; dog.cancel(); show("at", [-1]);
}

// ---- the display: one text per lane, five letters per step: velocity, pressure, ratchet, chance, length. "." is empty.
function picture() {
  var rows = [], i, j, s, x, k = [];
  for (i = P.kind ? 8 : 0; i < (P.kind ? 9 : 8); i++) {
    for (s = "L", j = 0; j < P.steps; j++) { x = lanes[i][j]; s += x ? String.fromCharCode(65 + Math.floor(x.v / 5)) + (x.k ? "k" : "-") + x.r + (x.c < 100 ? "?" : "-") + String.fromCharCode(65 + Math.ceil(x.l / 4)) : "....."; }
    rows.push(s);
  }
  show("rows", rows);
  if (P.kind) { for (j = 0; j < P.steps; j++) k.push(lanes[8][j] ? pitchOf(8, lanes[8][j]) : -1); show("tune", k); }
  x = P.step ? lanes[lane()][P.step - 1] : null;
  show("press", x && x.k ? x.k : [-1]); show("chosen", [P.lane, P.step]);              // the display does not hear dials that turn() moves
}
starter();
