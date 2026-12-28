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

// One non-interactive illustration per letter. Only the right hand meter is
// measured audio. The drawings describe the current controls, even in bypass.
inlets = 1; outlets = 0;
mgraphics.init(); mgraphics.relative_coords = 0; mgraphics.autofill = 0;
var G = mgraphics, kind = 0, x = 0, y = 0, wet = 0, on = 1, bpm = 120, bar = 4, bright = 0, level = 0;
var names = [["Drive", "Tone"], ["Cutoff", "Reso"], ["Rate", "Depth"], ["Time", "Feedbk"],
             ["Decay", "Damp"], ["Period", "Depth"], ["Width", "Bal."], ["Thresh", "Ratio"], ["Bits", "Hold"]];
function state(k, a, b, w, active, rate, span, white) {
    kind = k; x = a; y = b; wet = w; on = active; bpm = rate; bar = span; bright = white;
    G.redraw();
}
function peak(n) {
    var next = n >= 1 ? 9 : Math.max(0, Math.min(8, Math.ceil(8 * Math.sqrt(n))));
    if (next !== level) { level = next; G.redraw(); }
}
function colour(a) {
    if (bright) G.set_source_rgba(0.99, 0.98, 0.95, a);
    else G.set_source_rgba(0.06, 0.09, 0.1, a);
}
function units() { return roleValues(kind, x, y, bpm, bar); }
function text(t, centre, baseline) {
    G.move_to(centre - G.text_measure(t)[0] / 2, baseline);
    G.show_text(t);
}
function curve(f, alpha) {
    colour(alpha); G.set_line_width(1.4);
    for (var i = 0; i <= 56; i++) {
        var a = f(i / 56);
        if (i) G.line_to(44 + i, a); else G.move_to(44, a);
    }
    G.stroke();
}
function shape() {
    var i, j, t, a, b;
    if (kind === 0) {
        curve(function(t) { return 13 - (2 + 7 * y) * Math.sin(6.28 * t); }, 0.43);
        curve(function(t) { return 13 - 9 * Math.tanh((1 + 10 * x) * Math.sin(6.28 * t)); }, 1);
    } else if (kind === 1) {
        curve(function(t) {
            var u = t - (0.08 + 0.79 * x);
            return 9 + 14 / (1 + Math.exp(-23 * u)) - 8 * y * Math.exp(-300 * u * u);
        }, 1);
    } else if (kind === 2) {
        for (i = -2; i <= 2; i++) curve(function(t) {
            return 13 - 7 * Math.sin((6.28 + 7 * x) * t + i * y) + i * 1.5;
        }, i ? 0.52 : 1);
    } else if (kind === 3) {
        G.set_source_rgba(0.04, 0.14, 0.13, 1);
        G.rectangle_rounded(37, 1, 72, 24, 6, 6); G.fill();
        for (i = 0; i < 9; i++) {
            var xx = 43 + (7 + 12 * x) * i;
            if (xx > 102) break;
            var h = 1 + 16 * Math.pow(0.70 * y, i);
            G.set_source_rgba(0.67, 1, 0.82, 1);
            G.rectangle(xx, 22 - h, 3, h); G.fill();
        }
    } else if (kind === 4) {
        for (i = 0; i < 3 + x * 7; i++) {
            var q = 2.6 * i, r = 45 + q;
            colour(1 - y * i / 13); G.set_line_width(1.1); G.move_to(r, 23);
            G.curve_to(r, 1 + i, 100 - q, 1 + i, 100 - q, 23); G.stroke();
        }
    } else if (kind === 5) {
        curve(function(t) { return 3 + y * 10 * (1 - Math.cos(t * (5 - 4 * x) * 6.28)); }, 1);
    } else if (kind === 6) {
        colour(1);
        for (i = 0; i <= 80; i++) {
            t = i * Math.PI / 40; a = 61 + 22 * y + 26 * x * Math.sin(t);
            b = 13 + 9 * Math.sin(2 * t);
            if (i) G.line_to(a, b); else G.move_to(a, b);
        }
        G.set_line_width(1.5); G.stroke();
    } else if (kind === 7) {
        G.set_source_rgba(1, 0.91, 0.69, 1);
        G.rectangle_rounded(39, 1, 66, 24, 5, 5); G.fill();
        G.set_source_rgba(0.14, 0.11, 0.06, 1); G.set_line_width(1.5);
        t = 0.9 - 0.8 * x; G.move_to(43, 22); G.line_to(43 + 57 * t, 22 - 18 * t);
        G.line_to(100, 22 - 18 * (t + (1 - t) / (1 + 11 * y))); G.stroke();
        G.set_font_size(10); text("IN / OUT", 71, 11);
    } else {
        colour(1); G.set_line_width(1.5);
        var cells = Math.round(19 - 12 * y), bits = 2 + Math.round(10 * (1 - x));
        for (j = 0; j < cells; j++) {
            b = 13 - Math.round(bits * Math.sin(6.28 * j / cells)) * 9 / bits;
            a = 44 + 56 * j / cells;
            if (j) G.line_to(a, b); else G.move_to(a, b);
            G.line_to(44 + 56 * (j + 1) / cells, b);
        }
        G.stroke();
    }
}
function paint() {
    G.select_font_face("Ableton Sans Medium");
    shape();
    G.set_source_rgba(0.05, 0.09, 0.09, 1);
    G.ellipse(7, 7, 12, 12); G.fill();
    G.set_source_rgba(on ? 0.46 : 0.32, on ? 1 : 0.36, on ? 0.67 : 0.35, 1);
    G.ellipse(9, 9, 8, 8); G.fill();
    for (var j = 0; j < 8; j++) {
        colour(j < level ? 1 : 0.26);
        if (level === 9 && j > 4) G.set_source_rgba(1, 0.13, 0.08, 1);
        G.rectangle(124, 22 - 2.8 * j, 11, 2); G.fill();
    }
    var vals = units();
    colour(1);
    for (var i = 0; i < 3; i++) {
        var v = i < 2 ? vals[i] : pct(wet);
        G.set_font_size(11);
        if (G.text_measure(v)[0] > 45) G.set_font_size(10);
        text(v, 24 + i * 48, 37);
        G.set_font_size(12);
        text(i < 2 ? names[kind][i] : "Wet", 24 + i * 48, 51);
    }
}
