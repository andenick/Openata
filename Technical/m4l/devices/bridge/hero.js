// A bridge between Live and the agent. Off: the span is missing. Read: one arrow, out of Live. Control: arrows both ways.
function draw(w, h) {
  var s = V.state || [0, "off", ""], level = s[0], on = level > 0 && s[1] === "on", trouble = V.trouble && V.trouble[0], y = 60, a = 44, b = w - 44, m = w / 2, near_ = on ? 1 : 0.35;
  label(["Off", "Read", "Control"][level], 12, 30, 22);
  label(level ? (on ? (s[2] ? "in use" : "ready") : "starting") : "", w - 12, 30, 11, 1);
  bar(0, y, a, 4); bar(b, y, w - b, 4); bar(a - 1.5, y - 19, 3, 34); bar(b - 1.5, y - 19, 3, 34);
  if (level) {
    bar(a, y, b - a, 4, near_); cable(a, b, y - 18, 14, near_);
    if (on) { arrow(m + (level > 1 ? 15 : 0), y + 13, 1); if (level > 1) arrow(m - 15, y + 13, -1); }
  } else { bar(a, y, 14, 4, 0.35); bar(b - 14, y, 14, 4, 0.35); }
  label("Live", 12, y + 32, 11); label(s[2] ? fit(s[2], 120, 11) : "Agent", w - 12, y + 32, 11, 1);
  if (trouble) lines(trouble, w);
  else if (level && V.last) { label(fit(V.last[1], w - 24, 11), 12, 117, 11); label(fit(V.last[2], w - 24, 10), 12, 132, 10); label(V.last[0] + (V.last[3] ? ". Undo takes it back." : ". Cannot be undone, only stopped."), 12, 147, 10); }
  else lines(level === 0 ? "Turn Access to Read to let an agent look at this Set." : level === 1 ? "Agents can look, not change anything." : "Agents can change this Set. Undo works as always.", w);
}
function cable(a, b, y, sag, alpha) { var p = [], i, t; for (i = 0; i <= 16; i++) { t = i / 8 - 1; p.push([a + (t + 1) / 2 * (b - a), y + sag * (1 - t * t)]); } path(p, 1.5, alpha); }
function arrow(x, y, way) { path([[x - 9 * way, y], [x + 9 * way, y]], 2); path([[x + 4 * way, y - 5], [x + 9 * way, y], [x + 4 * way, y + 5]], 2); }
function lines(t, w) {
  var words = String(t).split(" "), row = "", y = 117, i;
  for (i = 0; i < words.length; i++) {
    if (row && wide(row + " " + words[i], 11) > w - 24) { label(row, 12, y, 11); row = words[i]; y += 15; } else row += (row ? " " : "") + words[i];
  }
  label(row, 12, y, 11);
}
function wide(t, size) { mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(size); return mgraphics.text_measure(String(t))[0]; }
function fit(t, room, size) { t = String(t); if (wide(t, size) <= room) return t; while (t.length > 1 && wide(t + "...", size) > room) t = t.slice(0, -1); return t + "..."; }
