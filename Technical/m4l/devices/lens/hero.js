// All channels as live bars, the eight targets, and what the camera program is doing.
var ROWS = ["Height", "Side", "Open", "Pinch", "Tilt", "Near", "Height", "Side", "Open", "Pinch", "Tilt", "Near", "Apart", "Motion", "Side", "Height", "Light", "Warmth"];
var HEADS = ["Right hand", "Left hand", "Picture"];
function fit(text, width, size) {
  mgraphics.select_font_face("Ableton Sans Medium"); mgraphics.set_font_size(size);
  if (mgraphics.text_measure(text)[0] <= width) return text;
  while (text.length > 1 && mgraphics.text_measure(text + "..")[0] > width) text = text.slice(0, -1);
  return text + "..";
}
function status(slots) {
  var i, camera = V.camera ? V.camera[0] : "none";
  for (i = 0; i < 16; i += 2) if (slots[i] === "busy") return "Slot " + (i / 2 + 1) + ": a macro or device already moves this";
  for (i = 0; i < 16; i += 2) if (slots[i] === "waiting") return "Slot " + (i / 2 + 1) + ": now turn or click any control";
  if (P.freeze) return "Frozen";
  return camera === "live" ? "Camera is live" : camera === "lost" ? "Camera lost, parameters " + (P.lost ? "return" : "hold") : "Switch on OSC in Common Tone Camera";
}
function draw(w, h) {
  var seen = V.seen || [], slots = V.slots || [], at = V.at || [], held = V.held || [0, -1], live = V.camera && V.camera[0] === "live", col = (w - 12) / 3, uses = [], i, x, y, v, wide, tall, full, s, name;
  label(NAME, 8, 18, 14); label(status(slots), w - 8, 17, 10, 1);
  for (i = 0; i < 18; i++) uses.push("");
  for (i = 1; i <= 8; i++) if (slots[2 * i - 2] === "mapped") uses[P["source_" + i]] += i;      // the slot numbers stand beside the channel they follow
  for (i = 0; i < 18; i++) {
    x = 8 + Math.floor(i / 6) * col; y = 45 + i % 6 * 11; wide = col - 59; v = seen[i] || 0;
    if (i % 6 === 0) label(HEADS[i / 6], x, 32, 10);
    label(ROWS[i], x, y, 10);
    bar(x + 41, y - 7, wide, 7, 0.14); 
    tall = P.play && i === P.play_from && held[0] ? 11 : 7; bar(x + 41, y - 3.5 - tall / 2, wide * v, tall, live ? 0.85 : 0.35);
    label(uses[i].slice(0, 2), x + 43 + wide, y, 10);
    if (P.play && i === P.play_from) { colour(held[0] ? T.field : T.ink); mgraphics.rectangle(x + 40 + wide * P.level / 100, y - 9, 2, 11); mgraphics.fill(); }
  }
  bar(8, 107, w - 16, 1, 0.3);
  full = (w - 24) / 2;
  for (i = 0; i < 8; i++) {
    x = 8 + Math.floor(i / 4) * (full + 8); y = 119 + i % 4 * 10.7; s = slots[2 * i] || "free"; name = slots[2 * i + 1] || "-";
    name = s === "free" ? "Off" : s === "waiting" || s === "busy" ? "Waiting" : s === "gone" ? "Lost: " + name : name;
    label(i + 1, x, y, 10, 0, s === "free" ? 0.75 : 1); label(fit(String(name), full - 52, 10), x + 11, y, 10, 0, s === "free" ? 0.75 : 1);
    if (s === "mapped") { bar(x + full - 36, y - 6, 36, 6, 0.14); if (at[i] >= 0) bar(x + full - 36, y - 6, 36 * at[i], 6, 0.85); }
  }
}
