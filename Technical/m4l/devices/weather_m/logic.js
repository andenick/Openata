// What the display shows of the fingers. Voices, pedals, chords and presets are in builder/voices.js. A held note stays, so the softest blow is the quietest note.
var painted = -1e9, waits = false, latest = -1, late = new Task(again, this);
function struck(voice) { if (voice >= 0) latest = voice; look(true); }
function moved() { look(false); }
function again() { waits = false; look(false); }
/** The latest note: its key, and what its finger asks of Wind, Rain and Focus, -1 to 1 each. At most 30 times a second while fingers move, and once more after they stop. */
function look(blow) {
  var t = max.time;
  if (latest < 0) return;
  if (!blow && t - painted < 33) { if (!waits) { waits = true; late.schedule(34); } return; }
  painted = t; show("finger", pitchOf[latest], told_[1][latest], told_[2][latest], told_[3][latest]);
}
