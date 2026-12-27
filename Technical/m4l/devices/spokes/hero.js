// Four wheels. Each spoke is a step, each dot a hit. The lane being edited is drawn at full strength.
var LANES = ["a", "b", "c", "d"];
function hit(i, steps, hits, turn) { return ((((i - turn) % steps) + steps) % steps) * hits % steps < hits; }
function draw(w, h) {
  for (var l = 0; l < 4; l++) {
    var k = LANES[l], steps = P["steps_" + k], hits = Math.min(P["hits_" + k], steps), x = w * (l + 0.5) / 4, y = h / 2, r = Math.min(w / 8, h / 2) - 4;
    var a = !hits ? 0.25 : page_ === l || page_ === 4 ? 1 : 0.55;
    ring(x, y, r * 0.3, 1.5, a);
    for (var i = 0; i < steps; i++) {
      var t = 2 * Math.PI * i / steps - Math.PI / 2, c = Math.cos(t), s = Math.sin(t);
      if (hits && hit(i, steps, hits, P["turn_" + k])) {
        path([[x + c * r * 0.3, y + s * r * 0.3], [x + c * r, y + s * r]], steps > 20 ? 1 : 1.6, a);
        dot(x + c * r, y + s * r, steps > 20 ? 1.5 : 2.4, a);
      } else dot(x + c * r, y + s * r, 0.8, a * 0.7);
    }
  }
}
