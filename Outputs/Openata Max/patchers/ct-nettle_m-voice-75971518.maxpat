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
					"text": "gen~ @title nettle_m",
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
									"code": "// Openata Bass Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/nettle_m/voice.genexpr\nnodc(x) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = x - x1 + (1 - twopi * 5 / samplerate) * y1;\n\tx1 = x;\n\treturn y1;\n}\n// Saw or square, a four-pole diode ladder with saturation, an accent that charges up, and a clipper. One voice.\n// Oscillator, ladder and clipper run at twice the sample fast.\n// Sources: the diode ladder's equations are Kirchhoff's laws for four capacitors (half size at the input) between diode pairs, linearised, as in\n// T. Stinchcombe, \"Analysis of the Moog Transistor Ladder and Derivative Filters\" (2008); solved with the trapezoidal rule\n// without delay in the loop, V. Zavalishin, \"The Art of VA Filter Design\". Band-limited steps: Valimaki, Pekonen, Nam,\n// \"Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation\", JASA 2012.\n// Clipper: Parker, Zavalishin, Le Bivic, DAFx-16.\n//\n// The finger on the sounding key: bend in semitones, open_up (Cutoff), whistle (Resonance), push_in (Drive), linger (Decay), shake (vibrato and wah).\n// A key that is let go while others are down hands the note back: then pitch changes without a strike, and the note slides there.\n\n// What a cubic B-spline step differs from a hard step, u samples from the edge.\nresidue(u) {\n\ta = abs(u);\n\tb = 2 - a;\n\tr = a < 1 ? 0.5 + a * (a * a * (1 / 3 - a / 8) - 2 / 3) : a < 2 ? b * b * b * b / 24 : 0;\n\treturn u < 0 ? r : -r;\n}\n// Rising saw at phase t with a phase step of d.\nsaw(t, d) {\n\treturn 2 * t - 1 - 2 * residue((t < 0.5 ? t : t - 1) / d);\n}\n// Saw at w = 0, square at w = 1, about equally loud.\nosc(t, d, w) {\n\treturn (saw(t, d) - w * saw(fract(t + 0.5), d)) * (1 - 0.35 * w);\n}\n// One step of the diode ladder: y1' = 2(u - y1 + y2), y2' = y1 - 2 y2 + y3, y3' = y2 - 2 y3 + y4, y4' = y3 - 2 y4, u = tanh(x - k y4).\n// It rings at sqrt(2) times its rate and whistles from k = 17. Returns the output and the four new states.\nladder(x, g, k, s1, s2, s3, s4) {\n\tn = 1 + 2 * g;\n\tb4 = g / n;\n\tb3 = g / (n - g * b4);\n\tb2 = g / (n - g * b3);\n\tb1 = 2 * g / (n - 2 * g * b2);\n\ta4 = s4 / n;\n\ta3 = b3 * (s3 / g + a4);\n\ta2 = b2 * (s2 / g + a3);\n\ta1 = b1 * (s1 / (2 * g) + a2);\n\trest = a4 + b4 * (a3 + b3 * (a2 + b2 * a1));\n\tu = tanh((x - k * rest) / (1 + k * b4 * b3 * b2 * b1));\n\ty1 = a1 + b1 * u;\n\ty2 = a2 + b2 * y1;\n\ty3 = a3 + b3 * y2;\n\ty4 = a4 + b4 * y3;\n\treturn y4, 2 * y1 - s1, 2 * y2 - s2, 2 * y3 - s3, 2 * y4 - s4;\n}\nlogcosh(x) {\n\ta = abs(x);\n\treturn a - ln2 + log(1 + exp(-2 * a));\n}\n// tanh averaged over the step from x1 to x.\nclipper(x, fx, x1, f1) {\n\td = x - x1;\n\treturn abs(d) > 0.00001 ? (fx - f1) / d : tanh(0.5 * (x + x1));\n}\n// Glide with a shared coefficient. Starts at its target.\nease(x, a) {\n\tHistory y(0);\n\tHistory live(0);\n\ty = live ? y + a * (x - y) : x;\n\tlive = 1;\n\treturn y;\n}\n// The same for a finger, but a note that strikes takes it at once. One that slides goes on gliding.\nfinger(x, a, jump) {\n\tHistory y(0);\n\ty = jump || abs(x - y) < 0.000001 ? x : y + a * (x - y);\n\treturn y;\n}\n// All peaks stay below -1 dBFS. Below that nothing changes, to the last bit. The gain follows the highest peak of the last 30 ms and lets go slowly.\nceiling(x) {\n\tHistory top(0);\n\tHistory rest(0);\n\ta = abs(x);\n\trest = a >= top ? 0 : rest + 1;\n\ttop = a >= top ? a : rest > 0.03 * samplerate ? top * (1 - 5 / samplerate) : top;\n\treturn x * (top > 0.89 ? 0.89 / top : 1);\n}\n// Two samples at twice the fast become one: allpass chains, 8 coefficients, 100 dB down above 28 kHz at 48 kHz\n// (Valenzuela and Constantinides, 1983).\nallpass(x, a) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = a * (x - y1) + x1;\n\tx1 = x;\n\treturn y1;\n}\nhalf(older, newer) {\n\tp = allpass(allpass(allpass(allpass(newer, 0.039731081211), 0.295456478164), 0.602787348495), 0.845343614212);\n\tq = allpass(allpass(allpass(allpass(older, 0.147442155247), 0.454132483052), 0.732784635911), 0.948309324958);\n\treturn 0.5 * (p + q);\n}\nParam cutoff(260, min=40, max=6000);\nParam resonance(76, min=0, max=100);\nParam env_mod(52, min=0, max=100);\nParam decay(420, min=40, max=3000);\nParam accent(65, min=0, max=100);\nParam glide(65, min=5, max=500);\nParam form(0, min=0, max=100);\nParam drive(8, min=0, max=36);\nParam slide_by(0, min=0, max=3);\nParam tune(0, min=-24, max=24);\nParam fall(35, min=5, max=1000);\nParam level(0, min=-24, max=12);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam open_up(0, min=-1, max=1);\nParam whistle(0, min=-1, max=1);\nParam push_in(0, min=-1, max=1);\nParam linger(0, min=-1, max=1);\nParam shake(0, min=-1, max=1);\n// How hard the last blow was: logic.js says it again, because a key that goes down and up within one signal vector leaves a velocity of 0 here.\nParam knock(0, min=0, max=127);\nHistory brief(0);\nHistory phase(0);\nHistory goal(60);\nHistory now(60);\nHistory gated(0);\nHistory alone(0);\nHistory hard(0);\nHistory env(0);\nHistory charge(0);\nHistory amp(0);\nHistory wobble(0);\nHistory z1(0);\nHistory z2(0);\nHistory z3(0);\nHistory z4(0);\nHistory c1(0);\nHistory cf(0);\n// Coefficients: of the glides, and of what depends on controls alone.\nHistory count(0);\nHistory k1(0);\nHistory k4(0);\nHistory k10(0);\nHistory k15(0);\nHistory k20(0);\nHistory k90(0);\nHistory k_on(0);\nHistory k_off(0);\nHistory k_glide(0);\nHistory k_env(0);\nHistory force_was(-1);\nHistory push(0.001);\nHistory even(1);\nHistory loud_was(1000);\nHistory volume(0);\n\ndt = 1000 / samplerate;\nif (k20 == 0) {\n\tk1 = 1 - exp(-1000 / (0.7 * samplerate));\n\tk4 = 1 - exp(-1000 / (4 * samplerate));\n\tk10 = 1 - exp(-1000 / (10 * samplerate));\n\tk15 = 1 - exp(-1000 / (15 * samplerate));\n\tk20 = 1 - exp(-1000 / (20 * samplerate));\n\tk90 = 1 - exp(-dt / 90);\n\tk_on = 1 - exp(-dt / 0.8);\n}\nstruck = change(strike) != 0;\n// Such a note sounds for 10 ms.\nbrief = struck ? (velocity == 0) * 0.01 * samplerate : max(brief - 1, 0);\ndown = velocity > 0 || brief > 0;\nblow = velocity > 0 ? velocity : knock;\nwants = slide_by == 0 ? blow < 50 : slide_by == 1 ? 1 : slide_by == 2;\njoins = struck && gated && wants;\nhit = struck && !joins;\ngated = down;\nhard = struck ? clamp((blow - 100) / 20, 0, 1) : hard;\na = hard * ease(accent, k20) * 0.01;\nlasting = finger(linger, k10, hit);\n// Every 32 samples, and at a strike.\nif (struck || count == 0) {\n\tk_glide = 1 - exp(-3 * dt / glide);\n\tk_off = 1 - exp(-dt / (fall / 6.907755));\n\t// An accent shortens the filter envelope to at most 200 ms.\n\tlong = decay * exp2(3 * lasting);\n\tspan = long > 200 ? long * pow(200 / long, a) : long;\n\tk_env = exp(-3 * dt / span);\n}\ncount = count >= 31 ? 0 : count + 1;\n// A pitch that comes without a strike counts after 2 ms, so that one that is only a moment ahead of its strike does no harm.\nalone = struck || pitch == goal ? 0 : alone + dt;\ngoal = struck || alone > 2 ? pitch : goal;\n// Never means never: a note that is handed back jumps.\nnow = hit || slide_by == 3 ? goal : now + (goal - now) * k_glide;\n\n// Filter envelope. An accent charges a capacitor that needs longer than a step to empty.\nenv = hit ? 1 : env * k_env;\ncharge = charge + (a * env - charge) * k90;\nopen = ease(env, k1);\namp = amp + ((down ? 1 : 0) - amp) * (down ? k_on : k_off);\n\n// Oscillator and filter, twice per sample.\nfast = 2 * samplerate;\nwobble = fract(wobble + 5.5 / samplerate);\nshaken = finger(shake, k10, hit);\nsway = 0;\nif (shaken != 0) {\n\tsway = 0.6 * shaken * sin(twopi * wobble);\n}\nhz = clamp(mtof(now + tune + finger(bend, k4, hit) + sway), 8, samplerate * 0.2);\nd = hz / fast;\nt1 = fract(phase + d);\nt2 = fract(t1 + d);\nphase = t2;\nw = ease(form, k20) * 0.01;\nbase = ease(cutoff, k15);\n// Reso takes the way that is left, whatever Resonance is: up to the point where the filter whistles by itself, with the oscillator stepping back so that\n// it does not hide the whistle, or down to no resonance and half an octave darker. Half the way brings three quarters.\nwhistled = finger(whistle, k10, hit);\nwhistled = whistled * (2 - abs(whistled));\nf = clamp(base * exp2(5 * ease(env_mod, k15) * 0.01 * open + a * open + 4 * charge + 4 * finger(open_up, k10, hit) + sway + 0.5 * min(whistled, 0)), 20, samplerate * 0.36);\ng = tan(pi * f / fast) * sqrt1_2;\nring = clamp(ease(resonance, k15) * 0.01, 0, 1);\nr = whistled > 0 ? ring + whistled * (1 - ring) : ring * (1 + whistled);\nk = 17.4 * r;\nfeed = 0.7 * (1 + 0.3 * k) * (1 - 0.7 * max(whistled, 0));\ny1, z1, z2, z3, z4 = ladder(feed * osc(t1, d, w), g, k, z1, z2, z3, z4);\ny2, z1, z2, z3, z4 = ladder(feed * osc(t2, d, w), g, k, z1, z2, z3, z4);\n\n// Amplifier and distortion.\ngain = amp * (1 + 1.2 * a * open) * (1 + 0.6 * max(whistled, 0));\nown = ease(drive, k20);\nforce = clamp(own + 24 * finger(push_in, k10, hit), 0, 48);\nif (force != force_was) {\n\t// The clipper remembers its last input in units of push, so that goes along. From Drive 0 one sample can triple push, which clicked.\n\tc1 = c1 / push;\n\tpush = max(dbtoa(force) - 1, 0.001);\n\tc1 = c1 * push;\n\tcf = logcosh(c1);\n\teven = 1 / tanh(0.7 * push);\n\t// Drive under the finger adds dirt and not loudness: a tone of 0.2, about what the filter lets through, stays as loud as it was.\n\tif (force != own) {\n\t\tplain = max(dbtoa(own) - 1, 0.001);\n\t\teven = tanh(0.2 * plain) / (tanh(0.7 * plain) * tanh(0.2 * push));\n\t}\n\tforce_was = force;\n}\nloud = ease(level, k20);\nif (loud != loud_was) {\n\tvolume = dbtoa(loud);\n\tloud_was = loud;\n}\nq1 = y1 * gain * push;\nq2 = y2 * gain * push;\nf1 = logcosh(q1);\nf2 = logcosh(q2);\n// Scaled before the halfband, whose memory would otherwise jump when Drive is turned.\ny = half(even * clipper(q1, f1, c1, cf), even * clipper(q2, f2, q1, f1));\nc1 = q2;\ncf = f2;\n// A lopsided wave leaves the clipper with an offset, hence the DC blocker.\nout1 = ceiling(nodc(y) * 0.35 * (1 - 0.0104 * min(force, 24)) * volume);\nout2 = out1;\nout3 = amp;\n",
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