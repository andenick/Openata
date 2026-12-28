{
	"patcher": {
		"fileversion": 1,
		"appversion": {
			"major": 9,
			"minor": 1,
			"revision": 5,
			"architecture": "x64",
			"modernui": 1
		},
		"classnamespace": "box",
		"rect": [
			100,
			100,
			1500,
			800
		],
		"openrect": [
			0,
			0,
			1138,
			169
		],
		"openrectmode": 0,
		"bglocked": 0,
		"openinpresentation": 1,
		"default_fontsize": 10,
		"default_fontface": 0,
		"default_fontname": "Ableton Sans Medium",
		"gridonopen": 1,
		"gridsize": [
			8,
			8
		],
		"gridsnaponopen": 1,
		"boxanimatetime": 500,
		"devicewidth": 1138,
		"integercoordinates": 1,
		"description": "A 1970s string machine: three organ-like registers from one divider, blurred by a three-phase ensemble. Press a held pad to open that note, move the finger up to bring in its violins and down for the cellos. Live has no string machine: its Chorus-Ensemble brings the blur, not the registers or the locked octaves.",
		"digest": "A 1970s string machine: three organ-like registers from one divider, blurred by a three-phase ensemble. Press a held pad to open that note, move the finger up to bring in its violins and down for the cellos. Live has no string machine: its Chorus-Ensemble brings the blur, not the registers or the locked octaves.",
		"tags": "Common Tone Synth",
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						10,
						700,
						20
					],
					"text": "Openata String Machine Lite, Common Tone. A 1970s string machine: three organ-like registers from one divider, blurred by a three-phase ensemble. Press a held pad to open that note, move the finger up to bring in its violins and down for the cellos. Live has no string machine: its Chorus-Ensemble brings the blur, not the registers or the locked octaves. MIT OR Apache-2.0."
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"bang",
						"int",
						"int"
					],
					"patching_rect": [
						20,
						40,
						117,
						22
					],
					"text": "live.thisdevice"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						160,
						40,
						82,
						22
					],
					"text": "live.banks"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "v8ui",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						700,
						200,
						100
					],
					"border": 0,
					"filename": "ct-hearth_m-display-7cb791d9.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-hearth_m-display-7cb791d9.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						216,
						157
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						475,
						96,
						22
					],
					"text": "prepend midi"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 6,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						20,
						510,
						420,
						120
					],
					"code": "// Openata String Machine Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"electronic\":0,\"hiphop\":0,\"ambient\":0,\"songs\":0,\"bands\":0,\"stops\":45,\"tone\":2200,\"attack\":90,\"fall\":1400,\"depth\":60,\"speed\":0.6,\"phaser\":25,\"age\":30,\"touch\":40,\"rest\":100,\"width\":80,\"level\":0,\"press_to\":2,\"press_amt\":75,\"press_curve\":0,\"slide_to\":3,\"slide_amt\":60,\"slide_curve\":0,\"side_to\":1,\"side_amt\":100,\"strip_to\":1,\"strip_amt\":100,\"wheel_to\":7,\"wheel_amt\":100,\"chord\":0,\"spread\":0,\"strum\":0,\"mode\":0,\"priority\":0};\nvar VOICE = {\"stops\":1,\"tone\":1,\"attack\":1,\"fall\":1,\"age\":1,\"touch\":1,\"rest\":1,\"bright\":1,\"upper\":1,\"swell\":1,\"beat\":1,\"shake\":1,\"pitch\":1}, SHARED = {}, BUS = {\"depth\":1,\"speed\":1,\"phaser\":1,\"width\":1,\"level\":1,\"swirl\":1}, VOICES = 24;\nvar PLAY = {\"goals\":[\"bright\",\"upper\",\"swell\",\"beat\",\"shake\",\"swirl\"],\"all\":[0,0,0,0,0,1],\"pitch\":\"bend\",\"raw\":[],\"sources\":[],\"menu\":[1,1,1,1,1,0],\"bends\":[1,1,0,0,0,0],\"to\":[2,3,1,1,7,0],\"amount\":[75,60,100,100,100,0],\"curve\":[0,0,0,0,0,0],\"route\":{\"press_to\":1,\"press_amt\":1,\"press_curve\":1,\"slide_to\":1,\"slide_amt\":1,\"slide_curve\":1,\"side_to\":1,\"side_amt\":1,\"strip_to\":1,\"strip_amt\":1,\"wheel_to\":1,\"wheel_amt\":1},\"landing\":1,\"ring\":0,\"stores\":1,\"chords\":[[0],[0,12],[0,7],[0,7,12],[0,4,7],[0,3,7],[0,2,7],[0,5,7],[0,3,6],[0,4,8],[0,4,7,9],[0,3,7,9],[0,4,7,11],[0,3,7,10],[0,4,7,10],[0,4,7,11,14],[0,3,7,10,14],[0,4,7,10,14]]};\nvar SOUND = [\"stops\",\"tone\",\"attack\",\"fall\",\"depth\",\"speed\",\"phaser\",\"age\",\"touch\",\"rest\",\"width\",\"level\",\"press_to\",\"press_amt\",\"press_curve\",\"slide_to\",\"slide_amt\",\"slide_curve\",\"side_to\",\"side_amt\",\"strip_to\",\"strip_amt\",\"wheel_to\",\"wheel_amt\"], PRESETS = {\"electronic\":[[55,1500,25,380,75,0.9,10,45,20,100,80,-1,2,90,0,3,60,0,1,100,1,100,7,100],[66,4200,3,220,60,1.6,80,20,60,100,80,-1.5,2,100,0,3,60,0,1,100,1,100,7,100],[20,950,60,900,80,0.4,100,40,40,100,80,-1,2,100,0,3,60,0,1,100,1,100,7,100],[45,6500,2,70,0,0.6,0,0,0,100,0,-3,5,100,0,3,60,0,1,100,1,100,7,60],[30,2600,12,500,45,0.3,100,25,40,100,80,-2,2,75,0,3,60,0,1,100,1,100,7,100]],\"hiphop\":[[45,1500,10,350,60,0.7,20,100,70,100,45,2.5,2,75,0,3,60,0,1,100,1,100,7,100],[19,800,35,260,60,0.5,10,50,60,100,80,0,2,75,0,3,80,0,1,100,1,100,7,100],[82,4500,40,450,80,0.9,0,60,40,100,80,-2.5,2,80,0,3,60,0,1,100,1,100,7,100],[35,1900,160,1200,100,0.35,70,80,40,100,80,-0.5,2,75,0,3,60,0,1,100,1,100,7,100],[30,4200,30,500,45,0.7,0,80,40,30,80,-2,4,100,0,2,80,0,1,100,1,100,7,100]],\"ambient\":[[82,4000,1500,5500,70,0.25,30,35,20,100,80,-2,2,80,0,3,60,0,1,100,1,100,7,100],[19,420,1200,6000,90,0.18,50,40,20,100,80,1,2,80,0,3,60,0,1,100,1,100,7,100],[50,2200,900,9000,100,0.22,40,60,30,100,80,-0.5,2,75,0,3,60,0,1,100,1,100,7,100],[75,1400,250,2200,85,0.45,40,45,40,30,80,1.5,4,100,30,2,90,0,1,100,1,100,7,100],[30,2400,700,4000,85,1.4,90,55,40,100,80,-1.5,2,75,0,3,60,0,1,100,1,100,7,-100]],\"songs\":[[70,3000,110,900,85,0.4,10,20,50,100,80,-2,2,75,0,3,60,0,1,100,1,100,7,100],[25,1300,220,1500,55,0.45,15,30,50,100,80,-1,2,60,0,3,60,0,1,100,1,100,7,100],[64,2000,60,600,32,0.7,0,70,70,100,25,1,2,75,0,3,60,0,1,100,1,100,7,100],[36,3400,320,2200,85,0.55,25,25,30,100,80,-1,2,75,0,3,60,0,1,100,1,100,7,100],[34,1100,25,300,12,0.8,0,15,40,100,80,-1,5,70,0,3,60,0,1,100,1,100,7,100]],\"bands\":[[37,4800,40,450,50,0.75,75,5,20,100,80,-2,2,75,0,3,60,0,1,100,1,100,7,100],[54,2900,50,700,60,0.5,85,40,30,100,80,-1,2,75,0,3,60,0,1,100,1,100,7,100],[78,9000,2,90,22,1.8,0,10,10,100,80,-3,5,100,0,3,60,0,1,100,1,100,7,100],[80,3200,15,350,75,0.8,70,30,30,100,80,-2,2,90,0,3,60,0,1,100,1,100,7,100],[55,2700,20,400,100,1.9,40,100,20,100,80,-0.5,2,75,0,3,60,0,1,100,1,100,7,100]]};\n// Voices and fingers of an instrument that has play=Play(...) in device.py. Every note gets a voice, every finger reaches its own notes only,\n// and every way to move a finger, the touch strip or a wheel can be led to a part of the sound. DEVICE_GUIDE.md, \"Notes and fingers\".\n//\n// The builder writes above this: P (controls), VOICES, VOICE, SHARED, BUS (which gen~ knows which name), PLAY, SOUND and PRESETS.\n// The device may add: struck(voice) after a key went down, moved() after anything else that fingers and pedals do, changed(id, value), and\n// loud(voice), a guess in dB of how loud a voice still is. Names that end in _ are private.\n//\n// With MPE a note has a channel of its own or shares one, and the first channel speaks for all notes (MPE specification RP-053, 2018; MIDI 1.0,\n// 1996). Without it everything comes on one channel. Max runs this in its MIDI thread, so playing makes no new objects: all lists are made here.\n// Outlets: 0 poly~, 1 gen~ behind it, 2 controls (\"set\" only), 3 display, 4 gen~ before it, 5 the pipe that holds strummed notes back.\ninlets = 1; outlets = 6;\nvar PRESS = 0, SLIDE = 1, SIDE = 2, STRIP = 3, WHEEL = 4, LIFT = 5, SOURCE_ = [\"press\", \"slide\", \"side\", \"strip\", \"wheel\", \"lift\"];\nvar OFF = 0, PITCH = 1;                                                             // the first two goals of every menu; then come those of PLAY\nvar WIDE = 2;                                                                       // semitones left or right that count as a full move when they do not bend the pitch\nvar ready = false, awake = true, status_ = 0, first_ = -1, order_ = 0, mode_ = P.mode || 0, wheel = 0, pedal = false, middle_ = false, aimed_ = -1, low_ = 15, high_ = 0;\n\nfunction list_(n, v) { var a = [], i; for (i = 0; i < n; i++) a.push(v); return a; }\nfunction fill_(a, v) { for (var i = 0; i < a.length; i++) a[i] = v; }\nfunction reals_(n) { var a = list_(n, 0.5); fill_(a, 0); return a; }                // begun with 0.5, so that the engine makes room for fractions at once\n// One number for each voice. stateOf: 0 let go, 1 a finger holds it, 2 only a pedal holds it. The voices of a chord on one key share keyOf.\nvar stateOf = list_(VOICES, 0), pitchOf = list_(VOICES, -1), keyOf = list_(VOICES, -1), channelOf = list_(VOICES, 0), velocityOf = list_(VOICES, 0), timeOf = reals_(VOICES);\nvar orderOf = list_(VOICES, 0), caughtOf = list_(VOICES, 0), pressOf = reals_(VOICES), slideOf = reals_(VOICES);\nvar ownPress_ = reals_(VOICES), ownSlide_ = reals_(VOICES), ownBend_ = reals_(VOICES), landed_ = reals_(VOICES), lift_ = reals_(VOICES), off_ = reals_(VOICES);\n// One for each channel (bend from -1 to 1, range in semitones), and pressure for each key of each channel.\nvar chPress_ = reals_(16), chSlide_ = reals_(16), chBend_ = reals_(16), range_ = reals_(16), master_ = list_(16, 0), rpn_ = list_(16, 16383), keyPress_ = reals_(2048);\n// The keys that are down, oldest first.\nvar HELD_ = 128, held = 0, heldKey = list_(HELD_, 0), heldChannel = list_(HELD_, 0), heldVelocity = list_(HELD_, 0);\n// Strummed notes that wait. live: 1 the key is down, 2 only the pedal keeps them.\nvar WAIT_ = 64, waits_ = 0, waitLive_ = list_(WAIT_, 0), waitMark_ = list_(WAIT_, 0), waitKey_ = list_(WAIT_, 0), waitChannel_ = list_(WAIT_, 0), waitPitch_ = list_(WAIT_, 0), waitVelocity_ = list_(WAIT_, 0);\nvar waitLanding_ = reals_(WAIT_), waitSlide_ = reals_(WAIT_), waitBend_ = reals_(WAIT_);\nvar CHORDS_ = PLAY.chords, group_ = list_(32, 0), played_ = list_(16, 0), plays_ = 0, kept_ = list_(16, 0), keeps_ = 1;\n// What the voices were told last, one list for each name in SIGNAL_: the pitch bend, the goals, and what goes to them as it is.\nvar GOALS_ = PLAY.goals, SIGNAL_ = [PLAY.pitch].concat(GOALS_, PLAY.raw), told_ = [], i_;\nvar goal_ = list_(6, 0), gain_ = reals_(6), bent_ = reals_(6), now_ = reals_(6), sum_ = reals_(GOALS_.length + 1), whole_ = reals_(GOALS_.length + 1), lifts_ = false;\nfor (i_ = 0; i_ < SIGNAL_.length; i_++) told_.push(reals_(VOICES));\nzone_(0, 15); route_();\n\n// ---- MIDI\nmidi.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters\ndue.immediate = 1;\nfunction midi(byte_) {\n  var a;\n  if (!(byte_ >= 0 && byte_ < 248)) return;                                          // clock and the like, or no byte at all\n  if (byte_ >= 128) { status_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }\n  if (!status_) return;\n  if ((status_ & 240) === 192 || (status_ & 240) === 208) heard_(status_ & 240, status_ & 15, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard_(status_ & 240, status_ & 15, a, byte_); }\n}\nfunction heard_(kind, c, a, b) {\n  if (!awake) return;\n  if (kind === 144 && b > 0) strike(c, a, b);\n  else if (kind === 144 || kind === 128) letGo(c, a, kind === 128 ? b : 0);\n  else if (kind === 160) { keyPress_[c * 128 + a] = b / 127; touch_(c, a); }\n  else if (kind === 208) { chPress_[c] = a / 127; touch_(c, -1); }\n  else if (kind === 224) { a += 128 * b - 8192; chBend_[c] = a > 0 ? a / 8191 : a / 8192; touch_(c, -1); }\n  else if (kind === 176) control_(c, a, b);\n}\nfunction control_(c, n, v) {\n  if (n === 1) { wheel = v / 127; all_(); }\n  else if (n === 74) { chSlide_[c] = v / 127; touch_(c, -1); }\n  else if (n === 64) sustain(v >= 64);\n  else if (n === 66) sostenuto(v >= 64);\n  else if (n === 101) rpn_[c] = v * 128 + rpn_[c] % 128;\n  else if (n === 100) rpn_[c] = rpn_[c] - rpn_[c] % 128 + v;\n  else if (n === 98 || n === 99) rpn_[c] = 16383;\n  else if (n === 6 && rpn_[c] === 0) reach_(c, v);\n  else if (n === 38 && rpn_[c] === 0) reach_(c, Math.floor(range_[c]) + Math.min(v, 99) / 100);\n  else if (n === 6 && rpn_[c] === 6) { if (c === 0 || c === 15) { panic(); zone_(c, v); } }\n  else if (n === 121) { rest_(); sustain(false); sostenuto(false); all_(); }\n  else if (n === 120 || n >= 123) { if (master_[c] === c) panic(); else silence_(c); }\n}\n/** The MPE setting: channel 1 leads the n channels above it, channel 16 those below it. Until it comes, channel 1 leads all others. */\nfunction zone_(c, n) {\n  n = Math.min(n, 15);\n  if (c === 0) { low_ = n; high_ = Math.max(0, Math.min(high_, 14 - n)); } else { high_ = n; low_ = Math.max(0, Math.min(low_, 14 - n)); }\n  for (var i = 0; i < 16; i++) {\n    master_[i] = i > 0 && i <= low_ ? 0 : i < 15 && i >= 15 - high_ ? 15 : i;\n    range_[i] = master_[i] === i ? 2 : 48;\n  }\n}\n/** How far a bend goes, in semitones. One finger's channel speaks for all fingers of its zone. */\nfunction reach_(c, semitones) {\n  for (var i = 0; i < 16; i++) if (i === c || (master_[c] !== c && master_[i] === master_[c] && master_[i] !== i)) range_[i] = semitones;\n  for (i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i);\n  all_();\n}\n\n// ---- notes\nfunction now() { return max.time; }                                                  // ms\nfunction strike(c, k, v) {\n  var n, i = -1, j, p, step, before = stateOf[0] === 1;\n  hold_(c, k, v); keyPress_[c * 128 + k] = 0;\n  if (mode_) {\n    j = chosen_(); if (j !== held - 1) return;                                       // another key goes first\n    if (mode_ === 2 && before && held > 1) { i = 0; slide_(j); } else i = sound_(c, k, k, v, -1);\n  } else {\n    n = chord_(k); step = Math.abs(P.strum || 0);\n    drop_(c, k, 0);\n    for (j = 0; j < VOICES; j++) if (stateOf[j] === 1 && keyOf[j] === k && channelOf[j] === c && !within_(pitchOf[j], n)) end_(j);\n    for (j = 0; j < n; j++) {\n      p = group_[P.strum < 0 ? n - 1 - j : j];\n      if (step * j < 1 || !wait_(c, k, p, v, step * j)) i = sound_(c, k, p, v, -1);\n    }\n    remember_();\n  }\n  whole_goals_();\n  if (typeof struck === \"function\") struck(i);\n}\nfunction letGo(c, k, v) {\n  var i, x = v > 0 ? Math.max(-1, (v - 64) / 63) : 0;                                // 64 is usual, and what keyboards without release velocity send\n  unhold_(c, k);\n  if (mode_) {\n    if (stateOf[0] === 1 && keyOf[0] === k && channelOf[0] === c) { if (held) slide_(chosen_()); else leave_(0, x); }\n  } else {\n    drop_(c, k, pedal ? 2 : 0);\n    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && keyOf[i] === k && channelOf[i] === c) leave_(i, x);\n  }\n  keyPress_[c * 128 + k] = 0;\n  after_();\n}\n/** Starts a note on a voice of its own. First what the finger says, then the blow. slot is -1 unless the note waited for a strum. */\nfunction sound_(c, k, p, v, slot) {\n  var i = pick_(c, k, p);\n  if (pitchOf[i] !== p) caughtOf[i] = 0;\n  pitchOf[i] = p; keyOf[i] = k; channelOf[i] = c; velocityOf[i] = v; stateOf[i] = slot >= 0 ? waitLive_[slot] : 1; orderOf[i] = ++order_; timeOf[i] = now(); lift_[i] = off_[i] = 0;\n  if (stateOf[i] === 2) { ownPress_[i] = 0; ownSlide_[i] = waitSlide_[slot]; ownBend_[i] = waitBend_[slot]; }\n  else own_(i);\n  landed_[i] = slot >= 0 ? waitLanding_[slot] : landing_(c);\n  finger_(i);\n  outlet(0, \"target\", i + 1); outlet(0, p, v);\n  return i;\n}\n/** One voice alone: goes to another key that is down, without a new blow. */\nfunction slide_(j) {\n  var k = heldKey[j], other = pitchOf[0] !== k;\n  keyOf[0] = pitchOf[0] = k; channelOf[0] = heldChannel[j]; stateOf[0] = 1; own_(0); landed_[0] = landing_(channelOf[0]); finger_(0);\n  if (other) { caughtOf[0] = 0; outlet(0, \"target\", 1); outlet(0, \"param\", \"pitch\", k); }\n}\n/** The finger is off: a pedal may still hold the note. */\nfunction leave_(i, x) { off_[i] = x; if (pedal || caughtOf[i]) { stateOf[i] = 2; finger_(i); } else end_(i); }\nfunction end_(i) {\n  if (lifts_) { lift_[i] = off_[i]; finger_(i); }\n  stateOf[i] = 0; caughtOf[i] = 0; orderOf[i] = ++order_;\n  outlet(0, \"target\", i + 1); outlet(0, pitchOf[i], 0);\n}\n/** The voice for a new note: where the same finger, a pedal or nobody holds this pitch; else the one let go longest ago; else the quietest that only the\n    pedal holds; else the quietest. The lowest note goes last, because a bass that drops out is heard first. */\nfunction pick_(c, k, p) {\n  var i, s, best = -1, rank, least = 9, loudness, quiet = 0, lowHeld = 128, lowAll = 128;\n  if (mode_) return 0;\n  for (i = 0; i < VOICES; i++) {\n    s = stateOf[i];\n    if (pitchOf[i] === p) {\n      if (s === 1 && keyOf[i] === k && channelOf[i] === c) return i;\n      if (s !== 1 && (best < 0 || s > stateOf[best] || (s === stateOf[best] && orderOf[i] < orderOf[best]))) best = i;\n    }\n    if (s) { if (pitchOf[i] < lowAll) lowAll = pitchOf[i]; if (s === 1 && pitchOf[i] < lowHeld) lowHeld = pitchOf[i]; }\n  }\n  if (best >= 0) return best;\n  for (i = 0; i < VOICES; i++) {\n    s = stateOf[i]; rank = s === 0 ? 0 : pitchOf[i] === lowHeld || pitchOf[i] === lowAll ? 3 : s === 2 ? 1 : 2;\n    if (rank > least) continue;\n    loudness = s === 0 ? 0 : typeof loud === \"function\" ? loud(i) : loudness_(i);\n    if (rank < least || loudness < quiet || (loudness === quiet && orderOf[i] < orderOf[best])) { best = i; least = rank; quiet = loudness; }\n  }\n  return best;\n}\n/** dB, from the blow and from how long a held note rings, Play(ring=seconds to 60 dB down). */\nfunction loudness_(i) { return 17.37 * Math.log(velocityOf[i] / 127) - (PLAY.ring ? 0.06 * (now() - timeOf[i]) / PLAY.ring : 0); }\n\nfunction hold_(c, k, v) {\n  unhold_(c, k);\n  if (held === HELD_) unhold_(heldChannel[0], heldKey[0]);\n  heldKey[held] = k; heldChannel[held] = c; heldVelocity[held++] = v;\n}\nfunction unhold_(c, k) {\n  var i, n = 0;\n  for (i = 0; i < held; i++) if (heldKey[i] !== k || heldChannel[i] !== c) { heldKey[n] = heldKey[i]; heldChannel[n] = heldChannel[i]; heldVelocity[n++] = heldVelocity[i]; }\n  held = n;\n}\n/** Which of the keys that are down sounds when there is one voice: the last (0), the lowest (1) or the highest (2). */\nfunction chosen_() {\n  var i, best = held - 1;\n  if (P.priority) for (i = held - 2; i >= 0; i--) if (P.priority === 1 ? heldKey[i] < heldKey[best] : heldKey[i] > heldKey[best]) best = i;\n  return best;\n}\n\n// ---- pedals and the end of everything\nfunction sustain(on) {\n  var i; pedal = on; if (on) return;\n  for (i = 0; i < WAIT_; i++) if (waitLive_[i] === 2) waitLive_[i] = 0;\n  release_();\n}\n/** Holds the notes that are down when it is pressed, and no later ones. */\nfunction sostenuto(on) {\n  if (on === middle_) return;\n  middle_ = on; for (var i = 0; i < VOICES; i++) caughtOf[i] = on && stateOf[i] === 1 ? 1 : 0;\n  if (!on) release_();\n}\nfunction release_() { for (var i = 0; i < VOICES; i++) if (stateOf[i] === 2 && !pedal && !caughtOf[i]) end_(i); after_(); }\nfunction silence_(c) {\n  var i;\n  for (i = held - 1; i >= 0; i--) if (heldChannel[i] === c) letGo(c, heldKey[i], 0);\n  for (i = 0; i < VOICES; i++) if (stateOf[i] && channelOf[i] === c) end_(i);\n  for (i = 0; i < WAIT_; i++) if (waitChannel_[i] === c) waitLive_[i] = 0;\n  after_();\n}\n/** Lets go of everything and forgets every finger and pedal. */\nfunction panic() { pedal = middle_ = false; finish_(); rest_(); after_(); }\nfunction finish_() { var i; held = 0; fill_(waitLive_, 0); for (i = 0; i < VOICES; i++) if (stateOf[i]) end_(i); }\nfunction rest_() { wheel = 0; fill_(chPress_, 0); fill_(chSlide_, 0); fill_(chBend_, 0); fill_(keyPress_, 0); for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i); }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.\nfunction power(on) { on = !!on; if (on === awake) return; awake = on; status_ = 0; first_ = -1; panic(); }\n\n// ---- fingers\n/** Reads what the finger of a note does from its channel. A note on the channel that speaks for all has no channel of its own. */\nfunction own_(i) { var c = channelOf[i], alone = master_[c] !== c; ownPress_[i] = alone ? chPress_[c] : 0; ownSlide_[i] = alone ? chSlide_[c] : 0; ownBend_[i] = alone ? chBend_[c] * range_[c] : 0; }\nfunction landing_(c) { return PLAY.landing ? Math.max(chSlide_[c], chSlide_[master_[c]]) : 0; }\n/** A finger moved: k is its key, or -1 for all notes of the channel. The channel that speaks for all also reaches notes that only a pedal holds. */\nfunction touch_(c, k) {\n  for (var i = 0, all = master_[c] === c; i < VOICES; i++) {\n    if (!stateOf[i]) continue;\n    if (k >= 0) { if (stateOf[i] !== 1 || keyOf[i] !== k || channelOf[i] !== c) continue; }\n    else if (all) { if (master_[channelOf[i]] !== c) continue; }\n    else if (stateOf[i] === 1 && channelOf[i] === c) own_(i); else continue;\n    finger_(i);\n  }\n  after_();\n}\nfunction all_() { for (var i = 0; i < VOICES; i++) if (stateOf[i]) finger_(i); after_(); }\nfunction after_() { whole_goals_(); if (typeof moved === \"function\") moved(); }\n/** Works out what one voice must hear now, and tells it what has changed. */\nfunction finger_(i) {\n  var c = channelOf[i], m = master_[c], g, s, x, bend = 0;\n  aimed_ = -1;\n  now_[PRESS] = pressOf[i] = stateOf[i] === 1 ? Math.max(keyPress_[c * 128 + keyOf[i]], ownPress_[i], chPress_[m]) : 0;\n  now_[SLIDE] = slideOf[i] = Math.max(ownSlide_[i], chSlide_[m]) - landed_[i];\n  now_[SIDE] = ownBend_[i]; now_[STRIP] = chBend_[m]; now_[WHEEL] = wheel; now_[LIFT] = lift_[i];\n  for (g = 0; g < GOALS_.length; g++) sum_[g] = 0;\n  for (s = 0; s < 6; s++) {\n    g = goal_[s];\n    if (g > PITCH) sum_[g - 2] += shaped_(s);\n    else if (g === PITCH) bend += s === SIDE ? now_[SIDE] * gain_[SIDE] : s === STRIP ? now_[STRIP] * range_[m] * gain_[STRIP] : 12 * shaped_(s);\n  }\n  tell_(0, i, bend);\n  for (g = 0; g < GOALS_.length; g++) { x = Math.max(-1, Math.min(1, sum_[g])); if (PLAY.all[g]) told_[g + 1][i] = x; else tell_(g + 1, i, x); }\n  for (s = 0; s < PLAY.raw.length; s++) tell_(GOALS_.length + 1 + s, i, now_[PLAY.sources[s]]);\n}\n/** One source, from -1 to 1, after its curve and amount. */\nfunction shaped_(s) {\n  var x = now_[s];\n  if (s === SIDE) x = Math.max(-1, Math.min(1, x / WIDE));\n  if (bent_[s] !== 1) x = x < 0 ? -Math.pow(-x, bent_[s]) : Math.pow(x, bent_[s]);\n  return x * gain_[s];\n}\nfunction tell_(n, i, value) {\n  if (told_[n][i] === value) return;\n  told_[n][i] = value;\n  if (aimed_ !== i) { aimed_ = i; outlet(0, \"target\", i + 1); }\n  outlet(0, \"param\", SIGNAL_[n], value);\n}\n/** Goals that all notes share, such as one tremolo for the whole instrument: the strongest finger decides. */\nfunction whole_goals_() {\n  var g, i, x, s;\n  for (g = 0; g < GOALS_.length; g++) {\n    if (!PLAY.all[g]) continue;\n    now_[STRIP] = chBend_[0] || (high_ ? chBend_[15] : 0); now_[WHEEL] = wheel; x = 0;    // these two work without a note as well\n    for (s = STRIP; s <= WHEEL; s++) if (goal_[s] === g + 2) x += shaped_(s);\n    x = Math.max(-1, Math.min(1, x));\n    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && Math.abs(told_[g + 1][i]) > Math.abs(x)) x = told_[g + 1][i];\n    if (x !== whole_[g]) { whole_[g] = x; if (BUS[GOALS_[g]]) outlet(1, GOALS_[g], x); if (SHARED[GOALS_[g]]) outlet(4, GOALS_[g], x); }\n  }\n}\n/** Reads where each source goes. What has no control of its own stays as device.py says. */\nfunction route_() {\n  for (var s = 0; s < 6; s++) {\n    goal_[s] = PLAY.menu[s] ? P[SOURCE_[s] + \"_to\"] : PLAY.to[s];\n    gain_[s] = (PLAY.menu[s] ? P[SOURCE_[s] + \"_amt\"] : PLAY.amount[s]) / 100;\n    bent_[s] = Math.pow(4, (PLAY.bends[s] ? P[SOURCE_[s] + \"_curve\"] : PLAY.curve[s]) / 100);\n  }\n  lifts_ = goal_[LIFT] !== OFF || PLAY.sources.indexOf(LIFT) >= 0;\n}\n\n// ---- one key, many notes\n/** Fills group_ with the notes of a key, lowest first, and says how many. */\nfunction chord_(k) {\n  var last = !PLAY.stores || P.chord === CHORDS_.length, shape = last ? kept_ : CHORDS_[P.chord], many = last ? keeps_ : shape.length, n = 0, i, j, p;\n  for (i = 0; i < many; i++) {\n    p = k + shape[i] + (i && P.spread ? 12 * (i % 2 + (P.spread === 2 ? 1 : 0)) : 0);\n    if (p > 127 || within_(p, n)) continue;\n    for (j = n++; j > 0 && group_[j - 1] > p; j--) group_[j] = group_[j - 1];\n    group_[j] = p;\n  }\n  return n;\n}\nfunction within_(p, n) { for (var i = 0; i < n; i++) if (group_[i] === p) return true; return false; }\n/** Remembers the last two or more keys that were down together, as steps above the lowest. \"Last Held\" plays them. */\nfunction remember_() {\n  var i, j, x, low = 128;\n  if (!PLAY.stores || held < 2 || P.chord === CHORDS_.length) return;\n  for (i = 0; i < held; i++) if (heldKey[i] < low) low = heldKey[i];\n  plays_ = 0;\n  for (i = 0; i < held && plays_ < 16; i++) {\n    x = heldKey[i] - low;\n    for (j = 0; j < plays_ && played_[j] !== x; j++);\n    if (j < plays_) continue;\n    for (j = plays_++; j > 0 && played_[j - 1] > x; j--) played_[j] = played_[j - 1];\n    played_[j] = x;\n  }\n}\nfunction capture_() { if (!plays_) return; for (var i = 0; i < plays_; i++) kept_[i] = played_[i]; keeps_ = plays_; notifyclients(); }\nfunction wait_(c, k, p, v, ms) {\n  for (var i = 0; i < WAIT_; i++) if (!waitLive_[i]) {\n    waitLive_[i] = 1; waitMark_[i] = waits_ * WAIT_ + i; waitKey_[i] = k; waitChannel_[i] = c; waitPitch_[i] = p; waitVelocity_[i] = v;\n    waitLanding_[i] = landing_(c);\n    waits_ = (waits_ + 1) % 1000000; outlet(5, waitMark_[i], ms); return true;\n  }\n  return false;\n}\n/** A strummed note comes back from the pipe. */\nfunction due(mark) {\n  var i = mark % WAIT_;\n  if (!waitLive_[i] || waitMark_[i] !== mark) return;\n  sound_(waitChannel_[i], waitKey_[i], waitPitch_[i], waitVelocity_[i], i);\n  waitLive_[i] = 0;\n  after_();\n}\n/** Once the finger lifts its channel may be reused. Freeze just its part, so the strip and wheel keep working. */\nfunction drop_(c, k, live) {\n  for (var i = 0; i < WAIT_; i++) if (waitLive_[i] && waitKey_[i] === k && waitChannel_[i] === c) {\n    if (live === 2 && waitLive_[i] === 1) {\n      waitSlide_[i] = master_[c] === c ? 0 : chSlide_[c];\n      waitBend_[i] = master_[c] === c ? 0 : chBend_[c] * range_[c];\n    }\n    waitLive_[i] = live;\n  }\n}\n// Live keeps the captured chord in the Set.\nfunction getvalueof() { return kept_.slice(0, keeps_); }\nfunction setvalueof() {\n  var a = arrayfromargs(arguments), i;\n  if (a.length === 1 && typeof a[0] === \"object\") a = a[0];\n  if (!(a.length > 0 && a.length <= 16) || a[0] !== 0) return;\n  for (i = 0; i < a.length; i++) if (!(a[i] >= 0 && a[i] < 128)) return;\n  for (i = 0; i < a.length; i++) kept_[i] = a[i]; keeps_ = a.length;\n}\n\n// ---- controls and presets\nvar chosen = {};\nfor (i_ in PRESETS) chosen[i_] = 0;\nfunction param(id, value) {\n  var was = P[id]; P[id] = value;\n  if (id in PRESETS) recall_(id, value); else send(id, value);\n  if (id === \"chord\" && PLAY.stores && ready && value === CHORDS_.length && was !== value) capture_();\n}\n/** The script alone speaks to poly~, because poly~ is told first which voice is meant, and two senders would get mixed up. */\nfunction send(id, value) {\n  if (VOICE[id]) { outlet(0, \"target\", 0); outlet(0, \"param\", id, value); }\n  if (BUS[id]) outlet(1, id, value);\n  if (SHARED[id]) outlet(4, id, value);\n  if (PLAY.route[id]) { route_(); all_(); }\n  if (id === \"mode\" && value !== mode_) { finish_(); mode_ = value; after_(); }\n  if (typeof changed === \"function\") changed(id, value);\n}\nfunction show(name, a, b, c, d) { outlet(3, \"show\", name, a, b, c, d); }              // four numbers for the display\n/** Turning one of the preset menus sets every other control of the sound. Live also sends the menus when a Set opens; those must leave the sound as\n    it was saved, so nothing happens before the device is ready, and nothing if the menu stands where it stood. */\nfunction recall_(menu, value) {\n  var was = chosen[menu], id, i, sound;\n  chosen[menu] = value;\n  if (!ready || value === was || !value) return;\n  sound = PRESETS[menu][value - 1];\n  for (id in PRESETS) if (id !== menu && chosen[id]) { chosen[id] = P[id] = 0; outlet(2, id, 0); outlet(3, \"param\", id, 0); }\n  for (i = 0; i < SOUND.length; i++) { id = SOUND[i]; P[id] = sound[i]; outlet(2, id, sound[i]); outlet(3, \"param\", id, sound[i]); send(id, sound[i]); }\n}\n// live.thisdevice: the controls have sent their stored values. Send them once more, in case the sound was not there yet.\nfunction bang() { var id; for (id in P) if (!(id in PRESETS)) send(id, P[id]); ready = true; }\n// How hard each note was struck, and what the display shows of the fingers. Voices, pedals, chords and presets are in builder/voices.js.\nvar painted = -1e9, waits = false, late = new Task(again, this), latest = -1, knocks = list_(VOICES, 0);\n// For each voice two messages of four numbers: key and bend, Bright and Violin; then Level, Beat and Shake.\nvar NAME_ = [], MORE_ = [], seenKey = list_(VOICES, 0), seen = [], n_;\nfor (n_ = 0; n_ < VOICES; n_++) { NAME_.push(\"v\" + n_); MORE_.push(\"w\" + n_); }\nfor (n_ = 0; n_ < 6; n_++) seen.push(reals_(VOICES));                                // as told_ of voices.js: bend, bright, upper, swell, beat, shake\n\nfunction struck(voice) { knock(); if (voice >= 0) latest = voice; look(true); }\nfunction moved() { knock(); look(false); }\nfunction again() { waits = false; look(true); }\nfunction notifydeleted() { late.cancel(); }\n/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */\nfunction knock() {\n  for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1 && knocks[i] !== velocityOf[i]) { knocks[i] = velocityOf[i]; outlet(0, \"target\", i + 1); outlet(0, \"param\", \"knock\", knocks[i]); }\n}\n/** Shows every sounding note with all that its finger does, at most 30 times a second while fingers move. key: pitch + 1, below 0 if only a pedal holds\n    the note, 0 let go. Then how many notes sound, what all of them ask of Swirl, and which voice is the newest. */\nfunction look(blow) {\n  var t = max.time, i, g, n = 0, key, first, second;\n  if (!blow && !(t - painted >= 33)) { if (!waits) { waits = true; late.schedule(33); } return; }     // the last move of a finger is shown too\n  painted = t;\n  for (i = 0; i < VOICES; i++) {\n    key = stateOf[i] === 1 ? pitchOf[i] + 1 : stateOf[i] ? -pitchOf[i] - 1 : 0; first = second = key !== seenKey[i]; seenKey[i] = key;\n    if (!key) { if (first) show(NAME_[i], 0, 0, 0, 0); continue; }\n    n++;\n    for (g = 0; g < 6; g++) if (seen[g][i] !== told_[g][i]) { seen[g][i] = told_[g][i]; if (g < 3) first = true; else second = true; }\n    if (first) show(NAME_[i], key, seen[0][i], seen[1][i], seen[2][i]);\n    if (second) show(MORE_[i], seen[3][i], seen[4][i], seen[5][i], 0);\n  }\n  show(\"all\", n, whole_[GOALS_.indexOf(\"swirl\")], latest, 0);\n}\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 1
					},
					"varname": "script",
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_invisible": 1,
							"parameter_longname": "Last Held Chord",
							"parameter_shortname": "Last Held Chord",
							"parameter_type": 3
						}
					}
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"int"
					],
					"patching_rect": [
						20,
						400,
						54,
						22
					],
					"text": "midiin"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						240,
						460,
						47,
						22
					],
					"text": "t i i"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						340,
						430,
						40,
						22
					],
					"text": "0"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						300,
						490,
						103,
						22
					],
					"text": "prepend power"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						340,
						400,
						68,
						22
					],
					"text": "freebang"
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"signal"
					],
					"patching_rect": [
						420,
						640,
						201,
						22
					],
					"text": "gen~ @title hearth_m-shared",
					"patcher": {
						"fileversion": 1,
						"appversion": {
							"major": 9,
							"minor": 1,
							"revision": 5,
							"architecture": "x64",
							"modernui": 1
						},
						"classnamespace": "dsp.gen",
						"rect": [
							80,
							100,
							820,
							640
						],
						"boxes": [
							{
								"box": {
									"id": "in-1",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 1"
								}
							},
							{
								"box": {
									"id": "code",
									"numinlets": 1,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										60,
										760,
										480
									],
									"maxclass": "codebox",
									"code": "// Openata String Machine Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/hearth_m/shared.genexpr\n\n// Seconds since the device started, also while no key is down. The drift of the twelve notes hangs on it, so it is the same in every voice.\nout1 = elapsed / samplerate;\n",
									"fontface": 0,
									"fontname": "<Monospaced>",
									"fontsize": 12
								}
							},
							{
								"box": {
									"id": "out-1",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										20,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 1"
								}
							}
						],
						"lines": [
							{
								"patchline": {
									"source": [
										"in-1",
										0
									],
									"destination": [
										"code",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										0
									],
									"destination": [
										"out-1",
										0
									]
								}
							}
						]
					},
					"varname": "shared"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						690,
						306,
						22
					],
					"text": "poly~ ct-hearth_m-voice-e141364c.maxpat 24"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 4,
					"outlettype": [
						"signal",
						"signal",
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						740,
						180,
						22
					],
					"text": "gen~ @title hearth_m-bus",
					"patcher": {
						"fileversion": 1,
						"appversion": {
							"major": 9,
							"minor": 1,
							"revision": 5,
							"architecture": "x64",
							"modernui": 1
						},
						"classnamespace": "dsp.gen",
						"rect": [
							80,
							100,
							820,
							640
						],
						"boxes": [
							{
								"box": {
									"id": "in-1",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 1"
								}
							},
							{
								"box": {
									"id": "in-2",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										140,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 2"
								}
							},
							{
								"box": {
									"id": "code",
									"numinlets": 2,
									"numoutlets": 4,
									"outlettype": [
										"",
										"",
										"",
										""
									],
									"patching_rect": [
										20,
										60,
										760,
										480
									],
									"maxclass": "codebox",
									"code": "// Openata String Machine Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/hearth_m/bus.genexpr\n// What all keys share, as in the real machine: a four-stage phaser, an ensemble of three delay lines, width, output level and a ceiling.\n// The keys come in mono, so in2 is silent. One second after the last sound almost all of it stops; only the slow swings go on, so that a chord meets them where they are.\n// Ensemble of three delay lines a third of a turn apart with a slow and a fast swing: common description of 1970s string machines, our own numbers.\n\n// The cosine of x turns, from a polynomial of our own that is right to 2e-15 and costs a third of cos().\nturned(x) {\n\tu = 0.25 - abs(x - floor(x + 0.5));\n\tw = u * u;\n\tv = w * w;\n\tlow = 6.283185307179585 - 41.341702240398284 * w + v * (81.60524927557977 - 76.70585968962867 * w);\n\treturn u * (low + v * v * (42.05868995395094 - 15.09450614073429 * w + v * (3.817365633469135 - 0.6925067010720717 * w)));\n}\n// The end of the way out: a limiter turns everything down while the peak is above 0.7 of full scale (-3.1 dBFS). What is too quick for it is bent, so that\n// nothing passes 0.98, however many keys and however hard.\nceiling(x) {\n\ta = abs(x);\n\tover = a - 0.7;\n\treturn a < 0.7 ? x : sign(x) * (0.7 + 0.28 * over / (over + 0.28));\n}\nParam depth(60, min=0, max=100);\nParam speed(0.6, min=0.1, max=3);\nParam phaser(25, min=0, max=100);\nParam width(80, min=0, max=100);\nParam level(0, min=-24, max=12);\nParam swirl(0, min=-1, max=1);\nDelay line(samplerate * 0.03);\nHistory quiet(1000000000), fresh(1), count(0);\nHistory deep(0), ddeep(0), amount(0), damount(0), wide(0), dwide(0), gain(0), dgain(0), stir(0), hurry(1);\nHistory a1(0), a2(0), a3(0), a4(0), back(0), lx(0), ly(0), rx(0), ry(0), even(0.6), deven(0), tall(0), kup(0.02), kfall(0.9999);\n\nsweeping = phasor(0.16);\nslow = phasor(speed * hurry);\nfast = phasor(7.7 * sqrt(speed * hurry));\nx = fixnan(in1 + in2);\nquiet = abs(x) > 0.000001 ? 0 : quiet + 1;\nawake = quiet < samplerate;\nwet = 0;\nt1 = 9;\nt2 = 9;\nt3 = 9;\nif (awake) {\n\tif (count <= 0) {\n\t\t// Every control glides: 20 ms, in straight lines between control steps.\n\t\tblock = 32;\n\t\tcount = block;\n\t\tease = fresh ? 1 : 1 - exp(-block / (0.02 * samplerate));\n\t\tper = ease / block;\n\t\t// The finger or wheel that is led to Swirl deepens and hurries the ensemble and brings the phaser in. Below 0 all of it comes to rest.\n\t\tstir = stir + (swirl - stir) * ease;\n\t\thurry = exp2(1.6 * stir);\n\t\tgoal = clamp(depth * 0.01 + 0.4 * stir * (stir > 0 ? 1 : 2.5), 0, 1.4);\n\t\tdeep = fresh ? goal : deep;\n\t\tddeep = (goal - deep) * per;\n\t\t// Three lines that stand still add up to more than three that wander apart. This keeps the level where it is, whatever Ensemble says.\n\t\tgoal = 0.6 - 0.168 * max(1 - 3.3 * goal, 0);\n\t\teven = fresh ? goal : even;\n\t\tdeven = (goal - even) * per;\n\t\tgoal = clamp(phaser * 0.01 + 0.5 * stir, 0, 1);\n\t\tamount = fresh ? goal : amount;\n\t\tdamount = (goal - amount) * per;\n\t\tgoal = width * 0.01 * 0.7;\n\t\twide = fresh ? goal : wide;\n\t\tdwide = (goal - wide) * per;\n\t\tgoal = 0.052 * dbtoa(level);\n\t\tgain = fresh ? goal : gain;\n\t\tdgain = (goal - gain) * per;\n\t\tfresh = 0;\n\t\tkup = 1 - exp(-1 / (0.001 * samplerate));\n\t\tkfall = exp(-1 / (0.12 * samplerate));\n\t}\n\tcount = count - 1;\n\teven = even + deven;\n\tdeep = deep + ddeep;\n\tamount = amount + damount;\n\twide = wide + dwide;\n\tgain = gain + dgain;\n\t// Phaser: four allpasses of the first order, each turns the phase by 90 degrees at a pitch that wanders over three octaves, 0.16 Hz.\n\tg = tan(pi * 750 * exp2(1.5 * turned(sweeping - 0.25)) / samplerate);\n\tg = g / (1 + g);\n\ty = x + 0.45 * amount * back;\n\tv = (y - a1) * g;\n\tz = v + a1;\n\ta1 = z + v;\n\ty = 2 * z - y;\n\tv = (y - a2) * g;\n\tz = v + a2;\n\ta2 = z + v;\n\ty = 2 * z - y;\n\tv = (y - a3) * g;\n\tz = v + a3;\n\ta3 = z + v;\n\ty = 2 * z - y;\n\tv = (y - a4) * g;\n\tz = v + a4;\n\ta4 = z + v;\n\tback = 2 * z - y;\n\twet = (x + amount * back) / (1 + 0.4 * amount);\n\t// Ensemble. Each line swings slowly and shimmers fast, a third of a turn after the one before: sin(x +- 120 degrees) = -sin(x) / 2 +- cos(x) sqrt(3) / 2.\n\tmain = 2.6 * turned(slow - 0.25) + 0.2 * turned(fast - 0.25);\n\tquad = 0.8660254 * (2.6 * turned(slow) + 0.2 * turned(fast));\n\tt1 = 9 + deep * main;\n\tt2 = 9 + deep * (quad - 0.5 * main);\n\tt3 = 9 - deep * (quad + 0.5 * main);\n}\nline.write(wet);\nt1 = line.read(mstosamps(t1), interp=\"spline\");\nt2 = line.read(mstosamps(t2), interp=\"spline\");\nt3 = line.read(mstosamps(t3), interp=\"spline\");\nl = 0;\nr = 0;\nif (awake) {\n\tside = wide * (t1 - t3);\n\tsum = even * (t1 + t2 + t3);\n\t// Out with everything below 5 Hz.\n\tkeep = 1 - twopi * 5 / samplerate;\n\tly = sum + side - lx + keep * ly;\n\tlx = sum + side;\n\try = sum - side - rx + keep * ry;\n\trx = sum - side;\n\tl = ly * gain;\n\tr = ry * gain;\n\tx = max(abs(l), abs(r));\n\ttall = x > tall ? tall + (x - tall) * kup : tall * kfall;\n\tx = tall > 0.7 ? 0.7 / tall : 1;\n\tl = ceiling(l * x);\n\tr = ceiling(r * x);\n} else {\n\tcount = 0;\n\tfresh = 1;\n\ta1 = 0;\n\ta2 = 0;\n\ta3 = 0;\n\ta4 = 0;\n\tback = 0;\n\tlx = 0;\n\tly = 0;\n\trx = 0;\n\try = 0;\n\ttall = 0;\n}\nout1 = l;\nout2 = r;\n// For the display, looked at 30 times a second: where both swings stand, in turns, and nothing while it sleeps.\nout3 = awake ? slow : -1;\nout4 = awake ? fast : -1;\n",
									"fontface": 0,
									"fontname": "<Monospaced>",
									"fontsize": 12
								}
							},
							{
								"box": {
									"id": "out-1",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										20,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 1"
								}
							},
							{
								"box": {
									"id": "out-2",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										140,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 2"
								}
							},
							{
								"box": {
									"id": "out-3",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										260,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 3"
								}
							},
							{
								"box": {
									"id": "out-4",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										380,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 4"
								}
							}
						],
						"lines": [
							{
								"patchline": {
									"source": [
										"in-1",
										0
									],
									"destination": [
										"code",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"in-2",
										0
									],
									"destination": [
										"code",
										1
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										0
									],
									"destination": [
										"out-1",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										1
									],
									"destination": [
										"out-2",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										2
									],
									"destination": [
										"out-3",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										3
									],
									"destination": [
										"out-4",
										0
									]
								}
							}
						]
					},
					"varname": "bus"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						790,
						68,
						22
					],
					"text": "plugout~"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						240,
						640,
						75,
						22
					],
					"text": "pipe 0 0."
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						240,
						670,
						89,
						22
					],
					"text": "prepend due"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						700,
						650,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						820,
						650,
						138,
						22
					],
					"text": "prepend meter slow"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						700,
						680,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						820,
						680,
						138,
						22
					],
					"text": "prepend meter fast"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.87451,
						0.894118,
						0.886275,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						0,
						0,
						1138,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						228,
						6,
						204,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						438,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						548,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						658,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						768,
						6,
						254,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						1028,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Presets",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						233,
						8,
						196,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-30",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Songs",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						231,
						127,
						98,
						14
					],
					"varname": "label_songs"
				}
			},
			{
				"box": {
					"id": "obj-31",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Bands",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						331,
						127,
						98,
						14
					],
					"varname": "label_bands"
				}
			},
			{
				"box": {
					"id": "obj-32",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Electronic",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						231,
						31,
						98,
						14
					],
					"varname": "label_electronic"
				}
			},
			{
				"box": {
					"id": "obj-33",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Hip-Hop",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						331,
						31,
						98,
						14
					],
					"varname": "label_hiphop"
				}
			},
			{
				"box": {
					"id": "obj-34",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Ambient",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						231,
						84,
						98,
						14
					],
					"varname": "label_ambient"
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Strings",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						443,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-36",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Ensemble",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						553,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Out",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						663,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-38",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Fingers",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						773,
						8,
						246,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Press To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						771,
						127,
						48,
						14
					],
					"varname": "label_press_to"
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Slide To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						821,
						127,
						48,
						14
					],
					"varname": "label_slide_to"
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Side To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						871,
						127,
						48,
						14
					],
					"varname": "label_side_to"
				}
			},
			{
				"box": {
					"id": "obj-42",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Strip To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						921,
						127,
						48,
						14
					],
					"varname": "label_strip_to"
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Wheel To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						971,
						127,
						48,
						14
					],
					"varname": "label_wheel_to"
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Keys",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						1033,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Chord",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1031,
						127,
						98,
						14
					],
					"varname": "label_chord"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Spread",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1081,
						31,
						48,
						14
					],
					"varname": "label_spread"
				}
			},
			{
				"box": {
					"id": "obj-47",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						200,
						96,
						16
					],
					"varname": "electronic",
					"parameter_enable": 1,
					"annotation": "Presets for house, disco, techno. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Filter House Bed, Four-Floor Stab, Warehouse Haze, Pulse Organ, Night Train. Default -.",
					"annotation_name": "Electronic",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						232,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Electronic",
							"parameter_enum": [
								"-",
								"Filter House Bed",
								"Four-Floor Stab",
								"Warehouse Haze",
								"Pulse Organ",
								"Night Train"
							],
							"parameter_info": "Presets for house, disco, techno. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Filter House Bed, Four-Floor Stab, Warehouse Haze, Pulse Organ, Night Train. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Electronic",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Electronic",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-48",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						180,
						22
					],
					"text": "prepend param electronic"
				}
			},
			{
				"box": {
					"id": "obj-49",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						96,
						16
					],
					"varname": "hiphop",
					"parameter_enable": 1,
					"annotation": "Presets for dusty chords for beats. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Crate Dust, Low Bow, Hook Violins, Half-Speed Choir, Lead-In Swell. Default -.",
					"annotation_name": "Hip-Hop",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						332,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Hip-Hop",
							"parameter_enum": [
								"-",
								"Crate Dust",
								"Low Bow",
								"Hook Violins",
								"Half-Speed Choir",
								"Lead-In Swell"
							],
							"parameter_info": "Presets for dusty chords for beats. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Crate Dust, Low Bow, Hook Violins, Half-Speed Choir, Lead-In Swell. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Hip-Hop",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Hip-Hop",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-50",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						265,
						152,
						22
					],
					"text": "prepend param hiphop"
				}
			},
			{
				"box": {
					"id": "obj-51",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						200,
						96,
						16
					],
					"varname": "ambient",
					"parameter_enable": 1,
					"annotation": "Presets for ambient and film. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Frost Line, Still Water, Long Exposure, One Bow Each, Weather Front. Default -.",
					"annotation_name": "Ambient",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						232,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Ambient",
							"parameter_enum": [
								"-",
								"Frost Line",
								"Still Water",
								"Long Exposure",
								"One Bow Each",
								"Weather Front"
							],
							"parameter_info": "Presets for ambient and film. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Frost Line, Still Water, Long Exposure, One Bow Each, Weather Front. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Ambient",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Ambient",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-52",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						159,
						22
					],
					"text": "prepend param ambient"
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						410,
						200,
						96,
						16
					],
					"varname": "songs",
					"parameter_enable": 1,
					"annotation": "Presets for beds and lines behind a singer. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Second Chorus, Low Candle, Paper Hearts, Curtain Call, Lullaby Reed. Default -.",
					"annotation_name": "Songs",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						232,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Songs",
							"parameter_enum": [
								"-",
								"Second Chorus",
								"Low Candle",
								"Paper Hearts",
								"Curtain Call",
								"Lullaby Reed"
							],
							"parameter_info": "Presets for beds and lines behind a singer. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Second Chorus, Low Candle, Paper Hearts, Curtain Call, Lullaby Reed. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Songs",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Songs",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-54",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						145,
						22
					],
					"text": "prepend param songs"
				}
			},
			{
				"box": {
					"id": "obj-55",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						540,
						200,
						96,
						16
					],
					"varname": "bands",
					"parameter_enable": 1,
					"annotation": "Presets for stage strings and organs for a band. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Second Keyboard, Sunday Seventies, Glam Organ, Cold Post, Tour Bus. Default -.",
					"annotation_name": "Bands",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						332,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Bands",
							"parameter_enum": [
								"-",
								"Second Keyboard",
								"Sunday Seventies",
								"Glam Organ",
								"Cold Post",
								"Tour Bus"
							],
							"parameter_info": "Presets for stage strings and organs for a band. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Second Keyboard, Sunday Seventies, Glam Organ, Cold Post, Tour Bus. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Bands",
							"parameter_mmax": 5,
							"parameter_modmode": 0,
							"parameter_shortname": "Bands",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-56",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						145,
						22
					],
					"text": "prepend param bands"
				}
			},
			{
				"box": {
					"id": "obj-57",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						200,
						46,
						48
					],
					"varname": "stops",
					"parameter_enable": 1,
					"annotation": "Mix of the three octaves: only the low one at 0 (16', cello), all three in the middle, only the high one at 100 (4', violin). Range 0 to 100 %, default 45 %.",
					"annotation_name": "Register",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						442,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Register",
							"parameter_info": "Mix of the three octaves: only the low one at 0 (16', cello), all three in the middle, only the high one at 100 (4', violin). Range 0 to 100 %, default 45 %.",
							"parameter_initial": [
								45
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Register %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Register",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-58",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						145,
						22
					],
					"text": "prepend param stops"
				}
			},
			{
				"box": {
					"id": "obj-59",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						200,
						46,
						48
					],
					"varname": "tone",
					"parameter_enable": 1,
					"annotation": "Brightness. Lower is a dark pad, higher is thin and glassy. Range 200 to 14000 Hz, default 2200 Hz.",
					"annotation_name": "Tone",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						442,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tone",
							"parameter_exponent": 3.0,
							"parameter_info": "Brightness. Lower is a dark pad, higher is thin and glassy. Range 200 to 14000 Hz, default 2200 Hz.",
							"parameter_initial": [
								2200
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tone Hz",
							"parameter_mmax": 14000.0,
							"parameter_mmin": 200.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Tone",
							"parameter_type": 0,
							"parameter_unitstyle": 3
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-60",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						138,
						22
					],
					"text": "prepend param tone"
				}
			},
			{
				"box": {
					"id": "obj-61",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						46,
						48
					],
					"varname": "attack",
					"parameter_enable": 1,
					"annotation": "How long a note takes to swell to full level. Short plays like an organ, long like a slow bow. Range 2 to 5000 ms, default 90 ms.",
					"annotation_name": "Attack",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						492,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Attack",
							"parameter_exponent": 3.0,
							"parameter_info": "How long a note takes to swell to full level. Short plays like an organ, long like a slow bow. Range 2 to 5000 ms, default 90 ms.",
							"parameter_initial": [
								90
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Attack ms",
							"parameter_mmax": 5000.0,
							"parameter_mmin": 2.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Attack",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-62",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						152,
						22
					],
					"text": "prepend param attack"
				}
			},
			{
				"box": {
					"id": "obj-63",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						200,
						46,
						48
					],
					"varname": "fall",
					"parameter_enable": 1,
					"annotation": "How long a note takes to fade by 60 dB after it is let go. Long lets chords melt into each other. Range 10 to 10000 ms, default 1400 ms.",
					"annotation_name": "Release",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						492,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Release",
							"parameter_exponent": 3.0,
							"parameter_info": "How long a note takes to fade by 60 dB after it is let go. Long lets chords melt into each other. Range 10 to 10000 ms, default 1400 ms.",
							"parameter_initial": [
								1400
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Release ms",
							"parameter_mmax": 10000.0,
							"parameter_mmin": 10.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Release",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-64",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						265,
						138,
						22
					],
					"text": "prepend param fall"
				}
			},
			{
				"box": {
					"id": "obj-65",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						290,
						46,
						48
					],
					"varname": "depth",
					"parameter_enable": 1,
					"annotation": "How deep the three delay lines swing. This is what turns the buzz into strings. At 0 it is one plain, mono organ. Range 0 to 100 %, default 60 %.",
					"annotation_name": "Ensemble",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						552,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Ensemble",
							"parameter_info": "How deep the three delay lines swing. This is what turns the buzz into strings. At 0 it is one plain, mono organ. Range 0 to 100 %, default 60 %.",
							"parameter_initial": [
								60
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Ensemble %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Ensemble",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-66",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						145,
						22
					],
					"text": "prepend param depth"
				}
			},
			{
				"box": {
					"id": "obj-67",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						290,
						46,
						48
					],
					"varname": "speed",
					"parameter_enable": 1,
					"annotation": "Speed of the slow swing of the ensemble. A faster shimmer goes along with it. Needs Ensemble above 0. Range 0.1 to 3 Hz, default 0.6 Hz.",
					"annotation_name": "Rate",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						602,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Rate",
							"parameter_exponent": 2.0,
							"parameter_info": "Speed of the slow swing of the ensemble. A faster shimmer goes along with it. Needs Ensemble above 0. Range 0.1 to 3 Hz, default 0.6 Hz.",
							"parameter_initial": [
								0.6
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Rate Hz",
							"parameter_mmax": 3.0,
							"parameter_mmin": 0.1,
							"parameter_modmode": 3,
							"parameter_shortname": "Rate",
							"parameter_type": 0,
							"parameter_unitstyle": 3
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-68",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						355,
						145,
						22
					],
					"text": "prepend param speed"
				}
			},
			{
				"box": {
					"id": "obj-69",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						290,
						46,
						48
					],
					"varname": "phaser",
					"parameter_enable": 1,
					"annotation": "A slow four-stage phaser before the ensemble, the classic partner of these machines. At 0 it is off. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Phaser",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						552,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Phaser",
							"parameter_info": "A slow four-stage phaser before the ensemble, the classic partner of these machines. At 0 it is off. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Phaser %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Phaser",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-70",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						152,
						22
					],
					"text": "prepend param phaser"
				}
			},
			{
				"box": {
					"id": "obj-71",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						290,
						46,
						48
					],
					"varname": "age",
					"parameter_enable": 1,
					"annotation": "Wear: each of the twelve notes drifts out of tune in its own way and the delay lines lose treble. Octaves of a note stay locked. At 0 it is new. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Age",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						602,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Age",
							"parameter_info": "Wear: each of the twelve notes drifts out of tune in its own way and the delay lines lose treble. Octaves of a note stay locked. At 0 it is new. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Age %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Age",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-72",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						131,
						22
					],
					"text": "prepend param age"
				}
			},
			{
				"box": {
					"id": "obj-73",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						290,
						46,
						48
					],
					"varname": "touch",
					"parameter_enable": 1,
					"annotation": "How much playing softer lowers the level. The originals had none, which is 0. Range 0 to 100 %, default 40 %.",
					"annotation_name": "Velocity",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						662,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Velocity",
							"parameter_info": "How much playing softer lowers the level. The originals had none, which is 0. Range 0 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Velocity %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Velocity",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-74",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						355,
						145,
						22
					],
					"text": "prepend param touch"
				}
			},
			{
				"box": {
					"id": "obj-75",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						290,
						46,
						48
					],
					"varname": "rest",
					"parameter_enable": 1,
					"annotation": "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow. Range 0 to 100 %, default 100 %.",
					"annotation_name": "Rest Level",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						872,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Rest Level",
							"parameter_info": "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow. Range 0 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Rest Level %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Rest",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-76",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						355,
						138,
						22
					],
					"text": "prepend param rest"
				}
			},
			{
				"box": {
					"id": "obj-77",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						290,
						46,
						48
					],
					"varname": "width",
					"parameter_enable": 1,
					"annotation": "Stereo width of the ensemble. At 0 it is mono. Range 0 to 100 %, default 80 %.",
					"annotation_name": "Width",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						662,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Width",
							"parameter_info": "Stereo width of the ensemble. At 0 it is mono. Range 0 to 100 %, default 80 %.",
							"parameter_initial": [
								80
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Width %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Width",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-78",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						355,
						145,
						22
					],
					"text": "prepend param width"
				}
			},
			{
				"box": {
					"id": "obj-79",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						290,
						46,
						48
					],
					"varname": "level",
					"parameter_enable": 1,
					"annotation": "Output level, after everything else. A limiter behind it keeps every chord below full scale. Range -24 to 12 dB, default 0 dB.",
					"annotation_name": "Output",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						712,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Output",
							"parameter_info": "Output level, after everything else. A limiter behind it keeps every chord below full scale. Range -24 to 12 dB, default 0 dB.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Output dB",
							"parameter_mmax": 12.0,
							"parameter_mmin": -24.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Output",
							"parameter_type": 0,
							"parameter_unitstyle": 4
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-80",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						355,
						145,
						22
					],
					"text": "prepend param level"
				}
			},
			{
				"box": {
					"id": "obj-81",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1060,
						290,
						46,
						16
					],
					"varname": "press_to",
					"parameter_enable": 1,
					"annotation": "What this changes: pressing a held pad or key. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Bright.",
					"annotation_name": "Press To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						772,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Violin",
								"Level",
								"Beat",
								"Shake",
								"Swirl"
							],
							"parameter_info": "What this changes: pressing a held pad or key. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Bright.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press To",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Press To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-82",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						166,
						22
					],
					"text": "prepend param press_to"
				}
			},
			{
				"box": {
					"id": "obj-83",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						380,
						46,
						48
					],
					"varname": "press_amt",
					"parameter_enable": 1,
					"annotation": "Pressing a held pad or key counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 75 %.",
					"annotation_name": "Press Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						772,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press Depth",
							"parameter_info": "Pressing a held pad or key counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 75 %.",
							"parameter_initial": [
								75
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Press",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-84",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						173,
						22
					],
					"text": "prepend param press_amt"
				}
			},
			{
				"box": {
					"id": "obj-85",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						380,
						46,
						48
					],
					"varname": "press_curve",
					"parameter_enable": 1,
					"annotation": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Press Curve",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						772,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press Curve",
							"parameter_info": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press Curve %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Press Crv",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-86",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						445,
						187,
						22
					],
					"text": "prepend param press_curve"
				}
			},
			{
				"box": {
					"id": "obj-87",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						380,
						46,
						16
					],
					"varname": "slide_to",
					"parameter_enable": 1,
					"annotation": "What this changes: moving a finger up the pad. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Slide counts from where the finger landed. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Violin.",
					"annotation_name": "Slide To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						822,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Violin",
								"Level",
								"Beat",
								"Shake",
								"Swirl"
							],
							"parameter_info": "What this changes: moving a finger up the pad. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Slide counts from where the finger landed. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Violin.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide To",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Slide To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-88",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						166,
						22
					],
					"text": "prepend param slide_to"
				}
			},
			{
				"box": {
					"id": "obj-89",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						380,
						46,
						48
					],
					"varname": "slide_amt",
					"parameter_enable": 1,
					"annotation": "Moving a finger up the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 60 %.",
					"annotation_name": "Slide Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						822,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide Depth",
							"parameter_info": "Moving a finger up the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 60 %.",
							"parameter_initial": [
								60
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Slide",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-90",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						173,
						22
					],
					"text": "prepend param slide_amt"
				}
			},
			{
				"box": {
					"id": "obj-91",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						380,
						46,
						48
					],
					"varname": "slide_curve",
					"parameter_enable": 1,
					"annotation": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Slide Curve",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						822,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide Curve",
							"parameter_info": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide Curve %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Slide Crv",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-92",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						445,
						187,
						22
					],
					"text": "prepend param slide_curve"
				}
			},
			{
				"box": {
					"id": "obj-93",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						380,
						46,
						16
					],
					"varname": "side_to",
					"parameter_enable": 1,
					"annotation": "What this changes: moving a finger left or right on the pad. Pitch bends the note as far as the pad or wheel says. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Pitch.",
					"annotation_name": "Side To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						872,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Side To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Violin",
								"Level",
								"Beat",
								"Shake",
								"Swirl"
							],
							"parameter_info": "What this changes: moving a finger left or right on the pad. Pitch bends the note as far as the pad or wheel says. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Pitch.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Side To",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Side To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-94",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						445,
						159,
						22
					],
					"text": "prepend param side_to"
				}
			},
			{
				"box": {
					"id": "obj-95",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						380,
						46,
						48
					],
					"varname": "side_amt",
					"parameter_enable": 1,
					"annotation": "Moving a finger left or right on the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
					"annotation_name": "Side Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						872,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Side Depth",
							"parameter_info": "Moving a finger left or right on the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Side Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Side",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-96",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						445,
						166,
						22
					],
					"text": "prepend param side_amt"
				}
			},
			{
				"box": {
					"id": "obj-97",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						930,
						380,
						46,
						16
					],
					"varname": "strip_to",
					"parameter_enable": 1,
					"annotation": "What this changes: the touch strip or pitch wheel. Pitch bends the note as far as the pad or wheel says. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Pitch.",
					"annotation_name": "Strip To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						922,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strip To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Violin",
								"Level",
								"Beat",
								"Shake",
								"Swirl"
							],
							"parameter_info": "What this changes: the touch strip or pitch wheel. Pitch bends the note as far as the pad or wheel says. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Pitch.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strip To",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Strip To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-98",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						445,
						166,
						22
					],
					"text": "prepend param strip_to"
				}
			},
			{
				"box": {
					"id": "obj-99",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						380,
						46,
						48
					],
					"varname": "strip_amt",
					"parameter_enable": 1,
					"annotation": "The touch strip or pitch wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
					"annotation_name": "Strip Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						922,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strip Depth",
							"parameter_info": "The touch strip or pitch wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strip Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Strip",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-100",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						445,
						173,
						22
					],
					"text": "prepend param strip_amt"
				}
			},
			{
				"box": {
					"id": "obj-101",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						470,
						46,
						16
					],
					"varname": "wheel_to",
					"parameter_enable": 1,
					"annotation": "What this changes: the mod wheel. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Swirl.",
					"annotation_name": "Wheel To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						972,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wheel To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Violin",
								"Level",
								"Beat",
								"Shake",
								"Swirl"
							],
							"parameter_info": "What this changes: the mod wheel. Pitch moves it by up to an octave. Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes. Choices: Off, Pitch, Bright, Violin, Level, Beat, Shake, Swirl. Default Swirl.",
							"parameter_initial": [
								7
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wheel To",
							"parameter_mmax": 7,
							"parameter_modmode": 0,
							"parameter_shortname": "Wheel To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-102",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						535,
						166,
						22
					],
					"text": "prepend param wheel_to"
				}
			},
			{
				"box": {
					"id": "obj-103",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						470,
						46,
						48
					],
					"varname": "wheel_amt",
					"parameter_enable": 1,
					"annotation": "The mod wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
					"annotation_name": "Wheel Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						972,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wheel Depth",
							"parameter_info": "The mod wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wheel Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Wheel",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-104",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						535,
						173,
						22
					],
					"text": "prepend param wheel_amt"
				}
			},
			{
				"box": {
					"id": "obj-105",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						470,
						96,
						16
					],
					"varname": "chord",
					"parameter_enable": 1,
					"annotation": "Adds notes to every key. They follow the finger on that key. Last Held plays the keys you last held together, from the key you press now. Choices: Off, Octave, Fifth, Power, Major, Minor, Sus 2, Sus 4, Dim, Aug, Major 6, Minor 6, Major 7, Minor 7, Seventh, Major 9, Minor 9, Ninth, Last Held. Default Off.",
					"annotation_name": "Chord",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1032,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chord",
							"parameter_enum": [
								"Off",
								"Octave",
								"Fifth",
								"Power",
								"Major",
								"Minor",
								"Sus 2",
								"Sus 4",
								"Dim",
								"Aug",
								"Major 6",
								"Minor 6",
								"Major 7",
								"Minor 7",
								"Seventh",
								"Major 9",
								"Minor 9",
								"Ninth",
								"Last Held"
							],
							"parameter_info": "Adds notes to every key. They follow the finger on that key. Last Held plays the keys you last held together, from the key you press now. Choices: Off, Octave, Fifth, Power, Major, Minor, Sus 2, Sus 4, Dim, Aug, Major 6, Minor 6, Major 7, Minor 7, Seventh, Major 9, Minor 9, Ninth, Last Held. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chord",
							"parameter_mmax": 18,
							"parameter_modmode": 0,
							"parameter_shortname": "Chord",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-106",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						535,
						145,
						22
					],
					"text": "prepend param chord"
				}
			},
			{
				"box": {
					"id": "obj-107",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						410,
						470,
						46,
						16
					],
					"varname": "spread",
					"parameter_enable": 1,
					"annotation": "Close keeps the added notes together, Open lifts every second one by an octave, Wide spreads them over three octaves. Choices: Close, Open, Wide. Default Close.",
					"annotation_name": "Spread",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1082,
						46,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Spread",
							"parameter_enum": [
								"Close",
								"Open",
								"Wide"
							],
							"parameter_info": "Close keeps the added notes together, Open lifts every second one by an octave, Wide spreads them over three octaves. Choices: Close, Open, Wide. Default Close.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Spread",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Spread",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-108",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						535,
						152,
						22
					],
					"text": "prepend param spread"
				}
			},
			{
				"box": {
					"id": "obj-109",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						470,
						46,
						48
					],
					"varname": "strum",
					"parameter_enable": 1,
					"annotation": "Time from one note of the chord to the next, from below. Below 0 it begins at the top. Let go early and the rest is not played. Range -200 to 200 ms, default 0 ms.",
					"annotation_name": "Strum",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1032,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strum",
							"parameter_info": "Time from one note of the chord to the next, from below. Below 0 it begins at the top. Let go early and the rest is not played. Range -200 to 200 ms, default 0 ms.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strum ms",
							"parameter_mmax": 200.0,
							"parameter_mmin": -200.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Strum",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-110",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						535,
						145,
						22
					],
					"text": "prepend param strum"
				}
			},
			{
				"box": {
					"id": "obj-111",
					"maxclass": "newobj",
					"numinlets": 30,
					"numoutlets": 30,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1000,
						800,
						600,
						22
					],
					"text": "route electronic hiphop ambient songs bands stops tone attack fall depth speed phaser age touch rest width level press_to press_amt press_curve slide_to slide_amt slide_curve side_to side_amt strip_to strip_amt wheel_to wheel_amt"
				}
			},
			{
				"box": {
					"id": "obj-112",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-113",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-114",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-115",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-116",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-117",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-118",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-119",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-120",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-121",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-122",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-123",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-124",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-125",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-126",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-127",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-128",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-129",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-130",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-131",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-132",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-133",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-134",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-135",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-136",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-137",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-138",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-139",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-140",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-141",
					"maxclass": "newobj",
					"numinlets": 7,
					"numoutlets": 7,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1640,
						60,
						278,
						22
					],
					"text": "route ground card line text muted glow"
				}
			},
			{
				"box": {
					"id": "obj-142",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						100,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-143",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						130,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-144",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						160,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-145",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						190,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-146",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						220,
						173,
						22
					],
					"text": "bordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-147",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						250,
						208,
						22
					],
					"text": "focusbordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-148",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						187,
						22
					],
					"text": "activebgcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-149",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						310,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-150",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						152,
						22
					],
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-151",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						370,
						201,
						22
					],
					"text": "activedialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-152",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
						215,
						22
					],
					"text": "activefgdialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-153",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						430,
						215,
						22
					],
					"text": "activeneedlecolor $1 $2 $3 $4"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-7",
						0
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						1
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-11",
						0
					],
					"destination": [
						"obj-9",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						0
					],
					"destination": [
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-10",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						0
					],
					"destination": [
						"obj-13",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-12",
						0
					],
					"destination": [
						"obj-13",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						4
					],
					"destination": [
						"obj-12",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						1
					],
					"destination": [
						"obj-14",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						0
					],
					"destination": [
						"obj-14",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						0
					],
					"destination": [
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						1
					],
					"destination": [
						"obj-14",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						1
					],
					"destination": [
						"obj-15",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						3
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						5
					],
					"destination": [
						"obj-16",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-16",
						0
					],
					"destination": [
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-17",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						2
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-18",
						0
					],
					"destination": [
						"obj-19",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-19",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						3
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						0
					],
					"destination": [
						"obj-21",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-47",
						0
					],
					"destination": [
						"obj-48",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-48",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-49",
						0
					],
					"destination": [
						"obj-50",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-50",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-51",
						0
					],
					"destination": [
						"obj-52",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-52",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-53",
						0
					],
					"destination": [
						"obj-54",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-54",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-55",
						0
					],
					"destination": [
						"obj-56",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-56",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-56",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-57",
						0
					],
					"destination": [
						"obj-58",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-58",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-58",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-59",
						0
					],
					"destination": [
						"obj-60",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-60",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-60",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-61",
						0
					],
					"destination": [
						"obj-62",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-62",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-62",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-63",
						0
					],
					"destination": [
						"obj-64",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-64",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-64",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-65",
						0
					],
					"destination": [
						"obj-66",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-66",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-66",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-67",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-68",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-68",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-69",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-70",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-70",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-72",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-72",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-73",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-74",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-74",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-75",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-76",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-76",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-77",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-78",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-78",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-80",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-80",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-81",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-83",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-87",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-93",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-94",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-94",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-95",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-96",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-96",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-97",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-98",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-98",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-99",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-101",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-102",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-102",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-103",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-104",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-104",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-105",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-106",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-106",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-107",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-108",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-108",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-109",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-110",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-110",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						2
					],
					"destination": [
						"obj-111",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-112",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						1
					],
					"destination": [
						"obj-113",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-113",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						2
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-114",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						3
					],
					"destination": [
						"obj-115",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-115",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						4
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-116",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						5
					],
					"destination": [
						"obj-117",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-117",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						6
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-118",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						7
					],
					"destination": [
						"obj-119",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-119",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						8
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-120",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						9
					],
					"destination": [
						"obj-121",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-121",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						10
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-122",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						11
					],
					"destination": [
						"obj-123",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-123",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						12
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-124",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						13
					],
					"destination": [
						"obj-125",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-125",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						14
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-126",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						15
					],
					"destination": [
						"obj-127",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-127",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						16
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-128",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						17
					],
					"destination": [
						"obj-129",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-129",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						18
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-130",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						19
					],
					"destination": [
						"obj-131",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-131",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						20
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-132",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						21
					],
					"destination": [
						"obj-133",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-133",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						22
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-134",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						23
					],
					"destination": [
						"obj-135",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-135",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						24
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-136",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						25
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-137",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						26
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-138",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						27
					],
					"destination": [
						"obj-139",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-139",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						28
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-140",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-4",
						0
					],
					"destination": [
						"obj-141",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-142",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						1
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-23",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-27",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						3
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-29",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						4
					],
					"destination": [
						"obj-145",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-31",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-34",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-36",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-38",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-40",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-42",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-44",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-45",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-46",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						2
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						3
					],
					"destination": [
						"obj-147",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						1
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						5
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						3
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						3
					],
					"destination": [
						"obj-151",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						2
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						3
					],
					"destination": [
						"obj-153",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-47": [
				"Electronic",
				"Electronic",
				0
			],
			"obj-49": [
				"Hip-Hop",
				"Hip-Hop",
				0
			],
			"obj-51": [
				"Ambient",
				"Ambient",
				0
			],
			"obj-53": [
				"Songs",
				"Songs",
				0
			],
			"obj-55": [
				"Bands",
				"Bands",
				0
			],
			"obj-57": [
				"Register %",
				"Register",
				0
			],
			"obj-59": [
				"Tone Hz",
				"Tone",
				0
			],
			"obj-61": [
				"Attack ms",
				"Attack",
				0
			],
			"obj-63": [
				"Release ms",
				"Release",
				0
			],
			"obj-65": [
				"Ensemble %",
				"Ensemble",
				0
			],
			"obj-67": [
				"Rate Hz",
				"Rate",
				0
			],
			"obj-69": [
				"Phaser %",
				"Phaser",
				0
			],
			"obj-71": [
				"Age %",
				"Age",
				0
			],
			"obj-73": [
				"Velocity %",
				"Velocity",
				0
			],
			"obj-75": [
				"Rest Level %",
				"Rest",
				0
			],
			"obj-77": [
				"Width %",
				"Width",
				0
			],
			"obj-79": [
				"Output dB",
				"Output",
				0
			],
			"obj-81": [
				"Press To",
				"Press To",
				0
			],
			"obj-83": [
				"Press Depth %",
				"Press",
				0
			],
			"obj-85": [
				"Press Curve %",
				"Press Crv",
				0
			],
			"obj-87": [
				"Slide To",
				"Slide To",
				0
			],
			"obj-89": [
				"Slide Depth %",
				"Slide",
				0
			],
			"obj-91": [
				"Slide Curve %",
				"Slide Crv",
				0
			],
			"obj-93": [
				"Side To",
				"Side To",
				0
			],
			"obj-95": [
				"Side Depth %",
				"Side",
				0
			],
			"obj-97": [
				"Strip To",
				"Strip To",
				0
			],
			"obj-99": [
				"Strip Depth %",
				"Strip",
				0
			],
			"obj-101": [
				"Wheel To",
				"Wheel To",
				0
			],
			"obj-103": [
				"Wheel Depth %",
				"Wheel",
				0
			],
			"obj-105": [
				"Chord",
				"Chord",
				0
			],
			"obj-107": [
				"Spread",
				"Spread",
				0
			],
			"obj-109": [
				"Strum ms",
				"Strum",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Register %",
						"Rate Hz",
						"Phaser %",
						"Tone Hz",
						"Attack ms",
						"Release ms",
						"Ensemble %",
						"Age %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"1": {
					"index": 1,
					"name": "Presets",
					"parameters": [
						"Electronic",
						"Hip-Hop",
						"Ambient",
						"Songs",
						"Bands",
						"-",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"2": {
					"index": 2,
					"name": "Fingers",
					"parameters": [
						"Press To",
						"Press Depth %",
						"Slide To",
						"Slide Depth %",
						"Wheel To",
						"Wheel Depth %",
						"Rest Level %",
						"Press Curve %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"3": {
					"index": 3,
					"name": "Bend & Strip",
					"parameters": [
						"Side To",
						"Side Depth %",
						"Strip To",
						"Strip Depth %",
						"Slide Curve %",
						"-",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"4": {
					"index": 4,
					"name": "Keys & Out",
					"parameters": [
						"Chord",
						"Spread",
						"Strum ms",
						"Velocity %",
						"Width %",
						"Output dB",
						"-",
						"-"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				}
			},
			"inherited_shortname": 1
		},
		"dependency_cache": [],
		"latency": 0,
		"is_mpe": 1,
		"external_mpe_tuning_enabled": 0,
		"minimum_live_version": "12.2",
		"minimum_max_version": "9",
		"platform_compatibility": 0,
		"project": {
			"version": 1,
			"creationdate": 3590052493,
			"modificationdate": 3590052493,
			"viewrect": [
				0,
				0,
				300,
				500
			],
			"autoorganize": 1,
			"hideprojectwindow": 1,
			"showdependencies": 1,
			"autolocalize": 0,
			"contents": {
				"patchers": {}
			},
			"layout": {},
			"searchpath": {},
			"detailsvisible": 0,
			"amxdtype": 1768515945,
			"readonly": 0,
			"devpathtype": 0,
			"devpath": ".",
			"sortmode": 0,
			"viewmode": 0,
			"includepackages": 0
		},
		"autosave": 0
	}
}
