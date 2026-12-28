// One unit conversion for the compact face and its larger editor.
function pct(v) { return Math.round(v * 100) + "%"; }
function roleValues(kind, x, y, bpm, bar) {
    var d = Math.round(x * 6);
    var div = ["1/16", "1/8", "1/8 dot", "1/4", "1/4 dot", "1/2", "Bar"][d];
    switch (kind) {
    case 0: return [(24.08 * x).toFixed(1) + " dB", pct(y)];
    case 1:
        var hz = 70 * Math.pow(225, x);
        return [hz >= 1000 ? (hz / 1000).toFixed(2) + " k" : Math.round(hz) + " Hz", pct(y)];
    case 2: return [(0.06 * Math.pow(64, x)).toFixed(2) + " Hz", pct(y)];
    case 3: return [[0.25, 0.5, 0.75, 1, 1.5, 2, bar][d] * 60 > 4 * bpm ? "4s cap" : div, pct(0.70 * y)];
    case 4: return [pct(x), pct(y)];
    case 5: return [div, pct(y)];
    case 6: return [pct(2 * x), (y > 0.5 ? "+" : "") + pct(y * 2 - 1)];
    case 7: return [Math.round(-6 - 36 * x) + " dB", (1 + 11 * y).toFixed(1) + "x"];
    default: return [String(16 - Math.round(13 * x)), 1 + Math.round(31 * y) + " smp"];
    }
}
