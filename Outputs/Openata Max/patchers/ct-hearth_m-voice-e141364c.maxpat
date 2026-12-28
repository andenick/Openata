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
						152,
						22
					],
					"text": "gen~ @title hearth_m",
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
									"code": "// Openata String Machine Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/hearth_m/voice.genexpr\n// One key of a divide-down string machine: a saw at 16', 8' and 4' from one phase, an envelope and a filter that hears the finger on this key.\n// Phaser and ensemble come once for all keys, in bus.genexpr, as in the real machine.\n// Sources: band-limited steps, Valimaki, Pekonen, Nam, \"Perceptually informed synthesis of bandlimited classical waveforms using\n// integrated polynomial interpolation\", JASA 2012. Halfband: Valenzuela and Constantinides, 1983.\n\n// The cosine of x turns, from a polynomial of our own that is right to 2e-15 and costs a third of cos().\nturned(x) {\n\tu = 0.25 - abs(x - floor(x + 0.5));\n\tw = u * u;\n\tv = w * w;\n\tlow = 6.283185307179585 - 41.341702240398284 * w + v * (81.60524927557977 - 76.70585968962867 * w);\n\treturn u * (low + v * v * (42.05868995395094 - 15.09450614073429 * w + v * (3.817365633469135 - 0.6925067010720717 * w)));\n}\n// What a cubic B-spline step differs from a hard step, u samples from the edge. Most samples are not near one.\nresidue(u) {\n\ta = abs(u);\n\tr = 0;\n\tif (a < 2) {\n\t\tb = 2 - a;\n\t\tr = a < 1 ? 0.5 + a * (a * a * (1 / 3 - a / 8) - 2 / 3) : b * b * b * b / 24;\n\t\tr = u < 0 ? r : -r;\n\t}\n\treturn r;\n}\n// Three saws an octave apart. p is the phase of the lowest, d the phase step of the highest. All their edges lie on quarters\n// of p, so one step correction serves all three: its height is the sum of the saws that jump there.\nregisters(p, d, low, mid, high) {\n\tq = 4 * p;\n\tm = floor(q + 0.5);\n\tk = abs(m - 2);\n\tjump = high + (k == 1 ? 0 : mid) + (k == 2 ? low : 0);\n\treturn low * (2 * p - 1) + mid * (2 * fract(2 * p) - 1) + high * (2 * fract(q) - 1) - 2 * jump * residue((q - m) / d);\n}\nallpass(x, a) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = a * (x - y1) + x1;\n\tx1 = x;\n\treturn y1;\n}\n// Two samples at twice the rate become one, 75 dB down above 28 kHz at 48 kHz.\nhalf(older, newer) {\n\tp = allpass(allpass(allpass(newer, 0.066691629671), 0.441964767273), 0.795088603512);\n\tq = allpass(allpass(allpass(older, 0.235677024895), 0.634402037785), 0.932599892113);\n\treturn 0.5 * (p + q);\n}\n// A fixed number from -1 to 1 for each note of the octave.\nquirk(n) {\n\treturn 2 * fract(abs(sin(n * 12.9898 + 4.1) * 43758.5453)) - 1;\n}\n// in1 comes from shared.genexpr.\nParam stops(45, min=0, max=100);\nParam tone(2200, min=200, max=14000);\nParam attack(90, min=2, max=5000);\nParam fall(1400, min=10, max=10000);\nParam age(30, min=0, max=100);\nParam touch(40, min=0, max=100);\nParam rest(100, min=0, max=100);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam bright(0, min=-1, max=1);\nParam upper(0, min=-1, max=1);\nParam swell(0, min=-1, max=1);\nParam beat(0, min=-1, max=1);\nParam shake(0, min=-1, max=1);\n// How hard the last blow was, from logic.js. Key up sets velocity to 0, and when both come in one instant this is all that is left of the blow.\nParam knock(0, min=0, max=127);\nHistory p(0), env(0), key(60), loud(0), error(0), pace(0), lead(-0.25), s1(0), s2(0), dull(0);\n// What the knobs and the finger ask for. It is worked out every 32 samples and goes there in straight lines.\nHistory count(0), born(0), bent(0), shaken(0), wob(0), beaten(0);\nHistory home(0), dhome(0), worn(0), dworn(0), low(0), dlow(0), mid(0), dmid(0), high(0), dhigh(0), g(0.1), dg(0), loss(1), dloss(0), amp(1), damp(0);\nHistory up(0), falling(0), least(0);\n\nstruck = change(strike) != 0;\nkey = struck ? pitch : key;\nloud = struck ? 1 - touch * 0.01 * (1 - (velocity > 0 ? velocity : knock) / 127) : loud;\n// However short the key, the note lasts 20 ms.\nleast = struck ? 0.02 * samplerate : max(least - 1, 0);\nif (struck) {\n\tdegree = key % 12;\n\t// Twelve top oscillators, each with its own error and slow drift; dividers make the octaves, so those agree exactly.\n\terror = 0.14 * quirk(degree);\n\tpace = 0.11 + 0.05 * quirk(degree + 20);\n\tlead = degree * 0.15915494309189535 - 0.25;\n}\nif (struck || count <= 0) {\n\tblock = 32;\n\tcount = block;\n\tdt = 1000 / samplerate;\n\t// A finger that comes new to a silent voice counts at once, one that takes a ringing voice within 3 ms.\n\tnow = born == 0 || (struck && env < 0.0001);\n\tease = now ? 1 : 1 - exp(-block * dt / (struck ? 1.5 : 15));\n\tper = ease / block;\n\tbent = struck || now ? bend : bent + (bend - bent) * (1 - exp(-block * dt / 4));\n\tshaken = shaken + (shake - shaken) * ease;\n\tbeaten = beaten + (abs(beat) - beaten) * ease;\n\twob = now ? 0 : fract(wob + 5.8 * block / samplerate);\n\tgoal = mtof(key + bent + 0.5 * shaken * sin(twopi * wob));\n\thome = struck || now ? goal : home;\n\tdhome = (goal - home) / block;\n\tgoal = age * 0.01;\n\tworn = now ? goal : worn;\n\tdworn = (goal - worn) * per;\n\tgoal = 1 - exp(-twopi * (15000 - 10000 * goal) / samplerate);\n\tloss = now ? goal : loss;\n\tdloss = (goal - loss) * per;\n\t// Registers. The finger moves the dial of its own note, up to the violins or down to the cellos. At either end one register is left\n\t// alone, and louder, so that the note keeps its level.\n\tr = clamp(stops + 100 * upper, 0, 100) * 0.02;\n\tgoal = clamp(1.5 - r, 0, 1);\n\tlow = now ? goal : low;\n\tdlow = (goal - low) * per;\n\tnear = min(min(2.5 * r, (2 - r) / 0.6), 1);\n\tgoal = (0.65 + 0.35 * (1 - abs(r - 1))) * near;\n\tmid = now ? goal : mid;\n\tdmid = (goal - mid) * per;\n\tgoal = clamp(r - 0.4, 0, 1);\n\thigh = now ? goal : high;\n\tdhigh = (goal - high) * per;\n\tgoal = tan(pi * clamp(tone * exp2(4 * bright), 5, samplerate * 0.45) / samplerate);\n\tg = now ? goal : g;\n\tdg = (goal - g) * per;\n\t// As the 8-foot register fades out, the 4-foot fundamental alone approaches the filter cutoff.\n\t// Restore up to 4 dB over the octave above C5. Use the struck key so pitch bends do not pump the level.\n\ttreble = 1 + max(0, r - 1.4) * clamp((key - 72) / 12, 0, 1);\n\tgoal = treble * (1.5 - 0.5 * near + 0.25 * abs(r - 1)) * clamp(rest * 0.01 + swell, 0, 2) * (1 + 0.82 * beaten * sin(twopi * wob));\n\tamp = now ? goal : amp;\n\tdamp = (goal - amp) * (beaten > 0.001 ? 1 / block : per);\n\tup = 1 - exp(-1000 / (samplerate * (attack / 3)));\n\tfalling = 1 - exp(-1000 / (samplerate * (fall / 6.907755)));\n\tborn = 1;\n}\ncount = count - 1;\nhome = home + dhome;\nworn = worn + dworn;\nlow = low + dlow;\nmid = mid + dmid;\nhigh = high + dhigh;\ng = g + dg;\namp = amp + damp;\n\ngoal = velocity > 0 || least > 0 ? loud : 0;\nenv = env + (goal - env) * (goal > env ? up : falling);\n// The drift is at most a fifth of a semitone, so six terms of the exponential are enough.\nw = 0.057762265046662105 * (worn * (error + 0.06 * turned(fract(in1 * pace) + lead)));\nhz = home * (1 + w * (1 + w * (1 / 2 + w * (1 / 6 + w * (1 / 24 + w / 120)))));\n\n// The highest register fades out where it would leave the audible range.\ntop = high * clamp((14000 - 2 * hz) / 4000, 0, 1);\nd = hz / samplerate;\np1 = fract(p + 0.25 * d);\np = fract(p1 + 0.25 * d);\nx = half(registers(p1, d, low, mid, top), registers(p, d, low, mid, top));\n\n// Low-pass of the second order (state variable, trapezoidal), then the treble that worn delay lines lose.\nk = g + 1.3333333333333333;\nhp = (x - k * s1 - s2) / (1 + g * k);\nbp = g * hp + s1;\nlp = g * bp + s2;\ns1 = g * hp + bp;\ns2 = g * bp + lp;\nloss = loss + dloss;\ndull = dull + loss * (lp - dull);\nout1 = dull * env * amp;\nout2 = 0;\nout3 = env;\n",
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
						"signal"
					],
					"patching_rect": [
						100,
						10,
						47,
						22
					],
					"text": "in~ 2"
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
					"id": "obj-8",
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
					"id": "obj-9",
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
					"id": "obj-10",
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
					"id": "obj-11",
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
					"id": "obj-12",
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
					"id": "obj-13",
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
					"id": "obj-14",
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
					"id": "obj-15",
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
					"id": "obj-16",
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
					"id": "obj-17",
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
					"id": "obj-18",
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
					"id": "obj-19",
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
					"id": "obj-20",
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
					"id": "obj-21",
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
					"id": "obj-22",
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
					"id": "obj-23",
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
					"id": "obj-24",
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
					"id": "obj-25",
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
					"id": "obj-26",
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
					"id": "obj-27",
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
					"id": "obj-28",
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
					"id": "obj-29",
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
					"id": "obj-30",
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
						1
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-10",
						1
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
						1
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
						"obj-20",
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
						"obj-11",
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
						"obj-18",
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
						"obj-11",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-16",
						1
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
						"obj-11",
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
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						1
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
						"obj-11",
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
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-24",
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
						"obj-25",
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
						"obj-26",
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
						"obj-13",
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
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-30",
						0
					],
					"destination": [
						"obj-11",
						0
					]
				}
			}
		]
	}
}