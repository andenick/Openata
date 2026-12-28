// Signal flow remains legible when the host keeps fixed presentation positions.
inlets = 1; outlets = 0;
mgraphics.init(); mgraphics.relative_coords = 0; mgraphics.autofill = 0;
var order = "ABCDEF";
function path(row) {
    if (row !== order) { order = row; mgraphics.redraw(); }
}
function paint() {
    var g = mgraphics;
    g.select_font_face("Ableton Sans Medium"); g.set_font_size(12);
    for (var i = 0; i < 6; i++) {
        var x = 30 * i;
        g.set_source_rgba(0.08, 0.14, 0.14, 1);
        g.rectangle_rounded(x, 0, 22, 20, 5, 5); g.fill();
        g.set_source_rgba(0.68, 0.99, 0.84, 1);
        g.move_to(x + 11 - g.text_measure(order[i])[0] / 2, 14); g.show_text(order[i]);
        if (i === 5) break;
        g.set_line_width(1.5);
        g.move_to(x + 24, 7); g.line_to(x + 27, 10); g.line_to(x + 24, 13); g.stroke();
    }
}
