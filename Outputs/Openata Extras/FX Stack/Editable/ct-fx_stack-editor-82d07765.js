var OPTIONS = {"effects": ["Drive", "Low pass", "Chorus", "Echo", "Room", "Pulse", "Width", "Compressor", "Crush"], "colours": ["#FF973F", "#B0BF73", "#286292", "#165F55", "#EFDFBE", "#F9CD49", "#764E8A", "#424C54", "#A83A35"], "inks": ["#101719", "#101719", "#FCFAF3", "#FCFAF3", "#101719", "#101719", "#FCFAF3", "#FCFAF3", "#FCFAF3"], "presets": ["Studio path", "Blank canvas", "Two clocks", "Night radio", "Breathing room", "Soft edges", "Pad play"], "defaults": {"a_mix": 0.3199999928474426, "b_mix": 0.5, "c_mix": 0.23000000417232513, "d_mix": 0.1899999976158142, "e_mix": 0.1599999964237213, "f_mix": 0.47999998927116394, "stack_mix": 1.0, "output": 0.0, "order": 0, "a_effect": 0, "a_on": 1, "a_x": 0.2800000011920929, "a_y": 0.75, "b_effect": 7, "b_on": 1, "b_x": 0.44999998807907104, "b_y": 0.3499999940395355, "c_effect": 2, "c_on": 1, "c_x": 0.3199999928474426, "c_y": 0.5, "d_effect": 3, "d_on": 1, "d_x": 0.4000000059604645, "d_y": 0.4099999964237213, "e_effect": 4, "e_on": 1, "e_x": 0.44999998807907104, "e_y": 0.6000000238418579, "f_effect": 6, "f_on": 1, "f_x": 0.6000000238418579, "f_y": 0.5, "follow_live": 1, "manual_bpm": 120, "manual_num": 4, "manual_den": 4}};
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

// The six letters own the controls. Positions only decide where to paint them.
// This subpatcher has no parameters, timers, global send names or audio path.
inlets = 1; outlets = 1;
mgraphics.init();
mgraphics.relative_coords = 0;
mgraphics.autofill = 0;
var G = mgraphics, S = Object.assign({tempo:120, live_num:4, live_den:4}, OPTIONS.defaults);
var roles = [
    ["Drive", "Tone"], ["Cutoff", "Resonance"], ["Rate", "Depth"],
    ["Time", "Feedback"], ["Decay", "Damping"], ["Period", "Depth"],
    ["Width", "Balance"], ["Threshold", "Ratio"], ["Bits", "Hold"]
];
var hits = [], held = null, picker = null;
var paper = "#F3F4EE", mint = "#AAEFCE", muted = "#B3C1C2", deep = "#101517";
var slate = "#20282B", button = "#344044", line = "#536064";

