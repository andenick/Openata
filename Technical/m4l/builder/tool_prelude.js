// MIDI Tool prelude. The device defines run(notes, ctx, P): a pure function that returns the notes to write.
// The whole answer happens inside the notes() call, because Live refuses a late or missing reply.
inlets = 1; outlets = 2;
var ctx = {}, reply = new Dict();
function readDict(name) { return JSON.parse(new Dict(name).stringify()); }
function context(name) { ctx = readDict(name); }
function notes(name) {
  var given = [].concat(readDict(name).notes || []), result;
  try { result = run(given.map(copy), withDefaults(ctx), P); }
  catch (e) { error("Common Tone: " + e + "\n"); result = GENERATOR ? [] : given; }
  reply.parse(JSON.stringify({ notes: tidy(result) }));
  outlet(0, "dictionary", reply.name);
}
function show(name, list) { outlet(1, ["show", name].concat(list)); }
function copy(n) { var r = {}, k; for (k in n) r[k] = n[k]; return r; }
// Live leaves parts of the context out in some versions, so fill the gaps.
function withDefaults(c) {
  var clip = c.clip || {}, grid = c.grid || {}, scale = c.scale || {}, start = clip.time_selection_start || 0;
  return {
    start: start, end: clip.time_selection_end > start ? clip.time_selection_end : start + 4,
    grid: grid.interval > 0 ? grid.interval : 0.25, seed: fold(c.seed || 0),
    scaleOn: !!scale.scale_mode, root: scale.root_note || 0, intervals: [].concat(scale.scale_intervals || [0, 2, 4, 5, 7, 9, 11]),
    scaleName: scale.scale_name || ""
  };
}
function limit(v, lo, hi) { return v < lo ? lo : v > hi ? hi : v; }
// Live rejects the whole reply if one note is malformed. Drop what cannot be a note, clamp the rest.
function tidy(list) {
  var out = [], seen = {}, i, n;
  for (i = 0; i < list.length; i++) {
    n = list[i];
    if (!isFinite(n.pitch) || !isFinite(n.start_time) || !isFinite(n.duration) || n.pitch < 0 || n.pitch > 127) continue;
    n.pitch = Math.round(n.pitch); n.duration = Math.max(1 / 256, n.duration);
    n.velocity = limit(isFinite(n.velocity) ? n.velocity : 100, 1, 127);
    if (n.probability !== undefined) n.probability = limit(n.probability, 0, 1);
    if (n.velocity_deviation !== undefined) n.velocity_deviation = limit(n.velocity_deviation, -127, 127);
    if (n.note_id !== undefined) { if (seen[n.note_id]) delete n.note_id; else seen[n.note_id] = true; }
    out.push(n);
  }
  return out;
}
// A whole number of any size as 32 bits, in which every digit still counts. Below 2^32 nothing changes. How large Live's own seeds get is not documented.
function fold(v) { return (v % 4294967296 ^ Math.floor(v / 4294967296)) >>> 0; }
// Repeatable random numbers from 0 to 1. Never use Math.random: the result must only change when the user acts.
// The product is taken in two halves, because in one piece it would lose its low digits, and neighbouring large seeds would all give the same numbers.
function random(seed) {
  var u = fold(seed + 1), s = ((u & 65535) * 2654435761 + (u >>> 16) * 31153 % 65536 * 65536) >>> 0 || 1, i;
  function next() { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296; }
  for (i = 0; i < 4; i++) next();
  return next;
}
// Nearest pitch in Live's current scale; ties go down.
function toScale(pitch, c) {
  if (!c.scaleOn) return pitch;
  for (var d = 0; d < 12; d++) for (var s = -1; s <= 1; s += 2) if (c.intervals.indexOf((((pitch + s * d - c.root) % 12) + 12) % 12) >= 0) return pitch + s * d;
  return pitch;
}
