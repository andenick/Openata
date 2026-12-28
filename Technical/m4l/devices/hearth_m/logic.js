// How hard each note was struck, and what the display shows of the fingers. Voices, pedals, chords and presets are in builder/voices.js.
var painted = -1e9, waits = false, late = new Task(again, this), latest = -1, knocks = list_(VOICES, 0);
// For each voice two messages of four numbers: key and bend, Bright and Violin; then Level, Beat and Shake.
var NAME_ = [], MORE_ = [], seenKey = list_(VOICES, 0), seen = [], n_;
for (n_ = 0; n_ < VOICES; n_++) { NAME_.push("v" + n_); MORE_.push("w" + n_); }
for (n_ = 0; n_ < 6; n_++) seen.push(reals_(VOICES));                                // as told_ of voices.js: bend, bright, upper, swell, beat, shake

function struck(voice) { knock(); if (voice >= 0) latest = voice; look(true); }
function moved() { knock(); look(false); }
function again() { waits = false; look(true); }
function notifydeleted() { late.cancel(); }
/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */
function knock() {
  for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1 && knocks[i] !== velocityOf[i]) { knocks[i] = velocityOf[i]; outlet(0, "target", i + 1); outlet(0, "param", "knock", knocks[i]); }
}
/** Shows every sounding note with all that its finger does, at most 30 times a second while fingers move. key: pitch + 1, below 0 if only a pedal holds
    the note, 0 let go. Then how many notes sound, what all of them ask of Swirl, and which voice is the newest. */
function look(blow) {
  var t = max.time, i, g, n = 0, key, first, second;
  if (!blow && !(t - painted >= 33)) { if (!waits) { waits = true; late.schedule(33); } return; }     // the last move of a finger is shown too
  painted = t;
  for (i = 0; i < VOICES; i++) {
    key = stateOf[i] === 1 ? pitchOf[i] + 1 : stateOf[i] ? -pitchOf[i] - 1 : 0; first = second = key !== seenKey[i]; seenKey[i] = key;
    if (!key) { if (first) show(NAME_[i], 0, 0, 0, 0); continue; }
    n++;
    for (g = 0; g < 6; g++) if (seen[g][i] !== told_[g][i]) { seen[g][i] = told_[g][i]; if (g < 3) first = true; else second = true; }
    if (first) show(NAME_[i], key, seen[0][i], seen[1][i], seen[2][i]);
    if (second) show(MORE_[i], seen[3][i], seen[4][i], seen[5][i], 0);
  }
  show("all", n, whole_[GOALS_.indexOf("swirl")], latest, 0);
}
