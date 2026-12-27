// One drum over the first bars of the selection. Height is velocity: tall posts are the written hits, short ones what Ghost added.
// Ticks at the bottom are the other drums.
var NOTE = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
function draw(w, h) {
  var list = V.hits || demo(), info = V.info || [P.pad, 4, 3, 1, 0], view = info[1] > 8 ? 16 : info[1] > 4 ? 8 : 4, left = 8, wide = w - 16, base = h - 6, top = 16, i;
  for (i = 0; i <= view; i++) bar(left + i / view * wide - 0.5, top, 1, base - top, i % 4 ? 0.12 : 0.3);
  bar(left, base - 0.5, wide, 1, 0.4);
  for (i = 0; i + 2 < list.length; i += 3) {
    if (list[i] >= view) continue;
    var x = left + list[i] / view * wide, tall = (base - top - 3) * list[i + 1] / 127, kind = list[i + 2];
    if (kind === 4) bar(x - 0.5, base + 1.5, 1.5, 2.5, 0.6);
    else if (kind === 3) { bar(x - 0.8, base - tall, 1.6, tall, 0.6); ring(x, base - tall, 2.4, 1.2, 0.8); }
    else { bar(x - 0.5, base - tall, 1, tall, 0.9); dot(x, base - tall, kind === 2 || view > 8 ? 1.5 : 2.3, 1); }
  }
  label(NOTE[info[0] % 12] + (Math.floor(info[0] / 12) - 2), 8, 11, 10);
  label(count(info[2], "ghost") + (info[3] ? ", " + count(info[3], "flam") : "") + (info[4] ? ", roll" : ""), w - 8, 11, 10, 1);
}
function count(n, word) { return n + " " + word + (n === 1 ? "" : "s"); }
// Before the first notes arrive: a bar with hits on 2 and 4.
function demo() { return [1, 110, 3, 3, 110, 3, 1.75, 38, 0, 2.25, 34, 0, 3.75, 40, 0, 2.945, 38, 1, 0, 110, 4, 2, 110, 4]; }
