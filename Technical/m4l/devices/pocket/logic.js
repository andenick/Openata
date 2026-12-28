// Timing in beats. Loose at 100 gives a spread of about 0.04 beats, 20 ms at 120 BPM.
// @use lift
var SPREAD = 0.04, LATEST = 2.5;

// Drifting random numbers around 0 with spread 1: most of each value carries over from the one before.
function drift(rnd) {
  var y = 0, bound = LATEST, clamp = limit;
  return function () { var g = rnd() + rnd() + rnd() + rnd() + rnd() + rnd() - 3; y = 0.75 * y + 0.66 * g * 1.414; return clamp(y, -bound, bound); };
}
// Bends time inside each pair of steps, so order is kept and note ends swing too.
function swung(t, step, at) {
  var pair = 2 * step, n = Math.floor(t / pair + 1e-9), p = Math.max(0, t / pair - n);
  return (n + (p < 0.5 ? p * 2 * at : at + (p - 0.5) * 2 * (1 - at))) * pair;
}
// 1 on a bar line's beat, falling to -1 on the weakest notes. Assumes beats of a quarter note.
function weight(t, bar) {
  var on = function (g) { return Math.abs(t / g - Math.round(t / g)) * g < 0.06; };
  return on(bar || 4) ? 1 : on(1) ? 0.6 : on(0.5) ? -0.2 : on(0.25) ? -0.7 : -1;
}
function run(notes, ctx, P) {
  // Timing and velocity have independent seeds. A stream at zero depth can be skipped for the whole clip.
  var seed = P.seed || ctx.seed, time = P.loose && drift(random(seed * 2)), touch = P.touch && drift(random(seed * 2 + 1));
  var step = P.pair ? 0.5 : 0.25, swing = P.swing / 100, strum = Math.abs(P.strum), lean = P.lean / 100 * 0.25, accent = P.accent / 100 * 0.3;
  var max = Math.max, clamp = limit, spread = SPREAD, i = 0, view = [];
  notes.sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; });
  while (i < notes.length) {
    var j = i, first = notes[i].start_time;
    while (j < notes.length && notes[j].start_time - first < 1 / 64) j++;
    var late = (time ? time() * spread * P.loose / 100 : 0) + lean, push = touch ? touch() * 14 * P.touch / 100 : 0;
    for (var k = i; k < j; k++) {
      var n = notes[k], t = n.start_time, order = P.strum >= 0 ? k - i : j - 1 - k;
      var start = (swing === 0.5 ? t : swung(t, step, swing)) + late + order * strum / 100 * 0.06;
      var end = (swing === 0.5 ? t + n.duration : swung(t + n.duration, step, swing)) + late;
      n.start_time = max(ctx.start, start);
      n.duration = max(1 / 64, (end - n.start_time) * P.length / 100);
      n.velocity = clamp(n.velocity * (accent ? 1 + accent * weight(t, barBeats(P.meter)) : 1) + push, 1, 127);
      if (view.length < 128) view.push(t - ctx.start, n.start_time - ctx.start, n.velocity);
    }
    i = j;
  }
  lift(notes);
  show("notes", view);
  return notes;
}
