// The pattern as columns: height is volume, the thin cap is how open the filter is, the dot below is the pan. The bold column is playing.
var RATE = ["1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"], NAMES = ["Drawn", "Pulse", "Offbeat", "3-3-2", "5 in 16", "Pluck", "Rise", "Wave", "Random"];
function height(i) {                     // the same rules as ready() in dsp.genexpr
  var q = i % 4, o = i % 8, since = o < 3 ? o : o < 6 ? o - 3 : o - 6, r;
  switch (P.pattern) {
    case 0: return P["s" + (i + 1)] / 100;
    case 1: return i % 2 ? 0.1 : 1;
    case 2: return q === 2 ? 1 : q === 3 ? 0.55 : 0.1;
    case 3: return since < 1 ? 1 : since < 2 ? 0.45 : 0.1;
    case 4: return i * 5 % 16 < 5 ? 1 : 0.12;
    case 5: return 1 - q * 0.3;
    case 6: return o / 7;
    case 7: return 0.5 - 0.5 * Math.cos(2 * Math.PI * i / 16);
  }
  r = Math.abs(Math.sin((i + 1) * 12.7 + P.seed * 41.3)) * 917.3; return r - Math.floor(r);
}
function draw(w, h) {
  var n = P.count, x0 = 12, step = (w - 24) / n, top = 40, base = h - 38, tall = base - top, i, x, line = [], at = M.place === undefined ? -1 : Math.floor(M.place);
  label("Steps M", 12, 24, 18); label(NAMES[P.pattern], w - 12, 24, 18, 1);
  for (i = 0; i < n; i++) {
    x = x0 + i * step;
    var v = 1 - P.depth / 100 * (1 - height(i)), open = 1 - P.filter / 100 * (1 - height((i + n * 8 - P.filter_late) % n)), pan = P.sides / 100 * (2 * height((i + n * 8 - P.pan_late) % n) - 1), wide = (step - 2) * P.hold / 100;
    bar(x, top, step - 2, tall, 0.1);
    bar(x, base - Math.max(2, tall * v), Math.max(1.5, wide), Math.max(2, tall * v), i === at ? 1 : 0.62);
    line.push(base - 2 - (tall - 2) * open);
    bar(x + step / 2 - 1.5, base + 5, 1, 13, 0.2);
    dot(x + step / 2 - 1 + pan * (step / 2 - 2), base + 11.5, 2, i === at ? 1 : 0.7);
  }
  if (P.filter > 0) for (i = 0; i < n; i++) {
    colour(T.field); mgraphics.rectangle(x0 + i * step, line[i] - 1.5, step - 2, 5); mgraphics.fill();
    bar(x0 + i * step, line[i], step - 2, 2, 1);
  }
  label(!P.follow_live ? P.manual_bpm + " BPM" : M.locked ? "on Live's beat" : P.clock ? "tempo only" : "at Live's tempo", 12, h - 6, 10, 0, 0.85);
  label(n + " x " + RATE[P.note], w - 12, h - 6, 10, 1, 0.85);
}
