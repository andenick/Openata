// What the display shows of the fingers, and which note is the quietest. Voices, pedals, chords and presets are in builder/voices.js.
var painted = -1e9, waits = false, late = new Task(again, this), latest = -1;
function struck(voice) { if (voice >= 0) latest = voice; look(true); }
function again() { waits = false; look(true); }
function moved() { look(false); }
/** What the finger on the latest note asks of Bend, Peak, Ring and Mix, -1 to 1 each. At most 30 times a second while fingers move. */
function look(blow) {
  var t = max.time;
  if (latest < 0) return;
  if (!blow && !(t - painted >= 33)) { if (!waits) { waits = true; late.schedule(33); } return; }     // the last move of a finger is shown too
  painted = t; show("finger", told_[1][latest], told_[2][latest], told_[3][latest], told_[4][latest]);
}
/** How loud a held note still is, in dB: it falls to Sustain within Decay. */
function loud(voice) {
  var s = P.sustain / 100;
  return 17.37 * Math.log(velocityOf[voice] / 127) + 8.686 * Math.log(s + (1 - s) * Math.exp(-3 * (now() - timeOf[voice]) / P.decay) + 1e-6);
}
