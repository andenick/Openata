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
						145,
						22
					],
					"text": "gen~ @title anvil_m",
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
									"code": "// Openata Bells & Mallets Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/anvil_m/voice.genexpr\n// Sixteen decaying partials, set ringing by a mallet and by noise. Shape moves their frequencies between five objects.\n// Sources: J.-M. Adrien, \"The missing link: modal synthesis\", in Representations of Musical Signals, MIT Press 1991 (the method);\n// N. H. Fletcher and T. D. Rossing, The Physics of Musical Instruments, 2nd ed. 1998 (partials of the stiff string, the free bar,\n// the undercut marimba bar, the bell and the membrane; mallet contact); S. K. Park and K. W. Miller, \"Random number generators:\n// good ones are hard to find\", CACM 31(10), 1988 (the noise). For every object, Position uses the mode shapes of a string.\n//\n// The finger of this note: bend in semitones, scrub (rubs), morph (moves Shape), glow (rings longer or is damped), edge (brighter or duller).\n// Cost: the partials stand in four groups. A group that is not heard, because its partials lie above the audible range or have died away, is\n// left out. One partial gets its coefficients worked out every 4 samples, and all of them when a note starts.\n\n// Glide with a shared coefficient. Starts at its target.\nease(x, a) {\n\tHistory y(0);\n\tHistory live(0);\n\ty = live ? y + a * (x - y) : x;\n\tlive = 1;\n\treturn y;\n}\n// The next random number. The same as (s * 16807) % 2147483647, but % is slow.\npark(s) {\n\tt = s * 16807;\n\treturn t - floor(t / 2147483647) * 2147483647;\n}\nParam shape(25, min=0, max=100);\nParam decay(4, min=0.05, max=20);\nParam material(70, min=0, max=100);\nParam hard(62, min=0, max=100);\nParam place(21, min=2, max=50);\nParam rub(0, min=0, max=100);\nParam slack(0, min=0, max=12);\nParam release(1.5, min=0.03, max=20);\nParam grit(15, min=0, max=100);\nParam touch(70, min=0, max=100);\nParam tune(0, min=-12, max=12);\nParam width(55, min=0, max=100);\nParam level(0, min=-24, max=12);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam scrub(0, min=-1, max=1);\nParam morph(0, min=-1, max=1);\nParam glow(0, min=-1, max=1);\nParam edge(0, min=-1, max=1);\n// log2 of the partial's frequency over the lowest: 16 for each of string, marimba, bar, bell, drumhead.\nData table(80);\nData turn(16);\nData move(16);\nData feed(16);\nHistory ready(0);\nHistory glide(0);\nHistory fading(0);\nHistory quick4(0);\nHistory quick64(0);\nHistory root(1);\nHistory count(0);\nHistory n(1000000000);\nHistory lift(0);\nHistory heard(0);\nHistory contact(100);\nHistory norm(0);\nHistory brush(0);\nHistory seed(1);\nHistory env(0);\nHistory dull(0);\nHistory fade(0);\nHistory rubbed(0);\nHistory blur(0);\nHistory gain(0);\nHistory firm(0);\nHistory steep(0);\nHistory longer(1);\nHistory rubbing(0);\n// Where the finger of this note is, after a glide.\nHistory bent(0);\nHistory f_morph(0);\nHistory f_scrub(0);\nHistory f_glow(0);\nHistory f_edge(0);\n// The partials: each is a point (a, b) that turns and shrinks. Its speed may change at any time without a click.\nHistory a1(0);\nHistory b1(0);\nHistory a2(0);\nHistory b2(0);\nHistory a3(0);\nHistory b3(0);\nHistory a4(0);\nHistory b4(0);\nHistory a5(0);\nHistory b5(0);\nHistory a6(0);\nHistory b6(0);\nHistory a7(0);\nHistory b7(0);\nHistory a8(0);\nHistory b8(0);\nHistory a9(0);\nHistory b9(0);\nHistory a10(0);\nHistory b10(0);\nHistory a11(0);\nHistory b11(0);\nHistory a12(0);\nHistory b12(0);\nHistory a13(0);\nHistory b13(0);\nHistory a14(0);\nHistory b14(0);\nHistory a15(0);\nHistory b15(0);\nHistory a16(0);\nHistory b16(0);\nHistory on2(0);\nHistory on3(0);\nHistory on4(0);\n\nif (ready == 0) {\n\tfor (k = 1; k <= 16; k += 1) {\n\t\t// Roots of cos(x) cosh(x) = 1 for the free bar. From the second on they are odd multiples of pi / 2 to 4 decimals.\n\t\tx1 = k == 1 ? 4.730041 : (k + 0.5) * pi;\n\t\tpoke(table, log2(k * sqrt((1 + 0.0002 * k * k) / 1.0002)), k - 1);\n\t\tpoke(table, k == 1 ? 0 : k == 2 ? 2 : log2(10 * (x1 / 10.995608) * (x1 / 10.995608)), k + 15);\n\t\tpoke(table, 2 * log2(x1 / 4.730041), k + 31);\n\t\t// The last partials of the bell continue its spacing.\n\t\tpoke(table, log2(k == 1 ? 1 : k == 2 ? 1.183 : k == 3 ? 1.506 : k == 4 ? 2 : k == 5 ? 2.514 : k == 6 ? 2.662 : k == 7 ? 3.011 : k == 8 ? 4.166 : k == 9 ? 5.433 : k == 10 ? 6.796 : k == 11 ? 8.215 : 8.215 * pow(1.19, k - 11)), k + 47);\n\t\t// Zeros of the Bessel functions over the first of them.\n\t\tpoke(table, log2((k == 1 ? 2.404826 : k == 2 ? 3.831706 : k == 3 ? 5.135622 : k == 4 ? 5.520078 : k == 5 ? 6.380162 : k == 6 ? 7.015587 : k == 7 ? 7.588342 : k == 8 ? 8.417244 : k == 9 ? 8.653728 : k == 10 ? 8.771484 : k == 11 ? 9.761023 : k == 12 ? 9.936110 : k == 13 ? 10.173468 : k == 14 ? 11.064709 : k == 15 ? 11.086370 : 11.619841) / 2.404826), k + 63);\n\t}\n\tglide = 1 - exp(-1000 / (15 * samplerate));\n\tfading = exp(-1000 / (12 * samplerate));\n\tquick4 = 1 - exp(-4 * 1000 / (4 * samplerate));\n\tquick64 = 1 - exp(-64 * 1000 / (10 * samplerate));\n\troot = sqrt(samplerate);\n\tready = 1;\n}\nstruck = change(strike) != 0;\nform = ease(shape * 0.04, glide);\nheld = velocity > 0;\nheard = struck ? 1 - touch * 0.01 * (1 - velocity / 127) : heard;\nseed = struck ? 1 + pitch * 7919 + velocity * 104729 : seed;\nlift = struck ? heard * heard : lift * (1 - 14 / samplerate);\nn = struck ? 0 : n + 1;\n\n// The finger and the controls that need slow functions, every 64 samples. A new note takes them as they are.\nif (struck || count == 0) {\n\tk = struck ? 1 : quick64;\n\tf_morph = f_morph + k * (morph - f_morph);\n\tf_scrub = f_scrub + k * (scrub - f_scrub);\n\tf_glow = f_glow + k * (glow - f_glow);\n\tf_edge = f_edge + k * (edge - f_edge);\n\trubbing = clamp(rub * 0.01 + f_scrub, 0, 1);\n\tlonger = exp2((f_glow > 0 ? -3 : -7) * f_glow);\n\tfirm = clamp(hard * 0.01 + 0.5 * f_edge, 0, 1);\n\tsteep = 2 - 0.02 * clamp(material + 70 * f_edge, 0, 100);\n\tblur = 1 - exp(-twopi * 700 * pow(20, firm) / samplerate);\n\tgain = 0.16 * dbtoa(level);\n}\nif (struck || fract(count * 0.25) == 0) {\n\tfrom = struck ? 0 : count * 0.25;\n\tto = struck ? 16 : from + 1;\n\tbent = struck ? bend : bent + quick4 * (bend - bent);\n\thz = min(440 * exp2((pitch + tune - 69 + bent + slack * lift) / 12), 0.4 * samplerate);\n\t// Loss a second at the lowest partial, and how much faster the higher ones lose.\n\tloss = 6.907755 / decay * sqrt(hz / 261.6256) * longer;\n\tdamper = held ? 0 : 6.907755 / release;\n\tplace16 = clamp(form + 4 * f_morph, 0, 4);\n\tleft = min(floor(place16), 3);\n\tpart = place16 - left;\n\ttouching = 0;\n\tsum = 0;\n\tif (struck) {\n\t\t// Mallet contact in ms, 8 for felt and 0.05 for steel, but never so long that the lowest partial is lost.\n\t\ttouching = min(8 * pow(0.00625, firm * (0.35 + 0.65 * heard)), 700 / hz);\n\t}\n\tfor (i = from; i < to; i += 1) {\n\t\tabove = mix(peek(table, left * 16 + i), peek(table, left * 16 + 16 + i), part);\n\t\tf = hz * exp2(above);\n\t\tr = exp(-min(loss * exp2(steep * above) + damper, 3000) / samplerate);\n\t\tw = twopi * f / samplerate;\n\t\tpoke(turn, r * cos(w), i);\n\t\tpoke(move, r * sin(w), i);\n\t\t// Partials fade out between 15 and 19 kHz, so that none can fold back.\n\t\tg = sin(pi * (i + 1) * place * 0.01) * exp2(-0.3 * above) * clamp((min(19000, 0.46 * samplerate) - f) / 4000, 0, 1);\n\t\tpoke(feed, g, i);\n\t\tu = f * touching * 0.001;\n\t\tg = g / (1 + 1.5 * u * u);\n\t\tsum += g * g;\n\t}\n\tif (struck) {\n\t\tcontact = max(touching * 0.001 * samplerate, 2);\n\t\t// A harder mallet wakes more partials. This keeps the loudness about even.\n\t\tnorm = 1 / sqrt(max(sum, 0.001));\n\t}\n\trubbed = sqrt(2 * loss / samplerate);\n}\n\n// The mallet: one raised cosine with an area of 1. Then the noises, the same for every equal hit.\nfade = struck ? 1 : fade * fading;\nbrush = brush + 8 / samplerate * (held * rubbing - brush);\nnoisy = fade * grit > 0.000000000001 || brush > 0.000000000001;\nbusy = n < contact || noisy;\nx = 0;\nscrape = 0;\nif (busy) {\n\thit = 0;\n\tif (n < contact) {\n\t\thit = (1 - cos(twopi * (n + 0.5) / contact)) / contact;\n\t}\n\tif (noisy) {\n\t\tseed = park(seed);\n\t\tgrain = seed / 1073741823.5 - 1;\n\t\tdull = struck ? 0 : dull + blur * (grain - dull);\n\t\tscrape = dull * grit * 0.01 * fade;\n\t}\n\tx = norm * heard * heard * (hit + scrape * 7 / root + dull * brush * rubbed * 1.7);\n}\nif (struck || count == 0) {\n\t// A group is heard while it is fed or still rings above -240 dB.\n\ton2 = busy && abs(peek(feed, 4)) + abs(peek(feed, 5)) + abs(peek(feed, 6)) + abs(peek(feed, 7)) > 0 || abs(a5) + abs(b5) + abs(a6) + abs(b6) + abs(a7) + abs(b7) + abs(a8) + abs(b8) > 0.000000000001;\n\ton3 = busy && abs(peek(feed, 8)) + abs(peek(feed, 9)) + abs(peek(feed, 10)) + abs(peek(feed, 11)) > 0 || abs(a9) + abs(b9) + abs(a10) + abs(b10) + abs(a11) + abs(b11) + abs(a12) + abs(b12) > 0.000000000001;\n\ton4 = busy && abs(peek(feed, 12)) + abs(peek(feed, 13)) + abs(peek(feed, 14)) + abs(peek(feed, 15)) > 0 || abs(a13) + abs(b13) + abs(a14) + abs(b14) + abs(a15) + abs(b15) + abs(a16) + abs(b16) > 0.000000000001;\n}\ncount = count >= 63 ? 0 : count + 1;\n\n// Each partial has a fixed place. Left and right always add up to the same whole.\nc = peek(turn, 0);\ns = peek(move, 0);\ny = c * a1 - s * b1 + x * peek(feed, 0);\nb1 = s * a1 + c * b1;\na1 = y;\nc = peek(turn, 1);\ns = peek(move, 1);\ny = c * a2 - s * b2 + x * peek(feed, 1);\nb2 = s * a2 + c * b2;\na2 = y;\nc = peek(turn, 2);\ns = peek(move, 2);\ny = c * a3 - s * b3 + x * peek(feed, 2);\nb3 = s * a3 + c * b3;\na3 = y;\nc = peek(turn, 3);\ns = peek(move, 3);\ny = c * a4 - s * b4 + x * peek(feed, 3);\nb4 = s * a4 + c * b4;\na4 = y;\nwhole = b1 + b2 + b3 + b4;\nsides = 0.55 * b2 - 0.7 * b3 + 0.8 * b4;\nif (on2) {\n\tc = peek(turn, 4);\n\ts = peek(move, 4);\n\ty = c * a5 - s * b5 + x * peek(feed, 4);\n\tb5 = s * a5 + c * b5;\n\ta5 = y;\n\tc = peek(turn, 5);\n\ts = peek(move, 5);\n\ty = c * a6 - s * b6 + x * peek(feed, 5);\n\tb6 = s * a6 + c * b6;\n\ta6 = y;\n\tc = peek(turn, 6);\n\ts = peek(move, 6);\n\ty = c * a7 - s * b7 + x * peek(feed, 6);\n\tb7 = s * a7 + c * b7;\n\ta7 = y;\n\tc = peek(turn, 7);\n\ts = peek(move, 7);\n\ty = c * a8 - s * b8 + x * peek(feed, 7);\n\tb8 = s * a8 + c * b8;\n\ta8 = y;\n\twhole = whole + b5 + b6 + b7 + b8;\n\tsides = sides - 0.9 * b5 + b6 - b7 + b8;\n}\nif (on3) {\n\tc = peek(turn, 8);\n\ts = peek(move, 8);\n\ty = c * a9 - s * b9 + x * peek(feed, 8);\n\tb9 = s * a9 + c * b9;\n\ta9 = y;\n\tc = peek(turn, 9);\n\ts = peek(move, 9);\n\ty = c * a10 - s * b10 + x * peek(feed, 9);\n\tb10 = s * a10 + c * b10;\n\ta10 = y;\n\tc = peek(turn, 10);\n\ts = peek(move, 10);\n\ty = c * a11 - s * b11 + x * peek(feed, 10);\n\tb11 = s * a11 + c * b11;\n\ta11 = y;\n\tc = peek(turn, 11);\n\ts = peek(move, 11);\n\ty = c * a12 - s * b12 + x * peek(feed, 11);\n\tb12 = s * a12 + c * b12;\n\ta12 = y;\n\twhole = whole + b9 + b10 + b11 + b12;\n\tsides = sides - b9 + b10 - b11 + b12;\n}\nif (on4) {\n\tc = peek(turn, 12);\n\ts = peek(move, 12);\n\ty = c * a13 - s * b13 + x * peek(feed, 12);\n\tb13 = s * a13 + c * b13;\n\ta13 = y;\n\tc = peek(turn, 13);\n\ts = peek(move, 13);\n\ty = c * a14 - s * b14 + x * peek(feed, 13);\n\tb14 = s * a14 + c * b14;\n\ta14 = y;\n\tc = peek(turn, 14);\n\ts = peek(move, 14);\n\ty = c * a15 - s * b15 + x * peek(feed, 14);\n\tb15 = s * a15 + c * b15;\n\ta15 = y;\n\tc = peek(turn, 15);\n\ts = peek(move, 15);\n\ty = c * a16 - s * b16 + x * peek(feed, 15);\n\tb16 = s * a16 + c * b16;\n\ta16 = y;\n\twhole = whole + b13 + b14 + b15 + b16;\n\tsides = sides - b13 + b14 - b15 + b16;\n}\nwhole = whole + 0.12 * heard * heard * scrape;\nsides = sides * ease(width * 0.01, glide);\nout = ease(gain, glide);\nout1 = (whole - sides) * out;\nout2 = (whole + sides) * out;\nenv = max(max(abs(whole), n < 0.1 * samplerate ? 0.001 : 0), env * (1 - 40 / samplerate));\nout3 = env;\n",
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