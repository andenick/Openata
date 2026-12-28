// What the display shows of the fingers, and which note is the quietest. Voices, pedals, chords and presets are in builder/voices.js.
var painted = -1e9, waits = false, latest = -1, late = new Task(again, this);
function struck(voice) { if (voice >= 0) latest = voice; look(true); }
function moved() { look(false); }
function again() { waits = false; look(false); }
/** The latest note: its key, and what its finger asks of Rub, Shape and Ring, -1 to 1 each. At most 30 times a second while fingers move, and once more after they stop. */
function look(blow) {
  var t = max.time;
  if (latest < 0) return;
  if (!blow && t - painted < 33) { if (!waits) { waits = true; late.schedule(34); } return; }
  painted = t; show("finger", pitchOf[latest], told_[1][latest], told_[2][latest], told_[3][latest]);
}
/** How loud a held note still is, in dB: Decay is its time to 60 dB down at middle C, and higher keys ring shorter. A rubbed note stays. */
function loud(voice) {
  var blow = 1 - P.touch / 100 * (1 - velocityOf[voice] / 127), rubbed = Math.max(P.rub / 100 + told_[1][voice], 0), t = (now() - timeOf[voice]) / 1000;
  return 17.37 * Math.log(blow) + Math.max(-60 * t / P.decay * Math.pow(2, (pitchOf[voice] - 60) / 24), 8.686 * Math.log(rubbed + 1e-9) - 12);
}
