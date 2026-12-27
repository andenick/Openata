// Each voice is a thread through the chords. Outlined notes show where the chords were written.
// Without chords a faint example is shown.
var DEMO = [4, 0, 3, 3, 60, 64, 67, 60, 64, 67, 1, 3, 3, 60, 64, 69, 57, 60, 64, 2, 3, 3, 60, 65, 69, 65, 69, 72, 3, 3, 3, 59, 62, 67, 67, 71, 74];
function draw(w, h) {
  var m = V.moved, live = m && m[0], text = !m || !m[3] ? "Select some chords" : !live ? "Needs chords of 3 notes" : m[0] === 1 ? "One chord, nothing to lead" : m[2] + " semitones, was " + m[1];
  label(text, 7, h - 6, 11, 0, 1);
  threads(live ? V.lines : DEMO, 6, 6, w - 12, h - 26, live ? 1 : 0.4);
}
function threads(l, x, y, w, h, a) {
  var list = [], i = 1, lo = 127, hi = 0, j, k;
  while (i < l.length) {
    var c = { at: l[i], led: l.slice(i + 3, i + 3 + l[i + 1]), was: l.slice(i + 3 + l[i + 1], i + 3 + l[i + 1] + l[i + 2]) };
    list.push(c); i += 3 + l[i + 1] + l[i + 2];
    c.led.concat(c.was).forEach(function (p) { lo = Math.min(lo, p); hi = Math.max(hi, p); });
  }
  var n = list.length, cell = w / n, span = Math.max(14, hi - lo), mid = (hi + lo) / 2, t = Math.max(2, Math.min(4, h / span * 1.1));
  var down = function (p) { return y + h / 2 - (p - mid) / span * (h - t); }, half = Math.min(9, cell * 0.3);
  for (i = 0; i < n; i++) {
    var X = x + (i + 0.5) * cell;
    for (j = 0; j < list[i].was.length; j++) if (list[i].led.indexOf(list[i].was[j]) < 0) box(X - half, down(list[i].was[j]) - t / 2, 2 * half, t, a);
    if (i + 1 < n) {
      var A = list[i].led, B = list[i + 1].led, from = A.length >= B.length ? A : B, to = from === A ? B : A;
      for (j = 0; j < from.length; j++) {
        k = A.length === B.length ? j : near(from[j], to);
        var p = from === A ? from[j] : to[k], q = from === A ? to[k] : from[j];
        path([[X + half, down(p)], [X + cell - half, down(q)]], 1.4, a * 0.75);
      }
    }
    for (j = 0; j < list[i].led.length; j++) bar(X - half, down(list[i].led[j]) - t / 2, 2 * half, t, a);
  }
}
function near(p, list) { var b = 0, i; for (i = 1; i < list.length; i++) if (Math.abs(list[i] - p) < Math.abs(list[b] - p)) b = i; return b; }
function box(x, y, w, h, a) { ink(a * 0.55); mgraphics.set_line_width(0.8); mgraphics.rectangle(x + 0.4, y + 0.4, w - 0.8, Math.max(0.8, h - 0.8)); mgraphics.stroke(); }
