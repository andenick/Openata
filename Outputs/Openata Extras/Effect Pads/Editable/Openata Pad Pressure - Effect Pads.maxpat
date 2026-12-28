{
  "patcher": {
    "fileversion": 1,
    "appversion": {
      "major": 9,
      "minor": 1,
      "revision": 5,
      "architecture": "x64",
      "modernui": 1
    },
    "classnamespace": "box",
    "rect": [
      100,
      100,
      1500,
      800
    ],
    "openrect": [
      0,
      0,
      946,
      169
    ],
    "openrectmode": 0,
    "bglocked": 0,
    "openinpresentation": 1,
    "default_fontsize": 10,
    "default_fontface": 0,
    "default_fontname": "Ableton Sans Medium",
    "gridonopen": 1,
    "gridsize": [
      8,
      8
    ],
    "gridsnaponopen": 1,
    "boxanimatetime": 500,
    "devicewidth": 946,
    "integercoordinates": 1,
    "description": "Press and slide on sixteen pads to move effect controls. Double tap to hold. Includes all five Pad Pressure modes.",
    "digest": "Press and slide on sixteen pads to move effect controls. Double tap to hold. Includes all five Pad Pressure modes.",
    "tags": "Common Tone Midi",
    "boxes": [
      {
        "box": {
          "id": "obj-1",
          "maxclass": "comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            20,
            10,
            700,
            20
          ],
          "text": "Openata Pad Pressure - Effect Pads, Common Tone. Press and slide on sixteen pads to move effect controls. Double tap to hold. Includes all five Pad Pressure modes. MIT OR Apache-2.0."
        }
      },
      {
        "box": {
          "id": "obj-2",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "bang",
            "int",
            "int"
          ],
          "patching_rect": [
            20,
            40,
            117,
            22
          ],
          "text": "live.thisdevice"
        }
      },
      {
        "box": {
          "id": "obj-3",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            160,
            40,
            82,
            22
          ],
          "text": "live.banks"
        }
      },
      {
        "box": {
          "id": "obj-4",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1000,
            700,
            200,
            100
          ],
          "border": 0,
          "filename": "ct-effect_pads-display-dc59db88.js",
          "ignoreclick": 1,
          "parameter_enable": 0,
          "varname": "display",
          "embed": 0,
          "textfile": {
            "filename": "ct-effect_pads-display-dc59db88.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          },
          "presentation": 1,
          "presentation_rect": [
            6,
            6,
            214,
            157
          ]
        }
      },
      {
        "box": {
          "id": "obj-5",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            20,
            720,
            61,
            22
          ],
          "text": "midiout"
        }
      },
      {
        "box": {
          "id": "obj-6",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            20,
            475,
            96,
            22
          ],
          "text": "prepend midi"
        }
      },
      {
        "box": {
          "id": "obj-7",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            "int"
          ],
          "patching_rect": [
            20,
            400,
            54,
            22
          ],
          "text": "midiin"
        }
      },
      {
        "box": {
          "id": "obj-8",
          "maxclass": "v8.codebox",
          "numinlets": 1,
          "numoutlets": 5,
          "outlettype": [
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            20,
            510,
            420,
            120
          ],
          "code": "// Openata Pad Pressure - Effect Pads, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"mode\": 5, \"rate\": 3, \"hard\": 80, \"floor\": 25, \"gate\": 55, \"soft\": 16, \"firm\": 110, \"send\": 3, \"curve\": 0, \"smooth\": 15, \"swing\": 50, \"cc\": 11, \"follow\": 1, \"learn\": 0, \"double\": 1, \"let_go\": 0, \"keep\": 0, \"follow_live\": 1, \"manual_bpm\": 120, \"pad\": 1, \"axis\": 0, \"assign\": 0, \"unlink\": 0, \"first\": 36, \"depth\": 25, \"back\": 300, \"twice\": 270};\nfunction param(id, value) { P[id] = value; if (typeof changed === \"function\") changed(id, value); }\n// Prelude of a MIDI effect that needs every message, not only notes (raw=True in device.py).\n// The device defines onMidi(status, a, b); status includes the channel, and b is 0 for messages of two bytes. As in\n// midi_prelude.js it may define tick(beats) and stopped(). It must define forget(): put pressure and controllers back to rest\n// with put(), then clear every memory of keys and notes. put() then sends at once, and all notes are ended after it.\ninlets = 1; outlets = 5;\nvar ready = false, running_ = 0, first_ = -1, awake = true, direct = false, since = null, rolling = false, notes_ = {};\nmidi.immediate = 1;               // as in midi_prelude.js\nif (typeof tick === \"function\") tick.immediate = 1;\nfunction midi(byte_) {\n  var status, a;\n  if (byte_ >= 248) return;                                                         // clock and the like do not belong to a track\n  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }     // system messages are skipped up to the next status\n  if (!running_) return;\n  status = running_ & 240;\n  if (status === 192 || status === 208) heard_(running_, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard_(running_, a, byte_); }\n}\nfunction heard_(status, a, b) {\n  var kind = status & 240, key = (status & 15) * 128 + a;\n  if (!awake) return;\n  // A key that went down while the device was off reached the instrument without us, so its release must get there too.\n  if (since && kind === 144 && b > 0) since[key] = 1;\n  else if (since && (kind === 128 || kind === 144) && !since[key]) { put(status, a, b); return; }\n  onMidi(status, a, b);\n}\n// Sends one message, now or after delayMs. A pipe holds it, and pipes send their right outlet first, so the status goes last here.\nfunction put(status, a, b, delayMs) {\n  var kind = status & 240, two = kind === 192 || kind === 208, key = (status & 15) * 128 + a, on = kind === 144 && b > 0, n, t;\n  if (direct) { outlet(4, status); outlet(4, a); if (!two) outlet(4, b); return; }\n  if (!awake) return;\n  if (on || kind === 128 || kind === 144) {                                          // when the last start and the last end of each note leave the pipe\n    t = now() + (delayMs || 0); n = notes_[key] || (notes_[key] = { on: -1e12, off: -1e12 });\n    if (on) n.on = Math.max(n.on, t); else n.off = Math.max(n.off, t);\n  }\n  if (two) outlet(1, [a, status, delayMs || 0]); else outlet(0, [b, a, status, delayMs || 0]);\n}\nfunction now() { var t = max.time; return typeof t === \"number\" && t === t ? t : new Date().getTime(); }     // ms, on the clock that [pipe] and Task use\nfunction limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }\nfunction mod(a, b) { return ((a % b) + b) % b; }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. What waits in the pipes is thrown away, so an end\n// that has not certainly left by now is sent again: one end too many is harmless.\nfunction power(on) {\n  if (!on) cancelLocal();\n  var k, n, t = now() - 50;\n  on = !!on;\n  if (on === awake) return;\n  if (!on) {\n    outlet(0, \"clear\"); outlet(1, \"clear\"); direct = true; forget();\n    for (k in notes_) { n = notes_[k]; if (n.on >= n.off || n.off > t) put(128 | Math.floor(k / 128), k % 128, 64); }\n    direct = false; notes_ = {}; awake = false;\n  } else { forget(); awake = true; since = {}; }\n}\n// Live's transport. The clock's own watchdog would notice too, but later.\nfunction playing(on) { var was = rolling; rolling = !!on; if (was && !rolling && typeof stopped === \"function\") stopped(); }\nfunction show(name, list) { outlet(2, [\"show\", name].concat(list)); }\n// Turns a control listed in writes=[...]. \"set\" keeps the control from answering, so P is changed here.\nfunction turn(id, value) { P[id] = value; outlet(3, [id, value]); }\n// live.thisdevice: the controls have sent their stored values, and the Live API may be used from now on.\nfunction bang() { ready = true; if (typeof start === \"function\") start(); }\nvar original = (function () {\n  // Pressure arrives in three forms: for one key (0xA0), for a channel (0xD0), and for a channel that belongs to one note (0xD0 with\n  // MPE, where channel 1 speaks for all notes). MIDI 1.0 Detailed Specification, 1996; MPE specification RP-053, 2018.\n  // Each such stream is one `source`. A pad's pressure is the strongest source that reaches it.\n  //\n  // No stuck notes: a pad owns exactly the note it started, its end is sent on the same channel and pitch, and never before its start.\n  var RATE = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125, 1 / 12], CLOCK = 1 / 32;\n  var pads = [], held = [], byKey = {}, byChannel = [], sent = {}, turnOf = 0, presses = [], learning = false, shownAt = -1e9;\n  var glider = new Task(glide, this), painter = new Task(picture, this);\n\n  function ms(beats) { return beats * 60000 / (P.follow_live === 0 ? P.manual_bpm : bpm); }\n\n  // ---- the hand: from raw pressure to 0..1, then smoothed towards that\n  function shape(raw) { return raw <= P.soft ? 0 : Math.pow(Math.min(1, (raw - P.soft) / Math.max(1, P.firm - P.soft)), Math.pow(2, -P.curve / 50)); }\n  function source(status, key) { return { status: status, key: key, raw: 0, from: 0, to: 0, at: 0 }; }\n  function level(s) {                                                                 // 95 % of the way after Smooth\n    if (!s) return 0;\n    var x = P.smooth > 0 ? Math.exp(-3 * (now() - s.at) / P.smooth) : 0;\n    return x < 0.01 ? s.to : s.to + (s.from - s.to) * x;\n  }\n  function aim(s, raw) { s.from = level(s); s.at = now(); s.raw = raw; s.to = shape(raw); }\n  function moving(s) { return s && s.from !== s.to && now() - s.at < 1.6 * P.smooth; }\n  function rawOf(p) { return Math.max(p.source ? p.source.raw : 0, byChannel[p.channel] ? byChannel[p.channel].raw : 0, byChannel[0] ? byChannel[0].raw : 0); }\n  function press(p) { return Math.max(level(p.source), level(byChannel[p.channel]), level(byChannel[0])); }\n\n  // ---- MIDI in\n  function onMidi(status, a, b) {\n    var kind = status & 240, channel = status & 15;\n    if (kind === 144 && b > 0) strike(channel, a, b);\n    else if (kind === 144 || kind === 128) lift(channel, a, kind === 128 ? b : 64);\n    else if (kind === 160) { if (find(pads, channel, a)) pressed(byKey[channel * 128 + a], b); }                 // pressure without a pad would never end\n    else if (kind === 208) pressed(byChannel[channel] || (byChannel[channel] = source(status, -1)), a);\n    else {\n      if (kind === 176 && (a === 120 || a === 123)) release(true);\n      put(status, a, b);\n    }\n  }\n  function find(list, channel, pitch) { for (var i = 0; i < list.length; i++) if (list[i].channel === channel && list[i].pitch === pitch) return list[i]; return null; }\n  function drop(list, p) { var i = list.indexOf(p); if (i >= 0) list.splice(i, 1); }\n\n  function strike(channel, pitch, velocity) {\n    var old = find(pads, channel, pitch), p, i;\n    if (old) { drop(pads, old); end(old, 0); }\n    for (i = held.length - 1; i >= 0; i--) if (held[i].pitch === pitch) end(held.splice(i, 1)[0], 0);        // striking a held note frees it\n    p = { channel: channel, out: channel, pitch: pitch, velocity: velocity, at: now(), on: null, stop: null, source: byKey[channel * 128 + pitch] || (byKey[channel * 128 + pitch] = source(160 | channel, pitch)), peak: rawOf({ channel: channel }), hard: false };\n    if (perNote() && P.send && !channel) p.out = freeChannel();\n    pads.push(p);\n    if (perNote() && P.send) controller(p, 0);                                         // MPE wants the pressure before the note\n    sound(p, P.mode === 1 ? Math.min(velocity, P.floor) : velocity, 0);\n    moved(); startFree();\n  }\n  function lift(channel, pitch, velocity) {\n    var p = find(pads, channel, pitch), i, last = true;\n    if (!p) return;                                                                    // its note has ended already\n    drop(pads, p);\n    if (learning && p.peak > 0) learnt(p.peak);\n    if (P.mode === 4 && p.hard) { p.stop = null; held.push(p); } else end(p, velocity);\n    p.source.raw = p.source.from = p.source.to = 0; pass(p.source, 0);\n    for (i = 0; i < pads.length; i++) if (pads[i].channel === channel) last = false;\n    if (last && byChannel[channel] && byChannel[channel].raw) { var s = byChannel[channel]; s.raw = s.from = s.to = 0; pass(s, 0); }     // the next note starts from rest\n    if (perNote()) controller(p, 0);\n    moved();\n  }\n  function pressed(s, raw) {\n    var i, r;\n    aim(s, raw);\n    for (i = 0; i < pads.length; i++) if ((r = rawOf(pads[i])) > pads[i].peak) pads[i].peak = r;\n    moved();\n  }\n  function moved() {\n    var i, more = false, k;\n    for (i = 0; i < pads.length; i++) if (P.mode === 4 && shape(pads[i].peak) >= P.hard / 100) pads[i].hard = true;      // the peak, so that Smooth cannot hide a quick press\n    for (k in byKey) { pass(byKey[k], level(byKey[k])); more = more || moving(byKey[k]); }\n    for (i = 0; i < 16; i++) if (byChannel[i]) { pass(byChannel[i], level(byChannel[i])); more = more || moving(byChannel[i]); }\n    stream();\n    if (more) { glider.cancel(); glider.schedule(8); }\n    if (now() - shownAt > 33) picture(); else { painter.cancel(); painter.schedule(34); }\n  }\n  function glide() { moved(); }\n\n  // ---- pressure out. `sent` knows the last value of every controller, so nothing is sent twice and everything can be put back.\n  function say(status, number, value) {\n    var key = status * 128 + Math.max(0, number), old = sent[key];\n    if (old === value || (old === undefined && !value)) return;\n    sent[key] = value;\n    if ((status & 240) === 208) put(status, value, 0); else put(status, number, value);\n  }\n  function pass(s, value) { if (P.mode === 2 || P.mode === 4 || P.keep) say(s.status, s.key, Math.round(127 * value)); }\n  function streaming() { return P.mode === 1 || P.mode === 3; }\n  function perNote() { return streaming() && (P.send === 0 || P.send === 2 || P.follow === 0); }\n  function loudness() { return P.send === 4 && (P.cc === 7 || P.cc === 11); }\n  function controller(p, value) {\n    var c = p ? p.out : 0, v = Math.round(loudness() ? P.floor + (127 - P.floor) * value : 127 * value);\n    if (P.send === 0) say(160 | c, p.pitch, v);\n    else if (P.send < 3) say(208 | c, -1, v);\n    else say(176 | c, P.send === 3 ? 1 : P.cc, v);\n  }\n  function stream() {\n    var i, best = null, x, top = -1;\n    if (!streaming()) return;\n    for (i = 0; i < pads.length; i++) { x = P.follow === 2 ? pads[i].pitch : press(pads[i]); if (x > top) { top = x; best = pads[i]; } }\n    if (perNote()) for (i = 0; i < pads.length; i++) controller(pads[i], P.follow === 0 || pads[i] === best ? press(pads[i]) : 0);\n    else if (best || touched()) controller(null, best ? press(best) : 0);\n  }\n  function touched() { for (var k in sent) return true; return false; }\n  function freeChannel() {                                                             // the MPE channel that has been quiet the longest\n    var used = {}, i;\n    for (i = 0; i < pads.length; i++) used[pads[i].out] = 1;\n    for (i = 0; i < held.length; i++) used[held[i].out] = 1;\n    for (i = 0; i < 15; i++) { turnOf = turnOf % 15 + 1; if (!used[turnOf]) return turnOf; }\n    return turnOf;\n  }\n  // Loudness rests at full and pan in the middle, everything else at 0, so that no controller is left behind in a bad place.\n  function rest() {\n    var k, status, number, v;\n    for (k in sent) {\n      status = Math.floor(k / 128); number = k % 128;\n      v = (status & 240) !== 176 ? 0 : number === 7 || number === 11 ? 127 : number === 8 || number === 10 ? 64 : 0;\n      if (sent[k] !== v) { if ((status & 240) === 208) put(status, v, 0); else put(status, number, v); }\n    }\n    sent = {};\n  }\n\n  // ---- notes out. `on` is when the note starts (it may still wait in the pipe), `stop` the beat where Roll ends it, or null.\n  // `ends` knows when a pitch falls silent, because its end may still be in the pipe when it is struck again.\n  var ends = {};\n  function sound(p, velocity, delay) {\n    // An incoming MPE channel can also have been assigned to a plain pad.\n    // End an earlier copy before a repeat or strike reuses that output.\n    for (var i = 0; i < pads.length; i++) {\n      var other = pads[i];\n      if (other.out === p.out && other.pitch === p.pitch && other.on !== null) silence(other, delay - 1);\n    }\n    delay = Math.max(delay, (ends[p.out * 128 + p.pitch] || 0) - now());\n    put(144 | p.out, p.pitch, velocity, delay); p.on = now() + delay; p.stop = null;\n  }\n  function silence(p, delay, velocity) {\n    if (p.on === null) return;\n    delay = Math.max(0, delay, p.on - now() + 1); ends[p.out * 128 + p.pitch] = now() + delay;\n    put(128 | p.out, p.pitch, velocity === undefined ? 64 : velocity, delay); p.on = null;\n  }\n  function end(p, velocity) { silence(p, 0, velocity); }\n  function release(all) {\n    while (held.length) end(held.pop(), 0);\n    if (all) { while (pads.length) end(pads.pop(), 0); byKey = {}; byChannel = []; rest(); }\n  }\n\n  function forget() {                                                                  // the prelude ends the notes\n    rest(); pads = []; held = []; byKey = {}; byChannel = []; ends = {}; running = freeing = false; until = null;\n    dog.cancel(); freer.cancel(); glider.cancel(); moved();\n  }\n\n  // ---- Roll: the next stretch of repeats, exact to the beat although the ticks are not\n  function advance(beat, lag) {\n    var from = until === null || beat < until - CLOCK / 2 || beat > until + 0.5 ? beat - 0.001 : until, i, j, p, size, x, n, at, delay, list;\n    if (until !== null && from !== until) for (i = 0; i < pads.length; i++) if (pads[i].stop !== null) pads[i].stop += beat - until;       // the song jumped\n    until = beat + CLOCK;\n    for (i = 0; i < pads.length; i++) {\n      p = pads[i]; list = [];\n      if (P.mode === 0 && (x = press(p)) > 0) {\n        size = RATE[P.rate] * (P.double && x >= P.hard / 100 ? 0.5 : 1);\n        for (n = Math.floor(from / size) - 1; n * size < until; n++) {\n          at = (n + (mod(n, 2) ? (P.swing - 50) / 50 : 0)) * size;\n          if (at >= from - 1e-6 && at < until - 1e-6) list.push(at);\n        }\n      }\n      for (j = 0; j < list.length; j++) {\n        at = list[j]; delay = lag + ms(Math.max(0, at - beat));\n        if (now() + delay - p.at < ms(size) / 2) continue;                            // the strike itself was this repeat\n        if (p.stop !== null && p.stop <= at) silence(p, lag + ms(p.stop - beat));\n        sound(p, limit(Math.round(P.floor + (127 - P.floor) * x), 1, 127), delay); p.stop = at + size * P.gate / 100;\n      }\n      if (p.stop !== null && p.stop < until - 1e-6) { silence(p, lag + ms(Math.max(0, p.stop - beat))); p.stop = null; }\n    }\n  }\n\n  // ---- time: Live's beat, or our own while Live stands still and a pad is held\n  var bpm = 120, watching = null, running = false, freeing = false, freeBeat = 0, freeDue = 0, until = null, tries = 0;\n  var dog = new Task(stopped, this), freer = new Task(freeStep, this), asker = new Task(ask, this);\n  function tick(beats) {\n    if (freeing) { freer.cancel(); freeing = false; until = null; }\n    running = true; dog.cancel(); dog.schedule(Math.max(250, 3 * ms(CLOCK)));\n    advance(beats, 0);\n  }\n  function stopped() { running = false; quiet(); startFree(); }\n  function quiet() { until = null; for (var i = 0; i < pads.length; i++) if (pads[i].stop !== null) silence(pads[i], 0); }\n  function startFree() {\n    if (running || freeing || !pads.length || P.mode) return;\n    freeing = true; until = null; freeBeat = 0; freeDue = now(); freer.schedule(1);\n  }\n  function freeStep() {                                                                // Tasks come late, so each step carries 12 ms in hand\n    if (running || !pads.length || P.mode) { freeing = false; quiet(); return; }\n    if (now() - freeDue > 100) freeDue = now();\n    advance(freeBeat, Math.max(0, freeDue + 12 - now()));\n    freeBeat += CLOCK; freeDue += ms(CLOCK); freer.schedule(Math.max(1, freeDue - now()));\n  }\n  function start() { tries = 0; asker.schedule(200); picture(); }\n  function ask() {\n    if (!Number(new LiveAPI(null, \"live_set\").id)) { if (++tries < 60) asker.schedule(1000); return; }\n    watching = new LiveAPI(function (a) { if (a[0] === \"tempo\" && a[1] > 0) bpm = a[1]; }, \"live_set\");\n    watching.property = \"tempo\";\n  }\n\n  // ---- controls\n  var last = {};\n  function changed(id, value) {\n    if (last[id] === value) return;\n    last[id] = value;\n    if (id === \"mode\" || id === \"send\" || id === \"cc\" || id === \"follow\" || id === \"keep\") { rest(); quiet(); }\n    if (id === \"mode\" || (id === \"let_go\" && ready)) release(false);\n    if (id === \"mode\") for (var i = 0; i < pads.length; i++) pads[i].hard = false;\n    if (id === \"learn\") { learning = ready && value > 0; presses = []; }\n    if (id === \"soft\" || id === \"firm\" || id === \"curve\") reshape();\n    moved(); startFree();\n  }\n  function reshape() { for (var k in byKey) aim(byKey[k], byKey[k].raw); for (var i = 0; i < 16; i++) if (byChannel[i]) aim(byChannel[i], byChannel[i].raw); }\n  // Learn: the gentlest and the firmest press since it was turned on. A gentle press should still do something, so Softest lies a little below it.\n  function learnt(peak) {\n    presses.push(peak); presses.sort(function (a, b) { return a - b; });\n    var low = Math.floor(presses[0] * 0.8), high = presses[presses.length - 1];\n    if (presses.length < 2 || high < 8 || high - presses[0] < 10) return;\n    low = Math.min(120, low);\n    if (low !== P.soft) { turn(\"soft\", low); last.soft = low; }\n    if (high !== P.firm) { turn(\"firm\", high); last.firm = high; }\n    reshape();\n  }\n\n  // ---- the display: hand settings, whether Learn is on and what it has, then each pad as pressure, result and state\n  function picture() {\n    var list = [P.soft, P.firm, learning ? 1 : 0, presses.length], i;\n    for (i = 0; i < pads.length; i++) list.push(rawOf(pads[i]), press(pads[i]), pads[i].hard || (P.mode === 0 && P.double && press(pads[i]) >= P.hard / 100) ? 1 : 0);\n    for (i = 0; i < held.length; i++) list.push(0, 0, 2);\n    shownAt = now(); show(\"hand\", list);\n  }\n  return { input:onMidi, changed:changed, tick:tick, stopped:stopped, start:start, forget:forget, shape:shape };\n})();\n// Slots 0..15 are pressure, 16..31 are MPE slide. Mapping is opt-in and session-only.\n// The MIDI thread sends only ramp values. A short-lived low priority Task reads LiveAPI.\nvar targets = [], fingers = [], taps = [], previousMode = 5;\nvar polling = new Task(pick, this), deadline = 0, before = -1, statusText = \"\";\nvar refresh = new Task(paintPads, this), lastPaint = -100;\n\nfunction selectedSlot() { return P.pad - 1 + 16 * P.axis; }\nfunction paintPads() {\n  var i, f, list = [], selected = targets[selectedSlot()];\n  for (i = 0; i < 16; i++) {\n    f = fingers[i];\n    list.push(targets[i] ? 1 : 0, targets[i + 16] ? 1 : 0, f ? (f.latched ? 2 : 1) : 0,\n              f ? f.pressure : 0, f ? f.slide : 0);\n  }\n  show(\"pads\", list);\n  show(\"target\", [statusText || (selected ? selected.label : \"Choose Map\")]);\n  lastPaint = now();\n}\nfunction redrawPads() {\n  if (now() - lastPaint >= 30) { refresh.cancel(); paintPads(); }\n  else refresh.schedule(Math.max(1, lastPaint + 30 - now()));\n}\nfunction writeSlot(i, fraction, time) {\n  var t = targets[i];\n  if (!t) return;\n  var amount = fraction * P.depth / 100;\n  var value = t.home + amount * (amount < 0 ? t.home : 1 - t.home);\n  outlet(3, \"glide\", i, limit(value, 0, 1), time);\n}\nfunction releasePad(i, time) {\n  delete fingers[i];\n  writeSlot(i, 0, time);\n  writeSlot(i + 16, 0, time);\n}\nfunction restAll(time) {\n  for (var i = 0; i < 16; i++) releasePad(i, time);\n  taps = [];\n  redrawPads();\n}\nfunction unbind(i) {\n  if (!targets[i]) return;\n  writeSlot(i, 0, 0);\n  outlet(3, \"bind\", i, \"id\", 0);\n  delete targets[i];\n}\nfunction cancelPick(message) {\n  polling.cancel();\n  if (P.assign) turn(\"assign\", 0);\n  statusText = message || \"\";\n  redrawPads();\n}\nfunction pick() {\n  if (!P.assign || P.mode !== 5 || !awake) return;\n  if (now() >= deadline) return cancelPick(\"Map timed out\");\n  try {\n    var obj = new LiveAPI(null, \"live_set view selected_parameter\"), id = Number(obj.id);\n    var self = new LiveAPI(null, \"this_device\");\n    // Resolve the two aliases to their canonical device paths before checking ownership.\n    if (id) obj.id = id;\n    if (Number(self.id)) self.id = Number(self.id);\n    var path = String(obj.path).replace(/\"/g, \"\");\n    var ownPath = String(self.path).replace(/\"/g, \"\"), slot = selectedSlot(), k;\n    // Snapshot on the first poll so a previously selected knob is never taken by surprise.\n    if (before < 0 || !id || !Number(self.id) || !ownPath || path.indexOf(ownPath + \" \") === 0) {\n      before = id || 0;\n    } else if (id !== before) {\n      before = id;\n      if (!/ devices [0-9]+ parameters [0-9]+$/.test(path)) return cancelPick(\"Choose a device knob\");\n      for (k = 0; k < 32; k++) {\n        if (targets[k] && targets[k].id === id) return cancelPick(\"Already mapped\");\n      }\n      function number(key) { return Number(obj.get(key)[0]); }\n      var lo = number(\"min\"), hi = number(\"max\"), value = number(\"value\");\n      if (number(\"is_enabled\") !== 1 || number(\"is_quantized\") !== 0 || number(\"automation_state\") !== 0 ||\n          !isFinite(lo) || !isFinite(hi) || !(hi > lo && value >= lo && value <= hi))\n        return cancelPick(\"Busy or stepped knob\");\n      var label = obj.get(\"name\").join(\" \").slice(0, 23);\n      unbind(slot);\n      targets[slot] = { id: id, home: (value - lo) / (hi - lo), label: label };\n      writeSlot(slot, 0, 0);\n      outlet(3, \"bind\", slot, \"id\", id);\n      return cancelPick(\"\");\n    }\n  } catch (e) { return cancelPick(\"Check Live selection\"); }\n  polling.schedule(80);\n}\n\nfunction express(i, p, slide) {\n  var f = fingers[i];\n  if (!f || f.latched) return;\n  if (p !== null) {\n    f.pressure = original.shape(p);\n    f.peak = Math.max(f.peak, f.pressure);\n    writeSlot(i, f.pressure, P.smooth);\n  }\n  if (slide !== null) {\n    f.slide = (slide - 64) / (slide < 64 ? 64 : 63);\n    if (f.slide) f.lastSlide = f.slide;\n    writeSlot(i + 16, f.slide, P.smooth);\n  }\n  redrawPads();\n}\nfunction onMidi(status, key, value) {\n  if (P.mode !== 5) return original.input(status, key, value);\n  var type = status & 240, ch = status & 15, i = key - P.first, f = fingers[i], t = now(), k;\n  if (type === 176 && (key === 120 || key === 121 || key === 123)) return restAll(0);\n  if (type === 208 || (type === 176 && key === 74)) {\n    for (k = 0; k < 16; k++) if (fingers[k] && fingers[k].channel === ch)\n      express(k, type === 208 ? key : null, type === 176 ? value : null);\n    return;\n  }\n  if (i < 0 || i > 15) return;\n  if (type === 144 && value > 0) {\n    if (f && f.latched) { releasePad(i, P.back); delete taps[i]; return redrawPads(); }\n    // A second strike must follow a lift. An overlapping repeated key changes owner.\n    var hold = !f && P.twice > 0 && taps[i] !== undefined && t - taps[i] <= P.twice;\n    delete taps[i];\n    fingers[i] = { channel: ch, down: t, hold: hold, latched: false, pressure: 0, slide: 0, peak: 0, lastSlide: 0 };\n    writeSlot(i + 16, 0, P.smooth);\n    express(i, value, null);\n  } else if (f && !f.latched && ch === f.channel) {\n    if (type === 160) return express(i, value, null);\n    if (type !== 128 && type !== 144) return;\n    if (f.hold) {\n      // Many controllers send pressure zero and centred slide just before note-off.\n      f.latched = true; f.pressure = f.peak; f.slide = f.lastSlide;\n      writeSlot(i, f.pressure, P.smooth);\n      writeSlot(i + 16, f.slide, P.smooth);\n    } else {\n      taps[i] = f.down;\n      releasePad(i, P.back);\n    }\n    redrawPads();\n  }\n}\n\nfunction start() {\n  original.start();\n  turn(\"unlink\", 0);\n  cancelPick(\"\");\n}\nfunction changed(id, value) {\n  if (id === \"mode\" && previousMode !== value) {\n    if (ready && awake && (previousMode === 5 || value === 5)) {\n      // Clear queued rolls and send their note-offs before changing MIDI routing.\n      power(0); power(1); since = null;\n    }\n    previousMode = value;\n  }\n  original.changed(id, value);\n  if (!ready || !awake) return;\n  if (id === \"assign\") {\n    if (value && P.mode === 5) {\n      deadline = now() + 15000; before = -1; statusText = \"Click a knob in Live\";\n      polling.schedule(1);\n    } else cancelPick(\"\");\n  } else if (id === \"unlink\" && value) {\n    cancelPick(\"\"); unbind(selectedSlot()); turn(\"unlink\", 0);\n  } else if (id === \"axis\" || id === \"pad\") cancelPick(\"\");\n  else if (id === \"let_go\" || id === \"first\") restAll(P.back);\n  else if (id === \"depth\") {\n    for (var i = 0; i < 16; i++) if (fingers[i]) {\n      writeSlot(i, fingers[i].pressure, P.smooth);\n      writeSlot(i + 16, fingers[i].slide, P.smooth);\n    }\n  }\n  redrawPads();\n}\nfunction tick(beats) { if (P.mode !== 5) original.tick(beats); }\nfunction stopped() { original.stopped(); restAll(P.back); }\nfunction forget() {\n  original.forget();\n  cancelPick(\"\");\n  restAll(0);\n  for (var i = 0; i < 32; i++) unbind(i);\n  refresh.cancel(); paintPads();\n}\n\nvar localStep = 0.03125;\n// Live starts and stops both clocks. Local mode only takes the first transport\n// position, then uses absolute deadlines so scheduler jitter does not accumulate.\nvar localPulseTask = new Task(localPulse, this), localRunning = false, localDue = 0, localPos = 0;\nvar lastHostTick = 0, liveBpm = 120;\nhostTick.immediate = 1;\nfunction hostTempo(v) {\n  if (!(v > 0)) return;\n  liveBpm = v;\n  if (typeof bpm !== \"undefined\") bpm = v;\n  if (typeof beatMs !== \"undefined\" && P.follow_live) beatMs = 60000 / v;\n}\nfunction cancelLocal() { localRunning = false; localPulseTask.cancel(); }\nfunction hostPlaying(on) { if (!on) cancelLocal(); playing(on); }\nfunction hostTick(beats) {\n  if (!awake) return;\n  lastHostTick = now();\n  if (P.follow_live) {\n    if (localRunning) cancelLocal();\n    tick(beats);\n  } else if (!localRunning) {\n    localRunning = true; localPos = beats; localDue = now(); localPulse();\n  }\n}\nfunction localPulse() {\n  if (!awake || P.follow_live || !localRunning) { cancelLocal(); return; }\n  // A missed transport stop must not leave a local sequencer playing forever.\n  if (now() - lastHostTick > Math.max(250, 3 * localStep * 60000 / liveBpm)) {\n    cancelLocal();\n    if (typeof stopped === \"function\") stopped();\n    return;\n  }\n  tick(localPos);\n  localPos += localStep;\n  localDue += localStep * 60000 / P.manual_bpm;\n  localPulseTask.schedule(Math.max(1, localDue - now()));\n}\n",
          "filename": "none",
          "fontface": 0,
          "fontname": "<Monospaced>",
          "fontsize": 11,
          "saved_object_attributes": {
            "parameter_enable": 0
          },
          "varname": "script"
        }
      },
      {
        "box": {
          "id": "obj-9",
          "maxclass": "newobj",
          "numinlets": 4,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            20,
            640,
            103,
            22
          ],
          "text": "pipe 0 0 0 0."
        }
      },
      {
        "box": {
          "id": "obj-10",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            160,
            640,
            89,
            22
          ],
          "text": "pipe 0 0 0."
        }
      },
      {
        "box": {
          "id": "obj-11",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "int",
            "int"
          ],
          "patching_rect": [
            240,
            460,
            47,
            22
          ],
          "text": "t i i"
        }
      },
      {
        "box": {
          "id": "obj-12",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            340,
            430,
            40,
            22
          ],
          "text": "0"
        }
      },
      {
        "box": {
          "id": "obj-13",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            300,
            490,
            103,
            22
          ],
          "text": "prepend power"
        }
      },
      {
        "box": {
          "id": "obj-14",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            "bang"
          ],
          "patching_rect": [
            340,
            400,
            68,
            22
          ],
          "text": "freebang"
        }
      },
      {
        "box": {
          "id": "obj-15",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1010,
            190,
            131,
            22
          ],
          "text": "prepend hostTempo"
        }
      },
      {
        "box": {
          "id": "obj-16",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1010,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-17",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            1010,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-18",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            1010,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-19",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1010,
            130,
            110,
            22
          ],
          "text": "property tempo"
        }
      },
      {
        "box": {
          "id": "obj-20",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            1010,
            160,
            103,
            22
          ],
          "text": "live.observer",
          "saved_object_attributes": {
            "_persistence": 0
          }
        }
      },
      {
        "box": {
          "id": "obj-21",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "bang"
          ],
          "patching_rect": [
            480,
            400,
            257,
            22
          ],
          "text": "metro 128n @quantize 128n @active 1"
        }
      },
      {
        "box": {
          "id": "obj-22",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 9,
          "outlettype": [
            "int",
            "int",
            "float",
            "float",
            "float",
            "",
            "int",
            "float",
            ""
          ],
          "patching_rect": [
            480,
            440,
            160,
            22
          ],
          "text": "transport"
        }
      },
      {
        "box": {
          "id": "obj-23",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            560,
            475,
            54,
            22
          ],
          "text": "/ 480."
        }
      },
      {
        "box": {
          "id": "obj-24",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            640,
            475,
            124,
            22
          ],
          "text": "prepend hostTick"
        }
      },
      {
        "box": {
          "id": "obj-25",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            640,
            340,
            145,
            22
          ],
          "text": "prepend hostPlaying"
        }
      },
      {
        "box": {
          "id": "obj-26",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            640,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-27",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            640,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-28",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            640,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-29",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            640,
            130,
            145,
            22
          ],
          "text": "property is_playing"
        }
      },
      {
        "box": {
          "id": "obj-30",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            640,
            160,
            103,
            22
          ],
          "text": "live.observer",
          "saved_object_attributes": {
            "_persistence": 0
          }
        }
      },
      {
        "box": {
          "id": "obj-31",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            920,
            810,
            124,
            22
          ],
          "text": "route glide bind"
        }
      },
      {
        "box": {
          "id": "obj-32",
          "maxclass": "newobj",
          "numinlets": 33,
          "numoutlets": 33,
          "outlettype": [
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            920,
            850,
            510,
            22
          ],
          "text": "route 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31"
        }
      },
      {
        "box": {
          "id": "obj-33",
          "maxclass": "newobj",
          "numinlets": 33,
          "numoutlets": 33,
          "outlettype": [
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            1460,
            850,
            510,
            22
          ],
          "text": "route 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31"
        }
      },
      {
        "box": {
          "id": "obj-34",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            890,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-35",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            890,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_0"
        }
      },
      {
        "box": {
          "id": "obj-36",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            920,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-37",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            920,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_1"
        }
      },
      {
        "box": {
          "id": "obj-38",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            950,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-39",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            950,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_2"
        }
      },
      {
        "box": {
          "id": "obj-40",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            980,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-41",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            980,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_3"
        }
      },
      {
        "box": {
          "id": "obj-42",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1010,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-43",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1010,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_4"
        }
      },
      {
        "box": {
          "id": "obj-44",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1040,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-45",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1040,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_5"
        }
      },
      {
        "box": {
          "id": "obj-46",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1070,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-47",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1070,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_6"
        }
      },
      {
        "box": {
          "id": "obj-48",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1100,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-49",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1100,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_7"
        }
      },
      {
        "box": {
          "id": "obj-50",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1130,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-51",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1130,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_8"
        }
      },
      {
        "box": {
          "id": "obj-52",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1160,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-53",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1160,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_9"
        }
      },
      {
        "box": {
          "id": "obj-54",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1190,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-55",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1190,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_10"
        }
      },
      {
        "box": {
          "id": "obj-56",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1220,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-57",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1220,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_11"
        }
      },
      {
        "box": {
          "id": "obj-58",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1250,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-59",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1250,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_12"
        }
      },
      {
        "box": {
          "id": "obj-60",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1280,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-61",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1280,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_13"
        }
      },
      {
        "box": {
          "id": "obj-62",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1310,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-63",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1310,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_14"
        }
      },
      {
        "box": {
          "id": "obj-64",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            920,
            1340,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-65",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1020,
            1340,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_15"
        }
      },
      {
        "box": {
          "id": "obj-66",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            890,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-67",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            890,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_16"
        }
      },
      {
        "box": {
          "id": "obj-68",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            920,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-69",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            920,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_17"
        }
      },
      {
        "box": {
          "id": "obj-70",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            950,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-71",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            950,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_18"
        }
      },
      {
        "box": {
          "id": "obj-72",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            980,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-73",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            980,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_19"
        }
      },
      {
        "box": {
          "id": "obj-74",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1010,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-75",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1010,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_20"
        }
      },
      {
        "box": {
          "id": "obj-76",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1040,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-77",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1040,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_21"
        }
      },
      {
        "box": {
          "id": "obj-78",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1070,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-79",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1070,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_22"
        }
      },
      {
        "box": {
          "id": "obj-80",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1100,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-81",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1100,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_23"
        }
      },
      {
        "box": {
          "id": "obj-82",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1130,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-83",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1130,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_24"
        }
      },
      {
        "box": {
          "id": "obj-84",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1160,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-85",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1160,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_25"
        }
      },
      {
        "box": {
          "id": "obj-86",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1190,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-87",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1190,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_26"
        }
      },
      {
        "box": {
          "id": "obj-88",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1220,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-89",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1220,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_27"
        }
      },
      {
        "box": {
          "id": "obj-90",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1250,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-91",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1250,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_28"
        }
      },
      {
        "box": {
          "id": "obj-92",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1280,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-93",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1280,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_29"
        }
      },
      {
        "box": {
          "id": "obj-94",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1310,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-95",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1310,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_30"
        }
      },
      {
        "box": {
          "id": "obj-96",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "bang"
          ],
          "patching_rect": [
            1460,
            1340,
            47,
            22
          ],
          "text": "line~"
        }
      },
      {
        "box": {
          "id": "obj-97",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1560,
            1340,
            285,
            22
          ],
          "text": "live.remote~ @normalized 1 @smoothing 0",
          "saved_object_attributes": {
            "_persistence": 0
          },
          "varname": "remote_31"
        }
      },
      {
        "box": {
          "id": "obj-98",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.87451,
            0.894118,
            0.886275,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            0,
            0,
            946,
            169
          ],
          "proportion": 0.5,
          "rounded": 0
        }
      },
      {
        "box": {
          "id": "obj-99",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            226,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-100",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            336,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-101",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            446,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-102",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            556,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-103",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            666,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-104",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            776,
            6,
            104,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-105",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            40,
            80,
            60
          ],
          "angle": 270.0,
          "background": 1,
          "bgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "ignoreclick": 1,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            886,
            6,
            54,
            157
          ],
          "proportion": 0.5,
          "rounded": 6
        }
      },
      {
        "box": {
          "id": "obj-106",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Pads",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            231,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-107",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Axis",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10,
          "textcolor": [
            0.290196,
            0.341176,
            0.32549,
            1.0
          ],
          "textjustification": 0,
          "fontface": 0,
          "presentation": 1,
          "presentation_rect": [
            229,
            127,
            48,
            14
          ],
          "varname": "label_axis"
        }
      },
      {
        "box": {
          "id": "obj-108",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Response",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            341,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-109",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Play",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            451,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-110",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Mode",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10,
          "textcolor": [
            0.290196,
            0.341176,
            0.32549,
            1.0
          ],
          "textjustification": 0,
          "fontface": 0,
          "presentation": 1,
          "presentation_rect": [
            449,
            127,
            98,
            14
          ],
          "varname": "label_mode"
        }
      },
      {
        "box": {
          "id": "obj-111",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Roll",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            561,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-112",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Rate",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10,
          "textcolor": [
            0.290196,
            0.341176,
            0.32549,
            1.0
          ],
          "textjustification": 0,
          "fontface": 0,
          "presentation": 1,
          "presentation_rect": [
            559,
            127,
            48,
            14
          ],
          "varname": "label_rate"
        }
      },
      {
        "box": {
          "id": "obj-113",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Hand",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            671,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-114",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Send",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            781,
            8,
            96,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-115",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Send",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10,
          "textcolor": [
            0.290196,
            0.341176,
            0.32549,
            1.0
          ],
          "textjustification": 0,
          "fontface": 0,
          "presentation": 1,
          "presentation_rect": [
            779,
            127,
            98,
            14
          ],
          "varname": "label_send"
        }
      },
      {
        "box": {
          "id": "obj-116",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Follow",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10,
          "textcolor": [
            0.290196,
            0.341176,
            0.32549,
            1.0
          ],
          "textjustification": 0,
          "fontface": 0,
          "presentation": 1,
          "presentation_rect": [
            779,
            84,
            98,
            14
          ],
          "varname": "label_follow"
        }
      },
      {
        "box": {
          "id": "obj-117",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1400,
            140,
            80,
            18
          ],
          "text": "Timing",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11,
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "textjustification": 0,
          "fontface": 1,
          "presentation": 1,
          "presentation_rect": [
            891,
            8,
            46,
            16
          ]
        }
      },
      {
        "box": {
          "id": "obj-118",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            20,
            200,
            96,
            16
          ],
          "varname": "mode",
          "parameter_enable": 1,
          "annotation": "What a press does. Roll: repeats in time. Swell: notes start soft and grow. Shape: only fits the pressure to your hand. Spread: moves the controller of Send. Latch: a hard press holds the note until you strike that pad again. Effect pads moves mapped parameters on a dedicated track. Choices: Roll, Swell, Shape, Spread, Latch, Effect pads. Default Effect pads.",
          "annotation_name": "Mode",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            450,
            142,
            96,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Mode",
              "parameter_enum": [
                "Roll",
                "Swell",
                "Shape",
                "Spread",
                "Latch",
                "Effect pads"
              ],
              "parameter_info": "What a press does. Roll: repeats in time. Swell: notes start soft and grow. Shape: only fits the pressure to your hand. Spread: moves the controller of Send. Latch: a hard press holds the note until you strike that pad again. Effect pads moves mapped parameters on a dedicated track. Choices: Roll, Swell, Shape, Spread, Latch, Effect pads. Default Effect pads.",
              "parameter_initial": [
                5
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Mode",
              "parameter_mmax": 5,
              "parameter_modmode": 0,
              "parameter_shortname": "Mode",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "hltcolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "tricolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-119",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            20,
            265,
            138,
            22
          ],
          "text": "prepend param mode"
        }
      },
      {
        "box": {
          "id": "obj-120",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            150,
            200,
            46,
            16
          ],
          "varname": "rate",
          "parameter_enable": 1,
          "annotation": "Roll: time between repeats. T is triplet. They fall on Live's beat, or start with your strike while Live is stopped. Choices: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32, 1/32T. Default 1/16.",
          "annotation_name": "Rate",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            560,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Rate",
              "parameter_enum": [
                "1/4",
                "1/8",
                "1/8T",
                "1/16",
                "1/16T",
                "1/32",
                "1/32T"
              ],
              "parameter_info": "Roll: time between repeats. T is triplet. They fall on Live's beat, or start with your strike while Live is stopped. Choices: 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32, 1/32T. Default 1/16.",
              "parameter_initial": [
                3
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Rate",
              "parameter_mmax": 6,
              "parameter_modmode": 0,
              "parameter_shortname": "Rate",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "hltcolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "tricolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-121",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            150,
            265,
            138,
            22
          ],
          "text": "prepend param rate"
        }
      },
      {
        "box": {
          "id": "obj-122",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            280,
            200,
            46,
            48
          ],
          "varname": "hard",
          "parameter_enable": 1,
          "annotation": "How far to press, on the way from Softest to Hardest, for Roll to double its speed and for Latch to hold the note. Range 20 to 100 %, default 80 %.",
          "annotation_name": "Hard Press",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            450,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Hard Press",
              "parameter_info": "How far to press, on the way from Softest to Hardest, for Roll to double its speed and for Latch to hold the note. Range 20 to 100 %, default 80 %.",
              "parameter_initial": [
                80
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Hard Press %",
              "parameter_mmax": 100.0,
              "parameter_mmin": 20.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Hard",
              "parameter_type": 0,
              "parameter_unitstyle": 5
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-123",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            280,
            265,
            138,
            22
          ],
          "text": "prepend param hard"
        }
      },
      {
        "box": {
          "id": "obj-124",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            410,
            200,
            46,
            48
          ],
          "varname": "floor",
          "parameter_enable": 1,
          "annotation": "Roll: velocity of the lightest repeat. Swell: no note starts louder than this. Range 1 to 127, default 25.",
          "annotation_name": "Soft Velocity",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            500,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Soft Velocity",
              "parameter_info": "Roll: velocity of the lightest repeat. Swell: no note starts louder than this. Range 1 to 127, default 25.",
              "parameter_initial": [
                25
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Soft Velocity",
              "parameter_mmax": 127.0,
              "parameter_mmin": 1.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Soft Vel",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-125",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            410,
            265,
            145,
            22
          ],
          "text": "prepend param floor"
        }
      },
      {
        "box": {
          "id": "obj-126",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            540,
            200,
            46,
            48
          ],
          "varname": "gate",
          "parameter_enable": 1,
          "annotation": "Roll: length of a repeat compared with the time to the next one. Range 5 to 100 %, default 55 %.",
          "annotation_name": "Gate",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            560,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Gate",
              "parameter_info": "Roll: length of a repeat compared with the time to the next one. Range 5 to 100 %, default 55 %.",
              "parameter_initial": [
                55
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Gate %",
              "parameter_mmax": 100.0,
              "parameter_mmin": 5.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Gate",
              "parameter_type": 0,
              "parameter_unitstyle": 5
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-127",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            540,
            265,
            138,
            22
          ],
          "text": "prepend param gate"
        }
      },
      {
        "box": {
          "id": "obj-128",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            670,
            200,
            46,
            48
          ],
          "varname": "soft",
          "parameter_enable": 1,
          "annotation": "Pressure from your pad that still counts as none. Raise it if a resting finger already sets things off. Learn finds it for you. Range 0 to 120, default 16.",
          "annotation_name": "Softest",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            670,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Softest",
              "parameter_info": "Pressure from your pad that still counts as none. Raise it if a resting finger already sets things off. Learn finds it for you. Range 0 to 120, default 16.",
              "parameter_initial": [
                16
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Softest",
              "parameter_mmax": 120.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Softest",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-129",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            670,
            265,
            138,
            22
          ],
          "text": "prepend param soft"
        }
      },
      {
        "box": {
          "id": "obj-130",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            800,
            200,
            46,
            48
          ],
          "varname": "firm",
          "parameter_enable": 1,
          "annotation": "Pressure from your pad that counts as full. Lower it if you have to press too hard. Learn finds it for you. Range 8 to 127, default 110.",
          "annotation_name": "Hardest",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            720,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Hardest",
              "parameter_info": "Pressure from your pad that counts as full. Lower it if you have to press too hard. Learn finds it for you. Range 8 to 127, default 110.",
              "parameter_initial": [
                110
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Hardest",
              "parameter_mmax": 127.0,
              "parameter_mmin": 8.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Hardest",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-131",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            800,
            265,
            138,
            22
          ],
          "text": "prepend param firm"
        }
      },
      {
        "box": {
          "id": "obj-132",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            930,
            200,
            96,
            16
          ],
          "varname": "send",
          "parameter_enable": 1,
          "annotation": "Swell and Spread: what the pressure becomes. Poly Touch and MPE belong to one note, the others to the whole track. Choices: Poly Touch, Ch Touch, MPE, Mod Wheel, CC Number. Default Mod Wheel.",
          "annotation_name": "Send",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            780,
            142,
            96,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Send",
              "parameter_enum": [
                "Poly Touch",
                "Ch Touch",
                "MPE",
                "Mod Wheel",
                "CC Number"
              ],
              "parameter_info": "Swell and Spread: what the pressure becomes. Poly Touch and MPE belong to one note, the others to the whole track. Choices: Poly Touch, Ch Touch, MPE, Mod Wheel, CC Number. Default Mod Wheel.",
              "parameter_initial": [
                3
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Send",
              "parameter_mmax": 4,
              "parameter_modmode": 0,
              "parameter_shortname": "Send",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "hltcolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "tricolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-133",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            930,
            265,
            138,
            22
          ],
          "text": "prepend param send"
        }
      },
      {
        "box": {
          "id": "obj-134",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1060,
            200,
            46,
            48
          ],
          "varname": "curve",
          "parameter_enable": 1,
          "annotation": "Above 0 a light press already does a lot. Below 0 most of it comes at the end of the press. Range -100 to 100 %, default 0 %.",
          "annotation_name": "Curve",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            670,
            77,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Curve",
              "parameter_info": "Above 0 a light press already does a lot. Below 0 most of it comes at the end of the press. Range -100 to 100 %, default 0 %.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Curve %",
              "parameter_mmax": 100.0,
              "parameter_mmin": -100.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Curve",
              "parameter_type": 0,
              "parameter_unitstyle": 5
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-135",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1060,
            265,
            145,
            22
          ],
          "text": "prepend param curve"
        }
      },
      {
        "box": {
          "id": "obj-136",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            20,
            290,
            46,
            48
          ],
          "varname": "smooth",
          "parameter_enable": 1,
          "annotation": "How long the result takes to follow your finger. More is calmer and slower. Range 0 to 1000 ms, default 15 ms.",
          "annotation_name": "Smooth",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            720,
            77,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Smooth",
              "parameter_exponent": 3.0,
              "parameter_info": "How long the result takes to follow your finger. More is calmer and slower. Range 0 to 1000 ms, default 15 ms.",
              "parameter_initial": [
                15
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Smooth ms",
              "parameter_mmax": 1000.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Smooth",
              "parameter_type": 0,
              "parameter_unitstyle": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-137",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            20,
            355,
            152,
            22
          ],
          "text": "prepend param smooth"
        }
      },
      {
        "box": {
          "id": "obj-138",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            150,
            290,
            46,
            48
          ],
          "varname": "swing",
          "parameter_enable": 1,
          "annotation": "Roll: where every second repeat falls. 50 is straight, 67 is triplet swing. Range 50 to 75 %, default 50 %.",
          "annotation_name": "Swing",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            610,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Swing",
              "parameter_info": "Roll: where every second repeat falls. 50 is straight, 67 is triplet swing. Range 50 to 75 %, default 50 %.",
              "parameter_initial": [
                50
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Swing %",
              "parameter_mmax": 75.0,
              "parameter_mmin": 50.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Swing",
              "parameter_type": 0,
              "parameter_unitstyle": 5
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-139",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            150,
            355,
            145,
            22
          ],
          "text": "prepend param swing"
        }
      },
      {
        "box": {
          "id": "obj-140",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            280,
            290,
            46,
            48
          ],
          "varname": "cc",
          "parameter_enable": 1,
          "annotation": "The controller used when Send is CC Number. At 7 and 11, which are loudness, Soft Velocity is the quietest value. Range 0 to 119, default 11.",
          "annotation_name": "CC Number",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            780,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "CC Number",
              "parameter_info": "The controller used when Send is CC Number. At 7 and 11, which are loudness, Soft Velocity is the quietest value. Range 0 to 119, default 11.",
              "parameter_initial": [
                11
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "CC Number",
              "parameter_mmax": 119.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 4,
              "parameter_shortname": "CC",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-141",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            280,
            355,
            124,
            22
          ],
          "text": "prepend param cc"
        }
      },
      {
        "box": {
          "id": "obj-142",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            410,
            290,
            96,
            16
          ],
          "varname": "follow",
          "parameter_enable": 1,
          "annotation": "Swell and Spread: whose pressure is sent. Each Note keeps notes apart, on MPE channels if needed. Hardest takes the strongest press, Top Note the highest key. Choices: Each Note, Hardest, Top Note. Default Hardest.",
          "annotation_name": "Follow",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            780,
            99,
            96,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Follow",
              "parameter_enum": [
                "Each Note",
                "Hardest",
                "Top Note"
              ],
              "parameter_info": "Swell and Spread: whose pressure is sent. Each Note keeps notes apart, on MPE channels if needed. Hardest takes the strongest press, Top Note the highest key. Choices: Each Note, Hardest, Top Note. Default Hardest.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Follow",
              "parameter_mmax": 2,
              "parameter_modmode": 0,
              "parameter_shortname": "Follow",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "hltcolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "tricolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-143",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            410,
            355,
            152,
            22
          ],
          "text": "prepend param follow"
        }
      },
      {
        "box": {
          "id": "obj-144",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            540,
            290,
            46,
            16
          ],
          "text": "Learn",
          "varname": "learn",
          "parameter_enable": 1,
          "annotation": "On: press one pad gently, then one as hard as you like. Softest and Hardest follow with every press until you turn Learn off. Choices: Off, On. Default Off.",
          "annotation_name": "Learn",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            670,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Learn",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "On: press one pad gently, then one as hard as you like. Softest and Hardest follow with every press until you turn Learn off. Choices: Off, On. Default Off.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Learn",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Learn",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Learn",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-145",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            540,
            355,
            145,
            22
          ],
          "text": "prepend param learn"
        }
      },
      {
        "box": {
          "id": "obj-146",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            670,
            290,
            46,
            16
          ],
          "text": "Double",
          "varname": "double",
          "parameter_enable": 1,
          "annotation": "Roll: a press past Hard Press doubles the speed of the repeats. Choices: Off, On. Default On.",
          "annotation_name": "Double",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            610,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Double",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Roll: a press past Hard Press doubles the speed of the repeats. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Double",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Double",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Double",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-147",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            670,
            355,
            152,
            22
          ],
          "text": "prepend param double"
        }
      },
      {
        "box": {
          "id": "obj-148",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            800,
            290,
            46,
            16
          ],
          "text": "Let Go",
          "varname": "let_go",
          "parameter_enable": 1,
          "annotation": "Every change of this switch ends all notes that Latch holds. Choices: Off, On. Default Off.",
          "annotation_name": "Let Go",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            450,
            99,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Let Go",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Every change of this switch ends all notes that Latch holds. Choices: Off, On. Default Off.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Let Go",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Let Go",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Let Go",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-149",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            800,
            355,
            152,
            22
          ],
          "text": "prepend param let_go"
        }
      },
      {
        "box": {
          "id": "obj-150",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            930,
            290,
            46,
            16
          ],
          "text": "Keep",
          "varname": "keep",
          "parameter_enable": 1,
          "annotation": "Roll, Swell and Spread: also pass the pressure on in the form in which your pads send it. Choices: Off, On. Default Off.",
          "annotation_name": "Keep Press",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            830,
            46,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Keep Press",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Roll, Swell and Spread: also pass the pressure on in the form in which your pads send it. Choices: Off, On. Default Off.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Keep Press",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Keep",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Keep",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-151",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            930,
            355,
            138,
            22
          ],
          "text": "prepend param keep"
        }
      },
      {
        "box": {
          "id": "obj-152",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            1060,
            290,
            46,
            16
          ],
          "text": "Live",
          "varname": "follow_live",
          "parameter_enable": 1,
          "annotation": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
          "annotation_name": "Follow Live",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            890,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Follow Live",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Follow Live",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Live",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Live",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-153",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1060,
            355,
            187,
            22
          ],
          "text": "prepend param follow_live"
        }
      },
      {
        "box": {
          "id": "obj-154",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            20,
            380,
            46,
            48
          ],
          "varname": "manual_bpm",
          "parameter_enable": 1,
          "annotation": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
          "annotation_name": "Local Tempo",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            890,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Local Tempo",
              "parameter_info": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
              "parameter_initial": [
                120
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Local Tempo BPM",
              "parameter_mmax": 999.0,
              "parameter_mmin": 20.0,
              "parameter_modmode": 3,
              "parameter_shortname": "BPM",
              "parameter_type": 0,
              "parameter_units": "BPM",
              "parameter_unitstyle": 9
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-155",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            20,
            445,
            180,
            22
          ],
          "text": "prepend param manual_bpm"
        }
      },
      {
        "box": {
          "id": "obj-156",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            150,
            380,
            46,
            48
          ],
          "varname": "pad",
          "parameter_enable": 1,
          "annotation": "Which of the sixteen pads you want to map. Range 1 to 16, default 1.",
          "annotation_name": "Pad",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            230,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Pad",
              "parameter_info": "Which of the sixteen pads you want to map. Range 1 to 16, default 1.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Pad",
              "parameter_mmax": 16.0,
              "parameter_mmin": 1.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Pad",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-157",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            150,
            445,
            131,
            22
          ],
          "text": "prepend param pad"
        }
      },
      {
        "box": {
          "id": "obj-158",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            280,
            380,
            46,
            16
          ],
          "varname": "axis",
          "parameter_enable": 1,
          "annotation": "Choose the pressure or slide target for this pad. Choices: Press, Slide. Default Press.",
          "annotation_name": "Axis",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            230,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Axis",
              "parameter_enum": [
                "Press",
                "Slide"
              ],
              "parameter_info": "Choose the pressure or slide target for this pad. Choices: Press, Slide. Default Press.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Axis",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Axis",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "hltcolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "tricolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-159",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            280,
            445,
            138,
            22
          ],
          "text": "prepend param axis"
        }
      },
      {
        "box": {
          "id": "obj-160",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            410,
            380,
            46,
            16
          ],
          "text": "Map",
          "varname": "assign",
          "parameter_enable": 1,
          "annotation": "Turn on and click another device's continuous knob within fifteen seconds. Session only. Choices: Off, On. Default Off.",
          "annotation_name": "Map",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            280,
            142,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Map",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Turn on and click another device's continuous knob within fifteen seconds. Session only. Choices: Off, On. Default Off.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Map",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Map",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Map",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-161",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            410,
            445,
            152,
            22
          ],
          "text": "prepend param assign"
        }
      },
      {
        "box": {
          "id": "obj-162",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            540,
            380,
            46,
            16
          ],
          "text": "Unmap",
          "varname": "unlink",
          "parameter_enable": 1,
          "annotation": "Free the selected pad's target for this axis. Choices: Off, On. Default Off.",
          "annotation_name": "Unmap",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            230,
            99,
            46,
            16
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Unmap",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Free the selected pad's target for this axis. Choices: Off, On. Default Off.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Unmap",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Unmap",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "mode": 1,
          "texton": "Unmap",
          "activebgcolor": [
            0.956863,
            0.968627,
            0.960784,
            1.0
          ],
          "activebgoncolor": [
            0.478431,
            0.827451,
            0.980392,
            1.0
          ],
          "activetextcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activetextoncolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-163",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            540,
            445,
            152,
            22
          ],
          "text": "prepend param unlink"
        }
      },
      {
        "box": {
          "id": "obj-164",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            670,
            380,
            46,
            48
          ],
          "varname": "first",
          "parameter_enable": 1,
          "annotation": "Lowest MIDI note in the sixteen-pad window. Range 0 to 112 note, default 36 note.",
          "annotation_name": "First Key",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            280,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "First Key",
              "parameter_info": "Lowest MIDI note in the sixteen-pad window. Range 0 to 112 note, default 36 note.",
              "parameter_initial": [
                36
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "First Key Note",
              "parameter_mmax": 112.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 4,
              "parameter_shortname": "First Key",
              "parameter_type": 1,
              "parameter_unitstyle": 8
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-165",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            670,
            445,
            145,
            22
          ],
          "text": "prepend param first"
        }
      },
      {
        "box": {
          "id": "obj-166",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            800,
            380,
            46,
            48
          ],
          "varname": "depth",
          "parameter_enable": 1,
          "annotation": "How far a full press or slide travels from the mapped value towards the limit. Range 0 to 100 %, default 25 %.",
          "annotation_name": "Depth",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            340,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Depth",
              "parameter_info": "How far a full press or slide travels from the mapped value towards the limit. Range 0 to 100 %, default 25 %.",
              "parameter_initial": [
                25
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Depth %",
              "parameter_mmax": 100.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Depth",
              "parameter_type": 0,
              "parameter_unitstyle": 5
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-167",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            800,
            445,
            145,
            22
          ],
          "text": "prepend param depth"
        }
      },
      {
        "box": {
          "id": "obj-168",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            930,
            380,
            46,
            48
          ],
          "varname": "back",
          "parameter_enable": 1,
          "annotation": "Time to return to the value captured when mapping. Range 0 to 5000 ms, default 300 ms.",
          "annotation_name": "Return",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            390,
            24,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Return",
              "parameter_exponent": 2.0,
              "parameter_info": "Time to return to the value captured when mapping. Range 0 to 5000 ms, default 300 ms.",
              "parameter_initial": [
                300
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Return ms",
              "parameter_mmax": 5000.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Return",
              "parameter_type": 0,
              "parameter_unitstyle": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-169",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            930,
            445,
            138,
            22
          ],
          "text": "prepend param back"
        }
      },
      {
        "box": {
          "id": "obj-170",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1060,
            380,
            46,
            48
          ],
          "varname": "twice",
          "parameter_enable": 1,
          "annotation": "Longest interval between strikes for a double tap to latch. Zero disables latching. Range 0 to 600 ms, default 270 ms.",
          "annotation_name": "Tap Gap",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            340,
            77,
            46,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Tap Gap",
              "parameter_info": "Longest interval between strikes for a double tap to latch. Zero disables latching. Range 0 to 600 ms, default 270 ms.",
              "parameter_initial": [
                270
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Tap Gap ms",
              "parameter_mmax": 600.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Tap Gap",
              "parameter_type": 0,
              "parameter_unitstyle": 2
            }
          },
          "textcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "bordercolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "focusbordercolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activedialcolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ],
          "activefgdialcolor": [
            0.698039,
            0.737255,
            0.721569,
            1.0
          ],
          "activeneedlecolor": [
            0.070588,
            0.109804,
            0.101961,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-171",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1060,
            445,
            145,
            22
          ],
          "text": "prepend param twice"
        }
      },
      {
        "box": {
          "id": "obj-172",
          "maxclass": "newobj",
          "numinlets": 5,
          "numoutlets": 5,
          "outlettype": [
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            480,
            640,
            215,
            22
          ],
          "text": "route soft firm assign unlink"
        }
      },
      {
        "box": {
          "id": "obj-173",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            480,
            680,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-174",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            580,
            680,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-175",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            680,
            680,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-176",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            780,
            680,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-177",
          "maxclass": "newobj",
          "numinlets": 7,
          "numoutlets": 7,
          "outlettype": [
            "",
            "",
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            1640,
            60,
            278,
            22
          ],
          "text": "route ground card line text muted glow"
        }
      },
      {
        "box": {
          "id": "obj-178",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            100,
            173,
            22
          ],
          "text": "bgfillcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-179",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            130,
            173,
            22
          ],
          "text": "bgfillcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-180",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            160,
            159,
            22
          ],
          "text": "textcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-181",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            190,
            159,
            22
          ],
          "text": "textcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-182",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            220,
            173,
            22
          ],
          "text": "bordercolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-183",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            250,
            208,
            22
          ],
          "text": "focusbordercolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-184",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            280,
            187,
            22
          ],
          "text": "activebgcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-185",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            310,
            152,
            22
          ],
          "text": "hltcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-186",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            340,
            152,
            22
          ],
          "text": "tricolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-187",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            370,
            201,
            22
          ],
          "text": "activedialcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-188",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            400,
            215,
            22
          ],
          "text": "activefgdialcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-189",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            430,
            215,
            22
          ],
          "text": "activeneedlecolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-190",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            460,
            201,
            22
          ],
          "text": "activetextcolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-191",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            490,
            201,
            22
          ],
          "text": "activebgoncolor $1 $2 $3 $4"
        }
      },
      {
        "box": {
          "id": "obj-192",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1640,
            520,
            215,
            22
          ],
          "text": "activetextoncolor $1 $2 $3 $4"
        }
      }
    ],
    "lines": [
      {
        "patchline": {
          "source": [
            "obj-7",
            0
          ],
          "destination": [
            "obj-6",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-6",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-2",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            0
          ],
          "destination": [
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-9",
            0
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-9",
            1
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-9",
            2
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            1
          ],
          "destination": [
            "obj-10",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-10",
            0
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-10",
            1
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            4
          ],
          "destination": [
            "obj-5",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-2",
            1
          ],
          "destination": [
            "obj-11",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-14",
            0
          ],
          "destination": [
            "obj-12",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-12",
            0
          ],
          "destination": [
            "obj-11",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-11",
            0
          ],
          "destination": [
            "obj-13",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-13",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            2
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-2",
            0
          ],
          "destination": [
            "obj-16",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-16",
            0
          ],
          "destination": [
            "obj-17",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-17",
            0
          ],
          "destination": [
            "obj-18",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-18",
            0
          ],
          "destination": [
            "obj-19",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-19",
            0
          ],
          "destination": [
            "obj-20",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-20",
            0
          ],
          "destination": [
            "obj-15",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-18",
            1
          ],
          "destination": [
            "obj-20",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-15",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-21",
            0
          ],
          "destination": [
            "obj-22",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-22",
            7
          ],
          "destination": [
            "obj-23",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-23",
            0
          ],
          "destination": [
            "obj-24",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-24",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-2",
            0
          ],
          "destination": [
            "obj-26",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-26",
            0
          ],
          "destination": [
            "obj-27",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-27",
            0
          ],
          "destination": [
            "obj-28",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-28",
            0
          ],
          "destination": [
            "obj-29",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-29",
            0
          ],
          "destination": [
            "obj-30",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-30",
            0
          ],
          "destination": [
            "obj-25",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-28",
            1
          ],
          "destination": [
            "obj-30",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-25",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            3
          ],
          "destination": [
            "obj-31",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-31",
            0
          ],
          "destination": [
            "obj-32",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-31",
            1
          ],
          "destination": [
            "obj-33",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            0
          ],
          "destination": [
            "obj-34",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-34",
            0
          ],
          "destination": [
            "obj-35",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            0
          ],
          "destination": [
            "obj-35",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            1
          ],
          "destination": [
            "obj-36",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-36",
            0
          ],
          "destination": [
            "obj-37",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            1
          ],
          "destination": [
            "obj-37",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            2
          ],
          "destination": [
            "obj-38",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-38",
            0
          ],
          "destination": [
            "obj-39",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            2
          ],
          "destination": [
            "obj-39",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            3
          ],
          "destination": [
            "obj-40",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            0
          ],
          "destination": [
            "obj-41",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            3
          ],
          "destination": [
            "obj-41",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            4
          ],
          "destination": [
            "obj-42",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            0
          ],
          "destination": [
            "obj-43",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            4
          ],
          "destination": [
            "obj-43",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            5
          ],
          "destination": [
            "obj-44",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-44",
            0
          ],
          "destination": [
            "obj-45",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            5
          ],
          "destination": [
            "obj-45",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            6
          ],
          "destination": [
            "obj-46",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-46",
            0
          ],
          "destination": [
            "obj-47",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            6
          ],
          "destination": [
            "obj-47",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            7
          ],
          "destination": [
            "obj-48",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-48",
            0
          ],
          "destination": [
            "obj-49",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            7
          ],
          "destination": [
            "obj-49",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            8
          ],
          "destination": [
            "obj-50",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-50",
            0
          ],
          "destination": [
            "obj-51",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            8
          ],
          "destination": [
            "obj-51",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            9
          ],
          "destination": [
            "obj-52",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-52",
            0
          ],
          "destination": [
            "obj-53",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            9
          ],
          "destination": [
            "obj-53",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            10
          ],
          "destination": [
            "obj-54",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-54",
            0
          ],
          "destination": [
            "obj-55",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            10
          ],
          "destination": [
            "obj-55",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            11
          ],
          "destination": [
            "obj-56",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-56",
            0
          ],
          "destination": [
            "obj-57",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            11
          ],
          "destination": [
            "obj-57",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            12
          ],
          "destination": [
            "obj-58",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-58",
            0
          ],
          "destination": [
            "obj-59",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            12
          ],
          "destination": [
            "obj-59",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            13
          ],
          "destination": [
            "obj-60",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-60",
            0
          ],
          "destination": [
            "obj-61",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            13
          ],
          "destination": [
            "obj-61",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            14
          ],
          "destination": [
            "obj-62",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-62",
            0
          ],
          "destination": [
            "obj-63",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            14
          ],
          "destination": [
            "obj-63",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            15
          ],
          "destination": [
            "obj-64",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-64",
            0
          ],
          "destination": [
            "obj-65",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            15
          ],
          "destination": [
            "obj-65",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            16
          ],
          "destination": [
            "obj-66",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-66",
            0
          ],
          "destination": [
            "obj-67",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            16
          ],
          "destination": [
            "obj-67",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            17
          ],
          "destination": [
            "obj-68",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-68",
            0
          ],
          "destination": [
            "obj-69",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            17
          ],
          "destination": [
            "obj-69",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            18
          ],
          "destination": [
            "obj-70",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-70",
            0
          ],
          "destination": [
            "obj-71",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            18
          ],
          "destination": [
            "obj-71",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            19
          ],
          "destination": [
            "obj-72",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-72",
            0
          ],
          "destination": [
            "obj-73",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            19
          ],
          "destination": [
            "obj-73",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            20
          ],
          "destination": [
            "obj-74",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-74",
            0
          ],
          "destination": [
            "obj-75",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            20
          ],
          "destination": [
            "obj-75",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            21
          ],
          "destination": [
            "obj-76",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-76",
            0
          ],
          "destination": [
            "obj-77",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            21
          ],
          "destination": [
            "obj-77",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            22
          ],
          "destination": [
            "obj-78",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-78",
            0
          ],
          "destination": [
            "obj-79",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            22
          ],
          "destination": [
            "obj-79",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            23
          ],
          "destination": [
            "obj-80",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-80",
            0
          ],
          "destination": [
            "obj-81",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            23
          ],
          "destination": [
            "obj-81",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            24
          ],
          "destination": [
            "obj-82",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-82",
            0
          ],
          "destination": [
            "obj-83",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            24
          ],
          "destination": [
            "obj-83",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            25
          ],
          "destination": [
            "obj-84",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-84",
            0
          ],
          "destination": [
            "obj-85",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            25
          ],
          "destination": [
            "obj-85",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            26
          ],
          "destination": [
            "obj-86",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-86",
            0
          ],
          "destination": [
            "obj-87",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            26
          ],
          "destination": [
            "obj-87",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            27
          ],
          "destination": [
            "obj-88",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-88",
            0
          ],
          "destination": [
            "obj-89",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            27
          ],
          "destination": [
            "obj-89",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            28
          ],
          "destination": [
            "obj-90",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-90",
            0
          ],
          "destination": [
            "obj-91",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            28
          ],
          "destination": [
            "obj-91",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            29
          ],
          "destination": [
            "obj-92",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-92",
            0
          ],
          "destination": [
            "obj-93",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            29
          ],
          "destination": [
            "obj-93",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            30
          ],
          "destination": [
            "obj-94",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-94",
            0
          ],
          "destination": [
            "obj-95",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            30
          ],
          "destination": [
            "obj-95",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-32",
            31
          ],
          "destination": [
            "obj-96",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-96",
            0
          ],
          "destination": [
            "obj-97",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-33",
            31
          ],
          "destination": [
            "obj-97",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-118",
            0
          ],
          "destination": [
            "obj-119",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-119",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-119",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-120",
            0
          ],
          "destination": [
            "obj-121",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-121",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-121",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-122",
            0
          ],
          "destination": [
            "obj-123",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-123",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-123",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-124",
            0
          ],
          "destination": [
            "obj-125",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-125",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-125",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-126",
            0
          ],
          "destination": [
            "obj-127",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-127",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-127",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-128",
            0
          ],
          "destination": [
            "obj-129",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-129",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-129",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-130",
            0
          ],
          "destination": [
            "obj-131",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-131",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-131",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-132",
            0
          ],
          "destination": [
            "obj-133",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-133",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-133",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-134",
            0
          ],
          "destination": [
            "obj-135",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-135",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-135",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-136",
            0
          ],
          "destination": [
            "obj-137",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-137",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-137",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-138",
            0
          ],
          "destination": [
            "obj-139",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-139",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-139",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-140",
            0
          ],
          "destination": [
            "obj-141",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-141",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-141",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-142",
            0
          ],
          "destination": [
            "obj-143",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-143",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-143",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-144",
            0
          ],
          "destination": [
            "obj-145",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-145",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-145",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-146",
            0
          ],
          "destination": [
            "obj-147",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-147",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-147",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-148",
            0
          ],
          "destination": [
            "obj-149",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-149",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-149",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-150",
            0
          ],
          "destination": [
            "obj-151",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-151",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-151",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-152",
            0
          ],
          "destination": [
            "obj-153",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-153",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-153",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-154",
            0
          ],
          "destination": [
            "obj-155",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-155",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-155",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-156",
            0
          ],
          "destination": [
            "obj-157",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-157",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-157",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-158",
            0
          ],
          "destination": [
            "obj-159",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-159",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-159",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-160",
            0
          ],
          "destination": [
            "obj-161",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-161",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-161",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-162",
            0
          ],
          "destination": [
            "obj-163",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-163",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-163",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-164",
            0
          ],
          "destination": [
            "obj-165",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-165",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-165",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-166",
            0
          ],
          "destination": [
            "obj-167",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-167",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-167",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-168",
            0
          ],
          "destination": [
            "obj-169",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-169",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-169",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-170",
            0
          ],
          "destination": [
            "obj-171",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-171",
            0
          ],
          "destination": [
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-171",
            0
          ],
          "destination": [
            "obj-4",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            3
          ],
          "destination": [
            "obj-172",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-172",
            0
          ],
          "destination": [
            "obj-173",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-173",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-172",
            1
          ],
          "destination": [
            "obj-174",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-174",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-172",
            2
          ],
          "destination": [
            "obj-175",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-175",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-172",
            3
          ],
          "destination": [
            "obj-176",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-176",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-4",
            0
          ],
          "destination": [
            "obj-177",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            0
          ],
          "destination": [
            "obj-178",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-178",
            0
          ],
          "destination": [
            "obj-98",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            1
          ],
          "destination": [
            "obj-179",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-99",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-100",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-101",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-102",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-103",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-104",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-179",
            0
          ],
          "destination": [
            "obj-105",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-180",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-106",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            4
          ],
          "destination": [
            "obj-181",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-181",
            0
          ],
          "destination": [
            "obj-107",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-108",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-109",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-181",
            0
          ],
          "destination": [
            "obj-110",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-111",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-181",
            0
          ],
          "destination": [
            "obj-112",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-113",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-114",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-181",
            0
          ],
          "destination": [
            "obj-115",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-181",
            0
          ],
          "destination": [
            "obj-116",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-117",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            2
          ],
          "destination": [
            "obj-182",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-183",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            1
          ],
          "destination": [
            "obj-184",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            5
          ],
          "destination": [
            "obj-185",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-185",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-186",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-186",
            0
          ],
          "destination": [
            "obj-118",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-185",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-186",
            0
          ],
          "destination": [
            "obj-120",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-187",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            2
          ],
          "destination": [
            "obj-188",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-189",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-122",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-124",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-126",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-130",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-185",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-186",
            0
          ],
          "destination": [
            "obj-132",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-134",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-136",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-138",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-140",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-185",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-186",
            0
          ],
          "destination": [
            "obj-142",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-190",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            5
          ],
          "destination": [
            "obj-191",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-177",
            3
          ],
          "destination": [
            "obj-192",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-144",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-146",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-148",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-150",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-152",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-154",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-185",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-186",
            0
          ],
          "destination": [
            "obj-158",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-160",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-184",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-190",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-191",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-192",
            0
          ],
          "destination": [
            "obj-162",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-164",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-166",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-168",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-180",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-182",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-183",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-188",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-189",
            0
          ],
          "destination": [
            "obj-170",
            0
          ]
        }
      }
    ],
    "parameters": {
      "obj-118": [
        "Mode",
        "Mode",
        0
      ],
      "obj-120": [
        "Rate",
        "Rate",
        0
      ],
      "obj-122": [
        "Hard Press %",
        "Hard",
        0
      ],
      "obj-124": [
        "Soft Velocity",
        "Soft Vel",
        0
      ],
      "obj-126": [
        "Gate %",
        "Gate",
        0
      ],
      "obj-128": [
        "Softest",
        "Softest",
        0
      ],
      "obj-130": [
        "Hardest",
        "Hardest",
        0
      ],
      "obj-132": [
        "Send",
        "Send",
        0
      ],
      "obj-134": [
        "Curve %",
        "Curve",
        0
      ],
      "obj-136": [
        "Smooth ms",
        "Smooth",
        0
      ],
      "obj-138": [
        "Swing %",
        "Swing",
        0
      ],
      "obj-140": [
        "CC Number",
        "CC",
        0
      ],
      "obj-142": [
        "Follow",
        "Follow",
        0
      ],
      "obj-144": [
        "Learn",
        "Learn",
        0
      ],
      "obj-146": [
        "Double",
        "Double",
        0
      ],
      "obj-148": [
        "Let Go",
        "Let Go",
        0
      ],
      "obj-150": [
        "Keep Press",
        "Keep",
        0
      ],
      "obj-152": [
        "Follow Live",
        "Live",
        0
      ],
      "obj-154": [
        "Local Tempo BPM",
        "BPM",
        0
      ],
      "obj-156": [
        "Pad",
        "Pad",
        0
      ],
      "obj-158": [
        "Axis",
        "Axis",
        0
      ],
      "obj-160": [
        "Map",
        "Map",
        0
      ],
      "obj-162": [
        "Unmap",
        "Unmap",
        0
      ],
      "obj-164": [
        "First Key Note",
        "First Key",
        0
      ],
      "obj-166": [
        "Depth %",
        "Depth",
        0
      ],
      "obj-168": [
        "Return ms",
        "Return",
        0
      ],
      "obj-170": [
        "Tap Gap ms",
        "Tap Gap",
        0
      ],
      "parameterbanks": {
        "0": {
          "index": 0,
          "name": "Main",
          "parameters": [
            "Mode",
            "Pad",
            "Axis",
            "Map",
            "Unmap",
            "Depth %",
            "Return ms",
            "Let Go"
          ],
          "buttons": [
            "-",
            "Learn",
            "Double",
            "Let Go",
            "Keep Press",
            "Follow Live",
            "Map",
            "Unmap"
          ]
        },
        "1": {
          "index": 1,
          "name": "Response",
          "parameters": [
            "First Key Note",
            "Tap Gap ms",
            "Softest",
            "Hardest",
            "Curve %",
            "Smooth ms",
            "-",
            "-"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        },
        "2": {
          "index": 2,
          "name": "Original",
          "parameters": [
            "Mode",
            "Rate",
            "Hard Press %",
            "Soft Velocity",
            "Gate %",
            "Softest",
            "Hardest",
            "Send"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        },
        "3": {
          "index": 3,
          "name": "Hand",
          "parameters": [
            "Learn",
            "Softest",
            "Hardest",
            "Curve %",
            "Smooth ms",
            "Hard Press %",
            "Soft Velocity",
            "-"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        },
        "4": {
          "index": 4,
          "name": "Roll",
          "parameters": [
            "Rate",
            "Gate %",
            "Swing %",
            "Double",
            "Hard Press %",
            "Soft Velocity",
            "-",
            "-"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        },
        "5": {
          "index": 5,
          "name": "Send",
          "parameters": [
            "Send",
            "CC Number",
            "Follow",
            "Keep Press",
            "Let Go",
            "Curve %",
            "Smooth ms",
            "-"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        },
        "6": {
          "index": 6,
          "name": "Timing",
          "parameters": [
            "Follow Live",
            "Local Tempo BPM",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ],
          "buttons": [
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-",
            "-"
          ]
        }
      },
      "inherited_shortname": 1
    },
    "dependency_cache": [],
    "latency": 0,
    "is_mpe": 1,
    "external_mpe_tuning_enabled": 0,
    "minimum_live_version": "12.2",
    "minimum_max_version": "9",
    "platform_compatibility": 0,
    "project": {
      "version": 1,
      "creationdate": 3590052493,
      "modificationdate": 3590052493,
      "viewrect": [
        0,
        0,
        300,
        500
      ],
      "autoorganize": 1,
      "hideprojectwindow": 1,
      "showdependencies": 1,
      "autolocalize": 0,
      "contents": {
        "patchers": {}
      },
      "layout": {},
      "searchpath": {},
      "detailsvisible": 0,
      "amxdtype": 1835887981,
      "readonly": 0,
      "devpathtype": 0,
      "devpath": ".",
      "sortmode": 0,
      "viewmode": 0,
      "includepackages": 0
    },
    "autosave": 0
  }
}
