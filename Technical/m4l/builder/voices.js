// Voices and fingers of an instrument that has play=Play(...) in device.py. Every note gets a voice, every finger reaches its own notes only,
// and every way to move a finger, the touch strip or a wheel can be led to a part of the sound. DEVICE_GUIDE.md, "Notes and fingers".
//
// The builder writes above this: P (controls), VOICES, VOICE, SHARED, BUS (which gen~ knows which name), PLAY, SOUND and PRESETS.
// The device may add: struck(voice) after a key went down, moved() after anything else that fingers and pedals do, changed(id, value), and
// loud(voice), a guess in dB of how loud a voice still is. Names that end in _ are private.
//
// With MPE a note has a channel of its own or shares one, and the first channel speaks for all notes (MPE specification RP-053, 2018; MIDI 1.0,
// 1996). Without it everything comes on one channel. Max runs this in its MIDI thread, so playing makes no new objects: all lists are made here.
// Outlets: 0 poly~, 1 gen~ behind it, 2 controls ("set" only), 3 display, 4 gen~ before it, 5 the pipe that holds strummed notes back.
inlets = 1; outlets = 6;
var PRESS = 0, SLIDE = 1, SIDE = 2, STRIP = 3, WHEEL = 4, LIFT = 5, SOURCE_ = ["press", "slide", "side", "strip", "wheel", "lift"];
var OFF = 0, PITCH = 1;                                                             // the first two goals of every menu; then come those of PLAY
var WIDE = 2;                                                                       // semitones left or right that count as a full move when they do not bend the pitch
var ready = false, awake = true, status_ = 0, first_ = -1, order_ = 0, mode_ = P.mode || 0, wheel = 0, pedal = false, middle_ = false, aimed_ = -1, low_ = 15, high_ = 0;

function list_(n, v) { var a = [], i; for (i = 0; i < n; i++) a.push(v); return a; }
function fill_(a, v) { for (var i = 0; i < a.length; i++) a[i] = v; }
function reals_(n) { var a = list_(n, 0.5); fill_(a, 0); return a; }                // begun with 0.5, so that the engine makes room for fractions at once
// One number for each voice. stateOf: 0 let go, 1 a finger holds it, 2 only a pedal holds it. The voices of a chord on one key share keyOf.
var stateOf = list_(VOICES, 0), pitchOf = list_(VOICES, -1), keyOf = list_(VOICES, -1), channelOf = list_(VOICES, 0), velocityOf = list_(VOICES, 0), timeOf = reals_(VOICES);
var orderOf = list_(VOICES, 0), caughtOf = list_(VOICES, 0), pressOf = reals_(VOICES), slideOf = reals_(VOICES);
var ownPress_ = reals_(VOICES), ownSlide_ = reals_(VOICES), ownBend_ = reals_(VOICES), landed_ = reals_(VOICES), lift_ = reals_(VOICES), off_ = reals_(VOICES);
// One for each channel (bend from -1 to 1, range in semitones), and pressure for each key of each channel.
var chPress_ = reals_(16), chSlide_ = reals_(16), chBend_ = reals_(16), range_ = reals_(16), master_ = list_(16, 0), rpn_ = list_(16, 16383), keyPress_ = reals_(2048);
// The keys that are down, oldest first.
var HELD_ = 128, held = 0, heldKey = list_(HELD_, 0), heldChannel = list_(HELD_, 0), heldVelocity = list_(HELD_, 0);
// Strummed notes that wait. live: 1 the key is down, 2 only the pedal keeps them.
var WAIT_ = 64, waits_ = 0, waitLive_ = list_(WAIT_, 0), waitMark_ = list_(WAIT_, 0), waitKey_ = list_(WAIT_, 0), waitChannel_ = list_(WAIT_, 0), waitPitch_ = list_(WAIT_, 0), waitVelocity_ = list_(WAIT_, 0);
var waitLanding_ = reals_(WAIT_), waitSlide_ = reals_(WAIT_), waitBend_ = reals_(WAIT_);
var CHORDS_ = PLAY.chords, group_ = list_(32, 0), played_ = list_(16, 0), plays_ = 0, kept_ = list_(16, 0), keeps_ = 1;
// What the voices were told last, one list for each name in SIGNAL_: the pitch bend, the goals, and what goes to them as it is.
var GOALS_ = PLAY.goals, SIGNAL_ = [PLAY.pitch].concat(GOALS_, PLAY.raw), told_ = [], i_;
var goal_ = list_(6, 0), gain_ = reals_(6), bent_ = reals_(6), now_ = reals_(6), sum_ = reals_(GOALS_.length + 1), whole_ = reals_(GOALS_.length + 1), lifts_ = false;
for (i_ = 0; i_ < SIGNAL_.length; i_++) told_.push(reals_(VOICES));
zone_(0, 15); route_();

