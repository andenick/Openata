// A strip of the last seconds, newest at the right, stretched near the present. The shape is the level of your input. Each dot is a
// grain, placed where it reads: Position and Spray move them back, Pitch and Octaves move them up and down. Freeze puts a frame around the strip and stops it.
var past = [], held = 0, SPAN = 4200;
function draw(w, h) {
  var left = 12, right = w - 12, wide = right - left, mid = h * 0.54, half = 40, now = new Date().getTime(), k, x, y, s = 9301;
  function chance() { s = (s * 16807) % 2147483647; return s / 2147483647; }
  function at(ms) { return right - wide * Math.pow(Math.min(1, ms / SPAN), 0.36); }
  if (!P.freeze) { held = 0; if (M.input !== undefined && (!past.length || past[past.length - 1][1] !== M.input)) past.push([now, M.input]); while (past.length > 160) past.shift(); } else if (!held) held = now;
  function y0(v) { return mid - Math.min(1, Math.sqrt(v)) * half; }
  label("Cloud", 12, 24, 18);
  label(P.freeze ? "held" : P.transpose ? (P.transpose > 0 ? "+" : "") + P.transpose + " st" : "", w - 12, 24, 18, 1);
  // What was recorded.
  var up = [], down = [], t = held || now;
  for (k = 0; k < past.length; k++) { x = at(t - past[k][0]); y = y0(past[k][1]); up.push([x, y]); down.unshift([x, 2 * mid - y]); }
  if (past.length && !P.freeze) { up.push([right, y0(past[past.length - 1][1])]); down.unshift([right, 2 * mid - y0(past[past.length - 1][1])]); }
  if (up.length > 1) area(up.concat(down), 0.2);
  bar(left, mid - 0.5, wide, 1, 0.35);
  // Where grains may start.
  var near = at(P.position), far = at(P.position + P.spray);
  bar(far, mid - half, Math.max(2, near - far), 2 * half, 0.12);
  bar(near - 1, mid - half, 2, 2 * half, 0.9);
  // The grains. Density sets how many, size their length.
  var count = Math.round(5 + P.density * 5), size = 1.8 + Math.sqrt(P.grain / 400) * 7.5;
  s = 9301 + P.seed * 77;
  for (k = 0; k < count; k++) {
    var where = P.position + chance() * P.spray, oct = chance() * 100, back = chance() * 100 < P.reverse, r = size * (0.55 + 0.45 * chance());
    x = at(where) - (chance() - 0.2) * P.grain * 0.09;
    y = mid - P.transpose / 36 * half - (oct < P.octaves ? (oct * 2 < P.octaves ? 1 : -1) * half * 0.5 : 0) + (chance() - 0.5) * half * 0.55;
    y = Math.max(mid - half + r, Math.min(mid + half - r, y)); x = Math.max(left + r, Math.min(right - r, x));
    if (back) ring(x, y, r - 0.6, 1.4, 0.9); else dot(x, y, r, 0.3 + 0.5 * chance());
  }
  if (P.freeze) path([[left, mid - half - 3], [right, mid - half - 3], [right, mid + half + 3], [left, mid + half + 3], [left, mid - half - 3], [right, mid - half - 3]], 2, 1);
  else path([[right, mid - half - 3], [right, mid + half + 3]], 1.5, 0.6);
  bar(12, h - 22, w - 24, 6, 0.16); bar(12, h - 22, (w - 24) * Math.sqrt(Math.min(1, M.level || 0)), 6, 1);
  label("grain level", 12, h - 5, 10, 0, 0.8); label(P.freeze ? "tape stopped" : "recording", w - 12, h - 5, 10, 1, 0.8);
}
