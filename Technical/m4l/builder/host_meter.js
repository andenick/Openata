// Transport and clip positions count quarter notes, regardless of denominator.
var liveNum = 4, liveDen = 4;
function hostNum(v) { if (v > 0) liveNum = v; }
function hostDen(v) { if (v > 0) liveDen = v; }
function barBeats(choice) {
  if (choice) return [0, 4, 3, 5, 3, 3.5, 4.5, 6][choice];
  var clip = typeof ctx !== "undefined" && ctx.clip || {};
  if (clip.signature_numerator > 0 && clip.signature_denominator > 0)
    return 4 * clip.signature_numerator / clip.signature_denominator;
  return 4 * liveNum / liveDen;
}