// ---- MIDI
midi.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters
due.immediate = 1;
function midi(byte_) {
  var a;
  if (!(byte_ >= 0 && byte_ < 248)) return;                                          // clock and the like, or no byte at all
  if (byte_ >= 128) { status_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }
  if (!status_) return;
  if ((status_ & 240) === 192 || (status_ & 240) === 208) heard_(status_ & 240, status_ & 15, byte_, 0);
  else if (first_ < 0) first_ = byte_;
  else { a = first_; first_ = -1; heard_(status_ & 240, status_ & 15, a, byte_); }
}
function heard_(kind, c, a, b) {
  if (!awake) return;
  if (kind === 144 && b > 0) strike(c, a, b);
  else if (kind === 144 || kind === 128) letGo(c, a, kind === 128 ? b : 0);
  else if (kind === 160) { keyPress_[c * 128 + a] = b / 127; touch_(c, a); }
  else if (kind === 208) { chPress_[c] = a / 127; touch_(c, -1); }
  else if (kind === 224) { a += 128 * b - 8192; chBend_[c] = a > 0 ? a / 8191 : a / 8192; touch_(c, -1); }
  else if (kind === 176) control_(c, a, b);
}
function control_(c, n, v) {
  if (n === 1) { wheel = v / 127; all_(); }
  else if (n === 74) { chSlide_[c] = v / 127; touch_(c, -1); }
  else if (n === 64) sustain(v >= 64);
  else if (n === 66) sostenuto(v >= 64);
  else if (n === 101) rpn_[c] = v * 128 + rpn_[c] % 128;
  else if (n === 100) rpn_[c] = rpn_[c] - rpn_[c] % 128 + v;
  else if (n === 98 || n === 99) rpn_[c] = 16383;
  else if (n === 6 && rpn_[c] === 0) reach_(c, v);
  else if (n === 38 && rpn_[c] === 0) reach_(c, Math.floor(range_[c]) + Math.min(v, 99) / 100);
  else if (n === 6 && rpn_[c] === 6) { if (c === 0 || c === 15) { panic(); zone_(c, v); } }
  else if (n === 121) { rest_(); sustain(false); sostenuto(false); all_(); }
  else if (n === 120 || n >= 123) { if (master_[c] === c) panic(); else silence_(c); }
}
/** The MPE setting: channel 1 leads the n channels above it, channel 16 those below it. Until it comes, channel 1 leads all others. */
function zone_(c, n) {
  n = Math.min(n, 15);
  if (c === 0) { low_ = n; high_ = Math.max(0, Math.min(high_, 14 - n)); } else { high_ = n; low_ = Math.max(0, Math.min(low_, 14 - n)); }
  for (var i = 0; i < 16; i++) {
    master_[i] = i > 0 && i <= low_ ? 0 : i < 15 && i >= 15 - high_ ? 15 : i;
    range_[i] = master_[i] === i ? 2 : 48;
  }
}
/** How far a bend goes, in semitones. One finger's channel speaks for all fingers of its zone. */
function reach_(c, semitones) {
  for (var i = 0; i < 16; i++) if (i === c || (master_[c] !== c && master_[i] === master_[c] && master_[i] !== i)) range_[i] = semitones;
  for (i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i);
  all_();
}

