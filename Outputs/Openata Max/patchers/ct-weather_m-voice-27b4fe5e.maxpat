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
						159,
						22
					],
					"text": "gen~ @title weather_m",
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
									"code": "// Openata Wind & Rain Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/weather_m/voice.genexpr\nnodc(x) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = x - x1 + (1 - twopi * 5 / samplerate) * y1;\n\tx1 = x;\n\treturn y1;\n}\n// Wind: noise through three bands on the key, driven by one wandering wind speed. Rain: eight decaying tones, struck at random times.\n// Sources: A. Farnell, Designing Sound, MIT Press 2010 (one wind speed moves both level and pitch); K. van den Doel, \"Physically\n// based models for liquid sounds\", ACM Trans. Applied Perception 2(4), 2005 (a drop is a decaying sine whose pitch may rise);\n// S. K. Park and K. W. Miller, \"Random number generators: good ones are hard to find\", CACM 31(10), 1988; the filter is the usual\n// trapezoidal state-variable one (A. Simper, Cytomic technical papers, 2013). Gaps between drops are exponential: a Poisson process.\n//\n// The finger of this note: bend in semitones, storm (stronger wind), pour (more drops), clarity (moves Focus), glow (drops ring longer), air (moves Tone).\n// Cost: filters and drops get new coefficients every 16 samples. Wind that is turned off and rain that is turned off cost nothing.\n\n// The next random number. The same as (s * 16807) % 2147483647, but % is slow.\npark(s) {\n\tt = s * 16807;\n\treturn t - floor(t / 2147483647) * 2147483647;\n}\n// A smooth random path from -1 to 1. Each move takes 1 / hz seconds. fresh starts it again from its number.\nwander(hz, start, fresh) {\n\tHistory p(0);\n\tHistory a(0);\n\tHistory b(0);\n\tHistory s(1);\n\tp = fresh ? 0 : p + hz / samplerate;\n\tif (fresh) {\n\t\ta = start / 1073741823.5 - 1;\n\t\ts = park(start);\n\t\tb = s / 1073741823.5 - 1;\n\t} else if (p >= 1) {\n\t\tp = 0;\n\t\ta = b;\n\t\ts = park(s);\n\t\tb = s / 1073741823.5 - 1;\n\t}\n\treturn a + (b - a) * p * p * (3 - 2 * p);\n}\n// Glide with a shared coefficient, worked out in the slow block. Starts at its target.\nease(x, a) {\n\tHistory y(0);\n\tHistory live(0);\n\ty = live ? y + a * (x - y) : x;\n\tlive = 1;\n\treturn y;\n}\n// The same, but a note that starts in silence takes the level of its finger at once.\nlevel_of(x, a, jump) {\n\tHistory y(0);\n\tHistory live(0);\n\ty = live && !jump ? y + a * (x - y) : x;\n\tlive = 1;\n\treturn y;\n}\nParam wind(55, min=0, max=100);\nParam rain(70, min=0, max=100);\nParam focus(72, min=0, max=100);\nParam density(9, min=0.3, max=400);\nParam ring(700, min=3, max=4000);\nParam gusts(55, min=0, max=100);\nParam scatter(3, min=0, max=5);\nParam tone(7000, min=150, max=16000);\nParam rise(0, min=0, max=24);\nParam splash(25, min=0, max=100);\nParam pace(2.5, min=0.2, max=20);\nParam attack(0.5, min=0.005, max=10);\nParam release(2.5, min=0.02, max=20);\nParam touch(60, min=0, max=100);\nParam width(85, min=0, max=100);\nParam level(0, min=-24, max=12);\nParam seed(1, min=1, max=100);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam storm(0, min=-1, max=1);\nParam pour(0, min=-1, max=1);\nParam clarity(0, min=-1, max=1);\nParam glow(0, min=-1, max=1);\nParam air(0, min=-1, max=1);\nData high(8);\nData turn(8);\nData move(8);\nData place(8);\nHistory count(0), wait(1), dice(1), slot(0), seedling(1);\nHistory open(0), shut(0), heard(0), drizzle(0), envelope(0);\nHistory airM(0), airS(0);\nHistory kk(1), cut(0), even(0), glide(0), opening(0), fading(1), drying(0), strong(1), gain(0), hz(0), quick(0);\nHistory falls(0), ringing(100), number(1), wet(0), gale(0);\nHistory g1(0), d1(0), l1(0), g2(0), d2(0), l2(0), g3(0), d3(0), l3(0);\n// Where the finger of this note is, after a glide.\nHistory bent(0), f_storm(0), f_pour(0), f_clarity(0), f_glow(0), f_air(0);\n// The three bands, and the eight drops: each is a point (a, b) that turns and shrinks. A new hit adds to what still rings, so it cannot click.\nHistory p1(0), q1(0), p2(0), q2(0), p3(0), q3(0);\nHistory a1(0), b1(0);\nHistory a2(0), b2(0);\nHistory a3(0), b3(0);\nHistory a4(0), b4(0);\nHistory a5(0), b5(0);\nHistory a6(0), b6(0);\nHistory a7(0), b7(0);\nHistory a8(0), b8(0);\n\nstruck = change(strike) != 0;\nfresh = struck && max(open, shut) < 0.0001;\nheld = velocity > 0;\nheard = struck ? 1 - touch * 0.01 * (1 - velocity / 127) : heard;\nnumber = struck ? (1 + seed * 7919 + pitch * 104729) * 16807 % 2147483647 : number;\nspeed = wander(1 / pace, number, struck);\nflutter = wander(2.7 / pace, number + 1, struck);\nclear = ease(focus * 0.01, glide);\n\n// Slow work, every 16 samples: the finger, the three bands, and the pitch and loss of the drops, which may climb and follow the finger.\nif (struck || count == 0) {\n\tglide = 1 - exp(-1000 / (15 * samplerate));\n\t// The finger glides: bend in 4 ms, the rest in 10 ms. A new note takes both as they are.\n\tnear = 1 - exp(-16 * 1000 / (4 * samplerate));\n\tfar = struck ? 1 : 1 - exp(-16 * 1000 / (10 * samplerate));\n\tshift = exp2(struck ? 0 : near * (bend - bent) / 12);\n\tbent = struck ? bend : bent + near * (bend - bent);\n\tf_storm = f_storm + far * (storm - f_storm);\n\tf_pour = f_pour + far * (pour - f_pour);\n\tf_clarity = f_clarity + far * (clarity - f_clarity);\n\tf_glow = f_glow + far * (glow - f_glow);\n\tf_air = f_air + far * (air - f_air);\n\topening = 1 - exp(-2.302585 / (attack * samplerate));\n\tquick = 1 - exp(-1000 / (2 * samplerate));\n\tfading = exp(-6.907755 / (release * samplerate));\n\tdrying = exp(-1000 / (2.5 * samplerate));\n\tfocused = clamp(clear + f_clarity, 0, 1);\n\t// The level of the wind follows its speed, by up to 24 dB.\n\tblow = min(gusts * 0.01 * (0.75 * speed + 0.25 * flutter) + 0.5 * f_storm, 1.2);\n\tstrong = 0.3 * exp2(2 * blow);\n\tgain = 0.23 * dbtoa(level);\n\thz = 440 * exp2((pitch - 69 + bent) / 12);\n\tkk = 1 / (0.6 * pow(110, focused));\n\tif (gale > 0 || wind > 0 || f_storm > 0) {\n\t\t// Free wind changes its pitch with its speed. Focus ties it to the key and its two next harmonics.\n\t\tsway = hz * exp2(2 * blow * (1 - focused));\n\t\tf = clamp(sway * 1, 20, 0.4 * samplerate);\n\t\tg1 = tan(pi * f / samplerate);\n\t\td1 = 1 / (1 + g1 * (g1 + kk));\n\t\t// Noise through a narrow band is quiet. This makes every band equally loud.\n\t\tl1 = sqrt(0.955 * samplerate / (f * kk)) * 1;\n\t\tf = clamp(sway * 2, 20, 0.4 * samplerate);\n\t\tg2 = tan(pi * f / samplerate);\n\t\td2 = 1 / (1 + g2 * (g2 + kk));\n\t\tl2 = sqrt(0.955 * samplerate / (f * kk)) * 0.4;\n\t\tf = clamp(sway * 3, 20, 0.4 * samplerate);\n\t\tg3 = tan(pi * f / samplerate);\n\t\td3 = 1 / (1 + g3 * (g3 + kk));\n\t\tl3 = sqrt(0.955 * samplerate / (f * kk)) * 0.22;\n\t}\n\tringing = clamp(ring * exp2(3 * f_glow), 3, 16000);\n\tfalls = density * exp2(4 * f_pour);\n\tclimb = exp2(rise / 12 * 16000 / (samplerate * ringing)) * shift;\n\tshrink = exp(-6907.755 / (ringing * samplerate));\n\tfor (i = 0; i < 8; i += 1) {\n\t\tf = min(peek(high, i) * climb, 0.42 * samplerate);\n\t\tpoke(high, f, i);\n\t\tw = twopi * f / samplerate;\n\t\tpoke(turn, shrink * cos(w), i);\n\t\tpoke(move, shrink * sin(w), i);\n\t}\n\tcut = 1 - exp(-twopi * min(tone * exp2(3 * f_air), 0.45 * samplerate) / samplerate);\n\t// Many long drops pile up. Their power goes with the number that ring at once.\n\teven = 1 / sqrt(1 + falls * ringing * 0.001 / 7);\n}\n// The wind swells in, the rain is there at once; both fade together.\nopen = held ? open + (heard - open) * opening : open * fading;\nshut = held ? shut + (heard - shut) * quick : shut * fading;\ncount = count >= 15 ? 0 : count + 1;\n\n// Rain. wait counts down in drops, not in seconds, so Density may change at any time.\ndice = struck ? number : dice;\nwait = struck ? 0 : wait - falls / samplerate;\nforce = 0;\nif (wait <= 0 && (held || shut > 0.0001)) {\n\tslot = slot >= 7 ? 0 : slot + 1;\n\tdice = park(dice);\n\twait = max(wait, -1) - log(dice / 2147483647);\n\tdice = park(dice);\n\tup = struck ? 0 : dice / 2147483647 * scatter;\n\t// The nearest octave or fifth above the key.\n\trung = floor(up * 2 + 0.5) * 0.5;\n\ttuned = min(floor(rung) + (rung > floor(rung) ? 0.5849625 : 0), scatter);\n\tf = min(hz * exp2(mix(up, tuned, clamp(clear + f_clarity, 0, 1))), 0.42 * samplerate);\n\tpoke(high, f, slot);\n\tw = twopi * f / samplerate;\n\tpoke(turn, exp(-6907.755 / (ringing * samplerate)) * cos(w), slot);\n\tpoke(move, exp(-6907.755 / (ringing * samplerate)) * sin(w), slot);\n\tdice = park(dice);\n\tpoke(place, struck ? 0 : dice / 1073741823.5 - 1, slot);\n\t// Small drops are the most common.\n\tdice = park(dice);\n\tforce = struck ? 1 : 0.12 + 0.88 * pow(dice / 2147483647, 2.5);\n}\n// Two independent noises from the upper and the lower digits of one random number.\nseedling = struck ? number : park(seedling);\ngrain = seedling / 1073741823.5 - 1;\nother = 2 * fract(seedling / 32768) - 1;\nwet = level_of(clamp(rain * 0.01 + 0.3 * f_pour, 0, 1), glide, fresh) * shut;\ndropM = 0;\ndropS = 0;\nif (wet > 0 || rain > 0) {\n\tx = force * even;\n\tc = peek(turn, 0);\n\ts = peek(move, 0);\n\ty = c * a1 - s * b1 + (slot == 0 ? x : 0);\n\tb1 = s * a1 + c * b1;\n\ta1 = y;\n\tc = peek(turn, 1);\n\ts = peek(move, 1);\n\ty = c * a2 - s * b2 + (slot == 1 ? x : 0);\n\tb2 = s * a2 + c * b2;\n\ta2 = y;\n\tc = peek(turn, 2);\n\ts = peek(move, 2);\n\ty = c * a3 - s * b3 + (slot == 2 ? x : 0);\n\tb3 = s * a3 + c * b3;\n\ta3 = y;\n\tc = peek(turn, 3);\n\ts = peek(move, 3);\n\ty = c * a4 - s * b4 + (slot == 3 ? x : 0);\n\tb4 = s * a4 + c * b4;\n\ta4 = y;\n\tc = peek(turn, 4);\n\ts = peek(move, 4);\n\ty = c * a5 - s * b5 + (slot == 4 ? x : 0);\n\tb5 = s * a5 + c * b5;\n\ta5 = y;\n\tc = peek(turn, 5);\n\ts = peek(move, 5);\n\ty = c * a6 - s * b6 + (slot == 5 ? x : 0);\n\tb6 = s * a6 + c * b6;\n\ta6 = y;\n\tc = peek(turn, 6);\n\ts = peek(move, 6);\n\ty = c * a7 - s * b7 + (slot == 6 ? x : 0);\n\tb7 = s * a7 + c * b7;\n\ta7 = y;\n\tc = peek(turn, 7);\n\ts = peek(move, 7);\n\ty = c * a8 - s * b8 + (slot == 7 ? x : 0);\n\tb8 = s * a8 + c * b8;\n\ta8 = y;\n\tdrizzle = max(drizzle * drying, x);\n\tpatter = drizzle * splash * 0.01 * 0.8;\n\tdropM = (b1 + b2 + b3 + b4 + b5 + b6 + b7 + b8 + patter * grain) * wet;\n\tdropS = (b1 * peek(place, 0) + b2 * peek(place, 1) + b3 * peek(place, 2) + b4 * peek(place, 3) + b5 * peek(place, 4) + b6 * peek(place, 5) + b7 * peek(place, 6) + b8 * peek(place, 7) + patter * other) * wet;\n}\n\n// Wind: three band-passes with a gain of 1 at their centres. g is tan(pi f / samplerate), kk is 1 / Q.\ngale = level_of(clamp(wind * 0.01 + 0.6 * f_storm, 0, 1.3), glide, fresh) * open * strong;\nblownM = 0;\nblownS = 0;\nif (gale > 0 || wind > 0) {\n\th = (grain - (g1 + kk) * p1 - q1) * d1;\n\tm = g1 * h + p1;\n\tt = g1 * m + q1;\n\tp1 = g1 * h + m;\n\tq1 = g1 * m + t;\n\tv1 = kk * m * l1;\n\th = (other - (g2 + kk) * p2 - q2) * d2;\n\tm = g2 * h + p2;\n\tt = g2 * m + q2;\n\tp2 = g2 * h + m;\n\tq2 = g2 * m + t;\n\tv2 = kk * m * l2;\n\th = (grain - (g3 + kk) * p3 - q3) * d3;\n\tm = g3 * h + p3;\n\tt = g3 * m + q3;\n\tp3 = g3 * h + m;\n\tq3 = g3 * m + t;\n\tv3 = kk * m * l3;\n\tblownM = (v1 + 0.7 * v2 + v3) * gale;\n\tblownS = (0.45 * v2 - 0.7 * v3) * gale;\n}\nairM = airM + cut * (dropM + blownM - airM);\nairS = airS + cut * (dropS + blownS - airS);\nout = ease(gain, glide);\nside = nodc(airS) * ease(width * 0.01, glide);\nmiddle = nodc(airM);\nout1 = (middle + side) * out;\nout2 = (middle - side) * out;\nenvelope = max(open, shut);\nout3 = envelope;\n",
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