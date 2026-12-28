// Hold, the paths of Drift, and what the display shows. Voices, pedals, fingers and presets are in builder/voices.js.
//
// Hold keeps every note after its key is up, and the wheel and the strip still reach it. The first key of a new grip ends the old notes, unless the
// sustain pedal is down: then the new ones are added. To each voice "stay" says whether Hold may keep it. "place" is its path of Drift, so that no two
// keys drift alike; a lone note always takes the first one.
var painted = -1e9, waits = false, late = new Task(again, this), latest = -1, stays = list_(VOICES, 1), kept = list_(VOICES, 0), places = list_(VOICES, 0), knocks = list_(VOICES, 0);
// For the display each voice has two messages of four numbers: key, bend, Cross and Tone; then Feed, Level, Drift and Detune.
var NAME_ = [], MORE_ = [], seenKey = list_(VOICES, 0), seen = [];
for (n_ = 0; n_ < VOICES; n_++) { NAME_.push("v" + n_); MORE_.push("w" + n_); }
for (n_ = 0; n_ < 7; n_++) seen.push(reals_(VOICES));                                // as told_ of voices.js: bend, snarl, bright, feed, swell, roam, loose
// Hold belongs to the player, as chords do: a preset leaves it as it is, so that a drone sounds on while you go through the presets.
i_ = SOUND.indexOf("hold"); SOUND.splice(i_, 1);
for (var menu_ in PRESETS) for (var n_ = 0; n_ < PRESETS[menu_].length; n_++) PRESETS[menu_][n_].splice(i_, 1);

function struck(voice) {
  var i, n = 0, j;
  knock();
  if (voice >= 0) {
    latest = voice; stay_(voice, 1); kept[voice] = 0;
    if (P.hold && held === 1 && !pedal) for (i = 0; i < VOICES; i++) if (i !== voice && kept[i]) drop(i);
    for (j = 0; j < VOICES; j++) if (j !== voice && stateOf[j] && places[j] === n) { n++; j = -1; }
    if (places[voice] !== n) { places[voice] = n; outlet(0, "target", voice + 1); outlet(0, "param", "place", n); }
  }
  keep_(); look(true);
}
function again() { waits = false; look(true); }
function moved() { knock(); keep_(); look(false); }
function notifydeleted() { late.cancel(); }
function changed(id, value) { if (id !== "hold") return; if (value) keep_(); else for (var i = 0; i < VOICES; i++) if (kept[i]) drop(i); else if (stateOf[i] === 1 && !middle_) caughtOf[i] = 0; }
/** With Hold on every note counts as caught by a pedal. A voice whose key is up is told so, and holds itself. */
function keep_() {
  for (var i = 0; i < VOICES; i++) {
    if (stateOf[i] !== 2) kept[i] = 0;                                               // a finger is on it again
    if (!stateOf[i]) stay_(i, 0);                                                    // or everything was switched off, with the keys still down perhaps
    if (!P.hold || !stateOf[i]) continue;
    caughtOf[i] = 1;
    if (stateOf[i] === 2 && !kept[i]) { kept[i] = 1; outlet(0, "target", i + 1); outlet(0, pitchOf[i], 0); }
  }
}
function drop(i) { kept[i] = 0; stay_(i, 0); if (stateOf[i] === 2) end_(i); }
function stay_(i, on) { if (stays[i] === on) return; stays[i] = on; outlet(0, "target", i + 1); outlet(0, "param", "stay", on); }
/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */
function knock() {
  for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1 && knocks[i] !== velocityOf[i]) { knocks[i] = velocityOf[i]; outlet(0, "target", i + 1); outlet(0, "param", "knock", knocks[i]); }
}
/** Shows every sounding note with all that its finger does, at most 30 times a second while fingers move. key: pitch + 1, below 0 if only Hold or a pedal
    holds the note, 0 let go. Then how many notes sound, and which voice is the newest. */
function look(blow) {
  var t = max.time, i, g, n = 0, key, first, second;
  if (!blow && !(t - painted >= 33)) { if (!waits) { waits = true; late.schedule(33); } return; }     // the last move of a finger is shown too
  painted = t;
  for (i = 0; i < VOICES; i++) {
    key = stateOf[i] === 1 ? pitchOf[i] + 1 : stateOf[i] ? -pitchOf[i] - 1 : 0; first = second = key !== seenKey[i]; seenKey[i] = key;
    if (!key) { if (first) show(NAME_[i], 0, 0, 0, 0); continue; }
    n++;
    for (g = 0; g < 7; g++) if (seen[g][i] !== told_[g][i]) { seen[g][i] = told_[g][i]; if (g < 3) first = true; else second = true; }
    if (first) show(NAME_[i], key, seen[0][i], seen[1][i], seen[2][i]);
    if (second) show(MORE_[i], seen[3][i], seen[4][i], seen[5][i], seen[6][i]);
  }
  show("all", n, latest, 0, 0);
}
