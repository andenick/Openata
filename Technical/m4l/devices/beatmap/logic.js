// A drum map. Written by hand for this device; no pattern, table or statistic comes from another product or data set.
// Each corner says for every 1/16 step of a bar how much a drum wants it (0 never, 9 first of all) and how many hits suit it.
// Between the corners both are mixed (bilinear interpolation). Then the most wanted steps play, as many as suit the spot,
// so every spot has a sensible number of hits, and a drum's amount adds or removes hits in order of importance.
var DRUMS = ["kick", "snare", "hat", "open"], LOUD = [115, 112, 96, 92];
var CORNERS = [
  { // Straight: a kick on every beat, hats between them
    kick: ["9001800290018034", 4], snare: ["0000900100209013", 2], hat: ["4192419341924194", 4], open: ["0040006000500090", 1] },
  { // Broken: the kick leaves beat 3 and lands around it
    kick: ["9030010720850040", 3], snare: ["0002900406039005", 3], hat: ["9271837192718475", 8], open: ["0000009000000060", 1] },
  { // Half-time: one snare on beat 3, busy hats
    kick: ["9003004001080061", 3], snare: ["0000100290001034", 1], hat: ["9384739583647586", 11], open: ["0004000000900060", 1] },
  { // Rolling: the snare counts 3 + 3 + 2 over a steady kick
    kick: ["9004800390048005", 4], snare: ["0009008010090083", 4], hat: ["9371846293718465", 8], open: ["0060000000900000", 1] }
];

// How much `drum` wants each step at this spot, and how many hits suit it.
function spot(P, drum) {
  var x = P.x / 100, y = P.y / 100, share = [(1 - x) * (1 - y), x * (1 - y), (1 - x) * y, x * y], want = [], suits = 0, c, i;
  for (i = 0; i < 16; i++) want.push(0);
  for (c = 0; c < 4; c++) {
    suits += share[c] * CORNERS[c][drum][1];
    for (i = 0; i < 16; i++) want[i] += share[c] * +CORNERS[c][drum][0].charAt(i);
  }
  return { want: want, suits: suits };
}
// Loudness from 0 to 1 for each step, or 0 for no hit.
function hits(s, amount, chaos, rnd) {
  var order = [], most = 0, out = [], i, n;
  for (i = 0; i < 16; i++) {
    var luck = rnd() - 0.5, w = s.want[i];
    out.push(0); most = Math.max(most, w);
    if (w > 1e-9) order.push([w + luck * chaos * 9, i, w]);
  }
  order.sort(function (a, b) { return b[0] - a[0] || a[1] - b[1]; });
  n = Math.round(amount < 50 ? s.suits * amount / 50 : s.suits + (order.length - s.suits) * (amount - 50) / 50);
  for (i = 0; i < n && i < order.length; i++) out[order[i][1]] = order[i][2] / most;
  return out;
}
// One bar of the map: a loudness for each drum and step.
function bar(P, spots, seed, number) {
  var rnd = random(seed * 4096 + (number % 4096 + 4096) % 4096), rows = [], i, d;
  for (d = 0; d < 4; d++) rows.push(hits(spots[d], P[DRUMS[d]], P.chaos / 100, rnd));
  // The fill: late steps first, growing louder towards the next bar. It pushes the hats aside.
  var late = [], n = (number % 4 + 4) % 4 === 3 ? Math.round(8 * P.fill / 100) : 0;
  for (i = 8; i < 16; i++) late.push([i + 5 * rnd(), i]);
  late.sort(function (a, b) { return b[0] - a[0]; });
  for (i = 0; i < n; i++) { var s = late[i][1]; rows[1][s] = Math.max(rows[1][s], 0.4 + 0.6 * (s - 8) / 7); rows[2][s] = rows[3][s] = 0; }
  for (i = 0; i < 16; i++) if (rows[3][i]) rows[2][i] = 0;
  return rows;
}
function run(notes, ctx, P) {
  var step = [0.5, 0.25, 0.125][P.speed], seed = P.seed || ctx.seed, note = [P.note_kick, P.note_snare, P.note_hat, P.note_open], spots = [], out = [], bars = {}, d, i, k;
  for (d = 0; d < 4; d++) spots.push(spot(P, DRUMS[d]));
  function at(d, k) { var b = Math.floor(k / 16); if (!bars[b]) bars[b] = bar(P, spots, seed, b); return bars[b][d][k - 16 * b]; }
  function time(k) { return (k + (k % 2 ? P.swing / 50 - 1 : 0)) * step; }
  // Steps count from the start of the clip, so a rewritten part fits the bars around it.
  for (k = Math.ceil(ctx.start / step - 1e-9), i = 0; k * step < ctx.end - 1e-9 && i < 4096; k++, i++) for (d = 0; d < 4; d++) {
    var loud = at(d, k), long = 1;
    if (!loud || time(k) >= ctx.end - 1e-9) continue;
    if (d === 3) while (long < 4 && !at(2, k + long) && !at(3, k + long)) long++;         // an open hat rings until the next hat
    out.push({
      pitch: note[d], start_time: time(k), duration: Math.min((time(k + long) - time(k)) * 0.9, ctx.end - time(k)),
      velocity: limit(Math.round(LOUD[d] * (1 - P.accent / 100 * 0.85 * (1 - loud))), 1, 127)
    });
  }
  var view = [];
  for (d = 0; d < 4; d++) { var word = "v"; for (i = 0; i < 16; i++) word += Math.ceil(9 * at(d, i)); view.push(word); }
  show("bar", view);
  return noOverlap(out);
}
// Two drums on one note must not stack it.
function noOverlap(list) {
  var last = {}, out = [];
  list.sort(function (a, b) { return a.start_time - b.start_time || b.velocity - a.velocity; });
  for (var i = 0; i < list.length; i++) {
    var n = list[i], p = last[n.pitch];
    if (p && n.start_time - p.start_time < 1e-6) continue;
    if (p) p.duration = Math.min(p.duration, n.start_time - p.start_time);
    last[n.pitch] = n; out.push(n);
  }
  return out;
}
