// Each dot is a note (or chord), low to high. Arcs above are the moves heard in the clip, arcs below the moves Learner wrote.
// The more often a move happens, the thicker its arc.
function draw(w, h) {
  var heard = V.heard || [6, 0, 2, 3, 2, 3, 2, 3, 4, 1, 3, 1, 1, 1, 0, 1, 4, 5, 1, 5, 3, 1], wrote = V.wrote || [6, 0, 2, 2, 2, 4, 1, 4, 3, 2, 3, 2, 1, 2, 1, 1, 1, 0, 1], info = V.info || [4, 12];
  var count = Math.max(1, heard[0]), top = 15, y = top + (h - top) / 2, tall = (h - top) / 2 - 3, x = function (i) { return count === 1 ? w / 2 : 12 + i / (count - 1) * (w - 24); };
  arcs(heard, x, y, -tall, 0.5); arcs(wrote, x, y, tall, 0.95);
  for (var i = 0; i < count; i++) dot(x(i), y, count > 24 ? 1.2 : 2.4, 1);
  label(info[1] ? "Longest copy: " + info[0] + " of " + info[1] + " notes" : "Select two notes or more", 7, 11, 10);
}
function arcs(list, x, y, tall, a) {
  for (var i = 1; i + 2 < list.length; i += 3) {
    var from = x(list[i]), to = x(list[i + 1]), high = tall * Math.min(1, 0.35 + Math.abs(to - from) / 70), points = [], k;
    if (list[i] === list[i + 1]) { from -= 3; to += 3; high = tall * 0.45; }
    for (k = 0; k <= 12; k++) points.push([(from + to) / 2 - (to - from) / 2 * Math.cos(Math.PI * k / 12), y + high * Math.sin(Math.PI * k / 12)]);
    path(points, Math.min(2.2, 0.5 + 0.35 * list[i + 2]), a);
  }
}
