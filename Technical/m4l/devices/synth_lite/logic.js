// What the display shows of notes and fingers, when the shared LFO begins again, and which note is the quietest. Voices, fingers, chords, pedals and
// presets are in builder/voices.js.
var NOTE_ = [], TONE_ = [], knocks = list_(VOICES, 0);
for (i_ = 0; i_ < VOICES; i_++) { NOTE_.push("v" + i_); TONE_.push("c" + i_); }
var bendOf = told_[0], brightOf = told_[1], swellOf = told_[2], shakeOf = told_[3], peakOf = told_[4], phrase = 0, painted = -1e9;     // as voices.js last told each voice
var others = ["swell", "apart", "thin", "bite", "ring"]; for (i_ = 0; i_ < others.length; i_++) others[i_] = told_[GOALS_.indexOf(others[i_]) + 1];
var later = new Task(catchUp, this), late = false;               // shows where fingers have come to rest
var seenKey = reals_(VOICES), seenBend = reals_(VOICES), seenPress = reals_(VOICES), seenSlide = reals_(VOICES), seenBright = reals_(VOICES), seenPeak = reals_(VOICES), seenShake = reals_(VOICES), seenRest = reals_(VOICES);
function catchUp() { late = false; moved(); }
function notifydeleted() { later.cancel(); }
function struck() { if (held === 1) { phrase = phrase % 1000000 + 1; outlet(4, "again", phrase); } moved(); }
/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */
function knock() {
  for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1 && knocks[i] !== velocityOf[i]) { knocks[i] = velocityOf[i]; outlet(0, "target", i + 1); outlet(0, "param", "knock", knocks[i]); }
}
/** Notes that begin or end are shown at once, moving fingers at most 30 times a second. key: pitch + 1, behind the point the velocity / 128, below 0 if
    only a pedal holds the note, 0 let go. Then Bright, Reson, Shake, and the strongest of the other goals. */
function moved() {
  var t = now(), soon = t - painted >= 33, i, g, key, move, tone, most;
  knock();
  if (soon) painted = t;
  for (i = 0; i < VOICES; i++) {
    key = stateOf[i] ? (pitchOf[i] + 1 + velocityOf[i] / 128) * (stateOf[i] === 1 ? 1 : -1) : 0;
    move = key !== 0 && (bendOf[i] !== seenBend[i] || pressOf[i] !== seenPress[i] || slideOf[i] !== seenSlide[i]);
    for (most = g = 0; g < others.length; g++) most = Math.max(most, Math.abs(others[g][i]));
    tone = key !== 0 && (brightOf[i] !== seenBright[i] || peakOf[i] !== seenPeak[i] || shakeOf[i] !== seenShake[i] || most !== seenRest[i]);
    if (key === seenKey[i] && !soon) {
      if ((move || tone) && !late) { late = true; later.schedule(34); }
      continue;
    }
    if (move || key !== seenKey[i])
      show(NOTE_[i], seenKey[i] = key, seenBend[i] = bendOf[i], seenPress[i] = pressOf[i], seenSlide[i] = slideOf[i]);
    if (tone) show(TONE_[i], seenBright[i] = brightOf[i], seenPeak[i] = peakOf[i], seenShake[i] = shakeOf[i], seenRest[i] = most);
  }
}
/** How loud a held note still is, in dB: it falls by 60 dB in the time of Decay, down to Sustain. What Rest Level and the finger make of it counts too. */
function loud(voice) {
  var fall = 60 * Math.max(0, now() - timeOf[voice] - P.attack) / P.decay, floor = P.sustain > 0 ? -8.686 * Math.log(P.sustain / 100) : 80;
  return 0.01 * P.touch * 17.37 * Math.log(velocityOf[voice] / 127) - Math.min(fall, floor) + 8.686 * Math.log(Math.max(0.01, Math.min(2, P.rest / 100 + swellOf[voice])));
}
