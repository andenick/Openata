// The living cells, time from left to right. Full blocks sound, faint blocks are alive but not heard.
// V.cells is one word per step: 0 dead, 1 alive but silent, 2 sounding, 3 a note starts, lowest lane first.
// Until Live asks for notes, what the default settings give; the test keeps the two equal.
var DEFAULT = ["c030300000","c321200000","c200200003","c201200012","c211200310","c200201211","c201231000","c231001003","c001031032","c011121122","c310000002","c010000032","c310000122","c010003100","c310032100","c210320101"];
function draw(w, h) {
  var v = V.cells || DEFAULT, columns = v.length > 16 ? 32 : 16, lanes = v.length ? v[0].length - 1 : 1, x = (w - 10) / columns, y = (h - 10) / lanes, t, l;
  for (t = 0; t < columns; t += 4) bar(5 + t * x - 0.5, 3, 1, h - 6, 0.2);
  for (t = 0; t < v.length; t++) for (l = 0; l < lanes; l++) {
    var s = +v[t].charAt(l + 1), tall = Math.max(1, Math.min(y - 1, 8)), top = h - 5 - (l + 0.5) * y - tall / 2, joined = P.hold && s === 2;
    if (s === 1) bar(5 + t * x + x * 0.3, top + tall * 0.25, x * 0.4, tall * 0.5, 0.35);
    if (s > 1) bar(5 + t * x + (joined ? -1 : 0.5), top, x + (joined ? 0.5 : -1), tall, 1);
  }
}
