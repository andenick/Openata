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
						166,
						22
					],
					"text": "gen~ @title synth_lite",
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
									"code": "// Openata Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/synth_lite/voice.genexpr\n// One note of an analogue-style synth: two oscillators, a sub, noise, a four-pole filter that saturates and can sing, two envelopes and an LFO of\n// its own. in1 is the LFO that all notes share. Oscillators and filter run at twice the sample fast. bus.genexpr goes on from the sum of all notes.\n//\n// Oscillators: saw, pulse, triangle and sub come from one phase. Steps and corners are smoothed with the integrals of a cubic B-spline, four samples\n// wide (Valimaki, Pekonen, Nam, \"Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation\",\n// JASA 2012). The work for an edge is only done near an edge.\n// Drive: x / sqrt(1 + x^2), averaged over each step, (a + b) / (sqrt(1 + a^2) + sqrt(1 + b^2)). Idea of averaging: Parker, Zavalishin, Le Bivic, DAFx-16.\n// Filter: four trapezoidal one-pole stages in a loop that is solved without delay for its linear part, with a second saturator without memory at the\n// input, so it limits the loop and leaves the pitch at which it sings alone (Zavalishin, \"The Art of VA Filter Design\").\n// Halfband: Valenzuela and Constantinides, 1983. Envelopes: the attack charges towards 1.3 and turns at 1, falls are exponential.\nall(x, a, x1, y1) {\n\treturn a * (x - y1) + x1;\n}\n// What a smooth step lacks against a hard one, a samples from the edge, 0 to 2.\nrest(a) {\n\tb = 2 - a;\n\treturn a < 1 ? 0.5 + a * (a * a * (0.333333333333 - 0.125 * a) - 0.666666666667) : b * b * b * b * 0.041666666667;\n}\n// The same for a corner whose slope changes by 1 a sample.\ncorner(a) {\n\tb = 2 - a;\n\treturn a < 1 ? 0.233333333333 + a * (a * (0.333333333333 - a * a * (0.083333333333 - 0.025 * a)) - 0.5) : b * b * b * b * b * 0.008333333333;\n}\n// Straight for quiet signals, flat from 1.5 on.\nsoft(x) {\n\tc = clamp(x, -1.5, 1.5);\n\treturn c - 0.148148148148 * c * c * c;\n}\n// A fixed number from -1 to 1 for each n, mostly small.\nquirk(n) {\n\treturn fract(abs(sin(n * 12.9898 + 4.1) * 43758.5453)) - fract(abs(sin(n * 78.233 + 1.7) * 24634.6345));\n}\nParam cutoff(700, min=30, max=18000);\nParam resonance(16, min=0, max=100);\nParam filter_env(40, min=-100, max=100);\nParam attack(12, min=0.3, max=8000);\nParam release(600, min=5, max=12000);\nParam detune(10, min=0, max=100);\nParam drive(6, min=0, max=24);\nParam width(70, min=0, max=100);\nParam wave_1(0, min=0, max=3);\nParam wave_2(2, min=0, max=3);\nParam balance(50, min=0, max=100);\nParam pitch_2(0, min=-24, max=36);\nParam pulse_width(50, min=5, max=95);\nParam pulse_motion(35, min=0, max=100);\nParam sub_osc(0, min=0, max=100);\nParam hiss(0, min=0, max=100);\nParam slope(0, min=0, max=1);\nParam key_follow(45, min=0, max=100);\nParam filter_attack(8, min=0.3, max=6000);\nParam filter_decay(1500, min=10, max=12000);\nParam filter_sustain(30, min=0, max=100);\nParam decay(2500, min=10, max=12000);\nParam sustain(75, min=0, max=100);\nParam touch(55, min=0, max=100);\nParam vibrato(0, min=0, max=100);\nParam vibrato_rate(5.2, min=0.05, max=12);\nParam lfo_filter(0, min=0, max=100);\nParam wobble_to(0, min=0, max=2);\nParam glide(0, min=0, max=3000);\nParam tune(0, min=-24, max=24);\nParam drift(25, min=0, max=100);\nParam rest(100, min=0, max=100);\nParam mode(0, min=0, max=2);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam bright(0, min=-1, max=1);\nParam swell(0, min=-1, max=1);\nParam shake(0, min=-1, max=1);\nParam peak(0, min=-1, max=1);\nParam apart(0, min=-1, max=1);\nParam thin(0, min=-1, max=1);\nParam bite(0, min=-1, max=1);\nParam ring(0, min=-1, max=1);\n// How hard the last blow was, from logic.js. Key up sets velocity to 0, and when both come in one instant this is all that is left of the blow.\nParam knock(100, min=0, max=127);\nHistory alive(0), fresh(0), struck(0), least(0), count(0), hard(1), place(-1), stage(0), env(0), f_stage(0), f_env(0);\nHistory lot1(0), lot2(0), lot3(0), turn(0), roam(0), fade(0), k3(0.1), k10(0.03), kd(0.001);\nHistory s_bright(0), s_swell(0), s_shake(0), s_peak(0), s_apart(0), s_thin(0), s_bite(0), s_ring(0), bent(0);\nHistory cut(620), reso(0), push(1), bal(0.5), pw(0.5), tap(0), lv(0), pl(1), pr(1);\nHistory p1(0), d1(0.01), r1(100), near1(0.02), e1(0.48), w1(0.5), a1(0), b1(0), q1(0);\nHistory p2(0), d2(0.01), r2(100), near2(0.02), e2(0.48), w2(0.5), a2(0), b2(0), q2(0);\nHistory flip(1), gs(0), gn(0), middle(0), last(0), root(1);\nHistory big(0), dbig(0), into(0), dinto(0), back(0), dback(0), left(0), dleft(0), right(0), dright(0);\nHistory s1(0), s2(0), s3(0), s4(0), low(0);\nHistory m0(0), m1(0), m2(0), m3(0), n0(0), n1(0), n2(0), n3(0);\n\n// Between two control steps everything moves in straight lines.\nblock = 24;\nhit = change(strike) != 0;\ndust = noise();\nif (hit) {\n\thard = (velocity > 0 ? velocity : knock) / 127;\n\t// However short the key, the note lasts 20 ms.\n\tleast = 0.02 * samplerate;\n\t// How this note differs from the next one. Drift says how much of it is heard.\n\tx = pitch + 128 * (strike % 61);\n\tlot1 = quirk(x);\n\tlot2 = quirk(x + 0.31);\n\tlot3 = quirk(x + 0.57);\n\tstage = 1;\n\tf_stage = 1;\n\tfade = 0;\n\tturn = mode == 0 ? abs(lot3) : 0;\n\tstruck = 1;\n\tcount = 0;\n\tif (!alive) {\n\t\t// The waves begin near the middle of their stroke, and exactly there without Drift.\n\t\tp1 = fract(1.5 + 0.02 * min(drift, 25) * lot1);\n\t\tp2 = fract(1.5 + 0.02 * min(drift, 25) * lot2);\n\t\tflip = 1;\n\t\troam = 0.25 + 0.25 * lot2;\n\t\tenv = 0;\n\t\tf_env = 0;\n\t\tleft = 0;\n\t\tright = 0;\n\t\ts1 = 0;\n\t\ts2 = 0;\n\t\ts3 = 0;\n\t\ts4 = 0;\n\t\tlow = 0;\n\t\tlast = 0;\n\t\troot = 1;\n\t\tm0 = 0;\n\t\tm1 = 0;\n\t\tm2 = 0;\n\t\tm3 = 0;\n\t\tn0 = 0;\n\t\tn1 = 0;\n\t\tn2 = 0;\n\t\tn3 = 0;\n\t\tk3 = 1 - exp(-block / (0.003 * samplerate));\n\t\tk10 = 1 - exp(-block / (0.01 * samplerate));\n\t\tkd = twopi * 8 / samplerate;\n\t\tfresh = 1;\n\t}\n\talive = 1;\n}\none = 0;\ntwo = 0;\nif (alive) {\n\tif (count <= 0) {\n\t\tcount = block;\n\t\tms = 1000 * block / samplerate;\n\t\tdown = velocity > 0 || least > 0;\n\t\tleast = least - block;\n\t\tper = 1 / block;\n\t\tslowly = fresh ? 1 : k10;\n\t\tquick = fresh ? 1 : k3;\n\t\tdrifting = drift * 0.01;\n\n\t\t// Level and filter envelope. A finger on Ring makes both fall up to six times as slowly, or as fast.\n\t\town = 1 + 0.4 * drifting * lot3;\n\t\ts_ring = s_ring + (ring - s_ring) * slowly;\n\t\t// From the centre of a pad there is only half a slide either way. Ease towards the same sixfold limit at full travel.\n\t\tx = abs(s_ring);\n\t\tlong = own * exp2(2.6 * s_ring * (3 - x * (3 - x)));\n\t\tstage = !down && stage > 0 ? 3 : stage;\n\t\tx = stage == 1 ? 1.4663 / attack : 6.9078 / (stage == 2 ? decay : release);\n\t\tenv = env + (1 - exp(-x * ms / (stage == 1 ? own : long))) * ((stage == 1 ? 1.3 : stage == 2 ? 0.01 * sustain - 0.0001 : -0.0001) - env);\n\t\tif (stage == 1 && env >= 1) {\n\t\t\tenv = 1;\n\t\t\tstage = 2;\n\t\t}\n\t\tif (env <= 0) {\n\t\t\tenv = 0;\n\t\t\tstage = 0;\n\t\t}\n\t\tf_stage = down ? f_stage : 3;\n\t\tx = f_stage == 1 ? 1.4663 / filter_attack : 6.9078 / (f_stage == 2 ? filter_decay : release);\n\t\tf_env = f_env + (1 - exp(-x * ms / (f_stage == 1 ? own : long))) * ((f_stage == 1 ? 1.3 : f_stage == 2 ? 0.01 * filter_sustain : 0) - f_env);\n\t\tif (f_stage == 1 && f_env >= 1) {\n\t\t\tf_env = 1;\n\t\t\tf_stage = 2;\n\t\t}\n\n\t\t// What the finger on this note does.\n\t\ts_bright = s_bright + (bright - s_bright) * slowly;\n\t\ts_swell = s_swell + (swell - s_swell) * slowly;\n\t\ts_shake = s_shake + (shake - s_shake) * slowly;\n\t\ts_peak = s_peak + (peak - s_peak) * slowly;\n\t\ts_apart = s_apart + (apart - s_apart) * slowly;\n\t\ts_thin = s_thin + (thin - s_thin) * slowly;\n\t\ts_bite = s_bite + (bite - s_bite) * slowly;\n\t\tbent = struck ? bend : bent + (bend - bent) * quick;\n\n\t\t// Pitch in semitones. A note slides from the one that this voice played last; in Legato only while a key is held over.\n\t\tx = pitch + tune;\n\t\tplace = place < 0 || glide < 1 || (mode == 2 && fresh) ? x : place + (x - place) * (1 - exp(-3 * ms / glide));\n\t\tturn = fract(turn + vibrato_rate * (1 + 0.25 * drifting * lot2) * ms * 0.001);\n\t\tswing = sin(twopi * turn);\n\t\tfade = min(fade + 0.002 * ms, 1);\n\t\tcommon = clamp(fixnan(in1), -1, 1);\n\t\tsemis = place + bent + 0.01 * swing * (vibrato * fade * fade + 60 * s_shake) + (wobble_to == 2 ? 12 * common : 0);\n\t\tbal = bal + (0.01 * balance - bal) * slowly;\n\t\t// A finger can only pull two oscillators apart if both are heard.\n\t\tx = min(0.8 * abs(s_apart), 0.4);\n\t\tsecond = clamp(bal, x, 1 - x);\n\t\tgap = max(detune + 45 * s_apart, 0);\n\t\tfast = 2 * samplerate;\n\t\thz = clamp(mtof(semis + 0.01 * (16 * drifting * lot1 - second * gap)), 8, 0.15 * fast);\n\t\td1 = hz / fast;\n\t\tr1 = 1 / d1;\n\t\tnear1 = 2 * d1;\n\t\te1 = 0.5 - near1;\n\t\td2 = min(d1 * exp2((pitch_2 + 0.01 * (gap + 16 * drifting * (lot2 - lot1))) * 0.083333333333), 0.15);\n\t\tr2 = 1 / d2;\n\t\tnear2 = 2 * d2;\n\t\te2 = 0.5 - near2;\n\n\t\t// Waves: a and b are the two edges, q the triangle, all as loud as Osc Balance and Drive make them. A finger on Pulse brings in a pulse where there is none.\n\t\troam = fract(roam + 0.00043 * (1 + 0.5 * lot1) * ms);\n\t\tsway = 0.0032 * pulse_motion * (4 * abs(roam - 0.5) - 1);\n\t\tpw = pw + (0.01 * pulse_width - pw) * slowly;\n\t\tx = pw + 0.4 * s_thin + 0.04 * drifting * lot2;\n\t\tw1 = 1 - clamp(x + sway, 0.04, 0.96);\n\t\tw2 = 1 - clamp(x - sway, 0.04, 0.96);\n\t\tboost = clamp(drive + 36 * s_bite, 0, 42);\n\t\tpush = push + (dbtoa(boost) - push) * slowly;\n\t\tedge = min(3 * abs(s_thin), 1);\n\t\tx = 0.35 * push * sqrt(1 - second);\n\t\tsaw = wave_1 == 0 ? 1 - 0.65 * edge : wave_1 == 2 ? 0.7 : 0;\n\t\tpulse = wave_1 == 0 ? -0.55 * edge : wave_1 == 1 ? 0.9 : wave_1 == 2 ? 0.63 : 0.63 * edge;\n\t\ta1 = a1 + (2 * x * (saw + pulse) - a1) * slowly;\n\t\tb1 = b1 + (2 * x * pulse - b1) * slowly;\n\t\tq1 = q1 + (x * (wave_1 == 3 ? 5.2 - 0.6 * edge : 0) - q1) * slowly;\n\t\tx = 0.35 * push * sqrt(second);\n\t\tsaw = wave_2 == 0 ? 1 - 0.65 * edge : wave_2 == 2 ? 0.7 : 0;\n\t\tpulse = wave_2 == 0 ? -0.55 * edge : wave_2 == 1 ? 0.9 : wave_2 == 2 ? 0.63 : 0.63 * edge;\n\t\ta2 = a2 + (2 * x * (saw + pulse) - a2) * slowly;\n\t\tb2 = b2 + (2 * x * pulse - b2) * slowly;\n\t\tq2 = q2 + (x * (wave_2 == 3 ? 5.2 - 0.6 * edge : 0) - q2) * slowly;\n\t\tmiddle = 0.5 * (a1 - b1 + a2 - b2) + 0.25 * (q1 + q2);\n\t\tgs = gs + (0.0028 * push * sub_osc - gs) * slowly;\n\t\tgn = gn + (0.000021 * push * hiss * hiss - gn) * slowly;\n\n\t\t// Filter: cutoff, loop and saturation. The envelope opens it by up to seven octaves, soft notes less.\n\t\tcut = cut + (cutoff - cut) * slowly;\n\t\tx = 0.01 * key_follow * (semis - 60) * 0.083333333333 + 0.07 * filter_env * max(1 - 0.0135 * touch * (1 - hard), 0) * f_env;\n\t\t// A finger that takes Resonance away also closes the filter a little, because there is often not much to take.\n\t\treso = reso + (0.01 * resonance - reso) * slowly;\n\t\tloop = clamp(reso + 0.85 * s_peak, 0, 1);\n\t\tx = x + 4 * s_bright + min(s_peak, 0) + (0.015 * lfo_filter + 0.5 * s_shake * (1 - loop)) * swing + (wobble_to == 0 ? 3 * common : 0) + 0.45 * drifting * lot3;\n\t\tx = tan(pi * clamp(cut * exp2(clamp(x, -14, 14)), 16, min(0.45 * fast, 22000)) / fast);\n\t\tx = x / (1 + x);\n\t\tloop = 4.35 * loop;\n\t\tsolve = x * x;\n\t\tsolve = 1 / (1 + loop * solve * solve);\n\t\ty = 0.5 * (1 + 0.5 * loop) * solve;\n\t\tz = loop * (1 - x) * solve;\n\t\tbig = fresh ? x : big;\n\t\tinto = fresh ? y : into;\n\t\tback = fresh ? z : back;\n\t\tdbig = (x - big) * per;\n\t\tdinto = (y - into) * per;\n\t\tdback = (z - back) * per;\n\t\ttap = fresh ? slope : tap + 0.2 * (slope - tap) * slowly;\n\n\t\t// Level. Drive makes the tone thicker, not the note louder. A note begins at Rest Level, and the finger adds to it.\n\t\tx = (1 - 0.01 * touch * (1 - hard)) * clamp(0.01 * rest + s_swell, 0, 2) * (1 + 0.12 * drifting * lot2);\n\t\tx = x * (wobble_to == 1 ? 1 + common : 1) * 0.25 * sqrt(1 + 10 / (push * push));\n\t\t// A finger can drive the waves past the knob's 24 dB limit. Trim the extra level as they flatten towards a square.\n\t\tx = x * (1 - 0.015 * max(boost - 24, 0));\n\t\tlv = lv + (x - lv) * quick;\n\t\t// Low notes stay in the middle, the others take fixed places left and right of it. One voice alone stands in the middle.\n\t\tx = mode == 0 ? 0.01 * width * clamp((pitch - 40) / 20, 0, 1) * (2 * fract(pitch * 0.618034) - 1) : 0;\n\t\tpl = pl + (sqrt(1 - 0.9 * x) - pl) * quick;\n\t\tpr = pr + (sqrt(1 + 0.9 * x) - pr) * quick;\n\t\tx = env * lv;\n\t\tdleft = (x * pl - left) * per;\n\t\tdright = (x * pr - right) * per;\n\t\talive = stage > 0 || left + right > 0.0000001;\n\t\tfresh = 0;\n\t\tstruck = 0;\n\t}\n\tcount = count - 1;\n\tbig = big + dbig;\n\tinto = into + dinto;\n\tback = back + dback;\n\tleft = left + dleft;\n\tright = right + dright;\n\tdust = dust * gn - middle;\n\n\t// First half of the sample. t is the phase, s that of the other edge of the pulse, z how far t is from the middle.\n\tt = fract(p1 + d1);\n\ts = fract(t + w1);\n\tz = abs(t - 0.5);\n\tx = a1 * t - b1 * s + q1 * z;\n\tsub_ = flip;\n\tif (z > e1) {\n\t\ty = (0.5 - z) * r1;\n\t\tr = rest(y);\n\t\tx = x + (t < 0.5 ? a1 : -a1) * r - q1 * near1 * corner(y);\n\t\tflip = t < d1 ? -flip : flip;\n\t\tsub_ = flip * (1 - 2 * r);\n\t}\n\tif (z < near1) {\n\t\tx = x + q1 * near1 * corner(z * r1);\n\t}\n\tz = abs(s - 0.5);\n\tif (z > e1) {\n\t\tx = x - (s < 0.5 ? b1 : -b1) * rest((0.5 - z) * r1);\n\t}\n\to = x + sub_ * gs + dust;\n\tu = fract(p2 + d2);\n\ts = fract(u + w2);\n\tz = abs(u - 0.5);\n\tx = a2 * u - b2 * s + q2 * z;\n\tif (z > e2) {\n\t\ty = (0.5 - z) * r2;\n\t\tx = x + (u < 0.5 ? a2 : -a2) * rest(y) - q2 * near2 * corner(y);\n\t}\n\tif (z < near2) {\n\t\tx = x + q2 * near2 * corner(z * r2);\n\t}\n\tz = abs(s - 0.5);\n\tif (z > e2) {\n\t\tx = x - (s < 0.5 ? b2 : -b2) * rest((0.5 - z) * r2);\n\t}\n\tx = o + x;\n\tr = sqrt(1 + x * x);\n\ty = (x + last) / (r + root);\n\tlast = x;\n\troot = r;\n\tx = soft(into * y - back * (big * (big * (big * s1 + s2) + s3) + s4));\n\tv = big * (x - s1);\n\tx = s1 + v;\n\ts1 = x + v;\n\tv = big * (x - s2);\n\ty = s2 + v;\n\ts2 = y + v;\n\tv = big * (y - s3);\n\tx = s3 + v;\n\ts3 = x + v;\n\tv = big * (x - s4);\n\tx = s4 + v;\n\ts4 = x + v;\n\tya = x + tap * (y - x);\n\n\t// Second half, the same again.\n\tt = fract(t + d1);\n\tp1 = t;\n\ts = fract(t + w1);\n\tz = abs(t - 0.5);\n\tx = a1 * t - b1 * s + q1 * z;\n\tsub_ = flip;\n\tif (z > e1) {\n\t\ty = (0.5 - z) * r1;\n\t\tr = rest(y);\n\t\tx = x + (t < 0.5 ? a1 : -a1) * r - q1 * near1 * corner(y);\n\t\tflip = t < d1 ? -flip : flip;\n\t\tsub_ = flip * (1 - 2 * r);\n\t}\n\tif (z < near1) {\n\t\tx = x + q1 * near1 * corner(z * r1);\n\t}\n\tz = abs(s - 0.5);\n\tif (z > e1) {\n\t\tx = x - (s < 0.5 ? b1 : -b1) * rest((0.5 - z) * r1);\n\t}\n\to = x + sub_ * gs + dust;\n\tu = fract(u + d2);\n\tp2 = u;\n\ts = fract(u + w2);\n\tz = abs(u - 0.5);\n\tx = a2 * u - b2 * s + q2 * z;\n\tif (z > e2) {\n\t\ty = (0.5 - z) * r2;\n\t\tx = x + (u < 0.5 ? a2 : -a2) * rest(y) - q2 * near2 * corner(y);\n\t}\n\tif (z < near2) {\n\t\tx = x + q2 * near2 * corner(z * r2);\n\t}\n\tz = abs(s - 0.5);\n\tif (z > e2) {\n\t\tx = x - (s < 0.5 ? b2 : -b2) * rest((0.5 - z) * r2);\n\t}\n\tx = o + x;\n\tr = sqrt(1 + x * x);\n\ty = (x + last) / (r + root);\n\tlast = x;\n\troot = r;\n\tx = soft(into * y - back * (big * (big * (big * s1 + s2) + s3) + s4));\n\tv = big * (x - s1);\n\tx = s1 + v;\n\ts1 = x + v;\n\tv = big * (x - s2);\n\ty = s2 + v;\n\ts2 = y + v;\n\tv = big * (y - s3);\n\tx = s3 + v;\n\ts3 = x + v;\n\tv = big * (x - s4);\n\tx = s4 + v;\n\ts4 = x + v;\n\tyb = x + tap * (y - x);\n\n\t// Back to the sample fast, without the mean.\n\tx = all(yb, 0.066691629671, m0, m1);\n\ty = all(x, 0.441964767273, m1, m2);\n\tz = all(y, 0.795088603512, m2, m3);\n\tm0 = yb;\n\tm1 = x;\n\tm2 = y;\n\tm3 = z;\n\tx = all(ya, 0.235677024895, n0, n1);\n\ty = all(x, 0.634402037785, n1, n2);\n\tv = all(y, 0.932599892113, n2, n3);\n\tn0 = ya;\n\tn1 = x;\n\tn2 = y;\n\tn3 = v;\n\tx = 0.5 * (z + v);\n\tlow = low + kd * (x - low);\n\tx = x - low;\n\tone = x * left;\n\ttwo = x * right;\n}\nout1 = one;\nout2 = two;\n// How far the envelope is. The voice is switched off when it stays at 0.\nout3 = alive ? max(env, 0.00002) : 0;\n",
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