// ---- notes
function now() { return max.time; }                                                  // ms
function strike(c, k, v) {
  var n, i = -1, j, p, step, before = stateOf[0] === 1;
  hold_(c, k, v); keyPress_[c * 128 + k] = 0;
  if (mode_) {
    j = chosen_(); if (j !== held - 1) return;                                       // another key goes first
    if (mode_ === 2 && before && held > 1) { i = 0; slide_(j); } else i = sound_(c, k, k, v, -1);
  } else {
    n = chord_(k); step = Math.abs(P.strum || 0);
    drop_(c, k, 0);
    for (j = 0; j < VOICES; j++) if (stateOf[j] === 1 && keyOf[j] === k && channelOf[j] === c && !within_(pitchOf[j], n)) end_(j);
    for (j = 0; j < n; j++) {
      p = group_[P.strum < 0 ? n - 1 - j : j];
      if (step * j < 1 || !wait_(c, k, p, v, step * j)) i = sound_(c, k, p, v, -1);
    }
    remember_();
  }
  whole_goals_();
  if (typeof struck === "function") struck(i);
}
function letGo(c, k, v) {
  var i, x = v > 0 ? Math.max(-1, (v - 64) / 63) : 0;                                // 64 is usual, and what keyboards without release velocity send
  unhold_(c, k);
  if (mode_) {
    if (stateOf[0] === 1 && keyOf[0] === k && channelOf[0] === c) { if (held) slide_(chosen_()); else leave_(0, x); }
  } else {
    drop_(c, k, pedal ? 2 : 0);
    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && keyOf[i] === k && channelOf[i] === c) leave_(i, x);
  }
  keyPress_[c * 128 + k] = 0;
  after_();
}
/** Starts a note on a voice of its own. First what the finger says, then the blow. slot is -1 unless the note waited for a strum. */
function sound_(c, k, p, v, slot) {
  var i = pick_(c, k, p);
  if (pitchOf[i] !== p) caughtOf[i] = 0;
  pitchOf[i] = p; keyOf[i] = k; channelOf[i] = c; velocityOf[i] = v; stateOf[i] = slot >= 0 ? waitLive_[slot] : 1; orderOf[i] = ++order_; timeOf[i] = now(); lift_[i] = off_[i] = 0;
  if (stateOf[i] === 2) { ownPress_[i] = 0; ownSlide_[i] = waitSlide_[slot]; ownBend_[i] = waitBend_[slot]; }
  else own_(i);
  landed_[i] = slot >= 0 ? waitLanding_[slot] : landing_(c);
  finger_(i);
  outlet(0, "target", i + 1); outlet(0, p, v);
  return i;
}
/** One voice alone: goes to another key that is down, without a new blow. */
function slide_(j) {
  var k = heldKey[j], other = pitchOf[0] !== k;
  keyOf[0] = pitchOf[0] = k; channelOf[0] = heldChannel[j]; stateOf[0] = 1; own_(0); landed_[0] = landing_(channelOf[0]); finger_(0);
  if (other) { caughtOf[0] = 0; outlet(0, "target", 1); outlet(0, "param", "pitch", k); }
}
/** The finger is off: a pedal may still hold the note. */
function leave_(i, x) { off_[i] = x; if (pedal || caughtOf[i]) { stateOf[i] = 2; finger_(i); } else end_(i); }
function end_(i) {
  if (lifts_) { lift_[i] = off_[i]; finger_(i); }
  stateOf[i] = 0; caughtOf[i] = 0; orderOf[i] = ++order_;
  outlet(0, "target", i + 1); outlet(0, pitchOf[i], 0);
}
/** The voice for a new note: where the same finger, a pedal or nobody holds this pitch; else the one let go longest ago; else the quietest that only the
    pedal holds; else the quietest. The lowest note goes last, because a bass that drops out is heard first. */
function pick_(c, k, p) {
  var i, s, best = -1, rank, least = 9, loudness, quiet = 0, lowHeld = 128, lowAll = 128;
  if (mode_) return 0;
  for (i = 0; i < VOICES; i++) {
    s = stateOf[i];
    if (pitchOf[i] === p) {
      if (s === 1 && keyOf[i] === k && channelOf[i] === c) return i;
      if (s !== 1 && (best < 0 || s > stateOf[best] || (s === stateOf[best] && orderOf[i] < orderOf[best]))) best = i;
    }
    if (s) { if (pitchOf[i] < lowAll) lowAll = pitchOf[i]; if (s === 1 && pitchOf[i] < lowHeld) lowHeld = pitchOf[i]; }
  }
  if (best >= 0) return best;
  for (i = 0; i < VOICES; i++) {
    s = stateOf[i]; rank = s === 0 ? 0 : pitchOf[i] === lowHeld || pitchOf[i] === lowAll ? 3 : s === 2 ? 1 : 2;
    if (rank > least) continue;
    loudness = s === 0 ? 0 : typeof loud === "function" ? loud(i) : loudness_(i);
    if (rank < least || loudness < quiet || (loudness === quiet && orderOf[i] < orderOf[best])) { best = i; least = rank; quiet = loudness; }
  }
  return best;
}
/** dB, from the blow and from how long a held note rings, Play(ring=seconds to 60 dB down). */
function loudness_(i) { return 17.37 * Math.log(velocityOf[i] / 127) - (PLAY.ring ? 0.06 * (now() - timeOf[i]) / PLAY.ring : 0); }

