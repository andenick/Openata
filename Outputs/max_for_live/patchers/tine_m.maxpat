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
			1168,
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
		"devicewidth": 1168,
		"integercoordinates": 1,
		"description": "An electric piano from hammer to speaker, struck tine or struck reed, with a pickup you can move. Press a held pad to push that note into a growl.",
		"digest": "An electric piano from hammer to speaker, struck tine or struck reed, with a pickup you can move. Press a held pad to push that note into a growl.",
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
					"text": "Electric Piano Lite, Common Tone. An electric piano from hammer to speaker, struck tine or struck reed, with a pickup you can move. Press a held pad to push that note into a growl. MIT OR Apache-2.0."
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
					"numoutlets": 0,
					"patching_rect": [
						1000,
						700,
						200,
						100
					],
					"border": 0,
					"filename": "ct-tine_m-display-4abfa2fb.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-tine_m-display-4abfa2fb.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						236,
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
					"numoutlets": 4,
					"outlettype": [
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						20,
						500,
						420,
						120
					],
					"code": "// Electric Piano Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"electronic\":0,\"hiphop\":0,\"ambient\":0,\"songs\":0,\"bands\":0,\"type\":0,\"distance\":1.4,\"offset\":0.5,\"hardness\":45,\"bell\":80,\"decay\":18000,\"fall\":190,\"action\":25,\"touch\":85,\"wear\":35,\"tune\":0,\"drive\":6,\"tone\":0,\"speaker\":40,\"chorus\":0,\"room\":12,\"tremolo\":25,\"speed\":4.6,\"stereo\":100,\"press_to\":0,\"press_amt\":60,\"slide_to\":0,\"slide_amt\":40,\"level\":0};\nvar VOICES = 16, VOICE = {\"type\":1,\"distance\":1,\"offset\":1,\"hardness\":1,\"bell\":1,\"decay\":1,\"fall\":1,\"action\":1,\"touch\":1,\"wear\":1,\"tune\":1,\"press_to\":1,\"press_amt\":1,\"slide_to\":1,\"slide_amt\":1}, BUS = {\"drive\":1,\"tone\":1,\"speaker\":1,\"chorus\":1,\"room\":1,\"tremolo\":1,\"speed\":1,\"stereo\":1,\"level\":1};\nvar SOUND = [\"type\",\"distance\",\"offset\",\"hardness\",\"bell\",\"decay\",\"fall\",\"action\",\"touch\",\"wear\",\"tune\",\"drive\",\"tone\",\"speaker\",\"chorus\",\"room\",\"tremolo\",\"speed\",\"stereo\",\"press_to\",\"press_amt\",\"slide_to\",\"slide_amt\",\"level\"];\nvar PRESETS = {\"electronic\":[[0,1,0.5,70,130,5000,120,15,60,35,0,9,20,10,45,22,0,4.6,100,0,60,0,40,2.5],[0,3.2,1,60,170,16000,350,25,85,35,0,2,25,0,0,18,90,8,0,0,60,0,40,4.5],[0,1,0,35,40,18000,190,25,85,10,0,5,0,30,25,18,0,4.6,100,0,60,0,50,-1.5],[1,1.7,0.7,30,0,6000,90,10,85,10,-12,9,-20,20,0,0,0,4.6,100,0,60,0,40,6],[0,0.4,0.1,100,200,900,60,70,85,90,12,12,20,25,0,15,0,4.6,100,0,60,0,40,7.5],[0,2.4,0.8,25,30,26000,700,25,85,35,0,12,-25,45,60,25,60,0.5,100,0,80,0,40,1]],\"hiphop\":[[0,0.9,0.5,40,30,5000,150,80,85,70,0,15,-45,100,0,8,20,5.8,0,0,60,0,40,2],[0,1.4,0.6,38,70,16000,190,25,85,35,0,9,-12,50,35,14,38,3.8,100,0,60,0,40,0],[0,2.6,0.8,15,20,14000,260,35,85,35,0,8,-35,75,0,16,30,2.4,100,0,60,0,40,1],[1,0.8,0.5,60,20,8000,80,20,85,35,-12,16,-15,80,0,0,0,4.6,100,0,60,0,40,4.5],[1,1,0.6,55,60,5000,110,50,85,55,0,14,-20,90,0,6,15,6,0,0,60,0,40,4.5],[0,1.6,0.7,50,110,22000,240,25,85,35,0,6,5,25,15,20,50,4.6,100,0,60,0,40,-0.5]],\"ambient\":[[0,2.2,0.8,0,0,34000,6500,0,85,35,0,4,-10,20,90,80,30,0.7,100,0,60,0,40,0],[1,1.4,0.6,20,0,18000,1600,0,40,35,0,8,0,50,40,60,25,3.2,60,4,80,2,60,-1.5],[0,2.6,1.5,100,200,30000,5000,5,85,35,12,0,35,0,55,85,0,4.6,100,0,60,0,40,-7.5],[0,5,2,35,40,34000,4500,0,85,35,0,0,-5,10,0,65,75,4.2,0,0,60,0,40,0.5],[0,1.7,0.7,22,30,5000,1500,5,85,35,0,5,0,30,50,50,25,1.8,100,1,90,1,60,5],[0,0.8,1.2,95,200,40000,6000,60,85,35,-24,8,10,30,40,80,20,0.4,100,0,60,0,40,-4.5]],\"songs\":[[0,1.7,0.7,32,60,22000,230,25,85,35,0,4,-12,35,0,22,50,3.4,100,0,60,0,40,-1],[0,2.5,1,62,175,20000,300,25,85,35,0,1,28,0,80,32,0,4.6,100,0,60,0,40,0.5],[1,2.2,0.8,32,60,20000,190,25,85,35,0,3,0,45,0,35,25,5,0,0,60,0,40,1],[0,2,0.9,25,35,20000,190,25,85,35,0,3,-20,45,0,15,0,4.6,100,0,60,0,40,-1.5],[0,2.6,0.6,42,60,18000,190,25,85,35,0,8,0,40,0,16,0,4.6,100,0,100,0,-30,1.5],[0,3.4,0.3,90,200,9000,2000,45,85,35,12,0,5,0,0,45,0,4.6,100,0,60,0,40,3.5]],\"bands\":[[0,1,0.5,78,150,20000,190,25,85,35,0,9,25,12,0,8,0,4.6,100,0,60,0,40,-2],[0,0.7,0.45,66,70,9000,90,40,85,35,0,18,5,80,0,6,0,4.6,100,0,60,0,40,1.5],[1,1.3,0.5,50,60,20000,190,25,85,35,0,12,0,80,0,12,42,5.6,0,0,60,0,40,1],[0,0.8,0.5,76,130,14000,80,25,85,35,0,11,18,25,0,6,0,4.6,100,3,100,1,60,-0.5],[1,1.6,0.7,45,40,4000,60,30,85,35,0,8,-10,65,0,10,0,4.6,100,0,60,0,40,5.5],[1,0.4,0.4,85,80,20000,190,25,85,35,0,28,10,95,0,8,20,7,0,0,60,0,40,1.5]]};\n// Every key, finger and control passes through here on its way to the sound. The script gives each note a voice, so that pressure, slide\n// and bend reach that note alone, holds notes for the pedal, and recalls the presets.\n//\n// MIDI: with MPE each note has a channel of its own from 2 up (bend to 48 semitones, slide on controller 74, pressure for the channel), and\n// channel 1 speaks for all notes. Without MPE everything is on channel 1; pressure per key (0xA0) works there too. MIDI 1.0 Detailed\n// Specification, 1996; MPE specification RP-053, 2018.\n// Outlets: 0 poly~, 1 bus, 2 controls (set only), 3 display.\ninlets = 1; outlets = 4;\nvar ready = false, awake = true, running_ = 0, first_ = -1, clock = 0, pedal = false, wheel = 0, shaken = 0, painted = -1e9;\nvar voices = [], channels = [], chosen = {}, i_;\nfor (i_ = 0; i_ < VOICES; i_++) voices.push({ key: -1, channel: -1, state: 0, at: 0, press: 0, push: 0, reach: 0, lift: 0 });    // state: 0 let go, 1 held, 2 kept by the pedal\nfor (i_ = 0; i_ < 16; i_++) channels.push({ press: 0, slide: 0, bend: 0 });\nfor (i_ in PRESETS) chosen[i_] = 0;\n\nmidi.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters\nfunction midi(byte_) {\n  var status, a;\n  if (!(byte_ >= 0 && byte_ < 248)) return;                                          // clock and the like, or no byte at all\n  if (byte_ >= 128) { running_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }\n  if (!running_) return;\n  status = running_ & 240;\n  if (status === 192 || status === 208) heard(status, running_ & 15, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard(status, running_ & 15, a, byte_); }\n}\nfunction heard(status, ch, a, b) {\n  if (!awake) return;\n  if (status === 144 && b > 0) strike(ch, a, b);\n  else if (status === 144 || status === 128) lift(ch, a);\n  else if (status === 160) each(function (v) { if (v.key === a && v.channel === ch) v.press = b / 127; });\n  else if (status === 208) { channels[ch].press = a / 127; fingers(ch); }\n  else if (status === 224) { channels[ch].bend = (a + 128 * b - 8192) / 8192 * (ch ? 48 : 2); fingers(ch); }\n  else if (status === 176) {\n    if (a === 74) { channels[ch].slide = b / 127; fingers(ch); }\n    else if (a === 1) { wheel = b / 127; shake(); }\n    else if (a === 64) hold(b >= 64);\n    else if (a === 120 || a === 123) release();\n  }\n}\n\n// ---- voices\nfunction tell(v, name, value) { if (v[name] !== value) { v[name] = value; outlet(0, \"target\", voices.indexOf(v) + 1); outlet(0, \"param\", name, value); } }\n/** What the finger on a note says right now: its own channel and the one for all. */\nfunction finger(v) {\n  var own = channels[v.channel], all = channels[0], touching = v.state === 1;\n  tell(v, \"lift\", own.bend + (v.channel ? all.bend : 0));\n  tell(v, \"reach\", Math.max(own.slide, all.slide));\n  tell(v, \"push\", touching ? Math.max(v.press, own.press, all.press) : 0);\n}\nfunction each(f) { for (var i = 0; i < voices.length; i++) if (voices[i].state) { f(voices[i]); finger(voices[i]); } shake(); look(); }\nfunction fingers(ch) { each(function () {}); }\n/** The voice for a new note: the one where this key still rings, else the one let go longest ago, else the oldest kept by the pedal, else\n    the oldest held, but not the lowest key, because a bass that drops out is heard first. */\nfunction pick(ch, key) {\n  var i, v, best = null, low = 128, rank;\n  for (i = 0; i < voices.length; i++) { v = voices[i]; if (v.key === key && (v.channel === ch || v.state !== 1)) return v; if (v.state === 1) low = Math.min(low, v.key); }\n  function order(v) { return (v.state === 0 ? 0 : v.state === 2 ? 1e9 : v.key === low ? 3e9 : 2e9) + v.at; }\n  for (i = 0; i < voices.length; i++) { v = voices[i]; rank = order(v); if (!best || rank < order(best)) best = v; }\n  return best;\n}\nfunction strike(ch, key, velocity) {\n  var v = pick(ch, key);\n  v.key = key; v.channel = ch; v.state = 1; v.at = ++clock; v.press = 0; v.velocity = velocity;\n  finger(v);\n  outlet(0, \"target\", voices.indexOf(v) + 1); outlet(0, [key, velocity]);\n  shake(); look(v);\n}\nfunction lift(ch, key) {\n  for (var i = 0; i < voices.length; i++) if (voices[i].key === key && voices[i].channel === ch && voices[i].state === 1) { pedal ? keep(voices[i]) : end(voices[i]); }\n  shake(); look();\n}\nfunction keep(v) { v.state = 2; finger(v); }\nfunction end(v) { v.state = 0; v.at = ++clock; v.press = 0; outlet(0, \"target\", voices.indexOf(v) + 1); outlet(0, [v.key, 0]); }\nfunction hold(on) { var i; pedal = on; if (!on) for (i = 0; i < voices.length; i++) if (voices[i].state === 2) end(voices[i]); }\nfunction release() { var i; pedal = false; for (i = 0; i < voices.length; i++) if (voices[i].state) end(voices[i]); for (i = 0; i < 16; i++) channels[i] = { press: 0, slide: 0, bend: 0 }; wheel = 0; shake(); }\n/** Tremolo is one for all keys, as on the originals, so the strongest finger decides. */\nfunction shake() {\n  var s = wheel, i, v;\n  for (i = 0; i < voices.length; i++) { v = voices[i]; if (v.state === 1) s = Math.max(s, P.press_to === 2 ? v.push * Math.abs(P.press_amt) / 100 : 0, P.slide_to === 2 ? v.reach * Math.abs(P.slide_amt) / 100 : 0); }\n  if (s !== shaken) { shaken = s; outlet(1, \"shake\", s); }\n}\n/** Shows the latest note, at most 30 times a second while fingers move. */\nfunction look(v) {\n  var t = max.time, i;\n  if (!v && !(t - painted >= 33)) return;\n  for (i = 0; i < voices.length; i++) if (!v && voices[i].at === clock) v = voices[i];\n  if (!v || v.key < 0) return;\n  painted = t; outlet(3, [\"show\", \"note\", v.key, v.velocity || 0, v.push, v.reach]);\n}\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.\nfunction power(on) { on = !!on; if (on === awake) return; awake = on; release(); }\n\n// ---- controls and presets\nfunction param(id, value) {\n  P[id] = value;\n  if (id in PRESETS) recall(id, value); else send(id, value);\n}\nfunction send(id, value) {\n  if (VOICE[id]) { outlet(0, \"target\", 0); outlet(0, \"param\", id, value); }\n  if (BUS[id]) outlet(1, id, value);\n  if (id === \"press_to\" || id === \"press_amt\" || id === \"slide_to\" || id === \"slide_amt\") shake();\n}\n/** Turning one of the preset menus sets every other control. Live also sends the menus when a Set opens; those must leave the sound as it was saved,\n    so nothing happens before the device is ready, and nothing if the menu stands where it stood. */\nfunction recall(menu, value) {\n  var was = chosen[menu], id, i, sound;\n  chosen[menu] = value;\n  if (!ready || value === was || !value) return;\n  sound = {}; for (i = 0; i < SOUND.length; i++) sound[SOUND[i]] = PRESETS[menu][value - 1][i];\n  for (id in PRESETS) if (id !== menu && chosen[id]) { chosen[id] = P[id] = 0; outlet(2, [id, 0]); outlet(3, [\"param\", id, 0]); }\n  for (id in sound) { P[id] = sound[id]; outlet(2, [id, sound[id]]); outlet(3, [\"param\", id, sound[id]]); send(id, sound[id]); }\n}\n// live.thisdevice: the controls have sent their stored values. Send them once more, in case the sound was not there yet.\nfunction bang() { var id; for (id in P) if (!(id in PRESETS)) send(id, P[id]); ready = true; }\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 0
					},
					"varname": "script"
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
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						640,
						292,
						22
					],
					"text": "poly~ ct-tine_m-voice-9816135d.maxpat 16"
				}
			},
			{
				"box": {
					"id": "obj-13",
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
						690,
						166,
						22
					],
					"text": "gen~ @title tine_m-bus",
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
									"code": "// Electric Piano Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/tine_m/bus.genexpr\n// What follows the pickups, once for all keys: preamp, tone, speaker, tremolo, chorus, a small room and a ceiling. in1 and in2 are the sum of the keys at\n// twice the sample fast, first and second of every two samples. After three seconds of silence almost all of it stops.\n// Preamp: x / sqrt(1 + x^2), averaged over each step. Its antiderivative is sqrt(1 + x^2), so the average is (a + b) / (sqrt(1 + a^2) + sqrt(1 + b^2)).\n// Idea of averaging: Parker, Zavalishin, Le Bivic, DAFx-16. Halfband: Valenzuela and Constantinides, 1983.\n// Room: two allpasses into four delay lines that feed each other through a Householder matrix (Jot, 1991), 1.4 s to 60 dB down.\nall(x, a, x1, y1) {\n\treturn a * (x - y1) + x1;\n}\n// Straight up to 0.7, then bent so that it never passes 0.98.\nceiling(x) {\n\ta = abs(x);\n\tover = a - 0.7;\n\treturn a < 0.7 ? x : sign(x) * (0.7 + 0.28 * over / (over + 0.28));\n}\nParam drive(6, min=0, max=30);\nParam tone(0, min=-100, max=100);\nParam speaker(40, min=0, max=100);\nParam chorus(0, min=0, max=100);\nParam room(12, min=0, max=100);\nParam tremolo(25, min=0, max=100);\nParam speed(4.6, min=0.3, max=12);\nParam stereo(100, min=0, max=100);\nParam level(0, min=-24, max=12);\n// 0 to 1, sent by logic.js: how far pressure, slide or the mod wheel deepen the tremolo.\nParam shake(0, min=0, max=1);\nDelay left(samplerate * 0.03);\nDelay right(samplerate * 0.03);\nDelay ap1(samplerate * 0.02);\nDelay ap2(samplerate * 0.02);\nDelay d1(samplerate * 0.08);\nDelay d2(samplerate * 0.08);\nDelay d3(samplerate * 0.08);\nDelay d4(samplerate * 0.08);\nHistory quiet(1000000000);\nHistory last(0), root(1);\nHistory p0(0), p1(0), p2(0), p3(0), q0(0), q1(0), q2(0), q3(0);\nHistory dcx(0), dcy(0), split(0), b1(0), b2(0), rumble(0), roof(0);\nHistory count(0), turn(0), slow(0), shown(0), clock(0);\nHistory place(0), deep(0), pan(0), pulse(1), dpan(0), dpulse(0);\nHistory g_in(0), dg_in(0), g_out(0), dg_out(0), g_low(1), dlow(0), g_high(1), dhigh(0), box(0), dbox(0), wet(0), dwet(0), fresh(1);\nHistory ta(400), dta(0), tb(400), dtb(0);\nHistory f1(0), f2(0), f3(0), f4(0), hall(0), dhall(0), vol(1), dvol(0), kdamp(0);\nHistory kdc(1), ksplit(0), g(0.1), k1(1), krumble(0), kroof(0);\n\na = fixnan(in1);\nb = fixnan(in2);\nquiet = abs(a) + abs(b) > 0.000001 ? 0 : quiet + 1;\nawake = quiet < 3 * samplerate;\nl = 0;\nr = 0;\nif (awake) {\n\tcount = count - 1;\n\tif (count <= 0) {\n\t\tblock = 32;\n\t\tcount = block;\n\t\t// Every control glides: 15 ms, in straight lines between control steps.\n\t\tease = 1 - exp(-block / (0.015 * samplerate));\n\t\tper = (fresh ? 1 : ease) / block;\n\t\tpush_in = 0.25 * dbtoa(drive);\n\t\t// A firm single note stays about as loud, whatever the drive.\n\t\teven = 0.0651 / (0.35 * push_in / sqrt(1 + 0.1225 * push_in * push_in));\n\t\tdg_in = (push_in - g_in) * per;\n\t\tdg_out = (even - g_out) * per;\n\t\tdvol = (dbtoa(level) - vol) * per;\n\t\tdhall = (room * 0.01 - hall) * per;\n\t\tdlow = (dbtoa(-0.06 * tone) - g_low) * per;\n\t\tdhigh = (dbtoa(0.06 * tone) - g_high) * per;\n\t\tdbox = (speaker * 0.01 - box) * per;\n\t\tdwet = (chorus * 0.007 - wet) * per;\n\t\tdeep = deep + (min(tremolo * 0.01 + shake, 1) - deep) * (fresh ? 1 : ease);\n\t\t// Side to side the power stays the same; together both sides dip.\n\t\tturn = fract(turn + speed * block / samplerate);\n\t\tlfo = sin(twopi * turn);\n\t\twide = stereo * 0.01;\n\t\tdpan = (0.92 * deep * lfo * wide - pan) / block;\n\t\tdpulse = (1 - 0.5 * deep * (1 - lfo) * (1 - wide) - pulse) / block;\n\t\t// Chorus: two copies, a quarter turn apart.\n\t\tslow = fract(slow + 0.55 * block / samplerate);\n\t\tdta = (mstosamps(9 + 2.4 * sin(twopi * slow)) - ta) / block;\n\t\tdtb = (mstosamps(9 + 2.4 * cos(twopi * slow)) - tb) / block;\n\t\t// For the picture: the swing slowed down to one a second.\n\t\tclock = fract(clock + 1.1 * block / samplerate);\n\t\tshown = shown * exp(-block / (0.12 * samplerate));\n\t\tplace = shown * sin(twopi * clock);\n\t\tkdc = 1 - twopi * 14 / samplerate;\n\t\tksplit = 1 - exp(-twopi * 900 / samplerate);\n\t\tg = tan(pi * 3900 / samplerate);\n\t\tk1 = 1 / 1.35;\n\t\tkrumble = 1 - exp(-twopi * 85 / samplerate);\n\t\tkdamp = 1 - exp(-twopi * 4200 / samplerate);\n\t\tkroof = 1 - exp(-twopi * 6500 / samplerate);\n\t\tif (fresh) {\n\t\t\tpan = pan + dpan * block;\n\t\t\tdpan = 0;\n\t\t\tpulse = pulse + dpulse * block;\n\t\t\tdpulse = 0;\n\t\t\tta = ta + dta * block;\n\t\t\tdta = 0;\n\t\t\ttb = tb + dtb * block;\n\t\t\tdtb = 0;\n\t\t\tg_in = push_in;\n\t\t\tdg_in = 0;\n\t\t\tg_out = even;\n\t\t\tdg_out = 0;\n\t\t\tvol = dbtoa(level);\n\t\t\tdvol = 0;\n\t\t\thall = room * 0.01;\n\t\t\tdhall = 0;\n\t\t\tg_low = dbtoa(-0.06 * tone);\n\t\t\tdlow = 0;\n\t\t\tg_high = dbtoa(0.06 * tone);\n\t\t\tdhigh = 0;\n\t\t\tbox = speaker * 0.01;\n\t\t\tdbox = 0;\n\t\t\twet = chorus * 0.007;\n\t\t\tdwet = 0;\n\t\t\tfresh = 0;\n\t\t}\n\t}\n\tshown = max(shown, abs(a));\n\tg_in = g_in + dg_in;\n\tg_out = g_out + dg_out;\n\tg_low = g_low + dlow;\n\tg_high = g_high + dhigh;\n\tbox = box + dbox;\n\twet = wet + dwet;\n\thall = hall + dhall;\n\tvol = vol + dvol;\n\tpan = pan + dpan;\n\tpulse = pulse + dpulse;\n\n\t// Preamp, twice per sample, then back to the sample fast.\n\ta = a * g_in;\n\tra = sqrt(1 + a * a);\n\tya = (a + last) / (ra + root);\n\tb = b * g_in;\n\troot = sqrt(1 + b * b);\n\tyb = (b + a) / (root + ra);\n\tlast = b;\n\tn1 = all(yb, 0.066691629671, p0, p1);\n\tn2 = all(n1, 0.441964767273, p1, p2);\n\tn3 = all(n2, 0.795088603512, p2, p3);\n\tp0 = yb;\n\tp1 = n1;\n\tp2 = n2;\n\tp3 = n3;\n\tm1 = all(ya, 0.235677024895, q0, q1);\n\tm2 = all(m1, 0.634402037785, q1, q2);\n\tm3 = all(m2, 0.932599892113, q2, q3);\n\tq0 = ya;\n\tq1 = m1;\n\tq2 = m2;\n\tq3 = m3;\n\tx = 0.5 * (n3 + m3) * g_out;\n\tdcy = x - dcx + kdc * dcy;\n\tdcx = x;\n\n\t// Tone tips the balance around 900 Hz. The speaker has no deep bass, a bump near 3 kHz and little above 5.\n\tsplit = split + ksplit * (dcy - split);\n\tx = split * g_low + (dcy - split) * g_high;\n\thp = (x - (g + k1) * b1 - b2) / (1 + g * (g + k1));\n\tbp = g * hp + b1;\n\tlp = g * bp + b2;\n\tb1 = g * hp + bp;\n\tb2 = g * bp + lp;\n\trumble = rumble + krumble * (lp - rumble);\n\troof = roof + kroof * (1.15 * (lp - rumble) - roof);\n\tx = (x + (roof - x) * box) * pulse;\n\tl = x * sqrt(1 - pan);\n\tr = x * sqrt(1 + pan);\n}\nleft.write(l);\nright.write(r);\nta = ta + dta;\ntb = tb + dtb;\ncl = left.read(ta, interp=\"linear\");\ncr = right.read(tb, interp=\"linear\");\na = ap1.read(floor(0.0051 * samplerate), interp=\"none\");\nb = ap2.read(floor(0.0127 * samplerate), interp=\"none\");\ne1 = d1.read(floor(0.0373 * samplerate), interp=\"none\");\ne2 = d2.read(floor(0.0439 * samplerate), interp=\"none\");\ne3 = d3.read(floor(0.0533 * samplerate), interp=\"none\");\ne4 = d4.read(floor(0.0617 * samplerate), interp=\"none\");\nm = 0;\nn = 0;\nw1 = 0;\nw2 = 0;\nw3 = 0;\nw4 = 0;\nif (awake) {\n\tl = l * (1 - 0.43 * wet) + cl * wet;\n\tr = r * (1 - 0.43 * wet) + cr * wet;\n\tm = 0.5 * (l + r) + 0.6 * a;\n\tx = a - 0.6 * m;\n\tn = x + 0.6 * b;\n\tx = b - 0.6 * n;\n\tf1 = f1 + kdamp * (e1 - f1);\n\tf2 = f2 + kdamp * (e2 - f2);\n\tf3 = f3 + kdamp * (e3 - f3);\n\tf4 = f4 + kdamp * (e4 - f4);\n\tsum = 0.5 * (f1 + f2 + f3 + f4);\n\tw1 = 0.832 * (f1 - sum) + x;\n\tw2 = 0.805 * (f2 - sum) + x;\n\tw3 = 0.769 * (f3 - sum) - x;\n\tw4 = 0.738 * (f4 - sum) + x;\n\tk = 1 - 0.25 * hall;\n\tl = ceiling((l * k + 0.6 * (f1 + f3) * hall) * vol);\n\tr = ceiling((r * k + 0.6 * (f2 - f4) * hall) * vol);\n} else {\n\tcount = 0;\n\tfresh = 1;\n\tdta = 0;\n\tdtb = 0;\n\tshown = 0;\n\tplace = 0;\n\tf1 = 0;\n\tf2 = 0;\n\tf3 = 0;\n\tf4 = 0;\n}\nap1.write(m);\nap2.write(n);\nd1.write(w1);\nd2.write(w2);\nd3.write(w3);\nd4.write(w4);\nout1 = l;\nout2 = r;\n// For the display, looked at 30 times a second.\nout3 = place;\nout4 = shown;\n",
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
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						740,
						68,
						22
					],
					"text": "plugout~"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						620,
						740,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						620,
						770,
						145,
						22
					],
					"text": "prepend meter swing"
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						780,
						740,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						780,
						770,
						138,
						22
					],
					"text": "prepend meter size"
				}
			},
			{
				"box": {
					"id": "obj-19",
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
						1168,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-20",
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
						248,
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
					"id": "obj-21",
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
						458,
						6,
						54,
						157
					],
					"proportion": 0.5,
					"rounded": 6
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
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						518,
						6,
						154,
						157
					],
					"proportion": 0.5,
					"rounded": 6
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
						678,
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
						788,
						6,
						154,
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
						948,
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
						1058,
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
						253,
						8,
						196,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-28",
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
						251,
						127,
						98,
						14
					],
					"varname": "label_songs"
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
						351,
						127,
						98,
						14
					],
					"varname": "label_bands"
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
						251,
						31,
						98,
						14
					],
					"varname": "label_electronic"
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
						351,
						31,
						98,
						14
					],
					"varname": "label_hiphop"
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
						251,
						84,
						98,
						14
					],
					"varname": "label_ambient"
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
					"text": "Pickup",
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
						463,
						8,
						46,
						16
					]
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
					"text": "Type",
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
						461,
						127,
						48,
						14
					],
					"varname": "label_type"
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
					"text": "Hammer",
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
						523,
						8,
						146,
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
					"text": "Ring",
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
						683,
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
					"text": "Amp",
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
						793,
						8,
						146,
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
					"text": "Tremolo",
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
						953,
						8,
						96,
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
					"text": "Finger",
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
						1063,
						8,
						96,
						16
					]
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
						1061,
						127,
						48,
						14
					],
					"varname": "label_press_to"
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
						1111,
						127,
						48,
						14
					],
					"varname": "label_slide_to"
				}
			},
			{
				"box": {
					"id": "obj-42",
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
					"annotation": "Presets for house, techno, broken beats. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Warehouse Stab, Glass Pulse, Hollow Octave, Rubber Bass, Broken Toy, Night Drive. Default -.",
					"annotation_name": "Electronic",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						252,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Electronic",
							"parameter_enum": [
								"-",
								"Warehouse Stab",
								"Glass Pulse",
								"Hollow Octave",
								"Rubber Bass",
								"Broken Toy",
								"Night Drive"
							],
							"parameter_info": "Presets for house, techno, broken beats. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Warehouse Stab, Glass Pulse, Hollow Octave, Rubber Bass, Broken Toy, Night Drive. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Electronic",
							"parameter_mmax": 6,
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
					"id": "obj-43",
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
					"id": "obj-44",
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
					"annotation": "Presets for chords and basses for beats. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Dusty Loop, Velvet Chords, Slow Smoke, Low Reed Bass, Crate Reed, Sunday Keys. Default -.",
					"annotation_name": "Hip-Hop",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						352,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Hip-Hop",
							"parameter_enum": [
								"-",
								"Dusty Loop",
								"Velvet Chords",
								"Slow Smoke",
								"Low Reed Bass",
								"Crate Reed",
								"Sunday Keys"
							],
							"parameter_info": "Presets for chords and basses for beats. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Dusty Loop, Velvet Chords, Slow Smoke, Low Reed Bass, Crate Reed, Sunday Keys. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Hip-Hop",
							"parameter_mmax": 6,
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
					"id": "obj-45",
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
					"id": "obj-46",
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
					"annotation": "Presets for ambient and film. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Melted Chords, Swell by Touch, Frozen Lake, Fog Bells, Endless Hold, Iron Underwater. Default -.",
					"annotation_name": "Ambient",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						252,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Ambient",
							"parameter_enum": [
								"-",
								"Melted Chords",
								"Swell by Touch",
								"Frozen Lake",
								"Fog Bells",
								"Endless Hold",
								"Iron Underwater"
							],
							"parameter_info": "Presets for ambient and film. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Melted Chords, Swell by Touch, Frozen Lake, Fog Bells, Endless Hold, Iron Underwater. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Ambient",
							"parameter_mmax": 6,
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
					"id": "obj-47",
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
					"id": "obj-48",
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
					"annotation": "Presets for singer and band ballads, soul, pop. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Slow Ballad, Glassy Ballad, Gentle Reed, Round and Warm, Push to Growl, Music Box. Default -.",
					"annotation_name": "Songs",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						252,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Songs",
							"parameter_enum": [
								"-",
								"Slow Ballad",
								"Glassy Ballad",
								"Gentle Reed",
								"Round and Warm",
								"Push to Growl",
								"Music Box"
							],
							"parameter_info": "Presets for singer and band ballads, soul, pop. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Slow Ballad, Glassy Ballad, Gentle Reed, Round and Warm, Push to Growl, Music Box. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Songs",
							"parameter_mmax": 6,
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
					"id": "obj-49",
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
					"id": "obj-50",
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
					"annotation": "Presets for funk, rock, reggae, jazz. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Cuts Through, Dirty Funk, Reed Soul, Hand Mute Funk, Offbeat Reed, Amp on Fire. Default -.",
					"annotation_name": "Bands",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						352,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Bands",
							"parameter_enum": [
								"-",
								"Cuts Through",
								"Dirty Funk",
								"Reed Soul",
								"Hand Mute Funk",
								"Offbeat Reed",
								"Amp on Fire"
							],
							"parameter_info": "Presets for funk, rock, reggae, jazz. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Cuts Through, Dirty Funk, Reed Soul, Hand Mute Funk, Offbeat Reed, Amp on Fire. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Bands",
							"parameter_mmax": 6,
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
					"id": "obj-51",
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
					"id": "obj-52",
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
						200,
						46,
						16
					],
					"varname": "type",
					"parameter_enable": 1,
					"annotation": "Tine is a struck steel rod before a magnet: a bell on top, and it barks when hit hard. Reed is a steel tongue beside a charged plate: rounder, shorter, and it growls sooner. Counts from the next note. Choices: Tine, Reed. Default Tine.",
					"annotation_name": "Type",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						462,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Type",
							"parameter_enum": [
								"Tine",
								"Reed"
							],
							"parameter_info": "Tine is a struck steel rod before a magnet: a bell on top, and it barks when hit hard. Reed is a steel tongue beside a charged plate: rounder, shorter, and it growls sooner. Counts from the next note. Choices: Tine, Reed. Default Tine.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Type",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Type",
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
					"id": "obj-53",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						138,
						22
					],
					"text": "prepend param type"
				}
			},
			{
				"box": {
					"id": "obj-54",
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
					"varname": "distance",
					"parameter_enable": 1,
					"annotation": "Gap between pickup and tine. Close growls early, far is pure and mellow. The level stays about the same. Range 0.3 to 6 mm, default 1.4 mm.",
					"annotation_name": "Pickup Distance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						462,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pickup Distance",
							"parameter_exponent": 2.0,
							"parameter_info": "Gap between pickup and tine. Close growls early, far is pure and mellow. The level stays about the same. Range 0.3 to 6 mm, default 1.4 mm.",
							"parameter_initial": [
								1.4
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pickup Distance mm",
							"parameter_mmax": 6.0,
							"parameter_mmin": 0.3,
							"parameter_modmode": 3,
							"parameter_shortname": "Distance",
							"parameter_type": 0,
							"parameter_units": "mm",
							"parameter_unitstyle": 9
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
					"id": "obj-55",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						166,
						22
					],
					"text": "prepend param distance"
				}
			},
			{
				"box": {
					"id": "obj-56",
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
					"varname": "offset",
					"parameter_enable": 1,
					"annotation": "Height of the pickup over the resting tine. At 0 the note sounds an octave up and hollow. Away from 0 it gets rounder. Range -3 to 3 mm, default 0.5 mm.",
					"annotation_name": "Pickup Offset",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						462,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pickup Offset",
							"parameter_info": "Height of the pickup over the resting tine. At 0 the note sounds an octave up and hollow. Away from 0 it gets rounder. Range -3 to 3 mm, default 0.5 mm.",
							"parameter_initial": [
								0.5
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pickup Offset mm",
							"parameter_mmax": 3.0,
							"parameter_mmin": -3.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Offset",
							"parameter_type": 0,
							"parameter_units": "mm",
							"parameter_unitstyle": 9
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
					"id": "obj-57",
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
					"text": "prepend param offset"
				}
			},
			{
				"box": {
					"id": "obj-58",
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
					"varname": "hardness",
					"parameter_enable": 1,
					"annotation": "Hammer tip, from soft felt to worn hard rubber. Harder brings out the bell and a clearer attack. Playing harder adds to it. Range 0 to 100 %, default 45 %.",
					"annotation_name": "Hardness",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						522,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Hardness",
							"parameter_info": "Hammer tip, from soft felt to worn hard rubber. Harder brings out the bell and a clearer attack. Playing harder adds to it. Range 0 to 100 %, default 45 %.",
							"parameter_initial": [
								45
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Hardness %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Hardness",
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
					"id": "obj-59",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						265,
						166,
						22
					],
					"text": "prepend param hardness"
				}
			},
			{
				"box": {
					"id": "obj-60",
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
					"varname": "bell",
					"parameter_enable": 1,
					"annotation": "Level of the chime at the start of each note. At 0 the attack is soft and plain. Reeds have little of it. Range 0 to 200 %, default 80 %.",
					"annotation_name": "Bell",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						572,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Bell",
							"parameter_info": "Level of the chime at the start of each note. At 0 the attack is soft and plain. Reeds have little of it. Range 0 to 200 %, default 80 %.",
							"parameter_initial": [
								80
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Bell %",
							"parameter_mmax": 200.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Bell",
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
					"id": "obj-61",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						138,
						22
					],
					"text": "prepend param bell"
				}
			},
			{
				"box": {
					"id": "obj-62",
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
					"varname": "decay",
					"parameter_enable": 1,
					"annotation": "How long a held C2 (key 48) rings, to 60 dB down. Higher keys ring shorter, lower ones longer, reeds about half as long. Range 300 to 40000 ms, default 18000 ms.",
					"annotation_name": "Decay",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						682,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Decay",
							"parameter_exponent": 3.0,
							"parameter_info": "How long a held C2 (key 48) rings, to 60 dB down. Higher keys ring shorter, lower ones longer, reeds about half as long. Range 300 to 40000 ms, default 18000 ms.",
							"parameter_initial": [
								18000
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Decay ms",
							"parameter_mmax": 40000.0,
							"parameter_mmin": 300.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Decay",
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
					"id": "obj-63",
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
					"text": "prepend param decay"
				}
			},
			{
				"box": {
					"id": "obj-64",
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
					"varname": "fall",
					"parameter_enable": 1,
					"annotation": "How long the felt damper takes to stop a note after the key is let go, to 60 dB down. Range 30 to 8000 ms, default 190 ms.",
					"annotation_name": "Release",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						732,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Release",
							"parameter_exponent": 3.0,
							"parameter_info": "How long the felt damper takes to stop a note after the key is let go, to 60 dB down. Range 30 to 8000 ms, default 190 ms.",
							"parameter_initial": [
								190
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Release ms",
							"parameter_mmax": 8000.0,
							"parameter_mmin": 30.0,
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
					"id": "obj-65",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						138,
						22
					],
					"text": "prepend param fall"
				}
			},
			{
				"box": {
					"id": "obj-66",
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
					"varname": "action",
					"parameter_enable": 1,
					"annotation": "Thump of the hammer, and a softer one of the damper when you let go. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Key Noise",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						622,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Key Noise",
							"parameter_info": "Thump of the hammer, and a softer one of the damper when you let go. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Key Noise %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Key Noise",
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
					"id": "obj-67",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						152,
						22
					],
					"text": "prepend param action"
				}
			},
			{
				"box": {
					"id": "obj-68",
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
					"annotation": "How much playing harder changes level and tone. At 0 every note is alike and hard. Range 0 to 100 %, default 85 %.",
					"annotation_name": "Velocity",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						572,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Velocity",
							"parameter_info": "How much playing harder changes level and tone. At 0 every note is alike and hard. Range 0 to 100 %, default 85 %.",
							"parameter_initial": [
								85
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
					"id": "obj-69",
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
					"id": "obj-70",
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
					"varname": "wear",
					"parameter_enable": 1,
					"annotation": "How unevenly the keys are set up. Each key keeps its own small faults in pickup, bell, ring time and level. The pitch stays exact. Counts from the next note. Range 0 to 100 %, default 35 %.",
					"annotation_name": "Wear",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						522,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wear",
							"parameter_info": "How unevenly the keys are set up. Each key keeps its own small faults in pickup, bell, ring time and level. The pitch stays exact. Counts from the next note. Range 0 to 100 %, default 35 %.",
							"parameter_initial": [
								35
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wear %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Wear",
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
					"id": "obj-71",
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
					"text": "prepend param wear"
				}
			},
			{
				"box": {
					"id": "obj-72",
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
					"varname": "tune",
					"parameter_enable": 1,
					"annotation": "Transposes the keyboard. -12 is an octave lower. Counts at once, also for notes that ring. Range -24 to 24 st, default 0 st.",
					"annotation_name": "Tune",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						682,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tune",
							"parameter_info": "Transposes the keyboard. -12 is an octave lower. Counts at once, also for notes that ring. Range -24 to 24 st, default 0 st.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tune st",
							"parameter_mmax": 24.0,
							"parameter_mmin": -24.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Tune",
							"parameter_type": 1,
							"parameter_unitstyle": 7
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
					"id": "obj-73",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						355,
						138,
						22
					],
					"text": "prepend param tune"
				}
			},
			{
				"box": {
					"id": "obj-74",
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
					"varname": "drive",
					"parameter_enable": 1,
					"annotation": "Pushes the preamp. Low settings round off hard chords, high ones growl. One note stays about as loud. Range 0 to 30 dB, default 6 dB.",
					"annotation_name": "Drive",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						792,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Drive",
							"parameter_info": "Pushes the preamp. Low settings round off hard chords, high ones growl. One note stays about as loud. Range 0 to 30 dB, default 6 dB.",
							"parameter_initial": [
								6
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Drive dB",
							"parameter_mmax": 30.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Drive",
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
					"id": "obj-75",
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
					"text": "prepend param drive"
				}
			},
			{
				"box": {
					"id": "obj-76",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						290,
						46,
						48
					],
					"varname": "tone",
					"parameter_enable": 1,
					"annotation": "Tilts the balance around 900 Hz. Below 0 is warm, above 0 is bright. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Tone",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						892,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tone",
							"parameter_info": "Tilts the balance around 900 Hz. Below 0 is warm, above 0 is bright. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tone %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Tone",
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
					"id": "obj-77",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						138,
						22
					],
					"text": "prepend param tone"
				}
			},
			{
				"box": {
					"id": "obj-78",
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
					"varname": "speaker",
					"parameter_enable": 1,
					"annotation": "From the direct output at 0 to a small guitar cabinet at 100: no deep bass, more middle, less sizzle. Range 0 to 100 %, default 40 %.",
					"annotation_name": "Speaker",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						842,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Speaker",
							"parameter_info": "From the direct output at 0 to a small guitar cabinet at 100: no deep bass, more middle, less sizzle. Range 0 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Speaker %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Speaker",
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
					"id": "obj-79",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						159,
						22
					],
					"text": "prepend param speaker"
				}
			},
			{
				"box": {
					"id": "obj-80",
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
					"varname": "chorus",
					"parameter_enable": 1,
					"annotation": "Two slowly moving copies, left and right. Wide and soft. At 0 it is off. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Chorus",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						792,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chorus",
							"parameter_info": "Two slowly moving copies, left and right. Wide and soft. At 0 it is off. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chorus %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Chorus",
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
					"id": "obj-81",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						445,
						152,
						22
					],
					"text": "prepend param chorus"
				}
			},
			{
				"box": {
					"id": "obj-82",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						380,
						46,
						48
					],
					"varname": "room",
					"parameter_enable": 1,
					"annotation": "Amount of a small room around the speaker. Range 0 to 100 %, default 12 %.",
					"annotation_name": "Room",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						842,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Room",
							"parameter_info": "Amount of a small room around the speaker. Range 0 to 100 %, default 12 %.",
							"parameter_initial": [
								12
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Room %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Room",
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
					"id": "obj-83",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						138,
						22
					],
					"text": "prepend param room"
				}
			},
			{
				"box": {
					"id": "obj-84",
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
					"varname": "tremolo",
					"parameter_enable": 1,
					"annotation": "Depth of the slow pulse. Stereo decides whether it moves from side to side or in level. The mod wheel adds to it. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Tremolo",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						952,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tremolo",
							"parameter_info": "Depth of the slow pulse. Stereo decides whether it moves from side to side or in level. The mod wheel adds to it. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tremolo %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Tremolo",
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
					"id": "obj-85",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						159,
						22
					],
					"text": "prepend param tremolo"
				}
			},
			{
				"box": {
					"id": "obj-86",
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
					"varname": "speed",
					"parameter_enable": 1,
					"annotation": "Speed of the pulse. Needs Tremolo above 0. Range 0.3 to 12 Hz, default 4.6 Hz.",
					"annotation_name": "Tremolo Rate",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1002,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tremolo Rate",
							"parameter_exponent": 2.0,
							"parameter_info": "Speed of the pulse. Needs Tremolo above 0. Range 0.3 to 12 Hz, default 4.6 Hz.",
							"parameter_initial": [
								4.6
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tremolo Rate Hz",
							"parameter_mmax": 12.0,
							"parameter_mmin": 0.3,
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
					"id": "obj-87",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						445,
						145,
						22
					],
					"text": "prepend param speed"
				}
			},
			{
				"box": {
					"id": "obj-88",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						380,
						46,
						48
					],
					"varname": "stereo",
					"parameter_enable": 1,
					"annotation": "Tremolo from side to side at 100, both sides together at 0. Range 0 to 100 %, default 100 %.",
					"annotation_name": "Stereo",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						952,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Stereo",
							"parameter_info": "Tremolo from side to side at 100, both sides together at 0. Range 0 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Stereo %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Stereo",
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
					"id": "obj-89",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						445,
						152,
						22
					],
					"text": "prepend param stereo"
				}
			},
			{
				"box": {
					"id": "obj-90",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						800,
						380,
						46,
						16
					],
					"varname": "press_to",
					"parameter_enable": 1,
					"annotation": "What pressing a held pad does to that note. Growl moves the pickup closer and keeps it ringing. Hold never lets it die. Mute chokes it. Swell takes the hammer away and lets pressure bring the note in. Tremolo deepens the pulse of all notes. Choices: Growl, Hold, Tremolo, Mute, Swell. Default Growl.",
					"annotation_name": "Press To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1062,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press To",
							"parameter_enum": [
								"Growl",
								"Hold",
								"Tremolo",
								"Mute",
								"Swell"
							],
							"parameter_info": "What pressing a held pad does to that note. Growl moves the pickup closer and keeps it ringing. Hold never lets it die. Mute chokes it. Swell takes the hammer away and lets pressure bring the note in. Tremolo deepens the pulse of all notes. Choices: Growl, Hold, Tremolo, Mute, Swell. Default Growl.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press To",
							"parameter_mmax": 4,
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
					"id": "obj-91",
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
					"text": "prepend param press_to"
				}
			},
			{
				"box": {
					"id": "obj-92",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						380,
						46,
						48
					],
					"varname": "press_amt",
					"parameter_enable": 1,
					"annotation": "How strongly pressure acts. Below 0, Growl moves the pickup away and softens the note. Range -100 to 100 %, default 60 %.",
					"annotation_name": "Press Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1062,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press Depth",
							"parameter_info": "How strongly pressure acts. Below 0, Growl moves the pickup away and softens the note. Range -100 to 100 %, default 60 %.",
							"parameter_initial": [
								60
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
					"id": "obj-93",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						445,
						173,
						22
					],
					"text": "prepend param press_amt"
				}
			},
			{
				"box": {
					"id": "obj-94",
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
						380,
						46,
						16
					],
					"varname": "slide_to",
					"parameter_enable": 1,
					"annotation": "What moving a finger up the pad does, with MPE pads. Offset moves the pickup of that note, Bell brings its chime in, Tremolo deepens the pulse of all notes. Choices: Offset, Bell, Tremolo. Default Offset.",
					"annotation_name": "Slide To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1112,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide To",
							"parameter_enum": [
								"Offset",
								"Bell",
								"Tremolo"
							],
							"parameter_info": "What moving a finger up the pad does, with MPE pads. Offset moves the pickup of that note, Bell brings its chime in, Tremolo deepens the pulse of all notes. Choices: Offset, Bell, Tremolo. Default Offset.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide To",
							"parameter_mmax": 2,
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
					"id": "obj-95",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						445,
						166,
						22
					],
					"text": "prepend param slide_to"
				}
			},
			{
				"box": {
					"id": "obj-96",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						470,
						46,
						48
					],
					"varname": "slide_amt",
					"parameter_enable": 1,
					"annotation": "How strongly the position of the finger acts. Below 0 it acts the other way. Range -100 to 100 %, default 40 %.",
					"annotation_name": "Slide Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1112,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide Depth",
							"parameter_info": "How strongly the position of the finger acts. Below 0 it acts the other way. Range -100 to 100 %, default 40 %.",
							"parameter_initial": [
								40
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
					"id": "obj-97",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						535,
						173,
						22
					],
					"text": "prepend param slide_amt"
				}
			},
			{
				"box": {
					"id": "obj-98",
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
					"varname": "level",
					"parameter_enable": 1,
					"annotation": "Output level, after everything else. A ceiling behind it keeps every sound below full scale. Range -24 to 12 dB, default 0 dB.",
					"annotation_name": "Output",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						892,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Output",
							"parameter_info": "Output level, after everything else. A ceiling behind it keeps every sound below full scale. Range -24 to 12 dB, default 0 dB.",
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
					"id": "obj-99",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						535,
						145,
						22
					],
					"text": "prepend param level"
				}
			},
			{
				"box": {
					"id": "obj-100",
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
					"text": "route electronic hiphop ambient songs bands type distance offset hardness bell decay fall action touch wear tune drive tone speaker chorus room tremolo speed stereo press_to press_amt slide_to slide_amt level"
				}
			},
			{
				"box": {
					"id": "obj-101",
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
					"id": "obj-102",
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
					"id": "obj-103",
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
					"id": "obj-104",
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
					"id": "obj-105",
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
					"id": "obj-106",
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
					"id": "obj-107",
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
					"id": "obj-108",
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
					"id": "obj-109",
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
					"id": "obj-110",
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
					"id": "obj-111",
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
					"id": "obj-112",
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
					"id": "obj-113",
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
					"id": "obj-114",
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
					"id": "obj-115",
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
					"id": "obj-116",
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
					"id": "obj-117",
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
					"id": "obj-118",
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
					"id": "obj-119",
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
					"id": "obj-120",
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
					"id": "obj-121",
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
					"id": "obj-122",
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
					"id": "obj-123",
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
					"id": "obj-124",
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
					"id": "obj-125",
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
					"id": "obj-126",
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
					"id": "obj-127",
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
					"id": "obj-128",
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
					"id": "obj-129",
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
						"obj-13",
						0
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
						"obj-12",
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
						"obj-12",
						1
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
						"obj-13",
						2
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
						"obj-15",
						0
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
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						3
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
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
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
						"obj-43",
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
						"obj-43",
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
						"obj-44",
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
						"obj-45",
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
						"obj-45",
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
						"obj-46",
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
						"obj-47",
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
						"obj-47",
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
						"obj-48",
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
						"obj-49",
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
						"obj-49",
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
						"obj-50",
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
						"obj-51",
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
						"obj-51",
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
						"obj-52",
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
						"obj-53",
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
						"obj-53",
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
						"obj-54",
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
						"obj-55",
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
						"obj-55",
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
						"obj-56",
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
						"obj-57",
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
						"obj-57",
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
						"obj-58",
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
						"obj-59",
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
						"obj-59",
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
						"obj-60",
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
						"obj-61",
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
						"obj-61",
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
						"obj-62",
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
						"obj-63",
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
						"obj-63",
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
						"obj-64",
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
						"obj-65",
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
						"obj-65",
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
						"obj-66",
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
						"obj-67",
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
						"obj-67",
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
						"obj-68",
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
						"obj-69",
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
						"obj-69",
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
						"obj-70",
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
						"obj-71",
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
						"obj-71",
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
						"obj-72",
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
						"obj-73",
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
						"obj-73",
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
						"obj-74",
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
						"obj-75",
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
						"obj-75",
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
						"obj-76",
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
						"obj-77",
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
						"obj-77",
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
						"obj-78",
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
						"obj-79",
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
						"obj-79",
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
						"obj-80",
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
						"obj-81",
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
						"obj-81",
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
						"obj-82",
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
						"obj-83",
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
						"obj-83",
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
						"obj-84",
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
						"obj-85",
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
						"obj-85",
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
						"obj-86",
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
						"obj-87",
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
						"obj-87",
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
						"obj-88",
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
						"obj-89",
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
						"obj-89",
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
						"obj-90",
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
						"obj-91",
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
						"obj-91",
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
						"obj-92",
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
						"obj-93",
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
						"obj-93",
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
						"obj-94",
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
						"obj-95",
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
						"obj-95",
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
						"obj-96",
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
						"obj-97",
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
						"obj-97",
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
						"obj-98",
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
						"obj-99",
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
						"obj-99",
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
						"obj-101",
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
						"obj-42",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						1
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
						"obj-44",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						2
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
						"obj-103",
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
						"obj-100",
						3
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
						"obj-48",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						4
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
						"obj-105",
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
						"obj-100",
						5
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
						"obj-52",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						6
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
						"obj-107",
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
						"obj-100",
						7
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
						"obj-56",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						8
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
						"obj-109",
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
						"obj-100",
						9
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
						"obj-60",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						10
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
						"obj-62",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						11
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
						"obj-64",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						12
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
						"obj-66",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						13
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
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						14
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
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						15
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
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						16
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
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						17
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
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						18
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
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						19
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
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						20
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
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						21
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
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						22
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
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						23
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
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						24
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
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						25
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
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						26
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
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						27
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
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						28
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
						"obj-98",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-42": [
				"Electronic",
				"Electronic",
				0
			],
			"obj-44": [
				"Hip-Hop",
				"Hip-Hop",
				0
			],
			"obj-46": [
				"Ambient",
				"Ambient",
				0
			],
			"obj-48": [
				"Songs",
				"Songs",
				0
			],
			"obj-50": [
				"Bands",
				"Bands",
				0
			],
			"obj-52": [
				"Type",
				"Type",
				0
			],
			"obj-54": [
				"Pickup Distance mm",
				"Distance",
				0
			],
			"obj-56": [
				"Pickup Offset mm",
				"Offset",
				0
			],
			"obj-58": [
				"Hardness %",
				"Hardness",
				0
			],
			"obj-60": [
				"Bell %",
				"Bell",
				0
			],
			"obj-62": [
				"Decay ms",
				"Decay",
				0
			],
			"obj-64": [
				"Release ms",
				"Release",
				0
			],
			"obj-66": [
				"Key Noise %",
				"Key Noise",
				0
			],
			"obj-68": [
				"Velocity %",
				"Velocity",
				0
			],
			"obj-70": [
				"Wear %",
				"Wear",
				0
			],
			"obj-72": [
				"Tune st",
				"Tune",
				0
			],
			"obj-74": [
				"Drive dB",
				"Drive",
				0
			],
			"obj-76": [
				"Tone %",
				"Tone",
				0
			],
			"obj-78": [
				"Speaker %",
				"Speaker",
				0
			],
			"obj-80": [
				"Chorus %",
				"Chorus",
				0
			],
			"obj-82": [
				"Room %",
				"Room",
				0
			],
			"obj-84": [
				"Tremolo %",
				"Tremolo",
				0
			],
			"obj-86": [
				"Tremolo Rate Hz",
				"Rate",
				0
			],
			"obj-88": [
				"Stereo %",
				"Stereo",
				0
			],
			"obj-90": [
				"Press To",
				"Press To",
				0
			],
			"obj-92": [
				"Press Depth %",
				"Press",
				0
			],
			"obj-94": [
				"Slide To",
				"Slide To",
				0
			],
			"obj-96": [
				"Slide Depth %",
				"Slide",
				0
			],
			"obj-98": [
				"Output dB",
				"Output",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Type",
						"Pickup Distance mm",
						"Hardness %",
						"Bell %",
						"Drive dB",
						"Tremolo %",
						"Tremolo Rate Hz",
						"Decay ms"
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
					"name": "Touch",
					"parameters": [
						"Press To",
						"Press Depth %",
						"Slide To",
						"Slide Depth %",
						"Velocity %",
						"Release ms",
						"Key Noise %",
						"Wear %"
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
					"name": "Sound",
					"parameters": [
						"Pickup Offset mm",
						"Tone %",
						"Speaker %",
						"Chorus %",
						"Room %",
						"Stereo %",
						"Tune st",
						"Output dB"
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
