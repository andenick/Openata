// What the fingers do to the whole piano, and what the display shows. Voices, pedals and presets are in builder/voices.js.
var shaken = 0, painted = -1e9, latest = -1;
function struck(voice) { if (voice >= 0) latest = voice; shake(); look(true); }
function moved() { shake(); look(false); }
function changed(id) { if (id === "press_to" || id === "press_amt" || id === "slide_to" || id === "slide_amt") shake(); }
/** Tremolo is one for all keys, as on the originals, so the strongest finger decides. */
function shake() {
  var s = wheel, i;
  for (i = 0; i < VOICES; i++) if (stateOf[i] === 1) {
    if (P.press_to === 2) s = Math.max(s, pressOf[i] * Math.abs(P.press_amt) / 100);
    if (P.slide_to === 2) s = Math.max(s, slideOf[i] * Math.abs(P.slide_amt) / 100);
  }
  if (s !== shaken) { shaken = s; outlet(1, "shake", s); }
}
/** Shows the latest note, at most 30 times a second while fingers move. */
function look(blow) {
  var t = max.time;
  if (latest < 0 || (!blow && !(t - painted >= 33))) return;
  painted = t; show("note", pitchOf[latest], velocityOf[latest], pressOf[latest], slideOf[latest]);
}
/** How loud a held tine still is, in dB: Decay is its time to 60 dB down at C2, and higher keys ring shorter. */
function loud(voice) { return 17.37 * Math.log(velocityOf[voice] / 127) - 60 * (now() - timeOf[voice]) / P.decay * Math.pow(2, (pitchOf[voice] - 48) / 24); }
