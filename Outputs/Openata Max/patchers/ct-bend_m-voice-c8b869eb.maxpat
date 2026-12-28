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
					"text": "gen~ @title bend_m",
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
									"code": "// Openata Phase Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/bend_m/voice.genexpr\nnodc(x) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = x - x1 + (1 - twopi * 5 / samplerate) * y1;\n\tx1 = x;\n\treturn y1;\n}\n// One note: two phase distortion lines, their product, and one envelope. Everything up to the mix runs at twice the sample rate.\n// Phase distortion: a cosine read with a phase that runs fast in one part of the period and slowly in the rest. Principle from\n// M. Ishibashi, \"Electronic Musical Instrument\", US patent 4,658,691 (1987, expired), and V. Lazzarini, J. Timoney,\n// \"New Perspectives on Distortion Synthesis for Virtual Analog Oscillators\", Computer Music Journal 34(1), 2010.\n// Against aliasing no fast part is shorter than four samples, no pulse shorter than twelve, and the ringing stays below a third of the sample rate.\n// Halfband: Valenzuela and Constantinides, 1983.\n\n// The cosine of x turns, from a polynomial of our own that is right to 2e-15 and costs a third of cos().\nturned(x) {\n\tu = 0.25 - abs(x - floor(x + 0.5));\n\tw = u * u;\n\tv = w * w;\n\tlow = 6.283185307179585 - 41.341702240398284 * w + v * (81.60524927557977 - 76.70585968962867 * w);\n\treturn u * (low + v * v * (42.05868995395094 - 15.09450614073429 * w + v * (3.817365633469135 - 0.6925067010720717 * w)));\n}\n// One line at two phases, one after the other, d apart. shape 0 saw, 1 square, 2 pulse, 3 to 5 a ringing cosine under a window that\n// falls to zero at the end of each period: a ramp, a triangle, a flat half with a ramp. m is the bend, top the highest harmonic, roof\n// the highest that the sample rate allows. Each shape comes without its offset, and scaled to about the same loudness.\nline(p, q, d, shape, m, top, roof) {\n\ty = 0;\n\tz = 0;\n\tif (shape < 3) {\n\t\tk = min(max(0.5 * (1 - m), 4 * d), 0.5);\n\t\tif (shape == 0) {\n\t\t\ty = -turned(p < k ? 0.5 * p / k : 0.5 + 0.5 * (p - k) / (1 - k));\n\t\t\tz = -turned(q < k ? 0.5 * q / k : 0.5 + 0.5 * (q - k) / (1 - k));\n\t\t} else {\n\t\t\tif (shape == 1) {\n\t\t\t\th = 2 * p;\n\t\t\t\ty = -0.8 * turned(0.5 * (floor(h) + min(0.5 * fract(h) / k, 1)));\n\t\t\t\th = 2 * q;\n\t\t\t\tz = -0.8 * turned(0.5 * (floor(h) + min(0.5 * fract(h) / k, 1)));\n\t\t\t} else {\n\t\t\t\tn = min(max(k, max(6 * d, 0.04)), 0.5);\n\t\t\t\ty = 1 - 2 * n - turned(min(0.5 * p / n, 1));\n\t\t\t\tz = 1 - 2 * n - turned(min(0.5 * q / n, 1));\n\t\t\t}\n\t\t}\n\t} else {\n\t\tturns = min(1 + m * (top - 1), roof);\n\t\tcentre = shape == 5 ? 0.75 : 0.5;\n\t\th = 2 * p;\n\t\tw = shape == 3 ? 1 - p : shape == 4 ? 1 - abs(h - 1) : min(2 - h, 1);\n\t\ty = 1.25 * (w * (1 - turned(p * turns)) - centre);\n\t\th = 2 * q;\n\t\tw = shape == 3 ? 1 - q : shape == 4 ? 1 - abs(h - 1) : min(2 - h, 1);\n\t\tz = 1.25 * (w * (1 - turned(q * turns)) - centre);\n\t}\n\treturn y, z;\n}\nallpass(x, a) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = a * (x - y1) + x1;\n\tx1 = x;\n\treturn y1;\n}\n// Two samples at twice the rate become one, 75 dB down above 28 kHz at 48 kHz.\nhalf(older, newer) {\n\tp = allpass(allpass(allpass(newer, 0.066691629671), 0.441964767273), 0.795088603512);\n\tq = allpass(allpass(allpass(older, 0.235677024895), 0.634402037785), 0.932599892113);\n\treturn 0.5 * (p + q);\n}\nParam shape_a(0, min=0, max=5);\nParam shape_b(3, min=0, max=5);\nParam warp(22, min=0, max=100);\nParam sweep(58, min=-100, max=100);\nParam decay(800, min=10, max=8000);\nParam balance(45, min=0, max=100);\nParam detune(9, min=0, max=50);\nParam ring(0, min=0, max=100);\nParam peak(14, min=2, max=32);\nParam interval(0, min=-24, max=24);\nParam attack(3, min=1, max=4000);\nParam sustain(55, min=0, max=100);\nParam fall(450, min=5, max=8000);\nParam touch(60, min=0, max=100);\nParam rest(100, min=0, max=100);\nParam width(45, min=0, max=100);\nParam level(0, min=-24, max=12);\nParam mode(0, min=0, max=2);\nParam glide(0, min=0, max=2000);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam bright(0, min=-1, max=1);\nParam whistle(0, min=-1, max=1);\nParam chime(0, min=-1, max=1);\nParam lean(0, min=-1, max=1);\nParam swell(0, min=-1, max=1);\nParam shake(0, min=-1, max=1);\nHistory pa(0), pb(0), key(60), hard(0), env(0), rising(0), fresh(0), soft(0);\n// What the knobs and the finger ask for. It is worked out every 32 samples and goes there in straight lines.\nHistory count(0), born(0), bent(0), shaken(0), wob(0);\nHistory base(0), dbase(0), push(0), dpush(0), top(14), dtop(0), da(0), dda(0), db(0), ddb(0), roof_a(1), roof_b(1);\nHistory la(0), dla(0), ra(0), dra(0), lb(0), dlb(0), rb(0), drb(0), times(0), dtimes(0), vol(1), dvol(0);\nHistory rise(0), fade(0), falling(0), lag(0), use_a(1), use_b(1);\n\nstruck = change(strike) != 0;\ndown = velocity > 0;\nhard = struck ? 1 - touch * 0.01 * (1 - velocity / 127) : hard;\n// A silent voice starts both lines at phase 0, so that equal notes sound equal. A ringing one goes on without a click.\nstart = struck && env < 0.0001;\n\nif (struck || count <= 0) {\n\tblock = 32;\n\tcount = block;\n\tdt = 1000 / samplerate;\n\t// A finger that comes new to a silent voice counts at once, one that takes a ringing voice within 3 ms.\n\tnow = start || born == 0;\n\tease = now ? 1 : 1 - exp(-block * dt / (struck ? 1.5 : 12));\n\tper = ease / block;\n\t// Only one voice alone slides from key to key.\n\tkey = glide == 0 || now || (struck && mode == 0) ? pitch : key + (pitch - key) * (1 - exp(-3 * block * dt / glide));\n\tbent = struck || now ? bend : bent + (bend - bent) * (1 - exp(-block * dt / 4));\n\tshaken = shaken + (shake - shaken) * ease;\n\twob = start ? 0 : fract(wob + 5.6 * block / samplerate);\n\tst = key + bent + 0.6 * shaken * sin(twopi * wob);\n\tgoal = 0.5 * min(mtof(st), samplerate * 0.2) / samplerate;\n\tother = 0.5 * min(mtof(st + interval + detune * 0.01), samplerate * 0.2) / samplerate;\n\t// Pitch jumps at a new key and is drawn out by a finger that slides.\n\tjump = struck || now;\n\tda = jump ? goal : da;\n\tdb = jump ? other : db;\n\tdda = (goal - da) / block;\n\tddb = (other - db) / block;\n\troof_a = max(1 / (6 * goal), 1);\n\troof_b = max(1 / (6 * other), 1);\n\n\tgoal = warp * 0.01 + bright;\n\tbase = now ? goal : base;\n\tdbase = (goal - base) * per;\n\tgoal = sweep * 0.01 * hard;\n\tpush = struck ? goal : push;\n\tdpush = (goal - push) * per;\n\tgoal = clamp(peak * exp2(2 * whistle), 1, 64);\n\ttop = now ? goal : top;\n\tdtop = (goal - top) * per;\n\n\t// Equal power between the lines, and from the lines to their product.\n\tturn = clamp(balance * 0.01 + lean, 0, 1) * halfpi;\n\twet = clamp(ring * 0.01 + chime, 0, 1) * halfpi;\n\twide = width * 0.01;\n\tga = cos(turn) * cos(wet);\n\tgb = sin(turn) * cos(wet);\n\tgoal = ga * (1 + wide);\n\tla = now ? goal : la;\n\tdla = (goal - la) * per;\n\tgoal = ga * (1 - wide);\n\tra = now ? goal : ra;\n\tdra = (goal - ra) * per;\n\tgoal = gb * (1 - wide);\n\tlb = now ? goal : lb;\n\tdlb = (goal - lb) * per;\n\tgoal = gb * (1 + wide);\n\trb = now ? goal : rb;\n\tdrb = (goal - rb) * per;\n\tgoal = sin(wet);\n\ttimes = now ? goal : times;\n\tdtimes = (goal - times) * per;\n\t// Ring leaves two tones of half the level for two lines, and narrow pulses are weak. A finger that asks for them must not make the note sink.\n\tgoal = dbtoa(level) * clamp(rest * 0.01 + swell, 0, 2) * (1 + 0.65 * clamp(chime, 0, 1) + 0.2 * clamp(bright, 0, 1));\n\tvol = now ? goal : vol;\n\tdvol = (goal - vol) * per;\n\t// A line that nobody hears is not worked out.\n\tmixed = abs(times) + abs(dtimes) > 0.000001;\n\tuse_a = mixed || la + ra + abs(dla) + abs(dra) > 0.000001;\n\tuse_b = mixed || lb + rb + abs(dlb) + abs(drb) > 0.000001;\n\n\trise = dt / attack;\n\tfade = exp(-3 * dt / decay);\n\tfalling = exp(-6.907755 * dt / fall);\n\tlag = 1 - exp(-dt / 0.5);\n\tborn = 1;\n}\ncount = count - 1;\nbase = base + dbase;\npush = push + dpush;\ntop = top + dtop;\nla = la + dla;\nra = ra + dra;\nlb = lb + dlb;\nrb = rb + drb;\ntimes = times + dtimes;\nvol = vol + dvol;\nda = da + dda;\ndb = db + ddb;\n\nrising = struck ? 1 : env >= 1 || !down ? 0 : rising;\nheld = sustain * 0.01;\nenv = rising ? min(env + rise, 1) : down ? env + (held - env) * (1 - fade) : env * falling;\nfresh = struck ? 1 : fresh * fade;\nsoft = start ? 0 : soft + (fresh - soft) * lag;\nm = clamp(base + push * soft, 0, 1);\n\na1 = start ? 0 : fract(pa + da);\nb1 = start ? 0 : fract(pb + db);\npa = fract(a1 + da);\npb = fract(b1 + db);\nu1 = 0;\nu2 = 0;\nv1 = 0;\nv2 = 0;\nif (use_a) {\n\tu1, u2 = line(a1, pa, da, shape_a, m, top, roof_a);\n}\nif (use_b) {\n\tv1, v2 = line(b1, pb, db, shape_b, m, top, roof_b);\n}\n// The envelope comes before the halfband, so that a silent voice has nothing left in its memory.\ngain = 0.115 * env * hard * vol;\nleft = half(gain * (la * u1 + lb * v1 + times * u1 * v1), gain * (la * u2 + lb * v2 + times * u2 * v2));\nright = half(gain * (ra * u1 + rb * v1 + times * u1 * v1), gain * (ra * u2 + rb * v2 + times * u2 * v2));\nout1 = nodc(left);\nout2 = nodc(right);\nout3 = env;\n",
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