function hold_(c, k, v) {
  unhold_(c, k);
  if (held === HELD_) unhold_(heldChannel[0], heldKey[0]);
  heldKey[held] = k; heldChannel[held] = c; heldVelocity[held++] = v;
}
function unhold_(c, k) {
  var i, n = 0;
  for (i = 0; i < held; i++) if (heldKey[i] !== k || heldChannel[i] !== c) { heldKey[n] = heldKey[i]; heldChannel[n] = heldChannel[i]; heldVelocity[n++] = heldVelocity[i]; }
  held = n;
}
/** Which of the keys that are down sounds when there is one voice: the last (0), the lowest (1) or the highest (2). */
function chosen_() {
  var i, best = held - 1;
  if (P.priority) for (i = held - 2; i >= 0; i--) if (P.priority === 1 ? heldKey[i] < heldKey[best] : heldKey[i] > heldKey[best]) best = i;
  return best;
}

// ---- pedals and the end of everything
function sustain(on) {
  var i; pedal = on; if (on) return;
  for (i = 0; i < WAIT_; i++) if (waitLive_[i] === 2) waitLive_[i] = 0;
  release_();
}
/** Holds the notes that are down when it is pressed, and no later ones. */
function sostenuto(on) {
  if (on === middle_) return;
  middle_ = on; for (var i = 0; i < VOICES; i++) caughtOf[i] = on && stateOf[i] === 1 ? 1 : 0;
  if (!on) release_();
}
function release_() { for (var i = 0; i < VOICES; i++) if (stateOf[i] === 2 && !pedal && !caughtOf[i]) end_(i); after_(); }
function silence_(c) {
  var i;
  for (i = held - 1; i >= 0; i--) if (heldChannel[i] === c) letGo(c, heldKey[i], 0);
  for (i = 0; i < VOICES; i++) if (stateOf[i] && channelOf[i] === c) end_(i);
  for (i = 0; i < WAIT_; i++) if (waitChannel_[i] === c) waitLive_[i] = 0;
  after_();
}
/** Lets go of everything and forgets every finger and pedal. */
function panic() { pedal = middle_ = false; finish_(); rest_(); after_(); }
function finish_() { var i; held = 0; fill_(waitLive_, 0); for (i = 0; i < VOICES; i++) if (stateOf[i]) end_(i); }
function rest_() { wheel = 0; fill_(chPress_, 0); fill_(chSlide_, 0); fill_(chBend_, 0); fill_(keyPress_, 0); for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i); }
// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.
function power(on) { on = !!on; if (on === awake) return; awake = on; status_ = 0; first_ = -1; panic(); }

