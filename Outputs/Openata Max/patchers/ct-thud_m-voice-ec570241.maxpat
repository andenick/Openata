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
					"text": "gen~ @title thud_m",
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
									"code": "// Openata Kick Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/thud_m/voice.genexpr\n// One sine whose pitch falls, a click, and a clipper. One voice: a new hit takes over from the last.\n// The falling sine follows the usual account of analogue kicks (Werner, Abel, Smith, \"A Physically-Informed, Circuit-Bendable,\n// Digital Model of the Roland TR-808 Bass Drum Circuit\", DAFx-14), not their circuit equations. The clipper is tanh with\n// first-order antiderivative antialiasing (Parker, Zavalishin, Le Bivic, \"Reducing the Aliasing of Nonlinear Waveshaping\n// Using Continuous-Time Convolution\", DAFx-16). Tanh is odd and every hit ends, so no DC blocker is needed to bend the bass.\n//\n// The finger on the sounding key: bend in semitones, glow (rings longer or shorter), push_in (Drive), air (Tone), shake (trembles: vibrato and tremolo).\n// With Slide on, a key that is let go while others are down hands the note back: then pitch changes without a strike, and the note glides there.\n\n// tanh, averaged over the step from the last sample to this one: (F(x) - F(x1)) / (x - x1) with F = log(cosh).\nlogcosh(x) {\n\ta = abs(x);\n\treturn a - ln2 + log(1 + exp(-2 * a));\n}\nclipper(x, fx, x1, f1) {\n\td = x - x1;\n\treturn abs(d) > 0.00001 ? (fx - f1) / d : tanh(0.5 * (x + x1));\n}\n// Glide with a shared coefficient. Starts at its target.\nease(x, a) {\n\tHistory y(0);\n\tHistory live(0);\n\ty = live ? y + a * (x - y) : x;\n\tlive = 1;\n\treturn y;\n}\n// The same for a finger, but a note that strikes takes it at once. One that slides goes on gliding.\nfinger(x, a, jump) {\n\tHistory y(0);\n\ty = jump || abs(x - y) < 0.000001 ? x : y + a * (x - y);\n\treturn y;\n}\n// All peaks stay below -1 dBFS. Below that nothing changes, to the last bit. The gain follows the highest peak of the last 30 ms and lets go slowly.\nceiling(x) {\n\tHistory top(0);\n\tHistory rest(0);\n\ta = abs(x);\n\trest = a >= top ? 0 : rest + 1;\n\ttop = a >= top ? a : rest > 0.03 * samplerate ? top * (1 - 5 / samplerate) : top;\n\treturn x * (top > 0.89 ? 0.89 / top : 1);\n}\n// Two samples at twice the rate become one: a pair of allpass chains, 6 coefficients, 75 dB down above 22 kHz at 48 kHz\n// (Valenzuela and Constantinides, \"Digital Signal Processing Schemes for Efficient Interpolation and Decimation\", 1983).\nallpass(x, a) {\n\tHistory x1(0);\n\tHistory y1(0);\n\ty1 = a * (x - y1) + x1;\n\tx1 = x;\n\treturn y1;\n}\nhalf(older, newer) {\n\tp = allpass(allpass(allpass(newer, 0.066691629671), 0.441964767273), 0.795088603512);\n\tq = allpass(allpass(allpass(older, 0.235677024895), 0.634402037785), 0.932599892113);\n\treturn 0.5 * (p + q);\n}\n// First-order low-pass. a is 1 - exp(-2 pi hz / samplerate).\nonepole(x, a) {\n\tHistory y(0);\n\ty = y + a * (x - y);\n\treturn y;\n}\n// Semitones above Tune for a key. Fixed, Any C, C1, C3.\noffset(key, how) {\n\treturn how == 1 ? key % 12 : how == 2 ? key - 36 : how == 3 ? key - 60 : 0;\n}\nParam tune(49, min=25, max=130);\nParam decay(450, min=40, max=4000);\nParam punch(34, min=0, max=60);\nParam sweep(45, min=4, max=400);\nParam curve(50, min=0, max=100);\nParam hold(20, min=0, max=400);\nParam click(30, min=0, max=100);\nParam snap(3200, min=500, max=12000);\nParam drive(6, min=0, max=30);\nParam tone(9000, min=200, max=18000);\nParam level(0, min=-24, max=12);\nParam touch(50, min=0, max=100);\nParam glide(90, min=5, max=500);\nParam bind(0, min=0, max=1);\nParam damp(0, min=0, max=1);\nParam keys(1, min=0, max=3);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam glow(0, min=-1, max=1);\nParam push_in(0, min=-1, max=1);\nParam air(0, min=-1, max=1);\nParam shake(0, min=-1, max=1);\n// How hard the last blow was: logic.js says it again, because a key that goes down and up within one signal vector leaves a velocity of 0 here.\nParam knock(0, min=0, max=127);\nHistory brief(0);\nHistory ms(1000000000);\nHistory phase(0);\nHistory goal(0);\nHistory now(0);\nHistory alone(0);\nHistory heard(0);\nHistory gated(0);\nHistory last(0);\nHistory ghost(0);\nHistory open(1);\nHistory was(0);\nHistory spare(0);\nHistory wobble(0);\nHistory s1(0);\nHistory f1(0);\nHistory v1(0);\nHistory v2(0);\n// Coefficients: of the glides, and of what depends on controls alone.\nHistory count(0);\nHistory k4(0);\nHistory k10(0);\nHistory k20(0);\nHistory k_damp(0);\nHistory k_ghost(0);\nHistory k_glide(0);\nHistory snap_was(0);\nHistory warp(0);\nHistory semis_was(0);\nHistory ratio(1);\nHistory force_was(-1);\nHistory g(0.001);\nHistory even(1);\nHistory corner_was(0);\nHistory k_tone(0);\nHistory loud_was(1000);\nHistory volume(0);\n\ndt = 1000 / samplerate;\nif (k20 == 0) {\n\tk4 = 1 - exp(-1000 / (4 * samplerate));\n\tk10 = 1 - exp(-1000 / (10 * samplerate));\n\tk20 = 1 - exp(-1000 / (20 * samplerate));\n\tk_damp = exp(-dt / 6);\n\tk_ghost = exp(-dt);\n}\n// A strike while the last key is still down can slide. The same key always hits again.\nstruck = change(strike) != 0;\nwish = offset(pitch, keys);\nlegato = bind && gated && wish != goal;\nhit = struck && !legato;\n// Such a note counts as held for 10 ms.\nbrief = struck ? (velocity == 0) * 0.01 * samplerate : max(brief - 1, 0);\ngated = velocity > 0 || brief > 0;\nblow = velocity > 0 ? velocity : knock;\nif (struck || count == 0) {\n\tk_glide = 1 - exp(-3 * dt / glide);\n}\ncount = count >= 31 ? 0 : count + 1;\n// With Slide on, a pitch that comes without a strike counts after 2 ms, so that one that is only a moment ahead of its strike does no harm.\nalone = struck || wish == goal ? 0 : alone + dt;\ngoal = struck || (bind && gated && alone > 2) ? wish : goal;\nnow = hit ? goal : now + (goal - now) * k_glide;\ngone = ms;\nms = hit ? 0 : ms + dt;\nheard = hit ? 1 - touch * 0.01 * (1 - blow / 127) : heard;\nopen = hit ? 1 : damp && gated == 0 ? open * k_damp : open;\n\n// Pitch above rest at t from 0 to 1 of the sweep: 1 falling to exactly 0.\nt = max(ms - 0.5 * dt, 0) / sweep;\ndrop = 0;\nif (t < 1) {\n\tk = 0.05 + 9 * (curve * 0.01);\n\trest = exp(-k);\n\tdrop = (exp(-k * t) - rest) / (1 - rest);\n}\nwobble = fract(wobble + 5.5 / samplerate);\nshaken = finger(shake, k10, hit);\nvibrato = 0;\ntremble = 1;\nif (shaken != 0) {\n\tvibrato = 0.6 * shaken * sin(twopi * wobble);\n\ttremble = 1 - 0.45 * abs(shaken) * (1 - cos(twopi * wobble));\n}\nsemis = punch * (0.5 + 0.5 * heard) * drop + now + finger(bend, k4, hit) + vibrato;\nif (semis != semis_was) {\n\tratio = exp2(semis / 12);\n\tsemis_was = semis;\n}\nhz = min(ease(tune, k20) * ratio, 10000);\nphase = hit ? 0 : fract(phase + hz / samplerate);\n// How far the sound has fallen, 6.907755 for 60 dB. The finger makes that go slower or faster, and a turn of Hold or Decay never makes it jump: spare is what\n// the plain formula would be wrong by, and 0 for a note that is left alone.\nringing = finger(glow, k10, hit);\nif (ringing != 0 && ms > hold) {\n\tspare = spare + 6.907755 * dt / decay * (exp2(-3 * ringing) - 1);\n}\ndue = 6.907755 * max(ms - hold, 0) / decay;\nspare = hit ? 0 : spare + was - 6.907755 * max(gone - hold, 0) / decay;\nwas = due;\nenv = exp(-max(due + spare, 0)) * open;\nbody = sin(twopi * phase) * env * min(ms / 0.3, 1);\n\n// Click: a short tone and a noise that is the same for every hit, so that layers add up the same way each time. It ends after 60 ms, its filter after 80.\ntick = 0;\nband = 0;\nif (ms < 80) {\n\tif (snap != snap_was) {\n\t\twarp = tan(pi * clamp(snap, 5, samplerate * 0.45) / samplerate);\n\t\tsnap_was = snap;\n\t}\n\ttick = exp(-ms / (1.2 + 1500 / snap)) * (ms < 60) * open;\n\tgrain = ms < 60 ? 2 * fract(43758.5453 * (1 + sin(12.9898 * (ms / dt + 1)))) - 1 : 0;\n\thigh = (grain - (warp + 1) * v1 - v2) * (1 / (1 + warp * (warp + 1)));\n\tband = warp * high + v1;\n\tlow = warp * band + v2;\n\tv1 = warp * high + band;\n\tv2 = warp * band + low;\n} else {\n\tv1 = 0;\n\tv2 = 0;\n}\nx = body;\nif (ms < 80) {\n\tx = body + click * 0.01 * heard * tick * 0.7 * (0.6 * sin(twopi * snap * ms * 0.001) + band);\n}\nx = heard * x;\n\n// A hit that cuts off a ringing one leaves its last value, which fades within 3 ms. Without that it would click.\nghost = (hit ? ghost + last : ghost) * k_ghost;\nlast = x;\nown = ease(drive, k20);\nforce = clamp(own + 24 * finger(push_in, k10, hit), 0, 48);\nif (force != force_was) {\n\t// The clipper remembers its last input in units of g, so that goes along. From Drive 0 one sample can triple g, which clicked.\n\ts1 = s1 / g;\n\tg = max(dbtoa(force) - 1, 0.001);\n\ts1 = s1 * g;\n\tf1 = logcosh(s1);\n\teven = 1 / tanh(g);\n\tforce_was = force;\n}\n// The clipper runs at twice the rate, on the line between this sample and the last.\ns = (x + ghost) * g;\nf = logcosh(s);\nm = 0.5 * (s + s1);\nfm = logcosh(m);\n// Clipping a hit that dies away also lifts its tail. Of that a finger on Drive keeps only a part, or it would be a volume control. The hit itself stays.\npart = even;\nif (force != own) {\n\tbare = max(dbtoa(own) - 1, 0.001);\n\tsize = max(env * heard, 0.001);\n\tpart = even * pow(tanh(size * bare) * tanh(g) / (tanh(bare) * tanh(size * g)), 0.6);\n}\n// Scaled before the halfband, whose memory would otherwise jump when Drive is turned.\ny = half(part * clipper(m, fm, s1, f1), part * clipper(s, f, m, fm));\ns1 = s;\nf1 = f;\ncorner = ease(tone, k20) * exp2(4 * finger(air, k10, hit));\nif (corner != corner_was) {\n\tk_tone = 1 - exp(-twopi * clamp(corner, 0, samplerate * 0.49) / samplerate);\n\tcorner_was = corner;\n}\nloud = ease(level, k20);\nif (loud != loud_was) {\n\tvolume = dbtoa(loud);\n\tloud_was = loud;\n}\ny = onepole(onepole(y, k_tone), k_tone);\nout1 = ceiling(y * 0.28 * volume * tremble);\nout2 = out1;\nout3 = max(env, tick) * heard;\n",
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