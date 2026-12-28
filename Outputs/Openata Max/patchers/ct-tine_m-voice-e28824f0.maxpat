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
			80,
			80,
			700,
			500
		],
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						40,
						89,
						22
					],
					"text": "route param"
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 0,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						10,
						40,
						22
					],
					"text": "in 1"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						20,
						270,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						20,
						60,
						82,
						22
					],
					"text": "unpack 0 0"
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"signal",
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						300,
						138,
						22
					],
					"text": "gen~ @title tine_m",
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
									"numoutlets": 3,
									"outlettype": [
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
									"code": "// Openata Electric Piano Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/tine_m/voice.genexpr\n// One key of an electric piano: a hammer, a tine or reed with its overtones, and what the pickup makes of it. Mono, at twice the sample\n// fast: out1 is the first of every two samples, out2 the second. bus.genexpr adds up all keys and goes on from there.\n//\n// Swing: four damped rotations, namely the note, the tone bar beside it, and two overtones. Ratios and ring times come from measurements\n// of our own (Inputs/research/11_legends_keys.md, 3.1).\n// Pickup: a magnet hears the change of (1 + u^2)^-1.5, a point pole seen from height u in units of its distance. A charged plate hears the\n// change of (1 + u^2)^-0.5 through a first-order loss at 2.3 kHz. Both changes are u * speed / (1 + u^2)^p, with p = 2.5 and 1.5, so the\n// bark is the bend of that curve. With 1.35 widths of swing, 0.26 off centre, it gives harmonics 2 to 6 of a real hard D3 within 2 dB.\n\n// A fixed number from -1 to 1 for each key, mostly small. No two keys of an old instrument are set up alike.\nquirk(n) {\n\treturn fract(abs(sin(n * 12.9898 + 4.1) * 43758.5453)) - fract(abs(sin(n * 78.233 + 1.7) * 24634.6345));\n}\nParam type(0, min=0, max=1);\nParam distance(1.4, min=0.3, max=6);\nParam offset(0.5, min=-3, max=3);\nParam hardness(45, min=0, max=100);\nParam bell(80, min=0, max=200);\nParam decay(18000, min=300, max=40000);\nParam fall(190, min=30, max=8000);\nParam action(25, min=0, max=100);\nParam touch(85, min=0, max=100);\nParam wear(35, min=0, max=100);\nParam tune(0, min=-24, max=24);\nParam press_to(0, min=0, max=4);\nParam press_amt(60, min=-100, max=100);\nParam slide_to(0, min=0, max=2);\nParam slide_amt(40, min=-100, max=100);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\n// For this key alone, sent by logic.js: pressure, position of the finger on the pad, bend in semitones.\nParam push(0, min=0, max=1);\nParam reach(0, min=0, max=1);\nParam lift(0, min=-60, max=60);\nHistory r1(0), i1(0), c1(1), s1(0);\nHistory r2(0), i2(0), c2(1), s2(0);\nHistory r3(0), i3(0), c3(1), s3(0);\nHistory r4(0), i4(0), c4(1), s4(0);\nHistory key(-1), hard(0), wait(0), alive(0), count(0), reed(0);\nHistory full(1), scaled(1), air(1), blow(0), left(0), contact(1);\nHistory pressed(0), reached(0), bent(0);\nHistory iw(0.5), diw(0), off(0), doff(0), chime(0), dchime(0);\nHistory odd_w(1), odd_o(0), odd_b(1), odd_t(1), odd_g(1), ratio3(7), ratio4(20);\nHistory ringing(0), loud(0), loss(1), heard(0), thump(0), low1(0), low2(0), dust(1);\n\n// Between two control steps everything moves in straight lines.\nblock = 64;\nhit = change(strike) != 0;\nlet_go = change(velocity > 0) < 0;\nhard = hit ? velocity / 127 : hard;\n// A voice taken from another key first fades for 3 ms; then the new note starts.\nwas = wait;\nwait = was > 0 ? was - 1 : hit && alive && pitch != key ? floor(0.003 * samplerate) : 0;\ngo = was == 1 || (hit && was == 0 && wait == 0);\nfresh = go && (pitch != key || !alive);\n\nif (go) {\n\tif (fresh) {\n\t\tr1 = 0; i1 = 0; r2 = 0; i2 = 0; r3 = 0; i3 = 0; r4 = 0; i4 = 0;\n\t\tlow1 = 0; low2 = 0; thump = 0; heard = 0;\n\t\tpressed = 0; reached = reach; bent = lift;\n\t}\n\tkey = pitch;\n\treed = type;\n\tworn = wear * 0.01;\n\todd_w = exp(0.3 * worn * quirk(key));\n\todd_o = 0.18 * worn * quirk(key + 200);\n\todd_b = exp(1.4 * worn * quirk(key + 400));\n\todd_t = exp(0.8 * worn * quirk(key + 600));\n\todd_g = exp(0.3 * worn * quirk(key + 800));\n\t// The weight at the tip of a real tine moves its overtones up from the 6.27 and 17.55 of a plain rod, less so at the top.\n\tratio3 = (reed ? 4.5 : 7.3 - 0.08 * clamp(key - 76, 0, 10)) * (1 + 0.03 * worn * quirk(key + 1000));\n\tratio4 = reed ? 14.2 : 2.78 * ratio3;\n\t// Swing in mm for a full blow. Short tines move less. Even without pressure a trace of the hammer stays under Swell.\n\tf0 = mtof(key + tune);\n\tfull = clamp(1.9 * pow(f0 / 130.81, -0.6), 0.12, 3.2);\n\t// So pickups are set nearer towards the treble, as a technician does to keep the keyboard even.\n\tscaled = pow(full / 1.9, reed ? 0.8 : 0.5);\n\t// Fine balance of the keyboard: a little less bass, more treble.\n\tair = exp(-0.35 * clamp((60 - key - tune) / 24, 0, 1.5)) + clamp((key + tune - 66) / 20, 0, 2);\n\tfeel = touch * 0.01;\n\tsoft = 1 - feel * (1 - pow(hard, 1.4));\n\tblow = soft * (press_to == 4 ? 1 - 0.0097 * abs(press_amt) : 1);\n\t// The harder the tip and the blow, the shorter the contact, and the more of the overtones it wakes.\n\ttip = clamp(hardness * 0.01 + 0.45 * feel * (hard - 0.7), 0, 1);\n\tcontact = max(min(0.0055 * exp(-2.9 * tip) * pow(f0 / 130.81, -0.55), 0.8 / f0) * samplerate, 6);\n\tleft = contact;\n\tthump = max(thump, action * 0.01 * blow);\n\talive = 1;\n\tcount = 0;\n}\nif (let_go) {\n\tthump = max(thump, alive ? 0.0025 * action : 0);\n\tcount = 0;\n}\nif (count <= 0) {\n\tcount = block;\n\tdown = velocity > 0;\n\tease = 1 - exp(-block / (0.008 * samplerate));\n\tpressed = pressed + (push - pressed) * ease;\n\treached = reached + (reach - reached) * ease;\n\tbent = bent + (lift - bent) * (1 - exp(-block / (0.003 * samplerate)));\n\tpress = pressed * press_amt * 0.01;\n\tlean = reached * slide_amt * 0.01;\n\tgrowl = press_to == 0 ? press : 0;\n\tgoal = down ? (press_to == 1 ? 0.7 * abs(press) : press_to == 4 ? 1.1 * abs(press) : 0) * full : 0;\n\n\t// Where the pickup of this key belongs, and how much of the bell it gets.\n\tnear = distance * exp(-1.9 * growl) * odd_w;\n\tgo_iw = 1 / (reed ? 0.4 * scaled * (near + 0.35) : scaled * near + 0.35);\n\tgo_off = (offset + (slide_to == 0 ? 2 * lean : 0) + odd_o) * scaled * (reed ? 0.97 : 1);\n\tgo_chime = max(bell * 0.01 + (slide_to == 1 ? 2 * lean : 0), 0) * odd_b;\n\tiw = fresh ? go_iw : iw;\n\toff = fresh ? go_off : off;\n\tchime = fresh ? go_chime : chime;\n\tease = min(block / (0.006 * samplerate), 1) / block;\n\tdiw = (go_iw - iw) * ease;\n\tdoff = (go_off - off) * ease;\n\tdchime = (go_chime - chime) * ease;\n\n\tswing = sqrt(r1 * r1 + i1 * i1) + sqrt(r2 * r2 + i2 * i2);\n\tbells = sqrt(r3 * r3 + i3 * i3) + sqrt(r4 * r4 + i4 * i4);\n\tringing = left > 0 || bells > 0.00003 * full;\n\talive = left > 0 || wait > 0 || thump > 0.0001 || swing + bells > 0.00003 * full || goal > 0;\n\tloud = alive ? max(swing / full, 0.001) : 0;\n\n\t// Ring times, to 60 dB down. Decay is that of key 48; the rest follows the measured curve.\n\tx = clamp((key - 60) / 12, -3, 4);\n\tcurve = reed ? 0.56 * exp(-0.4992 * (x + 1)) : exp(-0.2646 - x * (0.3416 + x * (0.0948 + 0.0178 * x)));\n\tt = decay * 0.001 * curve * odd_t * exp(-5 * (press_to == 3 ? abs(press) : 0));\n\tlasting = 1 / (1 - 0.95 * clamp(1.6 * growl, 0, 1));\n\tdamper = down ? 1000 : fall * 0.001;\n\tfast = 2 * samplerate;\n\tfade = -6.907755 / fast;\n\td1 = exp(fade / max(min(t * (reed ? 0.79 : 0.72) * lasting, damper), 0.005));\n\td2 = exp(fade / max(min(t * (reed ? 1.34 : 1.27) * lasting, damper), 0.005));\n\td3 = exp(fade / max(min(t * (reed ? 0.35 : 0.07), 0.5 * damper), 0.005));\n\td4 = exp(fade / max(min(t * 0.02, 0.5 * damper), 0.005));\n\t// Pressure can keep the tine moving, like a finger that never stops pushing a swing.\n\tmore = goal > swing ? 1 + (1 - swing / goal) * 55 / fast - fade / t : 1;\n\tr1 = r1 + (goal > 0 && swing < 0.001 * full ? 0.001 * full : 0);\n\t// A hammer that meets a tine still swinging widely also stops it, so fast repeats do not pile up.\n\tmore = more * (1 - min(0.004 * max(swing / (1.35 * full) - 1, 0), 0.004));\n\td1 = d1 * more;\n\td2 = d2 * more;\n\t// A reed swinging far is up to 6 cents flat.\n\thz = clamp(mtof(key + tune + bent), 10, 0.1 * fast) * (1 - (reed ? 0.0035 * min(swing * swing / (full * full), 1) : 0));\n\ta = twopi * hz / fast;\n\tc1 = d1 * cos(a);\n\ts1 = d1 * sin(a);\n\ta = a * 1.00015;\n\tc2 = d2 * cos(a);\n\ts2 = d2 * sin(a);\n\tc3 = d3 * cos(a * ratio3);\n\ts3 = d3 * sin(a * ratio3);\n\tc4 = d4 * cos(a * ratio4);\n\ts4 = d4 * sin(a * ratio4);\n\tloss = reed ? 1 - exp(-twopi * 2300 / fast) : 1;\n}\ncount = count - 1;\n\none = 0;\ntwo = 0;\nif (alive) {\n\tiw = iw + diw;\n\toff = off + doff;\n\tchime = chime + dchime;\n\tif (left > 0) {\n\t\tw = sin(pi * left / contact);\n\t\tforce = 2 / contact * w * w * full * blow * odd_g;\n\t\tleft = left - 1;\n\t\t// Overtones that would leave the band are left out.\n\t\ttop = 0.8 * samplerate;\n\t\tf0 = mtof(key + tune);\n\t\tr1 = r1 + force * (reed ? 1.15 : 1);\n\t\tr2 = r2 + force * (reed ? 0.12 : 0.28);\n\t\tr3 = r3 + force * (reed ? 0.012 : 0.17) * clamp(5 - 5 * f0 * ratio3 / top, 0, 1);\n\t\tr4 = r4 + force * (reed ? 0 : 0.05) * clamp(5 - 5 * f0 * ratio4 / top, 0, 1);\n\t}\n\t// Two steps. y is where the tip is, v how fast it moves, in units of the note's own angular speed.\n\ta = r1 * c1 - i1 * s1;\n\ti1 = r1 * s1 + i1 * c1;\n\tb = r2 * c2 - i2 * s2;\n\ti2 = r2 * s2 + i2 * c2;\n\tya = i1 + i2;\n\tva = a + b;\n\tr1 = a * c1 - i1 * s1;\n\ti1 = a * s1 + i1 * c1;\n\tr2 = b * c2 - i2 * s2;\n\ti2 = b * s2 + i2 * c2;\n\tyb = i1 + i2;\n\tvb = r1 + r2;\n\tif (ringing) {\n\t\ta = r3 * c3 - i3 * s3;\n\t\ti3 = r3 * s3 + i3 * c3;\n\t\tb = r4 * c4 - i4 * s4;\n\t\ti4 = r4 * s4 + i4 * c4;\n\t\tya = ya + chime * (i3 + i4);\n\t\tva = va + chime * (ratio3 * a + ratio4 * b);\n\t\tr3 = a * c3 - i3 * s3;\n\t\ti3 = a * s3 + i3 * c3;\n\t\tr4 = b * c4 - i4 * s4;\n\t\ti4 = b * s4 + i4 * c4;\n\t\tyb = yb + chime * (i3 + i4);\n\t\tvb = vb + chime * (ratio3 * r3 + ratio4 * r4);\n\t}\n\t// The pickup. Its make-up keeps the level about the same at every distance.\n\tgain = air * (reed ? 0.63 * iw + 1.2 : 1.05 * iw + 1.95);\n\tu = (ya - off) * iw;\n\tq = 1 + u * u;\n\tone = heard + loss * (gain * u * va / (q * sqrt(q) * (reed ? 1 : q)) - heard);\n\tu = (yb - off) * iw;\n\tq = 1 + u * u;\n\ttwo = one + loss * (gain * u * vb / (q * sqrt(q) * (reed ? 1 : q)) - one);\n\theard = two;\n\tif (thump > 0.0001) {\n\t\tdust = (dust * 16807) % 2147483647;\n\t\tk = 1 - exp(-twopi * 420 / samplerate);\n\t\tlow1 = low1 + (thump * (dust / 1073741823.5 - 1) - low1) * k;\n\t\tlow2 = low2 + (low1 - low2) * k;\n\t\tthump = thump * exp(-1 / (0.012 * samplerate));\n\t\tone = one + 2.5 * (low1 - 0.6 * low2);\n\t\ttwo = two + 2.5 * (low1 - 0.6 * low2);\n\t}\n\tif (wait > 0) {\n\t\tw = 0.5 - 0.5 * cos(pi * wait / (0.003 * samplerate));\n\t\tone = one * w;\n\t\ttwo = two * w;\n\t}\n}\nout1 = one;\nout2 = two;\nout3 = loud;\n",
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
							}
						]
					},
					"varname": "dsp"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						180,
						124,
						22
					],
					"text": "prepend velocity"
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						180,
						103,
						22
					],
					"text": "prepend pitch"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						300,
						100,
						47,
						22
					],
					"text": "sel 0"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						300,
						130,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"int",
						"int",
						"int"
					],
					"patching_rect": [
						420,
						560,
						75,
						22
					],
					"text": "thispoly~"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						500,
						160,
						75,
						22
					],
					"text": "mute 0, 1"
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						390,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						420,
						450,
						75,
						22
					],
					"text": "delay 100"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						560,
						420,
						40,
						22
					],
					"text": "stop"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						480,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						500,
						510,
						40,
						22
					],
					"text": "0"
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						420,
						510,
						75,
						22
					],
					"text": "delay 500"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						420,
						535,
						54,
						22
					],
					"text": "mute 1"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						130,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						20,
						500,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						120,
						530,
						54,
						22
					],
					"text": "mute 0"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "newobj",
					"numinlets": 5,
					"numoutlets": 4,
					"outlettype": [
						"int",
						"",
						"",
						"int"
					],
					"patching_rect": [
						300,
						160,
						145,
						22
					],
					"text": "counter 1 100000000"
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						300,
						200,
						110,
						22
					],
					"text": "prepend strike"
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						100,
						420,
						54,
						22
					],
					"text": "out~ 1"
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						180,
						420,
						54,
						22
					],
					"text": "out~ 2"
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						300,
						330,
						96,
						22
					],
					"text": "snapshot~ 20"
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"int"
					],
					"patching_rect": [
						300,
						360,
						75,
						22
					],
					"text": "> 0.00001"
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						300,
						390,
						47,
						22
					],
					"text": "sel 1"
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						340,
						420,
						40,
						22
					],
					"text": "1"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-1",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-1",
						1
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
						"obj-1",
						0
					],
					"destination": [
						"obj-3",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-3",
						1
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
						"obj-4",
						1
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
						"obj-5",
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
						"obj-7",
						0
					]
				}
			},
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
						"obj-4",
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
						"obj-8",
						1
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
						1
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
						1
					],
					"destination": [
						"obj-11",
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
						"obj-12",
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
						"obj-10",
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
						"obj-17",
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-15",
						1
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-3",
						0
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
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						1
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
						"obj-10",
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
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-22",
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
						"obj-23",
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
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						1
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
						"obj-5",
						2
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
						"obj-26",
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
						"obj-27",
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
						"obj-28",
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
						"obj-28",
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
						"obj-29",
						0
					],
					"destination": [
						"obj-10",
						0
					]
				}
			}
		]
	}
}