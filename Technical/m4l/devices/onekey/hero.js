// The last eight chords from left to right: dots are notes, lines show how each voice moved, the short bar is the bass.
// Before the first chord: I vi IV V iii vi ii V in C, as this device voices it.
var DEMO = [4,36,55,60,64,71,4,45,55,60,64,69,4,41,53,60,64,69,4,43,53,59,62,67,4,40,52,59,62,67,4,45,52,57,60,67,4,38,50,57,60,65,4,43,50,55,59,65];
function draw(w, h) {
  var name = V.name || ["G7", "V"], l = V.lines || DEMO, chords = [], i = 0, k, lo = 127, hi = 0;
  while (i < l.length) { var c = l.slice(i + 2, i + 2 + l[i]); chords.push({ bass: l[i + 1], v: c }); lo = Math.min(lo, c[0]); hi = Math.max(hi, c[c.length - 1]); i += 2 + l[i]; }
  label(name[0], 12, 24, 18); label(name[1], w - 12, 24, 12, 1);
  if (hi - lo < 20) { var mid = (hi + lo) / 2; lo = mid - 10; hi = mid + 10; }
  var top = 40, foot = h - 28, step = (w - 36) / 7, y = function (p) { return foot - (p - lo) / (hi - lo) * (foot - top); };
  for (i = 0; i < chords.length; i++) {
    var x = 18 + i * step, a = chords[i], b = chords[i - 1], newest = i === chords.length - 1;
    if (b && b.v.length === a.v.length) for (k = 0; k < a.v.length; k++) path([[x - step, y(b.v[k])], [x, y(a.v[k])]], b.v[k] === a.v[k] ? 3 : 1.5, 0.45);
    for (k = 0; k < a.v.length; k++) dot(x, y(a.v[k]), newest ? 4.5 : 3, newest ? 1 : 0.75);
    if (a.bass >= 0) bar(x - 6, h - 10 - a.bass % 12, 12, 3, newest ? 1 : 0.6);
  }
}