// ---- fingers
/** Reads what the finger of a note does from its channel. A note on the channel that speaks for all has no channel of its own. */
function own_(i) { var c = channelOf[i], alone = master_[c] !== c; ownPress_[i] = alone ? chPress_[c] : 0; ownSlide_[i] = alone ? chSlide_[c] : 0; ownBend_[i] = alone ? chBend_[c] * range_[c] : 0; }
function landing_(c) { return PLAY.landing ? Math.max(chSlide_[c], chSlide_[master_[c]]) : 0; }
/** A finger moved: k is its key, or -1 for all notes of the channel. The channel that speaks for all also reaches notes that only a pedal holds. */
function touch_(c, k) {
  for (var i = 0, all = master_[c] === c; i < VOICES; i++) {
    if (!stateOf[i]) continue;
    if (k >= 0) { if (stateOf[i] !== 1 || keyOf[i] !== k || channelOf[i] !== c) continue; }
    else if (all) { if (master_[channelOf[i]] !== c) continue; }
    else if (stateOf[i] === 1 && channelOf[i] === c) own_(i); else continue;
    finger_(i);
  }
  after_();
}
function all_() { for (var i = 0; i < VOICES; i++) if (stateOf[i]) finger_(i); after_(); }
function after_() { whole_goals_(); if (typeof moved === "function") moved(); }
/** Works out what one voice must hear now, and tells it what has changed. */
function finger_(i) {
  var c = channelOf[i], m = master_[c], g, s, x, bend = 0;
  aimed_ = -1;
  now_[PRESS] = pressOf[i] = stateOf[i] === 1 ? Math.max(keyPress_[c * 128 + keyOf[i]], ownPress_[i], chPress_[m]) : 0;
  now_[SLIDE] = slideOf[i] = Math.max(ownSlide_[i], chSlide_[m]) - landed_[i];
  now_[SIDE] = ownBend_[i]; now_[STRIP] = chBend_[m]; now_[WHEEL] = wheel; now_[LIFT] = lift_[i];
  for (g = 0; g < GOALS_.length; g++) sum_[g] = 0;
  for (s = 0; s < 6; s++) {
    g = goal_[s];
    if (g > PITCH) sum_[g - 2] += shaped_(s);
    else if (g === PITCH) bend += s === SIDE ? now_[SIDE] * gain_[SIDE] : s === STRIP ? now_[STRIP] * range_[m] * gain_[STRIP] : 12 * shaped_(s);
  }
  tell_(0, i, bend);
  for (g = 0; g < GOALS_.length; g++) { x = Math.max(-1, Math.min(1, sum_[g])); if (PLAY.all[g]) told_[g + 1][i] = x; else tell_(g + 1, i, x); }
  for (s = 0; s < PLAY.raw.length; s++) tell_(GOALS_.length + 1 + s, i, now_[PLAY.sources[s]]);
}
/** One source, from -1 to 1, after its curve and amount. */
function shaped_(s) {
  var x = now_[s];
  if (s === SIDE) x = Math.max(-1, Math.min(1, x / WIDE));
  if (bent_[s] !== 1) x = x < 0 ? -Math.pow(-x, bent_[s]) : Math.pow(x, bent_[s]);
  return x * gain_[s];
}
function tell_(n, i, value) {
  if (told_[n][i] === value) return;
  told_[n][i] = value;
  if (aimed_ !== i) { aimed_ = i; outlet(0, "target", i + 1); }
  outlet(0, "param", SIGNAL_[n], value);
}
/** Goals that all notes share, such as one tremolo for the whole instrument: the strongest finger decides. */
function whole_goals_() {
  var g, i, x, s;
  for (g = 0; g < GOALS_.length; g++) {
    if (!PLAY.all[g]) continue;
    now_[STRIP] = chBend_[0] || (high_ ? chBend_[15] : 0); now_[WHEEL] = wheel; x = 0;    // these two work without a note as well
    for (s = STRIP; s <= WHEEL; s++) if (goal_[s] === g + 2) x += shaped_(s);
    x = Math.max(-1, Math.min(1, x));
    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && Math.abs(told_[g + 1][i]) > Math.abs(x)) x = told_[g + 1][i];
    if (x !== whole_[g]) { whole_[g] = x; if (BUS[GOALS_[g]]) outlet(1, GOALS_[g], x); if (SHARED[GOALS_[g]]) outlet(4, GOALS_[g], x); }
  }
}
/** Reads where each source goes. What has no control of its own stays as device.py says. */
function route_() {
  for (var s = 0; s < 6; s++) {
    goal_[s] = PLAY.menu[s] ? P[SOURCE_[s] + "_to"] : PLAY.to[s];
    gain_[s] = (PLAY.menu[s] ? P[SOURCE_[s] + "_amt"] : PLAY.amount[s]) / 100;
    bent_[s] = Math.pow(4, (PLAY.bends[s] ? P[SOURCE_[s] + "_curve"] : PLAY.curve[s]) / 100);
  }
  lifts_ = goal_[LIFT] !== OFF || PLAY.sources.indexOf(LIFT) >= 0;
}

