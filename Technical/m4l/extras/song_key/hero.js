var names = ["C","Db","D","Eb","E","F","F#","G","Ab","A","Bb","B"];
function noteName(p) { return names[p % 12] + (Math.floor(p / 12) - 2); }
function draw(w, h) {
  var key = V.key || [-1, 0, 0, "Waiting", 0], last = V.last, root = key[0];
  var source = ["LIVE", "MANUAL", "SHARED"][P.source];
  label(source, 12, 17, 10, 0, 0.78);
  label(key[4] ? "SENDING" : P.source === 2 ? (root < 0 ? "NO SENDER" : "LINKED") : "", w - 12, 17, 10, 1);
  var title = root < 0 ? "Waiting for key" : names[root] + " " + key[3];
  label(title, 12, 41, Math.min(18, (w - 24) / (0.72 * title.length)));
  var gap = (w - 24) / 12, cy = h * 0.5;
  for (var i = 0; i < 12; i++) {
    var x = 12 + gap * (i + 0.5), on = key[1] & (1 << ((i + 12 - root) % 12));
    if (on) dot(x, cy, i === root ? 5 : 3.5, 1);
    else ring(x, cy, 2.6, 1, 0.4);
    label(names[i], x, cy + 19, 8, 0.5, on ? 1 : 0.48);
    if (last && last[1] % 12 === i) bar(x - 4, cy + 23, 8, 2);
  }
  var action = !key[2] ? (root < 0 ? "Through" : "Scale off") : ["Nearest","Down","Up","Through"][P.snap];
  label(action, 12, h - 13, 12);
  if (last) label(noteName(last[0]) + "  →  " + noteName(last[1]), w - 12, h - 13, 13, 1);
}
