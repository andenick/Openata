// One drum hit as an envelope: the filled shape is what comes out, the line is what went in. The same rules as in dsp.genexpr run here on a made-up hit.
function draw(w, h) {
  var x0 = 12, x1 = w - 12, top = 40, base = h - 34, tall = base - top, n = 240, i, x, ms = 1.25, a = [[x0, base]], b = [];
  var quick = 0.001, slow = 0.001, held = 0.001, sway, y;
  function db(v) { return 20 * Math.log(v) / Math.LN10; }
  function height(v) { return base - tall * Math.max(0, Math.min(1, (db(Math.max(v, 1e-5)) + 34) / 42)); }
  function glide(from, to, t) { return to + (from - to) * Math.exp(-ms / t); }
  label("Snap M", 12, 24, 18);
  label(P.listen ? ["", "Hit only", "Body only"][P.listen] : (P.attack >= 0 ? "+" : "") + P.attack.toFixed(0) + " / " + (P.sustain >= 0 ? "+" : "") + P.sustain.toFixed(0), w - 12, 24, 18, 1);
  for (i = 0; i <= n; i++) {
    var t = i * ms - 18, v = t < 0 ? 0.001 : 0.5 * Math.exp(-t / 60) + 0.12 * Math.exp(-t / 160);
    quick = glide(quick, v, v > quick ? 0.3 : 50); slow = glide(slow, quick, quick > slow ? P.hit_ms : 50); held = glide(held, quick, quick > held ? 0.01 : P.tail);
    var hit = Math.max(0, Math.min(1, (db(quick / slow) - 1) / 7)), fall = Math.max(0, Math.min(1, (db(held / quick) - 1) / 11)), out = v;
    if (P.listen === 1) out = v * hit; else if (P.listen === 2) out = v * (1 - hit);
    else { out = v * Math.pow(10, (P.attack * hit + P.sustain * fall) / 20); y = Math.pow(10, P.ceiling / 20); if (P.ceiling < 0) out = Math.min(out, y); out = v + (out - v) * P.dry_wet / 100; }
    // Time is stretched at the start, where the hit is.
    x = t < 0 ? x0 + 14 * i * ms / 18 : x0 + 14 + (x1 - x0 - 14) * Math.pow(t / (n * ms - 18), 0.55);
    a.push([x, height(out)]); b.push([x, height(v)]);
  }
  a.push([x1, base]);
  area(a, 0.88);
  // The input: ink on the field, field colour on the shape.
  colour(T.field); mgraphics.set_line_width(4); for (i = 0; i <= n; i++) i ? mgraphics.line_to(b[i][0], b[i][1]) : mgraphics.move_to(b[i][0], b[i][1]); mgraphics.stroke();
  path(b, 1.5, 1);
  bar(x0, base, x1 - x0, 1, 0.8);
  var half = (x1 - x0 - 8) / 2, hot = Math.min(1, M.hit || 0), rest = Math.min(1, M.body || 0);
  bar(x0, h - 26, half, 5, 0.16); bar(x0, h - 26, half * hot, 5, 1); bar(x0 + half + 8, h - 26, half, 5, 0.16); bar(x0 + half + 8, h - 26, half * rest, 5, 1);
  label("hit", x0, h - 8, 10, 0, 0.85); label("dying away", x0 + half + 8, h - 8, 10, 0, 0.85);
}