// Only values confirmed by the real controls or recalled by the board are drawn.
function param(id, value) {
    if (!Object.prototype.hasOwnProperty.call(S, id) || !isFinite(value) || S[id] === value) return;
    S[id] = value;
    G.redraw();
}
function orderOf(code) {
    var pool = "abcdef".split(""), order = "";
    var n = Math.round(Math.max(0, Math.min(719, code)));
    for (var weight of [120, 24, 6, 2, 1, 1]) {
        order += pool.splice(Math.floor(n / weight), 1)[0];
        n %= weight;
    }
    return order;
}
function ink(hex, alpha) {
    var n = parseInt(hex.slice(1), 16);
    G.set_source_rgba((n >> 16) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255,
                      alpha === undefined ? 1 : alpha);
}
function plate(x, y, w, h, radius, colour) {
    ink(colour);
    G.rectangle_rounded(x, y, w, h, 2 * radius, 2 * radius);
    G.fill();
}
function label(t, x, y, size, colour, align, width) {
    var s = String(t);
    ink(colour);
    G.set_font_size(size);
    if (width && G.text_measure(s)[0] > width) {
        while (s.length && G.text_measure(s + "...")[0] > width) s = s.slice(0, -1);
        s += "...";
    }
    G.move_to(x - (align || 0) * G.text_measure(s)[0], y);
    G.show_text(s);
}
function stroke(x, y, u, v, thickness, colour) {
    ink(colour);
    G.set_line_width(thickness);
    G.move_to(x, y);
    G.line_to(u, v);
    G.stroke();
}
function hit(x, y, w, h, action, key, value) {
    hits.push({x:x, y:y, w:w, h:h, action:action, key:key, value:value});
}
function dial(x, y, key, role, value, colour) {
    var start = 0.75 * Math.PI, span = 1.5 * Math.PI;
    var v = S[key], tip = start + v * span;
    var selected = held && held.key === key;
    label(role, x, y - 48, 16, selected ? mint : paper, 0.5, 98);
    for (var i = 0; i <= 10; ++i) {
        var a = start + span * i / 10, c = Math.cos(a), s = Math.sin(a);
        stroke(x + 37*c, y + 37*s, x + 41*c, y + 41*s, 1.6, i / 10 <= v ? colour : line);
    }
    ink(deep);
    G.ellipse(x - 32, y - 31, 64, 64); G.fill();
    G.set_line_width(4);
    ink(line);
    G.arc(x, y, 31, start, start + span); G.stroke();
    if (v > 0) {
        ink(selected ? mint : colour);
        G.arc(x, y, 31, start, tip); G.stroke();
    }
    var u = Math.cos(tip), t = Math.sin(tip);
    stroke(x + 8*u, y + 8*t, x + 25*u, y + 25*t, 3, paper);
    label(value, x, y + 59, 17, mint, 0.5, 98);
    hit(x-49, y-67, 98, 135, "drag", key, [0,1]);
}
function pedal(c, i, bpm, bar) {
    var x = 16 + 334 * (i % 3), y = 68 + 218 * Math.floor(i / 3);
    var k = S[c+"_effect"], active = S[c+"_on"];
    var colour = OPTIONS.colours[k], text = OPTIONS.inks[k];
    var values = roleValues(k, S[c+"_x"], S[c+"_y"], bpm, bar);
    if (k === 1) values[0] = values[0].replace(/ k$/, " kHz");
    plate(x, y, 320, 204, 12, slate);
    plate(x+4, y+4, 312, 44, 9, colour);
    plate(x+10, y+10, 30, 32, 6, deep);
    label(c.toUpperCase(), x+25, y+33, 20, paper, 0.5);
    label(OPTIONS.effects[k], x+48, y+33, 18, text, 0, 107);
    stroke(x+158, y+24, x+163, y+29, 2, text);
    stroke(x+163, y+29, x+168, y+24, 2, text);
    hit(x+42, y+4, 133, 44, "menu", c+"_effect");
    plate(x+179, y+10, 57, 32, 16, active ? deep : button);
    label(active ? "On" : "Off", x+207, y+32, 16, active ? mint : paper, 0.5);
    hit(x+177, y+5, 61, 42, "toggle", c+"_on");
    for (var step of [-1,1]) {
        var cx = x + (step < 0 ? 257 : 294);
        var available = i + step >= 0 && i + step < 6;
        if (available) {
            plate(cx-16, y+10, 32, 32, 6, deep);
            hit(cx-17, y+7, 34, 38, "move", c, step);
        }
        var fg = available ? paper : text;
        stroke(cx-3*step, y+20, cx+3*step, y+26, 2, fg);
        stroke(cx+3*step, y+26, cx-3*step, y+32, 2, fg);
    }
    // A dark header colour can disappear on charcoal. Use mint on dark paints.
    var accent = text === "#FCFAF3" ? mint : colour;
    dial(x+58, y+130, c+"_x", roles[k][0], values[0], accent);
    dial(x+160, y+130, c+"_y", roles[k][1], values[1], accent);
    dial(x+262, y+130, c+"_mix", "Wet", pct(S[c+"_mix"]), accent);
}
function readout(x, w, key, role, value, limits) {
    var isLive = !key;
    plate(x, 515, w, 60, 7, isLive ? slate : button);
    label(role, x+14, 536, 14, muted);
    label(value, x+14, 560, 19, isLive ? paper : mint);
    if (!isLive) {
        hit(x, 515, w, 60, "drag", key, limits);
        var fraction = (S[key]-limits[0]) / (limits[1]-limits[0]);
        stroke(x+13, 569, x+w-13, 569, 2, line);
        if (fraction > 0) stroke(x+13, 569, x+13+fraction*(w-26), 569, 2, mint);
    }
}
function menu() {
    hits = [];
    var preset = picker.key === "factory", names = preset ? OPTIONS.presets : OPTIONS.effects;
    var pages = Math.ceil(names.length/9);
    ink("#000000", 0.63); G.rectangle(0, 0, 1020, 620); G.fill();
    plate(136, 108, 748, 404, 18, slate);
    label(preset ? "Load a preset" : "Choose effect for " + picker.key[0].toUpperCase(), 164, 155, 23, paper);
    label("Cancel", 852, 155, 17, mint, 1);
    for (var i = 0; i < 9; i++) {
        var j = i + picker.page * 9;
        if (j >= names.length) break;
        var x = 164 + (i % 3)*234, y = 181 + Math.floor(i/3)*90;
        plate(x, y, 222, 78, 9, preset ? button : OPTIONS.colours[j]);
        var fg = preset ? paper : OPTIONS.inks[j];
        label(names[j], x+16, y+(preset ? 46 : 34), 18, fg, 0, 190);
        if (!preset) label(roles[j].join("   /   "), x+16, y+59, 15, fg, 0, 190);
        hit(x, y, 222, 78, "select", picker.key, preset ? j+1 : j);
    }
    if (pages > 1) {
        label("Previous", 164, 482, 16, mint);
        label((picker.page+1) + " / " + pages, 510, 482, 16, paper, 0.5);
        label("Next", 852, 482, 16, mint, 1);
        hit(158, 451, 104, 48, "page", "", (picker.page+pages-1)%pages);
        hit(746, 451, 112, 48, "page", "", (picker.page+1)%pages);
    } else label("Click outside a choice to cancel", 164, 482, 15, muted);
}
function paint() {
    hits = [];
    G.select_font_face("Ableton Sans Medium");
    ink(deep); G.rectangle(0, 0, 1020, 620); G.fill();
    label("Openata", 18, 40, 23, paper);
    label("FX Stack", 120, 40, 23, mint);
    var row = orderOf(S.order), live = S.follow_live;
    var bpm = live ? S.tempo : S.manual_bpm;
    var num = live ? S.live_num : S.manual_num, den = live ? S.live_den : S.manual_den;
    var bar = Math.max(0.125, 4 * num / Math.max(1,den));
    for (var i=0; i<6; i++) {
        var x = 380 + 52*i;
        if (i) stroke(x-37, 31, x-15, 31, 2, line);
        plate(x-15, 16, 30, 30, 7, S[row[i]+"_on"] ? mint : button);
        label(row[i].toUpperCase(), x, 37, 17, S[row[i]+"_on"] ? deep : paper, 0.5);
        pedal(row[i], i, bpm, bar);
    }
    plate(820, 13, 184, 38, 8, button);
    label("Load a preset", 912, 38, 17, paper, 0.5);
    hit(820, 13, 184, 38, "menu", "factory");
    plate(16, 515, 136, 60, 8, live ? mint : paper);
    label("Clock", 30, 537, 15, deep);
    label(live ? "Follow Live" : "Local", 30, 561, 18, deep);
    hit(16, 515, 136, 60, "toggle", "follow_live");
    readout(161, 154, live ? null : "manual_bpm", "Tempo", +bpm.toFixed(2) + " BPM", [20,999]);
    readout(324, 107, live ? null : "manual_num", "Beats", num, [1,99]);
    readout(440, 107, live ? null : "manual_den", "Unit", den, [1,64]);
    readout(578, 208, "stack_mix", "Stack mix", pct(S.stack_mix), [0,1]);
    readout(795, 209, "output", "Output", S.output.toFixed(1) + " dB", [-36,6]);
    label("Drag up or down to adjust.  Shift for fine control.  Double-click to reset.", 18, 604, 15, muted);
    label("Arrows move pedals in the signal path.", 1004, 604, 15, muted, 1);
    if (picker) menu();
}
function under(x,y) {
    return hits.find(function(r) { return x >= r.x && x < r.x+r.w && y >= r.y && y < r.y+r.h; });
}
function onclick(x,y) {
    held = null;
    var h = under(x,y);
    if (picker) {
        if (h && h.action === "page") picker.page = h.value;
        else {
            picker = null;
            if (h && h.action === "select") outlet(0, h.key, h.value);
        }
    } else if (h) {
        if (h.action === "menu") picker = {key:h.key, page:0};
        if (h.action === "move") outlet(0, "move", h.key, h.value, 1);
        if (h.action === "toggle") outlet(0, h.key, S[h.key] ? 0 : 1);
        if (h.action === "drag") held = {key:h.key, low:h.value[0], high:h.value[1], y:y, value:S[h.key]};
    }
    G.redraw();
}
function ondrag(x,y,but,cmd,shift) {
    if (!held) return;
    if (!but) { held = null; G.redraw(); return; }
    var local = held.key.indexOf("manual_") === 0;
    var factor = local ? 0.25 : (held.high-held.low)/160;
    var delta = (held.y-y) * factor / (shift ? 8 : 1);
    held.y = y;
    held.value = Math.max(held.low, Math.min(held.high, held.value + delta));
    var v = local && held.key !== "manual_bpm" ? Math.round(held.value) : held.value;
    if (v !== S[held.key]) outlet(0, held.key, v);
}
function ondblclick(x,y) {
    var h = under(x,y);
    held = null;
    if (h && h.action === "drag") outlet(0, h.key, OPTIONS.defaults[h.key]);
    G.redraw();
}
