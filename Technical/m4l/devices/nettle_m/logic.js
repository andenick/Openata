// What the display shows of the finger, and how hard a note of no length was struck. Which key sounds is decided in builder/voices.js, by the control
// priority; the voice decides with Slide By whether a new key slides.
var painted = -1e9, waits = false, late = new Task(again, this), knocked = -1;
function struck() { knock(); look(true); }
function moved() { knock(); look(false); }
function again() { waits = false; look(false); }
function notifydeleted() { late.cancel(); }
/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */
function knock() { if (stateOf[0] === 1 && velocityOf[0] !== knocked) { knocked = velocityOf[0]; outlet(0, "target", 1); outlet(0, "param", "knock", knocked); } }
/** The key that sounds, or -1, and what its finger asks of every goal, -1 to 1 each, bend in semitones; then where finger, strip and wheel are. At most 30
    times a second while they move, and once more after they stop. */
function look(blow) {
  var t = max.time;
  if (!blow && t - painted < 33) { if (!waits) { waits = true; late.schedule(34); } return; }
  painted = t;
  show("finger", pitchOf[0], told_[1][0], told_[2][0], told_[3][0]);
  show("more", told_[0][0], told_[4][0], told_[5][0], 0);
  show("hand", pressOf[0], slideOf[0], Math.max(-1, Math.min(1, ownBend_[0] / WIDE)), chBend_[master_[channelOf[0]]]);
  show("wheel", wheel, 0, 0, 0);
}
