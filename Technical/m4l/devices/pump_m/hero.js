// Two cycles from left to right. The filled shape is the sound that remains; the dip is the space the kick gets.
// The thin line is the treble, where it differs. The dot below is the place in the cycle.
var RATE = ["1/16", "1/8T", "1/8", "1/4", "1/2", "1/1"];
function left(p) {                       // volume at a place in the cycle, 0 to 1
  p -= Math.floor(p);
  return 1 - (P.amount / 100) * (1 - Math.pow(Math.min(1, p / (P.span / 100)), Math.pow(2, P.shape / 50)));
}
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 40, base = h - 24, tall = base - top, i, x, p, body = [[x0, base]], treble = [], off = P.offset / 100;
  label("Pump M", 12, 24, 18);
  label(RATE[P.note], w - 12, 24, 18, 1);
  if (P.trigger === 2) off = Math.max(0, off);
  // Half a cycle of lead-in, so that a dip that starts early is seen whole.
  for (i = 0; i <= 128; i++) {
    p = i / 128 * 2 - 0.5; x = x0 + (x1 - x0) * i / 128;
    var v = left(p - off);
    body.push([x, base - tall * v]);
    treble.push([x, base - tall * (1 - (1 - v) * P.highs / 100)]);
  }
  body.push([x1, base]);
  area(body, 0.88);
  if (P.highs < 99.5) path(treble, 1.5, 0.75);
  // The kick on each beat hangs from the top and dies away in the space the dip leaves. With Input the dip starts just behind it.
  for (i = 0; i < 2; i++) {
    x = x0 + (x1 - x0) * (0.25 + i * 0.5);
    for (var k = 0; k < 8; k++) bar(x + k * 4, top - 4, 2, 4 + tall * 0.72 * Math.exp(-k * 0.42), 0.7 - k * 0.05);
  }
  bar(x0, base + 3, (x1 - x0), 1, 0.35);
  if (M.phase !== undefined) dot(x0 + (x1 - x0) * (0.25 + (((M.phase + off) % 1 + 1) % 1) * 0.5), base + 3.5, 3, 1);
  label(P.trigger === 2 ? "waits for hits" : P.trigger === 1 ? "tempo only" : !P.follow_live ? P.manual_bpm + " BPM" : M.locked ? "on Live's beat" : "at Live's tempo", 12, h - 6, 10, 0, 0.85);
  label("down " + Math.round(P.amount) + " %", w - 12, h - 6, 10, 1, 0.85);
}
