// The permanent letter is always the destination of automation. Only the
// front-panel positions and the single stored order change when moving.
inlets = 1; outlets = 5;
var LETTERS = "abcdef", WEIGHTS = [120, 24, 6, 2, 1, 1];
var P = { tempo:120, live_num:4, live_den:4, follow_live:1, manual_bpm:120, manual_num:4, manual_den:4 };
for (var key in BANK[0]) P[key] = BANK[0][key];
var homes = this.patcher, lastPath = "", fixed = false;
var layoutTask = new Task(arrange, this);
function notifydeleted() { layoutTask.cancel(); }
function decode(n) {
    var rest = LETTERS.split(""), row = "";
    n = Math.max(0, Math.min(719, Math.round(n)));
    for (var i = 0; i < 6; i++) {
        row += rest.splice(Math.floor(n / WEIGHTS[i]), 1)[0];
        n %= WEIGHTS[i];
    }
    return row;
}
function encode(row) {
    var rest = LETTERS.split(""), n = 0;
    for (var i = 0; i < 6; i++) {
        var j = rest.indexOf(row[i]);
        if (j < 0) return -1;
        rest.splice(j, 1);
        n += j * WEIGHTS[i];
    }
    return n;
}
function positionOne(row, name) {
    var c = name[0], target = homes.getnamed(name), rect = RECTS[name].slice();
    rect[0] += (row.indexOf(c) - LETTERS.indexOf(c)) * PITCH;
    if (typeof target.setattr === "function") {
        target.setattr("presentation_rect", rect);
        if (typeof target.getattr === "function") {
            var seen = target.getattr("presentation_rect");
            if (!seen || Math.abs(seen[0] - rect[0]) > 0.5) throw new Error("fixed presentation");
        }
    } else {
        // Plain boxes in the repository's Max object model.
        target.presentation_rect = rect;
    }
}
function arrange() {
    var row = decode(P.order);
    if (row === lastPath || fixed) return;
    try {
        for (var name in RECTS) positionOne(row, name);
        lastPath = row;
    } catch (err) {
        fixed = true;
        // A host can refuse only one box partway through an otherwise valid
        // move. Restore every other control to its last confirmed rectangle.
        for (var key in RECTS) {
            try { positionOne(lastPath || LETTERS, key); } catch (ignored) {}
        }
    }
}
function showPath() {
    var row = decode(P.order);
    outlet(2, "master", "path", row.toUpperCase());
    if (!fixed && row !== lastPath) layoutTask.schedule(0);
}
function face(c, tint) {
    var kind = P[c + "_effect"], live = P.follow_live;
    var bpm = live ? P.tempo : P.manual_bpm;
    var bar = 4 * (live ? P.live_num : P.manual_num) / Math.max(1, live ? P.live_den : P.manual_den);
    if (tint) {
        var tintRGB = PALETTE[kind], inkRGB = INKS[kind];
        outlet(3, c, "tint", tintRGB[0], tintRGB[1], tintRGB[2], 1);
        outlet(3, c, "ink", inkRGB[0], inkRGB[1], inkRGB[2], 1);
    }
    outlet(2, c, "state", kind, P[c + "_x"], P[c + "_y"], P[c + "_mix"], P[c + "_on"],
           bpm, Math.max(0.125, bar), INKS[kind][0] > 0.5 ? 1 : 0);
}
function refresh(tint) {
    for (var i = 0; i < 6; i++) face(LETTERS[i], tint);
}
function bang() { refresh(true); showPath(); }
function expand() {
    // A fresh snapshot also covers a Set restored while the editor was closed.
    for (var id in P) outlet(4, "param", id, P[id]);
    outlet(4, "front");
}
function param(id, value) {
    if (!isFinite(value) || !(id in P)) return;
    outlet(4, "param", id, value);
    if (id === "order") {
        P.order = Math.max(0, Math.min(719, Math.round(value)));
        showPath();
        return;
    }
    if (P[id] === value) return;
    P[id] = value;
    if (id[1] === "_") face(id[0], id.slice(2) === "effect");
    else if (id !== "stack_mix" && id !== "output") refresh(false);
}
function put(id, value) {
    P[id] = value;
    outlet(0, id, value);  // 'set' to the one real Live control
    outlet(1, id, value);  // 'set' suppresses its ordinary output
    outlet(4, "param", id, value);
}
function move(c, step, pressed) {
    if (pressed === 0 || (step !== 1 && step !== -1)) return;
    var row = decode(P.order).split(""), i = row.indexOf(c);
    if (i < 0 || i + step < 0 || i + step > 5) return;
    row.splice(i, 1);
    row.splice(i + step, 0, c);
    put("order", encode(row));
    showPath();
}
function recall(n) {
    // The menu is a command. It never re-applies a sound on project recall.
    if (!(n > 0 && n <= BANK.length && n === Math.floor(n))) return;
    var row = BANK[n - 1];
    outlet(0, "factory", 0);
    for (var id in row) put(id, row[id]);
    bang();
}
