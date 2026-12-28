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
					"text": "gen~ @title rudiment_m",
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
									"code": "// Openata Drum Kit Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/rudiment_m/voice.genexpr\n// A drum kit of eleven drums in one voice. Every drum has its own block, and a block is skipped while its drum is silent.\n// Sources: our own plugin Rudiment (Technical/plugins/rudiment/src/recipe.rs: pitches, decay times and balance of the drums);\n// N. H. Fletcher and T. D. Rossing, The Physics of Musical Instruments, 2nd ed. 1998 (partials of the ideal membrane: 1, 1.593, 2.136);\n// V. Zavalishin, The Art of VA Filter Design (the filter); V. Valimaki and A. Huovilainen, \"Antialiasing Oscillators in Subtractive\n// Synthesis\", IEEE Signal Processing Magazine 24(2), 2007 (the band-limited square); J. Parker, V. Zavalishin, E. Le Bivic,\n// \"Reducing the Aliasing of Nonlinear Waveshaping Using Continuous-Time Convolution\", DAFx-16 (the clipper); J.-M. Jot and\n// A. Chaigne, \"Digital Delay Networks for Designing Artificial Reverberators\", AES 90, 1991 (the room).\n// Notes arrive as numbered events in sixteen places, and pressure and slide in sixteen others, so that a whole chord in one instant is\n// heard and a stream of pressure cannot push a note out: see device.py.\n// Cost, counted while it runs, room off: about 320 simple operations a sample for one drum and 1450 for all eleven, with 2 to 5\n// exponentials, sines or roots. The coefficients of one drum are worked out every 5 samples in turn, and at once at a hit.\n// Drums: 0 kick, 1 snare, 2 rim, 3 clap, 4 and 5 toms, 6 hats, 7 crash, 8 ride, 9 percussion, 10 shaker.\n// Two kinds of line are written out by device.py: \"// @events\" (Params of the events) and \"// @history a b\" (one History for each name, from 0).\n\n// A phase in turns, kept between -0.5 and 0.5.\nturn(p) {\n\treturn p - floor(p + 0.5);\n}\n// Sine of such a phase. Harmonics 84 dB down.\nsinus(p) {\n\ta = abs(p);\n\tq = min(a, 0.5 - a);\n\tz = q * q;\n\ts = q * (6.28127982 + z * (73.58516065 * z - 41.09522076));\n\treturn p < 0 ? -s : s;\n}\n// Square with rounded edges. over is one over the step of the phase.\nsquare(p, over) {\n\ta = abs(p);\n\tc = max(1 - min(a, 0.5 - a) * over, 0);\n\ts = 1 - c * c;\n\treturn p < 0 ? -s : s;\n}\n// Close to tanh, and exactly 1 from 3 up.\nsquash(x) {\n\ta = clamp(x, -3, 3);\n\tb = a * a;\n\treturn a * (27 + b) / (27 + 9 * b);\n}\n// Factor of one sample for a fall by 60 dB in ms, at most 12 seconds, and for a fall to 1 / e.\nfalls(ms, dt) {\n\treturn exp(-6.907755 * dt / clamp(fixnan(ms), 3, 12000));\n}\nsinks(ms, dt) {\n\treturn exp(-dt / max(fixnan(ms), 0.5));\n}\n// First-order low-pass, one step.\nslip(x, y, c) {\n\treturn y + c * (x - y);\n}\ncorner(hz) {\n\treturn 1 - exp(-twopi * min(fixnan(hz), 0.45 * samplerate) / samplerate);\n}\n// Second-order filter, one step: high-pass, band-pass and the two new states. g is the tangent of the corner, k is 1 / Q, d comes from tame().\nstate(x, g, k, d, a, b) {\n\th = (x - (g + k) * a - b) * d;\n\tm = g * h + a;\n\tlow = g * m + b;\n\treturn h, m, g * h + m, g * m + low;\n}\ntame(g, k) {\n\treturn 1 / (1 + g * (g + k));\n}\nslope(hz) {\n\treturn tan(pi * clamp(fixnan(hz), 20, 0.45 * samplerate) / samplerate);\n}\n// One eleventh and one sixteenth of a list.\ndrum_of(d, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) {\n\treturn d < 4 ? (d < 2 ? (d < 1 ? a0 : a1) : d < 3 ? a2 : a3) : d < 8 ? (d < 6 ? (d < 5 ? a4 : a5) : d < 7 ? a6 : a7) : d < 9 ? a8 : d < 10 ? a9 : a10;\n}\nevent_of(i, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15) {\n\treturn i < 8 ? (i < 4 ? (i < 2 ? (i < 1 ? a0 : a1) : i < 3 ? a2 : a3) : i < 6 ? (i < 5 ? a4 : a5) : i < 7 ? a6 : a7) : i < 12 ? (i < 10 ? (i < 9 ? a8 : a9) : i < 11 ? a10 : a11) : i < 14 ? (i < 13 ? a12 : a13) : i < 15 ? a14 : a15;\n}\n// The usual drum map (General MIDI, 35 to 81). Outside it the sixteen pads from C1 repeat.\n// Returns the drum, its tuning in semitones and its kind: tight snare 1; closed 0, pedal 1, open hat 2; bell of the ride 1;\n// percussion of wood 0, skin 0.5, metal 1; tambourine 1.\nplays(key) {\n\tn = key >= 35 && key <= 81 ? key : 36 + wrap(key - 36, 0, 16);\n\that = n == 42 || n == 44 || n == 46;\n\tcrash = n == 49 || n == 52 || n == 55 || n == 57;\n\tride = n == 51 || n == 53 || n == 59;\n\tshaken = n == 54 || n == 69 || n == 70 || n == 73 || n == 74;\n\twood = n == 58 || n == 75 || n == 76 || n == 77;\n\tskin = n >= 60 && n <= 66 || n == 78 || n == 79;\n\td = n <= 36 ? 0 : n == 37 ? 2 : n == 38 || n == 40 ? 1 : n == 39 ? 3 : hat ? 6 : crash ? 7 : ride ? 8 : n <= 50 ? 4 : shaken ? 10 : 9;\n\ttom = n == 41 ? -9 : n == 43 ? -5.5 : n == 45 ? -2 : n == 47 ? 1.5 : n == 48 ? 4 : 7;\n\tcymbal = n == 52 ? 5 : n == 55 ? 8 : n == 57 ? 2 : n == 59 ? 1 : 0;\n\t// Percussion counts from 440 Hz: bongos, congas, timbales, agogos, whistles, claves, blocks, cuicas, triangles.\n\tlow = n == 60 ? -1 : n == 61 ? -6 : n == 62 ? -4 : n == 63 ? -8 : n == 64 ? -13 : n == 65 ? 1 : n == 66 ? -4 : n == 67 ? 12 : n == 68 ? 7 : n == 71 ? 28 : 26;\n\ttop = n == 75 ? 29 : n == 76 ? 15 : n == 77 ? 9 : n == 78 ? 6 : n == 79 ? 0 : 39;\n\tsmall = n == 56 ? 4 : n == 58 ? 20 : n <= 72 ? low : top;\n\treturn d, n == 35 ? -2 : n == 40 ? 4 : d == 4 ? tom : d == 7 || d == 8 ? cymbal : d == 9 ? small : n == 69 ? 3 : n >= 73 ? -5 : 0, n == 40 ? 1 : hat ? (n - 42) * 0.5 : n == 53 || n == 54 ? 1 : d == 9 ? (wood ? 0 : skin ? 0.5 : 1) : 0;\n}\n// Skin of a kick, snare or tom: three sines whose pitch falls together, bent by a fourth for metal. Returns the sum and four phases.\nskins(p, q, r, m, f, rq, rr, a, b, c, bent) {\n\tm1 = turn(m + 1.71 * f);\n\tp1 = turn(p + f);\n\tq1 = turn(q + rq * f);\n\tr1 = turn(r + rr * f);\n\tu = bent * sinus(m1);\n\treturn a * sinus(turn(p1 + u)) + b * sinus(turn(q1 + u)) + c * sinus(r1), p1, q1, r1, m1;\n}\n// A partial of steady pitch: a point on a circle, turned a little further. Returns both coordinates.\nspin(a, b, c, s) {\n\treturn c * a - s * b, s * a + c * b;\n}\nParam tune(0, min=-12, max=12);\nParam ring(100, min=25, max=400);\nParam snap(50, min=0, max=100);\nParam material(30, min=0, max=100);\nParam tone(0, min=-100, max=100);\nParam drive(6, min=0, max=30);\nParam room(16, min=0, max=100);\nParam drum(0, min=0, max=12);\nParam level(-5, min=-30, max=0);\nParam touch(75, min=0, max=100);\nParam human(30, min=0, max=100);\nParam press(50, min=-100, max=100);\nParam press_to(0, min=0, max=4);\nParam move(40, min=-100, max=100);\nParam move_to(0, min=0, max=2);\nParam punch(50, min=0, max=100);\nParam wires(55, min=0, max=100);\nParam wood(30, min=0, max=100);\nParam hands(40, min=0, max=100);\nParam drop(40, min=0, max=100);\nParam metal(60, min=0, max=100);\nParam ping(40, min=0, max=100);\nParam body(0, min=-100, max=100);\nParam kick_tune(0, min=-12, max=12);\nParam snare_tune(0, min=-12, max=12);\nParam rim_tune(0, min=-12, max=12);\nParam clap_tune(0, min=-12, max=12);\nParam tom_tune(0, min=-12, max=12);\nParam hat_tune(0, min=-12, max=12);\nParam cym_tune(0, min=-12, max=12);\nParam perc_tune(0, min=-12, max=12);\nParam kick_ring(100, min=20, max=400);\nParam snare_ring(100, min=20, max=400);\nParam rim_ring(100, min=20, max=400);\nParam clap_ring(100, min=20, max=400);\nParam tom_ring(100, min=20, max=400);\nParam hat_ring(100, min=20, max=400);\nParam cym_ring(100, min=20, max=400);\nParam perc_ring(100, min=20, max=400);\nParam kick_level(0, min=-30, max=12);\nParam snare_level(0, min=-30, max=12);\nParam rim_level(0, min=-30, max=12);\nParam clap_level(0, min=-30, max=12);\nParam tom_level(0, min=-30, max=12);\nParam hat_level(0, min=-30, max=12);\nParam cym_level(0, min=-30, max=12);\nParam perc_level(0, min=-30, max=12);\nParam size(35, min=0, max=100);\nParam width(60, min=0, max=100);\nParam open_ring(100, min=25, max=400);\nParam keys(0, min=0, max=1);\nParam velocity(0, min=0, max=127);\nParam key0(0, min=0, max=127);\nParam key1(0, min=0, max=127);\nParam key2(0, min=0, max=127);\nParam key3(0, min=0, max=127);\nParam key4(0, min=0, max=127);\nParam key5(0, min=0, max=127);\nParam key6(0, min=0, max=127);\nParam key7(0, min=0, max=127);\nParam key8(0, min=0, max=127);\nParam key9(0, min=0, max=127);\nParam key10(0, min=0, max=127);\nParam key11(0, min=0, max=127);\nParam key12(0, min=0, max=127);\nParam key13(0, min=0, max=127);\nParam key14(0, min=0, max=127);\nParam key15(0, min=0, max=127);\nParam val0(0, min=0, max=127);\nParam val1(0, min=0, max=127);\nParam val2(0, min=0, max=127);\nParam val3(0, min=0, max=127);\nParam val4(0, min=0, max=127);\nParam val5(0, min=0, max=127);\nParam val6(0, min=0, max=127);\nParam val7(0, min=0, max=127);\nParam val8(0, min=0, max=127);\nParam val9(0, min=0, max=127);\nParam val10(0, min=0, max=127);\nParam val11(0, min=0, max=127);\nParam val12(0, min=0, max=127);\nParam val13(0, min=0, max=127);\nParam val14(0, min=0, max=127);\nParam val15(0, min=0, max=127);\nParam how0(0, min=0, max=127);\nParam how1(0, min=0, max=127);\nParam how2(0, min=0, max=127);\nParam how3(0, min=0, max=127);\nParam how4(0, min=0, max=127);\nParam how5(0, min=0, max=127);\nParam how6(0, min=0, max=127);\nParam how7(0, min=0, max=127);\nParam how8(0, min=0, max=127);\nParam how9(0, min=0, max=127);\nParam how10(0, min=0, max=127);\nParam how11(0, min=0, max=127);\nParam how12(0, min=0, max=127);\nParam how13(0, min=0, max=127);\nParam how14(0, min=0, max=127);\nParam how15(0, min=0, max=127);\nParam who0(0, min=0, max=127);\nParam who1(0, min=0, max=127);\nParam who2(0, min=0, max=127);\nParam who3(0, min=0, max=127);\nParam who4(0, min=0, max=127);\nParam who5(0, min=0, max=127);\nParam who6(0, min=0, max=127);\nParam who7(0, min=0, max=127);\nParam who8(0, min=0, max=127);\nParam who9(0, min=0, max=127);\nParam who10(0, min=0, max=127);\nParam who11(0, min=0, max=127);\nParam who12(0, min=0, max=127);\nParam who13(0, min=0, max=127);\nParam who14(0, min=0, max=127);\nParam who15(0, min=0, max=127);\nParam amt0(0, min=0, max=127);\nParam amt1(0, min=0, max=127);\nParam amt2(0, min=0, max=127);\nParam amt3(0, min=0, max=127);\nParam amt4(0, min=0, max=127);\nParam amt5(0, min=0, max=127);\nParam amt6(0, min=0, max=127);\nParam amt7(0, min=0, max=127);\nParam amt8(0, min=0, max=127);\nParam amt9(0, min=0, max=127);\nParam amt10(0, min=0, max=127);\nParam amt11(0, min=0, max=127);\nParam amt12(0, min=0, max=127);\nParam amt13(0, min=0, max=127);\nParam amt14(0, min=0, max=127);\nParam amt15(0, min=0, max=127);\nParam way0(0, min=0, max=127);\nParam way1(0, min=0, max=127);\nParam way2(0, min=0, max=127);\nParam way3(0, min=0, max=127);\nParam way4(0, min=0, max=127);\nParam way5(0, min=0, max=127);\nParam way6(0, min=0, max=127);\nParam way7(0, min=0, max=127);\nParam way8(0, min=0, max=127);\nParam way9(0, min=0, max=127);\nParam way10(0, min=0, max=127);\nParam way11(0, min=0, max=127);\nParam way12(0, min=0, max=127);\nParam way13(0, min=0, max=127);\nParam way14(0, min=0, max=127);\nParam way15(0, min=0, max=127);\nParam count(0, min=0, max=100000000);\nParam moves(0, min=0, max=100000000);\nData vel(11);\nData semi(11);\nData kind(11);\nData keyof(11);\nData chan(11);\nData down(11);\nData fresh(11);\nData alive(11);\nData born(11);\nData origin(11);\nData luck_a(11);\nData luck_b(11);\nData luck_c(11);\nData luck_d(11);\nData leaned(11);\nData moved(11);\nData ratio(11);\nData lasts(11);\nData left_of(11);\nData right_of(11);\nData place(11);\nData swell(11);\nData push(17);\nData slid(17);\nData pushed(128);\nData line_a(8192);\nData line_b(8192);\nData line_c(8192);\nData line_d(8192);\nData smear_a(2048);\nData smear_b(2048);\nHistory ran(0);\nHistory seen(0);\nHistory felt(0);\nHistory was(0);\nHistory clock(0);\nHistory glide(0);\nHistory k3(0);\nHistory k6(0);\nHistory k9(0);\nHistory k24(0);\nHistory k38(0);\nHistory k60(0);\nHistory k110(0);\nHistory low9(0);\nHistory low5(0);\nHistory spill_l(0);\nHistory spill_r(0);\nHistory heard(0);\nHistory ki_on(0);\nHistory ki_p(0);\nHistory ki_q(0);\nHistory ki_r(0);\nHistory ki_m(0);\nHistory ki_e(0);\nHistory ki_o(0);\nHistory ki_a(0);\nHistory ki_b(0);\nHistory ki_n(0);\nHistory ki_h(0);\nHistory ki_y(0);\nHistory ki_l(0);\nHistory ki_v(0);\nHistory ki_f(0);\nHistory ki_fa(0);\nHistory ki_fb(0);\nHistory ki_ke(0);\nHistory ki_ko(0);\nHistory ki_kn(0);\nHistory ki_o1(0);\nHistory ki_o2(0);\nHistory ki_u(0);\nHistory ki_nn(0);\nHistory ki_c(0);\nHistory ki_sw(0);\nHistory sn_on(0);\nHistory sn_p(0);\nHistory sn_q(0);\nHistory sn_r(0);\nHistory sn_m(0);\nHistory sn_e(0);\nHistory sn_o(0);\nHistory sn_a(0);\nHistory sn_b(0);\nHistory sn_n(0);\nHistory sn_t(0);\nHistory sn_1(0);\nHistory sn_2(0);\nHistory sn_y(0);\nHistory sn_l(0);\nHistory sn_v(0);\nHistory sn_z(0);\nHistory sn_f(0);\nHistory sn_fa(0);\nHistory sn_ke(0);\nHistory sn_ko(0);\nHistory sn_kn(0);\nHistory sn_kt(0);\nHistory sn_o1(0);\nHistory sn_o2(0);\nHistory sn_o3(0);\nHistory sn_u(0);\nHistory sn_nn(0);\nHistory sn_nt(0);\nHistory sn_g(0);\nHistory sn_d(0);\nHistory sn_c(0);\nHistory sn_sw(0);\nHistory ri_on(0);\nHistory ri_a1(0);\nHistory ri_b1(0);\nHistory ri_a2(0);\nHistory ri_b2(0);\nHistory ri_a3(0);\nHistory ri_b3(0);\nHistory ri_e(0);\nHistory ri_o(0);\nHistory ri_n(0);\nHistory ri_h(0);\nHistory ri_y(0);\nHistory ri_l(0);\nHistory ri_v(0);\nHistory ri_z(0);\nHistory ri_c1(0);\nHistory ri_s1(0);\nHistory ri_c2(0);\nHistory ri_s2(0);\nHistory ri_c3(0);\nHistory ri_s3(0);\nHistory ri_o1(0);\nHistory ri_o2(0);\nHistory ri_o3(0);\nHistory ri_ke(0);\nHistory ri_ko(0);\nHistory ri_kn(0);\nHistory ri_nn(0);\nHistory ri_c(0);\nHistory ri_sw(0);\nHistory cl_on(0);\nHistory cl_i(0);\nHistory cl_t(0);\nHistory cl_n(0);\nHistory cl_1(0);\nHistory cl_2(0);\nHistory cl_y(0);\nHistory cl_l(0);\nHistory cl_v(0);\nHistory cl_z(0);\nHistory cl_w(0);\nHistory cl_gap(0);\nHistory cl_kt(0);\nHistory cl_kn(0);\nHistory cl_nn(0);\nHistory cl_g(0);\nHistory cl_d(0);\nHistory cl_c(0);\nHistory cl_sw(0);\nHistory ta_on(0);\nHistory ta_p(0);\nHistory ta_q(0);\nHistory ta_r(0);\nHistory ta_m(0);\nHistory ta_e(0);\nHistory ta_o(0);\nHistory ta_a(0);\nHistory ta_b(0);\nHistory ta_n(0);\nHistory ta_h(0);\nHistory ta_y(0);\nHistory ta_l(0);\nHistory ta_v(0);\nHistory ta_f(0);\nHistory ta_fa(0);\nHistory ta_fb(0);\nHistory ta_ke(0);\nHistory ta_ko(0);\nHistory ta_kn(0);\nHistory ta_o1(0);\nHistory ta_o2(0);\nHistory ta_o3(0);\nHistory ta_u(0);\nHistory ta_nn(0);\nHistory ta_c(0);\nHistory ta_sw(0);\nHistory tb_on(0);\nHistory tb_p(0);\nHistory tb_q(0);\nHistory tb_r(0);\nHistory tb_m(0);\nHistory tb_e(0);\nHistory tb_o(0);\nHistory tb_a(0);\nHistory tb_b(0);\nHistory tb_n(0);\nHistory tb_h(0);\nHistory tb_y(0);\nHistory tb_l(0);\nHistory tb_v(0);\nHistory tb_f(0);\nHistory tb_fa(0);\nHistory tb_fb(0);\nHistory tb_ke(0);\nHistory tb_ko(0);\nHistory tb_kn(0);\nHistory tb_o1(0);\nHistory tb_o2(0);\nHistory tb_o3(0);\nHistory tb_u(0);\nHistory tb_nn(0);\nHistory tb_c(0);\nHistory tb_sw(0);\nHistory me_1(0);\nHistory me_2(0);\nHistory me_3(0);\nHistory me_4(0);\nHistory me_5(0);\nHistory me_6(0);\nHistory me_f(0);\nHistory me_v(0);\nHistory ha_on(0);\nHistory ha_t(0);\nHistory ha_n(0);\nHistory ha_1(0);\nHistory ha_2(0);\nHistory ha_3(0);\nHistory ha_4(0);\nHistory ha_y(0);\nHistory ha_l(0);\nHistory ha_v(0);\nHistory ha_kt(0);\nHistory ha_kn(0);\nHistory ha_g(0);\nHistory ha_d1(0);\nHistory ha_d2(0);\nHistory ha_mm(0);\nHistory ha_nm(0);\nHistory ha_nn(0);\nHistory ha_c(0);\nHistory ha_sw(0);\nHistory cr_on(0);\nHistory cr_t(0);\nHistory cr_s(0);\nHistory cr_u(0);\nHistory cr_n(0);\nHistory cr_1(0);\nHistory cr_2(0);\nHistory cr_y(0);\nHistory cr_l(0);\nHistory cr_v(0);\nHistory cr_a1(0);\nHistory cr_b1(0);\nHistory cr_a2(0);\nHistory cr_b2(0);\nHistory cr_a3(0);\nHistory cr_b3(0);\nHistory cr_a4(0);\nHistory cr_b4(0);\nHistory cr_c1(0);\nHistory cr_s1(0);\nHistory cr_c2(0);\nHistory cr_s2(0);\nHistory cr_c3(0);\nHistory cr_s3(0);\nHistory cr_c4(0);\nHistory cr_s4(0);\nHistory cr_kt(0);\nHistory cr_ks(0);\nHistory cr_ku(0);\nHistory cr_kn(0);\nHistory cr_g(0);\nHistory cr_d(0);\nHistory cr_mm(0);\nHistory cr_nm(0);\nHistory cr_nn(0);\nHistory cr_o(0);\nHistory cr_c(0);\nHistory cr_sw(0);\nHistory rd_on(0);\nHistory rd_t(0);\nHistory rd_n(0);\nHistory rd_e(0);\nHistory rd_o(0);\nHistory rd_1(0);\nHistory rd_2(0);\nHistory rd_y(0);\nHistory rd_l(0);\nHistory rd_v(0);\nHistory rd_a1(0);\nHistory rd_b1(0);\nHistory rd_a2(0);\nHistory rd_b2(0);\nHistory rd_a3(0);\nHistory rd_b3(0);\nHistory rd_a4(0);\nHistory rd_b4(0);\nHistory rd_c1(0);\nHistory rd_s1(0);\nHistory rd_c2(0);\nHistory rd_s2(0);\nHistory rd_c3(0);\nHistory rd_s3(0);\nHistory rd_c4(0);\nHistory rd_s4(0);\nHistory rd_kt(0);\nHistory rd_kn(0);\nHistory rd_ke(0);\nHistory rd_ko(0);\nHistory rd_g(0);\nHistory rd_d(0);\nHistory rd_mm(0);\nHistory rd_nm(0);\nHistory rd_nn(0);\nHistory rd_p(0);\nHistory rd_c(0);\nHistory rd_sw(0);\nHistory pe_on(0);\nHistory pe_a1(0);\nHistory pe_b1(0);\nHistory pe_a2(0);\nHistory pe_b2(0);\nHistory pe_a3(0);\nHistory pe_b3(0);\nHistory pe_e(0);\nHistory pe_o(0);\nHistory pe_n(0);\nHistory pe_f(0);\nHistory pe_h(0);\nHistory pe_y(0);\nHistory pe_l(0);\nHistory pe_v(0);\nHistory pe_z(0);\nHistory pe_c1(0);\nHistory pe_s1(0);\nHistory pe_c2(0);\nHistory pe_s2(0);\nHistory pe_c3(0);\nHistory pe_s3(0);\nHistory pe_o2(0);\nHistory pe_o3(0);\nHistory pe_ke(0);\nHistory pe_ko(0);\nHistory pe_kn(0);\nHistory pe_nn(0);\nHistory pe_c(0);\nHistory pe_q(0);\nHistory pe_sw(0);\nHistory sh_on(0);\nHistory sh_t(0);\nHistory sh_i(0);\nHistory sh_1(0);\nHistory sh_2(0);\nHistory sh_y(0);\nHistory sh_l(0);\nHistory sh_v(0);\nHistory sh_z(0);\nHistory sh_kt(0);\nHistory sh_ki(0);\nHistory sh_g(0);\nHistory sh_d(0);\nHistory sh_c(0);\nHistory sh_mm(0);\nHistory sh_sw(0);\nHistory rm_on(0);\nHistory rm_i(0);\nHistory rm_a(0);\nHistory rm_b(0);\nHistory rm_c(0);\nHistory rm_d(0);\nHistory rm_loud(0);\nHistory rm_t1(0);\nHistory rm_t2(0);\nHistory rm_t3(0);\nHistory rm_t4(0);\nHistory rm_u1(0);\nHistory rm_u2(0);\nHistory rm_g1(0);\nHistory rm_g2(0);\nHistory rm_g3(0);\nHistory rm_g4(0);\nHistory rm_damp(0);\nHistory rm_in(0);\nHistory low_l(0);\nHistory low_r(0);\nHistory last_l(0);\nHistory last_r(0);\nHistory root_l(0);\nHistory root_r(0);\nHistory slope_l(0);\nHistory slope_r(0);\nHistory tilt_low(0);\nHistory tilt_high(0);\nHistory tilt_c(0);\nHistory push_to(0);\nHistory push_now(0);\nHistory out_to(0);\nHistory out_now(0);\n\ndt = 1000 / samplerate;\nwhite = noise();\nstruck = 0;\nsettle = clock == 0;\nif (settle) {\n\t// Every knob passes fixnan before it can reach a memory: what is not a number must not stay.\n\tglide = 1 - exp(-1000 / (5 * samplerate));\n\ttilt_low = dbtoa(-0.07 * fixnan(tone));\n\ttilt_high = dbtoa(0.07 * fixnan(tone));\n\ttilt_c = corner(1100);\n\tk3 = sinks(3, dt);\n\tk6 = sinks(6, dt);\n\tk9 = sinks(9, dt);\n\tk24 = sinks(24, dt);\n\tk38 = sinks(38, dt);\n\tk60 = sinks(60, dt);\n\tk110 = sinks(110, dt);\n\tlow9 = corner(900);\n\tlow5 = corner(500);\n\t// How hard the clipper is driven, and its gain after that. An ordinary hit stays about equally loud, and nothing passes 0.97.\n\tpush_to = 0.7 * dbtoa(fixnan(drive));\n\tout_to = 0.97 * dbtoa(fixnan(level)) * sqrt((1 + 0.25 * push_to * push_to) / 1.1225) * 0.7 / push_to;\n}\n\n// ---------------------------------------------------------------- events\n// When Live starts its sound again, this code starts from nothing while the count of old events stays. They are not played again.\nif (ran == 0) {\n\tran = 1;\n\tseen = count > 16 ? count - 1 : 0;\n\tfelt = max(moves - 16, 0);\n\t// A controller that sends no slide plays the middle of every pad. Place 0 holds that middle for good.\n\tfor (i = 0; i < 17; i += 1) {\n\t\tpoke(slid, 64, i);\n\t}\n}\n// The velocity Param is that of the last hit. Only switching the device off makes it 0: every finger is lifted. The same if notes were lost.\nfree = velocity == 0 && was > 0 || count - seen > 16;\nif (free) {\n\tfor (i = 0; i < 11; i += 1) {\n\t\tpoke(down, 0, i);\n\t}\n}\nwas = velocity;\nif (moves != felt) {\n\tfor (n = moves < felt || moves - felt > 16 ? max(moves - 15, 1) : felt + 1; n <= moves; n += 1) {\n\t\ti = (n - 1) % 16;\n\t\ta = event_of(i, who0, who1, who2, who3, who4, who5, who6, who7, who8, who9, who10, who11, who12, who13, who14, who15);\n\t\tb = clamp(fixnan(event_of(i, amt0, amt1, amt2, amt3, amt4, amt5, amt6, amt7, amt8, amt9, amt10, amt11, amt12, amt13, amt14, amt15)), 0, 127);\n\t\tc = event_of(i, way0, way1, way2, way3, way4, way5, way6, way7, way8, way9, way10, way11, way12, way13, way14, way15);\n\t\tif (c == 1) {\n\t\t\tpoke(pushed, b, clamp(a, 0, 127));\n\t\t} else if (c == 2) {\n\t\t\tpoke(push, b, clamp(a, 1, 16));\n\t\t} else if (c == 3) {\n\t\t\tpoke(slid, b, clamp(a, 1, 16));\n\t\t}\n\t}\n\tfelt = moves;\n}\nif (count != seen) {\n\tfor (n = count < seen || count - seen > 16 ? max(count - 15, 1) : seen + 1; n <= count; n += 1) {\n\t\ti = (n - 1) % 16;\n\t\ta = clamp(floor(event_of(i, key0, key1, key2, key3, key4, key5, key6, key7, key8, key9, key10, key11, key12, key13, key14, key15)), 0, 127);\n\t\tb = clamp(event_of(i, val0, val1, val2, val3, val4, val5, val6, val7, val8, val9, val10, val11, val12, val13, val14, val15), 0, 127);\n\t\tc = clamp(event_of(i, how0, how1, how2, how3, how4, how5, how6, how7, how8, how9, how10, how11, how12, how13, how14, how15), 1, 16);\n\t\tif (b > 0) {\n\t\t\td, s, k = plays(a);\n\t\t\tif (drum > 0) {\n\t\t\t\t// One drum on all keys, tuned around C3, the key that a pad of a Drum Rack sends.\n\t\t\t\td = drum_of(drum - 1, 0, 1, 2, 3, 4, 4, 6, 6, 7, 8, drum == 11 ? 9 : 10);\n\t\t\t\ts = (keys == 0 ? a - 60 : 0) + (drum == 5 ? -6 : drum == 6 ? 3 : 0);\n\t\t\t\tk = drum == 8 ? 2 : drum == 11 ? 0.5 : 0;\n\t\t\t}\n\t\t\tif (d == 4) {\n\t\t\t\t// Two toms ring together. The same key takes its own again, a new one the silent or the older.\n\t\t\t\td = peek(alive, 4) && peek(keyof, 4) == a ? 4 : peek(alive, 5) && peek(keyof, 5) == a ? 5 : peek(alive, 4) == 0 ? 4 : peek(alive, 5) == 0 ? 5 : peek(born, 4) <= peek(born, 5) ? 4 : 5;\n\t\t\t}\n\t\t\tpoke(vel, b / 127, d);\n\t\t\tpoke(semi, s, d);\n\t\t\tpoke(kind, k, d);\n\t\t\tpoke(keyof, a, d);\n\t\t\tpoke(chan, c, d);\n\t\t\tpoke(born, n, d);\n\t\t\tpoke(down, 1, d);\n\t\t\tpoke(fresh, 1, d);\n\t\t\tpoke(alive, 1, d);\n\t\t\tpoke(origin, peek(slid, c) / 127, d);\n\t\t\tpoke(moved, peek(slid, c) / 127, d);\n\t\t\tpoke(leaned, 0, d);\n\t\t\t// Four numbers from -1 to 1 that depend on nothing but how many events came before.\n\t\t\tpoke(luck_a, 2 * fract(abs(sin(12.9898 * n)) * 43758.5453) - 1, d);\n\t\t\tpoke(luck_b, 2 * fract(abs(sin(78.233 * n)) * 43758.5453) - 1, d);\n\t\t\tpoke(luck_c, 2 * fract(abs(sin(39.425 * n)) * 43758.5453) - 1, d);\n\t\t\tpoke(luck_d, 2 * fract(abs(sin(26.651 * n)) * 43758.5453) - 1, d);\n\t\t\tstruck = 1;\n\t\t} else {\n\t\t\tpoke(pushed, 0, a);\n\t\t\tif (c > 1) {\n\t\t\t\tpoke(push, 0, c);\n\t\t\t}\n\t\t\tfor (j = 0; j < 11; j += 1) {\n\t\t\t\tif (peek(keyof, j) == a && peek(chan, j) == c) {\n\t\t\t\t\tpoke(down, 0, j);\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n\tseen = count;\n\tfree = 1;\n\tfor (i = 0; i < 11; i += 1) {\n\t\tfree = peek(down, i) ? 0 : free;\n\t}\n}\n// No finger on any pad: no pressure either, also if the message that says so got lost.\nif (free) {\n\tfor (i = 0; i < 128; i += 1) {\n\t\tpoke(pushed, 0, i);\n\t\tif (i < 17) {\n\t\t\tpoke(push, 0, i);\n\t\t}\n\t}\n}\n\n// ---------------------------------------------------------------- what all drums share: for a hit at once, else for one drum every 5 samples\nfrom = struck ? 0 : clock / 5;\nto = struck ? 11 : clock % 5 == 0 && clock < 55 ? from + 1 : from;\nfor (d = from; d < to; d += 1) {\n\tif (struck ? peek(fresh, d) : peek(alive, d)) {\n\t\tv = peek(vel, d);\n\t\tk = peek(kind, d);\n\t\tc = peek(chan, d);\n\t\t// The finger: pressure of its own key or channel, or of channel 1, which speaks for all. It counts only while the key is down.\n\t\tw = peek(down, d) * max(max(peek(push, c), peek(push, 1)), peek(pushed, peek(keyof, d))) / 127;\n\t\tslow = 1 - exp(-64 * dt / 12);\n\t\tp = peek(leaned, d);\n\t\tp = fixnan(p + slow * (w - p));\n\t\tpoke(leaned, p, d);\n\t\tx = peek(moved, d);\n\t\tx = fixnan(x + slow * (peek(slid, c) / 127 - x));\n\t\tpoke(moved, x, d);\n\t\t// What pressure does: 1 raises the pitch, 2 damps, 3 keeps it sounding (a roll, a swell), 4 lets it ring longer. On Auto each drum has its own.\n\t\tdeep = abs(press) * 0.01 * p;\n\t\tact = press_to == 0 ? drum_of(d, 4, 3, 3, 3, 1, 1, k == 2 ? 2 : 4, 3, 3, 1, 3) : press_to;\n\t\tfar = x - peek(origin, d);\n\t\tsteps = (act == 1 ? (press < 0 ? -12 : 12) * deep : 0) + (move_to == 2 ? 0.12 * move * far : 0);\n\t\ttime = (act == 2 ? 1 - 0.93 * min(1.6 * deep, 1) : act == 4 ? 1 + (d == 6 ? 14 : 7) * deep : 1) * (move_to == 1 ? exp2(0.02 * move * far) : 1);\n\t\t// The middle of the pad is the middle of the drum, and both ends of the pad are its edge.\n\t\toff = 2 * abs(x - peek(slid, 0) / 127);\n\t\tpoke(place, fixnan(move_to == 0 ? clamp(move < 0 ? -0.016 * move * (1 - off) : 0.016 * move * off, 0, 1) : 0), d);\n\t\tpoke(swell, fixnan(act == 3 ? deep * sqrt(deep) : 0), d);\n\t\tsteps = steps + peek(semi, d) + tune + 0.005 * human * peek(luck_a, d) + drum_of(d, kick_tune, snare_tune, rim_tune, clap_tune, tom_tune, tom_tune, hat_tune, cym_tune, cym_tune, perc_tune, perc_tune);\n\t\tpoke(ratio, fixnan(exp2(clamp(steps, -72, 72) / 12)), d);\n\t\ttime = time * 0.0001 * ring * drum_of(d, kick_ring, snare_ring, rim_ring, clap_ring, tom_ring, tom_ring, hat_ring, cym_ring, cym_ring, perc_ring, perc_ring) * (d == 6 && k == 2 ? 0.01 * open_ring : 1);\n\t\tpoke(lasts, clamp(fixnan(time * (1 + 0.0018 * human * peek(luck_b, d)) * (0.75 + 0.3 * v)), 0, 26), d);\n\t\t// Balance of the drums against each other, velocity, and the place between left and right. A drum alone stands in the middle.\n\t\tloud = drum_of(d, 1.04, 0.8, 0.93, 2.5, 0.56, 0.56, k == 0 ? 2.2 : k == 1 ? 1.8 : 1.25, 0.67, k ? 0.33 : 0.48, k == 0 ? 0.9 : k == 1 ? (peek(semi, d) > 24 ? 0.2 : 0.3) : 0.48, k ? 0.85 : 1.05);\n\t\tloud = loud * (1 - 0.01 * touch * (1 - v * (0.35 + 0.65 * v))) * dbtoa(0.02 * human * peek(luck_d, d) + drum_of(d, kick_level, snare_level, rim_level, clap_level, tom_level, tom_level, hat_level, cym_level, cym_level, perc_level, perc_level));\n\t\tside = drum == 0 ? 0.01 * width * drum_of(d, 0, 0, -0.45, 0.2, clamp(peek(semi, d) / 16, -0.6, 0.6), clamp(peek(semi, d) / 16, -0.6, 0.6), 0.5, -0.6, 0.55, 0.35, -0.35) : 0;\n\t\tpoke(left_of, fixnan(loud * sqrt2 * cos(0.25 * pi * (1 + side))), d);\n\t\tpoke(right_of, fixnan(loud * sqrt2 * sin(0.25 * pi * (1 + side))), d);\n\t}\n}\n\nskin = min(material * 0.02, 1);\nsteel = max(material * 0.02 - 1, 0);\nsharp = snap * 0.01;\nmix_l = 0;\nmix_r = 0;\nwet = 0;\n\n// ---------------------------------------------------------------- kick\nhit = struck ? peek(fresh, 0) : 0;\nif (hit) {\n\t// What still rings fades within 3 ms under the new hit.\n\tspill_l = spill_l + ki_y * ki_l;\n\tspill_r = spill_r + ki_y * ki_v;\n\tki_l = peek(left_of, 0);\n\tki_v = peek(right_of, 0);\n\tki_p = 0;\n\tki_q = 0;\n\tki_r = 0;\n\tki_m = 0;\n\tki_e = 1;\n\tki_o = 1;\n\tki_a = 1;\n\tki_b = 1;\n\tki_n = 1;\n\tki_h = 0;\n\tki_y = 0;\n\tki_on = 1;\n}\nif (ki_on) {\n\tif (hit || clock == 1) {\n\t\tv = peek(vel, 0);\n\t\tw = peek(place, 0);\n\t\tt = peek(lasts, 0);\n\t\tki_sw = peek(swell, 0);\n\t\tki_f = 47 * peek(ratio, 0) / samplerate;\n\t\tki_fa = 0.065 * punch * (0.45 + 0.55 * v);\n\t\tki_fb = 0.007 * punch;\n\t\tki_ke = falls(470 * t * (1 - 0.45 * w), dt);\n\t\tki_ko = falls(110 * t, dt);\n\t\tki_kn = falls(10, dt);\n\t\tki_o1 = 0.3 * skin + 0.4 * w;\n\t\tki_o2 = 0.3 * skin + 0.3 * w;\n\t\tki_u = 0.48 * steel * (0.4 + 0.6 * v);\n\t\tki_nn = 0.75 * sharp * v * v + 0.3 * w;\n\t\tki_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 0)) * (0.4 + 0.6 * max(0.8 * ki_e, ki_n)));\n\t}\n\tf = ki_f * (1 + ki_fa * ki_a + ki_fb * ki_b);\n\ty, ki_p, ki_q, ki_r, ki_m = skins(ki_p, ki_q, ki_r, ki_m, f, 1.593, 2.136, ki_e, ki_o * ki_o1, ki_o * ki_o2, ki_u * ki_o);\n\tx = white * ki_n * ki_nn;\n\tki_h = slip(x, ki_h, low9);\n\tki_y = slip(1.0229 * squash(1.9 * y) + x - ki_h, ki_y, ki_c);\n\tki_a = ki_a * k6;\n\tki_b = ki_b * k38;\n\tki_e = max(ki_e * ki_ke, ki_sw);\n\tki_o = max(ki_o * ki_ko, ki_sw);\n\tki_n = ki_n * ki_kn;\n\tki_l = slip(peek(left_of, 0), ki_l, glide);\n\tki_v = slip(peek(right_of, 0), ki_v, glide);\n\tmix_l = mix_l + ki_y * ki_l;\n\tmix_r = mix_r + ki_y * ki_v;\n\twet = wet + 0.35 * ki_y * (ki_l + ki_v);\n\tif (ki_e < 0.0001 && ki_n < 0.0001) {\n\t\tspill_l = spill_l + ki_y * ki_l;\n\t\tspill_r = spill_r + ki_y * ki_v;\n\t\tki_y = 0;\n\t\tki_on = 0;\n\t\tpoke(alive, 0, 0);\n\t}\n}\n\n// ---------------------------------------------------------------- snare\nhit = struck ? peek(fresh, 1) : 0;\nif (hit) {\n\tspill_l = spill_l + sn_y * sn_l;\n\tspill_r = spill_r + sn_y * sn_v;\n\tsn_l = peek(left_of, 1);\n\tsn_v = peek(right_of, 1);\n\tsn_p = 0;\n\tsn_q = 0;\n\tsn_r = 0;\n\tsn_m = 0;\n\tsn_e = 1;\n\tsn_o = 1;\n\tsn_a = 1;\n\tsn_b = 1;\n\tsn_n = 1;\n\tsn_t = 1;\n\tsn_1 = 0;\n\tsn_2 = 0;\n\tsn_y = 0;\n\tsn_z = 0;\n\tsn_on = 1;\n}\nif (sn_on) {\n\tif (hit || clock == 6) {\n\t\tv = peek(vel, 1);\n\t\tw = peek(place, 1);\n\t\tk = peek(kind, 1);\n\t\tt = peek(lasts, 1);\n\t\tc = 0.01 * wires;\n\t\tsn_sw = peek(swell, 1);\n\t\tsn_f = 182 * peek(ratio, 1) / samplerate;\n\t\tsn_fa = 0.55 * (0.4 + 0.6 * v);\n\t\tx = t * (1 - 0.3 * k) * (1 - 0.45 * w);\n\t\tsn_ke = falls(185 * x, dt);\n\t\tsn_ko = falls(115 * x, dt);\n\t\tsn_kn = falls((110 + 190 * c) * t * (1 - 0.45 * k), dt);\n\t\tsn_kt = falls(26, dt);\n\t\tsn_o1 = 0.85 - 0.45 * w;\n\t\tsn_o2 = 0.45 + 0.4 * w;\n\t\tsn_o3 = 0.36 * skin + 0.65 * w;\n\t\tsn_u = 0.48 * steel * (0.4 + 0.6 * v);\n\t\tsn_nn = 2.1 * c * (0.35 + 0.65 * v);\n\t\tsn_nt = 1.5 * sharp * (0.2 + 0.8 * v * v);\n\t\tsn_g = slope((900 + 700 * v + 900 * c) * sqrt(peek(ratio, 1)));\n\t\tsn_d = tame(sn_g, 1.33);\n\t\tsn_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 1)) * (0.4 + 0.6 * max(0.8 * sn_e, sn_n)));\n\t}\n\tf = sn_f * (1 + sn_fa * sn_a + 0.08 * sn_b);\n\ty, sn_p, sn_q, sn_r, sn_m = skins(sn_p, sn_q, sn_r, sn_m, f, 1.78, 2.42, sn_e * sn_o1, sn_o * sn_o2, sn_o * sn_o3, sn_u * sn_o);\n\th, m, sn_1, sn_2 = state(white * (sn_nn * sn_n + sn_nt * sn_t), sn_g, 1.33, sn_d, sn_1, sn_2);\n\tsn_y = slip(1.0769 * squash(1.5 * y) + h, sn_y, sn_c);\n\t// A pressed pad rolls: strokes that follow each other faster than they can be told apart.\n\tsn_z = sn_z + 0.027 * dt;\n\tsn_z = sn_z >= 1 ? sn_z - 1 : sn_z;\n\tb = sn_sw * (1 - sn_z) * (1 - sn_z);\n\tsn_a = sn_a * k9;\n\tsn_b = sn_b * k60;\n\tsn_e = max(sn_e * sn_ke, 0.6 * b);\n\tsn_o = max(sn_o * sn_ko, 0.6 * b);\n\tsn_n = max(sn_n * sn_kn, b);\n\tsn_t = max(sn_t * sn_kt, 0.5 * b);\n\tsn_l = slip(peek(left_of, 1), sn_l, glide);\n\tsn_v = slip(peek(right_of, 1), sn_v, glide);\n\tmix_l = mix_l + sn_y * sn_l;\n\tmix_r = mix_r + sn_y * sn_v;\n\twet = wet + sn_y * (sn_l + sn_v);\n\tif (sn_e < 0.0001 && sn_n < 0.0001 && sn_sw < 0.0001) {\n\t\tspill_l = spill_l + sn_y * sn_l;\n\t\tspill_r = spill_r + sn_y * sn_v;\n\t\tsn_y = 0;\n\t\tsn_on = 0;\n\t\tpoke(alive, 0, 1);\n\t}\n}\n\n// ---------------------------------------------------------------- rim\nhit = struck ? peek(fresh, 2) : 0;\nif (hit) {\n\tspill_l = spill_l + ri_y * ri_l;\n\tspill_r = spill_r + ri_y * ri_v;\n\tri_l = peek(left_of, 2);\n\tri_v = peek(right_of, 2);\n\tri_a1 = 1;\n\tri_b1 = 0;\n\tri_a2 = 1;\n\tri_b2 = 0;\n\tri_a3 = 1;\n\tri_b3 = 0;\n\tri_e = 1;\n\tri_o = 1;\n\tri_n = 1;\n\tri_h = 0;\n\tri_y = 0;\n\tri_z = 0;\n\tri_on = 1;\n}\nif (ri_on) {\n\tif (hit || clock == 11) {\n\t\tv = peek(vel, 2);\n\t\tw = peek(place, 2);\n\t\tt = peek(lasts, 2);\n\t\tc = clamp(0.01 * wood + w, 0, 1);\n\t\tri_sw = peek(swell, 2);\n\t\tf = twopi * min(455 * (1 + 0.25 * c) * peek(ratio, 2) / samplerate, 0.12);\n\t\tri_c1 = cos(f);\n\t\tri_s1 = sin(f);\n\t\tri_c2 = cos(2.22 * f);\n\t\tri_s2 = sin(2.22 * f);\n\t\tri_c3 = cos(3.67 * f);\n\t\tri_s3 = sin(3.67 * f);\n\t\tri_o1 = 0.35 + 0.65 * c;\n\t\tri_o2 = 0.45 * skin + 0.3 * steel;\n\t\tri_o3 = 1 - 0.6 * c;\n\t\tri_ke = falls(70 * t, dt);\n\t\tri_ko = falls(40 * t * (1 + steel), dt);\n\t\tri_kn = falls(7, dt);\n\t\tri_nn = 0.7 * sharp * (0.4 + 0.6 * v);\n\t\tri_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 2)));\n\t}\n\tri_a1, ri_b1 = spin(ri_a1, ri_b1, ri_c1, ri_s1);\n\tri_a2, ri_b2 = spin(ri_a2, ri_b2, ri_c2, ri_s2);\n\tri_a3, ri_b3 = spin(ri_a3, ri_b3, ri_c3, ri_s3);\n\tx = white * ri_n * ri_nn;\n\tri_h = slip(x, ri_h, low9);\n\tri_y = slip(1.0317 * squash(1.8 * (ri_e * ri_o1 * ri_b1 + ri_o * (ri_o2 * ri_b2 + ri_o3 * ri_b3))) + x - ri_h, ri_y, ri_c);\n\tri_z = ri_z + 0.017 * dt;\n\tri_z = ri_z >= 1 ? ri_z - 1 : ri_z;\n\tb = ri_z < 0.1 ? ri_sw : 0;\n\tri_e = max(ri_e * ri_ke, b);\n\tri_o = max(ri_o * ri_ko, b);\n\tri_n = max(ri_n * ri_kn, b);\n\tri_l = slip(peek(left_of, 2), ri_l, glide);\n\tri_v = slip(peek(right_of, 2), ri_v, glide);\n\tmix_l = mix_l + ri_y * ri_l;\n\tmix_r = mix_r + ri_y * ri_v;\n\twet = wet + ri_y * (ri_l + ri_v);\n\tif (ri_e < 0.0001 && ri_o < 0.0001 && ri_sw < 0.0001) {\n\t\tspill_l = spill_l + ri_y * ri_l;\n\t\tspill_r = spill_r + ri_y * ri_v;\n\t\tri_y = 0;\n\t\tri_on = 0;\n\t\tpoke(alive, 0, 2);\n\t}\n}\n\n// ---------------------------------------------------------------- clap\nhit = struck ? peek(fresh, 3) : 0;\nif (hit) {\n\tspill_l = spill_l + cl_y * cl_l;\n\tspill_r = spill_r + cl_y * cl_v;\n\tcl_l = peek(left_of, 3);\n\tcl_v = peek(right_of, 3);\n\tcl_i = 0;\n\tcl_w = 0;\n\tcl_t = 1;\n\tcl_n = 1;\n\tcl_1 = 0;\n\tcl_2 = 0;\n\tcl_y = 0;\n\tcl_z = 0;\n\tcl_on = 1;\n}\nif (cl_on) {\n\tif (hit || clock == 16) {\n\t\tv = peek(vel, 3);\n\t\tw = peek(place, 3);\n\t\tcl_sw = peek(swell, 3);\n\t\tcl_gap = (5 + 13 * clamp(0.01 * hands + w, 0, 1) + 2 * (1 - v)) / dt;\n\t\tcl_kt = falls(190 * peek(lasts, 3), dt);\n\t\tcl_kn = falls(21, dt);\n\t\tcl_nn = 1.1 * (0.5 + sharp);\n\t\tcl_g = slope(1350 * peek(ratio, 3) * (0.8 + 0.35 * v));\n\t\tcl_d = tame(cl_g, 0.8);\n\t\tcl_c = corner((3500 + 6500 * v) * (1 + 0.0035 * human * peek(luck_c, 3)) * (1 + skin));\n\t}\n\t// Three more hands, then the tail.\n\tcl_i = cl_i + 1;\n\tif (cl_w < 3 && cl_i >= cl_gap * (cl_w + 1)) {\n\t\tcl_w = cl_w + 1;\n\t\tcl_n = 1 - 0.12 * cl_w;\n\t\tcl_t = 1;\n\t}\n\t// Pressed, the hands go on, one after the other and not in step.\n\tcl_z = cl_z + 0.013 * dt * (1 + 0.5 * white);\n\tif (cl_z >= 1) {\n\t\tcl_z = 0;\n\t\tcl_n = max(cl_n, cl_sw * (0.65 + 0.35 * white));\n\t}\n\th, m, cl_1, cl_2 = state(white * (cl_nn * cl_n + (cl_w > 2 ? 0.55 * cl_t : 0)), cl_g, 0.8, cl_d, cl_1, cl_2);\n\tcl_y = slip(m + 0.25 * h, cl_y, cl_c);\n\tcl_t = max(cl_t * cl_kt, 0.5 * cl_sw);\n\tcl_n = cl_n * cl_kn;\n\tcl_l = slip(peek(left_of, 3), cl_l, glide);\n\tcl_v = slip(peek(right_of, 3), cl_v, glide);\n\tmix_l = mix_l + cl_y * cl_l;\n\tmix_r = mix_r + cl_y * cl_v;\n\twet = wet + cl_y * (cl_l + cl_v);\n\tif (cl_t < 0.0001 && cl_n < 0.0001) {\n\t\tspill_l = spill_l + cl_y * cl_l;\n\t\tspill_r = spill_r + cl_y * cl_v;\n\t\tcl_y = 0;\n\t\tcl_on = 0;\n\t\tpoke(alive, 0, 3);\n\t}\n}\n\n// ---------------------------------------------------------------- toms: the second block is the first with other names\nhit = struck ? peek(fresh, 4) : 0;\nif (hit) {\n\tspill_l = spill_l + ta_y * ta_l;\n\tspill_r = spill_r + ta_y * ta_v;\n\tta_l = peek(left_of, 4);\n\tta_v = peek(right_of, 4);\n\tta_p = 0;\n\tta_q = 0;\n\tta_r = 0;\n\tta_m = 0;\n\tta_e = 1;\n\tta_o = 1;\n\tta_a = 1;\n\tta_b = 1;\n\tta_n = 1;\n\tta_h = 0;\n\tta_y = 0;\n\tta_on = 1;\n}\nif (ta_on) {\n\tif (hit || clock == 21) {\n\t\tv = peek(vel, 4);\n\t\tw = peek(place, 4);\n\t\tt = peek(lasts, 4) * (1 - 0.45 * w);\n\t\tta_sw = peek(swell, 4);\n\t\tta_f = 131 * peek(ratio, 4) / samplerate;\n\t\tta_fa = 0.009 * drop * (0.4 + 0.6 * v);\n\t\tta_fb = 0.0022 * drop;\n\t\tta_ke = falls(560 * t, dt);\n\t\tta_ko = falls(170 * t, dt);\n\t\tta_kn = falls(18, dt);\n\t\tta_o1 = 1 - 0.5 * w;\n\t\tta_o2 = 0.42 * skin + 0.5 * w;\n\t\tta_o3 = 0.34 * skin + 0.5 * w;\n\t\tta_u = 0.48 * steel * (0.4 + 0.6 * v);\n\t\tta_nn = 0.45 * sharp * v * v;\n\t\tta_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 4)) * (0.4 + 0.6 * max(0.8 * ta_e, ta_n)));\n\t}\n\tf = ta_f * (1 + ta_fa * ta_a + ta_fb * ta_b);\n\ty, ta_p, ta_q, ta_r, ta_m = skins(ta_p, ta_q, ta_r, ta_m, f, 1.593, 2.136, ta_e * ta_o1, ta_o * ta_o2, ta_o * ta_o3, ta_u * ta_o);\n\tx = white * ta_n * ta_nn;\n\tta_h = slip(x, ta_h, low5);\n\tta_y = slip(1.0769 * squash(1.5 * y) + x - ta_h, ta_y, ta_c);\n\tta_a = ta_a * k24;\n\tta_b = ta_b * k110;\n\tta_e = max(ta_e * ta_ke, ta_sw);\n\tta_o = max(ta_o * ta_ko, ta_sw);\n\tta_n = ta_n * ta_kn;\n\tta_l = slip(peek(left_of, 4), ta_l, glide);\n\tta_v = slip(peek(right_of, 4), ta_v, glide);\n\tmix_l = mix_l + ta_y * ta_l;\n\tmix_r = mix_r + ta_y * ta_v;\n\twet = wet + ta_y * (ta_l + ta_v);\n\tif (ta_e < 0.0001 && ta_n < 0.0001) {\n\t\tspill_l = spill_l + ta_y * ta_l;\n\t\tspill_r = spill_r + ta_y * ta_v;\n\t\tta_y = 0;\n\t\tta_on = 0;\n\t\tpoke(alive, 0, 4);\n\t}\n}\nhit = struck ? peek(fresh, 5) : 0;\nif (hit) {\n\tspill_l = spill_l + tb_y * tb_l;\n\tspill_r = spill_r + tb_y * tb_v;\n\ttb_l = peek(left_of, 5);\n\ttb_v = peek(right_of, 5);\n\ttb_p = 0;\n\ttb_q = 0;\n\ttb_r = 0;\n\ttb_m = 0;\n\ttb_e = 1;\n\ttb_o = 1;\n\ttb_a = 1;\n\ttb_b = 1;\n\ttb_n = 1;\n\ttb_h = 0;\n\ttb_y = 0;\n\ttb_on = 1;\n}\nif (tb_on) {\n\tif (hit || clock == 26) {\n\t\tv = peek(vel, 5);\n\t\tw = peek(place, 5);\n\t\tt = peek(lasts, 5) * (1 - 0.45 * w);\n\t\ttb_sw = peek(swell, 5);\n\t\ttb_f = 131 * peek(ratio, 5) / samplerate;\n\t\ttb_fa = 0.009 * drop * (0.4 + 0.6 * v);\n\t\ttb_fb = 0.0022 * drop;\n\t\ttb_ke = falls(560 * t, dt);\n\t\ttb_ko = falls(170 * t, dt);\n\t\ttb_kn = falls(18, dt);\n\t\ttb_o1 = 1 - 0.5 * w;\n\t\ttb_o2 = 0.42 * skin + 0.5 * w;\n\t\ttb_o3 = 0.34 * skin + 0.5 * w;\n\t\ttb_u = 0.48 * steel * (0.4 + 0.6 * v);\n\t\ttb_nn = 0.45 * sharp * v * v;\n\t\ttb_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 5)) * (0.4 + 0.6 * max(0.8 * tb_e, tb_n)));\n\t}\n\tf = tb_f * (1 + tb_fa * tb_a + tb_fb * tb_b);\n\ty, tb_p, tb_q, tb_r, tb_m = skins(tb_p, tb_q, tb_r, tb_m, f, 1.593, 2.136, tb_e * tb_o1, tb_o * tb_o2, tb_o * tb_o3, tb_u * tb_o);\n\tx = white * tb_n * tb_nn;\n\ttb_h = slip(x, tb_h, low5);\n\ttb_y = slip(1.0769 * squash(1.5 * y) + x - tb_h, tb_y, tb_c);\n\ttb_a = tb_a * k24;\n\ttb_b = tb_b * k110;\n\ttb_e = max(tb_e * tb_ke, tb_sw);\n\ttb_o = max(tb_o * tb_ko, tb_sw);\n\ttb_n = tb_n * tb_kn;\n\ttb_l = slip(peek(left_of, 5), tb_l, glide);\n\ttb_v = slip(peek(right_of, 5), tb_v, glide);\n\tmix_l = mix_l + tb_y * tb_l;\n\tmix_r = mix_r + tb_y * tb_v;\n\twet = wet + tb_y * (tb_l + tb_v);\n\tif (tb_e < 0.0001 && tb_n < 0.0001) {\n\t\tspill_l = spill_l + tb_y * tb_l;\n\t\tspill_r = spill_r + tb_y * tb_v;\n\t\ttb_y = 0;\n\t\ttb_on = 0;\n\t\tpoke(alive, 0, 5);\n\t}\n}\n\n// ---------------------------------------------------------------- six squares that hats, cymbals and tambourine share. No two hits meet them alike.\nq1 = 0;\nq2 = 0;\nq3 = 0;\nq4 = 0;\nq5 = 0;\nq6 = 0;\nif (ha_on || cr_on || rd_on || sh_on || struck) {\n\tif (struck || clock == 56) {\n\t\tme_f = 414 * exp2(fixnan(tune + hat_tune) / 12) / samplerate;\n\t\tme_v = 1 / me_f;\n\t}\n\tme_1 = turn(me_1 + me_f);\n\tme_2 = turn(me_2 + 1.304 * me_f);\n\tme_3 = turn(me_3 + 1.466 * me_f);\n\tme_4 = turn(me_4 + 1.787 * me_f);\n\tme_5 = turn(me_5 + 1.932 * me_f);\n\tme_6 = turn(me_6 + 2.536 * me_f);\n\tq1 = square(me_1, me_v);\n\tq2 = square(me_2, 0.766871 * me_v);\n\tq3 = square(me_3, 0.682128 * me_v);\n\tq4 = square(me_4, 0.559597 * me_v);\n\tq5 = square(me_5, 0.517598 * me_v);\n\tq6 = square(me_6, 0.394322 * me_v);\n}\nsix = 0.4 * (q1 + q2 + q3 + q4 + q5 + q6);\n// Products of squares hold every sum and difference of their overtones: a dense wash for the cymbals.\nsheet = 0.5 * (q1 * q4 + q2 * q5 + q3 * q6 + q1 * q2);\nbrass = clamp(0.01 * metal + 0.8 * (0.01 * material - 0.25), 0, 1);\n\n// ---------------------------------------------------------------- hats: one pair of plates, so a closed hat ends the open one\nhit = struck ? peek(fresh, 6) : 0;\nif (hit) {\n\tspill_l = spill_l + ha_y * ha_l;\n\tspill_r = spill_r + ha_y * ha_v;\n\tha_l = peek(left_of, 6);\n\tha_v = peek(right_of, 6);\n\tha_t = 1;\n\tha_n = 1;\n\tha_1 = 0;\n\tha_2 = 0;\n\tha_3 = 0;\n\tha_4 = 0;\n\tha_y = 0;\n\tha_on = 1;\n}\nif (ha_on) {\n\tif (hit || clock == 31) {\n\t\tv = peek(vel, 6);\n\t\tw = peek(place, 6);\n\t\tk = peek(kind, 6);\n\t\tha_sw = peek(swell, 6);\n\t\t// Moving out to the edge opens a closed hat, and makes the others deeper.\n\t\tha_kt = falls((k == 2 ? 560 : k == 1 ? 52 : 82 * pow(9, w)) * peek(lasts, 6), dt);\n\t\tha_kn = falls(9, dt);\n\t\tha_g = slope((k == 1 ? 5200 : 6900) * (k ? 1 - 0.4 * w : 1) * sqrt(peek(ratio, 6)));\n\t\tha_d1 = tame(ha_g, 1.33);\n\t\tha_d2 = tame(0.8 * ha_g, 1.11);\n\t\tha_mm = 1.5 * brass;\n\t\tha_nm = 0.5 * (1 - brass);\n\t\tha_nn = 0.45 * sharp * v;\n\t\tha_c = corner(3500 * pow(6.5, v) * (1 + 0.0035 * human * peek(luck_c, 6)) * (0.4 + 0.6 * ha_t));\n\t}\n\th, m, ha_1, ha_2 = state(ha_t * (six * ha_mm + white * ha_nm) + white * ha_nn * ha_n, ha_g, 1.33, ha_d1, ha_1, ha_2);\n\th, m, ha_3, ha_4 = state(h, 0.8 * ha_g, 1.11, ha_d2, ha_3, ha_4);\n\tha_y = slip(h, ha_y, ha_c);\n\tha_t = max(ha_t * ha_kt, 0.6 * ha_sw);\n\tha_n = ha_n * ha_kn;\n\tha_l = slip(peek(left_of, 6), ha_l, glide);\n\tha_v = slip(peek(right_of, 6), ha_v, glide);\n\tmix_l = mix_l + ha_y * ha_l;\n\tmix_r = mix_r + ha_y * ha_v;\n\twet = wet + 0.7 * ha_y * (ha_l + ha_v);\n\tif (ha_t < 0.0001 && ha_n < 0.0001) {\n\t\tspill_l = spill_l + ha_y * ha_l;\n\t\tspill_r = spill_r + ha_y * ha_v;\n\t\tha_y = 0;\n\t\tha_on = 0;\n\t\tpoke(alive, 0, 6);\n\t}\n}\n\n// ---------------------------------------------------------------- crash. A new hit adds to what rings and never cuts it.\nhit = struck ? peek(fresh, 7) : 0;\nif (hit) {\n\tb = cr_on ? min(cr_l / max(peek(left_of, 7), 0.0001), 30) : 0;\n\tcr_l = peek(left_of, 7);\n\tcr_v = peek(right_of, 7);\n\tcr_t = max(1, cr_t * b);\n\tcr_s = max(1, cr_s * b);\n\tcr_u = cr_on ? 0 : 1;\n\tcr_n = 1;\n\tcr_a1 = cr_on ? cr_a1 : 1;\n\tcr_b1 = cr_on ? cr_b1 : 0;\n\tcr_a2 = cr_on ? cr_a2 : 1;\n\tcr_b2 = cr_on ? cr_b2 : 0;\n\tcr_a3 = cr_on ? cr_a3 : 1;\n\tcr_b3 = cr_on ? cr_b3 : 0;\n\tcr_a4 = cr_on ? cr_a4 : 1;\n\tcr_b4 = cr_on ? cr_b4 : 0;\n\tcr_on = 1;\n}\nif (cr_on) {\n\tif (hit || clock == 36) {\n\t\tv = peek(vel, 7);\n\t\tw = peek(place, 7);\n\t\tt = peek(lasts, 7);\n\t\tcr_sw = peek(swell, 7);\n\t\tf = twopi * min(peek(ratio, 7) / samplerate, 0.00022);\n\t\tcr_c1 = cos(433 * f);\n\t\tcr_s1 = sin(433 * f);\n\t\tcr_c2 = cos(719 * f);\n\t\tcr_s2 = sin(719 * f);\n\t\tcr_c3 = cos(1181 * f);\n\t\tcr_s3 = sin(1181 * f);\n\t\tcr_c4 = cos(1747 * f);\n\t\tcr_s4 = sin(1747 * f);\n\t\tcr_kt = falls(700 * t, dt);\n\t\tcr_ks = falls(2100 * t, dt);\n\t\tcr_ku = sinks(11, dt);\n\t\tcr_kn = falls(120, dt);\n\t\tcr_g = slope(2700 * sqrt(peek(ratio, 7)));\n\t\tcr_d = tame(cr_g, 1.2);\n\t\tcr_mm = 0.9 * (0.4 + 0.6 * brass);\n\t\tcr_nm = 0.75 * (1.3 - brass);\n\t\tcr_nn = 0.6 * sharp * v;\n\t\tcr_o = (0.02 + 0.0012 * ping) * (0.4 + brass) + 0.15 * w;\n\t\tcr_c = corner(2100 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 7)) * (0.3 + 0.7 * min(cr_t, 1)));\n\t}\n\tcr_a1, cr_b1 = spin(cr_a1, cr_b1, cr_c1, cr_s1);\n\tcr_a2, cr_b2 = spin(cr_a2, cr_b2, cr_c2, cr_s2);\n\tcr_a3, cr_b3 = spin(cr_a3, cr_b3, cr_c3, cr_s3);\n\tcr_a4, cr_b4 = spin(cr_a4, cr_b4, cr_c4, cr_s4);\n\t// The wash arrives a little after the stick, as in a thin sheet that needs time to break up.\n\tb = (0.6 * cr_t + 0.4 * cr_s) * (1 - 0.7 * cr_u);\n\th, m, cr_1, cr_2 = state(b * (sheet * cr_mm + white * cr_nm) + white * cr_nn * cr_n, cr_g, 1.2, cr_d, cr_1, cr_2);\n\tcr_y = slip(h + cr_o * cr_s * (0.5 * cr_b1 + 0.7 * cr_b2 + cr_b3 + cr_b4), cr_y, cr_c);\n\tcr_t = max(cr_t * cr_kt, cr_sw);\n\tcr_s = max(cr_s * cr_ks, cr_sw);\n\tcr_u = cr_u * cr_ku;\n\tcr_n = cr_n * cr_kn;\n\tcr_l = slip(peek(left_of, 7), cr_l, glide);\n\tcr_v = slip(peek(right_of, 7), cr_v, glide);\n\tmix_l = mix_l + cr_y * cr_l;\n\tmix_r = mix_r + cr_y * cr_v;\n\twet = wet + 0.6 * cr_y * (cr_l + cr_v);\n\tif (cr_s < 0.0001 && cr_n < 0.0001) {\n\t\tspill_l = spill_l + cr_y * cr_l;\n\t\tspill_r = spill_r + cr_y * cr_v;\n\t\tcr_y = 0;\n\t\tcr_1 = 0;\n\t\tcr_2 = 0;\n\t\tcr_on = 0;\n\t\tpoke(alive, 0, 7);\n\t}\n}\n\n// ---------------------------------------------------------------- ride and its bell\nhit = struck ? peek(fresh, 8) : 0;\nif (hit) {\n\tb = rd_on ? min(rd_l / max(peek(left_of, 8), 0.0001), 30) : 0;\n\trd_l = peek(left_of, 8);\n\trd_v = peek(right_of, 8);\n\trd_t = max(1, rd_t * b);\n\trd_e = max(1, rd_e * b);\n\trd_o = max(1, rd_o * b);\n\trd_n = 1;\n\trd_a1 = rd_on ? rd_a1 : 1;\n\trd_b1 = rd_on ? rd_b1 : 0;\n\trd_a2 = rd_on ? rd_a2 : 1;\n\trd_b2 = rd_on ? rd_b2 : 0;\n\trd_a3 = rd_on ? rd_a3 : 1;\n\trd_b3 = rd_on ? rd_b3 : 0;\n\trd_a4 = rd_on ? rd_a4 : 1;\n\trd_b4 = rd_on ? rd_b4 : 0;\n\trd_on = 1;\n}\nif (rd_on) {\n\tif (hit || clock == 41) {\n\t\tv = peek(vel, 8);\n\t\tw = peek(place, 8);\n\t\tk = peek(kind, 8);\n\t\tt = peek(lasts, 8);\n\t\trd_sw = peek(swell, 8);\n\t\tf = twopi * min((k ? 871 : 2110) * peek(ratio, 8) / samplerate, 0.16);\n\t\trd_c1 = cos(f);\n\t\trd_s1 = sin(f);\n\t\trd_c2 = cos(1.583 * f);\n\t\trd_s2 = sin(1.583 * f);\n\t\trd_c3 = cos(2.177 * f);\n\t\trd_s3 = sin(2.177 * f);\n\t\trd_c4 = cos(2.791 * f);\n\t\trd_s4 = sin(2.791 * f);\n\t\trd_kt = falls(900 * t, dt);\n\t\trd_ke = falls(1300 * t, dt);\n\t\trd_ko = falls(800 * t, dt);\n\t\trd_kn = falls(30, dt);\n\t\trd_g = slope(4300 * sqrt(peek(ratio, 8)));\n\t\trd_d = tame(rd_g, 1.33);\n\t\tb = k ? 0.16 : 0.36;\n\t\trd_mm = 0.9 * (0.4 + 0.6 * brass) * b;\n\t\trd_nm = 0.55 * (1.3 - brass) * b;\n\t\trd_nn = 0.5 * sharp * v;\n\t\trd_p = (k ? 0.5 : 0.12 + 0.003 * ping) + 0.4 * w;\n\t\trd_c = corner(2100 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 8)));\n\t}\n\trd_a1, rd_b1 = spin(rd_a1, rd_b1, rd_c1, rd_s1);\n\trd_a2, rd_b2 = spin(rd_a2, rd_b2, rd_c2, rd_s2);\n\trd_a3, rd_b3 = spin(rd_a3, rd_b3, rd_c3, rd_s3);\n\trd_a4, rd_b4 = spin(rd_a4, rd_b4, rd_c4, rd_s4);\n\th, m, rd_1, rd_2 = state(rd_t * (sheet * rd_mm + white * rd_nm) + white * rd_nn * rd_n, rd_g, 1.33, rd_d, rd_1, rd_2);\n\trd_y = slip(h + rd_p * (rd_e * (rd_b1 + 0.8 * rd_b2) + rd_o * (0.7 * rd_b3 + 0.5 * rd_b4)), rd_y, rd_c);\n\trd_t = max(rd_t * rd_kt, rd_sw);\n\trd_e = max(rd_e * rd_ke, 0.5 * rd_sw);\n\trd_o = max(rd_o * rd_ko, 0.5 * rd_sw);\n\trd_n = rd_n * rd_kn;\n\trd_l = slip(peek(left_of, 8), rd_l, glide);\n\trd_v = slip(peek(right_of, 8), rd_v, glide);\n\tmix_l = mix_l + rd_y * rd_l;\n\tmix_r = mix_r + rd_y * rd_v;\n\twet = wet + 0.6 * rd_y * (rd_l + rd_v);\n\tif (rd_t < 0.0001 && rd_e < 0.0001 && rd_n < 0.0001) {\n\t\tspill_l = spill_l + rd_y * rd_l;\n\t\tspill_r = spill_r + rd_y * rd_v;\n\t\trd_y = 0;\n\t\trd_1 = 0;\n\t\trd_2 = 0;\n\t\trd_on = 0;\n\t\tpoke(alive, 0, 8);\n\t}\n}\n\n// ---------------------------------------------------------------- percussion: from a block of wood through a small skin to a bell\nhit = struck ? peek(fresh, 9) : 0;\nif (hit) {\n\tspill_l = spill_l + pe_y * pe_l;\n\tspill_r = spill_r + pe_y * pe_v;\n\tpe_l = peek(left_of, 9);\n\tpe_v = peek(right_of, 9);\n\tpe_a1 = 1;\n\tpe_b1 = 0;\n\tpe_a2 = 1;\n\tpe_b2 = 0;\n\tpe_a3 = 1;\n\tpe_b3 = 0;\n\tpe_e = 1;\n\tpe_o = 1;\n\tpe_n = 1;\n\tpe_f = 1;\n\tpe_h = 0;\n\tpe_y = 0;\n\tpe_z = 0;\n\tpe_on = 1;\n}\nif (pe_on) {\n\tif (hit || clock == 46) {\n\t\tv = peek(vel, 9);\n\t\tw = peek(place, 9);\n\t\tt = peek(lasts, 9);\n\t\tm = clamp(peek(kind, 9) + 0.01 * body, 0, 1);\n\t\ta = max(1 - 2 * m, 0);\n\t\tc = max(2 * m - 1, 0);\n\t\tb = 1 - a - c;\n\t\tpe_sw = peek(swell, 9);\n\t\tf = twopi * min(440 * peek(ratio, 9) * (1 + 0.3 * b * v * pe_f) / samplerate, 0.11);\n\t\tpe_f = pe_f * exp(-64 * dt / 14);\n\t\tk = 2.57 * a + 1.593 * b + 1.481 * c;\n\t\tx = 4.1 * a + 2.136 * b + 2.71 * c;\n\t\tpe_c1 = cos(f);\n\t\tpe_s1 = sin(f);\n\t\tpe_c2 = cos(k * f);\n\t\tpe_s2 = sin(k * f);\n\t\tpe_c3 = cos(x * f);\n\t\tpe_s3 = sin(x * f);\n\t\tpe_o2 = 0.35 * a + 0.4 * b + c + 0.3 * w;\n\t\tpe_o3 = 0.12 * a + 0.25 * b + 0.2 * c + 0.4 * w;\n\t\tpe_ke = falls((75 * a + 300 * b + 380 * c) * t, dt);\n\t\tpe_ko = falls((32 * a + 120 * b + 330 * c) * t, dt);\n\t\tpe_kn = falls(8, dt);\n\t\tpe_nn = (0.35 + 0.5 * b) * sharp * (0.3 + 0.7 * v * v);\n\t\tpe_q = 1.3 + 1.3 * c;\n\t\tpe_c = corner(1500 * pow(13, v) * (1 + 0.0035 * human * peek(luck_c, 9)));\n\t}\n\tpe_a1, pe_b1 = spin(pe_a1, pe_b1, pe_c1, pe_s1);\n\tpe_a2, pe_b2 = spin(pe_a2, pe_b2, pe_c2, pe_s2);\n\tpe_a3, pe_b3 = spin(pe_a3, pe_b3, pe_c3, pe_s3);\n\tx = white * pe_n * pe_nn;\n\tpe_h = slip(x, pe_h, low9);\n\tpe_y = slip(squash(pe_q * (pe_e * pe_b1 + pe_o * (pe_o2 * pe_b2 + pe_o3 * pe_b3))) + x - pe_h, pe_y, pe_c);\n\tpe_z = pe_z + 0.014 * dt;\n\tpe_z = pe_z >= 1 ? pe_z - 1 : pe_z;\n\tb = pe_z < 0.1 ? pe_sw : 0;\n\tpe_e = max(pe_e * pe_ke, b);\n\tpe_o = max(pe_o * pe_ko, b);\n\tpe_n = max(pe_n * pe_kn, b);\n\tpe_l = slip(peek(left_of, 9), pe_l, glide);\n\tpe_v = slip(peek(right_of, 9), pe_v, glide);\n\tmix_l = mix_l + pe_y * pe_l;\n\tmix_r = mix_r + pe_y * pe_v;\n\twet = wet + pe_y * (pe_l + pe_v);\n\tif (pe_e < 0.0001 && pe_o < 0.0001 && pe_sw < 0.0001) {\n\t\tspill_l = spill_l + pe_y * pe_l;\n\t\tspill_r = spill_r + pe_y * pe_v;\n\t\tpe_y = 0;\n\t\tpe_on = 0;\n\t\tpoke(alive, 0, 9);\n\t}\n}\n\n// ---------------------------------------------------------------- shaker and tambourine\nhit = struck ? peek(fresh, 10) : 0;\nif (hit) {\n\tspill_l = spill_l + sh_y * sh_l;\n\tspill_r = spill_r + sh_y * sh_v;\n\tsh_l = peek(left_of, 10);\n\tsh_v = peek(right_of, 10);\n\tsh_t = 1;\n\tsh_i = 1;\n\tsh_1 = 0;\n\tsh_2 = 0;\n\tsh_y = 0;\n\tsh_z = 0;\n\tsh_on = 1;\n}\nif (sh_on) {\n\tif (hit || clock == 51) {\n\t\tv = peek(vel, 10);\n\t\tw = peek(place, 10);\n\t\tk = peek(kind, 10);\n\t\tsh_sw = peek(swell, 10);\n\t\tsh_mm = clamp(0.8 * k + 0.01 * body, 0, 1);\n\t\tsh_kt = falls((85 + 130 * sh_mm) * peek(lasts, 10), dt);\n\t\t// The harder, the sooner the grains land.\n\t\tsh_ki = sinks(9 - 7.5 * v * (0.5 + 0.5 * sharp), dt);\n\t\tsh_g = slope((4200 + 2600 * w) * sqrt(peek(ratio, 10)));\n\t\tsh_d = tame(sh_g, 1);\n\t\tsh_c = corner(5000 * pow(3.5, v) * (1 + 0.0035 * human * peek(luck_c, 10)));\n\t}\n\th, m, sh_1, sh_2 = state(sh_t * (1 - sh_i) * (white * (1 - 0.6 * sh_mm) + 1.2 * six * sh_mm), sh_g, 1, sh_d, sh_1, sh_2);\n\tsh_y = slip(h, sh_y, sh_c);\n\t// Pressed, it goes on shaking.\n\tsh_z = turn(sh_z + 0.0085 * dt);\n\tb = 1 - 2 * abs(sh_z);\n\tsh_t = max(sh_t * sh_kt, sh_sw * b * b);\n\tsh_i = sh_i * sh_ki;\n\tsh_l = slip(peek(left_of, 10), sh_l, glide);\n\tsh_v = slip(peek(right_of, 10), sh_v, glide);\n\tmix_l = mix_l + sh_y * sh_l;\n\tmix_r = mix_r + sh_y * sh_v;\n\twet = wet + sh_y * (sh_l + sh_v);\n\tif (sh_t < 0.0001 && sh_sw < 0.0001) {\n\t\tspill_l = spill_l + sh_y * sh_l;\n\t\tspill_r = spill_r + sh_y * sh_v;\n\t\tsh_y = 0;\n\t\tsh_on = 0;\n\t\tpoke(alive, 0, 10);\n\t}\n}\nif (struck) {\n\tfor (i = 0; i < 11; i += 1) {\n\t\tpoke(fresh, 0, i);\n\t}\n}\nbusy = ki_on || sn_on || ri_on || cl_on || ta_on || tb_on || ha_on || cr_on || rd_on || pe_on || sh_on;\n\n// ---------------------------------------------------------------- room: two smearing delays, then four lines that feed each other\nwet = fixnan(0.005 * room * wet);\necho_l = 0;\necho_r = 0;\nif (rm_on || abs(wet) > 0.000001) {\n\tif (rm_on == 0 || clock == 60) {\n\t\tb = 0.45 + 0.014 * fixnan(size);\n\t\tc = 0.25 + 4.5 * pow(0.01 * fixnan(size), 3);\n\t\trm_t1 = min(floor(0.0173 * b * samplerate), 8191);\n\t\trm_t2 = min(floor(0.0239 * b * samplerate), 8191);\n\t\trm_t3 = min(floor(0.0311 * b * samplerate), 8191);\n\t\trm_t4 = min(floor(0.0417 * b * samplerate), 8191);\n\t\trm_u1 = min(floor(0.0043 * samplerate), 2047);\n\t\trm_u2 = min(floor(0.0071 * samplerate), 2047);\n\t\trm_g1 = exp(-6.907755 * rm_t1 / (c * samplerate));\n\t\trm_g2 = exp(-6.907755 * rm_t2 / (c * samplerate));\n\t\trm_g3 = exp(-6.907755 * rm_t3 / (c * samplerate));\n\t\trm_g4 = exp(-6.907755 * rm_t4 / (c * samplerate));\n\t\t// A longer tail piles up more of the beat, so it is let in more quietly.\n\t\trm_in = sqrt(0.44 / c);\n\t\trm_damp = corner(5200 - 25 * fixnan(size));\n\t}\n\trm_on = 1;\n\trm_i = rm_i >= 8191 ? 0 : rm_i + 1;\n\ti = rm_i % 2048;\n\tx = peek(smear_a, wrap(i - rm_u1, 0, 2048));\n\ty = wet * rm_in - 0.6 * x;\n\tpoke(smear_a, y, i);\n\ty = x + 0.6 * y;\n\tx = peek(smear_b, wrap(i - rm_u2, 0, 2048));\n\tb = y - 0.6 * x;\n\tpoke(smear_b, b, i);\n\ty = x + 0.6 * b;\n\trm_a = slip(peek(line_a, wrap(rm_i - rm_t1, 0, 8192)), rm_a, rm_damp);\n\trm_b = slip(peek(line_b, wrap(rm_i - rm_t2, 0, 8192)), rm_b, rm_damp);\n\trm_c = slip(peek(line_c, wrap(rm_i - rm_t3, 0, 8192)), rm_c, rm_damp);\n\trm_d = slip(peek(line_d, wrap(rm_i - rm_t4, 0, 8192)), rm_d, rm_damp);\n\tm = 0.5 * (rm_a + rm_b + rm_c + rm_d);\n\tpoke(line_a, y + rm_g1 * (rm_a - m), rm_i);\n\tpoke(line_b, rm_g2 * (rm_b - m) - y, rm_i);\n\tpoke(line_c, y + rm_g3 * (rm_c - m), rm_i);\n\tpoke(line_d, rm_g4 * (rm_d - m) - y, rm_i);\n\techo_l = rm_a + rm_c;\n\techo_r = rm_b + rm_d;\n\trm_loud = max(abs(rm_a) + abs(rm_b) + abs(rm_c) + abs(rm_d) + abs(wet), rm_loud * k110);\n\tif (rm_loud < 0.00001) {\n\t\trm_on = 0;\n\t}\n}\n\n// ---------------------------------------------------------------- tone, clipper, level\nout1 = 0;\nout2 = 0;\nif (busy || rm_on || heard > 0.000001) {\n\tspill_l = fixnan(spill_l) * k3;\n\tspill_r = fixnan(spill_r) * k3;\n\tx = fixnan(mix_l) + spill_l + echo_l;\n\ty = fixnan(mix_r) + spill_r + echo_r;\n\tlow_l = slip(x, low_l, tilt_c);\n\tlow_r = slip(y, low_r, tilt_c);\n\t// Knobs glide while something sounds. After a silence they are where they belong from the first sample, or the first hit would fade in.\n\td = heard > 0.000001 ? glide : 1;\n\tpush_now = push_now + d * (push_to - push_now);\n\tout_now = out_now + d * (out_to - out_now);\n\tx = push_now * (tilt_low * low_l + tilt_high * (x - low_l));\n\ty = push_now * (tilt_low * low_r + tilt_high * (y - low_r));\n\t// x / sqrt(1 + x x), averaged over the step from the last sample to this one: exactly (x + x1) / (root + root1). That alone dulls the\n\t// treble, so the other half of the step is added back as far as the curve is still straight there.\n\ta = sqrt(1 + x * x);\n\tb = sqrt(1 + y * y);\n\tc = 1 / (a * a * a);\n\td = 1 / (b * b * b);\n\th = (x + last_l) / (a + root_l) + 0.5 * (x - last_l) * min(c, slope_l);\n\tm = (y + last_r) / (b + root_r) + 0.5 * (y - last_r) * min(d, slope_r);\n\tlast_l = x;\n\tlast_r = y;\n\troot_l = a;\n\troot_r = b;\n\tslope_l = c;\n\tslope_r = d;\n\tout1 = clamp(h, -1, 1) * out_now;\n\tout2 = clamp(m, -1, 1) * out_now;\n}\nheard = max(max(abs(out1), abs(out2)), heard * k24);\n// The voice stays awake while anything can be heard.\nout3 = busy ? max(heard, 0.001) : heard;\nclock = clock >= 63 ? 0 : clock + 1;\n",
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
					"id": "obj-23",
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
					"id": "obj-24",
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
					"id": "obj-25",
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
					"id": "obj-26",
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
					"id": "obj-27",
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
						"obj-5",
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
						"obj-5",
						1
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
						"obj-5",
						2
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
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-25",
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
						"obj-26",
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
						"obj-10",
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
						"obj-6",
						0
					]
				}
			}
		]
	}
}