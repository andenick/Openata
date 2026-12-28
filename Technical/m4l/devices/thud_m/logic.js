// Slide decides how keys are shared out, and the display shows the finger. The rest is in builder/voices.js.
// Off: every key hits, and with Stop on Release its own release ends it, as on drum pads. On: one key at a time, picked by Priority, and back to a key that is still down.
var painted = -1e9, waits = false, late = new Task(again, this);
P.priority = P.priority || 0;   // read in builder/voices.js; the builder wants to see every control used here or in the sound
function changed(id, value) { if (id === "bind") { P.mode = value ? 1 : 0; send("mode", P.mode); } }
function struck() { look(true); }
function moved() { look(false); }
function again() { waits = false; look(false); }
/** The key that sounds and what its finger asks of Ring, Drive and Tone, -1 to 1 each. At most 30 times a second while fingers move, and once more after they stop. */
function look(blow) {
  var t = max.time;
  if (pitchOf[0] < 0) return;
  if (!blow && t - painted < 33) { if (!waits) { waits = true; late.schedule(34); } return; }
  painted = t; show("finger", pitchOf[0], told_[1][0], told_[2][0], told_[3][0]);
}