// ---- one key, many notes
/** Fills group_ with the notes of a key, lowest first, and says how many. */
function chord_(k) {
  var last = !PLAY.stores || P.chord === CHORDS_.length, shape = last ? kept_ : CHORDS_[P.chord], many = last ? keeps_ : shape.length, n = 0, i, j, p;
  for (i = 0; i < many; i++) {
    p = k + shape[i] + (i && P.spread ? 12 * (i % 2 + (P.spread === 2 ? 1 : 0)) : 0);
    if (p > 127 || within_(p, n)) continue;
    for (j = n++; j > 0 && group_[j - 1] > p; j--) group_[j] = group_[j - 1];
    group_[j] = p;
  }
  return n;
}
function within_(p, n) { for (var i = 0; i < n; i++) if (group_[i] === p) return true; return false; }
/** Remembers the last two or more keys that were down together, as steps above the lowest. "Last Held" plays them. */
function remember_() {
  var i, j, x, low = 128;
  if (!PLAY.stores || held < 2 || P.chord === CHORDS_.length) return;
  for (i = 0; i < held; i++) if (heldKey[i] < low) low = heldKey[i];
  plays_ = 0;
  for (i = 0; i < held && plays_ < 16; i++) {
    x = heldKey[i] - low;
    for (j = 0; j < plays_ && played_[j] !== x; j++);
    if (j < plays_) continue;
    for (j = plays_++; j > 0 && played_[j - 1] > x; j--) played_[j] = played_[j - 1];
    played_[j] = x;
  }
}
function capture_() { if (!plays_) return; for (var i = 0; i < plays_; i++) kept_[i] = played_[i]; keeps_ = plays_; notifyclients(); }
function wait_(c, k, p, v, ms) {
  for (var i = 0; i < WAIT_; i++) if (!waitLive_[i]) {
    waitLive_[i] = 1; waitMark_[i] = waits_ * WAIT_ + i; waitKey_[i] = k; waitChannel_[i] = c; waitPitch_[i] = p; waitVelocity_[i] = v;
    waitLanding_[i] = landing_(c);
    waits_ = (waits_ + 1) % 1000000; outlet(5, waitMark_[i], ms); return true;
  }
  return false;
}
/** A strummed note comes back from the pipe. */
function due(mark) {
  var i = mark % WAIT_;
  if (!waitLive_[i] || waitMark_[i] !== mark) return;
  sound_(waitChannel_[i], waitKey_[i], waitPitch_[i], waitVelocity_[i], i);
  waitLive_[i] = 0;
  after_();
}
/** Once the finger lifts its channel may be reused. Freeze just its part, so the strip and wheel keep working. */
function drop_(c, k, live) {
  for (var i = 0; i < WAIT_; i++) if (waitLive_[i] && waitKey_[i] === k && waitChannel_[i] === c) {
    if (live === 2 && waitLive_[i] === 1) {
      waitSlide_[i] = master_[c] === c ? 0 : chSlide_[c];
      waitBend_[i] = master_[c] === c ? 0 : chBend_[c] * range_[c];
    }
    waitLive_[i] = live;
  }
}
// Live keeps the captured chord in the Set.
function getvalueof() { return kept_.slice(0, keeps_); }
function setvalueof() {
  var a = arrayfromargs(arguments), i;
  if (a.length === 1 && typeof a[0] === "object") a = a[0];
  if (!(a.length > 0 && a.length <= 16) || a[0] !== 0) return;
  for (i = 0; i < a.length; i++) if (!(a[i] >= 0 && a[i] < 128)) return;
  for (i = 0; i < a.length; i++) kept_[i] = a[i]; keeps_ = a.length;
}

// ---- controls and presets
var chosen = {};
for (i_ in PRESETS) chosen[i_] = 0;
function param(id, value) {
  var was = P[id]; P[id] = value;
  if (id in PRESETS) recall_(id, value); else send(id, value);
  if (id === "chord" && PLAY.stores && ready && value === CHORDS_.length && was !== value) capture_();
}
/** The script alone speaks to poly~, because poly~ is told first which voice is meant, and two senders would get mixed up. */
function send(id, value) {
  if (VOICE[id]) { outlet(0, "target", 0); outlet(0, "param", id, value); }
  if (BUS[id]) outlet(1, id, value);
  if (SHARED[id]) outlet(4, id, value);
  if (PLAY.route[id]) { route_(); all_(); }
  if (id === "mode" && value !== mode_) { finish_(); mode_ = value; after_(); }
  if (typeof changed === "function") changed(id, value);
}
function show(name, a, b, c, d) { outlet(3, "show", name, a, b, c, d); }              // four numbers for the display
/** Turning one of the preset menus sets every other control of the sound. Live also sends the menus when a Set opens; those must leave the sound as
    it was saved, so nothing happens before the device is ready, and nothing if the menu stands where it stood. */
function recall_(menu, value) {
  var was = chosen[menu], id, i, sound;
  chosen[menu] = value;
  if (!ready || value === was || !value) return;
  sound = PRESETS[menu][value - 1];
  for (id in PRESETS) if (id !== menu && chosen[id]) { chosen[id] = P[id] = 0; outlet(2, id, 0); outlet(3, "param", id, 0); }
  for (i = 0; i < SOUND.length; i++) { id = SOUND[i]; P[id] = sound[i]; outlet(2, id, sound[i]); outlet(3, "param", id, sound[i]); send(id, sound[i]); }
}
// live.thisdevice: the controls have sent their stored values. Send them once more, in case the sound was not there yet.
function bang() { var id; for (id in P) if (!(id in PRESETS)) send(id, P[id]); ready = true; }
